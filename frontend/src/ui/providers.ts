import { api } from '../engine/client';
import { failText } from '../dock-adapter';
import type { Panel } from './dock';
import { el, escapeHtml, q, setChecked, setDisabled, setHidden, setText, setValue } from './dom';
import { toast } from './toast';

export interface Provider { id: string; kind: 'preset' | 'custom'; name: string; base_url: string; model: string; key_ref: string }
interface KeyView { id: string; present: boolean; last4: string | null; kept: string | null }
interface Preset { id: string; name: string; base_url: string; local: boolean }
interface View { providers: { active: string; list: Provider[] }; assistant: { enabled: boolean }; keys: KeyView[]; presets: Preset[] }

export const ASSISTANT_EVENT = 'formvfx:assistant-changed';

let last: View | null = null;

export async function readProviders(): Promise<View> {
  last = await api<View>('/api/providers');
  return last;
}

async function save(body: Record<string, unknown>): Promise<View> {
  last = await api<View>('/api/providers', { method: 'PUT', body: JSON.stringify(body) });
  window.dispatchEvent(new CustomEvent(ASSISTANT_EVENT));
  return last;
}

export function assistantOn(): boolean {
  return !!last?.assistant.enabled;
}

export class ProvidersGroup {
  readonly el: HTMLElement;
  private readonly active: HTMLSelectElement;
  private readonly base: HTMLInputElement;
  private readonly model: HTMLInputElement;
  private readonly models: HTMLDataListElement;
  private readonly name: HTMLInputElement;
  private readonly nameRow: HTMLElement;
  private readonly key: HTMLInputElement;
  private readonly keyNote: HTMLElement;
  private readonly assistant: HTMLInputElement;
  private readonly remove: HTMLButtonElement;
  private view: View | null = null;

  constructor() {
    this.el = el(`<div class="fx-prefs-rows fx-providers">
      <label class="fx-prefs-row"><span class="fx-prefs-label">Assistant</span><span class="fx-prefs-ctl"><input type="checkbox" class="fx-check" data-automation-id="preferences.assistant"></span></label>
      <p class="fx-note fx-prefs-note">The assistant answers in its own panel (Window, Assistant) and changes the project through FormVFX's own commands, one undo step each. It is off until you turn it on here.</p>
      <label class="fx-prefs-row"><span class="fx-prefs-label">Provider</span><span class="fx-prefs-ctl"><select class="fx-select" data-automation-id="preferences.providers.active"></select><button class="cv-btn" type="button" data-act="add">Add Custom</button></span></label>
      <label class="fx-prefs-row" data-row="name"><span class="fx-prefs-label">Name</span><span class="fx-prefs-ctl"><input class="cv-input" type="text" spellcheck="false" data-f="name"></span></label>
      <label class="fx-prefs-row"><span class="fx-prefs-label">Address</span><span class="fx-prefs-ctl"><input class="cv-input" type="text" spellcheck="false" data-f="base" data-automation-id="preferences.providers.address"></span></label>
      <label class="fx-prefs-row"><span class="fx-prefs-label">Model</span><span class="fx-prefs-ctl"><input class="cv-input" type="text" spellcheck="false" list="fx-provider-models" data-f="model" data-automation-id="preferences.providers.model"><datalist id="fx-provider-models"></datalist><button class="cv-btn" type="button" data-act="models">List Models</button></span></label>
      <label class="fx-prefs-row"><span class="fx-prefs-label">Key</span><span class="fx-prefs-ctl"><input class="cv-input" type="password" autocomplete="off" spellcheck="false" data-f="key" data-automation-id="preferences.providers.key"><button class="cv-btn" type="button" data-act="key">Save Key</button><button class="cv-btn" type="button" data-act="clear">Clear</button></span></label>
      <p class="fx-note fx-prefs-note" data-note="key"></p>
      <button class="cv-btn fx-prefs-btn" type="button" data-act="remove">Remove This Provider</button>
    </div>`);
    this.active = q<HTMLSelectElement>(this.el, 'select');
    this.base = q<HTMLInputElement>(this.el, '[data-f="base"]');
    this.model = q<HTMLInputElement>(this.el, '[data-f="model"]');
    this.models = q<HTMLDataListElement>(this.el, 'datalist');
    this.name = q<HTMLInputElement>(this.el, '[data-f="name"]');
    this.nameRow = q(this.el, '[data-row="name"]');
    this.key = q<HTMLInputElement>(this.el, '[data-f="key"]');
    this.keyNote = q(this.el, '[data-note="key"]');
    this.assistant = q<HTMLInputElement>(this.el, '[data-automation-id="preferences.assistant"]');
    this.remove = q<HTMLButtonElement>(this.el, '[data-act="remove"]');
    this.active.addEventListener('change', () => void this.change({ active: this.active.value }));
    this.base.addEventListener('change', () => void this.edit({ base_url: this.base.value.trim() }));
    this.model.addEventListener('change', () => void this.edit({ model: this.model.value.trim() }));
    this.name.addEventListener('change', () => void this.edit({ name: this.name.value.trim() }));
    this.assistant.addEventListener('change', () => void this.run(() => save({ assistant: { enabled: this.assistant.checked } })));
    for (const b of Array.from(this.el.querySelectorAll<HTMLButtonElement>('[data-act]'))) {
      b.addEventListener('click', (e) => {
        e.preventDefault();
        const act = b.dataset.act;
        if (act === 'add') void this.add();
        if (act === 'models') void this.listModels();
        if (act === 'key') void this.setKey(this.key.value);
        if (act === 'clear') void this.setKey('');
        if (act === 'remove') void this.drop();
      });
    }
  }

