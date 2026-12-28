import { Link, useParams } from 'react-router-dom';
import { useLibrary } from '../stores/library';
import { formatDate, formatDuration } from '../lib/format';

export default function GameDetail() {
  const { id } = useParams();
  const games = useLibrary((s) => s.games);
  const play = useLibrary((s) => s.play);
  const refresh = useLibrary((s) => s.refresh);
  const toggleHidden = useLibrary((s) => s.toggleHidden);
  const toggleFavourite = useLibrary((s) => s.toggleFavourite);
  const game = games.find((g) => g.id === decodeURIComponent(id ?? ''));

  if (!game) {
    return (
      <div>
        <h1>Game not found</h1>
        <p className="sub">This game is not in the library. Go back and run a scan.</p>
        <Link className="btn" to="/">
          Back to library
        </Link>
      </div>
    );
  }

  async function onPlay() {
    if (!game) return;
    await play(game.id);
    window.setTimeout(() => void refresh(), 1500);
  }

  return (
    <div>
      <Link className="btn ghost small" to="/">
        Back to library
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
              title={game.favourite ? 'Remove from favourites' : 'Add to favourites'}
              aria-label={game.favourite ? 'Remove from favourites' : 'Add to favourites'}
              onClick={() => void toggleFavourite(game.id, !game.favourite)}
            >
              {game.favourite ? '\u2605' : '\u2606'}
            </button>
          </div>
        </div>
        <div style={{ flex: 1, minWidth: 280 }}>
          <h1>{game.name}</h1>
          <p className="sub">
            Source: {game.store}
            {game.hidden && ' - hidden from the library'}
          </p>
          <div className="row" style={{ flexWrap: 'wrap' }}>
            <button className="btn primary" onClick={() => void onPlay()}>
              Play
            </button>
            <button className="btn" onClick={() => void toggleFavourite(game.id, !game.favourite)}>
              {game.favourite ? '\u2605 Favourite' : '\u2606 Favourite'}
            </button>
            <button className="btn" onClick={() => void toggleHidden(game.id, !game.hidden)}>
              {game.hidden ? 'Unhide game' : 'Hide game'}
            </button>
          </div>

          <div className="panel pad" style={{ marginTop: 18 }}>
            <div className="field">
              <label>Play time</label>
              <span>{formatDuration(game.play_seconds)}</span>
            </div>
            <div className="field">
              <label>Last played</label>
              <span>{formatDate(game.last_played)}</span>
            </div>
            <div className="field">
              <label>App ID</label>
              <span>
                <code>{game.app_id}</code>
              </span>
            </div>
            <div className="field">
              <label>Install folder</label>
              <span style={{ maxWidth: '60%', overflowWrap: 'anywhere', textAlign: 'right' }}>
                {game.install_dir || 'Not reported by the source'}
              </span>
            </div>
            <div className="field">
              <label>Launch command</label>
              <span style={{ maxWidth: '60%', overflowWrap: 'anywhere', textAlign: 'right' }}>
                <code>{game.launch_cmd}</code>
              </span>
            </div>
          </div>
          <p className="note" style={{ marginTop: 12 }}>
            HowLongToBeat, SteamDB stats and real achievements come in Phase 2. Proton, overlay and controller
            profile come in Phase 3.
          </p>
        </div>
      </div>
    </div>
  );
}
