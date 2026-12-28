import { create } from 'zustand';
import type { Settings } from '../types';
import { getCustomTheme, getSettings, saveSettings } from '../lib/tauri';
import { hexInk } from '../lib/format';

export const defaultSettings: Settings = {
  theme: 'mono',
  accent: '#ffffff',
  blur: true,
  density: 'comfortable',
  onboarded: false,
  language: 'en',
};

const customVars = ['--bg', '--bg-glow', '--panel', '--panel-strong', '--line', '--text', '--muted'];

export async function applyTheme(s: Settings) {
  const root = document.documentElement;
  const custom = s.theme.startsWith('custom:');
  root.dataset.theme = custom ? 'mono' : s.theme;
  root.dataset.density = s.density;
  if (custom) {
    try {
      const v = await getCustomTheme(s.theme);
      root.style.setProperty('--bg', v.bg);
      root.style.setProperty('--bg-glow', v.bg_glow);
      root.style.setProperty('--panel', v.panel);
      root.style.setProperty('--panel-strong', v.panel_strong);
      root.style.setProperty('--line', v.line);
      root.style.setProperty('--text', v.text);
      root.style.setProperty('--muted', v.muted);
      root.dataset.theme = 'custom';
      root.dataset.custom = '1';
    } catch {
      root.dataset.theme = 'mono';
      delete root.dataset.custom;
      customVars.forEach((p) => root.style.removeProperty(p));
    }
  } else {
    delete root.dataset.custom;
    customVars.forEach((p) => root.style.removeProperty(p));
  }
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
    await applyTheme(s);
    set({ settings: s, loaded: true });
  },
  update: async (patch) => {
    const next = { ...get().settings, ...patch };
    await applyTheme(next);
    set({ settings: next });
    try {
      await saveSettings(next);
    } catch {
      // Keep the UI change even if the save fails.
    }
  },
}));
