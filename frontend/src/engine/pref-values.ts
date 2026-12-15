import type { Client } from './client';

export const LIVE_PREFS = ['grids.spacing', 'grids.guideColor', 'audio.previewVolume', 'audio.previewSeconds', 'timeline.shiftFrames'] as const;
export type LivePref = (typeof LIVE_PREFS)[number];

const values = new Map<string, unknown>();
const listeners = new Set<(key: string) => void>();

const unwrap = (x: unknown): unknown => (x && typeof x === 'object' && 'value' in (x as object) ? (x as { value: unknown }).value : x);

export function setPrefValue(key: string, value: unknown): void {
  if (!(LIVE_PREFS as readonly string[]).includes(key)) return;
  const v = unwrap(value);
  if (values.get(key) === v) return;
  values.set(key, v);
  for (const fn of listeners) fn(key);
}

export async function loadPrefValues(client: Client): Promise<void> {
  const got = await Promise.all(LIVE_PREFS.map((key) => client.exec<unknown>('prefs.get', { key }).then((v) => [key, v] as const, () => null)));
  for (const pair of got) if (pair) setPrefValue(pair[0], pair[1]);
}

export function prefNumber(key: LivePref, fallback: number): number {
  const v = Number(values.get(key));
  return values.has(key) && Number.isFinite(v) ? v : fallback;
}

export function prefText(key: LivePref, fallback: string): string {
  const v = values.get(key);
  return typeof v === 'string' && v ? v : fallback;
}

export function onPrefChange(fn: (key: string) => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}
