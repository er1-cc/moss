import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useLibrary } from '../stores/library';
import { formatDate, formatDuration } from '../lib/format';
import type { Game, Store } from '../types';

type FilterKey = 'all' | 'favourites' | 'hidden' | Store;
type SortKey = 'name' | 'playtime' | 'lastplayed' | 'hltb' | 'store';

const filters: Array<{ key: FilterKey; label: string }> = [
  { key: 'all', label: 'All' },
  { key: 'favourites', label: 'Favourites' },
  { key: 'hidden', label: 'Hidden' },
  { key: 'steam', label: 'Steam' },
  { key: 'lutris', label: 'Lutris' },
  { key: 'heroic', label: 'Heroic' },
  { key: 'desktop', label: 'Desktop' },
];

function initials(name: string) {
  return name.replace(/[^a-zA-Z0-9 ]/g, '').slice(0, 2).toUpperCase() || '?';
}

export default function Library() {
  const games = useLibrary((s) => s.games);
  const meta = useLibrary((s) => s.meta);
  const loading = useLibrary((s) => s.loading);
  const scanning = useLibrary((s) => s.scanning);
  const syncing = useLibrary((s) => s.syncing);
  const error = useLibrary((s) => s.error);
  const query = useLibrary((s) => s.query);
  const refresh = useLibrary((s) => s.refresh);
  const refreshData = useLibrary((s) => s.refreshData);
  const scan = useLibrary((s) => s.scan);
  const play = useLibrary((s) => s.play);
  const toggleHidden = useLibrary((s) => s.toggleHidden);
  const toggleFavourite = useLibrary((s) => s.toggleFavourite);
  const [filter, setFilter] = useState<FilterKey>('all');
  const [sort, setSort] = useState<SortKey>('name');
  const [msg, setMsg] = useState<string | null>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; id: string } | null>(null);
  const navigate = useNavigate();

  useEffect(() => {
    void (async () => {
      await refresh();
      void refreshData(false);
    })();
  }, [refresh, refreshData]);

  useEffect(() => {
    if (!menu) return;
    const close = () => setMenu(null);
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setMenu(null);
    };
    window.addEventListener('click', close);
    window.addEventListener('scroll', close, true);
    window.addEventListener('resize', close);
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('click', close);
      window.removeEventListener('scroll', close, true);
      window.removeEventListener('resize', close);
      window.removeEventListener('keydown', onKey);
    };
  }, [menu]);

  const hiddenCount = games.filter((g) => g.hidden).length;
  const visibleCount = games.length - hiddenCount;

  const list = games
    .filter((g) => {
      const q = g.name.toLowerCase().includes(query.trim().toLowerCase());
      if (!q) return false;
      if (filter === 'hidden') return g.hidden;
      if (g.hidden) return false;
      if (filter === 'favourites') return g.favourite;
      return filter === 'all' || g.store === filter;
    })
    .sort((a, b) => {
      if (sort === 'playtime') return b.play_seconds - a.play_seconds || a.name.localeCompare(b.name);
      if (sort === 'lastplayed') return (b.last_played ?? 0) - (a.last_played ?? 0) || a.name.localeCompare(b.name);
      if (sort === 'hltb') {
        const av = meta[a.id]?.hltb?.main_seconds ?? -1;
        const bv = meta[b.id]?.hltb?.main_seconds ?? -1;
        return bv - av || a.name.localeCompare(b.name);
      }
      if (sort === 'store') return a.store.localeCompare(b.store) || a.name.localeCompare(b.name);
      return a.name.localeCompare(b.name);
    });

  async function onPlay(g: Game) {
    setMsg(null);
    const err = await play(g.id);
    if (err) {
      setMsg(`Could not launch ${g.name}: ${err}`);
    } else {
      setMsg(`Launched ${g.name}. Play time is tracked when the process closes.`);
      window.setTimeout(() => void refresh(), 1500);
    }
  }

  async function onHide(g: Game) {
    if (g.hidden) {
      setMsg(null);
      await toggleHidden(g.id, false);
    } else {
      await toggleHidden(g.id, true);
      setMsg(`${g.name} is now hidden. Find it in the Hidden tab.`);
    }
  }

  return (
    <div>
      <div className="spread">
        <div>
          <h1>Library</h1>
          <p className="sub">
            {visibleCount} {visibleCount === 1 ? 'game' : 'games'} from Steam, Lutris, Heroic and desktop entries
            {hiddenCount > 0 && ` - ${hiddenCount} hidden`}
            {syncing && ' - updating data...'}
          </p>
        </div>
        <div className="row">
          <select className="sortsel" value={sort} onChange={(e) => setSort(e.target.value as SortKey)} aria-label="Sort games">
            <option value="name">Sort: Name</option>
            <option value="playtime">Sort: Play time</option>
            <option value="lastplayed">Sort: Last played</option>
            <option value="hltb">Sort: HLTB time</option>
            <option value="store">Sort: Store</option>
          </select>
          <button className="btn" disabled={scanning} onClick={() => void scan()}>
            {scanning ? 'Scanning...' : 'Rescan'}
          </button>
        </div>
      </div>

      <div className="chips">
        {filters.map((f) => (
          <button
            key={f.key}
            className={'chip' + (filter === f.key ? ' on' : '')}
            onClick={() => setFilter(f.key)}
          >
            {f.key === 'hidden' ? `Hidden${hiddenCount > 0 ? ` (${hiddenCount})` : ''}` : f.label}
          </button>
        ))}
      </div>

      {error && <p className="error">{error}</p>}
      {msg && <p className="note" style={{ marginTop: 0 }}>{msg}</p>}

      {loading && list.length === 0 ? (
        <div className="panel pad note">Loading games...</div>
      ) : list.length === 0 ? (
        <div className="panel pad">
          <h2>
            {filter === 'hidden' ? 'No hidden games' : filter === 'favourites' ? 'No favourites yet' : 'No games found'}
          </h2>
          <p className="note" style={{ marginTop: 0 }}>
            {filter === 'hidden'
              ? 'Games you hide are kept here. Press Unhide to put a game back in the library.'
              : filter === 'favourites'
                ? 'Press the star on a game card to add it to Favourites.'
                : 'Install games in Steam, Lutris or Heroic, then run a scan. Moss reads only installed games.'}
          </p>
          {filter !== 'hidden' && filter !== 'favourites' && (
            <button className="btn primary" disabled={scanning} onClick={() => void scan()}>
              {scanning ? 'Scanning...' : 'Scan now'}
            </button>
          )}
        </div>
      ) : (
        <div className="grid">
          {list.map((g) => {
            const m = meta[g.id];
            const hltbMain = m?.hltb?.main_seconds ?? 0;
            const achTotal = m?.achievements_total ?? 0;
            const achUnlocked = m?.achievements_unlocked ?? 0;
            return (
              <div
                key={g.id}
                className="card"
                role="button"
                tabIndex={0}
                onClick={() => navigate(`/game/${encodeURIComponent(g.id)}`)}
                onKeyDown={(e) => e.key === 'Enter' && navigate(`/game/${encodeURIComponent(g.id)}`)}
                onContextMenu={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  setMenu({ x: e.clientX, y: e.clientY, id: g.id });
                }}
              >
                <div className="cover">
                  <span className="fallback">{initials(g.name)}</span>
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
                  <span className="store">{g.store}</span>
                  <button
                    className={'star' + (g.favourite ? ' on' : '')}
                    title={g.favourite ? 'Remove from favourites' : 'Add to favourites'}
                    aria-label={g.favourite ? 'Remove from favourites' : 'Add to favourites'}
                    onClick={(e) => {
                      e.stopPropagation();
                      void toggleFavourite(g.id, !g.favourite);
                    }}
                  >
                    {g.favourite ? '★' : '☆'}
                  </button>
                </div>
                <div className="info">
                  <span className="name" title={g.name}>
                    {g.name}
                  </span>
                  <div className="meta">
                    <span>{formatDuration(g.play_seconds)}</span>
                    <span>{formatDate(g.last_played)}</span>
                  </div>
                  {(hltbMain > 0 || achTotal > 0) && (
                    <div className="meta extra">
                      {hltbMain > 0 && <span title="HowLongToBeat main story">HLTB {formatDuration(hltbMain)}</span>}
                      {achTotal > 0 && (
                        <span title="Steam achievements">
                          {achUnlocked}/{achTotal} ach
                        </span>
                      )}
                    </div>
                  )}
                </div>
                <div className="card-actions">
                  <button
                    className="play"
                    onClick={(e) => {
                      e.stopPropagation();
                      void onPlay(g);
                    }}
                  >
                    Play
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {menu && (() => {
        const g = games.find((x) => x.id === menu.id);
        if (!g) return null;
        const left = Math.max(8, Math.min(menu.x, window.innerWidth - 210));
        const top = Math.max(8, Math.min(menu.y, window.innerHeight - 240));
        const run = (fn: () => unknown) => () => {
          setMenu(null);
          void fn();
        };
        return (
          <div
            className="ctx-menu"
            role="menu"
            style={{ left, top }}
            onClick={(e) => e.stopPropagation()}
            onContextMenu={(e) => e.preventDefault()}
          >
            <div className="ctx-title" title={g.name}>
              {g.name}
            </div>
            <button className="ctx-item" role="menuitem" onClick={run(() => onPlay(g))}>
              Play
            </button>
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => toggleFavourite(g.id, !g.favourite))}
            >
              {g.favourite ? 'Remove from favourites' : 'Add to favourites'}
            </button>
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => onHide(g))}
            >
              {g.hidden ? 'Unhide' : 'Hide'}
            </button>
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => refreshData(false))}
            >
              Refresh data
            </button>
            <div className="ctx-sep" />
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => navigate(`/game/${encodeURIComponent(g.id)}`))}
            >
              Open details
            </button>
          </div>
        );
      })()}
    </div>
  );
}
