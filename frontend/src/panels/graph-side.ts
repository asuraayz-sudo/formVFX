import type { Ctx } from '../app/ctx';
import { el, patchList, q, setClass, setHidden, setText, setValue, setChecked, setDisabled } from '../ui/dom';
import { icon } from '../ui/icons';
import { Scrub } from '../ui/widgets';
import type { GraphKey, GraphModifier, GraphProp } from './graph';

export const EASING_PRESETS: Array<[string, string]> = [['sine', 'Sine'], ['quad', 'Quad'], ['cubic', 'Cubic'], ['quart', 'Quart'], ['quint', 'Quint'], ['expo', 'Expo'], ['circ', 'Circ'], ['back', 'Back'], ['elastic', 'Elastic'], ['bounce', 'Bounce']];

const INTERP: Array<[string, string]> = [['hold', 'Hold'], ['linear', 'Linear'], ['bezier', 'Bezier'], ['autoBezier', 'Auto Bezier'], ['continuousBezier', 'Continuous Bezier'], ['catmullRom', 'Catmull-Rom'], ['cubic', 'Cubic Spline'], ['horizontal', 'Horizontal']];

export const MODIFIER_KINDS: Array<[string, string, string]> = [
  ['noise', 'Noise', 'Smooth random wobble added on top of the curve'],
  ['oscillator', 'Oscillator', 'A repeating sine, triangle, square or sawtooth wave'],
  ['envelope', 'Envelope', 'Scales the curve around a reference value over time'],
  ['cycles', 'Cycles', 'Loops the keyframes before and after their span'],
  ['limits', 'Limits', 'Keeps the value between a minimum and a maximum'],
  ['audio', 'Audio', 'Drives the value from the loudness or the beats of the audio'],
];

type Field =
  | { k: string; label: string; kind: 'num'; step?: number; min?: number; max?: number; decimals?: number; suffix?: string; tip?: string }
  | { k: string; label: string; kind: 'pick'; options: Array<[string, string]>; tip?: string }
  | { k: string; label: string; kind: 'flag'; tip?: string };

const BLEND: Field = { k: 'blend', label: 'Blend', kind: 'pick', options: [['add', 'Add'], ['multiply', 'Multiply (%)'], ['replace', 'Replace']], tip: 'How the modifier combines with the curve under it' };

