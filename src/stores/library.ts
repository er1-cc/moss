import { create } from 'zustand';
import type { Game } from '../types';
import { launchGame, listGames, scanGames, setFavourite, setHidden } from '../lib/tauri';

interface LibraryStore {
  games: Game[];
  loading: boolean;
  scanning: boolean;
  error: string | null;
  query: string;
  setQuery: (q: string) => void;
  refresh: () => Promise<void>;
  scan: () => Promise<Game[]>;
  play: (id: string) => Promise<string | null>;
  toggleHidden: (id: string, hidden: boolean) => Promise<void>;
  toggleFavourite: (id: string, favourite: boolean) => Promise<void>;
}

export const useLibrary = create<LibraryStore>((set) => ({
  games: [],
  loading: false,
  scanning: false,
  error: null,
  query: '',
  setQuery: (query) => set({ query }),
  refresh: async () => {
    set({ loading: true, error: null });
    try {
      const games = await listGames();
      set({ games, loading: false });
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },
  scan: async () => {
    set({ scanning: true, error: null });
    try {
      const games = await scanGames();
      set({ games, scanning: false });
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
}));
