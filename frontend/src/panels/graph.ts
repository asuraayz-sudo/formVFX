import type { Ctx } from '../app/ctx';
import { el, setClass, setHidden } from '../ui/dom';
import { icon } from '../ui/icons';
import { contextMenu, type PopupEntry } from '../ui/popup';
import { GraphSide, MODIFIER_KINDS } from './graph-side';
import { keyframeMenu } from './keymenu';

export interface GraphEasing {
  preset: string;
  direction: string;
  strength: number;
  overshoot: number | null;
  period: number | null;
  bounces: number | null;
  bounciness: number | null;
}

export interface GraphKey {
  time: number;
  layerTime: number;
  value: number[];
  in: string;
  out: string;
  inEase: Array<{ speed: number; influence: number } | null>;
  outEase: Array<{ speed: number; influence: number } | null>;
  selected: boolean;
  easing?: GraphEasing | null;
  tangent?: string;
}

export interface GraphModifier {
  id: number;
  kind: string;
  label: string;
  enabled: boolean;
  dim: number | null;
  influence: number;
  params: Record<string, unknown>;
  analysed: boolean;
  beats: number | null;
}

export interface GraphProp {
  uid: number;
  name: string;
  dims: number;
  spatial: boolean;
  values: number[][];
  speeds: number[][];
  keyed?: number[][];
  keys: GraphKey[];
  modifiers: GraphModifier[];
}

const COLORS = ['#ff6b6b', '#5fd068', '#5aa9ff', '#f6c453'];

type GDrag =
  | { kind: 'key'; prop: number; t0: number; v0: number; time: number; merge: string; applied: number; valueApplied: number; dim: number }
  | { kind: 'handle'; layer: number; prop: number; time: number; side: 'in' | 'out'; dim: number | null; keyTime: number; keyValue: number; span: number; speed: number; merge: string }
  | { kind: 'marquee'; x0: number; y0: number; x1: number; y1: number; add: boolean };

interface Handle {
  x: number;
  y: number;
  kx: number;
  ky: number;
  layer: number;
  prop: GraphProp;
  key: GraphKey;
  side: 'in' | 'out';
  dim: number | null;
  keyValue: number;
  span: number;
  speed: number;
}

const EASED = new Set(['bezier', 'autobezier', 'continuousbezier', 'continuous']);

export class GraphView {
  private readonly canvas: HTMLCanvasElement;
  private targets: Array<[number, number]> = [];
  private data: Array<{ layer: number; prop: GraphProp }> = [];
  private range: [number, number] = [0, 1];
  private toX: (t: number) => number = (t) => t;
  private visible = false;
  private dpr = 1;
  private vmin = 0;
  private vmax = 1;
  private mode: 'value' | 'speed' = 'value';
  private drag: GDrag | null = null;
  private pressing: Promise<void> = Promise.resolve();
  private loading = false;
  private dirty = false;
  private readonly side: GraphSide;
  private sideOn = true;