const FIELDS: Record<string, Field[]> = {
  noise: [
    { k: 'amplitude', label: 'Amplitude', kind: 'num', step: 0.5, decimals: 2 },
    { k: 'frequency', label: 'Frequency', kind: 'num', step: 0.05, min: 0, decimals: 2, suffix: ' Hz' },
    { k: 'octaves', label: 'Detail', kind: 'num', step: 0.05, min: 1, max: 8, decimals: 1, tip: 'Octaves of finer noise layered on top' },
    { k: 'roughness', label: 'Roughness', kind: 'num', step: 0.01, min: 0, max: 1, decimals: 2 },
    { k: 'seed', label: 'Seed', kind: 'num', step: 0.2, min: 0, decimals: 0 },
    { k: 'offset', label: 'Time Offset', kind: 'num', step: 0.02, decimals: 2, suffix: ' s' },
    BLEND,
  ],
  oscillator: [
    { k: 'wave', label: 'Wave', kind: 'pick', options: [['sine', 'Sine'], ['triangle', 'Triangle'], ['square', 'Square'], ['sawtooth', 'Sawtooth']] },
    { k: 'amplitude', label: 'Amplitude', kind: 'num', step: 0.5, decimals: 2 },
    { k: 'frequency', label: 'Frequency', kind: 'num', step: 0.02, min: 0, decimals: 2, suffix: ' Hz' },
    { k: 'phase', label: 'Phase', kind: 'num', step: 1, decimals: 0, suffix: '°' },
    { k: 'offset', label: 'Offset', kind: 'num', step: 0.5, decimals: 2 },
    { k: 'duty', label: 'Pulse Width', kind: 'num', step: 0.5, min: 1, max: 99, decimals: 0, suffix: '%', tip: 'Square wave: the share of each cycle spent high' },
    BLEND,
  ],
  envelope: [{ k: 'reference', label: 'Reference', kind: 'num', step: 0.5, decimals: 2, tip: 'The value the envelope scales toward and away from' }],
  cycles: [
    { k: 'before', label: 'Before', kind: 'pick', options: [['none', 'Hold'], ['repeat', 'Repeat'], ['offset', 'Repeat with Offset'], ['mirror', 'Mirror']] },
    { k: 'countBefore', label: 'Cycles Before', kind: 'num', step: 0.1, min: 0, decimals: 0, tip: '0 repeats forever' },
    { k: 'after', label: 'After', kind: 'pick', options: [['none', 'Hold'], ['repeat', 'Repeat'], ['offset', 'Repeat with Offset'], ['mirror', 'Mirror']] },
    { k: 'countAfter', label: 'Cycles After', kind: 'num', step: 0.1, min: 0, decimals: 0, tip: '0 repeats forever' },
  ],
  limits: [
    { k: 'useMin', label: 'Minimum On', kind: 'flag' },
    { k: 'min', label: 'Minimum', kind: 'num', step: 0.5, decimals: 2 },
    { k: 'useMax', label: 'Maximum On', kind: 'flag' },
    { k: 'max', label: 'Maximum', kind: 'num', step: 0.5, decimals: 2 },
  ],
  audio: [
    { k: 'layer', label: 'Listen To', kind: 'pick', options: [] },
    { k: 'band', label: 'Band', kind: 'pick', options: [['20-200', 'Bass (20 to 200 Hz)'], ['200-2000', 'Mids (200 Hz to 2 kHz)'], ['2000-12000', 'Highs (2 to 12 kHz)'], ['20-20000', 'Everything']] },
    { k: 'lowHz', label: 'Low', kind: 'num', step: 2, min: 10, max: 23000, decimals: 0, suffix: ' Hz' },
    { k: 'highHz', label: 'High', kind: 'num', step: 10, min: 20, max: 23999, decimals: 0, suffix: ' Hz' },
    { k: 'mode', label: 'Output', kind: 'pick', options: [['amplitude', 'Loudness'], ['beat', 'Beats']] },
    { k: 'gain', label: 'Multiplier', kind: 'num', step: 1, decimals: 1, tip: 'The value at full loudness, or at the peak of a beat' },
    { k: 'offset', label: 'Offset', kind: 'num', step: 0.5, decimals: 2 },
    { k: 'threshold', label: 'Threshold', kind: 'num', step: 0.005, min: 0, max: 0.99, decimals: 2, tip: 'Sound below this level counts as silence' },
    { k: 'attack', label: 'Attack', kind: 'num', step: 0.005, min: 0, decimals: 3, suffix: ' s' },
    { k: 'release', label: 'Release', kind: 'num', step: 0.005, min: 0, decimals: 3, suffix: ' s' },
    { k: 'sensitivity', label: 'Beat Sensitivity', kind: 'num', step: 0.01, min: 1, max: 6, decimals: 2, tip: 'Lower finds more beats' },
    { k: 'minInterval', label: 'Beat Gap', kind: 'num', step: 0.005, min: 0, decimals: 2, suffix: ' s', tip: 'The shortest time between two beats' },
    { k: 'decay', label: 'Beat Decay', kind: 'num', step: 0.005, min: 0.01, decimals: 2, suffix: ' s' },
    BLEND,
  ],
};

const AUDIO_AMP = new Set(['attack', 'release']);
const AUDIO_BEAT = new Set(['sensitivity', 'minInterval', 'decay']);

interface Picked {
  layer: number;
  prop: GraphProp;
  key: GraphKey;
}

interface Row {
  row: HTMLElement;
  scrub?: Scrub;
  pick?: HTMLSelectElement;
  flag?: HTMLInputElement;
}

