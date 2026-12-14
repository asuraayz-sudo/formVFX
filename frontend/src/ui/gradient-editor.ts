import { Dialog } from './dialogs';
import { el, q, setClass, setText } from './dom';
import { checkbox, Scrub, Swatch } from './widgets';

/** One gradient stop as the engine sends it: [position 0..1, r, g, b, a]. */
export type GradStop = [number, number, number, number, number];

const clamp01 = (v: number): number => Math.min(1, Math.max(0, v));

function sample(stops: GradStop[], t: number): [number, number, number, number] {
  if (!stops.length) return [0, 0, 0, 1];
  if (t <= stops[0][0]) return [stops[0][1], stops[0][2], stops[0][3], stops[0][4]];
  for (let i = 1; i < stops.length; i++) {
    const a = stops[i - 1];
    const b = stops[i];
    if (t <= b[0]) {
      const u = b[0] > a[0] ? (t - a[0]) / (b[0] - a[0]) : 1;
      return [a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u, a[3] + (b[3] - a[3]) * u, a[4] + (b[4] - a[4]) * u];
    }
  }
  const z = stops[stops.length - 1];
  return [z[1], z[2], z[3], z[4]];
}

function css(s: GradStop | [number, number, number, number], from = 0): string {
  const c = (v: number): number => Math.round(clamp01(v) * 255);
  return `rgba(${c(s[from])}, ${c(s[from + 1])}, ${c(s[from + 2])}, ${clamp01(s[from + 3]).toFixed(3)})`;
}

/** The background for a gradient preview: the stops as a CSS linear-gradient, left to right. */
export function gradientCss(stops: GradStop[]): string {
  if (!stops.length) return 'transparent';
  const parts = [...stops].sort((a, b) => a[0] - b[0]).map((s) => `${css(s, 1)} ${(s[0] * 100).toFixed(2)}%`);
  return `linear-gradient(to right, ${parts.join(', ')})`;
}

class GradientEditor extends Dialog {
  private readonly fill = el('<div class="fx-gx-fill"></div>');
  private readonly strip = el('<div class="fx-gx-stops" title="Click to add a stop; drag a stop to move it, or down off the bar to remove it"></div>');
  private readonly swatch: Swatch;
  private readonly opacity: Scrub;
  private readonly location: Scrub;
  private readonly remove: HTMLButtonElement;
  private readonly preview: HTMLInputElement;
  private readonly hint = el('<p class="cv-note fx-gx-hint"></p>');
  private stops: GradStop[] = [];
  private original: GradStop[] = [];
  private sel = 0;
  private marks: HTMLElement[] = [];
  private live: ((s: GradStop[]) => void) | null = null;
  private resolve: ((v: GradStop[] | null) => void) | null = null;

  constructor() {
    super('Gradient Editor', 520);
    this.scrim.classList.add('cv-scrim-through');
    const bar = el('<div class="fx-gx-bar"></div>');
    bar.appendChild(this.fill);
    this.body.append(bar, this.strip);
    this.swatch = new Swatch([1, 1, 1, 1], (rgb) => this.edit((s) => { s[1] = rgb[0]; s[2] = rgb[1]; s[3] = rgb[2]; }), 'gradientEditor.color');
    this.opacity = new Scrub({ value: 100, min: 0, max: 100, step: 1, decimals: 0, suffix: '%', onChange: (v) => this.edit((s) => { s[4] = v / 100; }), id: 'gradientEditor.opacity' });
    this.location = new Scrub({ value: 0, min: 0, max: 100, step: 0.5, decimals: 1, suffix: '%', onChange: (v) => this.moveSel(v / 100), id: 'gradientEditor.location' });
    const row = el('<div class="fx-gx-fields"></div>');
    const lab = (t: string, c: HTMLElement): HTMLElement => {
      const f = el('<label class="fx-gx-field"><span></span></label>');
      setText(q(f, 'span'), t);
      f.appendChild(c);
      return f;
    };
    this.remove = el<HTMLButtonElement>('<button class="cv-btn cv-btn-ghost" type="button">Delete Stop</button>');
    this.remove.addEventListener('click', () => this.deleteSel());
    const reverse = el<HTMLButtonElement>('<button class="cv-btn cv-btn-ghost" type="button" title="Mirror the stops end to end">Reverse</button>');
    reverse.addEventListener('click', () => {
      this.stops = this.stops.map((s) => [1 - s[0], s[1], s[2], s[3], s[4]] as GradStop).sort((a, b) => a[0] - b[0]);
      this.sel = this.stops.length - 1 - this.sel;
      this.changed(true);
    });
    row.append(lab('Color', this.swatch.el), lab('Opacity', this.opacity.el), lab('Location', this.location.el), this.remove, reverse);
    this.body.append(row, this.hint);
    setText(this.hint, 'Click below the bar to add a stop. Drag a stop to move it, or drag it down off the bar to remove it.');
    this.preview = checkbox(true, () => this.push(), 'gradientEditor.preview');
    const pv = el('<label class="fx-gx-preview"></label>');
    pv.append(this.preview, document.createTextNode('Preview'));
    this.foot.appendChild(pv);
    this.button('Cancel', 'ghost', () => this.finish(null));
    this.button('OK', 'primary', () => this.finish(this.sorted()));
    this.onClose = () => this.finish(null);
    this.strip.addEventListener('pointerdown', (e) => this.stripDown(e));
    this.scrim.addEventListener('keydown', (e) => {
      if ((e.key === 'Delete' || e.key === 'Backspace') && !(e.target as HTMLElement).closest('input, .fx-scrub')) {
        e.preventDefault();
        this.deleteSel();
      }
    });
  }

