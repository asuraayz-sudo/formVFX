export interface TermuxAgent { id: string; program: string; label: string }
export interface TermuxState { installed: boolean; permitted: boolean; answered: boolean; agents: TermuxAgent[]; steps: string[]; note: string }

interface Bridge {
  termuxState(token: string): void;
  termuxAllow(token: string): void;
  termuxStart(id: string): boolean;
}

const host = window as unknown as { FormvfxAndroid?: Bridge; __formvfxTermux?: (token: string, state: TermuxState) => void };
const waiting = new Map<string, (state: TermuxState) => void>();
let seq = 0;

host.__formvfxTermux = (token, state) => {
  const done = waiting.get(token);
  waiting.delete(token);
  done?.(state);
};

function ask(call: (bridge: Bridge, token: string) => void): Promise<TermuxState | null> {
  const bridge = host.FormvfxAndroid;
  if (!bridge?.termuxState) return Promise.resolve(null);
  const token = `t${++seq}`;
  return new Promise((resolve) => {
    waiting.set(token, resolve);
    call(bridge, token);
  });
}

export const termuxState = (): Promise<TermuxState | null> => ask((b, t) => b.termuxState(t));
export const termuxAllow = (): Promise<TermuxState | null> => ask((b, t) => b.termuxAllow(t));
export const termuxStart = (id: string): boolean => !!host.FormvfxAndroid?.termuxStart?.(id);