export class GraphSide {
  readonly el: HTMLElement;
  private readonly count: HTMLElement;
  private readonly keyBox: HTMLElement;
  private readonly time: Scrub;
  private readonly values: Scrub[] = [];
  private readonly valueRow: HTMLElement;
  private readonly interp: HTMLSelectElement;
  private readonly dir: HTMLSelectElement;
  private readonly dirRow: HTMLElement;
  private readonly ease: Record<string, Row> = {};
  private readonly modTitle: HTMLElement;
  private readonly modList: HTMLElement;
  private readonly addMod: HTMLSelectElement;
  private one: Picked | null = null;
  private picked: Picked[] = [];
  private target: { layer: number; prop: GraphProp } | null = null;
  private merge = '';

  constructor(private readonly ctx: Ctx) {
    this.el = el(`<aside class="fx-gs" data-automation-id="graph.inspector">
      <div class="fx-gs-sec fx-gs-top"><div class="fx-gs-count">No keyframe selected</div></div>
      <div class="fx-gs-scroll" data-automation-id="graph.inspectorScroll">
      <div class="fx-gs-sec fx-gs-key">
        <div class="fx-gs-row"><span>Time</span><span class="fx-gs-time"></span></div>
        <div class="fx-gs-row fx-gs-values"><span>Value</span><span class="fx-gs-vals"></span></div>
        <div class="fx-gs-row"><span>Interpolation</span><select class="fx-select fx-gs-interp" data-automation-id="graph.interpolation"></select></div>
        <div class="fx-gs-row fx-gs-dir"><span>Direction</span><select class="fx-select" data-automation-id="graph.direction"><option value="inOut">In and Out</option><option value="in">Ease In</option><option value="out">Ease Out</option></select></div>
      </div>
      <div class="fx-gs-sec fx-gs-easing"><div class="fx-gs-head">Easing</div></div>
      <div class="fx-gs-sec fx-gs-mods">
        <div class="fx-gs-head"><span class="fx-gs-modtitle">Modifiers</span></div>
        <div class="fx-gs-modlist"></div>
        <select class="fx-select fx-gs-add" data-automation-id="graph.addModifier"><option value="">Add Modifier...</option></select>
      </div>
      </div>
    </aside>`);
    this.el.addEventListener('wheel', (e) => e.stopPropagation(), { passive: true });
    this.count = q(this.el, '.fx-gs-count');
    this.keyBox = q(this.el, '.fx-gs-key');
    this.valueRow = q(this.el, '.fx-gs-values');
    this.modTitle = q(this.el, '.fx-gs-modtitle');
    this.modList = q(this.el, '.fx-gs-modlist');
    this.addMod = q<HTMLSelectElement>(this.el, '.fx-gs-add');
    for (const [id, label, tip] of MODIFIER_KINDS) {
      const o = el<HTMLOptionElement>('<option></option>');
      o.value = id;
      o.textContent = label;
      o.title = tip;
      this.addMod.append(o);
    }
    this.addMod.addEventListener('change', () => {
      const kind = this.addMod.value;
      this.addMod.value = '';
      if (kind && this.target) void this.ctx.run('prop.addModifier', { layer: this.target.layer, prop: this.target.prop.uid, kind });
    });
    this.time = new Scrub({ value: 0, step: 1 / 30, decimals: 2, suffix: ' s', onBegin: () => void this.begin(), onChange: (v) => this.setTime(v), onEnd: () => this.end(), id: 'graph.keyTime' });
    q(this.el, '.fx-gs-time').append(this.time.el);
    this.interp = q<HTMLSelectElement>(this.el, '.fx-gs-interp');
    const g1 = el('<optgroup label="Interpolation"></optgroup>');
    for (const [v, l] of INTERP) g1.append(el(`<option value="${v}">${l}</option>`));
    const g2 = el('<optgroup label="Easing Presets"></optgroup>');
    for (const [v, l] of EASING_PRESETS) g2.append(el(`<option value="p:${v}">${l}</option>`));
    this.interp.append(g1, g2);
    this.interp.addEventListener('change', () => void this.applyInterp());
    this.dirRow = q(this.el, '.fx-gs-dir');
    this.dir = q<HTMLSelectElement>(this.dirRow, 'select');
    this.dir.addEventListener('change', () => void this.applyInterp(true));
    const easing = q(this.el, '.fx-gs-easing');
    const slots = [0, 1, 2].map(() => {
      const row = el('<div class="fx-gs-row"><span class="fx-gs-slot"></span><span class="fx-gs-slotval"></span></div>');
      easing.append(row);
      return row;
    });
    const easeFields: Array<[string, string, number, number, number, number, number]> = [
      ['strength', 'Strength', 1, 0, 100, 0, 0],
      ['overshoot', 'Overshoot', 0.05, 0, 20, 2, 1],
      ['amplitude', 'Amplitude', 0.05, 1, 10, 2, 1],
      ['bounces', 'Bounces', 0.1, 0, 12, 0, 1],
      ['period', 'Period', 0.01, 0.05, 2, 2, 2],
      ['bounciness', 'Bounciness', 0.005, 0, 0.95, 2, 2],
    ];
    for (const [k, label, step, min, max, decimals, slot] of easeFields) {
      const row = slots[slot];
      const scrub = new Scrub({ value: 0, step, min, max, decimals, onBegin: () => void this.begin(), onChange: () => void this.applyInterp(true), onEnd: () => this.end(), id: `graph.ease.${k}` });
      scrub.el.dataset.label = label;
      q(row, '.fx-gs-slotval').append(scrub.el);
      this.ease[k] = { row, scrub };
    }
    this.sync([]);
  }