  constructor(private readonly ctx: Ctx, private readonly host: HTMLElement) {
    const bar = el(`<div class="fx-graph-bar">
      <button class="cv-icon-btn" type="button" data-m="value" title="Value Graph: the curve shows the property's value over time. Drag a keyframe up or down to change its value" aria-label="Value Graph">${icon('graph', 14)}</button>
      <button class="cv-icon-btn" type="button" data-m="speed" title="Speed Graph: the curve shows how fast the value changes. Drag the handles to ease in and out" aria-label="Speed Graph">${icon('sMotionBlur', 14)}</button>
      <span class="cv-sep"></span>
      <button class="fx-link" type="button" data-c="keys.interpolation" data-p='{"interpolation":"hold"}' title="Hold: keep the value fixed until the next keyframe, then jump">Hold</button>
      <button class="fx-link" type="button" data-c="keys.interpolation" data-p='{"interpolation":"linear"}' title="Linear: change at a steady rate between selected keyframes">Linear</button>
      <button class="fx-link" type="button" data-c="keys.interpolation" data-p='{"interpolation":"autoBezier"}' title="Auto Bezier: a smooth curve through selected keyframes, set for you">Auto</button>
      <button class="fx-link" type="button" data-c="keys.easyEase" title="Easy Ease: start and end gently on selected keyframes (F9)">Easy Ease</button>
      <button class="fx-link" type="button" data-c="keys.easyEaseIn" title="Ease In: slow down gently as the value arrives at selected keyframes">Ease In</button>
      <button class="fx-link" type="button" data-c="keys.easyEaseOut" title="Ease Out: leave selected keyframes gently, then speed up">Ease Out</button>
      <button class="fx-link" type="button" data-c="prop.separateDimensions" title="Separate Dimensions: animate X, Y and Z of a position on their own curves">Separate</button>
      <span class="fx-graph-grow"></span>
      <button class="cv-icon-btn is-active" type="button" data-side title="Keyframe Inspector: time, value, interpolation, easing and modifiers of the selected keyframes" aria-label="Keyframe Inspector" data-automation-id="graph.inspectorToggle">${icon('panelProps', 14)}</button>
    </div>`);
    this.canvas = el<HTMLCanvasElement>('<canvas class="fx-graph-canvas" data-automation-id="timeline.graph"></canvas>');
    this.side = new GraphSide(ctx);
    const body = el('<div class="fx-graph-body"></div>');
    body.append(this.canvas, this.side.el);
    host.append(bar, body);
    const sideBtn = bar.querySelector<HTMLElement>('[data-side]') as HTMLElement;
    sideBtn.addEventListener('click', () => {
      this.sideOn = !this.sideOn;
      setClass(sideBtn, 'is-active', this.sideOn);
      setHidden(this.side.el, !this.sideOn);
    });
    this.canvas.addEventListener('contextmenu', (e) => void this.menu(e));
    for (const b of Array.from(bar.querySelectorAll<HTMLElement>('[data-m]'))) {
      b.addEventListener('click', () => {
        this.mode = b.dataset.m as 'value' | 'speed';
        this.drawNow();
      });
    }
    for (const b of Array.from(bar.querySelectorAll<HTMLElement>('[data-c]'))) {
      b.addEventListener('click', () => void ctx.run(b.dataset.c as string, b.dataset.p ? JSON.parse(b.dataset.p) : {}));
    }
    this.canvas.addEventListener('pointerdown', (e) => {
      this.pressing = this.down(e);
    });
    this.canvas.addEventListener('pointermove', (e) => this.move(e));
    this.canvas.addEventListener('pointerup', () => void this.pressing.then(() => this.up()));
  }

  setVisible(on: boolean): void {
    this.visible = on;
    if (on) {
      this.resized();
      void this.load();
    }
  }

  resized(): void {
    if (!this.visible) return;
    this.dpr = window.devicePixelRatio || 1;
    const r = this.canvas.getBoundingClientRect();
    const w = Math.max(1, Math.round(r.width * this.dpr));
    const h = Math.max(1, Math.round(r.height * this.dpr));
    if (this.canvas.width !== w || this.canvas.height !== h) {
      this.canvas.width = w;
      this.canvas.height = h;
    }
    this.drawNow();
  }

  setTargets(t: Array<[number, number]>, t0: number, t1: number, toX: (t: number) => number): void {
    this.targets = t;
    this.range = [t0, t1];
    this.toX = toX;
    if (this.visible) void this.load();
  }

  private async load(): Promise<void> {
    if (this.loading) {
      this.dirty = true;
      return;
    }
    this.loading = true;
    try {
      do {
        this.dirty = false;
        const byLayer = new Map<number, number[]>();
        for (const [l, p] of this.targets) byLayer.set(l, [...(byLayer.get(l) ?? []), p]);
        const out: Array<{ layer: number; prop: GraphProp }> = [];
        for (const [layer, props] of byLayer) {
          const r = await this.ctx.client.call<{ props: GraphProp[] }>('ui.graph', { layer, props, t0: this.range[0], t1: this.range[1], samples: 240 });
          for (const p of r.props) out.push({ layer, prop: p });
        }
        this.data = out;
      } while (this.dirty);
    } catch {
      this.data = [];
    } finally {
      this.loading = false;
    }
    this.side.sync(this.data);
    this.drawNow();
  }

