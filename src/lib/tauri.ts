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

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

function mockGames(): Game[] {
  return [
    { id: 'steam:730', name: 'Counter-Strike 2', store: 'steam', app_id: '730', install_dir: '', launch_cmd: '', cover_url: null, play_seconds: 0, last_played: null, hidden: false, favourite: false },
    { id: 'steam:440', name: 'Team Fortress 2', store: 'steam', app_id: '440', install_dir: '', launch_cmd: '', cover_url: null, play_seconds: 0, last_played: null, hidden: false, favourite: false },
  ];
}

let mockSettings: Settings = { theme: 'mono', accent: '#ffffff', blur: true, density: 'comfortable', onboarded: false };

const mock = {
  scan_games: async () => mockGames(),
  list_games: async () => mockGames(),
  launch_game: async () => undefined,
  set_hidden: async () => undefined,
  set_favourite: async () => undefined,
  get_settings: async () => mockSettings,
  save_settings: async (_: { settings: Settings }) => undefined,
  get_recap: async ({ period }: { period: string }): Promise<Recap> => ({
    period, label: '', available: false, total_seconds: 0, prev_total_seconds: 0, games_played: 0, days_played: 0, top: [],
  }),
  get_game_meta: async (): Promise<Record<string, GameMeta>> => ({}),
  refresh_library_data: async (): Promise<RefreshReport> => ({
    checked: 0, hltb_found: 0, stats_found: 0, covers_found: 0, achievements_synced: 0, errors: [],
  }),
  refresh_game_data: async (): Promise<RefreshReport> => ({
    checked: 0, hltb_found: 0, stats_found: 0, covers_found: 0, achievements_synced: 0, errors: [],
  }),
  get_achievements: async ({ id }: { id: string }): Promise<AchievementsView> => ({
    game_id: id, supported: false, has_key: false, steam_id: null, sync: null, achievements: [],
  }),
  get_achievements_summary: async (): Promise<AchievementSummaryView> => ({
    has_key: false, steam_id: null, total_unlocked: 0, total_available: 0, games: [],
  }),
  get_data_status: async (): Promise<DataStatus> => ({
    steam_id: '', steam_id_detected: null, has_steam_key: false, has_steamgriddb_key: false, igdb_client_id: '', has_igdb_secret: false,
  }),
  save_data_keys: async (): Promise<DataStatus> => mock.get_data_status(),
  clear_data_keys: async (): Promise<DataStatus> => mock.get_data_status(),
};

const MOCK = '__MOSS_MOCK__';

export async function call<T>(cmd: keyof typeof mock, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri || localStorage.getItem(MOCK) === '1') {
    if (cmd === 'save_settings' && args) mockSettings = (args as { settings: Settings }).settings;
    return (mock[cmd] as (a?: unknown) => Promise<unknown>)(args) as Promise<T>;
  }
  return invoke<T>(cmd, args);
}

export const api = {
  scanGames: () => call<Game[]>('scan_games'),
  listGames: () => call<Game[]>('list_games'),
  launchGame: (id: string) => call<void>('launch_game', { id }),
  setHidden: (id: string, hidden: boolean) => call<void>('set_hidden', { id, hidden }),
  setFavourite: (id: string, favourite: boolean) => call<void>('set_favourite', { id, favourite }),
  getSettings: () => call<Settings>('get_settings'),
  saveSettings: (settings: Settings) => call<void>('save_settings', { settings }),
  getRecap: (period: string) => call<Recap>('get_recap', { period }),
  getGameMeta: () => call<Record<string, GameMeta>>('get_game_meta'),
  refreshLibraryData: (force: boolean) => call<RefreshReport>('refresh_library_data', { force }),
  refreshGameData: (id: string, force: boolean) => call<RefreshReport>('refresh_game_data', { id, force }),
  getAchievements: (id: string) => call<AchievementsView>('get_achievements', { id }),
  getAchievementsSummary: () => call<AchievementSummaryView>('get_achievements_summary'),
  getDataStatus: () => call<DataStatus>('get_data_status'),
  saveDataKeys: (input: KeysInput) => call<DataStatus>('save_data_keys', { input }),
  clearDataKeys: () => call<DataStatus>('clear_data_keys'),
};
