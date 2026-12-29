import { useEffect, useState } from 'react';
import { Link, useParams, useSearchParams } from 'react-router-dom';
import { useLibrary } from '../stores/library';
import { useSettings } from '../stores/settings';
import { useBackdrop } from '../stores/backdrop';
import { useSpatialNav } from '../lib/nav';
import { useT } from '../lib/i18n';
import { formatDate, formatDuration } from '../lib/format';
import {
  deleteScreenshot,
  getAchievements,
  getPlayerHistory,
  listScreenshots,
  searchCoverOptions,
  setGameCover,
  takeScreenshot,
} from '../lib/tauri';
import type { Achievement, AchievementsView, CoverOption, PlayerPoint, ScreenshotInfo } from '../types';

type DetailTab = 'overview' | 'achievements';
type AchFilter = 'all' | 'unlocked' | 'locked';

function num(n: number | null | undefined): string {
  return n == null ? '-' : n.toLocaleString();
}

function pct(part: number, total: number): number {
  return total > 0 ? Math.min(100, Math.round((part / total) * 100)) : 0;
}

function achIcon(a: Achievement): string {
  return a.unlocked ? a.icon_url || a.icon_gray : a.icon_gray || a.icon_url;
}

function sourceLabel(source: string): string {
  if (source === 'Steam API') return 'Steam Web API';
  if (source === 'Steam local cache') return 'Steam local cache';
  return source || 'Steam';
}

