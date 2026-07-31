interface Props {
  previewSrc: string | null;
  loading: boolean;
  error: string | null;
  framePercent: number;
  previewPath: string | null;
  onFrameChange: (pct: number) => void;
}

export default function PreviewPanel({
  previewSrc,
  loading,
  error,
  framePercent,
  previewPath,
  onFrameChange,
}: Props) {
  return (
    <div className="preview-panel panel">
      <div className="preview-header">
        <h2>Preview</h2>
        {previewPath && (
          <span className="preview-file">
            {previewPath.split(/[/\\]/).pop()}
          </span>
        )}
      </div>

      <div className={`preview-stage ${loading ? "loading" : ""}`}>
        {previewSrc ? (
          <img src={previewSrc} alt="Effect preview" className="preview-image" />
        ) : (
          <div className="preview-placeholder">
            {loading ? "Rendering preview…" : "Add a file to preview"}
          </div>
        )}
        {loading && <div className="preview-spinner" aria-hidden />}
      </div>

      {error && <p className="preview-error">{error}</p>}

      <label className="field compact">
        <span>
          Frame position <strong>{Math.round(framePercent)}%</strong>
        </span>
        <input
          type="range"
          min={0}
          max={100}
          step={1}
          value={framePercent}
          disabled={!previewPath}
          onChange={(e) => onFrameChange(Number(e.target.value))}
        />
        <small>Scrub through video; ignored for still images</small>
      </label>
    </div>
  );
}
