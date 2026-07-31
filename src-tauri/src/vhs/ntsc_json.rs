use ntsc_rs::settings::{SettingsList, SettingsBlock};
use ntsc_rs::settings::standard::{
    FbmNoiseSettings, HeadSwitchingSettings, NtscEffect, RingingSettings, TrackingNoiseSettings,
    VHSEdgeWaveSettings, VHSTapeSpeed,
};

use super::settings::{VhsEditSettings, edit_from_effect};

pub fn settings_list() -> SettingsList<NtscEffect> {
    SettingsList::new()
}

pub fn effect_to_json(effect: &NtscEffect) -> Result<String, String> {
    settings_list()
        .to_json_string(effect)
        .map_err(|e| format!("Failed to serialize NTSC-RS preset: {e}"))
}

pub fn effect_from_json(json: &str) -> Result<NtscEffect, String> {
    settings_list()
        .from_json(json)
        .map_err(|e| format!("Invalid NTSC-RS preset JSON: {e}"))
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NtscPresetBundle {
    pub settings: VhsEditSettings,
    pub ntsc_json: String,
    pub name: Option<String>,
}

pub fn bundle_from_effect(effect: &NtscEffect, name: Option<String>) -> Result<NtscPresetBundle, String> {
    Ok(NtscPresetBundle {
        settings: edit_from_effect(effect),
        ntsc_json: effect_to_json(effect)?,
        name,
    })
}

pub fn import_ntsc_json(json: &str, name: Option<String>) -> Result<NtscPresetBundle, String> {
    let effect = effect_from_json(json)?;
    bundle_from_effect(&effect, name)
}

/// Apply UI-editable fields onto a full effect without wiping imported-only fields
/// (sharpen frequency, chroma delay, filter type, mid-line head switching, etc.).
pub fn apply_edit_onto_effect(base: &NtscEffect, edit: &VhsEditSettings) -> NtscEffect {
    let mut e = base.clone();

    e.random_seed = edit.random_seed;
    e.luma_smear = edit.luma_smear;
    e.composite_sharpening = edit.composite_sharpening;
    e.snow_intensity = edit.snow_intensity;
    e.snow_anisotropy = edit.snow_anisotropy;
    e.chroma_phase_noise_intensity = edit.chroma_phase_noise;
    e.chroma_phase_error = edit.chroma_phase_error;
    e.chroma_vert_blend = edit.chroma_vert_blend;

    let mut vhs = e.vhs_settings.settings.clone();
    vhs.tape_speed = tape_speed_from_str(&edit.tape_speed);
    vhs.chroma_loss = edit.chroma_loss;
    vhs.edge_wave = SettingsBlock {
        enabled: edit.edge_wave_enabled,
        settings: VHSEdgeWaveSettings {
            intensity: edit.edge_wave_intensity,
            speed: edit.edge_wave_speed,
            frequency: if edit.edge_wave_enabled {
                vhs.edge_wave.settings.frequency
            } else {
                vhs.edge_wave.settings.frequency
            },
            detail: vhs.edge_wave.settings.detail,
        },
    };
    // Keep sharpen block from base; only ensure VHS enabled flag updates
    e.vhs_settings = SettingsBlock {
        enabled: edit.vhs_enabled,
        settings: vhs,
    };

    e.head_switching = SettingsBlock {
        enabled: edit.head_switching_enabled,
        settings: HeadSwitchingSettings {
            height: edit.head_switching_height,
            offset: e.head_switching.settings.offset,
            horiz_shift: edit.head_switching_shift,
            mid_line: e.head_switching.settings.mid_line.clone(),
        },
    };

    e.tracking_noise = SettingsBlock {
        enabled: edit.tracking_enabled,
        settings: TrackingNoiseSettings {
            height: edit.tracking_height,
            wave_intensity: edit.tracking_wave,
            snow_intensity: edit.tracking_snow,
            snow_anisotropy: e.tracking_noise.settings.snow_anisotropy,
            noise_intensity: edit.tracking_noise,
        },
    };

    e.composite_noise = SettingsBlock {
        enabled: edit.composite_noise_enabled,
        settings: FbmNoiseSettings {
            frequency: e.composite_noise.settings.frequency,
            intensity: edit.composite_noise_intensity,
            detail: e.composite_noise.settings.detail,
        },
    };

    e.luma_noise = SettingsBlock {
        enabled: edit.luma_noise_enabled,
        settings: FbmNoiseSettings {
            frequency: e.luma_noise.settings.frequency,
            intensity: edit.luma_noise_intensity,
            detail: e.luma_noise.settings.detail,
        },
    };

    e.chroma_noise = SettingsBlock {
        enabled: edit.chroma_noise_enabled,
        settings: FbmNoiseSettings {
            frequency: e.chroma_noise.settings.frequency,
            intensity: edit.chroma_noise_intensity,
            detail: e.chroma_noise.settings.detail,
        },
    };

    e.ringing = SettingsBlock {
        enabled: edit.ringing_enabled,
        settings: RingingSettings {
            frequency: edit.ringing_frequency,
            power: e.ringing.settings.power,
            intensity: edit.ringing_intensity,
        },
    };

    e
}

fn tape_speed_from_str(s: &str) -> VHSTapeSpeed {
    match s.to_uppercase().as_str() {
        "SP" => VHSTapeSpeed::SP,
        "LP" => VHSTapeSpeed::LP,
        "EP" | "SLP" => VHSTapeSpeed::EP,
        _ => VHSTapeSpeed::NONE,
    }
}

pub fn resolve_effect(ntsc_json: Option<&str>, edit: &VhsEditSettings) -> Result<NtscEffect, String> {
    if let Some(json) = ntsc_json {
        if !json.trim().is_empty() {
            let base = effect_from_json(json)?;
            return Ok(apply_edit_onto_effect(&base, edit));
        }
    }
    Ok(super::settings::effect_from_edit(edit))
}

pub fn patch_json_with_edit(ntsc_json: Option<&str>, edit: &VhsEditSettings) -> Result<String, String> {
    let effect = resolve_effect(ntsc_json, edit)?;
    effect_to_json(&effect)
}