  private async menu(e: MouseEvent): Promise<void> {
    e.preventDefault();
    if (this.drag) return;
    const r = this.canvas.getBoundingClientRect();
    const x = e.clientX - r.left;
    const y = e.clientY - r.top;
    const h = this.mode === 'value' ? this.hit(x, y) : null;
    const marker = this.mode === 'speed' ? this.handles(r.height).find((m) => Math.hypot(m.kx - x, m.ky - y) <= 6) : null;
    const target = h ? { layer: this.layerOf(h.prop.uid), prop: h.prop, key: h.key } : marker ? { layer: marker.layer, prop: marker.prop, key: marker.key } : null;
    const add = (layer: number, prop: GraphProp): PopupEntry => ({
      label: `Add Modifier to ${prop.name}`,
      children: MODIFIER_KINDS.map(([kind, label]): PopupEntry => ({ label, run: () => void this.ctx.run('prop.addModifier', { layer, prop: prop.uid, kind }) })),
    });
    const visible = this.data.map((d) => ({ layer: d.layer, prop: d.prop.uid }));
    const general: PopupEntry[] = [
      { label: 'Select All Keyframes', enabled: visible.length > 0, run: () => void this.ctx.run('keys.selectAll', { visible }) },
      { label: 'Deselect Keyframes', run: () => void this.ctx.run('keys.select', { keys: [] }) },
    ];
    if (target) {
      const ensure = async (): Promise<void> => {
        if (!target.key.selected) await this.ctx.run('keys.select', { keys: [{ layer: target.layer, prop: target.prop.uid, time: target.key.layerTime }] });
      };
      const items = keyframeMenu(this.ctx, ensure);
      items.push('-', add(target.layer, target.prop), ...this.bakeItems(target.layer, target.prop), '-', ...general);
      contextMenu(e.clientX, e.clientY, items);
      return;
    }
    const items: PopupEntry[] = [...general];
    for (const d of this.data) items.push('-', add(d.layer, d.prop), ...this.bakeItems(d.layer, d.prop));
    contextMenu(e.clientX, e.clientY, items);
  }

  private bakeItems(layer: number, prop: GraphProp): PopupEntry[] {
    if (!prop.modifiers.length) return [];
    return [{ label: `Bake Modifiers of ${prop.name} into Keyframes`, run: () => void this.ctx.run('prop.bakeModifiers', { layer, prop: prop.uid }) }];
  }

  draw(t0: number, t1: number, toX: (t: number) => number): void {
    this.range = [t0, t1];
    this.toX = toX;
    this.drawNow();
  }

  private yOf(v: number, H: number): number {
    const pad = 24;
    return H - pad - ((v - this.vmin) / Math.max(1e-9, this.vmax - this.vmin)) * (H - pad * 2);
  }

  private vOf(y: number, H: number): number {
    const pad = 24;
    return this.vmin + ((H - pad - y) / (H - pad * 2)) * (this.vmax - this.vmin);
  }

  private timeAt(x: number): number {
    const x0 = this.toX(0);
    const pps = (this.toX(1) - x0) || 1;
    return (x - x0) / pps;
  }

