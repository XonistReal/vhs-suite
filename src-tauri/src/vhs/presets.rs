use super::settings::VhsEditSettings;
use ntsc_rs::settings::SettingsBlock;
use ntsc_rs::settings::standard::{
    ChromaDemodulationFilter, FbmNoiseSettings, FilterType, HeadSwitchingSettings,
    NtscEffect, RingingSettings, TrackingNoiseSettings, UseField, VHSEdgeWaveSettings,
    VHSSettings, VHSSharpenSettings, VHSTapeSpeed,
};

#[derive(Debug, Clone)]
pub struct VhsPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub effect: NtscEffect,
}

fn enabled_block<T>(settings: T) -> SettingsBlock<T> {
    SettingsBlock {
        enabled: true,
        settings,
    }
}

fn base_vhs(tape_speed: VHSTapeSpeed) -> NtscEffect {
    let mut effect = NtscEffect::default();
    effect.vhs_settings = enabled_block(VHSSettings {
        tape_speed,
        ..Default::default()
    });
    effect.head_switching = enabled_block(HeadSwitchingSettings {
        height: 12,
        offset: 4,
        horiz_shift: -8.0,
        ..Default::default()
    });
    effect.tracking_noise = enabled_block(TrackingNoiseSettings {
        height: 5,
        wave_intensity: 6.0,
        snow_intensity: 0.0,
        snow_anisotropy: 0.0,
        noise_intensity: 0.03,
    });
    effect
}

