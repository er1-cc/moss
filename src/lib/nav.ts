import { useEffect } from 'react';

const FOCUSABLE =
  'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex="0"]';

type Dir = 'up' | 'down' | 'left' | 'right';

function isTyping(el: Element | null): boolean {
  if (!el) return false;
  const tag = el.tagName;
  return (
    tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (el as HTMLElement).isContentEditable
  );
}

function listFocusable(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>(FOCUSABLE)).filter((el) => {
    if (el.closest('[hidden]')) return false;
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) return false;
    const style = window.getComputedStyle(el);
    return style.visibility !== 'hidden' && style.display !== 'none';
  });
}

function firstTarget(): HTMLElement | null {
  const inPage = Array.from(document.querySelectorAll<HTMLElement>(`.page ${FOCUSABLE.split(', ').join(', .page ')}`)).filter((el) => {
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  });
  if (inPage.length > 0) return inPage[0];
  const all = listFocusable();
  return all.length > 0 ? all[0] : null;
}

function move(dir: Dir, current: HTMLElement | null) {
  const items = listFocusable();
  if (items.length === 0) return;
  if (!current || current === document.body || !items.includes(current)) {
    const target = firstTarget();
    if (target) target.focus();
    return;
  }
  const r = current.getBoundingClientRect();
  const cx = r.left + r.width / 2;
  const cy = r.top + r.height / 2;
  let best: HTMLElement | null = null;
  let bestScore = Number.POSITIVE_INFINITY;
  for (const el of items) {
    if (el === current) continue;
    const b = el.getBoundingClientRect();
    const x = b.left + b.width / 2;
    const y = b.top + b.height / 2;
    const dx = x - cx;
    const dy = y - cy;
    let primary = 0;
    let secondary = 0;
    if (dir === 'up') {
      if (dy > -4) continue;
      primary = -dy;
      secondary = Math.abs(dx);
    } else if (dir === 'down') {
      if (dy < 4) continue;
      primary = dy;
      secondary = Math.abs(dx);
    } else if (dir === 'left') {
      if (dx > -4) continue;
      primary = -dx;
      secondary = Math.abs(dy);
    } else {
      if (dx < 4) continue;
      primary = dx;
      secondary = Math.abs(dy);
    }
    const score = primary + secondary * 2.2;
    if (score < bestScore) {
      bestScore = score;
      best = el;
    }
  }
  if (best) best.focus();
}

function activate(el: Element | null) {
  if (!(el instanceof HTMLElement)) return;
  if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') {
    el.focus();
    return;
  }
  el.click();
}

function goBack() {
  const back = document.querySelector<HTMLElement>('[data-nav-back]');
  if (back) back.click();
}

function onKey(e: KeyboardEvent) {
  if (e.defaultPrevented || e.altKey || e.ctrlKey || e.metaKey) return;
  if (isTyping(document.activeElement)) return;
  const active = document.activeElement as HTMLElement | null;
  const dirs: Record<string, Dir | undefined> = {
    ArrowUp: 'up',
    ArrowDown: 'down',
    ArrowLeft: 'left',
    ArrowRight: 'right',
  };
  const dir = dirs[e.key];
  if (dir) {
    e.preventDefault();
    move(dir, active);
    return;
  }
  if (e.key === 'Enter') {
    const tag = active?.tagName;
    if (active && tag !== 'BUTTON' && tag !== 'A' && tag !== 'INPUT' && tag !== 'SELECT' && tag !== 'TEXTAREA') {
      e.preventDefault();
      activate(active);
    }
    return;
  }
  if (e.key === 'Escape') {
    e.preventDefault();
    goBack();
  }
}

let lastPadAt = 0;
let lastPadButtons: boolean[] = [];

function pollGamepad(now: number) {
  if (typeof navigator.getGamepads !== 'function') return;
  const pads = navigator.getGamepads();
  let pad: Gamepad | null = null;
  for (const p of Array.from(pads)) {
    if (p && p.connected) {
      pad = p;
      break;
    }
  }
  if (!pad) return;
  const b = pad.buttons.map((x) => x.pressed);
  const fresh = (i: number) => b[i] && !lastPadButtons[i];
  const axisX = pad.axes[0] ?? 0;
  const axisY = pad.axes[1] ?? 0;
  const active = document.activeElement as HTMLElement | null;
  if (now - lastPadAt > 180) {
    if (fresh(12) || (axisY < -0.6 && !lastPadButtons[12])) {
      move('up', active);
      lastPadAt = now;
    } else if (fresh(13) || (axisY > 0.6 && !lastPadButtons[13])) {
      move('down', active);
      lastPadAt = now;
    } else if (fresh(14) || (axisX < -0.6 && !lastPadButtons[14])) {
      move('left', active);
      lastPadAt = now;
    } else if (fresh(15) || (axisX > 0.6 && !lastPadButtons[15])) {
      move('right', active);
      lastPadAt = now;
    } else if (fresh(0)) {
      if (!active || active === document.body) {
        const target = firstTarget();
        if (target) target.focus();
      } else {
        activate(active);
      }
      lastPadAt = now;
    } else if (fresh(1)) {
      goBack();
      lastPadAt = now;
    }
  }
  lastPadButtons = b;
}

export function useSpatialNav(enabled = true) {
  useEffect(() => {
    if (!enabled) return;
    window.addEventListener('keydown', onKey);
    let raf = 0;
    const tick = (now: number) => {
      pollGamepad(now);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => {
      window.removeEventListener('keydown', onKey);
      cancelAnimationFrame(raf);
    };
  }, [enabled]);
}
