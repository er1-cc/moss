import { useEffect, useState } from 'react';
import { useT } from '../lib/i18n';
import { getStoreTools, installStoreGame, refreshStoreLibraries, searchStoreGames } from '../lib/tauri';
import { useLibrary } from '../stores/library';
import { formatDuration } from '../lib/format';
import { useSpatialNav } from '../lib/nav';
import type { StoreLibraryInfo, StoreSearchResult, StoreToolsStatus } from '../types';

type InstallStore = 'epic' | 'gog' | 'amazon';

function isInstallStore(store: string): store is InstallStore {
  return store === 'epic' || store === 'gog' || store === 'amazon';
}

function storeLabel(store: InstallStore): string {
  if (store === 'epic') return 'epic';
  if (store === 'gog') return 'gog';
  return 'amazon';
}

function storeName(store: string): string {
  if (store === 'epic') return 'Epic Games';
  if (store === 'gog') return 'GOG';
  if (store === 'amazon') return 'Amazon Games';
  return store;
}

// All stores where you own the game. The cheapest store comes first.
function installStores(r: StoreSearchResult): { store: InstallStore; id: string }[] {
  const matches = (r.store_matches ?? []).filter((m) => isInstallStore(m.store));
  const label = (r.lowest_price_store ?? '').toLowerCase();
  const sorted = [...matches].sort((a, b) => {
    const aHit = label.includes(storeLabel(a.store as InstallStore)) ? 0 : 1;
    const bHit = label.includes(storeLabel(b.store as InstallStore)) ? 0 : 1;
    return aHit - bHit;
  });
  return sorted.map((m) => ({ store: m.store as InstallStore, id: m.id }));
}

function priceText(r: StoreSearchResult): string {
  if (!r.lowest_price) return '-';
  return `$${r.lowest_price}`;
}

function ratingText(r: StoreSearchResult): string {
  if (r.review_text && r.rating != null) {
    return `${r.review_text} (${Math.round(r.rating)}%)`;
  }
  if (r.rating != null) return `${Math.round(r.rating)}%`;
  return '-';
}

