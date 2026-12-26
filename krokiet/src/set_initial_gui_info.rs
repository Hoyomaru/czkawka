use czkawka_core::common::get_all_available_threads;
use slint::{ComponentHandle, VecModel};

use crate::{GuiState, MainWindow, Settings, settings::combo_box::StringComboBoxItems};

pub(crate) fn set_initial_gui_infos(app: &MainWindow) {
    let threads = get_all_available_threads();
    app.global::<GuiState>().set_maximum_threads(threads as f32);

    apply_combo_box_translations(app);
}

/// Replaces the items of a combo box and the text of its selected item.
/// Slint looks that text up in the items when the combo box is shown, so a text left in the previous language would
/// clear the selection (index -1).
macro_rules! set_combo_box {
    ($settings:ident, $items:expr, $set_items:ident, $get_index:ident, $set_value:ident) => {{
        let names = StringComboBoxItems::get_display_names($items);
        if let Some(name) = usize::try_from($settings.$get_index())
            .ok()
            .and_then(|index| names.get(index))
        {
            $settings.$set_value(name.clone());
        }
        $settings.$set_items(VecModel::from_slice(&names));
    }};
}

pub(crate) fn apply_combo_box_translations(app: &MainWindow) {
    let settings = app.global::<Settings>();

    let collected_items = StringComboBoxItems::get_items();
    let StringComboBoxItems {
        languages,
        hash_size,
        resize_algorithm,
        image_geometric_invariance,
        image_hash_alg,
        duplicates_hash_type,
        biggest_files_method,
        audio_check_type,
        duplicates_check_method,
        video_optimizer_crop_type,
        video_optimizer_mode,
        video_optimizer_video_codec,
        video_optimizer_noise_reduction,
        similar_videos_visual_preset,
        similar_videos_audio_preset,
    } = &*collected_items;

    set_combo_box!(
        settings,
        languages,
        set_languages_list,
        get_language_index,
        set_language_value
    );
    set_combo_box!(
        settings,
        hash_size,
        set_similar_images_sub_available_hash_size,
        get_similar_images_sub_hash_size_index,
        set_similar_images_sub_hash_size_value
    );
    set_combo_box!(
        settings,
        resize_algorithm,
        set_similar_images_sub_available_resize_algorithm,
        get_similar_images_sub_resize_algorithm_index,
        set_similar_images_sub_resize_algorithm_value
    );
    set_combo_box!(
        settings,
        image_hash_alg,
        set_similar_images_sub_available_hash_type,
        get_similar_images_sub_hash_alg_index,
        set_similar_images_sub_hash_alg_value
    );
    set_combo_box!(
        settings,
        image_geometric_invariance,
        set_similar_images_sub_available_geometric_invariance,
        get_similar_images_sub_geometric_invariance_index,
        set_similar_images_sub_geometric_invariance_value
    );
    set_combo_box!(
        settings,
        biggest_files_method,
        set_biggest_files_sub_method,
        get_biggest_files_sub_method_index,
        set_biggest_files_sub_method_value
    );
    set_combo_box!(
        settings,
        duplicates_check_method,
        set_duplicates_sub_check_method,
        get_duplicates_sub_check_method_index,
        set_duplicates_sub_check_method_value
    );
    set_combo_box!(
        settings,
        duplicates_hash_type,
        set_duplicates_sub_available_hash_type,
        get_duplicates_sub_available_hash_type_index,
        set_duplicates_sub_available_hash_type_value
    );
    set_combo_box!(
        settings,
        audio_check_type,
        set_similar_music_sub_audio_check_type,
        get_similar_music_sub_audio_check_type_index,
        set_similar_music_sub_audio_check_type_value
    );
    set_combo_box!(
        settings,
        video_optimizer_crop_type,
        set_video_optimizer_sub_crop_type,
        get_video_optimizer_sub_crop_type_index,
        set_video_optimizer_sub_crop_type_value
    );
    set_combo_box!(
        settings,
        video_optimizer_mode,
        set_video_optimizer_sub_mode,
        get_video_optimizer_sub_mode_index,
        set_video_optimizer_sub_mode_value
    );
    set_combo_box!(
        settings,
        video_optimizer_video_codec,
        set_video_optimizer_sub_video_codec_config,
        get_video_optimizer_sub_video_codec_index,
        set_video_optimizer_sub_video_codec_value
    );
    set_combo_box!(
        settings,
        video_optimizer_noise_reduction,
        set_video_optimizer_sub_noise_reduction,
        get_video_optimizer_sub_noise_reduction_index,
        set_video_optimizer_sub_noise_reduction_value
    );
    settings.set_similar_videos_visual_preset_names(VecModel::from_slice(&StringComboBoxItems::get_display_names(
        similar_videos_visual_preset,
    )));
    settings.set_similar_videos_audio_preset_names(VecModel::from_slice(&StringComboBoxItems::get_display_names(
        similar_videos_audio_preset,
    )));
}
