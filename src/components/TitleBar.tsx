import { useCallback } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

export default function TitleBar() {
  const win = getCurrentWindow();

  const onTitleDoubleClick = useCallback(() => {
    void win.toggleMaximize();
  }, [win]);

  return (
    <div
      className="titlebar"
      data-tauri-drag-region
      onDoubleClick={onTitleDoubleClick}
    >
      <div className="titlebar-brand" data-tauri-drag-region>
        <img
          className="titlebar-icon"
          src="/app-icon.png"
          alt=""
          width={18}
          height={18}
          draggable={false}
        />
        <span className="titlebar-title" data-tauri-drag-region>
          AnalogForge
        </span>
      </div>
      <div className="titlebar-controls" onDoubleClick={(e) => e.stopPropagation()}>
        <button
          type="button"
          className="titlebar-btn"
          aria-label="Minimize"
          onClick={() => void win.minimize()}
        >
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden>
            <path d="M1 5h8" stroke="currentColor" strokeWidth="1.2" />
          </svg>
        </button>
        <button
          type="button"
          className="titlebar-btn"
          aria-label="Maximize"
          onClick={() => void win.toggleMaximize()}
        >
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden>
            <rect
              x="1.25"
              y="1.25"
              width="7.5"
              height="7.5"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.2"
            />
          </svg>
        </button>
        <button
          type="button"
          className="titlebar-btn titlebar-btn-close"
          aria-label="Close"
          onClick={() => void win.close()}
        >
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden>
            <path
              d="M2 2l6 6M8 2L2 8"
              stroke="currentColor"
              strokeWidth="1.2"
            />
          </svg>
        </button>
      </div>
    </div>
  );
}