  private handles(H: number): Handle[] {
    const out: Handle[] = [];
    for (const { layer, prop } of this.data) {
      const keys = prop.keys;
      keys.forEach((k, i) => {
        const sides: Array<['in' | 'out', GraphKey | undefined]> = [['in', keys[i - 1]], ['out', keys[i + 1]]];
        for (const [side, other] of sides) {
          if (!other || !EASED.has((side === 'in' ? k.in : k.out).toLowerCase())) continue;
          const eases = side === 'in' ? k.inEase : k.outEase;
          const span = Math.abs(k.time - other.time);
          const dir = side === 'in' ? -1 : 1;
          if (this.mode === 'value') {
            if (prop.spatial) continue;
            k.value.forEach((v, d) => {
              const ease = eases[d] ?? eases[0];
              if (!ease) return;
              const dt = span * ease.influence;
              out.push({ x: this.toX(k.time + dir * dt), y: this.yOf(v + dir * ease.speed * dt, H), kx: this.toX(k.time), ky: this.yOf(v, H), layer, prop, key: k, side, dim: k.value.length > 1 ? d : null, keyValue: v, span, speed: ease.speed });
            });
          } else {
            const ease = eases[0];
            if (!ease) continue;
            const dt = span * ease.influence;
            const y = this.yOf(ease.speed, H);
            out.push({ x: this.toX(k.time + dir * dt), y, kx: this.toX(k.time), ky: y, layer, prop, key: k, side, dim: null, keyValue: ease.speed, span, speed: ease.speed });
          }
        }
      });
    }
    return out;
  }

  private drawNow(): void {
    if (!this.visible) return;
    const g = this.canvas.getContext('2d') as CanvasRenderingContext2D;
    const W = this.canvas.width / this.dpr;
    const H = this.canvas.height / this.dpr;
    g.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    g.fillStyle = getComputedStyle(this.host).getPropertyValue('--fx-track-bg').trim() || '#121114';
    g.fillRect(0, 0, W, H);
    if (!this.data.length) {
      g.fillStyle = '#717072';
      g.font = '12px system-ui, sans-serif';
      g.fillText('Select an animated property to see its curve.', 16, 24);
      return;
    }
    let lo = Infinity;
    let hi = -Infinity;
    for (const { prop } of this.data) {
      const rows = this.mode === 'value' ? prop.values : prop.speeds;
      for (const r of rows) for (let i = 1; i < r.length; i++) {
        lo = Math.min(lo, r[i]);
        hi = Math.max(hi, r[i]);
      }
    }
    if (!Number.isFinite(lo)) {
      lo = 0;
      hi = 1;
    }
    if (hi - lo < 1e-6) {
      lo -= 1;
      hi += 1;
    }
    const m = (hi - lo) * 0.08;
    this.vmin = lo - m;
    this.vmax = hi + m;
    g.strokeStyle = 'rgba(255,255,255,0.06)';
    g.fillStyle = '#717072';
    g.font = '10px system-ui, sans-serif';
    for (let i = 0; i <= 4; i++) {
      const v = this.vmin + ((this.vmax - this.vmin) * i) / 4;
      const y = Math.round(this.yOf(v, H)) + 0.5;
      g.beginPath();
      g.moveTo(0, y);
      g.lineTo(W, y);
      g.stroke();
      g.fillText(v.toFixed(1), 4, y - 3);
    }
    for (const { prop } of this.data) {
      const rows = this.mode === 'value' ? prop.values : prop.speeds;
      const dims = Math.max(1, (rows[0]?.length ?? 1) - 1);
      if (this.mode === 'value' && prop.keyed?.length) {
        g.setLineDash([4, 4]);
        g.lineWidth = 1;
        for (let d = 0; d < dims; d++) {
          g.strokeStyle = COLORS[d % COLORS.length];
          g.globalAlpha = 0.45;
          g.beginPath();
          prop.keyed.forEach((r, i) => {
            const x = this.toX(r[0]);
            const y = this.yOf(r[d + 1], H);
            if (i) g.lineTo(x, y);
            else g.moveTo(x, y);
          });
          g.stroke();
        }
        g.globalAlpha = 1;
        g.setLineDash([]);
      }
      for (let d = 0; d < dims; d++) {
        g.strokeStyle = COLORS[d % COLORS.length];
        g.lineWidth = 1.5;
        g.beginPath();
        rows.forEach((r, i) => {
          const x = this.toX(r[0]);
          const y = this.yOf(r[d + 1], H);
          if (i) g.lineTo(x, y);
          else g.moveTo(x, y);
        });
        g.stroke();
      }
      if (this.mode === 'value') {
        for (const k of prop.keys) {
          for (let d = 0; d < Math.min(dims, k.value.length); d++) {
            const x = this.toX(k.time);
            const y = this.yOf(k.value[d], H);
            g.fillStyle = k.selected ? '#f97316' : '#e8e8ee';
            g.fillRect(x - 4, y - 4, 8, 8);
            g.strokeStyle = 'rgba(0,0,0,0.6)';
            g.lineWidth = 1;
            g.strokeRect(x - 4, y - 4, 8, 8);
          }
        }
      }
    }
    const accent = getComputedStyle(this.host).getPropertyValue('--accent-color').trim() || '#f97316';
    for (const h of this.handles(H)) {
      if (this.mode === 'speed') {
        g.fillStyle = h.key.selected ? accent : '#e8e8ee';
        g.fillRect(h.kx - 3.5, h.ky - 3.5, 7, 7);
      }
      if (!h.key.selected) continue;
      g.strokeStyle = accent;
      g.lineWidth = 1;
      g.beginPath();
      g.moveTo(h.kx, h.ky);
      g.lineTo(h.x, h.y);
      g.stroke();
      g.fillStyle = '#ffffff';
      g.beginPath();
      g.arc(h.x, h.y, 4, 0, Math.PI * 2);
      g.fill();
      g.strokeStyle = accent;
      g.stroke();
    }
    const d = this.drag;
    if (d?.kind === 'marquee') {
      const x = Math.min(d.x0, d.x1);
      const y = Math.min(d.y0, d.y1);
      g.fillStyle = 'rgba(249,115,22,0.10)';
      g.fillRect(x, y, Math.abs(d.x1 - d.x0), Math.abs(d.y1 - d.y0));
      g.strokeStyle = accent;
      g.lineWidth = 1;
      g.setLineDash([3, 3]);
      g.strokeRect(Math.round(x) + 0.5, Math.round(y) + 0.5, Math.round(Math.abs(d.x1 - d.x0)), Math.round(Math.abs(d.y1 - d.y0)));
      g.setLineDash([]);
    }
  }

