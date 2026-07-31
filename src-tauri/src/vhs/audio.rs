//! VHS / VCR audio degradation modeled from published linear vs Hi-Fi AFM specs.
//!
//! Signal-stage layout (preamp → wear → comp → 2-band sat → LPF → wow → noise →
//! flutter → optional mono) is informed by publicly documented concepts from the
//! VHS Audio Degradation Suite (James Peck / Reaktor) — implementation is original
//! FFmpeg filter graphs; no proprietary samples or reverse-engineered DSP.

use serde::{Deserialize, Serialize};

/// Named audio path / wear state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioVhsMode {
    Off,
    HifiClean,
    HifiWorn,
    LinearSp,
    LinearLp,
    LinearEp,
    RentalDub,
    Custom,
}

impl AudioVhsMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::HifiClean => "hifi_clean",
            Self::HifiWorn => "hifi_worn",
            Self::LinearSp => "linear_sp",
            Self::LinearLp => "linear_lp",
            Self::LinearEp => "linear_ep",
            Self::RentalDub => "rental_dub",
            Self::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "off" => Self::Off,
            "hifi_clean" => Self::HifiClean,
            "hifi_worn" => Self::HifiWorn,
            "linear_sp" => Self::LinearSp,
            "linear_lp" => Self::LinearLp,
            "linear_ep" => Self::LinearEp,
            "rental_dub" => Self::RentalDub,
            "custom" => Self::Custom,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioVhsSettings {
    pub mode: AudioVhsMode,
    /// Slow transport wow depth (0–1). Maps to FFmpeg vibrato depth.
    pub wow: f32,
    /// Faster flutter depth (0–1).
    pub flutter: f32,
    pub wow_rate_hz: f32,
    pub flutter_rate_hz: f32,
    /// Pink-ish tape hiss mix level (0–1).
    pub hiss: f32,
    /// 60 Hz hum mix level (0–1).
    pub hum: f32,
    /// Sparse crackle mix level (0–1).
    pub crackle: f32,
    /// Tape wear / slew-like HF loss + density (0–1).
    pub wear: f32,
    /// VCR input preamp drive (0–1).
    pub drive: f32,
    /// Preamp tone tilt, −1 dark … +1 bright.
    pub tone: f32,
    /// Dynamic-range squash (0–1).
    pub comp_amount: f32,
    /// Low-band saturation (0–1).
    pub lo_sat: f32,
    /// High-band saturation / generation HF crush (0–1).
    pub hi_sat: f32,
    /// Crossover for 2-band sat (Hz).
    pub sat_split_hz: f32,
    pub hi_cut_hz: f32,
    pub lo_cut_hz: f32,
    /// Light chorus amount (0–1); use sparingly on transient material.
    pub chorus: f32,
    /// Sum to mono (linear track behavior).
    pub force_mono: bool,
    /// Extra generation passes (0–3): dual wow + HF collapse.
    pub generations: u8,
}

