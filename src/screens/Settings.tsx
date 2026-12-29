import { useEffect, useState } from 'react';
import { useSettings } from '../stores/settings';
import { useLibrary } from '../stores/library';
import { useT } from '../lib/i18n';
import { useSpatialNav } from '../lib/nav';
import {
  checkForUpdate,
  clearDataKeys,
  getDataStatus,
  installUpdate,
  listImageFiles,
  listPlugins,
  listThemes,
  openPluginsFolder,
  openThemesFolder,
  saveDataKeys,
  setPluginEnabled,
} from '../lib/tauri';
import type { DataStatus, ImageBrowser, PluginInfo, ThemeInfo, UpdateInfo } from '../types';

const presets = ['#ffffff', '#9aa0a6', '#ff5c5c', '#ff9f43', '#ffd84d', '#58d68d', '#4da3ff', '#a78bfa', '#f472b6'];

export default function Settings() {
  const t = useT();
  useSpatialNav();
  const settings = useSettings((s) => s.settings);
  const update = useSettings((s) => s.update);
  const bgUrl = useSettings((s) => s.bgUrl);
  const bgError = useSettings((s) => s.bgError);
  const setBackground = useSettings((s) => s.setBackground);
  const clearBackground = useSettings((s) => s.clearBackground);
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
  const [raUser, setRaUser] = useState('');
  const [raKey, setRaKey] = useState('');
  const [keyMsg, setKeyMsg] = useState<string | null>(null);
  const [themes, setThemes] = useState<ThemeInfo[]>([
    { id: 'mono', name: 'Mono', custom: false },
    { id: 'light', name: 'Light', custom: false },
    { id: 'nord', name: 'Nord', custom: false },
    { id: 'sepia', name: 'Sepia', custom: false },
  ]);
  const [themeMsg, setThemeMsg] = useState<string | null>(null);
  const [picker, setPicker] = useState<ImageBrowser | null>(null);
  const [pickerError, setPickerError] = useState<string | null>(null);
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
    listThemes()
      .then((list) => live && setThemes(list))
      .catch(() => undefined);
    getDataStatus()
      .then((s) => {
        if (!live) return;
        setStatus(s);
        setSteamId(s.steam_id);
        setIgdbId(s.igdb_client_id);
        setRaUser(s.ra_username);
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
        ra_username: raUser.trim(),
        ra_api_key: raKey.trim() || null,
      });
      setStatus(s);
      setSteamKey('');
      setSgdbKey('');
      setIgdbSecret('');
      setRaKey('');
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
      setRaKey('');
      setKeyMsg('Saved keys cleared. The Steam ID and RetroAchievements user were kept.');
    } catch (e) {
      setKeyMsg(`Could not clear keys: ${String(e)}`);
    }
    setSaving(false);
  }

  function openPicker(dir?: string) {
    setPickerError(null);
    void listImageFiles(dir)
      .then((browser) => setPicker(browser))
      .catch((e) => setPickerError(String(e)));
  }

  const counts = games.reduce<Record<string, number>>((acc, g) => {
    acc[g.store] = (acc[g.store] ?? 0) + 1;
    return acc;
  }, {});

  return (
    <div>
      <h1>{t('settings.title')}</h1>
      <p className="sub">{t('settings.sub')}</p>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('settings.appearance')}</h2>

        <div className="field">
          <div>
            <label>{t('settings.theme')}</label>
            <div className="hint">Mono is the default: black and white. Add your own theme files too.</div>
          </div>
          <div>
            <div className="row" style={{ flexWrap: 'wrap' }}>
              {themes.map((th) => (
                <button
                  key={th.id}
                  className={'chip' + (settings.theme === th.id ? ' on' : '')}
                  onClick={() => void update({ theme: th.id })}
                >
                  {th.name}
                </button>
              ))}
            </div>
            <div className="row" style={{ marginTop: 8, flexWrap: 'wrap' }}>
              <button
                className="btn small"
                onClick={() => {
                  setThemeMsg(null);
                  void openThemesFolder()
                    .then((p) => setThemeMsg(`Themes folder: ${p}`))
                    .catch((e) => setThemeMsg(String(e)));
                }}
              >
                {t('Open themes folder')}
              </button>
              <button
                className="btn small"
                onClick={() => {
                  setThemeMsg(null);
                  void listThemes()
                    .then((list) => {
                      setThemes(list);
                      setThemeMsg('Theme files reloaded.');
                      if (settings.theme.startsWith('custom:') && !list.some((x) => x.id === settings.theme)) {
                        void update({ theme: 'mono' });
                      }
                    })
                    .catch((e) => setThemeMsg(String(e)));
                }}
              >
                {t('Reload theme files')}
              </button>
            </div>
            <div className="hint" style={{ marginTop: 8 }}>
              Custom themes are JSON files in the themes folder. Copy example-theme.json.txt to ocean.json
              (keep .json at the end), edit the colours and press Reload theme files.
            </div>
            {themeMsg && <div className="hint" style={{ marginTop: 6 }}>{themeMsg}</div>}
          </div>
        </div>

        <div className="field">
          <div>
            <label>{t('settings.language')}</label>
            <div className="hint">Navigation and common labels. Some help text stays in English.</div>
          </div>
          <select
            className="inp"
            value={settings.language || 'en'}
            onChange={(e) => void update({ language: e.target.value })}
            aria-label={t('settings.language')}
          >
            <option value="en">English</option>
            <option value="de">Deutsch</option>
          </select>
        </div>

        <div className="field">
          <div>
            <label>{t('settings.accent')}</label>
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
              {t('Reset to black and white')}
            </button>
          </div>
        </div>

        <div className="field">
          <div>
            <label>{t('Glass blur')}</label>
            <div className="hint">{t('Blur what is behind panels, sidebar and bars.')}</div>
          </div>
          <div className="slider">
            <input
              type="range"
              min={0}
              max={40}
              step={1}
              value={settings.glass_blur}
              onChange={(e) => void update({ glass_blur: Number(e.target.value) })}
              aria-label={t('Glass blur')}
            />
            <span>{settings.glass_blur} px</span>
          </div>
        </div>

        <div className="field">
          <div>
            <label>{t('Glass opacity')}</label>
            <div className="hint">{t('How strong the glass panels show.')}</div>
          </div>
          <div className="slider">
            <input
              type="range"
              min={15}
              max={100}
              step={5}
              value={settings.glass_opacity}
              onChange={(e) => void update({ glass_opacity: Number(e.target.value) })}
              aria-label={t('Glass opacity')}
            />
            <span>{settings.glass_opacity}%</span>
          </div>
        </div>

        <div className="field">
          <label>{t('Density')}</label>
          <select
            value={settings.density}
            onChange={(e) => void update({ density: e.target.value as 'comfortable' | 'compact' })}
          >
            <option value="comfortable">{t('Comfortable')}</option>
            <option value="compact">{t('Compact')}</option>
          </select>
        </div>
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('Background')}</h2>
        <p className="note" style={{ marginTop: 0 }}>
          {t('Add a picture behind the whole app. The glass panels blur it.')}
        </p>
        <div className="bg-row">
          <div className={'bg-preview' + (bgUrl ? ' has-img' : '')}>
            {bgUrl ? (
              <div className="bg-preview-scene" aria-label={t('Preview')}>
                <div className="bg-preview-img" style={{ backgroundImage: `url("${bgUrl}")` }} />
                <div className="bg-preview-dim" />
                <div className="bg-preview-glass">
                  <span>{t('Preview')}</span>
                </div>
              </div>
            ) : (
              <span>{t('No background image')}</span>
            )}
          </div>
          <div className="bg-info">
            <div className="bg-path" title={settings.bg_image}>
              {settings.bg_image || t('No background image')}
            </div>
            <div className="row" style={{ flexWrap: 'wrap' }}>
              <button className="btn small primary" type="button" onClick={() => openPicker()}>
                {t('Choose image')}
              </button>
              {settings.bg_image && (
                <button className="btn small" type="button" onClick={() => void clearBackground()}>
                  {t('Remove image')}
                </button>
              )}
            </div>
            {bgError && <p className="error" style={{ marginTop: 6 }}>{bgError}</p>}
          </div>
        </div>

        <div className="field">
          <div>
            <label>{t('Background blur')}</label>
            <div className="hint">{t('Blur the picture behind the glass panels.')}</div>
          </div>
          <div className="slider">
            <input
              type="range"
              min={0}
              max={40}
              step={1}
              value={settings.bg_blur}
              onChange={(e) => void update({ bg_blur: Number(e.target.value) })}
              disabled={!bgUrl}
              aria-label={t('Background blur')}
            />
            <span>{settings.bg_blur} px</span>
          </div>
        </div>

        <div className="field">
          <div>
            <label>{t('Background dim')}</label>
            <div className="hint">{t('How dark the picture looks.')}</div>
          </div>
          <div className="slider">
            <input
              type="range"
              min={0}
              max={90}
              step={5}
              value={settings.bg_dim}
              onChange={(e) => void update({ bg_dim: Number(e.target.value) })}
              disabled={!bgUrl}
              aria-label={t('Background dim')}
            />
            <span>{settings.bg_dim}%</span>
          </div>
        </div>

        <div className="field">
          <div>
            <label>{t('Game page backdrop')}</label>
            <div className="hint">{t('Show the cover of the game as a soft backdrop on its page.')}</div>
          </div>
          <input
            type="checkbox"
            checked={settings.game_bg}
            onChange={(e) => void update({ game_bg: e.target.checked })}
            aria-label={t('Game page backdrop')}
          />
        </div>
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>{t('Library scan')}</h2>
          <div className="row">
            <button className="btn" disabled={syncing} onClick={() => void refreshData(true)}>
              {syncing ? t('Refreshing data...') : t('common.refresh')}
            </button>
            <button className="btn" disabled={scanning} onClick={() => void scan()}>
              {scanning ? t('common.scanning') : t('common.rescan')}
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
        <h2>{t('settings.data')}</h2>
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

            <div className="field">
              <div>
                <label>RetroAchievements user {status.ra_username ? `- ${status.ra_username}` : '- optional'}</label>
                <div className="hint">Your RetroAchievements user name. Used for emulator game achievements.</div>
              </div>
              <input
                className="inp"
                type="text"
                value={raUser}
                placeholder="RetroAchievements user name"
                onChange={(e) => setRaUser(e.target.value)}
                aria-label="RetroAchievements user name"
                autoComplete="off"
              />
            </div>

            <div className="field">
              <div>
                <label>RetroAchievements Web API key {status.has_ra_key ? '- saved' : '- optional'}</label>
                <div className="hint">
                  Key from retroachievements.org/controlpanel.php (Keys section). Kept on this computer only.
                </div>
              </div>
              <input
                className="inp"
                type="password"
                value={raKey}
                placeholder={status.has_ra_key ? 'Saved - type a new key to replace' : 'Paste RetroAchievements API key'}
                onChange={(e) => setRaKey(e.target.value)}
                aria-label="RetroAchievements API key"
                autoComplete="off"
              />
            </div>

            <div className="row" style={{ marginTop: 14, flexWrap: 'wrap' }}>
              <button className="btn primary" disabled={saving} onClick={() => void onSaveKeys()}>
                {saving ? t('Saving...') : t('settings.saveKeys')}
              </button>
              <button className="btn" disabled={saving} onClick={() => void onClearKeys()}>
                {t('settings.clearKeys')}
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
          <h2 style={{ margin: 0 }}>{t('settings.plugins')}</h2>
          <button
            className="btn small"
            onClick={() => {
              void openPluginsFolder()
                .then((p) => setPluginMsg(`Plugins folder: ${p}`))
                .catch((e) => setPluginMsg(String(e)));
            }}
          >
            {t('Open plugins folder')}
          </button>
        </div>
        <p className="note" style={{ marginTop: 8 }}>
          A plugin is a folder in the Moss data folder under plugins/ with a plugin.json file. Example:{' '}
          <code>{'{"name":"My plugin","version":"1.0","description":"Adds settings","env":{"MY_VAR":"1"},"actions":[{"label":"Run helper","command":"/path/to/helper","args":["--check"],"show_in_menu":true,"before_launch":false}]}'}</code>.
          Enabled plugins add their environment variables when Moss launches a game, run their actions from
          the Plugins screen, and run before-launch actions before a game starts.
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
                  {t('Enabled')}
                </label>
              </div>
            ))}
          </div>
        )}
        {pluginMsg && <p className="note" style={{ marginBottom: 0 }}>{pluginMsg}</p>}
      </div>

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>{t('settings.updates')}</h2>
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
            {updateBusy ? t('Checking...') : t('settings.checkUpdates')}
          </button>
        </div>
        {updateMsg && <p className="note">{updateMsg}</p>}
        {updateInfo && (
          <div>
            <p className="note">
              Current version: {updateInfo.current}. Latest GitHub release: {updateInfo.latest || 'none'}.
              {updateInfo.available
                ? ' A new version is available.'
                : ' Moss is up to date.'}
            </p>
            {updateInfo.available && (
              <div className="row" style={{ flexWrap: 'wrap' }}>
                <button
                  className="btn primary"
                  disabled={updateBusy}
                  onClick={() => {
                    setUpdateBusy(true);
                    setUpdateMsg(null);
                    void installUpdate()
                      .then((m) => setUpdateMsg(m))
                      .catch((e) => setUpdateMsg(String(e)))
                      .finally(() => setUpdateBusy(false));
                  }}
                >
                  {updateBusy ? t('Installing...') : t('settings.installUpdate')}
                </button>
                {updateInfo.url && (
                  <a href={updateInfo.url} target="_blank" rel="noreferrer" className="btn small">
                    Open release page
                  </a>
                )}
              </div>
            )}
            {updateInfo.available && (
              <p className="note">
                Install downloads the new release. An AppImage replaces the running AppImage. A .deb opens
                a system password prompt to install. In a development build Moss only downloads the file
                and shows where it is.
              </p>
            )}
          </div>
        )}
      </div>

      <div className="panel pad">
        <h2>{t('settings.about')}</h2>
        <p className="note" style={{ margin: 0 }}>
          Moss v0.1.0 - MIT License - Tauri 2 + React. Phases 1 to 4 are in: library, real game data,
          Proton tools, overlay, performance profiles, save backups, cloud sync with rclone, emulator ROMs,
          themes, plugins, mods, screenshots, player history and RetroAchievements. No fake data. No Moss
          account or server.
        </p>
      </div>

      {picker && (
        <div className="modal-back" role="presentation" onClick={() => setPicker(null)}>
          <div className="modal bg-picker" role="dialog" aria-label={t('Pick an image')} onClick={(e) => e.stopPropagation()}>
            <div className="spread" style={{ marginBottom: 10 }}>
              <h2 style={{ margin: 0 }}>{t('Pick an image')}</h2>
              <button className="btn small" type="button" onClick={() => setPicker(null)}>
                {t('Close')}
              </button>
            </div>
            <div className="bg-path" title={picker.path}>{picker.path}</div>
            <div className="row" style={{ margin: '8px 0 12px' }}>
              <button
                className="btn small"
                type="button"
                disabled={!picker.parent}
                onClick={() => picker.parent && openPicker(picker.parent)}
              >
                {t('Up')}
              </button>
              <button className="btn small" type="button" onClick={() => openPicker()}>{t('Pictures')}</button>
              <button className="btn small" type="button" onClick={() => openPicker('~')}>{t('Home')}</button>
            </div>
            {pickerError && <p className="error">{pickerError}</p>}
            <div className="bg-list">
              {picker.dirs.map((d) => (
                <button key={d.path} className="bg-item" type="button" onClick={() => openPicker(d.path)}>
                  <span className="bg-icon">/</span>
                  <span>{d.name}</span>
                </button>
              ))}
              {picker.images.map((img) => (
                <button
                  key={img.path}
                  className="bg-item"
                  type="button"
                  onClick={() => {
                    void setBackground(img.path).then(() => {
                      if (!useSettings.getState().bgError) setPicker(null);
                    });
                  }}
                >
                  <span className="bg-icon">▣</span>
                  <span>{img.name}</span>
                </button>
              ))}
              {picker.dirs.length === 0 && picker.images.length === 0 && (
                <p className="note">{t('No images in this folder.')}</p>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