  async load(): Promise<void> {
    await this.run(() => readProviders());
  }

  private current(): Provider | undefined {
    return this.view?.providers.list.find((p) => p.id === this.view?.providers.active);
  }

  private paint(v: View): void {
    this.view = v;
    const ids = v.providers.list.map((p) => `${p.id}=${p.name}`).join('|');
    if (this.active.dataset.ids !== ids) {
      this.active.dataset.ids = ids;
      this.active.replaceChildren(...v.providers.list.map((p) => Object.assign(document.createElement('option'), { value: p.id, textContent: p.name })));
    }
    setValue(this.active, v.providers.active);
    setChecked(this.assistant, v.assistant.enabled);
    const p = this.current();
    if (!p) return;
    const local = p.kind === 'custom' || !!v.presets.find((x) => x.id === p.id)?.local;
    setValue(this.base, p.base_url);
    this.base.readOnly = !local;
    setValue(this.model, p.model);
    setValue(this.name, p.name);
    setHidden(this.nameRow, p.kind !== 'custom');
    setHidden(this.remove, p.kind !== 'custom');
    const k = v.keys.find((x) => x.id === p.id);
    setText(this.keyNote, k?.present ? `A key is stored${k.last4 ? `, ending ${k.last4}` : ''}${k.kept === 'file' ? " in FormVFX's encrypted key file: this device has no keychain" : ' in the system keychain'}. It is sent only to ${p.base_url || 'this provider'}.` : local ? 'Local servers usually need no key.' : 'No key stored. It is kept in the system keychain, never in a project file.');
  }

  private async run(step: () => Promise<View>): Promise<void> {
    try {
      this.paint(await step());
    } catch (e) {
      toast(failText(e), 'error');
      if (last) this.paint(last);
    }
  }

  private async change(patch: Record<string, unknown>): Promise<void> {
    const v = this.view;
    if (!v) return;
    await this.run(() => save({ providers: { ...v.providers, ...patch } }));
  }

  private async edit(patch: Partial<Provider>): Promise<void> {
    const v = this.view;
    const p = this.current();
    if (!v || !p) return;
    await this.change({ list: v.providers.list.map((x) => (x.id === p.id ? { ...x, ...patch } : x)) });
  }

  private async add(): Promise<void> {
    const v = this.view;
    if (!v) return;
    let n = 1;
    while (v.providers.list.some((p) => p.id === `custom-${n}`)) n += 1;
    const id = `custom-${n}`;
    await this.change({ active: id, list: [...v.providers.list, { id, kind: 'custom', name: `My provider ${n}`, base_url: '', model: '', key_ref: `provider:${id}` }] });
  }

  private async drop(): Promise<void> {
    const v = this.view;
    const p = this.current();
    if (!v || !p || p.kind !== 'custom') return;
    await api('/api/providers/key', { method: 'POST', body: JSON.stringify({ id: p.id, key: '' }) }).catch(() => undefined);
    await this.change({ active: 'opencode-zen', list: v.providers.list.filter((x) => x.id !== p.id) });
  }

