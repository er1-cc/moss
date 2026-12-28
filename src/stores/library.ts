import { create } from 'zustand';
import type { Game, GameMeta, RefreshReport } from '../types';
import {
  getGameMeta,
  launchGame,
  listGames,
  refreshGameData,
  refreshLibraryData,
  scanGames,
  setFavourite,
  setHidden,
} from '../lib/tauri';

interface LibraryStore {
  games: Game[];
  meta: Record<string, GameMeta>;
  loading: boolean;
  scanning: boolean;
  syncing: boolean;
  error: string | null;
  syncErrors: string[];
  lastSync: RefreshReport | null;
  query: string;
  setQuery: (q: string) => void;
  refresh: () => Promise<void>;
  scan: () => Promise<Game[]>;
  play: (id: string) => Promise<string | null>;
  toggleHidden: (id: string, hidden: boolean) => Promise<void>;
  toggleFavourite: (id: string, favourite: boolean) => Promise<void>;
  refreshData: (force: boolean) => Promise<RefreshReport | null>;
  refreshOne: (id: string, force: boolean) => Promise<RefreshReport | null>;
}

async function loadAll() {
  const [games, meta] = await Promise.all([listGames(), getGameMeta()]);
  return { games, meta };
}

export const useLibrary = create<LibraryStore>((set, get) => ({
  games: [],
  meta: {},
  loading: false,
  scanning: false,
  syncing: false,
  error: null,
  syncErrors: [],
  lastSync: null,
  query: '',
  setQuery: (query) => set({ query }),
  refresh: async () => {
    set({ loading: true, error: null });
    try {
      const { games, meta } = await loadAll();
      set({ games, meta, loading: false });
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },
  scan: async () => {
    set({ scanning: true, error: null });
    try {
      const games = await scanGames();
      set({ games, scanning: false });
      void get().refreshData(false);
      return games;
    } catch (e) {
      set({ scanning: false, error: String(e) });
      return [];
    }
  },
  play: async (id) => {
    try {
      await launchGame(id);
      return null;
    } catch (e) {
      const msg = String(e);
      set({ error: msg });
      return msg;
    }
  },
  toggleHidden: async (id, hidden) => {
    try {
      await setHidden(id, hidden);
      set((s) => ({ games: s.games.map((g) => (g.id === id ? { ...g, hidden } : g)) }));
    } catch (e) {
      set({ error: String(e) });
    }
  },
  toggleFavourite: async (id, favourite) => {
    try {
      await setFavourite(id, favourite);
      set((s) => ({ games: s.games.map((g) => (g.id === id ? { ...g, favourite } : g)) }));
    } catch (e) {
      set({ error: String(e) });
    }
  },
  refreshData: async (force) => {
    if (get().syncing) return null;
    set({ syncing: true, syncErrors: [] });
    try {
      const report = await refreshLibraryData(force);
      const { games, meta } = await loadAll();
      set({
        games,
        meta,
        syncing: false,
        lastSync: report,
        syncErrors: report.errors.slice(0, 8),
      });
      return report;
    } catch (e) {
      set({ syncing: false, syncErrors: [String(e)] });
      return null;
    }
  },
  refreshOne: async (id, force) => {
    set({ syncing: true });
    try {
      const report = await refreshGameData(id, force);
      const { games, meta } = await loadAll();
      set({
        games,
        meta,
        syncing: false,
        lastSync: report,
        syncErrors: report.errors.slice(0, 8),
      });
      return report;
    } catch (e) {
      set({ syncing: false, syncErrors: [String(e)] });
      return null;
    }
  },
}));
