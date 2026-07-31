import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import ColorEditor from "./components/ColorEditor";
import AudioEditor from "./components/AudioEditor";
import PreviewPanel from "./components/PreviewPanel";
import TitleBar from "./components/TitleBar";
import VhsEditor from "./components/VhsEditor";
import {
  AudioPresetInfo,
  AudioVhsSettings,
  BatchCompleteEvent,
  BatchProgressEvent,
  BatchSettings,
  ColorCorrection,
  CompressionMode,
  DEFAULT_AUDIO,
  DEFAULT_COLOR,
  formatBytes,
  formatDuration,
  NtscPresetBundle,
  QueueItem,
  VhsEditSettings,
  VhsPreset,
} from "./types";
import "./App.css";

const IMAGE_FORMATS = ["auto", "jpg", "png", "webp", "gif", "bmp", "tiff"];
const VIDEO_FORMATS = ["auto", "mp4", "webm", "mkv", "mov"];

function fileName(path: string): string {
  return path.split(/[/\\]/).pop() ?? path;
}

export default function App() {
  const [presets, setPresets] = useState<VhsPreset[]>([]);
  const [audioPresets, setAudioPresets] = useState<AudioPresetInfo[]>([]);
  const [queue, setQueue] = useState<QueueItem[]>([]);
  const [previewIndex, setPreviewIndex] = useState(0);
  const [outputDir, setOutputDir] = useState<string | null>(null);
  const [outputFormat, setOutputFormat] = useState("auto");
  const [compressionMode, setCompressionMode] =
    useState<CompressionMode>("quality");
  const [quality, setQuality] = useState(80);
  const [targetSizeKb, setTargetSizeKb] = useState(512);
  const [vhsPreset, setVhsPreset] = useState("home_vcr_sp");
  const [vhsSettings, setVhsSettings] = useState<VhsEditSettings | null>(null);
  const [ntscJson, setNtscJson] = useState<string | null>(null);
  const [importedName, setImportedName] = useState<string | null>(null);
  const [colorCorrection, setColorCorrection] =
    useState<ColorCorrection>(DEFAULT_COLOR);
  const [audioVhs, setAudioVhs] = useState<AudioVhsSettings>(DEFAULT_AUDIO);
  const [applyVhs, setApplyVhs] = useState(true);
  const [editorTab, setEditorTab] = useState<"vhs" | "color" | "audio">("vhs");
  const [audioLinked, setAudioLinked] = useState(true);
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState(0);
  const [elapsedMs, setElapsedMs] = useState(0);
  const [statusLine, setStatusLine] = useState("Ready");
  const [previewSrc, setPreviewSrc] = useState<string | null>(null);
  const [previewLoading, setPreviewLoading] = useState(false);
  const [previewError, setPreviewError] = useState<string | null>(null);
  const [framePercent, setFramePercent] = useState(10);
  const previewGen = useRef(0);
  const ntscJsonRef = useRef<string | null>(null);
  const audioLinkedRef = useRef(true);

  useEffect(() => {
    audioLinkedRef.current = audioLinked;
  }, [audioLinked]);

  const selectedPreset = useMemo(
    () => presets.find((p) => p.id === vhsPreset),
    [presets, vhsPreset],
  );

  const previewPath = queue[previewIndex]?.path ?? null;

  const applyBundle = useCallback((bundle: NtscPresetBundle, presetId: string) => {
    setVhsSettings(bundle.settings);
    setNtscJson(bundle.ntscJson);
    ntscJsonRef.current = bundle.ntscJson;
    setVhsPreset(presetId);
    setImportedName(bundle.name ?? null);
  }, []);

  const syncAudioFromTapeSpeed = useCallback(async (tapeSpeed: string) => {
    const speed = tapeSpeed.toUpperCase();
    const mode =
      speed === "LP"
        ? "linear_lp"
        : speed === "EP" || speed === "SLP"
          ? "linear_ep"
          : speed === "NONE"
            ? "off"
            : "linear_sp";
    const audio = await invoke<AudioVhsSettings>(
      "get_audio_vhs_settings_for_mode",
      { mode },
    );
    setAudioVhs(audio);
  }, []);

  const loadPreset = useCallback(
    async (id: string) => {
      const bundle = await invoke<NtscPresetBundle>("get_vhs_settings_for_preset", {
        id,
      });
      applyBundle(bundle, id);
      if (audioLinkedRef.current) {
        await syncAudioFromTapeSpeed(bundle.settings.tapeSpeed ?? "SP");
      }
    },
    [applyBundle, syncAudioFromTapeSpeed],
  );

  useEffect(() => {
    invoke<VhsPreset[]>("get_vhs_presets").then(setPresets).catch(console.error);
    invoke<AudioPresetInfo[]>("get_audio_vhs_presets")
      .then(setAudioPresets)
      .catch(console.error);
    loadPreset("home_vcr_sp").catch(console.error);
  }, [loadPreset]);

  const handleVhsSettingsChange = useCallback(
    async (next: VhsEditSettings) => {
      setVhsSettings(next);
      setVhsPreset("custom");
      try {
        const bundle = await invoke<NtscPresetBundle>("patch_vhs_settings", {
          request: {
            ntscJson: ntscJsonRef.current,
            vhsSettings: next,
          },
        });
        setNtscJson(bundle.ntscJson);
        ntscJsonRef.current = bundle.ntscJson;
        setVhsSettings(bundle.settings);
        if (audioLinkedRef.current) {
          await syncAudioFromTapeSpeed(bundle.settings.tapeSpeed ?? "SP");
        }
      } catch (e) {
        console.error(e);
      }
    },
    [syncAudioFromTapeSpeed],
  );

  const handleColorChange = useCallback((next: ColorCorrection) => {
    setColorCorrection(next);
  }, []);

  const handleAudioModeChange = useCallback(async (mode: string) => {
    setAudioLinked(false);
    try {
      const audio = await invoke<AudioVhsSettings>(
        "get_audio_vhs_settings_for_mode",
        { mode },
      );
      setAudioVhs(audio);
    } catch (e) {
      console.error(e);
    }
  }, []);

  const handleAudioChange = useCallback((next: AudioVhsSettings) => {
    setAudioLinked(false);
    setAudioVhs(next);
  }, []);

  const handlePresetSelect = useCallback(
    async (id: string) => {
      if (id === "custom") {
        setVhsPreset("custom");
        return;
      }
      setImportedName(null);
      await loadPreset(id);
    },
    [loadPreset],
  );

  async function importPresetFile() {
    const selected = await open({
      multiple: false,
      filters: [{ name: "NTSC-RS Preset", extensions: ["json"] }],
    });
    if (typeof selected !== "string") return;
    try {
      const bundle = await invoke<NtscPresetBundle>("import_ntsc_preset_file", {
        path: selected,
      });
      applyBundle(bundle, "custom");
      setStatusLine(`Imported preset: ${bundle.name ?? fileName(selected)}`);
      setApplyVhs(true);
    } catch (e) {
      setStatusLine(String(e));
    }
  }

  async function exportPresetFile() {
    if (!vhsSettings) return;
    try {
      const path = await save({
        defaultPath: `${importedName ?? vhsPreset ?? "analogforge-preset"}.json`,
        filters: [{ name: "NTSC-RS Preset", extensions: ["json"] }],
      });
      if (!path) return;
      await invoke("save_ntsc_preset_file", {
        path,
        request: {
          ntscJson: ntscJsonRef.current,
          vhsSettings,
        },
      });
      setStatusLine(`Exported preset to ${fileName(path)}`);
    } catch (e) {
      setStatusLine(`Export failed: ${e}`);
    }
  }

  const addPaths = useCallback((paths: string[]) => {
    setQueue((prev) => {
      const existing = new Set(prev.map((q) => q.path));
      const next = [...prev];
      for (const path of paths) {
        if (!existing.has(path)) {
          next.push({ path, name: fileName(path), status: "pending" });
        }
      }
      return next;
    });
  }, []);

  useEffect(() => {
    const unsubs: Array<() => void> = [];

    listen<BatchProgressEvent>("batch-progress", (event) => {
      const p = event.payload;
      setProgress(p.overallPercent);
      setElapsedMs(p.elapsedMs);
      setStatusLine(`Processing ${p.item.fileName}…`);
      setQueue((prev) =>
        prev.map((item, i) =>
          i === p.item.index
            ? {
                ...item,
                status: p.item.status,
                message: p.item.message,
                outputPath: p.item.outputPath,
                outputBytes: p.item.outputBytes,
              }
            : item,
        ),
      );
    }).then((u) => unsubs.push(u));

    listen<BatchCompleteEvent>("batch-complete", (event) => {
      const p = event.payload;
      setRunning(false);
      setProgress(100);
      setElapsedMs(p.elapsedMs);
      setStatusLine(
        `Done — ${p.succeeded} succeeded, ${p.failed} failed (${formatDuration(p.elapsedMs)})`,
      );
    }).then((u) => unsubs.push(u));

    listen<BatchCompleteEvent>("batch-cancelled", (event) => {
      setRunning(false);
      setStatusLine(`Cancelled after ${formatDuration(event.payload.elapsedMs)}`);
    }).then((u) => unsubs.push(u));

    return () => unsubs.forEach((u) => u());
  }, []);

  useEffect(() => {
    let cancelled = false;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (cancelled) return;
        if (event.payload.type === "drop") {
          addPaths(event.payload.paths);
        }
      })
      .catch(console.error);
    return () => {
      cancelled = true;
    };
  }, [addPaths]);

  useEffect(() => {
    if (!previewPath || !vhsSettings) {
      setPreviewSrc(null);
      return;
    }

    const gen = ++previewGen.current;
    setPreviewLoading(true);
    setPreviewError(null);

    const timer = window.setTimeout(async () => {
      try {
        const src = await invoke<string>("generate_preview", {
          request: {
            path: previewPath,
            framePercent,
            applyVhs: applyVhs && vhsPreset !== "none",
            vhsSettings,
            colorCorrection,
            ntscJson: ntscJsonRef.current,
          },
        });
        if (gen === previewGen.current) {
          setPreviewSrc(src);
          setPreviewLoading(false);
        }
      } catch (e) {
        if (gen === previewGen.current) {
          setPreviewError(String(e));
          setPreviewLoading(false);
        }
      }
    }, 350);

    return () => window.clearTimeout(timer);
  }, [previewPath, framePercent, applyVhs, vhsPreset, vhsSettings, colorCorrection, ntscJson]);

  async function pickFiles() {
    const selected = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: "Media",
          extensions: [
            "jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif",
            "mp4", "mkv", "mov", "avi", "webm", "wmv", "m4v", "mpg", "mpeg",
          ],
        },
      ],
    });
    if (selected) {
      addPaths(Array.isArray(selected) ? selected : [selected]);
    }
  }

  async function pickOutputFolder() {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") setOutputDir(selected);
  }

  function removeItem(index: number) {
    if (running) return;
    setQueue((prev) => {
      const next = prev.filter((_, i) => i !== index);
      if (previewIndex >= next.length) {
        setPreviewIndex(Math.max(0, next.length - 1));
      }
      return next;
    });
  }

  function clearQueue() {
    if (running) return;
    setQueue([]);
    setPreviewIndex(0);
    setProgress(0);
    setStatusLine("Ready");
  }

  async function startBatch() {
    if (queue.length === 0 || running || !vhsSettings) return;

    setRunning(true);
    setProgress(0);
    const audioNote =
      audioVhs.mode !== "off" ? ` · audio: ${audioVhs.mode.replace(/_/g, " ")}` : "";
    setStatusLine(`Starting batch${audioNote}…`);
    setQueue((prev) =>
      prev.map((item) => ({ ...item, status: "pending", message: undefined })),
    );

    const settings: BatchSettings = {
      files: queue.map((q) => q.path),
      outputDir,
      outputFormat,
      compression: {
        mode: compressionMode,
        quality,
        targetSizeKb: compressionMode === "target_size" ? targetSizeKb : null,
      },
      vhsPreset,
      applyVhs: applyVhs && vhsPreset !== "none",
      vhsSettings,
      ntscJson: ntscJsonRef.current,
      colorCorrection,
      audioVhs,
    };

    try {
      await invoke("start_batch", { settings });
    } catch (e) {
      setRunning(false);
      setStatusLine(String(e));
    }
  }

  async function cancelBatch() {
    await invoke("cancel_batch");
  }

  const doneCount = queue.filter((q) => q.status === "done").length;
  const errorCount = queue.filter((q) => q.status === "error").length;

  return (
    <div className="app">
      <TitleBar />
      <header className="header">
        <div className="brand">
          <img
            className="brand-mark"
            src="/app-icon.png"
            alt=""
            width={40}
            height={40}
            draggable={false}
          />
          <div>
            <h1>AnalogForge</h1>
            <p>Compress, convert &amp; emulate VHS</p>
          </div>
        </div>
        <div className="header-stats">
          <span>{queue.length} files</span>
          {doneCount > 0 && <span className="stat-ok">{doneCount} done</span>}
          {errorCount > 0 && (
            <span className="stat-err">{errorCount} failed</span>
          )}
        </div>
      </header>

      <div className="layout layout-wide">
        <aside className="sidebar panel">
          <section>
            <h2>Compression</h2>
            <div className="mode-toggle">
              <button
                type="button"
                className={compressionMode === "quality" ? "active" : ""}
                onClick={() => setCompressionMode("quality")}
                disabled={running}
              >
                Quality
              </button>
              <button
                type="button"
                className={compressionMode === "target_size" ? "active" : ""}
                onClick={() => setCompressionMode("target_size")}
                disabled={running}
              >
                Target size
              </button>
            </div>
            {compressionMode === "quality" ? (
              <label className="field">
                <span>
                  Quality <strong>{quality}</strong>
                </span>
                <input
                  type="range"
                  min={1}
                  max={100}
                  value={quality}
                  onChange={(e) => setQuality(Number(e.target.value))}
                  disabled={running}
                />
              </label>
            ) : (
              <label className="field">
                <span>Target size (KB)</span>
                <input
                  type="number"
                  min={32}
                  max={512000}
                  value={targetSizeKb}
                  onChange={(e) => setTargetSizeKb(Number(e.target.value))}
                  disabled={running}
                />
              </label>
            )}
          </section>

          <section>
            <h2>Output</h2>
            <label className="field">
              <span>Format</span>
              <select
                value={outputFormat}
                onChange={(e) => setOutputFormat(e.target.value)}
                disabled={running}
              >
                {[...new Set([...IMAGE_FORMATS, ...VIDEO_FORMATS])].map((f) => (
                  <option key={f} value={f}>
                    {f === "auto" ? "Auto" : f.toUpperCase()}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Folder</span>
              <div className="row-input">
                <input
                  type="text"
                  readOnly
                  placeholder="Same as source"
                  value={outputDir ?? ""}
                />
                <button
                  type="button"
                  className="btn secondary"
                  onClick={pickOutputFolder}
                  disabled={running}
                >
                  …
                </button>
              </div>
            </label>
          </section>

          <section>
            <h2>VHS preset</h2>
            <label className="checkbox">
              <input
                type="checkbox"
                checked={applyVhs}
                onChange={(e) => setApplyVhs(e.target.checked)}
                disabled={running}
              />
              Apply VHS effect
            </label>
            <label className="field">
              <span>Preset</span>
              <select
                value={vhsPreset}
                onChange={(e) => handlePresetSelect(e.target.value)}
                disabled={running || !applyVhs}
              >
                {presets.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                  </option>
                ))}
              </select>
            </label>
            {selectedPreset && applyVhs && vhsPreset !== "custom" && (
              <p className="preset-desc">{selectedPreset.description}</p>
            )}
            {vhsPreset === "custom" && (
              <p className="preset-desc custom-badge">
                Custom
                {importedName ? ` — ${importedName}` : " — based on your edits"}
              </p>
            )}
            <div className="preset-actions">
              <button
                type="button"
                className="btn secondary"
                onClick={importPresetFile}
                disabled={running}
              >
                Import .json
              </button>
              <button
                type="button"
                className="btn ghost"
                onClick={exportPresetFile}
                disabled={running || !vhsSettings}
              >
                Export
              </button>
            </div>
          </section>
        </aside>

        <main className="main">
          <PreviewPanel
            previewSrc={previewSrc}
            loading={previewLoading}
            error={previewError}
            framePercent={framePercent}
            previewPath={previewPath}
            onFrameChange={setFramePercent}
          />

          <div
            className={`dropzone panel compact ${queue.length === 0 ? "empty" : ""}`}
            onClick={() => !running && queue.length === 0 && pickFiles()}
          >
            {queue.length === 0 ? (
              <p className="drop-sub">Drop files here or click to browse</p>
            ) : (
              <div className="queue-toolbar">
                <button
                  type="button"
                  className="btn secondary"
                  onClick={pickFiles}
                  disabled={running}
                >
                  Add files
                </button>
                <button
                  type="button"
                  className="btn ghost"
                  onClick={clearQueue}
                  disabled={running}
                >
                  Clear
                </button>
              </div>
            )}
          </div>

          {queue.length > 0 && (
            <div className="queue panel compact-queue">
              <ul>
                {queue.map((item, index) => (
                  <li
                    key={item.path}
                    className={`item status-${item.status} ${index === previewIndex ? "selected" : ""}`}
                    onClick={() => !running && setPreviewIndex(index)}
                  >
                    <div className="item-main">
                      <span className="item-name">{item.name}</span>
                      {item.outputBytes != null && (
                        <span className="item-size">
                          {formatBytes(item.outputBytes)}
                        </span>
                      )}
                    </div>
                    {!running && (
                      <button
                        type="button"
                        className="item-remove"
                        onClick={(e) => {
                          e.stopPropagation();
                          removeItem(index);
                        }}
                        aria-label={`Remove ${item.name}`}
                      >
                        ×
                      </button>
                    )}
                  </li>
                ))}
              </ul>
            </div>
          )}

          <footer className="action-bar panel">
            <div className="progress-wrap">
              <div className="progress-meta">
                <span>{statusLine}</span>
                {elapsedMs > 0 && (
                  <span className="elapsed">{formatDuration(elapsedMs)}</span>
                )}
              </div>
              <div className="progress-track">
                <div
                  className="progress-fill"
                  style={{ width: `${progress}%` }}
                />
              </div>
            </div>
            <div className="actions">
              {running ? (
                <button type="button" className="btn danger" onClick={cancelBatch}>
                  Cancel
                </button>
              ) : (
                <button
                  type="button"
                  className="btn primary"
                  onClick={startBatch}
                  disabled={queue.length === 0 || !vhsSettings}
                >
                  Process {queue.length || ""} file{queue.length !== 1 ? "s" : ""}
                </button>
              )}
            </div>
          </footer>
        </main>

        <aside className="editor-panel panel">
          <div className="editor-tabs">
            <button
              type="button"
              className={editorTab === "vhs" ? "active" : ""}
              onClick={() => setEditorTab("vhs")}
            >
              VHS
            </button>
            <button
              type="button"
              className={editorTab === "color" ? "active" : ""}
              onClick={() => setEditorTab("color")}
            >
              Color
            </button>
            <button
              type="button"
              className={editorTab === "audio" ? "active" : ""}
              onClick={() => setEditorTab("audio")}
            >
              Audio
            </button>
          </div>
          {editorTab === "vhs" && vhsSettings && (
            <VhsEditor
              settings={vhsSettings}
              disabled={running || !applyVhs}
              onChange={handleVhsSettingsChange}
            />
          )}
          {editorTab === "color" && (
            <ColorEditor
              settings={colorCorrection}
              disabled={running}
              onChange={handleColorChange}
            />
          )}
          {editorTab === "audio" && (
            <AudioEditor
              settings={audioVhs}
              presets={audioPresets}
              disabled={running}
              onModeChange={handleAudioModeChange}
              onChange={handleAudioChange}
            />
          )}
        </aside>
      </div>
    </div>
  );
}