pub fn all_presets() -> Vec<VhsPreset> {
    vec![
        VhsPreset {
            id: "custom",
            name: "Custom",
            description: "Your manually tuned settings — edits from any preset land here.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::SP);
                e
            },
        },
        VhsPreset {
            id: "none",
            name: "None",
            description: "No VHS effect — compression and conversion only.",
            effect: NtscEffect::default(), // unused when disabled
        },
        VhsPreset {
            id: "broadcast_ntsc",
            name: "Broadcast NTSC",
            description: "Composite TV signal without tape degradation.",
            effect: {
                let mut e = NtscEffect::default();
                e.vhs_settings.enabled = false;
                e.composite_sharpening = 0.8;
                e.luma_smear = 0.35;
                e.snow_intensity = 0.0001;
                e
            },
        },
        VhsPreset {
            id: "home_vcr_sp",
            name: "Home VCR (SP)",
            description: "Standard-play VHS from a home recorder — the classic look.",
            effect: base_vhs(VHSTapeSpeed::SP),
        },
        VhsPreset {
            id: "long_play_lp",
            name: "Long Play (LP)",
            description: "LP mode — softer detail and reduced horizontal resolution.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::LP);
                e.luma_smear = 0.65;
                e.composite_sharpening = 0.6;
                e
            },
        },
        VhsPreset {
            id: "extended_play_ep",
            name: "Extended Play (EP/SLP)",
            description: "Worst tape speed — heavy blur, tracking artifacts, muddy color.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::EP);
                e.luma_smear = 0.85;
                e.composite_sharpening = 0.4;
                e.tracking_noise.settings.wave_intensity = 12.0;
                e.tracking_noise.settings.noise_intensity = 0.08;
                e.vhs_settings.settings.chroma_loss = 0.00005;
                e
            },
        },
        VhsPreset {
            id: "camcorder_87",
            name: "Camcorder '87",
            description: "Handheld VHS-C feel — edge wobble, autofocus hunting, tracking drift.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::SP);
                e.vhs_settings.settings.edge_wave = enabled_block(VHSEdgeWaveSettings {
                    intensity: 0.8,
                    speed: 10.0,
                    frequency: 0.06,
                    detail: 5,
                });
                e.tracking_noise.settings.wave_intensity = 10.0;
                e.tracking_noise.settings.height = 8;
                e.chroma_phase_noise_intensity = 0.02;
                e
            },
        },
        VhsPreset {
            id: "rental_store",
            name: "Rental Store Copy",
            description: "Third-generation dub — heavy noise, chroma bleed, worn tape.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::LP);
                e.snow_intensity = 0.001;
                e.snow_anisotropy = 0.53;
                e.vhs_settings.settings.chroma_loss = 0.00002;
                e.composite_noise.settings.intensity = 0.12;
                e.chroma_noise.settings.intensity = 0.15;
                e.luma_smear = 0.7;
                e.ringing = enabled_block(RingingSettings {
                    frequency: 0.73,
                    power: 3.0,
                    intensity: 0.15,
                });
                e
            },
        },
        VhsPreset {
            id: "svhs",
            name: "S-VHS",
            description: "Super VHS — sharper Y/C separation, less chroma smear.",
            effect: {
                let mut e = NtscEffect::default();
                e.vhs_settings = enabled_block(VHSSettings {
                    tape_speed: VHSTapeSpeed::SP,
                    chroma_loss: 0.0,
                    sharpen: enabled_block(VHSSharpenSettings {
                        intensity: 0.55,
                        frequency: 1.2,
                    }),
                    edge_wave: Default::default(),
                });
                e.luma_smear = 0.15;
                e.composite_sharpening = 1.2;
                e.chroma_vert_blend = false;
                e.chroma_demodulation = ChromaDemodulationFilter::TwoLineComb;
                e.filter_type = FilterType::Butterworth;
                e.snow_intensity = 0.00005;
                e
            },
        },
        VhsPreset {
            id: "crt_tv",
            name: "CRT Television",
            description: "VHS played on a tube TV — scanlines, phosphor bleed, overscan feel.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::SP);
                e.use_field = UseField::InterleavedUpper;
                e.luma_smear = 0.55;
                e.composite_sharpening = 0.9;
                e.ringing = enabled_block(RingingSettings {
                    frequency: 0.5,
                    power: 2.5,
                    intensity: 0.08,
                });
                e.snow_intensity = 0.0003;
                e
            },
        },
        VhsPreset {
            id: "tracking_error",
            name: "Tracking Error",
            description: "Misaligned heads — rolling bars, snow bands, horizontal jitter.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::SP);
                e.tracking_noise = enabled_block(TrackingNoiseSettings {
                    height: 40,
                    wave_intensity: 20.0,
                    snow_intensity: 0.06,
                    snow_anisotropy: 0.4,
                    noise_intensity: 0.35,
                });
                e.vhs_settings.settings.edge_wave = enabled_block(VHSEdgeWaveSettings {
                    intensity: 1.5,
                    speed: 6.0,
                    frequency: 0.04,
                    detail: 3,
                });
                e.head_switching.settings.height = 18;
                e
            },
        },
        VhsPreset {
            id: "worn_tape",
            name: "Worn Tape",
            description: "Aged cassette — dropout, chroma loss, heavy static.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::LP);
                e.snow_intensity = 0.002;
                e.vhs_settings.settings.chroma_loss = 0.00008;
                e.composite_noise = enabled_block(FbmNoiseSettings {
                    frequency: 0.3,
                    intensity: 0.08,
                    detail: 3,
                });
                e.luma_noise.settings.intensity = 0.04;
                e.chroma_phase_noise_intensity = 0.025;
                e.luma_smear = 0.75;
                e
            },
        },
        VhsPreset {
            id: "hi8_style",
            name: "Hi8 Style",
            description: "Higher-bandwidth 8mm analog — cleaner than VHS, still warm.",
            effect: {
                let mut e = NtscEffect::default();
                e.vhs_settings.enabled = false;
                e.luma_smear = 0.12;
                e.composite_sharpening = 1.1;
                e.filter_type = FilterType::Butterworth;
                e.chroma_demodulation = ChromaDemodulationFilter::TwoLineComb;
                e.snow_intensity = 0.00002;
                e.luma_noise = enabled_block(FbmNoiseSettings {
                    frequency: 0.08,
                    intensity: 0.005,
                    detail: 2,
                });
                e.chroma_noise = enabled_block(FbmNoiseSettings {
                    frequency: 0.03,
                    intensity: 0.04,
                    detail: 2,
                });
                e
            },
        },
        VhsPreset {
            id: "simpsonwave",
            name: "Simpsonwave",
            description: "Heavy nostalgic aesthetic — saturated, noisy, dreamy VHS.",
            effect: {
                let mut e = base_vhs(VHSTapeSpeed::LP);
                e.composite_sharpening = 1.4;
                e.luma_smear = 0.6;
                e.snow_intensity = 0.0008;
                e.chroma_noise.settings.intensity = 0.2;
                e.chroma_phase_noise_intensity = 0.015;
                e.vhs_settings.settings.edge_wave = enabled_block(VHSEdgeWaveSettings {
                    intensity: 0.5,
                    speed: 8.0,
                    frequency: 0.05,
                    detail: 4,
                });
                e.ringing = enabled_block(RingingSettings {
                    frequency: 0.6,
                    power: 3.0,
                    intensity: 0.12,
                });
                e
            },
        },
    ]
}

pub fn preset_by_id(id: &str) -> Option<NtscEffect> {
    all_presets()
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| p.effect)
}

pub fn preset_settings(id: &str) -> Option<VhsEditSettings> {
    if id == "none" {
        return Some(VhsEditSettings {
            vhs_enabled: false,
            ..Default::default()
        });
    }
    preset_by_id(id).map(|e| super::settings::edit_from_effect(&e))
}

pub fn preset_bundle(id: &str) -> Option<Result<super::ntsc_json::NtscPresetBundle, String>> {
    if id == "none" {
        let edit = VhsEditSettings {
            vhs_enabled: false,
            ..Default::default()
        };
        let effect = super::settings::effect_from_edit(&edit);
        return Some(super::ntsc_json::bundle_from_effect(&effect, Some("None".into())));
    }
    let preset = all_presets().into_iter().find(|p| p.id == id)?;
    Some(super::ntsc_json::bundle_from_effect(
        &preset.effect,
        Some(preset.name.to_string()),
    ))
}
