use ntsc_rs::settings::SettingsBlock;
use ntsc_rs::settings::standard::{
    FbmNoiseSettings, HeadSwitchingSettings, NtscEffect, RingingSettings, TrackingNoiseSettings,
    VHSEdgeWaveSettings, VHSSettings, VHSTapeSpeed,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorCorrection {
    /// -1 to 1
    pub brightness: f32,
    /// 0.5 to 2
    pub contrast: f32,
    /// 0 to 2
    pub saturation: f32,
    /// -1 cool to 1 warm
    pub warmth: f32,
    /// 0.5 to 2
    pub gamma: f32,
    /// -1 green to 1 magenta
    pub tint: f32,
    /// 0 to 1 — lifts blacks for worn tape look
    pub faded_blacks: f32,
    /// CRT RGB phosphor mask (public/RGB.png) multiply
    pub crt_mask_enabled: bool,
    /// Size of one RGB triad tile in pixels. Smaller = more repeated triads.
    pub crt_mask_scale: f32,
    /// 0 = off blend, 1 = full channel multiply
    pub crt_mask_strength: f32,
}

impl Default for ColorCorrection {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            warmth: 0.0,
            gamma: 1.0,
            tint: 0.0,
            faded_blacks: 0.0,
            crt_mask_enabled: false,
            // Tile width in image pixels for one full RGB.png (2000px source).
            // ~6–12px ≈ fine CRT phosphors on SD/HD frames.
            crt_mask_scale: 8.0,
            crt_mask_strength: 1.0,
        }
    }
}