  private async setKey(key: string): Promise<void> {
    const p = this.current();
    if (!p) return;
    await this.run(async () => {
      last = await api<View>('/api/providers/key', { method: 'POST', body: JSON.stringify({ id: p.id, key }) });
      return last;
    });
    setValue(this.key, '');
  }

  private async listModels(): Promise<void> {
    const p = this.current();
    if (!p) return;
    try {
      const r = await api<{ models: Array<{ id: string }> }>(`/api/providers/models?id=${encodeURIComponent(p.id)}`);
      this.models.replaceChildren(...r.models.map((m) => Object.assign(document.createElement('option'), { value: m.id })));
      toast(r.models.length ? `${p.name} offers ${r.models.length} models; pick one in the Model field` : `${p.name} listed no models`);
      this.model.focus();
    } catch (e) {
      toast(failText(e), 'error');
    }
  }
}

interface Turn { text: string; steps: Array<{ tool: string; ok: boolean }>; provider: string; model: string }

export class AssistantPanel implements Panel {
  readonly id = 'assistant';
  readonly title = 'Assistant';
  readonly el: HTMLElement;
  private readonly log: HTMLElement;
  private readonly input: HTMLTextAreaElement;
  private readonly ask: HTMLButtonElement;
  private readonly off: HTMLElement;
  private busy = false;

  constructor(openPrefs: () => void) {
    this.el = el(`<div class="fx-assist fx-assistant" data-automation-id="assistant">
      <div class="fx-assistant-off" hidden><p class="fx-note">The assistant is off. Turn it on and choose a provider and a model in Preferences, Providers.</p><button class="cv-btn" type="button" data-act="prefs">Open Preferences</button></div>
      <div class="fx-assistant-log" aria-live="polite"></div>
      <textarea class="cv-input fx-assistant-input" rows="3" spellcheck="true" placeholder="Ask the assistant to change this project" data-automation-id="assistant.input"></textarea>
      <button class="cv-btn cv-btn-primary fx-assist-apply" type="button" data-automation-id="assistant.ask">Ask</button>
    </div>`);
    this.log = q(this.el, '.fx-assistant-log');
    this.input = q<HTMLTextAreaElement>(this.el, 'textarea');
    this.ask = q<HTMLButtonElement>(this.el, '[data-automation-id="assistant.ask"]');
    this.off = q(this.el, '.fx-assistant-off');
    q(this.el, '[data-act="prefs"]').addEventListener('click', openPrefs);
    this.ask.addEventListener('click', () => void this.send());
    this.input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        void this.send();
      }
    });
    window.addEventListener(ASSISTANT_EVENT, () => this.sync());
  }

  shown(): void {
    void readProviders().then(() => this.sync(), () => this.sync());
  }

  private sync(): void {
    const on = assistantOn();
    setHidden(this.off, on);
    setDisabled(this.ask, !on || this.busy);
    this.input.disabled = !on;
  }

  private line(cls: string, text: string): HTMLElement {
    const row = el(`<div class="fx-assistant-line ${cls}">${escapeHtml(text)}</div>`);
    this.log.append(row);
    this.log.scrollTop = this.log.scrollHeight;
    return row;
  }

  private async send(): Promise<void> {
    const question = this.input.value.trim();
    if (!question || this.busy || !assistantOn()) return;
    this.busy = true;
    this.sync();
    this.input.value = '';
    this.line('is-you', question);
    const wait = this.line('is-wait', 'Working...');
    try {
      const r = await api<Turn>('/api/assistant', { method: 'POST', body: JSON.stringify({ question }) });
      const used = r.steps.length ? ` (${r.steps.length} ${r.steps.length === 1 ? 'command' : 'commands'})` : '';
      setText(wait, `${r.text || 'Done.'}${used}`);
      wait.className = 'fx-assistant-line is-reply';
      wait.title = `${r.provider}, ${r.model}`;
    } catch (e) {
      setText(wait, failText(e));
      wait.className = 'fx-assistant-line is-error';
    } finally {
      this.busy = false;
      this.sync();
    }
  }
}