  private async begin(): Promise<void> {
    this.merge = await this.ctx.gesture();
  }

  private end(): void {
    this.ctx.endGesture();
    this.merge = '';
  }

  private withMerge(p: Record<string, unknown>): Record<string, unknown> {
    if (this.merge) p.merge = this.merge;
    return p;
  }

  private setTime(v: number): void {
    const k = this.one;
    if (!k) return;
    const newTime = k.key.layerTime + (v - k.key.time);
    void this.ctx.run('keys.set', this.withMerge({ layer: k.layer, prop: k.prop.uid, time: k.key.layerTime, newTime }), true);
    k.key.layerTime = newTime;
    k.key.time = v;
  }

  private setValue(d: number, v: number): void {
    const k = this.one;
    if (!k) return;
    const vals = [...k.key.value];
    vals[d] = v;
    k.key.value = vals;
    void this.ctx.run('keys.set', this.withMerge({ layer: k.layer, prop: k.prop.uid, time: k.key.layerTime, value: vals.length === 1 ? vals[0] : vals }), true);
  }

  private async applyInterp(params = false): Promise<void> {
    const v = this.interp.value;
    if (!this.picked.length) return;
    if (!v.startsWith('p:')) {
      await this.ctx.run('keys.interpolation', { interpolation: v });
      return;
    }
    const preset = v.slice(2);
    const p: Record<string, unknown> = { preset, direction: this.dir.value };
    if (params) {
      p.strength = this.ease.strength.scrub?.value;
      if (preset === 'back') p.overshoot = this.ease.overshoot.scrub?.value;
      if (preset === 'elastic') {
        p.overshoot = this.ease.amplitude.scrub?.value;
        p.period = this.ease.period.scrub?.value;
      }
      if (preset === 'bounce') {
        p.bounces = this.ease.bounces.scrub?.value;
        p.bounciness = this.ease.bounciness.scrub?.value;
      }
    }
    await this.ctx.run('keys.easingPreset', this.withMerge(p), true);
  }

