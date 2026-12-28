import { useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useLibrary } from '../stores/library';
import { formatPlaytime } from '../lib/format';
import type { Game } from '../types';

function hltbHours(seconds: number): string {
  const h = Math.round(seconds / 360) / 10;
  return `${h}h`;
}

type Filter = 'all' | 'favourites' | 'hidden';
type SortKey = 'name' | 'playtime' | 'hltb';

export default function Library() {
  const navigate = useNavigate();
  const { games, loaded, scanning, loading, error, meta, syncing, load, scan, launch, toggleHidden, toggleFavourite, loadMeta, refreshData } = useLibrary();
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<Filter>('all');
  const [sort, setSort] = useState<SortKey>('name');
  const [msg, setMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!loaded) void load();
    void loadMeta();
    void refreshData(false);
  }, [loaded, load, loadMeta, refreshData]);

  const onHide = (g: Game) => {
    const next = !g.hidden;
    setMsg(null);
    void toggleHidden(g.id, next).then(() => {
      if (next) setMsg(`${g.name} is hidden. Show it in the Hidden tab.`);
    });
  };

  const rows = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = games.filter((g) => {
      if (filter === 'hidden' ? !g.hidden : g.hidden) return false;
      if (filter === 'favourites' && !g.favourite) return false;
      if (q && !g.name.toLowerCase().includes(q) && !g.store.toLowerCase().includes(q)) return false;
      return true;
    });
    if (sort === 'playtime') list.sort((a, b) => b.play_seconds - a.play_seconds || a.name.localeCompare(b.name));
    else if (sort === 'hltb') {
      const t = (g: Game) => meta[g.id]?.hltb?.main_seconds ?? -1;
      list.sort((a, b) => t(b) - t(a) || a.name.localeCompare(b.name));
    } else list.sort((a, b) => a.name.localeCompare(b.name));
    return list;
  }, [games, query, filter, sort, meta]);

  const counts = useMemo(() => ({
    all: games.filter((g) => !g.hidden).length,
    favourites: games.filter((g) => !g.hidden && g.favourite).length,
    hidden: games.filter((g) => g.hidden).length,
  }), [games]);

  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Library</h1>
          <p className="sub">
            {scanning ? 'Scanning your computer...' : syncing ? 'Loading game data...' : `${counts.all} games - local files only`}
          </p>
        </div>
        <div className="row">
          <button className="btn" onClick={() => void scan()} disabled={scanning || loading}>
            {scanning ? 'Scanning...' : 'Scan games'}
          </button>
          <button className="btn primary" onClick={() => void refreshData(true)} disabled={syncing}>
            {syncing ? 'Refreshing...' : 'Refresh data'}
          </button>
        </div>
      </div>

      {error && <div className="err">Could not read the library: {error}</div>}
      {msg && <div className="ok-msg">{msg}</div>}

      {!loaded && loading && <div className="empty">Reading your library...</div>}

      {loaded && games.length === 0 && (
        <div className="empty">
          <h2>No games found yet</h2>
          <p>Press Scan games to look for Steam and desktop games.</p>
        </div>
      )}

      {loaded && games.length > 0 && (
        <>
          <div className="toolbar">
            <input
              className="inp search"
              placeholder="Search games"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              aria-label="Search library"
            />
            <div className="chips">
              {(['all', 'favourites', 'hidden'] as Filter[]).map((f) => (
                <button
                  key={f}
                  className={`chip ${filter === f ? 'on' : ''}`}
                  onClick={() => { setFilter(f); setMsg(null); }}
                >
                  {f === 'all' ? 'All' : f === 'favourites' ? 'Favourites' : 'Hidden'}
                  <span className="chip-count">
                    {f === 'all' ? counts.all : f === 'favourites' ? counts.favourites : counts.hidden}
                  </span>
                </button>
              ))}
            </div>
            <select
              className="inp sort"
              value={sort}
              onChange={(e) => setSort(e.target.value as SortKey)}
              aria-label="Sort games"
            >
              <option value="name">Sort: Name</option>
              <option value="playtime">Sort: Playtime</option>
              <option value="hltb">Sort: HLTB time</option>
            </select>
          </div>

          {rows.length === 0 ? (
            <div className="empty">
              <h2>No games here</h2>
              <p>{filter === 'hidden' ? 'Nothing is hidden. Use Hide on a game card to hide it.' : filter === 'favourites' ? 'No favourites yet. Use the star on a game card.' : 'No games match your search.'}</p>
            </div>
          ) : (
            <div className="grid">
              {rows.map((g) => {
                const m = meta[g.id];
                const refresh = () => void refreshData(false);
                return (
                  <div key={g.id} className="card" onClick={() => navigate(`/game/${encodeURIComponent(g.id)}`)}>
                    <div className="cover">
                      {g.cover_url ? <img src={g.cover_url} alt="" loading="lazy" /> : <span>{g.name.slice(0, 2).toUpperCase()}</span>}
                    </div>
                    <div className="card-body">
                      <div className="card-top">
                        <h3 title={g.name}>{g.name}</h3>
                        <span className={g.store === 'steam' ? 'badge steam' : 'badge'}>
                          {g.store === 'steam' ? 'Steam' : 'Desktop'}
                        </span>
                      </div>
                      <div className="meta">
                        {g.play_seconds > 0 ? formatPlaytime(g.play_seconds) : 'Not played yet'}
                      </div>
                      {(m?.hltb || (m?.achievements_total ?? 0) > 0) && (
                        <div className="meta extra">
                          {m?.hltb && <span title={m.hltb.matched_name}>HLTB {hltbHours(m.hltb.main_seconds)}</span>}
                          {m?.hltb && (m.achievements_total ?? 0) > 0 && <span> &middot; </span>}
                          {(m?.achievements_total ?? 0) > 0 && (
                            <span>{m?.achievements_unlocked ?? 0}/{m?.achievements_total} ach</span>
                          )}
                        </div>
                      )}
                      <div className="card-actions" onClick={(e) => e.stopPropagation()}>
                        <button className="btn primary sm" onClick={() => void launch(g.id)}>
                          Play
                        </button>
                        <button className="btn sm" onClick={() => void toggleFavourite(g.id, !g.favourite)}>
                          {g.favourite ? 'Starred' : 'Star'}
                        </button>
                        <button className="btn sm" onClick={() => onHide(g)}>
                          {g.hidden ? 'Unhide' : 'Hide'}
                        </button>
                        <button className="btn sm" onClick={refresh} title="Refresh data for this game">
                          Refresh
                        </button>
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </>
      )}
    </div>
  );
}
