import { create } from 'zustand';
import { api } from '../lib/tauri';
import type { Game, GameMeta, RefreshReport } from '../types';

interface LibraryState {
  games: Game[];
  loaded: boolean;
  scanning: boolean;
  loading: boolean;
  error: string | null;
  meta: Record<string, GameMeta>;
  syncing: boolean;
  syncErrors: string[];
  lastSync: RefreshReport | null;
  load: () => Promise<void>;
  scan: () => Promise<void>;
  launch: (id: string) => Promise<void>;
  toggleHidden: (id: string, hidden: boolean) => Promise<void>;
  toggleFavourite: (id: string, favourite: boolean) => Promise<void>;
  loadMeta: () => Promise<void>;
  refreshData: (force: boolean) => Promise<RefreshReport | null>;
  refreshOne: (id: string, force: boolean) => Promise<RefreshReport | null>;
}

export const useLibrary = create<LibraryState>((set, get) => ({
  games: [],
  loaded: false,
  scanning: false,
  loading: false,
  error: null,
  meta: {},
  syncing: false,
  syncErrors: [],
  lastSync: null,

  load: async () => {
    set({ loading: true, error: null });
    try {
      const games = await api.listGames();
      set({ games, loaded: true });
      void get().loadMeta();
    } catch (e) {
      set({ error: String(e) });
    } finally {
      set({ loading: false });
    }
  },

  scan: async () => {
    set({ scanning: true, error: null });
    try {
      const games = await api.scanGames();
      set({ games, loaded: true });
      void get().loadMeta();
      void get().refreshData(false);
    } catch (e) {
      set({ error: String(e) });
    } finally {
      set({ scanning: false });
    }
  },

  launch: async (id) => {
    try {
      await api.launchGame(id);
    } catch (e) {
      set({ error: String(e) });
    }
  },

  toggleHidden: async (id, hidden) => {
    try {
      await api.setHidden(id, hidden);
      set({ games: get().games.map((g) => (g.id === id ? { ...g, hidden } : g)) });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  toggleFavourite: async (id, favourite) => {
    try {
      await api.setFavourite(id, favourite);
      set({ games: get().games.map((g) => (g.id === id ? { ...g, favourite } : g)) });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  loadMeta: async () => {
    try {
      const meta = await api.getGameMeta();
      set({ meta });
    } catch {
      // Metadata is optional; the library still works without it.
    }
  },

  refreshData: async (force) => {
    if (get().syncing) return null;
    set({ syncing: true });
    try {
      const report = await api.refreshLibraryData(force);
      set({ lastSync: report, syncErrors: report.errors });
      const [games, meta] = await Promise.all([api.listGames(), api.getGameMeta()]);
      set({ games, meta });
      return report;
    } catch (e) {
      set({ syncErrors: [String(e)] });
      return null;
    } finally {
      set({ syncing: false });
    }
  },

  refreshOne: async (id, force) => {
    try {
      const report = await api.refreshGameData(id, force);
      set({ syncErrors: report.errors });
      const [games, meta] = await Promise.all([api.listGames(), api.getGameMeta()]);
      set({ games, meta });
      return report;
    } catch (e) {
      set({ syncErrors: [String(e)] });
      return null;
    }
  },
}));
