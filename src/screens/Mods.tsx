import { useEffect, useState } from 'react';
import GameSelect from '../components/GameSelect';
import { useT } from '../lib/i18n';
import {
  deleteMod,
  getGameProfile,
  importMod,
  listMods,
  saveGameProfile,
  setModEnabled,
} from '../lib/tauri';
import type { GameProfile, ModInfo } from '../types';

function size(n: number): string {
  if (n < 1024 * 1024) return `${Math.max(1, Math.round(n / 1024))} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

export default function Mods() {
  const t = useT();
  const [gameId, setGameId] = useState('');
  const [profile, setProfile] = useState<GameProfile | null>(null);
  const [mods, setMods] = useState<ModInfo[]>([]);
  const [sourcePath, setSourcePath] = useState('');
  const [busy, setBusy] = useState<string | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function reloadMods(id: string) {
    if (!id) {
      setMods([]);
      return;
    }
    try {
      setMods(await listMods(id));
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    setMsg(null);
    setError(null);
    if (!gameId) {
      setProfile(null);
      setMods([]);
      return;
    }
    getGameProfile(gameId)
      .then(setProfile)
      .catch((e) => setError(String(e)));
    void reloadMods(gameId);
  }, [gameId]);

  async function onSaveDir() {
    if (!profile) return;
    setError(null);
    try {
      setProfile(await saveGameProfile(profile));
      setMsg(t('Game mod folder saved.'));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onImport() {
    if (!gameId || !sourcePath.trim()) return;
    setError(null);
    setBusy('import');
    try {
      const m = await importMod(gameId, sourcePath.trim());
      setMsg(`Added mod '${m.folder}' (${m.files} files, ${size(m.bytes)}).`);
      setSourcePath('');
      await reloadMods(gameId);
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  async function onToggle(mod: ModInfo, enabled: boolean) {
    if (!gameId) return;
    setError(null);
    setBusy(mod.folder);
    try {
      setMsg(await setModEnabled(gameId, mod.folder, enabled));
      await reloadMods(gameId);
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  async function onDelete(folder: string) {
    if (!gameId) return;
    setError(null);
    try {
      await deleteMod(gameId, folder);
      setMsg(`Deleted mod '${folder}'.`);
      await reloadMods(gameId);
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div>
      <h1>{t('mods.title')}</h1>
      <p className="sub">
        {t('Keep mods in Moss and copy them into a game mod folder when you enable them.')}
      </p>
      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('Choose a game')}</h2>
        <GameSelect value={gameId} onChange={setGameId} />
        {!profile && <p className="note">{t('Choose a game to manage its mods.')}</p>}
        {profile && (
          <>
            <div className="field">
              <div>
                <label>{t('Game mod folder')}</label>
                <div className="hint">
                  Folder where this game loads mods. Enable copies mod files there. Disable removes the
                  files that Moss copied.
                </div>
              </div>
              <input
                className="inp"
                value={profile.mod_dir}
                placeholder="~/.local/share/Game/mods"
                onChange={(e) => setProfile({ ...profile, mod_dir: e.target.value })}
                aria-label="Game mod folder"
              />
            </div>
            <button className="btn" onClick={() => void onSaveDir()}>
              {t('Save mod folder')}
            </button>
          </>
        )}
      </div>

      {gameId && profile && (
        <div className="panel pad" style={{ marginBottom: 16 }}>
          <h2>{t('Add a mod')}</h2>
          <div className="field">
            <div>
              <label>{t('Mod folder on this computer')}</label>
              <div className="hint">
                Moss copies this folder into its own mods folder for the game. You can enable it after.
              </div>
            </div>
            <input
              className="inp"
              value={sourcePath}
              placeholder="~/Downloads/MyMod"
              onChange={(e) => setSourcePath(e.target.value)}
              aria-label="Mod source folder"
            />
          </div>
          <button
            className="btn primary"
            disabled={busy !== null || !sourcePath.trim()}
            onClick={() => void onImport()}
          >
            {busy === 'import' ? t('Adding...') : t('Add mod')}
          </button>
          <p className="note" style={{ marginBottom: 0 }}>
            A mod is a folder with the files the game needs. Folder structure is kept.
          </p>
        </div>
      )}

      {gameId && (
        <div className="panel pad">
          <h2>{t('Mods for this game')}</h2>
          {mods.length === 0 ? (
            <p className="note" style={{ marginBottom: 0 }}>
              {t('No mods yet.')}
            </p>
          ) : (
            <div className="list">
              {mods.map((m) => (
                <div className="item" key={m.folder}>
                  <div>
                    <b>{m.folder}</b>
                    <br />
                    <small>
                      {m.files} files - {size(m.bytes)}
                    </small>
                  </div>
                  <div className="row">
                    <label className="row" style={{ fontSize: 12 }}>
                      <input
                        type="checkbox"
                        checked={m.enabled}
                        disabled={busy !== null}
                        onChange={(e) => void onToggle(m, e.target.checked)}
                      />
                      {t('Enabled')}
                    </label>
                    <button
                      className="btn small"
                      disabled={busy !== null}
                      onClick={() => void onDelete(m.folder)}
                    >
                      {t('Delete')}
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
          <p className="note" style={{ marginBottom: 0 }}>
            Moss does not edit game files inside packed archives. Games that load plain files from the mod
            folder work best.
          </p>
        </div>
      )}
    </div>
  );
}
