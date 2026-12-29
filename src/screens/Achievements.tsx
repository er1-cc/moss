import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { getAchievementsSummary } from '../lib/tauri';
import { useLibrary } from '../stores/library';
import { useT } from '../lib/i18n';
import { formatDate } from '../lib/format';
import type { AchievementSummary, AchievementSummaryView } from '../types';

function pct(part: number, total: number): number {
  return total > 0 ? Math.min(100, Math.round((part / total) * 100)) : 0;
}

function initials(name: string): string {
  return name.replace(/[^a-zA-Z0-9 ]/g, '').slice(0, 2).toUpperCase() || '?';
}

function sourceLabel(source: string): string {
  if (source === 'Steam API') return 'Steam Web API';
  if (source === 'Steam local cache') return 'Steam local cache';
  return source || 'Steam';
}

export default function Achievements() {
  const t = useT();
  const [summary, setSummary] = useState<AchievementSummaryView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const refreshData = useLibrary((s) => s.refreshData);
  const syncing = useLibrary((s) => s.syncing);
  const syncErrors = useLibrary((s) => s.syncErrors);
  const lastSync = useLibrary((s) => s.lastSync);

  async function load() {
    try {
      setError(null);
      setSummary(await getAchievementsSummary());
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    let live = true;
    (async () => {
      try {
        let s = await getAchievementsSummary();
        if (s.games.length === 0) {
          await refreshData(false);
          s = await getAchievementsSummary();
        }
        if (live) setSummary(s);
      } catch (e) {
        if (live) setError(String(e));
      }
    })();
    return () => {
      live = false;
    };
  }, [refreshData]);

  useEffect(() => {
    if (lastSync) void load();
  }, [lastSync]);

  async function onRefresh() {
    setBusy(true);
    await refreshData(true);
    await load();
    setBusy(false);
  }

  const games: AchievementSummary[] = summary?.games ?? [];
  const totalPct = summary ? pct(summary.total_unlocked, summary.total_available) : 0;

  return (
    <div>
      <div className="spread">
        <div>
          <h1>{t('Achievements')}</h1>
          <p className="sub">
            {t("Real Steam achievements from Steam's local cache or the Steam Web API. No source means no achievements are shown.")}
          </p>
        </div>
        <button className="btn" disabled={busy || syncing} onClick={() => void onRefresh()}>
          {busy || syncing ? t('Refreshing...') : t('Refresh achievements')}
        </button>
      </div>

      {error && <p className="error">{error}</p>}
      {!summary && !error && <div className="panel pad note">{t('Loading achievements...')}</div>}

      {summary && (
        <>
          {games.length > 0 && (
            <>
              <div className="stats">
                <div className="stat">
                  <b>
                    {summary.total_unlocked} / {summary.total_available}
                  </b>
                  <small>{t('achievements unlocked')}</small>
                </div>
                <div className="stat">
                  <b>{totalPct}%</b>
                  <small>{t('overall completion')}</small>
                </div>
                <div className="stat">
                  <b>{games.length}</b>
                  <small>{t(games.length === 1 ? 'game with achievements' : 'games with achievements')}</small>
                </div>
              </div>

              <div className="list">
                {games.map((g) => {
                  const p = pct(g.unlocked, g.total);
                  return (
                    <Link
                      key={g.game_id}
                      className="item ach-game"
                      to={`/game/${encodeURIComponent(g.game_id)}?tab=achievements`}
                    >
                      <div className="ach-game-left">
                        <div className="ach-cover">
                          <span>{initials(g.name)}</span>
                          {g.cover_url && (
                            <img
                              src={g.cover_url}
                              alt=""
                              loading="lazy"
                              onError={(e) => {
                                e.currentTarget.style.display = 'none';
                              }}
                            />
                          )}
                        </div>
                        <div className="ach-game-main">
                          <b>{g.name}</b>
                          <div className="progress">
                            <i style={{ width: `${p}%` }} />
                          </div>
                          <small>
                            {t(sourceLabel(g.source))} - {t('synced')} {formatDate(g.fetched_at)}
                            {g.last_unlocked_at ? ` - ${t('last unlock')} ${formatDate(g.last_unlocked_at)}` : ''}
                          </small>
                        </div>
                      </div>
                      <div className="ach-game-nums">
                        <b>
                          {g.unlocked} / {g.total}
                        </b>
                        <small>{p}%</small>
                      </div>
                    </Link>
                  );
                })}
              </div>
            </>
          )}

          {games.length === 0 && (
            <div className="panel pad">
              <h2>{t('No achievements loaded yet')}</h2>
              <p className="note" style={{ marginTop: 0 }}>
                {summary.has_key
                  ? 'Steam returned no achievement data for your installed games. Press Refresh achievements.'
                  : 'Moss reads achievements from the local Steam cache. If no cache exists, add a Steam Web API key in Settings to sync online.'}
              </p>
              {syncErrors.length > 0 && <p className="error">{t('Last data error:')} {syncErrors[0]}</p>}
              <Link className="btn" to="/settings">
                {t('common.openSettings')}
              </Link>
            </div>
          )}

          {summary && !summary.has_key && (
            <p className="note" style={{ marginTop: 14 }}>
              No Steam Web API key set. Moss uses Steam's local achievement cache. Add a key in Settings for
              online sync. <Link to="/settings">Open Settings</Link>
            </p>
          )}
        </>
      )}
    </div>
  );
}
