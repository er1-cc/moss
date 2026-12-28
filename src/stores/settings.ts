import { create } from 'zustand';
import type { Settings } from '../types';
import { getSettings, saveSettings } from '../lib/tauri';
import { hexInk } from '../lib/format';

export const defaultSettings: Settings = {
  theme: 'mono',
  accent: '#ffffff',
  blur: true,
  density: 'comfortable',
  onboarded: false,
};

export function applyTheme(s: Settings) {
  const root = document.documentElement;
  root.dataset.theme = s.theme;
  root.dataset.density = s.density;
  root.style.setProperty('--accent', s.accent);
  root.style.setProperty('--accent-ink', hexInk(s.accent));
  root.style.setProperty('--blur', s.blur ? '18px' : '0px');
}

interface SettingsStore {
  settings: Settings;
  loaded: boolean;
  load: () => Promise<void>;
  update: (patch: Partial<Settings>) => Promise<void>;
}

export const useSettings = create<SettingsStore>((set, get) => ({
  settings: defaultSettings,
  loaded: false,
  load: async () => {
    let s = defaultSettings;
    try {
      s = { ...defaultSettings, ...(await getSettings()) };
    } catch {
      s = defaultSettings;
    }
    applyTheme(s);
    set({ settings: s, loaded: true });
  },
  update: async (patch) => {
    const next = { ...get().settings, ...patch };
    applyTheme(next);
    set({ settings: next });
    try {
      await saveSettings(next);
    } catch {
      // Keep the UI change even if the save fails.
    }
  },
}));
