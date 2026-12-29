import { useEffect, useState } from 'react';
import GameSelect from '../components/GameSelect';
import { useLibrary } from '../stores/library';
import { useT } from '../lib/i18n';
import {
  getGameProfile,
  getProtonStatus,
  installDll,
  installProtonGe,
  openPrefix,
  runWinecfg,
  saveGameProfile,
} from '../lib/tauri';
import type { GameProfile, ProtonStatus } from '../types';

function Badge({ on, label }: { on: boolean; label: string }) {
  const t = useT();
  return <span className={'chip' + (on ? ' on' : '')}>{label}: {t(on ? 'found' : 'not found')}</span>;
}

export default function Proton() {
  const t = useT();
  const [status, setStatus] = useState<ProtonStatus | null>(null);
  const [gameId, setGameId] = useState('');
  const games = useLibrary((s) => s.games);
  const game = games.find((g) => g.id === gameId);
  const [profile, setProfile] = useState<GameProfile | null>(null);
  const [dllPath, setDllPath] = useState('');
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function loadStatus() {
    try {
      setStatus(await getProtonStatus());
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    void loadStatus();
  }, []);

  useEffect(() => {
    if (!gameId) {
      setProfile(null);
      return;
    }
    getGameProfile(gameId)
      .then(setProfile)
      .catch((e) => setError(String(e)));
  }, [gameId]);

  async function onInstall() {
    setBusy(true);
    setError(null);
    setMsg(t('Downloading the latest Proton-GE release. This can take a few minutes.'));
    try {
      const tool = await installProtonGe();
      await loadStatus();
      setMsg(`${t('Installed')}: ${tool.name}.`);
    } catch (e) {
      setError(String(e));
      setMsg(null);
    }
    setBusy(false);
  }

  async function onSave() {
    if (!profile) return;
    setError(null);
    try {
      setProfile(await saveGameProfile(profile));
      setMsg(t('Proton settings saved.'));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onPrefix() {
    if (!gameId) return;
    setError(null);
    try {
      const path = await openPrefix(gameId);
      setMsg(`${t('Opened prefix folder')}: ${path}`);
    } catch (e) {
      setError(String(e));
    }
  }

  async function onWinecfg() {
    if (!gameId) return;
    setError(null);
    try {
      setMsg(await runWinecfg(gameId));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onInstallDll() {
    if (!gameId) return;
    setError(null);
    setBusy(true);
    try {
      setMsg(await installDll(gameId, dllPath.trim()));
      setDllPath('');
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  return (
    <div>
      <h1>Proton / Wine</h1>
      <p className="sub">{t('Find Proton versions, install Proton-GE, and manage a game prefix.')}</p>

      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>{t('Tools on this computer')}</h2>
          <button className="btn primary" disabled={busy} onClick={() => void onInstall()}>
            {busy ? t('Installing...') : t('Install latest Proton-GE')}
          </button>
        </div>
        {!status && <p className="note">{t('Checking tools...')}</p>}
        {status && (
          <>
            <div className="chips" style={{ marginTop: 12, marginBottom: 8 }}>
              <Badge on={status.umu} label="UMU" />
              <Badge on={status.protontricks} label="Protontricks" />
              <Badge on={status.wine} label="Wine" />
              <Badge on={status.mangohud} label="MangoHud" />
              <Badge on={status.gamemoderun} label="GameMode" />
            </div>
            {status.tools.length === 0 ? (
              <p className="note" style={{ marginBottom: 0 }}>
                {t('No Proton versions found. Install Proton-GE above, or install Proton with Steam.')}
              </p>
            ) : (
              <div className="list">
                {status.tools.map((t) => (
                  <div className="item" key={t.path}>
                    <b>{t.name}</b>
                    <small>{t.path}</small>
                  </div>
                ))}
              </div>
            )}
          </>
        )}
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('Per-game profile')}</h2>
        <GameSelect value={gameId} onChange={setGameId} />
        {!profile && gameId === '' && <p className="note">{t('Choose a game to edit its Proton settings.')}</p>}
        {profile && (
          <>
            <div className="field">
              <div>
                <label>{t('Proton version')}</label>
                <div className="hint">
                  Used for the prefix, its tools, and to launch non-Steam games. Steam games still launch
                  with Steam's own Proton setting.
                </div>
              </div>
              <select
                className="inp"
                value={profile.proton_name}
                onChange={(e) => setProfile({ ...profile, proton_name: e.target.value })}
              >
                <option value="">{t('Not set')}</option>
                {(status?.tools ?? []).map((t) => (
                  <option key={t.name} value={t.name}>
                    {t.name}
                  </option>
                ))}
              </select>
            </div>
            {game && game.store !== 'steam' && (
              <div className="field">
                <div>
                  <label>{t('Game .exe file (non-Steam)')}</label>
                  <div className="hint">
                    Full path to the Windows .exe. Leave empty to find the first .exe in the game install
                    folder. Moss runs it with the selected Proton version and a Moss prefix.
                  </div>
                </div>
                <input
                  className="inp"
                  value={profile.proton_exe}
                  placeholder={game.install_dir ? `${game.install_dir}/game.exe` : '/home/you/Games/Game/game.exe'}
                  onChange={(e) => setProfile({ ...profile, proton_exe: e.target.value })}
                  aria-label="Game exe for Proton"
                />
              </div>
            )}
            <div className="row" style={{ marginTop: 12, flexWrap: 'wrap' }}>
              <button className="btn primary" onClick={() => void onSave()}>
                {t('Save profile')}
              </button>
              <button className="btn" onClick={() => void onPrefix()}>
                {t('Open prefix folder')}
              </button>
              <button className="btn" onClick={() => void onWinecfg()}>
                {t('Run winecfg')}
              </button>
            </div>
            <div className="field" style={{ marginTop: 14 }}>
              <div>
                <label>{t('Install a DLL')}</label>
                <div className="hint">Full path to a .dll file. Moss copies it to system32 and runs regsvr32 in the prefix.</div>
              </div>
              <input
                className="inp"
                value={dllPath}
                placeholder="/home/you/Downloads/d3d11.dll"
                onChange={(e) => setDllPath(e.target.value)}
                aria-label="DLL file path"
              />
            </div>
            <button className="btn" disabled={busy || !dllPath.trim()} onClick={() => void onInstallDll()}>
              {t('Install DLL')}
            </button>
            <p className="note" style={{ marginBottom: 0 }}>
              Prefix folder: a per-game folder in Moss data. The first winecfg or DLL action lets Proton create it.
            </p>
          </>
        )}
      </div>
    </div>
  );
}
