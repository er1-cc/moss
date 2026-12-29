import { useEffect, useState } from 'react';
import { getOverlayConfig, getProtonStatus, saveOverlayConfig } from '../lib/tauri';
import { useT } from '../lib/i18n';
import type { OverlayConfig } from '../types';

type ToggleKey = 'fps' | 'frametime' | 'cpu' | 'gpu' | 'temps' | 'vram' | 'clock' | 'battery';

const toggles: Array<{ key: ToggleKey; label: string }> = [
  { key: 'fps', label: 'FPS' },
  { key: 'frametime', label: 'Frame time' },
  { key: 'cpu', label: 'CPU stats' },
  { key: 'gpu', label: 'GPU stats' },
  { key: 'temps', label: 'Temperatures' },
  { key: 'vram', label: 'VRAM' },
  { key: 'clock', label: 'GPU clock' },
  { key: 'battery', label: 'Battery' },
];

export default function Overlay() {
  const t = useT();
  const [config, setConfig] = useState<OverlayConfig | null>(null);
  const [mangohud, setMangohud] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([getOverlayConfig(), getProtonStatus()])
      .then(([c, s]) => {
        setConfig(c);
        setMangohud(s.mangohud);
      })
      .catch((e) => setError(String(e)));
  }, []);

  async function onSave() {
    if (!config) return;
    setError(null);
    try {
      setConfig(await saveOverlayConfig(config));
      setMsg(t('Overlay settings saved. They apply to games launched from Moss.'));
    } catch (e) {
      setError(String(e));
    }
  }

  const set = <K extends keyof OverlayConfig>(key: K, value: OverlayConfig[K]) => {
    if (config) setConfig({ ...config, [key]: value });
  };

  return (
    <div>
      <h1>{t('Overlay')}</h1>
      <p className="sub">{t('MangoHud overlay options for games launched from Moss.')}</p>
      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}
      {!config && !error && <div className="panel pad note">{t('Loading overlay settings...')}</div>}

      {config && (
        <div className="panel pad">
          <div className="field">
            <div>
              <label>{t('Enable overlay')}</label>
              <div className="hint">Adds MangoHud to each launch. Press Shift+F12 in a game to show or hide it.</div>
            </div>
            <input
              type="checkbox"
              checked={config.enabled}
              onChange={(e) => set('enabled', e.target.checked)}
            />
          </div>

          {!mangohud && (
            <p className="note">
              {t('MangoHud is not installed. Install it with your package manager (for example the mangohud package) to see the overlay.')}
            </p>
          )}

          <div className="chips" style={{ marginTop: 12 }}>
            {toggles.map((item) => (
              <button
                key={item.key}
                className={'chip' + (config[item.key] ? ' on' : '')}
                onClick={() => set(item.key, !config[item.key])}
              >
                {t(item.label)}
              </button>
            ))}
          </div>

          <div className="field">
            <label>{t('Position')}</label>
            <select className="inp" value={config.position} onChange={(e) => set('position', e.target.value)}>
              <option value="top-left">{t('Top left')}</option>
              <option value="top-right">{t('Top right')}</option>
              <option value="bottom-left">{t('Bottom left')}</option>
              <option value="bottom-right">{t('Bottom right')}</option>
            </select>
          </div>
          <div className="field">
            <label>{t('Scale')}: {config.scale.toFixed(2)}</label>
            <input
              type="range"
              min={0.5}
              max={2.5}
              step={0.05}
              value={config.scale}
              onChange={(e) => set('scale', Number(e.target.value))}
            />
          </div>
          <div className="field">
            <label>{t('Background opacity')}: {Math.round(config.opacity * 100)}%</label>
            <input
              type="range"
              min={0}
              max={1}
              step={0.05}
              value={config.opacity}
              onChange={(e) => set('opacity', Number(e.target.value))}
            />
          </div>
          <div className="field">
            <div>
              <label>{t('Font file')}</label>
              <div className="hint">Optional full path to a .ttf file for MangoHud.</div>
            </div>
            <input
              className="inp"
              value={config.font}
              placeholder="/usr/share/fonts/..."
              onChange={(e) => set('font', e.target.value)}
              aria-label="Overlay font file"
            />
          </div>
          <div className="field">
            <label>{t('Text colour')}</label>
            <input
              type="color"
              value={config.accent}
              onChange={(e) => set('accent', e.target.value)}
              aria-label="Overlay text colour"
            />
          </div>

          <button className="btn primary" onClick={() => void onSave()}>
            {t('Save overlay settings')}
          </button>
        </div>
      )}
    </div>
  );
}
