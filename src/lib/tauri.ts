import { invoke } from '@tauri-apps/api/core';
import type {
  AchievementsView,
  AchievementSummaryView,
  DataStatus,
  Game,
  GameMeta,
  KeysInput,
  Recap,
  RefreshReport,
  Settings,
} from '../types';

export const inTauri =
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

const defaultSettings: Settings = {
  theme: 'mono',
  accent: '#ffffff',
  blur: true,
  density: 'comfortable',
  onboarded: false,
};

const emptyReport: RefreshReport = {
  checked: 0,
  hltb_found: 0,
  stats_found: 0,
  covers_found: 0,
  achievements_synced: 0,
  errors: [],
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

export async function getGameMeta(): Promise<Record<string, GameMeta>> {
  if (!inTauri) return {};
  return invoke<Record<string, GameMeta>>('get_game_meta');
}

export async function refreshLibraryData(force: boolean): Promise<RefreshReport> {
  if (!inTauri) return emptyReport;
  return invoke<RefreshReport>('refresh_library_data', { force });
}

export async function refreshGameData(id: string, force: boolean): Promise<RefreshReport> {
  if (!inTauri) return emptyReport;
  return invoke<RefreshReport>('refresh_game_data', { id, force });
}

export async function getAchievements(id: string): Promise<AchievementsView> {
  if (!inTauri) {
    return {
      game_id: id,
      supported: false,
      has_key: false,
      steam_id: null,
      sync: null,
      achievements: [],
    };
  }
  return invoke<AchievementsView>('get_achievements', { id });
}

export async function getAchievementsSummary(): Promise<AchievementSummaryView> {
  if (!inTauri) {
    return { has_key: false, steam_id: null, total_unlocked: 0, total_available: 0, games: [] };
  }
  return invoke<AchievementSummaryView>('get_achievements_summary');
}

export async function getDataStatus(): Promise<DataStatus> {
  if (!inTauri) {
    return {
      steam_id: '',
      steam_id_detected: null,
      has_steam_key: false,
      has_steamgriddb_key: false,
      igdb_client_id: '',
      has_igdb_secret: false,
    };
  }
  return invoke<DataStatus>('get_data_status');
}

export async function saveDataKeys(input: KeysInput): Promise<DataStatus> {
  if (!inTauri) return getDataStatus();
  return invoke<DataStatus>('save_data_keys', { input });
}

export async function clearDataKeys(): Promise<DataStatus> {
  if (!inTauri) return getDataStatus();
  return invoke<DataStatus>('clear_data_keys');
}
