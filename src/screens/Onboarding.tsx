import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useSettings } from '../stores/settings';
import { useLibrary } from '../stores/library';
import { useT } from '../lib/i18n';

const presets = ['#ffffff', '#9aa0a6', '#ff5c5c', '#ff9f43', '#ffd84d', '#58d68d', '#4da3ff', '#a78bfa', '#f472b6'];

export default function Onboarding() {
  const t = useT();
  const [step, setStep] = useState(0);
  const navigate = useNavigate();
  const settings = useSettings((s) => s.settings);
  const update = useSettings((s) => s.update);
  const scan = useLibrary((s) => s.scan);
  const scanning = useLibrary((s) => s.scanning);
  const games = useLibrary((s) => s.games);

  const counts = games.reduce<Record<string, number>>((acc, g) => {
    acc[g.store] = (acc[g.store] ?? 0) + 1;
    return acc;
  }, {});

  async function onScan() {
    await scan();
    setStep(1);
  }

  async function onDone() {
    await update({ onboarded: true });
    navigate('/', { replace: true });
  }

  return (
    <div className="steps">
      <div className="panel box">
        <div className="dots">
          {[0, 1, 2].map((i) => (
            <span key={i} className={'dot' + (i <= step ? ' on' : '')} />
          ))}
        </div>

        {step === 0 && (
          <>
            <h1>{t('Welcome to Moss')}</h1>
            <p className="note">
              Moss finds games you already installed in Steam, Lutris and Heroic, and desktop entries with
              the Game category. Nothing is uploaded. Everything stays on this computer.
            </p>
            <button className="btn primary" disabled={scanning} onClick={() => void onScan()}>
              {scanning ? t('Scanning your games...') : t('Scan for games')}
            </button>
          </>
        )}

        {step === 1 && (
          <>
            <h1>{t('Scan result')}</h1>
            <p className="note">
              Found {games.length} {games.length === 1 ? 'game' : 'games'}: Steam {counts.steam ?? 0}, Lutris{' '}
              {counts.lutris ?? 0}, Heroic {counts.heroic ?? 0}, desktop entries {counts.desktop ?? 0}.
            </p>
            <p className="note">You can rescan any time from Library or Settings.</p>
            <button className="btn primary" onClick={() => setStep(2)}>
              {t('Next')}
            </button>
          </>
        )}

        {step === 2 && (
          <>
            <h1>{t('Pick your look')}</h1>
            <p className="note">
              Moss starts black and white. Pick any accent colour now, or change it later in Settings.
            </p>
            <div className="swatches" style={{ marginBottom: 16 }}>
              {presets.map((c) => (
                <button
                  key={c}
                  className={'swatch' + (settings.accent.toLowerCase() === c ? ' on' : '')}
                  style={{ background: c }}
                  title={c}
                  onClick={() => void update({ accent: c })}
                />
              ))}
              <input
                type="color"
                value={settings.accent}
                onChange={(e) => void update({ accent: e.target.value })}
                aria-label="Pick accent colour"
              />
            </div>
            <div className="row" style={{ marginBottom: 16 }}>
              <button
                className={'chip' + (settings.theme === 'mono' ? ' on' : '')}
                onClick={() => void update({ theme: 'mono' })}
              >
                {t('Mono (black and white)')}
              </button>
              <button
                className={'chip' + (settings.theme === 'light' ? ' on' : '')}
                onClick={() => void update({ theme: 'light' })}
              >
                {t('Light')}
              </button>
            </div>
            <button className="btn primary" onClick={() => void onDone()}>
              {t('Open my library')}
            </button>
          </>
        )}
      </div>
    </div>
  );
}
