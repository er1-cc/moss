import { invoke } from '@tauri-apps/api/core';
import type { Game, Recap, Settings } from '../types';

export const inTauri =
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

const defaultSettings: Settings = {
  theme: 'mono',
  accent: '#ffffff',
  blur: true,
  density: 'comfortable',
  onboarded: false,
};

export async function scanGames(): Promise<Game[]> {
  if (!inTauri) return [];
  return invoke<Game[]>('scan_games');
}

export async function listGames(): Promise<Game[]> {
  if (!inTauri) return [];
  return invoke<Game[]>('list_games');
}

export async function launchGame(id: string): Promise<void> {
  if (!inTauri) throw new Error('Launch works only in the Moss app window.');
  return invoke('launch_game', { id });
}

export async function setHidden(id: string, hidden: boolean): Promise<void> {
  if (!inTauri) return;
  return invoke('set_hidden', { id, hidden });
}

export async function setFavourite(id: string, favourite: boolean): Promise<void> {
  if (!inTauri) return;
  return invoke('set_favourite', { id, favourite });
}

export async function getSettings(): Promise<Settings> {
  if (!inTauri) return defaultSettings;
  return invoke<Settings>('get_settings');
}

export async function saveSettings(settings: Settings): Promise<void> {
  if (!inTauri) return;
  return invoke('save_settings', { settings });
}

export async function getRecap(period: 'month' | 'year'): Promise<Recap> {
  if (!inTauri) {
    return {
      period,
      label: '',
      available: false,
      total_seconds: 0,
      prev_total_seconds: 0,
      games_played: 0,
      days_played: 0,
      top: [],
    };
  }
  return invoke<Recap>('get_recap', { period });
}
