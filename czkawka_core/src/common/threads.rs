use std::{sync::Mutex, thread};

use log::debug;

use crate::common::consts::DEFAULT_WORKER_THREAD_SIZE;

static NUMBER_OF_THREADS: std::sync::LazyLock<Mutex<Option<usize>>> = std::sync::LazyLock::new(|| Mutex::new(None));
static ALL_AVAILABLE_THREADS: std::sync::LazyLock<Mutex<Option<usize>>> = std::sync::LazyLock::new(|| Mutex::new(None));

pub fn get_number_of_threads() -> usize {
    let data = NUMBER_OF_THREADS
        .lock()
        .expect("Cannot fail")
        .expect("Should be set before get");
    if data >= 1 { data } else { get_all_available_threads() }
}

pub fn get_all_available_threads() -> usize {
    let mut available_threads = ALL_AVAILABLE_THREADS.lock().expect("Cannot fail");

    if let Some(available_threads) = *available_threads {
        available_threads
    } else {
        let threads = thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        *available_threads = Some(threads);
        threads
    }
}

/// Default number of files read at the same time while full-hashing. Whole-file reads are
/// bandwidth-bound, and spinning disks or a NAS deliver LESS total throughput when many
/// files are streamed at once (seek thrash; measured on a ZFS/SMB share, 34 GB of videos:
/// 186 s with 20 streams, 147 s with 4, 130 s with 2, 128 s with 1). Two streams keep one
/// file's open/latency overlapped with the other's transfer. Only files of at least
/// `HASH_IO_LARGE_FILE_BYTES` are limited; smaller ones are latency-bound and keep the
/// global pool.
const DEFAULT_HASH_IO_THREADS: usize = 2;

/// Files smaller than this are full-hashed with all threads (their cost is per-file latency,
/// not bandwidth); `CZKAWKA_HASH_IO_LARGE_FILE_MB` overrides (in MiB).
const DEFAULT_HASH_IO_LARGE_FILE_MB: u64 = 8;

/// Default number of latency-bound reads in flight (prehash and small-file full hashes). Each
/// is a few network round trips of pure latency on a share, so it pays to have more in
/// flight than there are CPU threads.
const DEFAULT_LATENCY_IO_THREADS: usize = 32;

/// Like `get_number_of_threads`, but falls back to all available threads when it was never set.
fn configured_threads() -> usize {
    match *NUMBER_OF_THREADS.lock().expect("Cannot fail") {
        Some(n) if n >= 1 => n,
        _ => get_all_available_threads(),
    }
}

fn env_thread_override(name: &str) -> Option<usize> {
    std::env::var(name)
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|n| *n >= 1)
}

/// Threads (= concurrent file streams) for the full-hash phase; `CZKAWKA_HASH_IO_THREADS` overrides.
pub fn get_hash_io_threads() -> usize {
    env_thread_override("CZKAWKA_HASH_IO_THREADS").unwrap_or_else(|| configured_threads().min(DEFAULT_HASH_IO_THREADS))
}

/// Size from which a file counts as bandwidth-bound for full hashing.
pub fn get_hash_io_large_file_bytes() -> u64 {
    let mb = std::env::var("CZKAWKA_HASH_IO_LARGE_FILE_MB")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(DEFAULT_HASH_IO_LARGE_FILE_MB);
    mb.saturating_mul(1024 * 1024)
}

/// Threads for latency-bound reads (prehash and small-file full hashes);
/// `CZKAWKA_LATENCY_IO_THREADS` overrides.
pub fn get_latency_io_threads() -> usize {
    env_thread_override("CZKAWKA_LATENCY_IO_THREADS")
        .unwrap_or_else(|| configured_threads().max(DEFAULT_LATENCY_IO_THREADS))
}

/// Runs `op` on a dedicated rayon pool of `threads` threads (falls back to the global pool if
/// the pool cannot be built). Used to give I/O-bound phases their own concurrency.
pub fn run_in_pool<R: Send>(threads: usize, op: impl FnOnce() -> R + Send) -> R {
    match rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .stack_size(DEFAULT_WORKER_THREAD_SIZE)
        .build()
    {
        Ok(pool) => pool.install(op),
        Err(e) => {
            debug!("Cannot build a {threads}-thread pool ({e}), using the global one");
            op()
        }
    }
}

pub fn set_number_of_threads(thread_number: usize) {
    *NUMBER_OF_THREADS.lock().expect("Cannot fail") = Some(thread_number);

    let additional_message = if thread_number == 0 {
        format!(
            " (0 - means that all available threads will be used({}))",
            thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
        )
    } else {
        String::new()
    };
    debug!("Number of threads set to {thread_number}{additional_message}");

    rayon::ThreadPoolBuilder::new()
        .num_threads(get_number_of_threads())
        .stack_size(DEFAULT_WORKER_THREAD_SIZE)
        .build_global()
        .expect("Cannot set number of threads");
}
