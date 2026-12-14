const NS = 'http://www.w3.org/2000/svg';

/** Drags a pick whip from `from`: a line follows the pointer, `pick` names the row under it (or null), and `drop` runs on release over one. Escape cancels. */
export function startWhip(e: PointerEvent, from: HTMLElement, pick: (under: Element) => HTMLElement | null, drop: (row: HTMLElement) => void): void {
  if (e.button !== 0) return;
  e.preventDefault();
  e.stopPropagation();
  const root = document.getElementById('overlay-root');
  if (!root) return;
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('class', 'fx-whip-line');
  const line = document.createElementNS(NS, 'line');
  svg.appendChild(line);
  const r = from.getBoundingClientRect();
  const x0 = String(r.left + r.width / 2);
  const y0 = String(r.top + r.height / 2);
  line.setAttribute('x1', x0);
  line.setAttribute('y1', y0);
  line.setAttribute('x2', x0);
  line.setAttribute('y2', y0);
  root.appendChild(svg);
  from.classList.add('is-whipping');
  let hover: HTMLElement | null = null;
  const setHover = (row: HTMLElement | null): void => {
    if (row === hover) return;
    hover?.classList.remove('is-whip-target');
    hover = row;
    hover?.classList.add('is-whip-target');
  };
  const move = (ev: PointerEvent): void => {
    line.setAttribute('x2', String(ev.clientX));
    line.setAttribute('y2', String(ev.clientY));
    const under = document.elementFromPoint(ev.clientX, ev.clientY);
    setHover(under ? pick(under) : null);
  };
  const finish = (ok: boolean): void => {
    window.removeEventListener('pointermove', move, true);
    window.removeEventListener('pointerup', up, true);
    window.removeEventListener('keydown', key, true);
    svg.remove();
    from.classList.remove('is-whipping');
    const target = hover;
    setHover(null);
    if (ok && target) drop(target);
  };
  const up = (ev: PointerEvent): void => {
    move(ev);
    finish(true);
  };
  const key = (ev: KeyboardEvent): void => {
    if (ev.key !== 'Escape') return;
    ev.preventDefault();
    ev.stopPropagation();
    finish(false);
  };
  window.addEventListener('pointermove', move, true);
  window.addEventListener('pointerup', up, true);
  window.addEventListener('keydown', key, true);
}
