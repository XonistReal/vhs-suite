export interface VhsPreset {
  id: string;
  name: string;
  description: string;
}

export type CompressionMode = "quality" | "target_size";

export interface CompressionSettings {
  mode: CompressionMode;
  quality: number;
  targetSizeKb: number | null;
}

export interface ColorCorrection {
  brightness: number;
  contrast: number;
  saturation: number;
  warmth: number;
  gamma: number;
  tint: number;
  fadedBlacks: number;
  crtMaskEnabled: boolean;
  /** Size of one RGB triad in pixels. Smaller = denser CRT dots. */
  crtMaskScale: number;
  /** 0–1 blend of the RGB multiply mask */
  crtMaskStrength: number;
}

export interface VhsEditSettings {
  lumaSmear: number;
  compositeSharpening: number;
  snowIntensity: number;
  snowAnisotropy: number;
  chromaPhaseNoise: number;
  chromaPhaseError: number;
  vhsEnabled: boolean;
  tapeSpeed: string;
  chromaLoss: number;
  edgeWaveEnabled: boolean;
  edgeWaveIntensity: number;
  edgeWaveSpeed: number;
  headSwitchingEnabled: boolean;
  headSwitchingHeight: number;
  headSwitchingShift: number;
  trackingEnabled: boolean;
  trackingHeight: number;
  trackingWave: number;
  trackingNoise: number;
  trackingSnow: number;
  compositeNoiseEnabled: boolean;
  compositeNoiseIntensity: number;
  lumaNoiseEnabled: boolean;
  lumaNoiseIntensity: number;
  chromaNoiseEnabled: boolean;
  chromaNoiseIntensity: number;
  ringingEnabled: boolean;
  ringingIntensity: number;
  ringingFrequency: number;
  chromaVertBlend: boolean;
  randomSeed: number;
}

/** Full NTSC-RS preset bundle used as the processing source of truth. */
export interface NtscPresetBundle {
  settings: VhsEditSettings;
  ntscJson: string;
  name?: string | null;
}

export const DEFAULT_COLOR: ColorCorrection = {
  brightness: 0,
  contrast: 1,
  saturation: 1,
  warmth: 0,
  gamma: 1,
  tint: 0,
  fadedBlacks: 0,
  crtMaskEnabled: false,
  crtMaskScale: 8,
  crtMaskStrength: 1,
};

export interface AudioVhsSettings {
  mode: AudioVhsMode;
  wow: number;
  flutter: number;
  wowRateHz: number;
  flutterRateHz: number;
  hiss: number;
  hum: number;
  crackle: number;
  wear: number;
  drive: number;
  tone: number;
  compAmount: number;
  loSat: number;
  hiSat: number;
  satSplitHz: number;
  hiCutHz: number;
  loCutHz: number;
  chorus: number;
  forceMono: boolean;
  generations: number;
}

export type AudioVhsMode =
  | "off"
  | "hifi_clean"
  | "hifi_worn"
  | "linear_sp"
  | "linear_lp"
  | "linear_ep"
  | "rental_dub"
  | "custom";

export interface AudioPresetInfo {
  id: string;
  name: string;
  description: string;
}

export const DEFAULT_AUDIO: AudioVhsSettings = {
  mode: "off",
  wow: 0,
  flutter: 0,
  wowRateHz: 0.8,
  flutterRateHz: 6,
  hiss: 0,
  hum: 0,
  crackle: 0,
  wear: 0,
  drive: 0,
  tone: 0,
  compAmount: 0,
  loSat: 0,
  hiSat: 0,
  satSplitHz: 2500,
  hiCutHz: 20000,
  loCutHz: 20,
  chorus: 0,
  forceMono: false,
  generations: 0,
};

export interface BatchSettings {
  files: string[];
  outputDir: string | null;
  outputFormat: string;
  compression: CompressionSettings;
  vhsPreset: string;
  applyVhs: boolean;
  vhsSettings: VhsEditSettings;
  ntscJson: string | null;
  colorCorrection: ColorCorrection;
  audioVhs: AudioVhsSettings;
}

export type ItemStatus =
  | "pending"
  | "processing"
  | "done"
  | "error"
  | "skipped";

export interface QueueItem {
  path: string;
  name: string;
  status: ItemStatus;
  message?: string;
  outputPath?: string;
  outputBytes?: number;
}

export interface BatchProgressEvent {
  overallPercent: number;
  currentIndex: number;
  total: number;
  item: {
    index: number;
    fileName: string;
    status: ItemStatus;
    message?: string;
    outputPath?: string;
    outputBytes?: number;
  };
  elapsedMs: number;
}

export interface BatchCompleteEvent {
  succeeded: number;
  failed: number;
  elapsedMs: number;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function formatDuration(ms: number): string {
  const s = Math.floor(ms / 1000);
  const m = Math.floor(s / 60);
  const rem = s % 60;
  if (m === 0) return `${rem}s`;
  return `${m}m ${rem}s`;
}

export function formatSlider(value: number, decimals = 2): string {
  if (Math.abs(value) >= 100) return value.toFixed(0);
  if (Math.abs(value) >= 1) return value.toFixed(1);
  return value.toFixed(decimals);
}