export default function StoreSearch() {
  const t = useT();
  useSpatialNav();
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<StoreSearchResult[]>([]);
  const [searched, setSearched] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [tools, setTools] = useState<StoreToolsStatus | null>(null);
  const [installing, setInstalling] = useState<string | null>(null);
  const [installError, setInstallError] = useState<string | null>(null);
  const [installMessage, setInstallMessage] = useState<string | null>(null);
  const [chosen, setChosen] = useState<Record<string, InstallStore>>({});
  const [libraryInfo, setLibraryInfo] = useState<StoreLibraryInfo | null>(null);
  const [refreshingLib, setRefreshingLib] = useState(false);
  const [libraryError, setLibraryError] = useState<string | null>(null);
  const refreshLibrary = useLibrary((s) => s.refresh);

  useEffect(() => {
    let cancelled = false;
    void getStoreTools()
      .then((status) => {
        if (!cancelled) setTools(status);
      })
      .catch(() => {
        if (!cancelled) setTools(null);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  async function onInstall(r: StoreSearchResult, store: InstallStore, storeId: string) {
    if (installing) return;
    setInstalling(r.id);
    setInstallError(null);
    setInstallMessage(null);
    try {
      await installStoreGame(store, r.title, storeId);
      setResults((prev) => prev.map((item) => (item.id === r.id ? { ...item, owned: true } : item)));
      setInstallMessage(t('search.installed'));
      void refreshLibrary();
    } catch (err) {
      setInstallError(String(err));
    }
    setInstalling(null);
  }

  async function runSearch(q: string) {
    if (q.length < 2 || busy) return;
    setBusy(true);
    setError(null);
    try {
      const items = await searchStoreGames(q);
      setResults(items);
      setChosen({});
      setSearched(true);
    } catch (err) {
      setError(String(err));
      setResults([]);
      setSearched(true);
    }
    setBusy(false);
  }

  async function onSearch(e?: React.FormEvent) {
    e?.preventDefault();
    await runSearch(query.trim());
  }

  async function onRefreshLibraries() {
    if (refreshingLib) return;
    setRefreshingLib(true);
    setLibraryError(null);
    try {
      const info = await refreshStoreLibraries();
      setLibraryInfo(info);
      const q = query.trim();
      if (searched && q.length >= 2) {
        await runSearch(q);
      }
    } catch (err) {
      setLibraryError(String(err));
    }
    setRefreshingLib(false);
  }

  return (
    <div>
      <h1>{t('search.title')}</h1>
      <p className="sub">{t('search.sub')}</p>

      <form className="panel pad" style={{ marginBottom: 16, display: 'flex', gap: 10, flexWrap: 'wrap' }} onSubmit={(e) => void onSearch(e)}>
        <input
          className="inp"
          style={{ flex: 1, minWidth: 240 }}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t('search.placeholder')}
          aria-label={t('search.placeholder')}
        />
        <button className="btn primary" type="submit" disabled={busy || query.trim().length < 2}>
          {busy ? t('search.searching') : t('search.button')}
        </button>
        <button
          className="btn"
          type="button"
          disabled={refreshingLib}
          onClick={() => void onRefreshLibraries()}
          title={t('Read your Epic, GOG and Amazon libraries from Heroic again.')}
        >
          {refreshingLib ? t('Refreshing store libraries...') : t('Refresh store libraries')}
        </button>
      </form>

      {libraryInfo && (
        <p className="note" style={{ marginTop: 0 }}>
          {t('Store libraries')}: Epic {libraryInfo.epic}, GOG {libraryInfo.gog}, Amazon {libraryInfo.amazon}
        </p>
      )}
      {libraryInfo && libraryInfo.errors.length > 0 && (
        <p className="error" style={{ marginTop: 0 }}>{libraryInfo.errors.join('; ')}</p>
      )}
      {libraryError && <p className="error">{libraryError}</p>}
      {error && <p className="error">{error}</p>}
      {installMessage && <p className="note">{installMessage}</p>}
      {installError && <p className="error">{installError}</p>}
      {busy && <div className="panel pad note">{t('search.searching')}</div>}
      {!busy && searched && results.length === 0 && !error && (
        <div className="panel pad note">{t('search.noResults')}</div>
      )}

      <div className="list">
        {results.map((r) => {
          const matches = installStores(r);
          const chosenStore = chosen[r.id] && matches.some((m) => m.store === chosen[r.id]) ? chosen[r.id] : matches[0]?.store;
          const pick = matches.find((m) => m.store === chosenStore) ?? null;
          const store = pick?.store ?? null;
          const toolReady = store ? (tools ? tools[store] : true) : false;
          const ownedLabel = matches.length > 0
            ? `${t('Owned on')} ${matches.map((m) => storeName(m.store)).join(', ')}`
            : t('search.notOwned');
          return (
          <div className="item" key={r.id} style={{ alignItems: 'flex-start' }}>
            <div style={{ display: 'flex', gap: 12, minWidth: 0, flex: 1 }}>
              <div className="store-img">
                <span>{r.title.slice(0, 2).toUpperCase()}</span>
                {r.image_url && (
                  <img
                    src={r.image_url}
                    alt=""
                    loading="lazy"
                    onError={(e) => {
                      e.currentTarget.style.display = 'none';
                    }}
                  />
                )}
              </div>
              <div style={{ minWidth: 0, flex: 1 }}>
                <b>{r.title}</b>
                {r.summary && (
                  <p className="note" style={{ margin: '6px 0', display: '-webkit-box', WebkitLineClamp: 3, WebkitBoxOrient: 'vertical', overflow: 'hidden' }}>
                    {r.summary}
                  </p>
                )}
                <div className="chips" style={{ margin: '8px 0' }}>
                  {r.platforms.map((p) => (
                    <span className="chip" key={p}>{p}</span>
                  ))}
                </div>
                <small>
                  {t('search.source')}: {r.source}
                  {r.release_date ? ` - ${t('search.release')}: ${r.release_date}` : ''}
                </small>
                <div style={{ marginTop: 8, display: 'grid', gap: 4, fontSize: 12 }}>
                  <span>{t('search.reviews')}: {ratingText(r)}{r.review_count != null ? ` (${r.review_count.toLocaleString()})` : ''}</span>
                  <span>{t('search.lowestPrice')}: {priceText(r)}{r.lowest_price_store ? ` - ${r.lowest_price_store}` : ''}</span>
                  <span>{t('search.timeToBeat')}: {r.hltb_main_seconds ? formatDuration(r.hltb_main_seconds) : '-'}</span>
                </div>
              </div>
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 8, alignItems: 'flex-end', flex: '0 0 auto' }}>
              <span className={'chip' + (r.owned || matches.length > 0 ? ' on' : '')}>
                {r.owned ? t('search.owned') : ownedLabel}
              </span>
              {matches.length > 1 && !r.owned && (
                <select
                  className="sortsel"
                  value={chosenStore}
                  aria-label={t('Install from')}
                  onChange={(e) => setChosen((prev) => ({ ...prev, [r.id]: e.target.value as InstallStore }))}
                >
                  {matches.map((m) => (
                    <option key={m.store} value={m.store}>
                      {t('Install from')}: {storeName(m.store)}
                    </option>
                  ))}
                </select>
              )}
              {pick && store && !r.owned && toolReady && (
                <button
                  className="btn small primary"
                  type="button"
                  disabled={installing !== null}
                  onClick={() => void onInstall(r, store, pick.id)}
                >
                  {installing === r.id ? t('search.installing') : t('search.install')}
                </button>
              )}
              {store && !r.owned && !toolReady && (
                <small className="note">{t('search.installNeedsTool')}</small>
              )}
              {r.deal_url && (
                <a className="btn small" href={r.deal_url} target="_blank" rel="noreferrer">
                  {t('search.deal')}
                </a>
              )}
              {r.store_url && (
                <a className="btn small" href={r.store_url} target="_blank" rel="noreferrer">
                  {t('search.storePage')}
                </a>
              )}
              {r.hltb_url && (
                <a className="btn small" href={r.hltb_url} target="_blank" rel="noreferrer">
                  {t('search.hltb')}
                </a>
              )}
            </div>
          </div>
          );
        })}
      </div>
    </div>
  );
}
