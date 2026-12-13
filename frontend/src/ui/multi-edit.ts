import type { Ctx } from '../app/ctx';

export const MULTI_LABEL: Record<string, string> = {
  uniform: 'Uniform',
  linear: 'Linear',
  relative: 'Relative',
  additive: 'Additive',
  multiply: 'Multiply',
  periodic: 'Periodic',
  random: 'Random',
};

export function multiKeys(ctx: Ctx, again: () => void): () => void {
  const onKey = (e: KeyboardEvent): void => {
    let p: Record<string, number> | null = null;
    if (e.key === 'c' || e.key === 'C') p = { cycle: e.ctrlKey || e.metaKey || e.shiftKey ? -1 : 1 };
    else if (e.key === 'ArrowUp') p = { nudge: 1 };
    else if (e.key === 'ArrowDown') p = { nudge: -1 };
    if (!p) return;
    e.preventDefault();
    e.stopPropagation();
    void ctx.run('multiEdit.set', p).then(again);
  };
  window.addEventListener('keydown', onKey, true);
  return () => window.removeEventListener('keydown', onKey, true);
}
