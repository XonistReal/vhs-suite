import ScrubNumber from "./ScrubNumber";
import { ColorCorrection } from "../types";

interface Props {
  settings: ColorCorrection;
  disabled?: boolean;
  onChange: (next: ColorCorrection) => void;
}

export default function ColorEditor({ settings, disabled, onChange }: Props) {
  const patch = (p: Partial<ColorCorrection>) => onChange({ ...settings, ...p });

  return (
    <div className="editor-scroll">
      <p className="editor-hint">
        Drag blue numbers left/right to scrub (Shift = fine, Alt = coarse). Click
        a number to type any value — soft slider tracks are guides only.
      </p>
      <ScrubNumber
        label="Brightness"
        value={settings.brightness}
        softMin={-1}
        softMax={1}
        step={0.01}
        disabled={disabled}
        onChange={(brightness) => patch({ brightness })}
      />
      <ScrubNumber
        label="Contrast"
        value={settings.contrast}
        softMin={0}
        softMax={4}
        hardMin={0}
        step={0.01}
        disabled={disabled}
        onChange={(contrast) => patch({ contrast })}
      />
      <ScrubNumber
        label="Saturation"
        value={settings.saturation}
        softMin={0}
        softMax={4}
        hardMin={0}
        step={0.01}
        disabled={disabled}
        onChange={(saturation) => patch({ saturation })}
      />
      <ScrubNumber
        label="Warmth"
        value={settings.warmth}
        softMin={-2}
        softMax={2}
        step={0.01}
        disabled={disabled}
        onChange={(warmth) => patch({ warmth })}
      />
      <ScrubNumber
        label="Tint"
        value={settings.tint}
        softMin={-2}
        softMax={2}
        step={0.01}
        disabled={disabled}
        onChange={(tint) => patch({ tint })}
      />
      <ScrubNumber
        label="Gamma"
        value={settings.gamma}
        softMin={0.1}
        softMax={4}
        hardMin={0.01}
        step={0.01}
        disabled={disabled}
        onChange={(gamma) => patch({ gamma })}
      />
      <ScrubNumber
        label="Faded blacks"
        value={settings.fadedBlacks}
        softMin={0}
        softMax={2}
        hardMin={0}
        step={0.01}
        disabled={disabled}
        onChange={(fadedBlacks) => patch({ fadedBlacks })}
      />

      <details open>
        <summary>CRT RGB mask</summary>
        <label className="checkbox inline">
          <input
            type="checkbox"
            checked={settings.crtMaskEnabled}
            disabled={disabled}
            onChange={(e) => patch({ crtMaskEnabled: e.target.checked })}
          />
          Enable RGB phosphor mask
        </label>
        <p className="editor-hint">
          Multiplies footage R×R, G×G, B×B with tiled <code>RGB.png</code>{" "}
          (mirrored edges). Triad size is the on-screen width of one full mask
          tile — scrub down to ~2–8px for fine CRT phosphors.
        </p>
        <ScrubNumber
          label="Triad size (px)"
          value={settings.crtMaskScale}
          softMin={0.5}
          softMax={64}
          hardMin={0.05}
          step={0.05}
          scrubSensitivity={3}
          disabled={disabled || !settings.crtMaskEnabled}
          hint="Smaller = denser RGB phosphor grid"
          onChange={(crtMaskScale) => patch({ crtMaskScale })}
        />
        <ScrubNumber
          label="Mask strength"
          value={settings.crtMaskStrength}
          softMin={0}
          softMax={1}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.crtMaskEnabled}
          onChange={(crtMaskStrength) => patch({ crtMaskStrength })}
        />
      </details>

      <button
        type="button"
        className="btn ghost reset-btn"
        disabled={disabled}
        onClick={() =>
          onChange({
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
          })
        }
      >
        Reset color
      </button>
    </div>
  );
}
