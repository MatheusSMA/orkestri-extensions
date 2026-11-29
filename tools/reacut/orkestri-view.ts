// Orkestri's "result only" view (added by github.com/MatheusSMA/orkestri-extensions, tools/reacut).
//
// When ORKESTRI_VIEW_FILE is set, the main process hands its text over (IPC "orkestri-file", polled once a
// second). "result": every panel but the program monitor is hidden (title bar and menus, media library,
// inspector, assistant, timeline, status bar) and the player, with its transport bar, fills the window;
// while the project has no clips a quiet notice stands in its place. Anything else, or no file: the normal
// layout. Without the variable nothing is added to the page and ReaCut behaves as upstream.
import { useEditorStore } from "./editor/store";

const CSS = `
html[data-orkestri-view="result"] .app-shell { grid-template-rows: minmax(0, 1fr) !important; padding: 0 !important; gap: 0 !important; }
html[data-orkestri-view="result"] .app-shell > .titlebar,
html[data-orkestri-view="result"] .app-shell > .app-status,
html[data-orkestri-view="result"] .editor-workspace > :not(.player-panel),
html[data-orkestri-view="result"] .editor-workspace > .player-panel > .panel-heading { display: none !important; }
html[data-orkestri-view="result"] .editor-workspace { grid-template-columns: minmax(0, 1fr) !important; grid-template-rows: minmax(0, 1fr) !important; gap: 0 !important; }
html[data-orkestri-view="result"] .editor-workspace > .player-panel { grid-column: 1 !important; grid-row: 1 !important; border: 0 !important; border-radius: 0 !important; }
.orkestri-waiting { position: fixed; inset: 0; z-index: 50; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; padding: 24px; text-align: center; background: var(--ok-151515ff, #151515); }
.orkestri-waiting[hidden] { display: none; }
.orkestri-waiting strong { font-size: 15px; font-weight: 500; color: var(--ok-dededeff, #dedede); }
.orkestri-waiting span { font-size: 12px; color: var(--ok-8d8d8dff, #8d8d8d); }
`;

const read = (globalThis as any).orkestri?.read as undefined | ((kind: string) => Promise<string | null | false>);
let mode: string | undefined;
let notice: HTMLDivElement | undefined;

function render() {
  if (!notice) {
    const style = document.createElement("style");
    style.textContent = CSS;
    notice = document.createElement("div");
    notice.className = "orkestri-waiting";
    notice.innerHTML = "<strong>Aguardando um projeto…</strong><span>O agente abre ou cria um projeto e o vídeo aparece aqui.</span>";
    document.head.append(style);
    document.body.append(notice);
    useEditorStore.subscribe(render);
  }
  const result = mode === "result";
  document.documentElement.dataset.orkestriView = result ? "result" : "tools";
  // No project open: ReaCut always holds one, so an empty one (no clips) is the start state.
  notice.hidden = !(result && useEditorStore.getState().project.clips.length === 0);
}

async function tick() {
  const text = await read!("view").catch(() => null);
  if (text === false) return; // ORKESTRI_VIEW_FILE unset: upstream layout.
  // A missing file reads as "" (tools); a failed read (null) keeps the current view.
  const next = text === null ? mode : text.trim() === "result" ? "result" : "tools";
  if (next !== mode || !notice) {
    mode = next;
    render();
  }
  setTimeout(tick, 1000);
}
if (read) void tick();
