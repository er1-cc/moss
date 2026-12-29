import { create } from 'zustand';
import type { Settings } from '../types';
import { getCustomTheme, getSettings, readBackgroundImage, saveSettings } from '../lib/tauri';
import { hexInk } from '../lib/format';

export const defaultSettings: Settings = {
  theme: 'mono',
  accent: '#ffffff',
  density: 'comfortable',
  onboarded: false,
  language: 'en',
  bg_image: '',
  bg_blur: 12,
  bg_dim: 45,
  glass_blur: 22,
  glass_opacity: 70,
  game_bg: true,
};

const customVars = ['--bg', '--bg-glow', '--panel', '--panel-strong', '--line', '--text', '--muted'];

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min;
  return Math.min(max, Math.max(min, value));
}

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
  const glassBlur = clamp(Number(s.glass_blur ?? defaultSettings.glass_blur), 0, 60);
  const glassOpacity = clamp(Number(s.glass_opacity ?? defaultSettings.glass_opacity), 10, 100);
  const bgBlur = clamp(Number(s.bg_blur ?? defaultSettings.bg_blur), 0, 60);
  const bgDim = clamp(Number(s.bg_dim ?? defaultSettings.bg_dim), 0, 95);
  root.style.setProperty('--accent', s.accent);
  root.style.setProperty('--accent-ink', hexInk(s.accent));
  root.style.setProperty('--blur', `${glassBlur}px`);
  root.style.setProperty('--glass-pct', `${glassOpacity}%`);
  root.style.setProperty('--bg-blur', `${bgBlur}px`);
  root.style.setProperty('--bg-dim', `${bgDim / 100}`);
}

async function loadBackground(path: string): Promise<string | null> {
  const root = document.documentElement;
  if (!path.trim()) {
    delete root.dataset.bg;
    return null;
  }
  try {
    const url = await readBackgroundImage(path);
    root.dataset.bg = '1';
    return url;
  } catch {
    delete root.dataset.bg;
    return null;
  }
}

interface SettingsStore {
  settings: Settings;
  loaded: boolean;
  bgUrl: string | null;
  bgError: string | null;
  load: () => Promise<void>;
  update: (patch: Partial<Settings>) => Promise<void>;
  setBackground: (path: string) => Promise<void>;
  clearBackground: () => Promise<void>;
}

export const useSettings = create<SettingsStore>((set, get) => ({
  settings: defaultSettings,
  loaded: false,
  bgUrl: null,
  bgError: null,
  load: async () => {
    let s = defaultSettings;
    try {
      s = { ...defaultSettings, ...(await getSettings()) };
    } catch {
      s = defaultSettings;
    }
    await applyTheme(s);
    const bgUrl = await loadBackground(s.bg_image);
    set({ settings: s, bgUrl, loaded: true });
  },
  setBackground: async (path: string) => {
    const trimmed = path.trim();
    if (!trimmed) {
      await get().clearBackground();
      return;
    }
    try {
      const url = await readBackgroundImage(trimmed);
      document.documentElement.dataset.bg = '1';
      set({ bgUrl: url, bgError: null });
      await get().update({ bg_image: trimmed });
    } catch (err) {
      set({ bgError: String(err) });
    }
  },
  clearBackground: async () => {
    delete document.documentElement.dataset.bg;
    set({ bgUrl: null, bgError: null });
    await get().update({ bg_image: '' });
  },
  update: async (patch) => {
    const next = { ...get().settings, ...patch };
    await applyTheme(next);
    set({ settings: next });
    if (patch.bg_image !== undefined) {
      const bgUrl = await loadBackground(next.bg_image);
      set({ bgUrl });
    }
    try {
      await saveSettings(next);
    } catch {
      // Keep the UI change even if the save fails.
    }
  },
}));
