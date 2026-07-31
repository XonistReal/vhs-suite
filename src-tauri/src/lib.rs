mod batch;
mod compress;
mod ffmpeg_util;
mod media;
mod vhs;

use batch::{BatchController, BatchSettings, list_presets, list_supported_extensions};
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use tauri::State;
use vhs::{
    all_audio_presets, generate_preview_png_base64, import_ntsc_json, patch_json_with_edit,
    preset_bundle, preset_for_mode, AudioVhsMode, AudioVhsSettings, ColorCorrection,
    NtscPresetBundle, VhsEditSettings,
};

struct AppState {
    batch: Mutex<BatchController>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviewRequest {
    path: String,
    frame_percent: f32,
    apply_vhs: bool,
    vhs_settings: VhsEditSettings,
    color_correction: ColorCorrection,
    ntsc_json: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PatchRequest {
    ntsc_json: Option<String>,
    vhs_settings: VhsEditSettings,
}

#[tauri::command]
fn get_audio_vhs_presets() -> Vec<vhs::AudioPresetInfo> {
    all_audio_presets()
}

#[tauri::command]
fn get_audio_vhs_settings_for_mode(mode: String) -> Result<AudioVhsSettings, String> {
    let m = AudioVhsMode::from_id(&mode).ok_or_else(|| format!("Unknown audio mode: {mode}"))?;
    Ok(preset_for_mode(m))
}

#[tauri::command]
fn suggest_audio_mode_for_tape_speed(tape_speed: String) -> String {
    vhs::suggest_mode_for_tape_speed(&tape_speed)
        .as_str()
        .to_string()
}

#[tauri::command]
fn get_vhs_presets() -> Vec<batch::PresetInfo> {
    list_presets()
}

#[tauri::command]
fn get_vhs_settings_for_preset(id: String) -> Result<NtscPresetBundle, String> {
    match preset_bundle(&id) {
        Some(Ok(bundle)) => Ok(bundle),
        Some(Err(e)) => Err(e),
        None => Err(format!("Unknown preset: {id}")),
    }
}

#[tauri::command]
fn import_ntsc_preset_json(json: String, name: Option<String>) -> Result<NtscPresetBundle, String> {
    import_ntsc_json(&json, name)
}

#[tauri::command]
fn import_ntsc_preset_file(path: String) -> Result<NtscPresetBundle, String> {
    let json = fs::read_to_string(&path).map_err(|e| format!("Could not read preset: {e}"))?;
    let name = Path::new(&path)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string());
    import_ntsc_json(&json, name)
}

#[tauri::command]
fn export_ntsc_preset_json(request: PatchRequest) -> Result<String, String> {
    patch_json_with_edit(request.ntsc_json.as_deref(), &request.vhs_settings)
}

#[tauri::command]
fn save_ntsc_preset_file(path: String, request: PatchRequest) -> Result<(), String> {
    let json = patch_json_with_edit(request.ntsc_json.as_deref(), &request.vhs_settings)?;
    fs::write(&path, json).map_err(|e| format!("Could not save preset: {e}"))
}

#[tauri::command]
fn patch_vhs_settings(request: PatchRequest) -> Result<NtscPresetBundle, String> {
    let json = patch_json_with_edit(request.ntsc_json.as_deref(), &request.vhs_settings)?;
    import_ntsc_json(&json, Some("Custom".into()))
}

#[tauri::command]
fn generate_preview(request: PreviewRequest) -> Result<String, String> {
    generate_preview_png_base64(
        Path::new(&request.path),
        request.frame_percent,
        request.apply_vhs,
        &request.vhs_settings,
        &request.color_correction,
        request.ntsc_json.as_deref(),
    )
}

#[tauri::command]
fn get_supported_extensions() -> Vec<String> {
    list_supported_extensions()
}

#[tauri::command]
fn start_batch(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    settings: BatchSettings,
) -> Result<(), String> {
    let controller = state.batch.lock().map_err(|e| e.to_string())?;
    controller.start(app, settings)
}

#[tauri::command]
fn cancel_batch(state: State<'_, AppState>) -> Result<(), String> {
    let controller = state.batch.lock().map_err(|e| e.to_string())?;
    controller.cancel();
    Ok(())
}

#[tauri::command]
fn is_batch_running(state: State<'_, AppState>) -> Result<bool, String> {
    let controller = state.batch.lock().map_err(|e| e.to_string())?;
    Ok(controller.is_running())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            batch: Mutex::new(BatchController::new()),
        })
        .invoke_handler(tauri::generate_handler![
            get_vhs_presets,
            get_vhs_settings_for_preset,
            get_audio_vhs_presets,
            get_audio_vhs_settings_for_mode,
            suggest_audio_mode_for_tape_speed,
            import_ntsc_preset_json,
            import_ntsc_preset_file,
            export_ntsc_preset_json,
            save_ntsc_preset_file,
            patch_vhs_settings,
            generate_preview,
            get_supported_extensions,
            start_batch,
            cancel_batch,
            is_batch_running,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