  sync(data: Array<{ layer: number; prop: GraphProp }>): void {
    const picked: Picked[] = [];
    for (const { layer, prop } of data) for (const key of prop.keys) if (key.selected) picked.push({ layer, prop, key });
    this.picked = picked;
    this.one = picked.length === 1 ? picked[0] : null;
    setText(this.count, picked.length === 0 ? 'No keyframe selected' : picked.length === 1 ? `1 keyframe selected · ${picked[0].prop.name}` : `${picked.length} keyframes selected`);
    setClass(this.keyBox, 'is-off', picked.length === 0);
    const one = this.one;
    setDisabled(this.interp, picked.length === 0);
    setDisabled(this.dir, picked.length === 0);
    this.time.set(one ? one.key.time : 0);
    setClass(this.time.el, 'is-off', !one);
    const dims = one ? one.key.value.length : 0;
    const vals = q(this.valueRow, '.fx-gs-vals');
    while (this.values.length < Math.min(4, dims)) {
      const d = this.values.length;
      const s = new Scrub({ value: 0, step: 0.5, decimals: 2, onBegin: () => void this.begin(), onChange: (v) => this.setValue(d, v), onEnd: () => this.end(), id: `graph.keyValue.${d}` });
      this.values.push(s);
      vals.append(s.el);
    }
    this.values.forEach((s, d) => {
      setHidden(s.el, d >= dims);
      if (one && d < dims) s.set(one.key.value[d]);
    });
    setClass(this.valueRow, 'is-off', dims === 0);
    const first = picked[0]?.key;
    const preset = first?.easing?.preset ?? null;
    const mode = preset ? `p:${preset}` : first ? this.modeOf(first) : 'linear';
    setValue(this.interp, mode);
    setClass(this.dirRow, 'is-off', !preset);
    setValue(this.dir, first?.easing?.direction ?? 'inOut');
    const own: Record<string, boolean> = {
      strength: true,
      overshoot: preset === 'back',
      amplitude: preset === 'elastic',
      period: preset === 'elastic',
      bounces: preset === 'bounce',
      bounciness: preset === 'bounce',
    };
    for (const [k, r] of Object.entries(this.ease)) {
      const s = r.scrub as Scrub;
      setHidden(s.el, !own[k]);
      if (own[k]) setText(q(r.row, '.fx-gs-slot'), s.el.dataset.label ?? '');
    }
    for (const r of new Set(Object.values(this.ease).map((x) => x.row))) {
      const any = Object.entries(this.ease).some(([k, x]) => x.row === r && own[k]);
      if (!any) setText(q(r, '.fx-gs-slot'), '');
      setClass(r, 'is-off', !preset || !any);
    }
    const e = first?.easing;
    this.ease.strength.scrub?.set(e?.strength ?? 100);
    this.ease.overshoot.scrub?.set(e?.overshoot ?? 1.70158);
    this.ease.amplitude.scrub?.set(e?.overshoot ?? 1);
    this.ease.period.scrub?.set(e?.period ?? 0.3);
    this.ease.bounces.scrub?.set(e?.bounces ?? 3);
    this.ease.bounciness.scrub?.set(e?.bounciness ?? 0.25);
    this.target = picked[0] ? { layer: picked[0].layer, prop: picked[0].prop } : data[0] ?? null;
    setText(this.modTitle, this.target ? `Modifiers · ${this.target.prop.name}` : 'Modifiers');
    setDisabled(this.addMod, !this.target);
    const target = this.target;
    patchList(this.modList, target ? target.prop.modifiers : [], {
      key: (m) => `${target?.layer}:${target?.prop.uid}:${m.id}:${m.kind}`,
      create: (m) => this.card(m),
      update: (node, m) => this.patchCard(node, m),
    });
  }

  private modeOf(k: GraphKey): string {
    const out = k.out.toLowerCase();
    if (out === 'hold') return 'hold';
    if (out === 'linear') return 'linear';
    if (out === 'auto') return 'autoBezier';
    if (k.tangent && k.tangent !== 'manual') return k.tangent;
    return 'bezier';
  }

