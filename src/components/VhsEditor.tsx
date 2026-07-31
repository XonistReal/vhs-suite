import ScrubNumber from "./ScrubNumber";
import { VhsEditSettings } from "../types";

interface Props {
  settings: VhsEditSettings;
  disabled?: boolean;
  onChange: (next: VhsEditSettings) => void;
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

export default function VhsEditor({ settings, disabled, onChange }: Props) {
  const patch = (p: Partial<VhsEditSettings>) => onChange({ ...settings, ...p });

  return (
    <div className="editor-scroll">
      <p className="editor-hint">
        Drag blue values to scrub · click to type · Shift=fine · Alt=coarse
      </p>
      <details open>
        <summary>Tape & signal</summary>
        <ToggleRow
          label="VHS tape emulation"
          checked={settings.vhsEnabled}
          disabled={disabled}
          onChange={(vhsEnabled) => patch({ vhsEnabled })}
        />
        <label className="field compact">
          <span>Tape speed</span>
          <select
            value={settings.tapeSpeed}
            disabled={disabled || !settings.vhsEnabled}
            onChange={(e) => patch({ tapeSpeed: e.target.value })}
          >
            <option value="SP">SP (Standard)</option>
            <option value="LP">LP (Long Play)</option>
            <option value="EP">EP / SLP</option>
            <option value="NONE">None</option>
          </select>
        </label>
        <ScrubNumber
          label="Luma smear"
          value={settings.lumaSmear}
          softMin={0}
          softMax={2}
          hardMin={0}
          step={0.01}
          disabled={disabled}
          onChange={(lumaSmear) => patch({ lumaSmear })}
        />
        <ScrubNumber
          label="Sharpening"
          value={settings.compositeSharpening}
          softMin={0}
          softMax={4}
          step={0.01}
          disabled={disabled}
          onChange={(compositeSharpening) => patch({ compositeSharpening })}
        />
        <ScrubNumber
          label="Chroma loss"
          value={settings.chromaLoss}
          softMin={0}
          softMax={0.001}
          hardMin={0}
          step={0.000001}
          scrubSensitivity={6}
          disabled={disabled || !settings.vhsEnabled}
          onChange={(chromaLoss) => patch({ chromaLoss })}
        />
        <ScrubNumber
          label="Snow"
          value={settings.snowIntensity}
          softMin={0}
          softMax={0.02}
          hardMin={0}
          step={0.00001}
          scrubSensitivity={6}
          disabled={disabled}
          onChange={(snowIntensity) => patch({ snowIntensity })}
        />
        <ScrubNumber
          label="Snow anisotropy"
          value={settings.snowAnisotropy}
          softMin={0}
          softMax={1}
          hardMin={0}
          step={0.01}
          disabled={disabled}
          onChange={(snowAnisotropy) => patch({ snowAnisotropy })}
        />
        <ScrubNumber
          label="Random seed"
          value={settings.randomSeed}
          softMin={-100000}
          softMax={100000}
          step={1}
          scrubSensitivity={1}
          disabled={disabled}
          onChange={(randomSeed) => patch({ randomSeed: Math.round(randomSeed) })}
        />
      </details>

      <details>
        <summary>Tracking & heads</summary>
        <ToggleRow
          label="Head switching"
          checked={settings.headSwitchingEnabled}
          disabled={disabled}
          onChange={(headSwitchingEnabled) => patch({ headSwitchingEnabled })}
        />
        <ScrubNumber
          label="Head band height"
          value={settings.headSwitchingHeight}
          softMin={0}
          softMax={120}
          hardMin={0}
          step={1}
          scrubSensitivity={2}
          disabled={disabled || !settings.headSwitchingEnabled}
          onChange={(headSwitchingHeight) =>
            patch({ headSwitchingHeight: Math.round(headSwitchingHeight) })
          }
        />
        <ScrubNumber
          label="Head horizontal shift"
          value={settings.headSwitchingShift}
          softMin={-200}
          softMax={200}
          step={0.5}
          disabled={disabled || !settings.headSwitchingEnabled}
          onChange={(headSwitchingShift) => patch({ headSwitchingShift })}
        />
        <ToggleRow
          label="Tracking noise"
          checked={settings.trackingEnabled}
          disabled={disabled}
          onChange={(trackingEnabled) => patch({ trackingEnabled })}
        />
        <ScrubNumber
          label="Tracking height"
          value={settings.trackingHeight}
          softMin={0}
          softMax={200}
          hardMin={0}
          step={1}
          scrubSensitivity={2}
          disabled={disabled || !settings.trackingEnabled}
          onChange={(trackingHeight) =>
            patch({ trackingHeight: Math.round(trackingHeight) })
          }
        />
        <ScrubNumber
          label="Tracking wave"
          value={settings.trackingWave}
          softMin={0}
          softMax={80}
          hardMin={0}
          step={0.1}
          disabled={disabled || !settings.trackingEnabled}
          onChange={(trackingWave) => patch({ trackingWave })}
        />
        <ScrubNumber
          label="Tracking static"
          value={settings.trackingNoise}
          softMin={0}
          softMax={2}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.trackingEnabled}
          onChange={(trackingNoise) => patch({ trackingNoise })}
        />
        <ScrubNumber
          label="Tracking snow"
          value={settings.trackingSnow}
          softMin={0}
          softMax={1}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.trackingEnabled}
          onChange={(trackingSnow) => patch({ trackingSnow })}
        />
        <ToggleRow
          label="Edge wave (wobble)"
          checked={settings.edgeWaveEnabled}
          disabled={disabled}
          onChange={(edgeWaveEnabled) => patch({ edgeWaveEnabled })}
        />
        <ScrubNumber
          label="Edge intensity"
          value={settings.edgeWaveIntensity}
          softMin={0}
          softMax={8}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.edgeWaveEnabled}
          onChange={(edgeWaveIntensity) => patch({ edgeWaveIntensity })}
        />
        <ScrubNumber
          label="Edge speed"
          value={settings.edgeWaveSpeed}
          softMin={0}
          softMax={40}
          hardMin={0}
          step={0.1}
          disabled={disabled || !settings.edgeWaveEnabled}
          onChange={(edgeWaveSpeed) => patch({ edgeWaveSpeed })}
        />
      </details>

      <details>
        <summary>Noise & artifacts</summary>
        <ToggleRow
          label="Composite noise"
          checked={settings.compositeNoiseEnabled}
          disabled={disabled}
          onChange={(compositeNoiseEnabled) => patch({ compositeNoiseEnabled })}
        />
        <ScrubNumber
          label="Composite amount"
          value={settings.compositeNoiseIntensity}
          softMin={0}
          softMax={1}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.compositeNoiseEnabled}
          onChange={(compositeNoiseIntensity) =>
            patch({ compositeNoiseIntensity })
          }
        />
        <ToggleRow
          label="Luma noise"
          checked={settings.lumaNoiseEnabled}
          disabled={disabled}
          onChange={(lumaNoiseEnabled) => patch({ lumaNoiseEnabled })}
        />
        <ScrubNumber
          label="Luma noise"
          value={settings.lumaNoiseIntensity}
          softMin={0}
          softMax={1}
          hardMin={0}
          step={0.005}
          disabled={disabled || !settings.lumaNoiseEnabled}
          onChange={(lumaNoiseIntensity) => patch({ lumaNoiseIntensity })}
        />
        <ToggleRow
          label="Chroma noise"
          checked={settings.chromaNoiseEnabled}
          disabled={disabled}
          onChange={(chromaNoiseEnabled) => patch({ chromaNoiseEnabled })}
        />
        <ScrubNumber
          label="Chroma noise"
          value={settings.chromaNoiseIntensity}
          softMin={0}
          softMax={1}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.chromaNoiseEnabled}
          onChange={(chromaNoiseIntensity) => patch({ chromaNoiseIntensity })}
        />
        <ToggleRow
          label="Ringing"
          checked={settings.ringingEnabled}
          disabled={disabled}
          onChange={(ringingEnabled) => patch({ ringingEnabled })}
        />
        <ScrubNumber
          label="Ring amount"
          value={settings.ringingIntensity}
          softMin={0}
          softMax={2}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.ringingEnabled}
          onChange={(ringingIntensity) => patch({ ringingIntensity })}
        />
        <ScrubNumber
          label="Ring frequency"
          value={settings.ringingFrequency}
          softMin={0}
          softMax={2}
          hardMin={0}
          step={0.01}
          disabled={disabled || !settings.ringingEnabled}
          onChange={(ringingFrequency) => patch({ ringingFrequency })}
        />
        <ScrubNumber
          label="Chroma phase noise"
          value={settings.chromaPhaseNoise}
          softMin={0}
          softMax={0.2}
          hardMin={0}
          step={0.001}
          disabled={disabled}
          onChange={(chromaPhaseNoise) => patch({ chromaPhaseNoise })}
        />
        <ScrubNumber
          label="Chroma phase error"
          value={settings.chromaPhaseError}
          softMin={-1}
          softMax={1}
          step={0.01}
          disabled={disabled}
          onChange={(chromaPhaseError) => patch({ chromaPhaseError })}
        />
        <ToggleRow
          label="Chroma vertical blend"
          checked={settings.chromaVertBlend}
          disabled={disabled}
          onChange={(chromaVertBlend) => patch({ chromaVertBlend })}
        />
      </details>
    </div>
  );
}
