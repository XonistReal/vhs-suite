mod audio;
mod color;
mod crt;
mod ntsc_json;
mod presets;
mod preview;
mod processor;
mod settings;

pub use audio::{
    all_audio_presets, build_filter_complex, preset_for_mode, suggest_mode_for_tape_speed,
    AudioPresetInfo, AudioVhsMode, AudioVhsSettings,
};
pub use color::apply_color_correction;
pub use crt::apply_crt_mask;
pub use ntsc_json::{
    NtscPresetBundle, apply_edit_onto_effect, bundle_from_effect, effect_from_json, effect_to_json,
    import_ntsc_json, patch_json_with_edit, resolve_effect,
};
pub use presets::{all_presets, preset_bundle, preset_by_id, preset_settings};
pub use preview::generate_preview_png_base64;
pub use processor::apply_vhs_to_image;
pub use settings::{ColorCorrection, VhsEditSettings, edit_from_effect, effect_from_edit};