  private send(m: GraphModifier, extra: Record<string, unknown>, quiet = true): void {
    const t = this.target;
    if (!t) return;
    void this.ctx.run('prop.setModifier', this.withMerge({ layer: t.layer, prop: t.prop.uid, id: m.id, ...extra }), quiet);
  }

  private audioLayers(): Array<[string, string]> {
    const out: Array<[string, string]> = [['', 'Composition Mix']];
    for (const l of this.ctx.store.state?.layers ?? []) if (l.hasAudio) out.push([String(l.id), l.name]);
    return out;
  }

  private card(m: GraphModifier): HTMLElement {
    const node = el(`<div class="fx-gs-mod">
      <div class="fx-gs-modhead">
        <input type="checkbox" class="fx-check" title="Turn this modifier on or off">
        <span class="fx-gs-modname"></span>
        <button class="cv-icon-btn" type="button" data-a="up" title="Move up the stack" aria-label="Move up">${icon('chevronUp', 12)}</button>
        <button class="cv-icon-btn" type="button" data-a="down" title="Move down the stack" aria-label="Move down">${icon('chevronDown', 12)}</button>
        <button class="cv-icon-btn" type="button" data-a="remove" title="Remove this modifier" aria-label="Remove">${icon('close', 12)}</button>
      </div>
      <div class="fx-gs-modbody"></div>
    </div>`);
    const body = q(node, '.fx-gs-modbody');
    const rows: Record<string, Row> = {};
    const check = q<HTMLInputElement>(node, '.fx-check');
    check.addEventListener('change', () => this.send(this.cur(node), { enabled: check.checked }, false));
    for (const b of Array.from(node.querySelectorAll<HTMLElement>('[data-a]'))) {
      b.addEventListener('click', () => {
        const cur = this.cur(node);
        const t = this.target;
        if (!t) return;
        const i = t.prop.modifiers.findIndex((x) => x.id === cur.id);
        if (b.dataset.a === 'remove') void this.ctx.run('prop.removeModifier', { layer: t.layer, prop: t.prop.uid, id: cur.id });
        else void this.ctx.run('prop.moveModifier', { layer: t.layer, prop: t.prop.uid, id: cur.id, index: Math.max(0, i + (b.dataset.a === 'up' ? -1 : 1)) });
      });
    }
    const dimRow = el('<div class="fx-gs-row"><span>Dimension</span><select class="fx-select"></select></div>');
    const dimSel = q<HTMLSelectElement>(dimRow, 'select');
    dimSel.addEventListener('change', () => this.send(this.cur(node), { dim: dimSel.value === '' ? null : Number(dimSel.value) }, false));
    body.append(dimRow);
    rows.__dim = { row: dimRow, pick: dimSel };
    const infl = new Scrub({ value: 100, step: 0.5, min: 0, max: 100, decimals: 0, suffix: '%', onBegin: () => void this.begin(), onChange: (v) => this.send(this.cur(node), { influence: v }), onEnd: () => this.end() });
    const inflRow = el('<div class="fx-gs-row"><span>Influence</span></div>');
    inflRow.append(infl.el);
    body.append(inflRow);
    rows.__infl = { row: inflRow, scrub: infl };
    for (const f of FIELDS[m.kind] ?? []) {
      const row = el(`<div class="fx-gs-row"><span>${f.label}</span></div>`);
      if (f.tip) row.title = f.tip;
      if (f.kind === 'num') {
        const s = new Scrub({ value: 0, step: f.step, min: f.min, max: f.max, decimals: f.decimals, suffix: f.suffix, onBegin: () => void this.begin(), onChange: (v) => this.send(this.cur(node), { params: { [f.k]: v } }), onEnd: () => this.end() });
        row.append(s.el);
        rows[f.k] = { row, scrub: s };
      } else if (f.kind === 'flag') {
        const c = el<HTMLInputElement>('<input type="checkbox" class="fx-check">');
        c.addEventListener('change', () => this.send(this.cur(node), { params: { [f.k]: c.checked } }, false));
        row.append(c);
        rows[f.k] = { row, flag: c };
      } else {
        const s = el<HTMLSelectElement>('<select class="fx-select"></select>');
        for (const [v, l] of f.options) s.append(el(`<option value="${v}">${l}</option>`));
        s.addEventListener('change', () => {
          if (f.k === 'layer') this.send(this.cur(node), { params: { layer: s.value === '' ? null : Number(s.value) } }, false);
          else if (f.k === 'band') {
            const [lo, hi] = s.value.split('-').map(Number);
            this.send(this.cur(node), { params: { lowHz: lo, highHz: hi } }, false);
          } else this.send(this.cur(node), { params: { [f.k]: s.value } }, false);
        });
        row.append(s);
        rows[f.k] = { row, pick: s };
      }
      body.append(row);
    }
    if (m.kind === 'envelope') {
      const pts = el('<div class="fx-gs-points"></div>');
      const add = el(`<button class="fx-link" type="button" title="Add an envelope point at the current time">${icon('plus', 12)} Point at Current Time</button>`);
      add.addEventListener('click', () => {
        const cur = this.cur(node);
        const t = this.ctx.store.state?.time ?? 0;
        const lt = t - ((this.target?.prop.keys[0]?.time ?? 0) - (this.target?.prop.keys[0]?.layerTime ?? 0));
        const list = [...(cur.params.points as number[][] ?? []), [lt, 1]].sort((a, b) => a[0] - b[0]);
        this.send(cur, { params: { points: list } }, false);
      });
      body.append(pts, add);
    }
    if (m.kind === 'audio') {
      const again = el(`<div class="fx-gs-row"><span class="fx-gs-beats"></span><button class="fx-link" type="button" title="Listen to the audio again after it changed">${icon('refresh', 12)} Analyse</button></div>`);
      q(again, 'button').addEventListener('click', () => {
        const t = this.target;
        if (t) void this.ctx.run('prop.analyseAudio', { layer: t.layer, prop: t.prop.uid, id: this.cur(node).id });
      });
      body.append(again);
    }
    (node as HTMLElement & { _rows?: Record<string, Row>; _mod?: GraphModifier })._rows = rows;
    return node;
  }