impl ColorCorrection {
    pub fn is_identity(&self) -> bool {
        self.brightness.abs() < 0.001
            && (self.contrast - 1.0).abs() < 0.001
            && (self.saturation - 1.0).abs() < 0.001
            && self.warmth.abs() < 0.001
            && (self.gamma - 1.0).abs() < 0.001
            && self.tint.abs() < 0.001
            && self.faded_blacks.abs() < 0.001
            && !self.crt_mask_enabled
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VhsEditSettings {
    pub luma_smear: f32,
    pub composite_sharpening: f32,
    pub snow_intensity: f32,
    pub snow_anisotropy: f32,
    pub chroma_phase_noise: f32,
    pub chroma_phase_error: f32,

    pub vhs_enabled: bool,
    /// SP, LP, EP, or NONE
    pub tape_speed: String,
    pub chroma_loss: f32,

    pub edge_wave_enabled: bool,
    pub edge_wave_intensity: f32,
    pub edge_wave_speed: f32,

    pub head_switching_enabled: bool,
    pub head_switching_height: i32,
    pub head_switching_shift: f32,

    pub tracking_enabled: bool,
    pub tracking_height: i32,
    pub tracking_wave: f32,
    pub tracking_noise: f32,
    pub tracking_snow: f32,

    pub composite_noise_enabled: bool,
    pub composite_noise_intensity: f32,

    pub luma_noise_enabled: bool,
    pub luma_noise_intensity: f32,

    pub chroma_noise_enabled: bool,
    pub chroma_noise_intensity: f32,

    pub ringing_enabled: bool,
    pub ringing_intensity: f32,
    pub ringing_frequency: f32,

    pub chroma_vert_blend: bool,
    pub random_seed: i32,
}

impl Default for VhsEditSettings {
    fn default() -> Self {
        Self {
            luma_smear: 0.5,
            composite_sharpening: 1.0,
            snow_intensity: 0.00025,
            snow_anisotropy: 0.5,
            chroma_phase_noise: 0.001,
            chroma_phase_error: 0.0,
            vhs_enabled: true,
            tape_speed: "SP".to_string(),
            chroma_loss: 0.000025,
            edge_wave_enabled: false,
            edge_wave_intensity: 0.5,
            edge_wave_speed: 4.0,
            head_switching_enabled: true,
            head_switching_height: 12,
            head_switching_shift: -8.0,
            tracking_enabled: true,
            tracking_height: 5,
            tracking_wave: 6.0,
            tracking_noise: 0.03,
            tracking_snow: 0.0,
            composite_noise_enabled: true,
            composite_noise_intensity: 0.05,
            luma_noise_enabled: true,
            luma_noise_intensity: 0.01,
            chroma_noise_enabled: true,
            chroma_noise_intensity: 0.1,
            ringing_enabled: false,
            ringing_intensity: 0.08,
            ringing_frequency: 0.45,
            chroma_vert_blend: true,
            random_seed: 0,
        }
    }
}

fn enabled_block<T>(settings: T) -> SettingsBlock<T> {
    SettingsBlock {
        enabled: true,
        settings,
    }
}

fn tape_speed_from_str(s: &str) -> VHSTapeSpeed {
    match s.to_uppercase().as_str() {
        "SP" => VHSTapeSpeed::SP,
        "LP" => VHSTapeSpeed::LP,
        "EP" | "SLP" => VHSTapeSpeed::EP,
        _ => VHSTapeSpeed::NONE,
    }
}

fn tape_speed_to_str(s: VHSTapeSpeed) -> String {
    match s {
        VHSTapeSpeed::SP => "SP".to_string(),
        VHSTapeSpeed::LP => "LP".to_string(),
        VHSTapeSpeed::EP => "EP".to_string(),
        VHSTapeSpeed::NONE => "NONE".to_string(),
    }
}

pub fn effect_from_edit(edit: &VhsEditSettings) -> NtscEffect {
    let mut e = NtscEffect::default();

    e.random_seed = edit.random_seed;
    e.luma_smear = edit.luma_smear;
    e.composite_sharpening = edit.composite_sharpening;
    e.snow_intensity = edit.snow_intensity;
    e.snow_anisotropy = edit.snow_anisotropy;
    e.chroma_phase_noise_intensity = edit.chroma_phase_noise;
    e.chroma_phase_error = edit.chroma_phase_error;
    e.chroma_vert_blend = edit.chroma_vert_blend;

    e.vhs_settings = if edit.vhs_enabled {
        enabled_block(VHSSettings {
            tape_speed: tape_speed_from_str(&edit.tape_speed),
            chroma_loss: edit.chroma_loss,
            edge_wave: if edit.edge_wave_enabled {
                enabled_block(VHSEdgeWaveSettings {
                    intensity: edit.edge_wave_intensity,
                    speed: edit.edge_wave_speed,
                    frequency: 0.05,
                    detail: 3,
                })
            } else {
                SettingsBlock {
                    enabled: false,
                    settings: Default::default(),
                }
            },
            ..Default::default()
        })
    } else {
        SettingsBlock {
            enabled: false,
            settings: Default::default(),
        }
    };

    e.head_switching = if edit.head_switching_enabled {
        enabled_block(HeadSwitchingSettings {
            height: edit.head_switching_height,
            offset: 4,
            horiz_shift: edit.head_switching_shift,
            ..Default::default()
        })
    } else {
        SettingsBlock {
            enabled: false,
            settings: Default::default(),
        }
    };

    e.tracking_noise = if edit.tracking_enabled {
        enabled_block(TrackingNoiseSettings {
            height: edit.tracking_height,
            wave_intensity: edit.tracking_wave,
            snow_intensity: edit.tracking_snow,
            snow_anisotropy: 0.25,
            noise_intensity: edit.tracking_noise,
        })
    } else {
        SettingsBlock {
            enabled: false,
            settings: Default::default(),
        }
    };

    e.composite_noise = if edit.composite_noise_enabled {
        enabled_block(FbmNoiseSettings {
            frequency: 0.5,
            intensity: edit.composite_noise_intensity,
            detail: 2,
        })
    } else {
        SettingsBlock {
            enabled: false,
            settings: FbmNoiseSettings {
                frequency: 0.5,
                intensity: 0.0,
                detail: 1,
            },
        }
    };

    e.luma_noise = if edit.luma_noise_enabled {
        enabled_block(FbmNoiseSettings {
            frequency: 0.5,
            intensity: edit.luma_noise_intensity,
            detail: 1,
        })
    } else {
        SettingsBlock {
            enabled: false,
            settings: FbmNoiseSettings {
                frequency: 0.5,
                intensity: 0.0,
                detail: 1,
            },
        }
    };

    e.chroma_noise = if edit.chroma_noise_enabled {
        enabled_block(FbmNoiseSettings {
            frequency: 0.05,
            intensity: edit.chroma_noise_intensity,
            detail: 2,
        })
    } else {
        SettingsBlock {
            enabled: false,
            settings: FbmNoiseSettings {
                frequency: 0.5,
                intensity: 0.0,
                detail: 1,
            },
        }
    };

    e.ringing = if edit.ringing_enabled {
        enabled_block(RingingSettings {
            frequency: edit.ringing_frequency,
            power: 3.0,
            intensity: edit.ringing_intensity,
        })
    } else {
        SettingsBlock {
            enabled: false,
            settings: Default::default(),
        }
    };

    e
}

pub fn edit_from_effect(effect: &NtscEffect) -> VhsEditSettings {
    VhsEditSettings {
        luma_smear: effect.luma_smear,
        composite_sharpening: effect.composite_sharpening,
        snow_intensity: effect.snow_intensity,
        snow_anisotropy: effect.snow_anisotropy,
        chroma_phase_noise: effect.chroma_phase_noise_intensity,
        chroma_phase_error: effect.chroma_phase_error,
        vhs_enabled: effect.vhs_settings.enabled,
        tape_speed: tape_speed_to_str(effect.vhs_settings.settings.tape_speed),
        chroma_loss: effect.vhs_settings.settings.chroma_loss,
        edge_wave_enabled: effect.vhs_settings.settings.edge_wave.enabled,
        edge_wave_intensity: effect.vhs_settings.settings.edge_wave.settings.intensity,
        edge_wave_speed: effect.vhs_settings.settings.edge_wave.settings.speed,
        head_switching_enabled: effect.head_switching.enabled,
        head_switching_height: effect.head_switching.settings.height,
        head_switching_shift: effect.head_switching.settings.horiz_shift,
        tracking_enabled: effect.tracking_noise.enabled,
        tracking_height: effect.tracking_noise.settings.height,
        tracking_wave: effect.tracking_noise.settings.wave_intensity,
        tracking_noise: effect.tracking_noise.settings.noise_intensity,
        tracking_snow: effect.tracking_noise.settings.snow_intensity,
        composite_noise_enabled: effect.composite_noise.enabled,
        composite_noise_intensity: effect.composite_noise.settings.intensity,
        luma_noise_enabled: effect.luma_noise.enabled,
        luma_noise_intensity: effect.luma_noise.settings.intensity,
        chroma_noise_enabled: effect.chroma_noise.enabled,
        chroma_noise_intensity: effect.chroma_noise.settings.intensity,
        ringing_enabled: effect.ringing.enabled,
        ringing_intensity: effect.ringing.settings.intensity,
        ringing_frequency: effect.ringing.settings.frequency,
        chroma_vert_blend: effect.chroma_vert_blend,
        random_seed: effect.random_seed,
    }
}
