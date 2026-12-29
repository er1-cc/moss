import { useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useT } from '../lib/i18n';
import { useLibrary } from '../stores/library';
import {
  createCollection,
  exportCollectionJson,
  getCollections,
  getGameTags,
  importCollectionJson,
  saveGameTags,
  setCollectionGame,
} from '../lib/tauri';
import { useSpatialNav } from '../lib/nav';
import type { Collection, Game, Store } from '../types';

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
  { key: 'emulator', label: 'Emulators' },
];

function initials(name: string) {
  return name.replace(/[^a-zA-Z0-9 ]/g, '').slice(0, 2).toUpperCase() || '?';
}

export default function Library() {
  const t = useT();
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
  const [collections, setCollections] = useState<Collection[]>([]);
  const [tags, setTags] = useState<Record<string, string[]>>({});
  const [collectionFilter, setCollectionFilter] = useState<string>('all');
  const [editGame, setEditGame] = useState<Game | null>(null);
  const [tagInput, setTagInput] = useState('');
  const [editCols, setEditCols] = useState<number[]>([]);
  const [newCol, setNewCol] = useState('');
  const [editError, setEditError] = useState<string | null>(null);
  const collectionFileRef = useRef<HTMLInputElement | null>(null);
  const navigate = useNavigate();
  useSpatialNav();

  async function reloadTaxonomy() {
    try {
      const [c, t] = await Promise.all([getCollections(), getGameTags()]);
      setCollections(c);
      setTags(t);
    } catch {
      // Collections are optional; the library still works without them.
    }
  }

  useEffect(() => {
    void reloadTaxonomy();
  }, []);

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

  const activeCollection =
    collectionFilter === 'all' ? null : collections.find((c) => String(c.id) === collectionFilter) ?? null;

  const list = games
    .filter((g) => {
      const q = query.trim().toLowerCase();
      const match =
        !q ||
        g.name.toLowerCase().includes(q) ||
        g.store.toLowerCase().includes(q) ||
        (tags[g.id] ?? []).some((t) => t.toLowerCase().includes(q));
      if (!match) return false;
      if (activeCollection && !activeCollection.game_ids.includes(g.id)) return false;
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

  async function onExportCollection() {
    if (!activeCollection) return;
    setMsg(null);
    try {
      const json = await exportCollectionJson(activeCollection.id);
      const blob = new Blob([json], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `moss-collection-${activeCollection.name.replace(/[^a-zA-Z0-9_-]+/g, '-').toLowerCase() || 'collection'}.json`;
      a.click();
      URL.revokeObjectURL(url);
      setMsg(`Exported collection '${activeCollection.name}' (${activeCollection.game_ids.length} games).`);
    } catch (e) {
      setMsg(String(e));
    }
  }

  async function onImportCollectionFile(file: File) {
    setMsg(null);
    try {
      const text = await file.text();
      const res = await importCollectionJson(text);
      await reloadTaxonomy();
      setMsg(res);
    } catch (e) {
      setMsg(String(e));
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
          <h1>{t('lib.title')}</h1>
          <p className="sub">
            {visibleCount} {t(visibleCount === 1 ? 'game' : 'games')} {t('from Steam, Lutris, Heroic and desktop entries')}
            {hiddenCount > 0 && ` - ${hiddenCount} ${t('hidden')}`}
            {syncing && ` - ${t('lib.updating')}`}
          </p>
        </div>
        <div className="row">
          {collections.length > 0 && (
            <select
              className="sortsel"
              value={collectionFilter}
              onChange={(e) => setCollectionFilter(e.target.value)}
              aria-label="Filter by collection"
            >
              <option value="all">{t('lib.collectionAll')}</option>
              {collections.map((c) => (
                <option key={c.id} value={String(c.id)}>
                  {c.name} ({c.game_ids.length})
                </option>
              ))}
            </select>
          )}
          <select className="sortsel" value={sort} onChange={(e) => setSort(e.target.value as SortKey)} aria-label="Sort games">
            <option value="name">{t('lib.sortName')}</option>
            <option value="playtime">{t('lib.sortPlay')}</option>
            <option value="lastplayed">{t('lib.sortLast')}</option>
            <option value="hltb">{t('lib.sortHltb')}</option>
            <option value="store">{t('lib.sortStore')}</option>
          </select>
          <button
            className="btn"
            disabled={!activeCollection}
            title={t(activeCollection ? 'Save this collection as a shareable JSON file' : 'Pick a collection in the list first')}
            onClick={() => void onExportCollection()}
          >
            {t('lib.exportCollection')}
          </button>
          <button className="btn" onClick={() => collectionFileRef.current?.click()}>
            {t('lib.importCollection')}
          </button>
          <input
            ref={collectionFileRef}
            type="file"
            accept="application/json,.json"
            hidden
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) void onImportCollectionFile(f);
              e.target.value = '';
            }}
          />
          <button className="btn" disabled={scanning} onClick={() => void scan()}>
            {scanning ? t('common.scanning') : t('common.rescan')}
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
            {f.key === 'hidden' ? `${t('lib.hiddenTab')}${hiddenCount > 0 ? ` (${hiddenCount})` : ''}` : f.key === 'all' ? t('lib.all') : f.key === 'favourites' ? t('lib.favourites') : f.key === 'emulator' ? t('lib.emulators') : f.label}
          </button>
        ))}
      </div>

      <p className="note nav-hint" style={{ marginTop: 0 }}>
        {t('Use arrow keys or a gamepad to move. Enter or A to select. Escape or B to go back.')}
      </p>
      {error && <p className="error">{error}</p>}
      {msg && <p className="note" style={{ marginTop: 0 }}>{msg}</p>}

      {loading && list.length === 0 ? (
        <div className="panel pad note">{t('Loading games...')}</div>
      ) : list.length === 0 ? (
        <div className="panel pad">
          <h2>
            {t(filter === 'hidden' ? 'No hidden games' : filter === 'favourites' ? 'No favourites yet' : 'No games found')}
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
              {scanning ? t('common.scanning') : t('Scan now')}
            </button>
          )}
        </div>
      ) : (
        <div className="grid">
          {list.map((g) => {
            return (
              <div
                key={g.id}
                className="card"
                role="button"
                tabIndex={0}
                title={`${g.name} - click for details`}
                aria-label={`${g.name} - open details`}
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
                    title={t(g.favourite ? 'Remove from favourites' : 'Add to favourites')}
                    aria-label={t(g.favourite ? 'Remove from favourites' : 'Add to favourites')}
                    onClick={(e) => {
                      e.stopPropagation();
                      void toggleFavourite(g.id, !g.favourite);
                    }}
                  >
                    {g.favourite ? '★' : '☆'}
                  </button>
                </div>
                <div className="card-actions">
                  <button
                    className="play"
                    onClick={(e) => {
                      e.stopPropagation();
                      void onPlay(g);
                    }}
                  >
                    {t('Play')}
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
              {t('Play')}
            </button>
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => toggleFavourite(g.id, !g.favourite))}
            >
              {t(g.favourite ? 'Remove from favourites' : 'Add to favourites')}
            </button>
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => onHide(g))}
            >
              {t(g.hidden ? 'Unhide' : 'Hide')}
            </button>
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => refreshData(false))}
            >
              {t('Refresh data')}
            </button>
            <button
              className="ctx-item"
              role="menuitem"
              onClick={() => {
                setMenu(null);
                setEditGame(g);
                setTagInput((tags[g.id] ?? []).join(', '));
                setEditCols(collections.filter((c) => c.game_ids.includes(g.id)).map((c) => c.id));
                setNewCol('');
                setEditError(null);
              }}
            >
              {t('Edit tags and collections...')}
            </button>
            <div className="ctx-sep" />
            <button
              className="ctx-item"
              role="menuitem"
              onClick={run(() => navigate(`/game/${encodeURIComponent(g.id)}`))}
            >
              {t('Open details')}
            </button>
          </div>
        );
      })()}

      {editGame && (
        <div
          className="modal-back"
          onClick={() => setEditGame(null)}
          role="presentation"
        >
          <div className="modal" onClick={(e) => e.stopPropagation()} role="dialog" aria-label="Edit tags and collections">
            <h2 style={{ marginBottom: 4 }}>{editGame.name}</h2>
            <p className="note" style={{ marginTop: 0 }}>{t('Tags and collections for this game.')}</p>
            {editError && <p className="error">{editError}</p>}
            <div className="field">
              <div>
                <label>{t('Tags')}</label>
                <div className="hint">Separate tags with commas. Tags also work in library search.</div>
              </div>
              <input
                className="inp"
                value={tagInput}
                placeholder="favourite, co-op, short"
                onChange={(e) => setTagInput(e.target.value)}
                aria-label="Game tags"
              />
            </div>
            <div style={{ marginTop: 12 }}>
              <label style={{ fontSize: 13 }}>{t('Collections')}</label>
              {collections.length === 0 && <p className="note" style={{ margin: '6px 0' }}>{t('No collections yet.')}</p>}
              <div className="chips" style={{ marginTop: 8 }}>
                {collections.map((c) => {
                  const on = editCols.includes(c.id);
                  return (
                    <button
                      key={c.id}
                      className={'chip' + (on ? ' on' : '')}
                      onClick={() =>
                        setEditCols((prev) => (on ? prev.filter((id) => id !== c.id) : [...prev, c.id]))
                      }
                    >
                      {on ? '✓ ' : ''}{c.name}
                    </button>
                  );
                })}
              </div>
              <div className="row" style={{ marginTop: 8, flexWrap: 'wrap' }}>
                <input
                  className="inp"
                  value={newCol}
                  placeholder="New collection name"
                  onChange={(e) => setNewCol(e.target.value)}
                  aria-label="New collection name"
                />
                <button
                  className="btn"
                  disabled={!newCol.trim()}
                  onClick={() => {
                    void (async () => {
                      try {
                        setEditError(null);
                        const c = await createCollection(newCol.trim());
                        setCollections((prev) =>
                          [...prev.filter((x) => x.id !== c.id), c].sort((a, b) => a.name.localeCompare(b.name)),
                        );
                        setEditCols((prev) => (prev.includes(c.id) ? prev : [...prev, c.id]));
                        setNewCol('');
                      } catch (e) {
                        setEditError(String(e));
                      }
                    })();
                  }}
                >
                  {t('Create')}
                </button>
              </div>
            </div>
            <div className="row" style={{ marginTop: 18, justifyContent: 'flex-end' }}>
              <button className="btn" onClick={() => setEditGame(null)}>{t('common.cancel')}</button>
              <button
                className="btn primary"
                onClick={() => {
                  if (!editGame) return;
                  const g = editGame;
                  const tagList = tagInput.split(',').map((t) => t.trim()).filter(Boolean);
                  void (async () => {
                    try {
                      setEditError(null);
                      await saveGameTags(g.id, tagList);
                      for (const c of collections) {
                        const on = editCols.includes(c.id);
                        const was = c.game_ids.includes(g.id);
                        if (on !== was) await setCollectionGame(c.id, g.id, on);
                      }
                      await reloadTaxonomy();
                      setEditGame(null);
                    } catch (e) {
                      setEditError(String(e));
                    }
                  })();
                }}
              >
                {t('common.save')}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