  private cur(node: HTMLElement): GraphModifier {
    return (node as HTMLElement & { _mod: GraphModifier })._mod;
  }

  private patchCard(node: HTMLElement, m: GraphModifier): void {
    const n = node as HTMLElement & { _rows: Record<string, Row>; _mod: GraphModifier };
    n._mod = m;
    setText(q(node, '.fx-gs-modname'), m.label);
    setChecked(q<HTMLInputElement>(node, '.fx-gs-modhead .fx-check'), m.enabled);
    setClass(node, 'is-off', !m.enabled);
    const rows = n._rows;
    const dims = this.target?.prop.dims ?? 1;
    const dimSel = rows.__dim.pick as HTMLSelectElement;
    const want = dims > 1 ? ['', ...Array.from({ length: dims }, (_, i) => String(i))] : [''];
    if (dimSel.options.length !== want.length) {
      dimSel.replaceChildren(...want.map((v) => el(`<option value="${v}">${v === '' ? 'All' : ['X', 'Y', 'Z', 'W'][Number(v)] ?? v}</option>`)));
    }
    setValue(dimSel, m.dim === null || m.dim === undefined ? '' : String(m.dim));
    setHidden(rows.__dim.row, dims <= 1);
    rows.__infl.scrub?.set(m.influence);
    for (const f of FIELDS[m.kind] ?? []) {
      const r = rows[f.k];
      if (!r) continue;
      const v = m.params[f.k];
      if (r.scrub && typeof v === 'number') r.scrub.set(v);
      if (r.flag) setChecked(r.flag, v !== false);
      if (r.pick && f.k === 'layer') {
        const opts = this.audioLayers();
        const sig = opts.map((o) => o.join('=')).join('|');
        if (r.pick.dataset.sig !== sig) {
          r.pick.dataset.sig = sig;
          r.pick.replaceChildren(...opts.map(([id, name]) => {
            const o = el<HTMLOptionElement>('<option></option>');
            o.value = id;
            o.textContent = name;
            return o;
          }));
        }
        setValue(r.pick, v === null || v === undefined ? '' : String(v));
      } else if (r.pick && f.k === 'band') {
        const key = `${m.params.lowHz}-${m.params.highHz}`;
        if (!Array.from(r.pick.options).some((o) => o.value === key)) {
          const o = r.pick.querySelector<HTMLOptionElement>('option[data-custom]') ?? el<HTMLOptionElement>('<option data-custom></option>');
          o.value = key;
          o.textContent = 'Custom';
          if (!o.isConnected) r.pick.append(o);
        }
        setValue(r.pick, key);
      } else if (r.pick && typeof v === 'string') setValue(r.pick, v);
    }
    if (m.kind === 'audio') {
      const beat = String(m.params.mode ?? 'amplitude') === 'beat';
      for (const k of AUDIO_AMP) if (rows[k]) setClass(rows[k].row, 'is-off', beat);
      for (const k of AUDIO_BEAT) if (rows[k]) setClass(rows[k].row, 'is-off', !beat);
      setText(q(node, '.fx-gs-beats'), m.analysed ? (beat ? `${m.beats ?? 0} beats found` : 'Analysed') : 'Not analysed yet');
    }
    if (m.kind === 'oscillator' && rows.duty) setClass(rows.duty.row, 'is-off', m.params.wave !== 'square');
    if (m.kind === 'limits') {
      setClass(rows.min.row, 'is-off', m.params.useMin === false);
      setClass(rows.max.row, 'is-off', m.params.useMax === false);
    }
    if (m.kind === 'envelope') {
      const host = q(node, '.fx-gs-points');
      const pts = ((m.params.points as number[][]) ?? []).map((p, i) => ({ i, t: p[0], g: p[1] }));
      patchList(host, pts, {
        key: (p) => String(p.i),
        create: (p) => {
          const row = el(`<div class="fx-gs-row fx-gs-point"><span></span><button class="cv-icon-btn" type="button" title="Remove this point" aria-label="Remove point">${icon('close', 12)}</button></div>`);
          const r = row as HTMLElement & { _t: Scrub; _g: Scrub; _i: number };
          r._i = p.i;
          const write = (time: number | null, gain: number | null): void => {
            const cur = this.cur(node);
            const list = ((cur.params.points as number[][]) ?? []).map((x) => [...x]);
            if (!list[r._i]) return;
            if (time !== null) list[r._i][0] = time;
            if (gain !== null) list[r._i][1] = gain;
            this.send(cur, { params: { points: list } });
          };
          r._t = new Scrub({ value: p.t, step: 1 / 30, decimals: 2, suffix: ' s', onBegin: () => void this.begin(), onChange: (v) => write(v, null), onEnd: () => this.end() });
          r._g = new Scrub({ value: p.g, step: 0.01, decimals: 2, suffix: 'x', onBegin: () => void this.begin(), onChange: (v) => write(null, v), onEnd: () => this.end() });
          q(row, 'span').append(r._t.el, r._g.el);
          q(row, 'button').addEventListener('click', () => {
            const cur = this.cur(node);
            const list = ((cur.params.points as number[][]) ?? []).filter((_, j) => j !== r._i);
            this.send(cur, { params: { points: list } }, false);
          });
          return row;
        },
        update: (row, p) => {
          const r = row as HTMLElement & { _t: Scrub; _g: Scrub; _i: number };
          r._i = p.i;
          r._t.set(p.t);
          r._g.set(p.g);
        },
      });
    }
  }
}