  ask(stops: GradStop[], live: (s: GradStop[]) => void): Promise<GradStop[] | null> {
    this.original = stops.map((s) => [...s] as GradStop);
    this.stops = this.original.length >= 2 ? this.original.map((s) => [...s] as GradStop) : [[0, 1, 1, 1, 1], [1, 0, 0, 0, 1]];
    this.stops.sort((a, b) => a[0] - b[0]);
    this.sel = 0;
    this.live = live;
    this.preview.checked = true;
    this.rebuild();
    this.open();
    return new Promise((r) => { this.resolve = r; });
  }

  private sorted(): GradStop[] {
    return [...this.stops].sort((a, b) => a[0] - b[0]).map((s) => [clamp01(s[0]), s[1], s[2], s[3], clamp01(s[4])] as GradStop);
  }

  private push(): void {
    if (!this.live) return;
    this.live(this.preview.checked ? this.sorted() : this.original);
  }

  private finish(v: GradStop[] | null): void {
    const r = this.resolve;
    if (!r) return;
    this.resolve = null;
    if (v === null) this.live?.(this.original);
    this.live = null;
    if (this.isOpen) this.close();
    r(v);
  }

  private rebuild(): void {
    for (const m of this.marks) m.remove();
    this.marks = this.stops.map((_, i) => {
      const m = el<HTMLButtonElement>('<button class="fx-gx-stop" type="button" aria-label="Gradient stop"><span></span></button>');
      m.dataset.automationId = `gradientEditor.stop.${i}`;
      this.strip.appendChild(m);
      return m;
    });
    this.changed(false);
  }

  private changed(live: boolean): void {
    this.fill.style.background = gradientCss(this.stops);
    this.stops.forEach((s, i) => {
      const m = this.marks[i];
      if (!m) return;
      m.style.left = `${(clamp01(s[0]) * 100).toFixed(3)}%`;
      (m.firstElementChild as HTMLElement).style.background = css(s, 1);
      setClass(m, 'is-selected', i === this.sel);
    });
    const s = this.stops[this.sel];
    if (s) {
      this.swatch.set([s[1], s[2], s[3], 1]);
      this.opacity.set(Math.round(s[4] * 100));
      this.location.set(Math.round(s[0] * 1000) / 10);
    }
    this.remove.disabled = this.stops.length <= 2;
    if (live) this.push();
  }

  private edit(f: (s: GradStop) => void): void {
    const s = this.stops[this.sel];
    if (!s) return;
    f(s);
    this.changed(true);
  }

  private moveSel(pos: number): void {
    const s = this.stops[this.sel];
    if (!s) return;
    s[0] = clamp01(pos);
    this.changed(true);
  }

  private deleteSel(): void {
    if (this.stops.length <= 2) return;
    this.stops.splice(this.sel, 1);
    this.sel = Math.min(this.sel, this.stops.length - 1);
    this.rebuild();
    this.push();
  }

  private stripDown(e: PointerEvent): void {
    if (e.button !== 0) return;
    e.preventDefault();
    const r = this.strip.getBoundingClientRect();
    const at = (x: number): number => clamp01((x - r.left) / Math.max(1, r.width));
    const hit = (e.target as HTMLElement).closest<HTMLElement>('.fx-gx-stop');
    let i = hit ? this.marks.indexOf(hit) : -1;
    if (i < 0) {
      const t = at(e.clientX);
      const c = sample(this.sorted(), t);
      this.stops.push([t, c[0], c[1], c[2], c[3]]);
      i = this.stops.length - 1;
      this.sel = i;
      this.rebuild();
      this.push();
    } else {
      this.sel = i;
      this.changed(false);
    }
    const stop = this.stops[i];
    const mark = this.marks[i];
    const keep = stop[0];
    let gone = false;
    this.strip.setPointerCapture(e.pointerId);
    const move = (ev: PointerEvent): void => {
      const off = ev.clientY - r.bottom > 28 && this.stops.length > 2;
      if (off !== gone) {
        gone = off;
        setClass(mark, 'is-leaving', off);
      }
      stop[0] = off ? keep : at(ev.clientX);
      this.changed(true);
    };
    const up = (): void => {
      this.strip.removeEventListener('pointermove', move);
      this.strip.removeEventListener('pointerup', up);
      this.strip.removeEventListener('pointercancel', up);
      if (gone) this.deleteSel();
    };
    this.strip.addEventListener('pointermove', move);
    this.strip.addEventListener('pointerup', up);
    this.strip.addEventListener('pointercancel', up);
  }
}

let editor: GradientEditor | null = null;

/** Opens the Gradient Editor on `stops`. `live` gets every change while Preview is on (and the originals on Cancel); resolves to the new stops, or null on Cancel. */
export function editGradient(stops: GradStop[], live: (s: GradStop[]) => void): Promise<GradStop[] | null> {
  editor ??= new GradientEditor();
  return editor.ask(stops, live);
}
