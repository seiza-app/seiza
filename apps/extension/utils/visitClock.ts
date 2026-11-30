// A small readout in the corner of a tab whose visit is in its last minute before its time limit
// locks it (visitLimit.ts), so the lock doesn't come out of nowhere. It sits over the page
// without catching clicks, in a shadow root like the pause cover (shadowHost.ts).

const css = `
:host { all: initial; pointer-events: none; }
.clock {
  position: absolute;
  right: 16px;
  bottom: 16px;
  padding: 6px 10px;
  border: 1px solid rgb(220 228 255 / 0.14);
  border-radius: 3px;
  background: rgb(8 11 22 / 0.82);
  color: #a9b1cc;
  font: 11px/1.4 ui-monospace, 'SF Mono', SFMono-Regular, Menlo, monospace;
  letter-spacing: 0.08em;
  font-variant-numeric: tabular-nums;
  box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
}
.star { color: #f5c86b; }
`;

/** Shows the readout counting down to `endsAt`. Returns a function that removes it. */
export function showVisitClock(siteName: string, endsAt: number): () => void {
  const { host, root } = shadowHost('lock-in-clock');
  host.style.setProperty('pointer-events', 'none', 'important');

  const style = document.createElement('style');
  style.textContent = css;
  const clock = document.createElement('div');
  clock.className = 'clock';
  clock.setAttribute('role', 'timer');
  const star = document.createElement('span');
  star.className = 'star';
  star.textContent = '✦ ';
  const text = document.createElement('span');
  clock.append(star, text);
  root.append(style, clock);
  document.documentElement.append(host);

  const draw = () => {
    const seconds = Math.max(0, Math.ceil((endsAt - Date.now()) / 1000));
    text.textContent = `${siteName} · ${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
    clock.setAttribute('aria-label', `${seconds} seconds left on ${siteName}`);
  };
  draw();
  const tick = setInterval(draw, 1000);

  return () => {
    clearInterval(tick);
    host.remove();
  };
}
