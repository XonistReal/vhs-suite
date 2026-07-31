import { useCallback, useEffect, useRef, useState } from "react";
import { formatSlider } from "../types";

interface Props {
  label: string;
  value: number;
  /** Soft guide for the optional range track; scrub/type can go beyond. */
  softMin?: number;
  softMax?: number;
  /** Hard clamps — omit for unrestricted (still finite). */
  hardMin?: number;
  hardMax?: number;
  step?: number;
  /** Pixels of mouse drag per one step unit. Lower = faster scrub. */
  scrubSensitivity?: number;
  disabled?: boolean;
  hint?: string;
  onChange: (value: number) => void;
}

function clamp(n: number, hardMin?: number, hardMax?: number): number {
  let v = n;
  if (hardMin != null && Number.isFinite(hardMin)) v = Math.max(hardMin, v);
  if (hardMax != null && Number.isFinite(hardMax)) v = Math.min(hardMax, v);
  if (!Number.isFinite(v)) return 0;
  return v;
}

/**
 * Resolve-style scrubbable number: drag the value left/right to change it,
 * or click to type. Optional soft range track for coarse adjustment.
 */
export default function ScrubNumber({
  label,
  value,
  softMin,
  softMax,
  hardMin,
  hardMax,
  step = 0.01,
  scrubSensitivity = 4,
  disabled,
  hint,
  onChange,
}: Props) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");
  const drag = useRef<{
    startX: number;
    startValue: number;
    moved: boolean;
  } | null>(null);

  const commit = useCallback(
    (n: number) => {
      const rounded =
        step >= 1 ? Math.round(n / step) * step : Math.round(n / step) * step;
      onChange(clamp(rounded, hardMin, hardMax));
    },
    [hardMin, hardMax, onChange, step],
  );

  useEffect(() => {
    if (!drag.current) return;

    const onMove = (e: PointerEvent) => {
      if (!drag.current || disabled) return;
      const dx = e.clientX - drag.current.startX;
      if (Math.abs(dx) > 2) drag.current.moved = true;
      const delta = (dx / scrubSensitivity) * step;
      // Shift = fine, Alt = coarse
      const mult = e.shiftKey ? 0.1 : e.altKey ? 10 : 1;
      commit(drag.current.startValue + delta * mult);
    };

    const onUp = () => {
      drag.current = null;
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
    };

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    return () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
    };
  }, [commit, disabled, scrubSensitivity, step]);

  function startScrub(e: React.PointerEvent) {
    if (disabled || editing) return;
    e.preventDefault();
    drag.current = {
      startX: e.clientX,
      startValue: value,
      moved: false,
    };
  }

  function openEdit() {
    if (disabled) return;
    if (drag.current?.moved) return;
    setDraft(String(value));
    setEditing(true);
  }

  function finishEdit() {
    setEditing(false);
    const parsed = Number(draft);
    if (!Number.isNaN(parsed)) commit(parsed);
  }

  const showTrack = softMin != null && softMax != null && softMax > softMin;
  const trackValue = showTrack
    ? Math.min(softMax!, Math.max(softMin!, value))
    : value;

  return (
    <div className={`field compact scrub-field ${disabled ? "disabled" : ""}`}>
      <div className="scrub-label-row">
        <span className="scrub-label">{label}</span>
        {editing ? (
          <input
            className="scrub-input"
            autoFocus
            value={draft}
            disabled={disabled}
            onChange={(e) => setDraft(e.target.value)}
            onBlur={finishEdit}
            onKeyDown={(e) => {
              if (e.key === "Enter") finishEdit();
              if (e.key === "Escape") setEditing(false);
            }}
          />
        ) : (
          <button
            type="button"
            className="scrub-value"
            disabled={disabled}
            onPointerDown={startScrub}
            onClick={openEdit}
            title="Drag left/right to scrub · click to type · Shift=fine · Alt=coarse"
          >
            {formatSlider(value)}
          </button>
        )}
      </div>
      {showTrack && (
        <input
          type="range"
          min={softMin}
          max={softMax}
          step={step}
          value={trackValue}
          disabled={disabled}
          onChange={(e) => commit(Number(e.target.value))}
        />
      )}
      {hint && <small className="field-hint">{hint}</small>}
    </div>
  );
}
