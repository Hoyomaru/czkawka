# Speed patch: hash I/O parallelism

Branch `speed-hash-parallel-v4` is a personal build of [qarmin/czkawka](https://github.com/qarmin/czkawka)
master `325c587` (2026-12-24, after 12.0.2) that tunes how many files are read at once while hashing in the duplicate finder.
It helps on storage that gets slower in total when many files are streamed at once (NAS, HDD).

## Changes (`czkawka_core`)

- `src/common/threads.rs`
  - `get_hash_io_threads()` - parallel reads for large files while full-hashing (default 2)
  - `get_hash_io_large_file_bytes()` - size threshold for a "large" file (default 8 MB)
  - `get_latency_io_threads()` - parallel reads for small files (default 32)
  - `run_in_pool()` - runs work in a dedicated thread pool
- `src/tools/duplicate/core.rs`
  - prehash and full hash are scheduled per file instead of per size group (`hash_files_per_file()`)
  - files of 8 MB or more are read 2 at a time, smaller ones 32 at a time

## Also included: a Krokiet fix

`krokiet/src/set_initial_gui_info.rs` - since Slint 1.19 a combo box looks its text up in its items when it is shown.
Krokiet kept that text in English after switching to another language, so opening the options of a tool cleared the
selection, and the next scan (or switching tools) crashed with "index out of bounds". Upstream fix (a different
change, drop this one when it is merged): https://github.com/qarmin/czkawka/pull/2215

## Environment variables (optional, no rebuild needed)

| Variable | Default | Meaning |
|---|---|---|
| `CZKAWKA_HASH_IO_THREADS` | 2 | Large files read at the same time. Fewer is faster on NAS/HDD |
| `CZKAWKA_HASH_IO_LARGE_FILE_MB` | 8 | Threshold for a "large" file (MB) |
| `CZKAWKA_LATENCY_IO_THREADS` | 32 | Small files read at the same time |

## Build

```powershell
git clone -b speed-hash-parallel-v4 https://github.com/Hoyomaru/czkawka.git; cd czkawka

# GUI (krokiet): default release profile
cargo build --release -p krokiet

# CLI: optional LTO build, slightly faster on cached rescans
$env:CARGO_PROFILE_RELEASE_LTO = 'fat'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
$env:RUSTFLAGS = '-C target-cpu=native'   # binary only runs on CPUs like the build host; drop it for distribution
cargo build --release -p czkawka_cli --target-dir target-c3
```

Note: building krokiet with the LTO settings above makes it crash at startup with a stack overflow
(0xC00000FD), because startup code no longer fits in the main thread stack. Use the default profile for krokiet.

When upstream moves on, rebase this branch onto the new `upstream/master`.

## Benchmarks

These numbers were measured on the earlier base `9945e35` (branch `speed-hash-parallel`).
On `69f2ea7` the patch was ported unchanged (the conflicts were formatting only) and `dup` output
was checked to be byte-identical to unpatched upstream on a synthetic set (242 files, BLAKE3 / CRC32 / XXH3);
speed was not re-measured.
On `325c587` it applied without conflicts, and `dup` output is byte-identical to the previous build (base `65cfd4f`)
on another synthetic set (368 files, the same three hashes).

Host: i5-13500 / 32 GB / NAS (TrueNAS, SMB, 5GbE)

NAS sequential read (256 MB per file, 2 MB buffer):

| Parallel streams | 1 | 2 | 4 | 8 | 16 |
|---|---|---|---|---|---|
| Total throughput | 244 MB/s | 218 MB/s | 218 MB/s | 182 MB/s | 138 MB/s |

`dup -s HASH` on 24 videos x 2 copies (34 GB) + 14,625 small files + 22 broken videos
(every run found the same 88 groups / 1,514 files):

| Build | First run (no cache) | Rescan (cached) |
|---|---|---|
| Upstream 12.0.2 | 169.6 to 189.8 s | 19.8 to 25.0 s |
| Full hash, 4 streams | 145.9 / 147.4 s | - |
| Full hash, 2 streams | 129.9 / 131.6 s | 28.7 s (small files also limited to 2, slower) |
| Full hash, 1 stream | 127.9 / 128.5 s | - |
| **This patch** (large files 2, small files 32) | 130.0 to 132.2 s (**about -27%**) | 18.3 to 19.3 s |
| This patch + LTO, target-cpu=native (CLI) | 132.4 s | 17.6 to 18.0 s (**about -10%**) |

Breakdown:
- Full hash: 161 s to 111 s
- Small-file hash on rescan: 2.5 s to 0.85 s
- Prehash (about 15k files): about 13 s at 20, 32 or 64 streams; bounded by the NAS (Samba) side
