import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import GameSelect from '../components/GameSelect';
import { useT } from '../lib/i18n';
import {
  getGameProfile,
  getLaunchPreview,
  getProtonStatus,
  saveGameProfile,
} from '../lib/tauri';
import type { GameProfile, LaunchPreview, ProtonStatus } from '../types';

export default function Performance() {
  const t = useT();
  const [gameId, setGameId] = useState('');
  const [profile, setProfile] = useState<GameProfile | null>(null);
  const [status, setStatus] = useState<ProtonStatus | null>(null);
  const [preview, setPreview] = useState<LaunchPreview | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getProtonStatus().then(setStatus).catch(() => undefined);
  }, []);

  useEffect(() => {
    setPreview(null);
    if (!gameId) {
      setProfile(null);
      return;
    }
    getGameProfile(gameId)
      .then(setProfile)
      .catch((e) => setError(String(e)));
  }, [gameId]);

  async function onSave() {
    if (!profile) return;
    setError(null);
    try {
      setProfile(await saveGameProfile(profile));
      setMsg(t('Performance profile saved.'));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onPreview() {
    if (!gameId) return;
    setError(null);
    try {
      setPreview(await getLaunchPreview(gameId));
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div>
      <h1>{t('Performance')}</h1>
      <p className="sub">{t('Per-game launch profile. Moss shows the exact command before you launch.')}</p>
      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('Profile')}</h2>
        <GameSelect value={gameId} onChange={setGameId} />
        {!profile && gameId === '' && <p className="note">{t('Choose a game to edit its performance profile.')}</p>}
        {profile && (
          <>
            <div className="field">
              <div>
                <label>GameMode</label>
                <div className="hint">
                  Adds gamemoderun to the launch command.
                  {status && !status.gamemoderun ? ' GameMode is not installed on this computer.' : ''}
                </div>
              </div>
              <input
                type="checkbox"
                checked={profile.gamemode}
                onChange={(e) => setProfile({ ...profile, gamemode: e.target.checked })}
              />
            </div>
            <div className="field">
              <div>
                <label>{t('HDR hint')}</label>
                <div className="hint">Sets DXVK_HDR=1 for games and tools that support it.</div>
              </div>
              <input
                type="checkbox"
                checked={profile.hdr}
                onChange={(e) => setProfile({ ...profile, hdr: e.target.checked })}
              />
            </div>
            <div className="field">
              <div>
                <label>{t('FPS cap')}</label>
                <div className="hint">0 means no cap. Sets DXVK_FRAME_RATE and MANGOHUD_FPS_LIMIT.</div>
              </div>
              <input
                className="inp"
                type="number"
                min={0}
                max={1000}
                value={profile.fps_limit}
                onChange={(e) => setProfile({ ...profile, fps_limit: Number(e.target.value) || 0 })}
              />
            </div>
            <div className="field">
              <div>
                <label>{t('Extra launch options')}</label>
                <div className="hint">Text added before the normal launch command, for example environment variables.</div>
              </div>
              <input
                className="inp"
                value={profile.launch_options}
                placeholder="MANGOHUD=1"
                onChange={(e) => setProfile({ ...profile, launch_options: e.target.value })}
                aria-label="Extra launch options"
              />
            </div>
            <div className="row" style={{ flexWrap: 'wrap' }}>
              <button className="btn primary" onClick={() => void onSave()}>
                {t('Save profile')}
              </button>
              <button className="btn" onClick={() => void onPreview()}>
                {t('Show launch command')}
              </button>
              <Link className="btn" to="/proton">
                {t('Proton and prefix tools')}
              </Link>
              <Link className="btn" to="/overlay">
                {t('Overlay settings')}
              </Link>
            </div>
            <p className="note" style={{ marginBottom: 0 }}>
              CPU governor and per-game CPU pinning need administrator rights and are not changed by Moss.
            </p>
          </>
        )}
      </div>

      {preview && (
        <div className="panel pad">
          <h2>{t('Final launch command')}</h2>
          <pre className="codeblock">{preview.command}</pre>
          {preview.env.length > 0 && (
            <>
              <div className="hint" style={{ marginTop: 10 }}>Environment from this profile, overlay and plugins:</div>
              <pre className="codeblock">{preview.env.join('\n')}</pre>
            </>
          )}
        </div>
      )}
    </div>
  );
}
