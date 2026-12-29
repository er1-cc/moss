import { useEffect, useState } from 'react';
import GameSelect from '../components/GameSelect';
import { useT } from '../lib/i18n';
import {
  getControllers,
  getGameProfile,
  getVirtualPadStatus,
  saveGameProfile,
  startVirtualPad,
  stopVirtualPad,
} from '../lib/tauri';
import type { ControllerDevice, GameProfile } from '../types';

export default function Controllers() {
  const t = useT();
  const [devices, setDevices] = useState<ControllerDevice[]>([]);
  const [gameId, setGameId] = useState('');
  const [profile, setProfile] = useState<GameProfile | null>(null);
  const [running, setRunning] = useState(false);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getControllers()
      .then(setDevices)
      .catch((e) => setError(String(e)));
    getVirtualPadStatus().then(setRunning).catch(() => {});
    const timer = window.setInterval(() => {
      getVirtualPadStatus().then(setRunning).catch(() => {});
    }, 3000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    setMsg(null);
    setError(null);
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
      setMsg(t('Controller profile saved.'));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onStart() {
    if (!gameId) return;
    setError(null);
    setMsg(null);
    setBusy(true);
    try {
      if (profile) {
        setProfile(await saveGameProfile(profile));
      }
      setMsg(await startVirtualPad(gameId));
      setRunning(await getVirtualPadStatus());
    } catch (e) {
      setError(String(e));
      setRunning(await getVirtualPadStatus());
    }
    setBusy(false);
  }

  async function onStop() {
    setError(null);
    setBusy(true);
    try {
      setMsg(await stopVirtualPad());
      setRunning(false);
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  const knownDevice = profile && devices.some((d) => d.path === profile.controller_device);

  return (
    <div>
      <h1>{t('Controllers')}</h1>
      <p className="sub">{t('See connected controllers, remap a pad and save a controller profile for each game.')}</p>

      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('Connected controllers')}</h2>
        {devices.length === 0 ? (
          <p className="note" style={{ marginBottom: 0 }}>
            {t('No controller devices found in /proc/bus/input/devices.')}
          </p>
        ) : (
          <div className="list">
            {devices.map((d) => (
              <div className="item" key={d.path || d.name}>
                <b>{d.name}</b>
                <small>{d.path}</small>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('Per-game profile')}</h2>
        <GameSelect value={gameId} onChange={setGameId} />
        {!profile && gameId === '' && (
          <p className="note">{t('Choose a game to edit its controller profile.')}</p>
        )}
        {profile && (
          <>
            <div className="field">
              <label>{t('Controller device')}</label>
              <select
                className="inp"
                value={knownDevice || !profile.controller_device ? profile.controller_device : '__custom'}
                onChange={(e) => {
                  if (e.target.value !== '__custom') {
                    setProfile({ ...profile, controller_device: e.target.value });
                  }
                }}
                aria-label="Controller device"
              >
                <option value="">{t('Choose a connected controller...')}</option>
                {devices.map((d) => (
                  <option key={d.path} value={d.path}>
                    {d.name} ({d.path})
                  </option>
                ))}
                {!knownDevice && profile.controller_device && (
                  <option value="__custom">{profile.controller_device}</option>
                )}
              </select>
              <input
                className="inp"
                style={{ marginTop: 8 }}
                value={profile.controller_device}
                placeholder="/dev/input/event5"
                onChange={(e) => setProfile({ ...profile, controller_device: e.target.value })}
                aria-label="Controller event path"
              />
            </div>
            <div className="field">
              <label>{t('Virtual pad style')}</label>
              <select
                className="inp"
                value={profile.controller_layout}
                onChange={(e) => setProfile({ ...profile, controller_layout: e.target.value })}
              >
                <option value="xbox">{t('Xbox style')}</option>
                <option value="dualsense">{t('DualSense style')}</option>
              </select>
            </div>
            <div className="field">
              <label>{t('Button remap')}</label>
              <select
                className="inp"
                value={profile.controller_remap || 'standard'}
                onChange={(e) => setProfile({ ...profile, controller_remap: e.target.value })}
              >
                <option value="standard">{t('Standard (no change)')}</option>
                <option value="swap_ab">{t('Swap A and B')}</option>
                <option value="swap_xy">{t('Swap X and Y')}</option>
                <option value="swap_both">{t('Swap A/B and X/Y')}</option>
              </select>
            </div>
            <div className="field">
              <div>
                <label>{t('Dead zone')}: {profile.controller_deadzone}%</label>
                <div className="hint">Ignore small stick movement near the centre.</div>
              </div>
              <input
                type="range"
                min={0}
                max={40}
                value={profile.controller_deadzone}
                onChange={(e) =>
                  setProfile({ ...profile, controller_deadzone: Number(e.target.value) })
                }
              />
            </div>
            <div className="field">
              <label>{t('Vibration')}</label>
              <input
                type="checkbox"
                checked={profile.controller_vibration}
                onChange={(e) =>
                  setProfile({ ...profile, controller_vibration: e.target.checked })
                }
              />
            </div>
            <div className="field">
              <div>
                <label>{t('Virtual gamepad')}</label>
                <div className="hint">
                  Start a remapped virtual pad when you play this game. Leave Moss open while you play.
                </div>
              </div>
              <input
                type="checkbox"
                checked={profile.virtual_pad}
                onChange={(e) => setProfile({ ...profile, virtual_pad: e.target.checked })}
                aria-label="Use virtual gamepad"
              />
            </div>
            <div className="row" style={{ flexWrap: 'wrap' }}>
              <button className="btn primary" onClick={() => void onSave()}>
                {t('Save profile')}
              </button>
              <button
                className="btn"
                disabled={busy || !profile.controller_device.trim()}
                onClick={() => void onStart()}
              >
                {busy ? t('Working...') : t('Start virtual pad')}
              </button>
              <button className="btn" disabled={busy || !running} onClick={() => void onStop()}>
                {t('Stop virtual pad')}
              </button>
              <span className="note" style={{ margin: 0 }}>
                Status: {running ? t('virtual pad running') : t('virtual pad stopped')}
              </span>
            </div>
          </>
        )}
        <p className="note" style={{ marginBottom: 0 }}>
          The virtual pad copies controller buttons and sticks to a new Linux input device. It swaps
          buttons and applies the dead zone. It needs read access to the controller device and write
          access to /dev/uinput (usually the input group). Vibration is saved in the profile but is not
          sent through the virtual pad yet. For a Steam game, use Steam Input for full remapping.
        </p>
      </div>
    </div>
  );
}
