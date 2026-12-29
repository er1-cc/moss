import { useEffect, useState } from 'react';
import { useT } from '../lib/i18n';
import { listPlugins, openPluginsFolder, runPluginAction } from '../lib/tauri';
import type { PluginInfo } from '../types';

export default function Plugins() {
  const t = useT();
  const [plugins, setPlugins] = useState<PluginInfo[]>([]);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  async function reload() {
    try {
      setPlugins(await listPlugins());
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    void reload();
  }, []);

  async function onRun(plugin: string, index: number) {
    setError(null);
    setMsg(null);
    setBusy(`${plugin}:${index}`);
    try {
      const out = await runPluginAction(plugin, index);
      setMsg(`${plugin}: ${out}`);
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
  }

  return (
    <div>
      <h1>{t('plugins.title')}</h1>
      <p className="sub">
        {t('Plugins add environment variables and commands. Moss runs them only when you enable them.')}
      </p>
      {error && <p className="error">{error}</p>}
      {msg && <p className="note">{msg}</p>}

      <div className="panel pad" style={{ marginBottom: 16 }}>
        <div className="spread">
          <h2 style={{ margin: 0 }}>{t('Installed plugins')}</h2>
          <button
            className="btn small"
            onClick={() => {
              void openPluginsFolder()
                .then((p) => setMsg(`Plugins folder: ${p}`))
                .catch((e) => setError(String(e)));
            }}
          >
            {t('Open plugins folder')}
          </button>
        </div>
        {plugins.length === 0 ? (
          <p className="note" style={{ marginBottom: 0 }}>
            No plugins installed. Open the plugins folder and add a folder with a plugin.json file.
          </p>
        ) : (
          <div className="list">
            {plugins.map((p) => (
              <div key={p.name} style={{ padding: 12, borderRadius: 12, border: '1px solid var(--line)' }}>
                <div className="spread">
                  <div>
                    <b>{p.name}</b> {p.version && <small>v{p.version}</small>}
                    <br />
                    <small>
                      {p.description || t('No description')} - {p.env_count} env values -{' '}
                      {p.enabled ? t('enabled') : t('disabled')}
                    </small>
                  </div>
                </div>
                {p.actions.length > 0 && (
                  <div style={{ marginTop: 10 }}>
                    {p.actions.some((a) => a.before_launch) && (
                      <div className="hint" style={{ marginBottom: 6 }}>
                        {t('Runs before launch:')} {p.actions.filter((a) => a.before_launch).map((a) => a.label).join(', ')}
                      </div>
                    )}
                    <div className="row" style={{ flexWrap: 'wrap' }}>
                      {p.actions.map((a, i) =>
                        a.show_in_menu ? (
                          <button
                            key={`${a.command}-${i}`}
                            className="btn small"
                            disabled={!p.enabled || busy !== null}
                            title={a.command}
                            onClick={() => void onRun(p.name, i)}
                          >
                            {busy === `${p.name}:${i}` ? t('Running...') : a.label}
                          </button>
                        ) : null,
                      )}
                    </div>
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="panel pad">
        <h2>{t('Plugin file example')}</h2>
        <p className="note" style={{ marginTop: 0 }}>
          Put a folder in the plugins folder. Add <code>plugin.json</code>. A command in{' '}
          <code>actions</code> can appear on this screen and run before a game starts.
        </p>
        <pre className="codeblock">{`{
  "name": "My plugin",
  "version": "1.0",
  "description": "Runs my helper tool",
  "env": { "MY_VAR": "1" },
  "actions": [
    {
      "label": "Run helper",
      "command": "/home/you/bin/my-helper",
      "args": ["--check"],
      "show_in_menu": true,
      "before_launch": false
    }
  ]
}`}</pre>
        <p className="note" style={{ marginBottom: 0 }}>
          Set <code>before_launch</code> to true to run the command before every game launch. If it fails,
          Moss stops the launch and shows the error.
        </p>
      </div>
    </div>
  );
}