  private inMarquee(d: { x0: number; y0: number; x1: number; y1: number }): Array<{ layer: number; prop: number; time: number }> {
    const H = this.canvas.height / this.dpr;
    const [xa, xb] = [Math.min(d.x0, d.x1), Math.max(d.x0, d.x1)];
    const [ya, yb] = [Math.min(d.y0, d.y1), Math.max(d.y0, d.y1)];
    const out: Array<{ layer: number; prop: number; time: number }> = [];
    for (const { layer, prop } of this.data) {
      for (const k of prop.keys) {
        const x = this.toX(k.time);
        if (x < xa || x > xb) continue;
        const ys = this.mode === 'value' ? k.value.map((v) => this.yOf(v, H)) : this.handles(H).filter((h) => h.key === k).map((h) => h.ky);
        if (ys.some((y) => y >= ya && y <= yb)) out.push({ layer, prop: prop.uid, time: k.layerTime });
      }
    }
    return out;
  }

  private hitHandle(x: number, y: number): Handle | null {
    const H = this.canvas.height / this.dpr;
    for (const h of this.handles(H)) if (h.key.selected && Math.hypot(h.x - x, h.y - y) <= 7) return h;
    return null;
  }

  private hit(x: number, y: number): { prop: GraphProp; key: GraphKey; dim: number } | null {
    const H = this.canvas.height / this.dpr;
    for (const { prop } of this.data) {
      for (const k of prop.keys) {
        for (let d = 0; d < k.value.length; d++) {
          if (Math.abs(this.toX(k.time) - x) <= 6 && Math.abs(this.yOf(k.value[d], H) - y) <= 6) return { prop, key: k, dim: d };
        }
      }
    }
    return null;
  }

  private layerOf(uid: number): number {
    return this.data.find((d) => d.prop.uid === uid)?.layer ?? 0;
  }

