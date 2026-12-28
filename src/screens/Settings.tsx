import { useSettings } from '../stores/settings';
import { useLibrary } from '../stores/library';

const presets = ['#ffffff', '#9aa0a6', '#ff5c5c', '#ff9f43', '#ffd84d', '#58d68d', '#4da3ff', '#a78bfa', '#f472b6'];

export default function Settings() {
  const settings = useSettings((s) => s.settings);
  const update = useSettings((s) => s.update);
  const games = useLibrary((s) => s.games);
  const scanning = useLibrary((s) => s.scanning);
  const scan = useLibrary((s) => s.scan);

  const counts = games.reduce<Record<string, number>>((acc, g) => {
    acc[g.store] = (acc[g.store] ?? 0) + 1;
    return acc;
  }, {});

  return (
    <div>
      <h1>Settings</h1>
      <p className="sub">Changes apply at once and are saved locally.</p>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>Appearance</h2>

        <div className="field">
          <div>
            <label>Theme</label>
            <div className="hint">Mono is the default: black and white.</div>
          </div>
          <div className="row">
            <button className={'chip' + (settings.theme === 'mono' ? ' on' : '')} onClick={() => void update({ theme: 'mono' })}>Mono</button>
            <button className={'chip' + (settings.theme === 'light' ? ' on' : '')} onClick={() => void update({ theme: 'light' })}>Light</button>
          </div>
        </div>

        <div className="field">
          <div>
            <label>Accent colour</label>
            <div className="hint">Buttons, active items and highlights. Default is white.</div>
          </div>
          <div className="swatches">
            {presets.map((c) => (
              <button key={c} className={'swatch' + (settings.accent.toLowerCase() === c ? ' on' : '')} style={{ background: c }} title={c} onClick={() => void update({ accent: c })} />
            ))}
            <input type="color" value={settings.accent} onChange={(e) => void update({ accent: e.target.value })} title="Pick any colour" aria-label="Pick accent colour" />
            <button className="btn small" onClick={() => void update({ accent: '#ffffff', theme: 'mono' })}>Reset to black and white</button>
          </div>
        </div>

        <div className="field">
          <div>
            <label>Frosted glass blur</label>
            <div className="hint">Blur panels behind the glass effect.</div>
          </div>
          <input type="checkbox" checked={settings.blur} onChange={(e) => void update({ blur: e.target.checked })} />
        </div>

        <div className="field">
          <label>Density</label>
          <select value={settings.density} onChange={(e) => void update({ density: e.target.value as 'comfortable' | 'compact' })}>
            <option value="comfortable">Comfortable</option>
            <option value="compact">Compact</option>
          </select>
        </div>
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>Library scan</h2>
          <button className="btn" disabled={scanning} onClick={() => void scan()}>{scanning ? 'Scanning...' : 'Rescan'}</button>
        </div>
        <p className="note">
          Found {games.length} games: Steam {counts.steam ?? 0}, Lutris {counts.lutris ?? 0}, Heroic {counts.heroic ?? 0}, desktop entries {counts.desktop ?? 0}. Moss reads installed games only.
        </p>
      </div>

      <div className="panel pad">
        <h2>About</h2>
        <p className="note" style={{ margin: 0 }}>
          Moss v0.1.0 - MIT License - Tauri 2 + React. Phase 1 MVP.<br />
          Data for Phase 2 (HowLongToBeat, SteamDB, SteamGridDB, real achievements) and Phase 3 (Proton, controller, overlay, cloud sync) is not part of this build.
        </p>
      </div>
    </div>
  );
}
