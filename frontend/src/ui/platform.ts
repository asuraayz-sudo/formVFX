export type FormFactor = 'desktop' | 'tablet' | 'phone';
interface FormPlatform { os: string; form: FormFactor; keyboard?: boolean }

const holder = window as unknown as { __FORM_PLATFORM__?: FormPlatform };

export const platform = (): FormPlatform | null => holder.__FORM_PLATFORM__ ?? null;
export const onAndroid = (): boolean => platform()?.os === 'android';

function apply(): void {
  const p = platform();
  const root = document.documentElement;
  if (!p) return;
  if (root.dataset.formOs !== p.os) root.dataset.formOs = p.os;
  if (root.dataset.form !== p.form) root.dataset.form = p.form;
  const keys = p.keyboard ? '1' : '0';
  if (root.dataset.formKeyboard !== keys) root.dataset.formKeyboard = keys;
}

export function startPlatform(): void {
  apply();
  window.addEventListener('form-platform', apply);
}
