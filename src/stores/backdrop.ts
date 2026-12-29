import { create } from 'zustand';

interface BackdropStore {
  cover: string | null;
  setCover: (cover: string | null) => void;
}

export const useBackdrop = create<BackdropStore>((set) => ({
  cover: null,
  setCover: (cover) => set({ cover }),
}));
