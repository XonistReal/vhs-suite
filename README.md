# AnalogForge

Open-source Windows desktop app for **batch image/video compression**, **format conversion**, and **physically modeled VHS / NTSC + audio emulation**.

Repo: [github.com/XonistReal/vhs-suite](https://github.com/XonistReal/vhs-suite)

Built with [Tauri 2](https://tauri.app/), React, FFmpeg, and the [ntsc-rs](https://github.com/ntsc-rs/ntsc-rs) effect engine.

![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)

## Features

- **Batch processing** — queue many files and process them in one run
- **Compression** — quality slider or target file size
- **Format conversion** — JPG, PNG, WebP, GIF, BMP, TIFF · MP4, WebM, MKV, MOV
- **VHS / NTSC emulation** — built-in presets powered by ntsc-rs
- **Import / export ntsc-rs presets** — use community `.json` presets as-is
- **Live preview** — scrub video frames and tune effects before exporting
- **Color correction** — brightness, contrast, warmth, faded blacks, and more
- **CRT RGB phosphor mask** — optional triad overlay after VHS
- **Custom editable presets** — tweak any preset and it becomes Custom while keeping unchanged values
- **VHS audio degradation** — linear SP/LP/EP and Hi-Fi AFM modes with wow/flutter, hiss, wear, and multi-gen saturation
- **Frameless desktop UI** — custom title bar with native window controls

## Requirements

- Windows 10/11
- [Node.js](https://nodejs.org/) 18+
- [Rust](https://rustup.rs/) (stable)
- FFmpeg is downloaded automatically on first video job via `ffmpeg-sidecar`

## Quick start

```bash
npm install
npm run tauri dev
```

## Production build

```bash
npm install
npm run tauri build
```

Outputs:

- `src-tauri/target/release/analog-forge.exe`
- `src-tauri/target/release/bundle/nsis/` installer
- `src-tauri/target/release/bundle/msi/` installer

## App icon

Source artwork lives in `assets/`:

| File | Use |
|------|-----|
| `assets/icon.png` | Transparent master (1024×1024) |
| `assets/icon-chromakey.png` | Solid `#00FF00` background for easy re-keying |
| `assets/icon-on-dark.png` | Same mark on dark `#0f1117` for previews/README |
| `app-icon/icon-1024.png` | Input for `npx tauri icon` |
| `src-tauri/icons/` | Generated Windows/macOS/store icons |

Regenerate bundled icons after editing the master:

```bash
python scripts/process_icon.py
npx tauri icon app-icon/icon-1024.png
```

## Using ntsc-rs presets

AnalogForge speaks the same preset JSON format as [ntsc-rs](https://ntsc.rs) (`version: 1`).

1. In the app, click **Import .json**
2. Pick a preset exported from ntsc-rs (or from the community)
3. Preview updates immediately; Process uses the full imported effect

Example preset included in the repo:

- [`examples/presets/vhs.thingy.json`](examples/presets/vhs.thingy.json)

You can also **Export** your current Custom settings as an ntsc-rs-compatible `.json`.

## VHS audio degradation

AnalogForge models the two historical VHS audio systems on export (batch encode):

| Mode | What it approximates |
|------|----------------------|
| Off | Clean AAC re-encode |
| Hi-Fi Clean / Worn | AFM stereo on the rotating drum (~20 Hz–20 kHz, very low W&F when clean) |
| Linear SP / LP / EP | Stationary edge track: progressive band-limit, hiss, wow/flutter as tape speed drops |
| Rental Dub | Multi-generation path: dual modulation, 2-band HF saturation, wear |
| Custom | Full editable chain |

Signal stages (preamp → wear → compress → 2-band sat → LPF → wow → noise → flutter → optional mono) follow publicly documented VHS / VCR behavior. Stage *layout* concepts were also informed by the published description of James Peck’s VHS Audio Degradation Suite for Reaktor; the implementation is original FFmpeg filter graphs with procedural noise (no proprietary samples).

Open the **Audio** editor tab to pick a mode or scrub parameters. Audio FX apply on Process (not yet in the live video frame preview). When “linked,” changing video tape speed (SP/LP/EP) suggests a matching linear audio mode until you edit audio manually.

## Built-in VHS presets

| Preset | Description |
|--------|-------------|
| None | Compression/conversion only |
| Custom | Your edits / imported preset |
| Broadcast NTSC | Composite TV, no tape |
| Home VCR (SP) | Classic home recording |
| Long Play (LP) | Softer LP mode |
| Extended Play (EP/SLP) | Heavy degradation |
| Camcorder '87 | Handheld VHS-C feel |
| Rental Store Copy | 3rd-gen dub |
| S-VHS | Sharper Super VHS |
| CRT Television | Tube TV playback |
| Tracking Error | Misaligned heads |
| Worn Tape | Aged cassette |
| Hi8 Style | Cleaner 8mm analog |
| Simpsonwave | Nostalgic aesthetic |

## Project structure

```
src/                 React UI
src-tauri/src/       Rust backend (batch, FFmpeg, VHS)
src-tauri/icons/     App icons for installers / exe
assets/              Icon masters (transparent + chromakey)
examples/presets/    Sample ntsc-rs preset JSON files
```

## Publishing to GitHub

```bash
git init
git add .
git commit -m "Initial release: AnalogForge 0.1.0"
gh repo create analog-forge --public --source=. --remote=origin --push
```

Or create an empty repo on GitHub, then:

```bash
git remote add origin https://github.com/<you>/analog-forge.git
git branch -M main
git push -u origin main
```

## Credits

- VHS / NTSC processing: [ntsc-rs](https://github.com/ntsc-rs/ntsc-rs) (MIT / Apache-2.0)
- Algorithm lineage: composite-video-simulator → zhuker/ntsc → ntscQT → ntsc-rs
- Video I/O: FFmpeg via [ffmpeg-sidecar](https://github.com/nathanbabcock/ffmpeg-sidecar)
- Audio stage layout concepts informed by publicly documented [VHS Audio Degradation Suite](https://blog.native-instruments.com/how-james-peck-made-the-reaktor-user-librarys-most-popular-ensemble-of-2018/) (James Peck) — implementation is original

## License

MIT — see [LICENSE](LICENSE).

Third-party components retain their own licenses (ntsc-rs, FFmpeg, etc.).
