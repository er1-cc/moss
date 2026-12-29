import { useEffect, useRef, useState } from 'react';
import GameSelect from '../components/GameSelect';
import { useT } from '../lib/i18n';
import {
  backupSaves,
  cloudPull,
  cloudPush,
  deleteBackup,
  exportLibraryJson,
  getCloudStatus,
  getGameProfile,
  importLibraryJson,
  listBackups,
  restoreBackup,
  saveGameProfile,
  testCloud,
} from '../lib/tauri';
import type { BackupInfo, CloudStatus, GameProfile } from '../types';

function mbytes(n: number): string {
  if (n < 1024 * 1024) return `${Math.max(1, Math.round(n / 1024))} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

function when(ts: number): string {
  return ts > 0 ? new Date(ts * 1000).toLocaleString() : '-';
}

export default function Cloud() {
  const t = useT();
  const [gameId, setGameId] = useState('');
  const [profile, setProfile] = useState<GameProfile | null>(null);
  const [backups, setBackups] = useState<BackupInfo[]>([]);
  const [cloud, setCloud] = useState<CloudStatus | null>(null);
  const [remote, setRemote] = useState('');
  const [folder, setFolder] = useState('moss');
  const [busy, setBusy] = useState<string | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const fileRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    getCloudStatus()
      .then((s) => {
        setCloud(s);
        if (s.remotes.length > 0) setRemote(s.remotes[0]);
      })
      .catch((e) => setError(String(e)));
  }, []);

  async function loadGame(id: string) {
    if (!id) {
      setProfile(null);
      setBackups([]);
      return;
    }
    try {
      setProfile(await getGameProfile(id));
      setBackups(await listBackups(id));
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    setMsg(null);
    setError(null);
    void loadGame(gameId);
  }, [gameId]);

  async function onSavePaths() {
    if (!profile) return;
    setError(null);
    try {
      setProfile(await saveGameProfile(profile));
      setMsg(t('Save folders saved.'));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onBackup() {
    if (!gameId) return;
    setError(null);
    setBusy('backup');
    try {
      const info = await backupSaves(gameId);
      setBackups(await listBackups(gameId));
      setMsg(`Backup created: ${info.files} files, ${mbytes(info.bytes)}.`);
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  async function onRestore(name: string) {
    if (!gameId) return;
    setError(null);
    setBusy('restore');
    try {
      setMsg(await restoreBackup(gameId, name));
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  async function onDelete(name: string) {
    if (!gameId) return;
    setError(null);
    try {
      await deleteBackup(gameId, name);
      setBackups(await listBackups(gameId));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onCloud(kind: 'push' | 'pull') {
    setError(null);
    setBusy(kind);
    try {
      const res = kind === 'push'
        ? await cloudPush(remote, folder)
        : await cloudPull(remote, folder);
      setMsg(res);
      if (kind === 'pull' && res.includes('imported')) {
        window.setTimeout(() => window.location.reload(), 900);
      }
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  async function onTestCloud() {
    setError(null);
    setMsg(null);
    setBusy('test');
    try {
      setMsg(await testCloud(remote));
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  async function onExport() {
    setError(null);
    try {
      const json = await exportLibraryJson();
      const blob = new Blob([json], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'moss-library.json';
      a.click();
      URL.revokeObjectURL(url);
      setMsg(t('Library exported to moss-library.json.'));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onImportFile(file: File) {
    setError(null);
    setBusy('import');
    try {
      const text = await file.text();
      const res = await importLibraryJson(text);
      setMsg(`${res} Reloading...`);
      window.setTimeout(() => window.location.reload(), 900);
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  return (
    <div>
      <h1>{t('Saves and Cloud')}</h1>
      <p className="sub">{t('Back up save files, sync them with your own cloud through rclone, and export or import the library.')}</p>

      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <h2>{t('Save backups')}</h2>
        <GameSelect value={gameId} onChange={setGameId} />
        {profile && (
          <>
            <div className="field">
              <div>
                <label>{t('Save folders or files')}</label>
                <div className="hint">One full path per line. You can use ~ for your home folder.</div>
              </div>
              <textarea
                className="inp textarea"
                rows={3}
                value={profile.save_paths}
                placeholder="~/.local/share/Game/saves"
                onChange={(e) => setProfile({ ...profile, save_paths: e.target.value })}
                aria-label="Save folders"
              />
            </div>
            <div className="row" style={{ flexWrap: 'wrap' }}>
              <button className="btn" onClick={() => void onSavePaths()}>
                {t('Save paths')}
              </button>
              <button className="btn primary" disabled={busy !== null} onClick={() => void onBackup()}>
                {busy === 'backup' ? t('Backing up...') : t('Back up now')}
              </button>
            </div>
          </>
        )}

        {gameId && (
          <div className="list" style={{ marginTop: 14 }}>
            {backups.length === 0 ? (
              <p className="note" style={{ margin: 0 }}>{t('No backups yet for this game.')}</p>
            ) : (
              backups.map((b) => (
                <div className="item" key={b.name}>
                  <div>
                    <b>{when(b.created_at)}</b>
                    <br />
                    <small>{b.files} files - {mbytes(b.bytes)}</small>
                  </div>
                  <div className="row">
                    <button className="btn small" disabled={busy !== null} onClick={() => void onRestore(b.name)}>
                      {t('Restore')}
                    </button>
                    <button className="btn small" disabled={busy !== null} onClick={() => void onDelete(b.name)}>
                      {t('Delete')}
                    </button>
                  </div>
                </div>
              ))
            )}
          </div>
        )}

        <div className="row" style={{ marginTop: 16, flexWrap: 'wrap' }}>
          <button className="btn" onClick={() => void onExport()}>
            {t('Export library JSON')}
          </button>
          <button className="btn" disabled={busy !== null} onClick={() => fileRef.current?.click()}>
            {t('Import library JSON')}
          </button>
          <input
            ref={fileRef}
            type="file"
            accept="application/json,.json"
            hidden
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) void onImportFile(f);
              e.target.value = '';
            }}
          />
        </div>
        <p className="note" style={{ marginBottom: 0 }}>
          Backups stay in the Moss data folder. A restore copies files back to the original paths.
        </p>
      </div>

      <div className="panel pad">
        <h2>{t('Cloud sync with rclone')}</h2>
        {!cloud && <p className="note">{t('Checking rclone...')}</p>}
        {cloud && !cloud.rclone && (
          <p className="note">
            rclone is not installed. Install rclone and run <code>rclone config</code> to add your own
            cloud remote. Moss has no account and no server.
          </p>
        )}
        {cloud && cloud.rclone && cloud.remotes.length === 0 && (
          <p className="note">
            rclone is installed, but no remote is set up. Run <code>rclone config</code> in a terminal,
            then scan again.
          </p>
        )}
        {cloud && cloud.rclone && cloud.remotes.length > 0 && (
          <>
            <div className="field">
              <label>{t('rclone remote')}</label>
              <select className="inp" value={remote} onChange={(e) => setRemote(e.target.value)}>
                {cloud.remotes.map((r) => (
                  <option key={r} value={r}>{r}</option>
                ))}
              </select>
            </div>
            <div className="field">
              <label>{t('Folder in the remote')}</label>
              <input className="inp" value={folder} onChange={(e) => setFolder(e.target.value)} />
            </div>
            <div className="row" style={{ flexWrap: 'wrap' }}>
              <button className="btn primary" disabled={busy !== null || !remote} onClick={() => void onCloud('push')}>
                {busy === 'push' ? t('Uploading...') : t('Upload library and saves')}
              </button>
              <button className="btn" disabled={busy !== null || !remote} onClick={() => void onCloud('pull')}>
                {busy === 'pull' ? t('Downloading...') : t('Download library and saves')}
              </button>
              <button className="btn" disabled={busy !== null || !remote} onClick={() => void onTestCloud()}>
                {busy === 'test' ? t('Testing...') : t('Test connection')}
              </button>
            </div>
            <p className="note" style={{ marginBottom: 0 }}>
              Upload sends the library JSON and save backups to your remote. Download brings them back and
              imports the library. API keys are never uploaded.
            </p>
          </>
        )}
        <div className="row" style={{ marginTop: 12 }}>
          <button
            className="btn small"
            onClick={() => {
              getCloudStatus()
                .then((s) => {
                  setCloud(s);
                  if (!remote && s.remotes.length > 0) setRemote(s.remotes[0]);
                })
                .catch((e) => setError(String(e)));
            }}
          >
            {t('Check rclone again')}
          </button>
        </div>
      </div>

      <div className="panel pad" style={{ marginTop: 16 }}>
        <h2>{t('Set up rclone (step by step)')}</h2>
        <ol className="guide">
          <li>
            Install rclone. On Debian or Ubuntu: <code>sudo apt install rclone</code>. On Fedora:{' '}
            <code>sudo dnf install rclone</code>.
          </li>
          <li>
            Open a terminal and run <code>rclone config</code>.
          </li>
          <li>
            Type <code>n</code> for a new remote. Give it a name, for example <code>mydrive</code>.
          </li>
          <li>
            Pick your storage provider from the list (for example Google Drive, OneDrive, Dropbox, SFTP or
            WebDAV). Follow the questions on screen. Most providers open a browser to sign in.
          </li>
          <li>
            When rclone asks to confirm, type <code>y</code>. Then type <code>q</code> to quit.
          </li>
          <li>
            Check it works in a terminal: <code>rclone lsd mydrive:</code>. Then come back to Moss and
            press <code>Check rclone again</code>.
          </li>
          <li>
            Pick the remote in the list above. Press <code>Test connection</code> to check it from Moss.
          </li>
        </ol>
        <p className="note" style={{ marginBottom: 0 }}>
          rclone keeps your cloud login in its own config file. Moss only calls the rclone program. Moss
          has no account and no server, and your cloud password is never saved in Moss. If you use a
          remote that needs a password or key, set it in rclone.
        </p>
      </div>
    </div>
  );
}
