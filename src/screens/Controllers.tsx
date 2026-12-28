import { useEffect, useState } from 'react';
import GameSelect from '../components/GameSelect';
import { getControllers, getGameProfile, saveGameProfile } from '../lib/tauri';
import type { ControllerDevice, GameProfile } from '../types';

export default function Controllers() {
  const [devices, setDevices] = useState<ControllerDevice[]>([]);
  const [gameId, setGameId] = useState('');
  const [profile, setProfile] = useState<GameProfile | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getControllers()
      .then(setDevices)
      .catch((e) => setError(String(e)));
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

  async function onSave() {
    if (!profile) return;
    setError(null);
    try {
      setProfile(await saveGameProfile(profile));
      setMsg('Controller profile saved.');
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div>
      <h1>Controllers</h1>
      <p className="sub">See connected controllers and save a controller profile for each game.</p>

      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>Connected controllers</h2>
        {devices.length === 0 ? (
          <p className="note" style={{ marginBottom: 0 }}>No controller devices found in /proc/bus/input/devices.</p>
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
        <h2>Per-game profile</h2>
        <GameSelect value={gameId} onChange={setGameId} />
        {!profile && gameId === '' && <p className="note">Choose a game to edit its controller profile.</p>}
        {profile && (
          <>
            <div className="field">
              <label>Virtual pad style</label>
              <select
                className="inp"
                value={profile.controller_layout}
                onChange={(e) => setProfile({ ...profile, controller_layout: e.target.value })}
              >
                <option value="xbox">Xbox style</option>
                <option value="dualsense">DualSense style</option>
              </select>
            </div>
            <div className="field">
              <div>
                <label>Dead zone: {profile.controller_deadzone}%</label>
                <div className="hint">Ignore small stick movement near the centre.</div>
              </div>
              <input
                type="range"
                min={0}
                max={40}
                value={profile.controller_deadzone}
                onChange={(e) => setProfile({ ...profile, controller_deadzone: Number(e.target.value) })}
              />
            </div>
            <div className="field">
              <label>Vibration</label>
              <input
                type="checkbox"
                checked={profile.controller_vibration}
                onChange={(e) => setProfile({ ...profile, controller_vibration: e.target.checked })}
              />
            </div>
            <button className="btn primary" onClick={() => void onSave()}>
              Save profile
            </button>
          </>
        )}
        <p className="note" style={{ marginBottom: 0 }}>
          Moss saves this profile for each game. A virtual gamepad needs access to /dev/uinput and a remap
          daemon. Moss does not create a virtual pad yet, so this profile alone does not remap buttons.
        </p>
      </div>
    </div>
  );
}
