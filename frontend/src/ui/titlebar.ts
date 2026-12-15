import { el, q, setHidden } from './dom';

export interface TitlebarState { own: boolean; desktop: boolean; setting: boolean }

const ICONS = {
  minimize: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M3.5 8.5h9"/></svg>',
  maximize: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="3.5" y="3.5" width="9" height="9" rx="0.5"/></svg>',
  restore: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="3.5" y="5.5" width="7" height="7" rx="0.5"/><path d="M5.5 5.5v-2h7v7h-2"/></svg>',
  close: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M4 4l8 8M12 4l-8 8"/></svg>',
};
const EDGES = ['North', 'South', 'East', 'West', 'NorthEast', 'NorthWest', 'SouthEast', 'SouthWest'] as const;

let state: TitlebarState | null = null;
const inDesktop = (): boolean => '__TAURI_INTERNALS__' in window;
const isMac = (): boolean => /Mac/.test(navigator.platform || navigator.userAgent);

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  if (!inDesktop() || isMac()) return null;
  try {
    const core = await import('@tauri-apps/api/core');
    return await core.invoke<T>(cmd, args);
  } catch {
    return null;
  }
}

export const titlebarState = (): TitlebarState | null => state;

export class WindowControls {
  private readonly box: HTMLElement;
  private readonly edges: HTMLElement;
  private maxed = false;

  constructor(private readonly header: HTMLElement) {
    this.box = el(`<div class="fx-winctl" role="group" aria-label="Window">
      <button class="fx-winctl-btn" type="button" data-w="min" title="Minimize" aria-label="Minimize">${ICONS.minimize}</button>
      <button class="fx-winctl-btn" type="button" data-w="max" title="Maximize" aria-label="Maximize">${ICONS.maximize}</button>
      <button class="fx-winctl-btn fx-winctl-close" type="button" data-w="close" title="Close" aria-label="Close">${ICONS.close}</button>
    </div>`);
    this.edges = el(`<div class="fx-resize-edges" aria-hidden="true">${EDGES.map((d) => `<div class="fx-resize" data-dir="${d}"></div>`).join('')}</div>`);
    header.appendChild(this.box);
    document.body.appendChild(this.edges);
    this.apply(document.documentElement.classList.contains('has-own-titlebar'));
    for (const b of Array.from(this.box.querySelectorAll<HTMLButtonElement>('[data-w]'))) b.addEventListener('click', () => void this.act(b.dataset.w as string));
    for (const edge of Array.from(this.edges.querySelectorAll<HTMLElement>('[data-dir]'))) {
      edge.addEventListener('mousedown', (e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        void this.win().then((w) => w?.startResizeDragging(edge.dataset.dir as (typeof EDGES)[number]));
      });
    }
  }

  private async win() {
    if (!inDesktop()) return null;
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    return getCurrentWindow();
  }

  async start(): Promise<void> {
    state = await invoke<TitlebarState>('titlebar_get');
    if (state) this.apply(state.own);
    const w = await this.win();
    if (!w || isMac()) return;
    await w.onResized(() => void this.syncMax());
    await this.syncMax();
  }

  private apply(own: boolean): void {
    if (document.documentElement.classList.contains('has-own-titlebar') !== own) document.documentElement.classList.toggle('has-own-titlebar', own);
    setHidden(this.box, !own);
    setHidden(this.edges, !own || !/Linux/.test(navigator.platform || navigator.userAgent));
    for (const n of [this.header, q(this.header, '.fx-doc-title'), q(this.header, '.fx-menubar-host')]) {
      if (own) n.setAttribute('data-tauri-drag-region', '');
      else if (!document.documentElement.classList.contains('has-overlay-titlebar')) n.removeAttribute('data-tauri-drag-region');
    }
  }

  private async syncMax(): Promise<void> {
    const w = await this.win();
    const on = !!(await w?.isMaximized().catch(() => false));
    if (on === this.maxed) return;
    this.maxed = on;
    const b = q<HTMLButtonElement>(this.box, '[data-w="max"]');
    b.innerHTML = on ? ICONS.restore : ICONS.maximize;
    b.title = on ? 'Restore' : 'Maximize';
    b.setAttribute('aria-label', b.title);
  }

  private async act(what: string): Promise<void> {
    const w = await this.win();
    if (!w) return;
    if (what === 'min') await w.minimize();
    if (what === 'max') await w.toggleMaximize();
    if (what === 'close') await w.close();
  }

  async useDesktopTitlebar(on: boolean): Promise<TitlebarState | null> {
    const next = await invoke<TitlebarState>('titlebar_set', { desktop: on });
    if (next) {
      state = next;
      this.apply(next.own);
    }
    return state;
  }
}
