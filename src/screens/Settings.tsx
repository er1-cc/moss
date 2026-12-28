import { useEffect, useState } from 'react';
import { useSettings } from '../stores/settings';
import { useLibrary } from '../stores/library';
import {
  checkForUpdate,
  clearDataKeys,
  getDataStatus,
  listPlugins,
  openPluginsFolder,
  saveDataKeys,
  setPluginEnabled,
} from '../lib/tauri';
import type { DataStatus, PluginInfo, UpdateInfo } from '../types';

const presets = ['#ffffff', '#9aa0a6', '#ff5c5c', '#ff9f43', '#ffd84d', '#58d68d', '#4da3ff', '#a78bfa', '#f472b6'];

export default function Settings() {
  const settings = useSettings((s) => s.settings);
  const update = useSettings((s) => s.update);
  const games = useLibrary((s) => s.games);
  const scanning = useLibrary((s) => s.scanning);
  const scan = useLibrary((s) => s.scan);
  const syncing = useLibrary((s) => s.syncing);
  const refreshData = useLibrary((s) => s.refreshData);
  const syncErrors = useLibrary((s) => s.syncErrors);

  const [status, setStatus] = useState<DataStatus | null>(null);
  const [steamId, setSteamId] = useState('');
  const [steamKey, setSteamKey] = useState('');
  const [sgdbKey, setSgdbKey] = useState('');
  const [igdbId, setIgdbId] = useState('');
  const [igdbSecret, setIgdbSecret] = useState('');
  const [keyMsg, setKeyMsg] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [plugins, setPlugins] = useState<PluginInfo[]>([]);
  const [pluginMsg, setPluginMsg] = useState<string | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [updateMsg, setUpdateMsg] = useState<string | null>(null);
  const [updateBusy, setUpdateBusy] = useState(false);

  useEffect(() => {
    let live = true;
    listPlugins()
      .then((p) => live && setPlugins(p))
      .catch(() => undefined);
    getDataStatus()
      .then((s) => {
        if (!live) return;
        setStatus(s);
        setSteamId(s.steam_id);
        setIgdbId(s.igdb_client_id);
      })
      .catch((e) => live && setKeyMsg(String(e)));
    return () => {
      live = false;
    };
  }, []);

  async function onSaveKeys() {
    setSaving(true);
    setKeyMsg(null);
    try {
      const s = await saveDataKeys({
        steam_id: steamId.trim(),
        steam_api_key: steamKey.trim() || null,
        steamgriddb_api_key: sgdbKey.trim() || null,
        igdb_client_id: igdbId.trim(),
        igdb_client_secret: igdbSecret.trim() || null,
      });
      setStatus(s);
      setSteamKey('');
      setSgdbKey('');
      setIgdbSecret('');
      setKeyMsg('Keys saved. Moss is refreshing game data in the background.');
      void refreshData(true);
    } catch (e) {
      setKeyMsg(`Could not save keys: ${String(e)}`);
    }
    setSaving(false);
  }

  async function onClearKeys() {
    setSaving(true);
    setKeyMsg(null);
    try {
      const s = await clearDataKeys();
      setStatus(s);
      setSteamKey('');
      setSgdbKey('');
      setIgdbId('');
      setIgdbSecret('');
      setKeyMsg('Saved keys cleared. The Steam ID was kept.');
    } catch (e) {
      setKeyMsg(`Could not clear keys: ${String(e)}`);
    }
    setSaving(false);
  }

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
            <button
              className={'chip' + (settings.theme === 'mono' ? ' on' : '')}
              onClick={() => void update({ theme: 'mono' })}
            >
              Mono
            </button>
            <button
              className={'chip' + (settings.theme === 'light' ? ' on' : '')}
              onClick={() => void update({ theme: 'light' })}
            >
              Light
            </button>
            <button
              className={'chip' + (settings.theme === 'nord' ? ' on' : '')}
              onClick={() => void update({ theme: 'nord' })}
            >
              Nord
            </button>
            <button
              className={'chip' + (settings.theme === 'sepia' ? ' on' : '')}
              onClick={() => void update({ theme: 'sepia' })}
            >
              Sepia
            </button>
          </div>
        </div>

        <div className="field">
          <div>
            <label>Accent colour</label>
            <div className="hint">Buttons, active items and highlights. Default is white.</div>
          </div>
          <div className="swatches">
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
              title="Pick any colour"
              aria-label="Pick accent colour"
            />
            <button
              className="btn small"
              onClick={() => void update({ accent: '#ffffff', theme: 'mono' })}
            >
              Reset to black and white
            </button>
          </div>
        </div>

        <div className="field">
          <div>
            <label>Frosted glass blur</label>
            <div className="hint">Blur panels behind the glass effect.</div>
          </div>
          <input
            type="checkbox"
            checked={settings.blur}
            onChange={(e) => void update({ blur: e.target.checked })}
          />
        </div>

        <div className="field">
          <label>Density</label>
          <select
            value={settings.density}
            onChange={(e) => void update({ density: e.target.value as 'comfortable' | 'compact' })}
          >
            <option value="comfortable">Comfortable</option>
            <option value="compact">Compact</option>
          </select>
        </div>
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>Library scan</h2>
          <div className="row">
            <button className="btn" disabled={syncing} onClick={() => void refreshData(true)}>
              {syncing ? 'Refreshing data...' : 'Refresh data'}
            </button>
            <button className="btn" disabled={scanning} onClick={() => void scan()}>
              {scanning ? 'Scanning...' : 'Rescan'}
            </button>
          </div>
        </div>
        <p className="note">
          Found {games.length} games: Steam {counts.steam ?? 0}, Lutris {counts.lutris ?? 0}, Heroic{' '}
          {counts.heroic ?? 0}, desktop entries {counts.desktop ?? 0}. Moss reads installed games only.
        </p>
        <p className="note" style={{ marginBottom: 0 }}>
          Refresh data updates HowLongToBeat times, Steam chart stats, cover art and achievements. Data is
          cached locally, so each source has a short wait before a new lookup.
        </p>
        {syncErrors.length > 0 && (
          <div style={{ marginTop: 10 }}>
            <div className="hint" style={{ color: 'var(--muted)', marginBottom: 4 }}>
              Last refresh report ({syncErrors.length} {syncErrors.length === 1 ? 'error' : 'errors'}):
            </div>
            {syncErrors.map((e, i) => (
              <p className="error" key={i} style={{ margin: '4px 0' }}>
                {e}
              </p>
            ))}
          </div>
        )}
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>Data and API</h2>
        <p className="note" style={{ marginTop: 0 }}>
          HowLongToBeat times and Steam chart stats need no key. A Steam Web API key lets Moss refresh
          achievements online. SteamGridDB and IGDB keys load cover art for more games.
        </p>

        {!status && !keyMsg && <p className="note">Loading key status...</p>}

        {status && (
          <div className="keys-form">
            <div className="field">
              <div>
                <label>Steam ID</label>
                <div className="hint">
                  Leave empty to use the detected account
                  {status.steam_id_detected ? ` (${status.steam_id_detected})` : ' (none detected)'}. Needed for
                  online achievements.
                </div>
              </div>
              <input
                className="inp"
                type="text"
                value={steamId}
                placeholder={status.steam_id_detected ?? '7656...'}
                onChange={(e) => setSteamId(e.target.value)}
                aria-label="Steam ID"
              />
            </div>

            <div className="field">
              <div>
                <label>Steam Web API key {status.has_steam_key ? '- saved' : '- optional'}</label>
                <div className="hint">
                  Free key from steamcommunity.com/dev/apikey. Moss also reads Steam's local achievement cache
                  without a key.
                </div>
              </div>
              <input
                className="inp"
                type="password"
                value={steamKey}
                placeholder={status.has_steam_key ? 'Saved - type a new key to replace' : 'Paste Steam Web API key'}
                onChange={(e) => setSteamKey(e.target.value)}
                aria-label="Steam Web API key"
                autoComplete="off"
              />
            </div>

            <div className="field">
              <div>
                <label>SteamGridDB API key {status.has_steamgriddb_key ? '- saved' : '- optional'}</label>
                <div className="hint">
                  Key from steamgriddb.com/profile/preferences/api. Used for cover art.
                </div>
              </div>
              <input
                className="inp"
                type="password"
                value={sgdbKey}
                placeholder={status.has_steamgriddb_key ? 'Saved - type a new key to replace' : 'Paste SteamGridDB API key'}
                onChange={(e) => setSgdbKey(e.target.value)}
                aria-label="SteamGridDB API key"
                autoComplete="off"
              />
            </div>

            <div className="field">
              <div>
                <label>IGDB Client ID {status.igdb_client_id ? '- saved' : '- optional'}</label>
                <div className="hint">
                  Twitch developer app Client ID. Used as a second cover art source with IGDB.
                </div>
              </div>
              <input
                className="inp"
                type="text"
                value={igdbId}
                placeholder="IGDB Client ID"
                onChange={(e) => setIgdbId(e.target.value)}
                aria-label="IGDB Client ID"
                autoComplete="off"
              />
            </div>

            <div className="field">
              <div>
                <label>IGDB Client Secret {status.has_igdb_secret ? '- saved' : '- optional'}</label>
                <div className="hint">Secret for the IGDB Client ID. Stored only on this computer.</div>
              </div>
              <input
                className="inp"
                type="password"
                value={igdbSecret}
                placeholder={status.has_igdb_secret ? 'Saved - type a new secret to replace' : 'IGDB Client Secret'}
                onChange={(e) => setIgdbSecret(e.target.value)}
                aria-label="IGDB Client Secret"
                autoComplete="off"
              />
            </div>

            <div className="row" style={{ marginTop: 14, flexWrap: 'wrap' }}>
              <button className="btn primary" disabled={saving} onClick={() => void onSaveKeys()}>
                {saving ? 'Saving...' : 'Save keys'}
              </button>
              <button className="btn" disabled={saving} onClick={() => void onClearKeys()}>
                Clear saved keys
              </button>
            </div>
            <p className="note" style={{ marginTop: 10, marginBottom: 0 }}>
              Keys are stored in a local file with owner-only access. They are not stored in the SQLite
              database or sent anywhere except the matching service.
            </p>
          </div>
        )}

        {keyMsg && (
          <p className="note" style={{ marginTop: 10 }}>
            {keyMsg}
          </p>
        )}
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>Plugins</h2>
          <button
            className="btn small"
            onClick={() => {
              void openPluginsFolder()
                .then((p) => setPluginMsg(`Plugins folder: ${p}`))
                .catch((e) => setPluginMsg(String(e)));
            }}
          >
            Open plugins folder
          </button>
        </div>
        <p className="note" style={{ marginTop: 8 }}>
          A plugin is a folder in the Moss data folder under plugins/ with a plugin.json file. Example:{' '}
          <code>{'{"name":"My plugin","version":"1.0","description":"Adds settings","env":{"MY_VAR":"1"}}'}</code>.
          Enabled plugins add their environment variables when Moss launches a game.
        </p>
        {plugins.length === 0 ? (
          <p className="note" style={{ marginBottom: 0 }}>No plugins installed.</p>
        ) : (
          <div className="list">
            {plugins.map((p) => (
              <div className="item" key={p.name}>
                <div>
                  <b>{p.name}</b> {p.version && <small>v{p.version}</small>}
                  <br />
                  <small>{p.description || 'No description'} - {p.env_count} env values</small>
                </div>
                <label className="row" style={{ fontSize: 12 }}>
                  <input
                    type="checkbox"
                    checked={p.enabled}
                    onChange={(e) => {
                      const enabled = e.target.checked;
                      void setPluginEnabled(p.name, enabled)
                        .then(() => listPlugins())
                        .then(setPlugins)
                        .catch((err) => setPluginMsg(String(err)));
                    }}
                  />
                  Enabled
                </label>
              </div>
            ))}
          </div>
        )}
        {pluginMsg && <p className="note" style={{ marginBottom: 0 }}>{pluginMsg}</p>}
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>Updates</h2>
          <button
            className="btn"
            disabled={updateBusy}
            onClick={() => {
              setUpdateBusy(true);
              setUpdateMsg(null);
              void checkForUpdate()
                .then(setUpdateInfo)
                .catch((e) => setUpdateMsg(String(e)))
                .finally(() => setUpdateBusy(false));
            }}
          >
            {updateBusy ? 'Checking...' : 'Check for updates'}
          </button>
        </div>
        {updateMsg && <p className="error">{updateMsg}</p>}
        {updateInfo && (
          <p className="note" style={{ marginBottom: 0 }}>
            Current version: {updateInfo.current}. Latest GitHub release: {updateInfo.latest || 'none'}.
            {updateInfo.available ? ' A new version is available. ' : ' Moss is up to date. '}
            {updateInfo.url && (
              <a href={updateInfo.url} target="_blank" rel="noreferrer">
                {updateInfo.url}
              </a>
            )}
            {updateInfo.available && ' Download the new release from GitHub Releases. Automatic install is not enabled yet.'}
          </p>
        )}
      </div>

      <div className="panel pad">
        <h2>About</h2>
        <p className="note" style={{ margin: 0 }}>
          Moss v0.1.0 - MIT License - Tauri 2 + React. Phases 1 to 4 are in: library, real game data,
          Proton tools, overlay, performance profiles, save backups, cloud sync with rclone, emulator ROMs,
          themes and plugins. No fake data. No Moss account or server.
        </p>
      </div>
    </div>
  );
}