  private async down(e: PointerEvent): Promise<void> {
    if (e.button !== 0) return;
    const r = this.canvas.getBoundingClientRect();
    const x = e.clientX - r.left;
    const y = e.clientY - r.top;
    const hh = this.hitHandle(x, y);
    if (hh) {
      this.canvas.setPointerCapture(e.pointerId);
      this.drag = { kind: 'handle', layer: hh.layer, prop: hh.prop.uid, time: hh.key.layerTime, side: hh.side, dim: hh.dim, keyTime: hh.key.time, keyValue: hh.keyValue, span: hh.span, speed: hh.speed, merge: await this.ctx.gesture() };
      return;
    }
    if (this.mode === 'speed') {
      const marker = this.handles(this.canvas.height / this.dpr).find((m) => Math.hypot(m.kx - x, m.ky - y) <= 6);
      if (marker) await this.ctx.run('keys.select', { keys: [{ layer: marker.layer, prop: marker.prop.uid, time: marker.key.layerTime }], add: e.shiftKey });
      else this.startMarquee(e, x, y);
      return;
    }
    const h = this.hit(x, y);
    if (!h) {
      this.startMarquee(e, x, y);
      return;
    }
    this.canvas.setPointerCapture(e.pointerId);
    await this.ctx.run('keys.select', { keys: [{ layer: this.layerOf(h.prop.uid), prop: h.prop.uid, time: h.key.layerTime }], add: e.shiftKey });
    this.drag = { kind: 'key', prop: h.prop.uid, t0: x, v0: y, time: h.key.layerTime, merge: await this.ctx.gesture(), applied: 0, valueApplied: 0, dim: h.dim };
  }

  private startMarquee(e: PointerEvent, x: number, y: number): void {
    this.canvas.setPointerCapture(e.pointerId);
    this.drag = { kind: 'marquee', x0: x, y0: y, x1: x, y1: y, add: e.shiftKey || e.ctrlKey || e.metaKey };
  }

  private move(e: PointerEvent): void {
    const d = this.drag;
    if (!d) return;
    const r = this.canvas.getBoundingClientRect();
    const H = r.height;
    const x = e.clientX - r.left;
    const y = e.clientY - r.top;
    if (d.kind === 'marquee') {
      d.x1 = x;
      d.y1 = y;
      this.drawNow();
      return;
    }
    if (d.kind === 'handle') {
      const dir = d.side === 'in' ? -1 : 1;
      const dt = (this.timeAt(x) - d.keyTime) * dir;
      const influence = Math.max(0.1, Math.min(100, (Math.max(0, dt) / Math.max(1e-6, d.span)) * 100));
      let speed = d.speed;
      if (this.mode === 'speed') speed = this.vOf(y, H);
      else if (dt > 1e-4) speed = (this.vOf(y, H) - d.keyValue) / (dt * dir);
      d.speed = speed;
      const params: Record<string, unknown> = { layer: d.layer, prop: d.prop, time: d.time, side: d.side, speed, influence, merge: d.merge };
      if (d.dim !== null) params.dim = d.dim;
      void this.ctx.run('keys.setEase', params, true);
      return;
    }
    const comp = this.ctx.store.comp;
    const fps = comp?.frameRate || 30;
    const pxPerSec = (this.toX(1) - this.toX(0)) || 1;
    const dt = Math.round(((x - d.t0) / pxPerSec) * fps) / fps;
    const dv = this.vOf(y, H) - this.vOf(d.v0, H);
    void this.ctx.run('keys.transform', { timeOffset: dt, valueOffset: dv, dim: d.dim, merge: d.merge, fromStart: true }, true);
  }

  private up(): void {
    const d = this.drag;
    this.drag = null;
    if (d?.kind === 'marquee') {
      const tiny = Math.abs(d.x1 - d.x0) < 3 && Math.abs(d.y1 - d.y0) < 3;
      const keys = tiny ? [] : this.inMarquee(d);
      if (!(tiny && d.add)) void this.ctx.run('keys.select', { keys, add: d.add }, true);
      this.drawNow();
      return;
    }
    if (d) this.ctx.endGesture();
  }
}