export default function GameDetail() {
  const t = useT();
  const { id } = useParams();
  const [params, setParams] = useSearchParams();
  const games = useLibrary((s) => s.games);
  const meta = useLibrary((s) => s.meta);
  const play = useLibrary((s) => s.play);
  const refresh = useLibrary((s) => s.refresh);
  const refreshOne = useLibrary((s) => s.refreshOne);
  const toggleHidden = useLibrary((s) => s.toggleHidden);
  const toggleFavourite = useLibrary((s) => s.toggleFavourite);
  const game = games.find((g) => g.id === decodeURIComponent(id ?? ''));
  const tab: DetailTab = params.get('tab') === 'achievements' ? 'achievements' : 'overview';
  const gameBgOn = useSettings((s) => s.settings.game_bg);
  const setBackdrop = useBackdrop((s) => s.setCover);
  useSpatialNav();

  useEffect(() => {
    if (!gameBgOn || !game) {
      setBackdrop(null);
      return;
    }
    setBackdrop(game.cover_url ?? null);
    return () => setBackdrop(null);
  }, [game, gameBgOn, setBackdrop]);

  const [ach, setAch] = useState<AchievementsView | null>(null);
  const [achError, setAchError] = useState<string | null>(null);
  const [achLoading, setAchLoading] = useState(false);
  const [achVersion, setAchVersion] = useState(0);
  const [achFilter, setAchFilter] = useState<AchFilter>('all');
  const [refreshing, setRefreshing] = useState(false);
  const [refreshMsg, setRefreshMsg] = useState<string | null>(null);
  const [coverOptions, setCoverOptions] = useState<CoverOption[] | null>(null);
  const [coverMsg, setCoverMsg] = useState<string | null>(null);
  const [coverBusy, setCoverBusy] = useState(false);
  const [history, setHistory] = useState<PlayerPoint[]>([]);
  const [shots, setShots] = useState<ScreenshotInfo[]>([]);
  const [shotMsg, setShotMsg] = useState<string | null>(null);
  const [shotBusy, setShotBusy] = useState(false);
  const gameId = game?.id;

  useEffect(() => {
    if (!gameId) {
      setAch(null);
      return;
    }
    let live = true;
    setAchLoading(true);
    getAchievements(gameId)
      .then((v) => {
        if (!live) return;
        setAch(v);
        setAchError(null);
        setAchLoading(false);
      })
      .catch((e) => {
        if (!live) return;
        setAchError(String(e));
        setAchLoading(false);
      });
    return () => {
      live = false;
    };
  }, [gameId, achVersion]);

  useEffect(() => {
    if (!gameId) {
      setHistory([]);
      setShots([]);
      return;
    }
    let live = true;
    getPlayerHistory(gameId)
      .then((h) => live && setHistory(h))
      .catch(() => live && setHistory([]));
    listScreenshots(gameId)
      .then((s) => live && setShots(s))
      .catch(() => live && setShots([]));
    setShotMsg(null);
    return () => {
      live = false;
    };
  }, [gameId, achVersion]);

  if (!game) {
    return (
      <div>
        <h1>{t('Game not found')}</h1>
        <p className="sub">{t('This game is not in the library. Go back and run a scan.')}</p>
        <Link className="btn" to="/">
          {t('Back to library')}
        </Link>
      </div>
    );
  }

  async function onPlay() {
    if (!game) return;
    await play(game.id);
    window.setTimeout(() => void refresh(), 1500);
  }

  async function onRefresh() {
    if (!game) return;
    setRefreshing(true);
    setRefreshMsg(null);
    const report = await refreshOne(game.id, true);
    setRefreshing(false);
    setAchVersion((v) => v + 1);
    if (!report) {
      setRefreshMsg(t('Could not refresh data.'));
    } else if (report.errors.length > 0) {
      setRefreshMsg(`${t('Some data could not load')}: ${report.errors[0]}`);
    } else {
      setRefreshMsg(t('Data updated.'));
    }
  }

  function setTab(next: DetailTab) {
    if (next === 'overview') setParams({}, { replace: true });
    else setParams({ tab: 'achievements' }, { replace: true });
  }

  const m = meta[game.id];
  const hltb = m?.hltb ?? null;
  const stats = m?.stats ?? null;

  async function onFixCover() {
    if (!game) return;
    setCoverBusy(true);
    setCoverMsg(null);
    try {
      const list = await searchCoverOptions(game.id);
      setCoverOptions(list);
    } catch (e) {
      setCoverMsg(String(e));
      setCoverOptions(null);
    }
    setCoverBusy(false);
  }

  async function onPickCover(option: CoverOption) {
    if (!game) return;
    setCoverBusy(true);
    setCoverMsg(null);
    try {
      await setGameCover(game.id, option.url, option.source);
      setCoverOptions(null);
      await refresh();
      setCoverMsg(`${t('Cover set from')} ${option.source}.`);
    } catch (e) {
      setCoverMsg(String(e));
    }
    setCoverBusy(false);
  }

  async function reloadShots() {
    if (!game) return;
    try {
      setShots(await listScreenshots(game.id));
    } catch {
      setShots([]);
    }
  }

  async function onTakeShot() {
    if (!game) return;
    setShotBusy(true);
    setShotMsg(null);
    try {
      const path = await takeScreenshot(game.id);
      setShotMsg(`${t('Screenshot saved')}: ${path}`);
      await reloadShots();
    } catch (e) {
      setShotMsg(String(e));
    }
    setShotBusy(false);
  }

  async function onDeleteShot(name: string) {
    if (!game) return;
    setShotMsg(null);
    try {
      await deleteScreenshot(game.id, name);
      await reloadShots();
    } catch (e) {
      setShotMsg(String(e));
    }
  }

  async function onResetCover() {
    if (!game) return;
    setCoverBusy(true);
    setCoverMsg(null);
    try {
      await setGameCover(game.id, null, null);
      setCoverOptions(null);
      await refresh();
      setCoverMsg(t('Cover reset to the default source.'));
    } catch (e) {
      setCoverMsg(String(e));
    }
    setCoverBusy(false);
  }
  const allAch = ach?.game_id === game.id ? ach.achievements : [];
  const sync = ach?.game_id === game.id ? ach.sync : null;
  const filteredAch = allAch.filter((a) => {
    if (achFilter === 'unlocked') return a.unlocked;
    if (achFilter === 'locked') return !a.unlocked;
    return true;
  });
  const unlockedCount = allAch.filter((a) => a.unlocked).length;
  const totalCount = allAch.length;

  return (
    <div>
      <Link className="btn ghost small" to="/" data-nav-back="1">
        {t('Back to library')}
      </Link>
      <div className="row" style={{ alignItems: 'flex-start', gap: 24, marginTop: 16, flexWrap: 'wrap' }}>
        <div className="card" style={{ width: 220, flex: '0 0 auto' }}>
          <div className="cover">
            <span className="fallback">{game.name.slice(0, 2).toUpperCase()}</span>
            {game.cover_url && (
              <img
                src={game.cover_url}
                alt=""
                onError={(e) => {
                  e.currentTarget.style.display = 'none';
                }}
              />
            )}
            <span className="store">{game.store}</span>
            <button
              className={'star' + (game.favourite ? ' on' : '')}
              title={t(game.favourite ? 'Remove from favourites' : 'Add to favourites')}
              aria-label={t(game.favourite ? 'Remove from favourites' : 'Add to favourites')}
              onClick={() => void toggleFavourite(game.id, !game.favourite)}
            >
              {game.favourite ? '★' : '☆'}
            </button>
          </div>
        </div>
        <div style={{ flex: 1, minWidth: 280 }}>
          <h1>{game.name}</h1>
          <p className="sub">
            {t('Source:')} {game.store}
            {game.hidden && ` - ${t('hidden from the library')}`}
            {m?.cover_source && ` - ${t('cover from')} ${m.cover_source}`}
          </p>
          <div className="row" style={{ flexWrap: 'wrap' }}>
            <button className="btn primary" onClick={() => void onPlay()}>
              {t('Play')}
            </button>
            <button className="btn" onClick={() => void toggleFavourite(game.id, !game.favourite)}>
              {game.favourite ? `★ ${t('Favourite')}` : `☆ ${t('Favourite')}`}
            </button>
            <button className="btn" onClick={() => void toggleHidden(game.id, !game.hidden)}>
              {t(game.hidden ? 'Unhide game' : 'Hide game')}
            </button>
            <button className="btn" disabled={refreshing} onClick={() => void onRefresh()}>
              {refreshing ? t('Refreshing...') : t('Refresh data')}
            </button>
            <button className="btn" disabled={coverBusy} onClick={() => void onFixCover()}>
              {coverBusy ? t('Working...') : t('Fix cover')}
            </button>
            <button className="btn" disabled={shotBusy} onClick={() => void onTakeShot()} title="Capture the screen and save it to Moss">
              {shotBusy ? t('Capturing...') : t('Take screenshot')}
            </button>
            {m?.cover_source && (
              <button className="btn" disabled={coverBusy} onClick={() => void onResetCover()}>
                {t('Use default cover')}
              </button>
            )}
          </div>
          {refreshMsg && (
            <p className="note" style={{ marginTop: 10 }}>
              {refreshMsg}
            </p>
          )}
          {coverMsg && (
            <p className="note" style={{ marginTop: 10 }}>
              {coverMsg}
            </p>
          )}
          {shotMsg && (
            <p className="note" style={{ marginTop: 10 }}>
              {shotMsg}
            </p>
          )}
          {coverOptions && coverOptions.length > 0 && (
            <div className="panel pad" style={{ marginTop: 12 }}>
              <div className="spread">
                <b>{t('Pick a cover')}</b>
                <button className="btn small" onClick={() => setCoverOptions(null)}>
                  {t('Close')}
                </button>
              </div>
              <div className="cover-picker">
                {coverOptions.map((o) => (
                  <button
                    key={o.url}
                    className="cover-option"
                    title={`${t('Use cover from')} ${o.source}`}
                    disabled={coverBusy}
                    onClick={() => void onPickCover(o)}
                  >
                    <img
                      src={o.url}
                      alt=""
                      loading="lazy"
                      onError={(e) => {
                        e.currentTarget.style.display = 'none';
                      }}
                    />
                    <small>{o.source}</small>
                  </button>
                ))}
              </div>
              <p className="note" style={{ marginBottom: 0 }}>
                {t('Click a cover to use it. Covers come from SteamGridDB and IGDB.')}
              </p>
            </div>
          )}

          <div className="tabs">
            <button className={'tab' + (tab === 'overview' ? ' on' : '')} onClick={() => setTab('overview')}>
              {t('Overview')}
            </button>
            <button
              className={'tab' + (tab === 'achievements' ? ' on' : '')}
              onClick={() => setTab('achievements')}
            >
              {t('Achievements')}{totalCount > 0 ? ` (${unlockedCount}/${totalCount})` : ''}
            </button>
          </div>

          {tab === 'overview' && (
            <>
              <div className="panel pad" style={{ marginTop: 12 }}>
                <div className="field">
                  <label>{t('Play time')}</label>
                  <span>{formatDuration(game.play_seconds)}</span>
                </div>
                <div className="field">
                  <label>{t('Last played')}</label>
                  <span>{formatDate(game.last_played)}</span>
                </div>
                <div className="field">
                  <label>HowLongToBeat</label>
                  <span style={{ maxWidth: '65%', textAlign: 'right' }}>
                    {hltb ? (
                      <>
                        Main {formatDuration(hltb.main_seconds)}
                        {hltb.extra_seconds > 0 && ` / Main + Extra ${formatDuration(hltb.extra_seconds)}`}
                        {hltb.completionist_seconds > 0 &&
                          ` / Completionist ${formatDuration(hltb.completionist_seconds)}`}
                        <div className="hint">Source: HowLongToBeat</div>
                      </>
                    ) : m?.hltb_checked ? (
                      t('No data on HowLongToBeat')
                    ) : (
                      t('Not loaded yet')
                    )}
                  </span>
                </div>
                {game.store === 'steam' && (
                  <div className="field">
                    <label>{t('SteamDB stats')}</label>
                    <span style={{ maxWidth: '65%', textAlign: 'right' }}>
                      {stats ? (
                        <>
                          {stats.peak_players != null && (
                            <>
                              Peak {num(stats.peak_players)} players (
                              {stats.peak_scope === 'all-time'
                                ? 'all-time'
                                : stats.peak_scope === 'today'
                                  ? 'today'
                                  : 'recorded'}
                              )
                              <br />
                            </>
                          )}
                          {stats.review_percent != null ? (
                            <>
                              {Math.round(stats.review_percent)}% positive
                              {stats.review_label ? ` - ${stats.review_label}` : ''}
                              {stats.review_total != null ? ` (${num(stats.review_total)} reviews)` : ''}
                            </>
                          ) : (
                            'No review score'
                          )}
                          {stats.current_players != null && (
                            <>
                              <br />
                              {num(stats.current_players)} playing now
                            </>
                          )}
                          <div className="hint">
                            Source: {stats.source}. SteamDB has no public API, so Moss uses Steam chart data.
                          </div>
                        </>
                      ) : m?.stats_checked ? (
                        t('No data')
                      ) : (
                        t('Not loaded yet')
                      )}
                    </span>
                  </div>
                )}
                <div className="field">
                  <label>{t('Achievements')}</label>
                  <span style={{ maxWidth: '65%', textAlign: 'right' }}>
                    {!ach || ach.game_id !== game.id
                      ? achLoading
                        ? t('Loading...')
                        : t('Not loaded yet')
                      : !ach.supported
                        ? t('Not available for this source')
                        : sync && sync.total > 0
                          ? `${sync.unlocked} / ${sync.total} ${t('unlocked')}`
                          : sync?.status === 'none'
                            ? game.store === 'emulator'
                              ? t('No RetroAchievements for this ROM')
                              : t('No Steam achievements')
                            : !ach.has_key
                              ? game.store === 'emulator'
                                ? t('Add RetroAchievements details in Settings')
                                : t('Not loaded yet')
                              : t('No achievements loaded yet')}
                    {sync && sync.total > 0 && (
                      <div className="hint">{t('Source:')} {t(sourceLabel(sync.source))}</div>
                    )}
                  </span>
                </div>
                <div className="field">
                  <label>{t('App ID')}</label>
                  <span>
                    <code>{game.app_id}</code>
                  </span>
                </div>
                <div className="field">
                  <label>{t('Install folder')}</label>
                  <span style={{ maxWidth: '60%', overflowWrap: 'anywhere', textAlign: 'right' }}>
                    {game.install_dir || t('Not reported by the source')}
                  </span>
                </div>
                <div className="field">
                  <label>{t('Launch command')}</label>
                  <span style={{ maxWidth: '60%', overflowWrap: 'anywhere', textAlign: 'right' }}>
                    <code>{game.launch_cmd}</code>
                  </span>
                </div>
              </div>
              <p className="note" style={{ marginTop: 12 }}>
                Play time comes from Moss sessions. HLTB times, Steam chart stats and achievements come from real
                sources and are cached locally. Set Proton, controller, overlay and performance options on their
                own screens.
              </p>
              <div className="panel pad" style={{ marginTop: 12 }}>
                <h2>{t('Player history')}</h2>
                {history.length === 0 ? (
                  <p className="note" style={{ margin: 0 }}>
                    {t('No player history yet. Run Refresh data while online to save the current Steam player count.')}
                  </p>
                ) : (
                  <>
                    <div className="list">
                      {[...history]
                        .reverse()
                        .slice(0, 12)
                        .map((p, i) => (
                          <div className="item" key={`${p.at}-${i}`}>
                            <span>{new Date(p.at * 1000).toLocaleString()}</span>
                            <b>{num(p.players)} {t('playing')}</b>
                          </div>
                        ))}
                    </div>
                    <p className="note" style={{ marginBottom: 0 }}>
                      Real Steam current player counts saved by Moss. {history.length}{' '}
                      {history.length === 1 ? 'point' : 'points'} in total.
                    </p>
                  </>
                )}
              </div>
              <div className="panel pad" style={{ marginTop: 12 }}>
                <div className="spread">
                  <h2 style={{ margin: 0 }}>{t('Screenshots')}</h2>
                  <button className="btn small" disabled={shotBusy} onClick={() => void onTakeShot()}>
                    {shotBusy ? t('Capturing...') : t('Take screenshot')}
                  </button>
                </div>
                {shotMsg && <p className="note">{shotMsg}</p>}
                {shots.length === 0 ? (
                  <p className="note" style={{ marginBottom: 0 }}>
                    {t('No screenshots yet. Press Take screenshot to capture the current screen.')}
                  </p>
                ) : (
                  <div className="shot-grid">
                    {shots.map((s) => (
                      <div className="shot" key={s.name}>
                        <img src={s.data_url} alt={s.name} loading="lazy" />
                        <div className="row" style={{ justifyContent: 'space-between' }}>
                          <small>{new Date(s.created_at * 1000).toLocaleString()}</small>
                          <button className="btn small" onClick={() => void onDeleteShot(s.name)}>
                            {t('Delete')}
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </>
          )}

          {tab === 'achievements' && (
            <div className="panel pad" style={{ marginTop: 12 }}>
              {achError && <p className="error">{achError}</p>}
              {achLoading && (!ach || ach.game_id !== game.id) && <p className="note">Loading achievements...</p>}

              {ach && ach.game_id === game.id && (
                <>
                  {!ach.supported && (
                    <>
                      <h2>{t('Achievements are not available for this source')}</h2>
                      <p className="note" style={{ marginTop: 0 }}>
                        Moss shows real achievements for Steam games and for emulator ROMs through
                        RetroAchievements. {game.name} is a {game.store} game. Moss does not show made-up
                        achievements for other stores.
                      </p>
                    </>
                  )}

                  {ach.supported && achError === null && allAch.length === 0 && (
                    <>
                      {game.store === 'emulator' && !ach.has_key ? (
                        <>
                          <h2>{t('RetroAchievements is not set up')}</h2>
                          <p className="note" style={{ marginTop: 0 }}>
                            Add your RetroAchievements user name and Web API key in Settings, then press
                            Refresh data. Moss matches the ROM title to a RetroAchievements game.
                          </p>
                        </>
                      ) : sync?.status === 'error' ? (
                        <>
                          <h2>{t('Could not load achievements')}</h2>
                          <p className="note" style={{ marginTop: 0 }}>
                            {sync.message || 'The achievement service returned an error.'}
                          </p>
                        </>
                      ) : sync?.status === 'none' ? (
                        <>
                          <h2>{t(game.store === 'emulator' ? 'No RetroAchievements found' : 'No Steam achievements')}</h2>
                          <p className="note" style={{ marginTop: 0 }}>
                            {game.store === 'emulator'
                              ? 'RetroAchievements has no game match for this ROM title, or that game has no achievements. Moss saved no data for it.'
                              : 'Steam has no achievement list for this game.'}
                          </p>
                        </>
                      ) : game.store === 'emulator' ? (
                        <>
                          <h2>{t('No achievements loaded yet')}</h2>
                          <p className="note" style={{ marginTop: 0 }}>
                            Press Refresh data to look up this ROM on RetroAchievements. The ROM title must
                            match a RetroAchievements game. No data appears if there is no match.
                          </p>
                        </>
                      ) : (
                        <>
                          <h2>{t('No achievements loaded yet')}</h2>
                          <p className="note" style={{ marginTop: 0 }}>
                            Moss found no local Steam achievement cache for this game. Start Steam and launch the
                            game once, or add a Steam Web API key in Settings to sync online.
                          </p>
                        </>
                      )}
                      {!(game.store === 'emulator' && !ach.has_key) && (
                        <Link className="btn" to="/settings">
                          {t('common.openSettings')}
                        </Link>
                      )}
                    </>
                  )}

                  {allAch.length > 0 && sync && (
                    <>
                      <div className="ach-head">
                        <div>
                          <b>{sync.unlocked}</b> {t('of')} <b>{sync.total}</b> {t('unlocked')}
                          <div className="hint">{pct(sync.unlocked, sync.total)}% {t('complete')}</div>
                        </div>
                        <div className="ach-source">
                          {t('Source:')} {t(sourceLabel(sync.source))}
                          <br />
                          {t('Sync:')} {formatDate(sync.fetched_at)}
                        </div>
                      </div>
                      <div className="progress" aria-label="Achievement progress">
                        <i style={{ width: `${pct(sync.unlocked, sync.total)}%` }} />
                      </div>

                      <div className="chips" style={{ marginTop: 14 }}>
                        <button
                          className={'chip' + (achFilter === 'all' ? ' on' : '')}
                          onClick={() => setAchFilter('all')}
                        >
                          {t('All')} ({totalCount})
                        </button>
                        <button
                          className={'chip' + (achFilter === 'unlocked' ? ' on' : '')}
                          onClick={() => setAchFilter('unlocked')}
                        >
                          {t('Unlocked')} ({unlockedCount})
                        </button>
                        <button
                          className={'chip' + (achFilter === 'locked' ? ' on' : '')}
                          onClick={() => setAchFilter('locked')}
                        >
                          {t('Locked')} ({totalCount - unlockedCount})
                        </button>
                      </div>

                      <div className="ach-list">
                        {filteredAch.length === 0 ? (
                          <p className="note">{t('No achievements in this filter.')}</p>
                        ) : (
                          filteredAch.map((a) => {
                            const icon = achIcon(a);
                            const desc = a.hidden && !a.unlocked ? t('Hidden achievement') : a.description;
                            return (
                              <div key={a.apiname} className={'ach-row' + (a.unlocked ? ' unlocked' : ' locked')}>
                                {icon ? (
                                  <img
                                    className="ach-icon"
                                    src={icon}
                                    alt=""
                                    loading="lazy"
                                    onError={(e) => {
                                      e.currentTarget.style.display = 'none';
                                    }}
                                  />
                                ) : (
                                  <span className="ach-icon fallback">★</span>
                                )}
                                <div className="ach-main">
                                  <div className="ach-name">{a.name || a.apiname}</div>
                                  {desc && <div className="ach-desc">{desc}</div>}
                                </div>
                                <div className="ach-meta">
                                  {a.global_percent != null && (
                                    <span>{Math.round(a.global_percent)}% {t('percent of players')}</span>
                                  )}
                                  <span className={a.unlocked ? 'ach-yes' : 'ach-no'}>
                                    {a.unlocked ? `${t('Unlocked')} ${formatDate(a.unlocked_at)}` : t('Locked')}
                                  </span>
                                </div>
                              </div>
                            );
                          })
                        )}
                      </div>
                    </>
                  )}

                  {ach.supported && !ach.has_key && (
                    <p className="note" style={{ marginTop: 14 }}>
                      {game.store === 'emulator' ? (
                        <>
                          Add a RetroAchievements user name and Web API key in Settings for emulator
                          achievements. <Link to="/settings">Open Settings</Link>
                        </>
                      ) : (
                        <>
                          Using Steam's local cache. Add a Steam Web API key in Settings for online sync.{' '}
                          <Link to="/settings">Open Settings</Link>
                        </>
                      )}
                    </p>
                  )}
                </>
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