impl Default for AudioVhsSettings {
    fn default() -> Self {
        preset_for_mode(AudioVhsMode::Off)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioPresetInfo {
    pub id: String,
    pub name: String,
    pub description: String,
}

pub fn all_audio_presets() -> Vec<AudioPresetInfo> {
    vec![
        AudioPresetInfo {
            id: "off".into(),
            name: "Off".into(),
            description: "Clean AAC re-encode; no VHS audio degradation.".into(),
        },
        AudioPresetInfo {
            id: "hifi_clean".into(),
            name: "Hi-Fi Clean".into(),
            description: "AFM stereo: ~20 Hz–20 kHz, tiny wow/flutter, very low hiss.".into(),
        },
        AudioPresetInfo {
            id: "hifi_worn".into(),
            name: "Hi-Fi Worn".into(),
            description: "Aged Hi-Fi: mild wow, crackle, HF saturation, compression.".into(),
        },
        AudioPresetInfo {
            id: "linear_sp".into(),
            name: "Linear SP".into(),
            description: "Edge track ~100 Hz–10 kHz, ~42 dB SNR, W&F ~0.4%.".into(),
        },
        AudioPresetInfo {
            id: "linear_lp".into(),
            name: "Linear LP".into(),
            description: "Half speed: narrower bandwidth, more hiss and wow/flutter.".into(),
        },
        AudioPresetInfo {
            id: "linear_ep".into(),
            name: "Linear EP / SLP".into(),
            description: "Slowest linear: ~4–5 kHz top end, heavy W&F and hiss.".into(),
        },
        AudioPresetInfo {
            id: "rental_dub".into(),
            name: "Rental Dub".into(),
            description: "Multi-gen: dual modulation, 2-band sat, wear, HF collapse.".into(),
        },
        AudioPresetInfo {
            id: "custom".into(),
            name: "Custom".into(),
            description: "Your edited audio degradation settings.".into(),
        },
    ]
}

pub fn preset_for_mode(mode: AudioVhsMode) -> AudioVhsSettings {
    match mode {
        AudioVhsMode::Off => AudioVhsSettings {
            mode,
            wow: 0.0,
            flutter: 0.0,
            wow_rate_hz: 0.8,
            flutter_rate_hz: 6.0,
            hiss: 0.0,
            hum: 0.0,
            crackle: 0.0,
            wear: 0.0,
            drive: 0.0,
            tone: 0.0,
            comp_amount: 0.0,
            lo_sat: 0.0,
            hi_sat: 0.0,
            sat_split_hz: 2500.0,
            hi_cut_hz: 20000.0,
            lo_cut_hz: 20.0,
            chorus: 0.0,
            force_mono: false,
            generations: 0,
        },
        // Near-CD AFM: flat response, W&F ~0.005%, SNR ~70–80 dB
        AudioVhsMode::HifiClean => AudioVhsSettings {
            mode,
            wow: 0.02,
            flutter: 0.012,
            wow_rate_hz: 0.7,
            flutter_rate_hz: 5.5,
            hiss: 0.004,
            hum: 0.0,
            crackle: 0.0,
            wear: 0.04,
            drive: 0.08,
            tone: 0.05,
            comp_amount: 0.12,
            lo_sat: 0.0,
            hi_sat: 0.04,
            sat_split_hz: 3000.0,
            hi_cut_hz: 20000.0,
            lo_cut_hz: 20.0,
            chorus: 0.0,
            force_mono: false,
            generations: 0,
        },
        AudioVhsMode::HifiWorn => AudioVhsSettings {
            mode,
            wow: 0.09,
            flutter: 0.07,
            wow_rate_hz: 0.9,
            flutter_rate_hz: 7.0,
            hiss: 0.02,
            hum: 0.025,
            crackle: 0.045,
            wear: 0.28,
            drive: 0.32,
            tone: -0.1,
            comp_amount: 0.35,
            lo_sat: 0.12,
            hi_sat: 0.28,
            sat_split_hz: 2800.0,
            hi_cut_hz: 16000.0,
            lo_cut_hz: 30.0,
            chorus: 0.05,
            force_mono: false,
            generations: 1,
        },
        // Linear SP ≈ 100 Hz–10 kHz, SNR ~42 dB, W&F ~0.3–0.4%
        AudioVhsMode::LinearSp => AudioVhsSettings {
            mode,
            wow: 0.38,
            flutter: 0.28,
            wow_rate_hz: 0.55,
            flutter_rate_hz: 8.0,
            hiss: 0.14,
            hum: 0.04,
            crackle: 0.03,
            wear: 0.22,
            drive: 0.28,
            tone: -0.15,
            comp_amount: 0.4,
            lo_sat: 0.18,
            hi_sat: 0.22,
            sat_split_hz: 2200.0,
            hi_cut_hz: 10000.0,
            lo_cut_hz: 100.0,
            chorus: 0.0,
            force_mono: true,
            generations: 0,
        },
        // LP: bandwidth roughly halved, W&F roughly tripled vs SP
        AudioVhsMode::LinearLp => AudioVhsSettings {
            mode,
            wow: 0.58,
            flutter: 0.48,
            wow_rate_hz: 0.45,
            flutter_rate_hz: 9.5,
            hiss: 0.2,
            hum: 0.055,
            crackle: 0.05,
            wear: 0.38,
            drive: 0.35,
            tone: -0.25,
            comp_amount: 0.48,
            lo_sat: 0.25,
            hi_sat: 0.35,
            sat_split_hz: 2000.0,
            hi_cut_hz: 7000.0,
            lo_cut_hz: 90.0,
            chorus: 0.0,
            force_mono: true,
            generations: 1,
        },
        // EP/SLP: ~4–5 kHz top, heavy transport artifacts
        AudioVhsMode::LinearEp => AudioVhsSettings {
            mode,
            wow: 0.82,
            flutter: 0.72,
            wow_rate_hz: 0.4,
            flutter_rate_hz: 11.0,
            hiss: 0.28,
            hum: 0.07,
            crackle: 0.08,
            wear: 0.55,
            drive: 0.42,
            tone: -0.35,
            comp_amount: 0.55,
            lo_sat: 0.32,
            hi_sat: 0.45,
            sat_split_hz: 1800.0,
            hi_cut_hz: 4500.0,
            lo_cut_hz: 80.0,
            chorus: 0.0,
            force_mono: true,
            generations: 1,
        },
        // Multi-generation rental / home dub character
        AudioVhsMode::RentalDub => AudioVhsSettings {
            mode,
            wow: 0.45,
            flutter: 0.4,
            wow_rate_hz: 0.65,
            flutter_rate_hz: 8.5,
            hiss: 0.16,
            hum: 0.05,
            crackle: 0.09,
            wear: 0.55,
            drive: 0.48,
            tone: -0.2,
            comp_amount: 0.5,
            lo_sat: 0.3,
            hi_sat: 0.55,
            sat_split_hz: 2500.0,
            hi_cut_hz: 7000.0,
            lo_cut_hz: 70.0,
            chorus: 0.12,
            force_mono: false,
            generations: 2,
        },
        AudioVhsMode::Custom => {
            let mut s = preset_for_mode(AudioVhsMode::HifiWorn);
            s.mode = AudioVhsMode::Custom;
            s
        }
    }
}

/// Suggest an audio mode from video tape-speed vibe (SP/LP/EP).
pub fn suggest_mode_for_tape_speed(tape_speed: &str) -> AudioVhsMode {
    match tape_speed.to_ascii_uppercase().as_str() {
        "LP" => AudioVhsMode::LinearLp,
        "EP" | "SLP" => AudioVhsMode::LinearEp,
        "NONE" => AudioVhsMode::Off,
        _ => AudioVhsMode::LinearSp, // SP and unknown
    }
}

pub fn is_enabled(settings: &AudioVhsSettings) -> bool {
    !matches!(settings.mode, AudioVhsMode::Off)
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn fmt_f(v: f32) -> String {
    format!("{:.4}", v)
}

/// Build a `filter_complex` graph that ends in labeled pad `[aout]`.
/// `audio_in` is e.g. `0:a:0` or `1:a:0`.
pub fn build_filter_complex(settings: &AudioVhsSettings, audio_in: &str) -> Option<String> {
    if !is_enabled(settings) {
        return None;
    }

    let mut parts: Vec<String> = Vec::new();
    let mut cur = "a0".to_string();

    // Normalize to stereo float @ 48 kHz for consistent processing.
    parts.push(format!(
        "[{audio_in}]aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo[{cur}]"
    ));

    // Optional light chorus (early, as in documented Degression-style chains).
    if settings.chorus > 0.01 {
        let next = "a1".to_string();
        let c = clamp01(settings.chorus);
        let delays = 40.0 + c * 35.0;
        let depth = 0.15 + c * 0.35;
        let speeds = 0.2 + c * 0.4;
        parts.push(format!(
            "[{cur}]chorus=0.5:0.9:{delays}:{depth}:{speeds}:2[{next}]"
        ));
        cur = next;
    }

    // VCR preamp: tone tilt + drive soft-clip.
    {
        let next = "a2".to_string();
        let drive = clamp01(settings.drive);
        let tone = settings.tone.clamp(-1.0, 1.0);
        let bass_g = -tone * 3.0;
        let treble_g = tone * 3.0;
        let gain = 1.0 + drive * 4.0;
        // asoftclip `param` is hard-limited to [0.01, 3] in FFmpeg.
        let clip = (1.0 + drive * 1.8).clamp(0.01, 3.0);
        parts.push(format!(
            "[{cur}]volume={g},bass=g={bass}:f=120,treble=g={treb}:f=6500,asoftclip=type=tanh:param={clip}[{next}]",
            g = fmt_f(gain),
            bass = fmt_f(bass_g),
            treb = fmt_f(treble_g),
            clip = fmt_f(clip),
        ));
        cur = next;
    }

    // Wear: HF loss + soft density (compand-ish).
    if settings.wear > 0.01 {
        let next = "a3".to_string();
        let w = clamp01(settings.wear);
        let wear_cut = 18000.0 - w * 11000.0;
        let attack = 0.3 + w * 0.5;
        parts.push(format!(
            "[{cur}]lowpass=f={cut}:poles=2,acompressor=threshold=-18dB:ratio={ratio}:attack=20:release=200:makeup=2[{next}]",
            cut = fmt_f(wear_cut),
            ratio = fmt_f(1.5 + attack),
        ));
        cur = next;
    }

    // Compressor (VCR AGC / limited dynamic range).
    if settings.comp_amount > 0.01 {
        let next = "a4".to_string();
        let c = clamp01(settings.comp_amount);
        let ratio = 1.5 + c * 6.0;
        let thresh = -12.0 - c * 14.0;
        parts.push(format!(
            "[{cur}]acompressor=threshold={th}dB:ratio={ratio}:attack=15:release=180:makeup={mu}[{next}]",
            th = fmt_f(thresh),
            ratio = fmt_f(ratio),
            mu = fmt_f(1.0 + c * 3.0),
        ));
        cur = next;
    }

    // 2-band saturator (generation HF crush character).
    let gens = settings.generations.min(3) as f32;
    let hi_sat = clamp01(settings.hi_sat + gens * 0.12);
    let lo_sat = clamp01(settings.lo_sat + gens * 0.05);
    if hi_sat > 0.01 || lo_sat > 0.01 {
        let split = settings.sat_split_hz.clamp(400.0, 8000.0);
        let lo_param = (1.0 + lo_sat * 1.8).clamp(0.01, 3.0);
        let hi_param = (1.0 + hi_sat * 1.8).clamp(0.01, 3.0);
        parts.push(format!(
            "[{cur}]asplit=2[alo][ahi];\
[alo]lowpass=f={split},asoftclip=type=tanh:param={lo_p},volume={lo_v}[alo2];\
[ahi]highpass=f={split},asoftclip=type=tanh:param={hi_p},volume={hi_v}[ahi2];\
[alo2][ahi2]amix=inputs=2:normalize=0[a5]",
            split = fmt_f(split),
            lo_p = fmt_f(lo_param),
            hi_p = fmt_f(hi_param),
            lo_v = fmt_f(1.0 - lo_sat * 0.15),
            hi_v = fmt_f(1.0 - hi_sat * 0.25),
        ));
        cur = "a5".to_string();
    }

    // Tape band-limit (linear track or generation LPF).
    {
        let next = "a6".to_string();
        let mut hi = settings.hi_cut_hz.clamp(2000.0, 20000.0);
        // Extra generation HF collapse toward ~7 kHz character.
        if gens > 0.0 {
            hi = (hi * (1.0 - gens * 0.12)).max(3500.0);
        }
        let lo = settings.lo_cut_hz.clamp(20.0, 400.0);
        parts.push(format!(
            "[{cur}]highpass=f={lo}:poles=1,lowpass=f={hi}:poles=2[{next}]",
            lo = fmt_f(lo),
            hi = fmt_f(hi),
        ));
        cur = next;
    }

    // Primary wow (slow sine vibrato).
    if settings.wow > 0.005 {
        let next = "a7".to_string();
        let depth = (clamp01(settings.wow) * 0.55).clamp(0.0, 0.95);
        let rate = settings.wow_rate_hz.clamp(0.1, 4.0);
        parts.push(format!(
            "[{cur}]vibrato=f={rate}:d={depth}[{next}]",
            rate = fmt_f(rate),
            depth = fmt_f(depth),
        ));
        cur = next;
    }

    // Mix procedural hum / hiss / crackle (no proprietary samples).
    let hiss = clamp01(settings.hiss);
    let hum = clamp01(settings.hum);
    let crackle = clamp01(settings.crackle);
    if hiss > 0.001 || hum > 0.001 || crackle > 0.001 {
        let mut mix_inputs = vec![cur.clone()];
        let mut n = 1;

        if hum > 0.001 {
            // 60 Hz + mild 180 Hz harmonic.
            parts.push(format!(
                "sine=frequency=60:sample_rate=48000:duration=3600,volume={v},aformat=sample_fmts=fltp:channel_layouts=stereo[hum]",
                v = fmt_f(hum * 0.08),
            ));
            parts.push(
                "sine=frequency=180:sample_rate=48000:duration=3600,volume=0.35,aformat=sample_fmts=fltp:channel_layouts=stereo[hum3]"
                    .to_string(),
            );
            parts.push(format!(
                "[hum][hum3]amix=inputs=2:duration=first:normalize=0,volume={v}[humm]",
                v = fmt_f(1.0),
            ));
            mix_inputs.push("humm".into());
            n += 1;
        }

        if hiss > 0.001 {
            parts.push(format!(
                "anoisesrc=color=pink:sample_rate=48000:amplitude={amp}:duration=3600,aformat=channel_layouts=stereo,highpass=f=800,lowpass=f=12000[hiss]",
                amp = fmt_f(hiss * 0.045),
            ));
            mix_inputs.push("hiss".into());
            n += 1;
        }

        if crackle > 0.001 {
            // Sparse white bursts via gated noise.
            parts.push(format!(
                "anoisesrc=color=white:sample_rate=48000:amplitude={amp}:duration=3600,aformat=channel_layouts=stereo,highpass=f=2000,apulsator=mode=sine:hz=2.7:amount={amt}[crackle]",
                amp = fmt_f(crackle * 0.09),
                amt = fmt_f(0.7 + crackle * 0.25),
            ));
            mix_inputs.push("crackle".into());
            n += 1;
        }

        let labels: String = mix_inputs
            .iter()
            .map(|l| format!("[{l}]"))
            .collect();
        parts.push(format!(
            "{labels}amix=inputs={n}:duration=first:dropout_transition=0:normalize=0[a8]"
        ));
        cur = "a8".to_string();
    }

    // Primary flutter (faster vibrato).
    if settings.flutter > 0.005 {
        let next = "a9".to_string();
        let depth = (clamp01(settings.flutter) * 0.4).clamp(0.0, 0.9);
        let rate = settings.flutter_rate_hz.clamp(2.0, 25.0);
        parts.push(format!(
            "[{cur}]vibrato=f={rate}:d={depth}[{next}]",
            rate = fmt_f(rate),
            depth = fmt_f(depth),
        ));
        cur = next;
    }

    // Second wow/flutter stage for multi-generation dubs.
    if gens >= 1.0 {
        let next = "a10".to_string();
        let d1 = (0.08 + gens * 0.06).clamp(0.0, 0.5);
        parts.push(format!(
            "[{cur}]vibrato=f={rate}:d={d1}[a10a];[a10a]vibrato=f={fr}:d={d2}[{next}]",
            rate = fmt_f(0.35 + gens * 0.15),
            d1 = fmt_f(d1),
            fr = fmt_f(6.0 + gens * 2.5),
            d2 = fmt_f((0.05 + gens * 0.05).clamp(0.0, 0.4)),
        ));
        cur = next;
    }

    // Linear mono sum, then back to stereo for AAC mux consistency.
    if settings.force_mono {
        let next = "a11".to_string();
        parts.push(format!(
            "[{cur}]pan=mono|c0=0.5*c0+0.5*c1,aformat=channel_layouts=stereo[{next}]"
        ));
        cur = next;
    }

    // Final normalize / soft limit so drive+noise don't clip the AAC encode.
    parts.push(format!(
        "[{cur}]alimiter=limit=0.95:attack=5:release=50,aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo[aout]"
    ));

    Some(parts.join(";"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_builds_nothing() {
        let s = preset_for_mode(AudioVhsMode::Off);
        assert!(build_filter_complex(&s, "0:a:0").is_none());
    }

    #[test]
    fn presets_build_graphs() {
        for mode in [
            AudioVhsMode::HifiClean,
            AudioVhsMode::HifiWorn,
            AudioVhsMode::LinearSp,
            AudioVhsMode::LinearLp,
            AudioVhsMode::LinearEp,
            AudioVhsMode::RentalDub,
        ] {
            let s = preset_for_mode(mode);
            let g = build_filter_complex(&s, "1:a:0").expect("graph");
            assert!(g.contains("[aout]"), "{mode:?}");
            assert!(g.contains("vibrato") || mode == AudioVhsMode::HifiClean);
        }
    }

    #[test]
    fn tape_speed_suggestions() {
        assert_eq!(suggest_mode_for_tape_speed("SP"), AudioVhsMode::LinearSp);
        assert_eq!(suggest_mode_for_tape_speed("lp"), AudioVhsMode::LinearLp);
        assert_eq!(suggest_mode_for_tape_speed("EP"), AudioVhsMode::LinearEp);
    }

    #[test]
    fn ffmpeg_smoke_presets() {
        let ffmpeg = [
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target/release/ffmpeg.exe"),
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target/debug/ffmpeg.exe"),
            std::path::PathBuf::from("ffmpeg"),
        ]
        .into_iter()
        .find(|p| p.exists() || p == std::path::Path::new("ffmpeg"));

        let Some(ffmpeg) = ffmpeg else {
            eprintln!("skip ffmpeg smoke: ffmpeg not found");
            return;
        };

        for mode in [
            AudioVhsMode::Off,
            AudioVhsMode::HifiClean,
            AudioVhsMode::LinearSp,
            AudioVhsMode::LinearEp,
            AudioVhsMode::RentalDub,
        ] {
            let settings = preset_for_mode(mode);
            let mut cmd = std::process::Command::new(&ffmpeg);
            cmd.args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=48000:duration=0.5",
                "-f",
                "lavfi",
                "-i",
                "color=c=black:s=160x120:d=0.5:r=30",
            ]);
            if let Some(fc) = build_filter_complex(&settings, "0:a:0") {
                cmd.arg("-filter_complex").arg(&fc);
                cmd.args(["-map", "1:v:0", "-map", "[aout]"]);
            } else {
                cmd.args(["-map", "1:v:0", "-map", "0:a:0"]);
            }
            cmd.args([
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-c:a",
                "aac",
                "-t",
                "0.5",
                "-y",
                "-f",
                "mp4",
            ]);
            let out = std::env::temp_dir().join(format!("af_audio_smoke_{:?}.mp4", mode));
            cmd.arg(&out);
            let status = cmd.status().expect("spawn ffmpeg");
            assert!(
                status.success(),
                "ffmpeg failed for {:?}: {:?}",
                mode,
                status
            );
            let _ = std::fs::remove_file(out);
        }
    }
}
