import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useLibrary } from '../stores/library';
import { formatDate, formatDuration } from '../lib/format';
import type { Game, Store } from '../types';

const filters: Array<{ key: 'all' | Store; label: string }> = [
  { key: 'all', label: 'All' },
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
  const loading = useLibrary((s) => s.loading);
  const scanning = useLibrary((s) => s.scanning);
  const error = useLibrary((s) => s.error);
  const query = useLibrary((s) => s.query);
  const refresh = useLibrary((s) => s.refresh);
  const scan = useLibrary((s) => s.scan);
  const play = useLibrary((s) => s.play);
  const [filter, setFilter] = useState<'all' | Store>('all');
  const [msg, setMsg] = useState<string | null>(null);
  const navigate = useNavigate();

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const list = games.filter(
    (g) => (filter === 'all' || g.store === filter) && g.name.toLowerCase().includes(query.trim().toLowerCase()),
  );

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

  return (
    <div>
      <div className="spread">
        <div>
          <h1>Library</h1>
          <p className="sub">
            {games.length} {games.length === 1 ? 'game' : 'games'} from Steam, Lutris, Heroic and desktop entries
          </p>
        </div>
        <button className="btn" disabled={scanning} onClick={() => void scan()}>
          {scanning ? 'Scanning...' : 'Rescan'}
        </button>
      </div>

      <div className="chips">
        {filters.map((f) => (
          <button key={f.key} className={'chip' + (filter === f.key ? ' on' : '')} onClick={() => setFilter(f.key)}>
            {f.label}
          </button>
        ))}
      </div>

      {error && <p className="error">{error}</p>}
      {msg && <p className="note" style={{ marginTop: 0 }}>{msg}</p>}

      {loading && list.length === 0 ? (
        <div className="panel pad note">Loading games...</div>
      ) : list.length === 0 ? (
        <div className="panel pad">
          <h2>No games found</h2>
          <p className="note" style={{ marginTop: 0 }}>
            Install games in Steam, Lutris or Heroic, then run a scan. Moss reads only installed games.
          </p>
          <button className="btn primary" disabled={scanning} onClick={() => void scan()}>
            {scanning ? 'Scanning...' : 'Scan now'}
          </button>
        </div>
      ) : (
        <div className="grid">
          {list.map((g) => (
            <div
              key={g.id}
              className="card"
              role="button"
              tabIndex={0}
              onClick={() => navigate(`/game/${encodeURIComponent(g.id)}`)}
              onKeyDown={(e) => e.key === 'Enter' && navigate(`/game/${encodeURIComponent(g.id)}`)}
            >
              <div className="cover">
                <span className="fallback">{initials(g.name)}</span>
                {g.cover_url && (
                  <img src={g.cover_url} alt="" loading="lazy" onError={(e) => { e.currentTarget.style.display = 'none'; }} />
                )}
                <span className="store">{g.store}</span>
              </div>
              <div className="info">
                <span className="name" title={g.name}>{g.name}</span>
                <div className="meta">
                  <span>{formatDuration(g.play_seconds)}</span>
                  <span>{formatDate(g.last_played)}</span>
                </div>
              </div>
              <button className="play" onClick={(e) => { e.stopPropagation(); void onPlay(g); }}>
                Play
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
