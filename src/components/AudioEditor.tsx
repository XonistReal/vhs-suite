import ScrubNumber from "./ScrubNumber";
import { AudioVhsSettings } from "../types";

interface Props {
  settings: AudioVhsSettings;
  presets: { id: string; name: string; description: string }[];
  disabled?: boolean;
  onModeChange: (mode: string) => void;
  onChange: (next: AudioVhsSettings) => void;
}

function ToggleRow({
  label,
  checked,
  disabled,
  onChange,
}: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label className="checkbox inline">
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      {label}
    </label>
  );
}

export default function AudioEditor({
  settings,
  presets,
  disabled,
  onModeChange,
  onChange,
}: Props) {
  const patch = (p: Partial<AudioVhsSettings>) =>
    onChange({ ...settings, ...p, mode: "custom" });

  const off = settings.mode === "off";
  const selected = presets.find((p) => p.id === settings.mode);

  return (
    <div className="editor-scroll">
      <p className="editor-hint">
        Models linear edge-track vs Hi-Fi AFM tape audio. Applied on export
        (not live preview yet). Drag values to scrub · click to type.
      </p>

      <label className="field compact">
        <span>Audio mode</span>
        <select
          value={settings.mode}
          disabled={disabled}
          onChange={(e) => onModeChange(e.target.value)}
        >
          {presets.map((p) => (
            <option key={p.id} value={p.id}>
              {p.name}
            </option>
          ))}
        </select>
      </label>
      {selected && <p className="editor-hint">{selected.description}</p>}
      <p className="editor-hint">
        Tip: while you haven&apos;t edited Audio manually, changing VHS tape
        speed (SP/LP/EP) suggests a matching linear audio mode.
      </p>

      <details open>
        <summary>Transport</summary>
        <ScrubNumber
          label="Wow"
          value={settings.wow}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(wow) => patch({ wow })}
        />
        <ScrubNumber
          label="Wow rate (Hz)"
          value={settings.wowRateHz}
          softMin={0.1}
          softMax={4}
          hardMin={0.05}
          hardMax={8}
          step={0.05}
          disabled={disabled || off}
          onChange={(wowRateHz) => patch({ wowRateHz })}
        />
        <ScrubNumber
          label="Flutter"
          value={settings.flutter}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(flutter) => patch({ flutter })}
        />
        <ScrubNumber
          label="Flutter rate (Hz)"
          value={settings.flutterRateHz}
          softMin={2}
          softMax={20}
          hardMin={1}
          hardMax={30}
          step={0.1}
          disabled={disabled || off}
          onChange={(flutterRateHz) => patch({ flutterRateHz })}
        />
        <ScrubNumber
          label="Generations"
          value={settings.generations}
          softMin={0}
          softMax={3}
          hardMin={0}
          hardMax={3}
          step={1}
          disabled={disabled || off}
          onChange={(generations) =>
            patch({ generations: Math.round(generations) })
          }
        />
      </details>

      <details open>
        <summary>Noise floor</summary>
        <ScrubNumber
          label="Hiss"
          value={settings.hiss}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(hiss) => patch({ hiss })}
        />
        <ScrubNumber
          label="Hum (60 Hz)"
          value={settings.hum}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(hum) => patch({ hum })}
        />
        <ScrubNumber
          label="Crackle"
          value={settings.crackle}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(crackle) => patch({ crackle })}
        />
      </details>

      <details open>
        <summary>VCR path</summary>
        <ScrubNumber
          label="Drive"
          value={settings.drive}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(drive) => patch({ drive })}
        />
        <ScrubNumber
          label="Tone"
          value={settings.tone}
          softMin={-1}
          softMax={1}
          hardMin={-1}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(tone) => patch({ tone })}
        />
        <ScrubNumber
          label="Wear"
          value={settings.wear}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(wear) => patch({ wear })}
        />
        <ScrubNumber
          label="Compression"
          value={settings.compAmount}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(compAmount) => patch({ compAmount })}
        />
        <ScrubNumber
          label="Chorus"
          value={settings.chorus}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(chorus) => patch({ chorus })}
        />
        <ToggleRow
          label="Force mono (linear track)"
          checked={settings.forceMono}
          disabled={disabled || off}
          onChange={(forceMono) => patch({ forceMono })}
        />
      </details>

      <details>
        <summary>Band & saturation</summary>
        <ScrubNumber
          label="Lo cut (Hz)"
          value={settings.loCutHz}
          softMin={20}
          softMax={200}
          hardMin={20}
          hardMax={400}
          step={1}
          disabled={disabled || off}
          onChange={(loCutHz) => patch({ loCutHz })}
        />
        <ScrubNumber
          label="Hi cut (Hz)"
          value={settings.hiCutHz}
          softMin={3000}
          softMax={20000}
          hardMin={2000}
          hardMax={20000}
          step={50}
          disabled={disabled || off}
          onChange={(hiCutHz) => patch({ hiCutHz })}
        />
        <ScrubNumber
          label="Sat split (Hz)"
          value={settings.satSplitHz}
          softMin={800}
          softMax={5000}
          hardMin={400}
          hardMax={8000}
          step={50}
          disabled={disabled || off}
          onChange={(satSplitHz) => patch({ satSplitHz })}
        />
        <ScrubNumber
          label="Low sat"
          value={settings.loSat}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(loSat) => patch({ loSat })}
        />
        <ScrubNumber
          label="High sat"
          value={settings.hiSat}
          softMin={0}
          softMax={1}
          hardMin={0}
          hardMax={1}
          step={0.01}
          disabled={disabled || off}
          onChange={(hiSat) => patch({ hiSat })}
        />
      </details>
    </div>
  );
}
