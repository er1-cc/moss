import { invoke } from '@tauri-apps/api/core';
import type {
  AchievementsView,
  AchievementSummaryView,
  BackupInfo,
  CloudStatus,
  Collection,
  ControllerDevice,
  CoverOption,
  DataStatus,
  Game,
  GameMeta,
  GameProfile,
  ImageBrowser,
  KeysInput,
  LaunchPreview,
  ModInfo,
  OverlayConfig,
  PlayerPoint,
  PluginInfo,
  ProtonStatus,
  ProtonTool,
  Recap,
  RefreshReport,
  ScreenshotInfo,
  Settings,
  StoreLibraryInfo,
  StoreSearchResult,
  StoreToolsStatus,
  ThemeInfo,
  ThemeVars,
  UpdateInfo,
} from '../types';

export const inTauri =
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

const defaultSettings: Settings = {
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
      ra_username: '',
      has_ra_key: false,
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

const notInApp = 'This works only in the Moss app window.';

export async function getProtonStatus(): Promise<ProtonStatus> {
  if (!inTauri) {
    return { tools: [], umu: false, protontricks: false, wine: false, mangohud: false, gamemoderun: false, rclone: false, retroarch: false };
  }
  return invoke<ProtonStatus>('get_proton_status');
}

export async function installProtonGe(): Promise<ProtonTool> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<ProtonTool>('install_proton_ge');
}

export async function getGameProfile(id: string): Promise<GameProfile> {
  if (!inTauri) {
    return { game_id: id, proton_name: '', launch_options: '', gamemode: false, hdr: false, fps_limit: 0, save_paths: '', controller_layout: 'xbox', controller_deadzone: 15, controller_vibration: true, controller_remap: 'standard', controller_device: '', virtual_pad: false, mod_dir: '', proton_exe: '' };
  }
  return invoke<GameProfile>('get_game_profile', { id });
}

export async function saveGameProfile(profile: GameProfile): Promise<GameProfile> {
  if (!inTauri) return profile;
  return invoke<GameProfile>('save_game_profile', { profile });
}

export async function openPrefix(id: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('open_prefix', { id });
}

export async function runWinecfg(id: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('run_winecfg', { id });
}

export async function installDll(id: string, dllPath: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('install_dll', { id, dllPath });
}

export async function getOverlayConfig(): Promise<OverlayConfig> {
  if (!inTauri) {
    return { enabled: false, fps: true, frametime: true, cpu: true, gpu: true, temps: true, vram: true, clock: false, battery: false, position: 'top-left', scale: 1, opacity: 0.45, font: '', accent: '#ffffff' };
  }
  return invoke<OverlayConfig>('get_overlay_config');
}

export async function saveOverlayConfig(config: OverlayConfig): Promise<OverlayConfig> {
  if (!inTauri) return config;
  return invoke<OverlayConfig>('save_overlay_config', { config });
}

export async function listPlugins(): Promise<PluginInfo[]> {
  if (!inTauri) return [];
  return invoke<PluginInfo[]>('list_plugins');
}

export async function setPluginEnabled(name: string, enabled: boolean): Promise<void> {
  if (!inTauri) return;
  return invoke('set_plugin_enabled', { name, enabled });
}

export async function openPluginsFolder(): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('open_plugins_folder');
}

export async function getControllers(): Promise<ControllerDevice[]> {
  if (!inTauri) return [];
  return invoke<ControllerDevice[]>('get_controllers');
}

export async function backupSaves(id: string): Promise<BackupInfo> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<BackupInfo>('backup_saves', { id });
}

export async function listBackups(id: string): Promise<BackupInfo[]> {
  if (!inTauri) return [];
  return invoke<BackupInfo[]>('list_backups', { id });
}

export async function restoreBackup(id: string, name: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('restore_backup', { id, name });
}

export async function deleteBackup(id: string, name: string): Promise<void> {
  if (!inTauri) throw new Error(notInApp);
  return invoke('delete_backup', { id, name });
}

export async function searchCoverOptions(id: string): Promise<CoverOption[]> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<CoverOption[]>('search_cover_options', { id });
}

export async function setGameCover(id: string, url: string | null, source: string | null): Promise<void> {
  if (!inTauri) return;
  return invoke('set_game_cover', { id, url, source });
}

export async function getLaunchPreview(id: string): Promise<LaunchPreview> {
  if (!inTauri) return { command: '', env: [], actions: [] };
  return invoke<LaunchPreview>('get_launch_preview', { id });
}

export async function getCollections(): Promise<Collection[]> {
  if (!inTauri) return [];
  return invoke<Collection[]>('get_collections');
}

export async function createCollection(name: string): Promise<Collection> {
  if (!inTauri) return { id: 0, name, game_ids: [] };
  return invoke<Collection>('create_collection', { name });
}

export async function deleteCollection(id: number): Promise<void> {
  if (!inTauri) return;
  return invoke('delete_collection', { id });
}

export async function setCollectionGame(collectionId: number, gameId: string, on: boolean): Promise<void> {
  if (!inTauri) return;
  return invoke('set_collection_game', { collectionId, gameId, on });
}

export async function getGameTags(): Promise<Record<string, string[]>> {
  if (!inTauri) return {};
  return invoke<Record<string, string[]>>('get_game_tags');
}

export async function saveGameTags(gameId: string, tags: string[]): Promise<string[]> {
  if (!inTauri) return tags;
  return invoke<string[]>('save_game_tags', { gameId, tags });
}

export async function exportLibraryJson(): Promise<string> {
  if (!inTauri) return '{"version":1,"games":[]}';
  return invoke<string>('export_library_json');
}

export async function importLibraryJson(json: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('import_library_json', { json });
}

export async function getCloudStatus(): Promise<CloudStatus> {
  if (!inTauri) return { rclone: false, remotes: [] };
  return invoke<CloudStatus>('get_cloud_status');
}

export async function cloudPush(remote: string, folder: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('cloud_push', { remote, folder });
}

export async function cloudPull(remote: string, folder: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('cloud_pull', { remote, folder });
}

export async function checkForUpdate(): Promise<UpdateInfo> {
  if (!inTauri) return { current: '0.1.0', latest: '0.1.0', url: '', available: false, notes: '' };
  return invoke<UpdateInfo>('check_for_update');
}

export async function installUpdate(): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('install_update');
}

export async function runPluginAction(plugin: string, index: number): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('run_plugin_action', { plugin, index });
}

export async function getVirtualPadStatus(): Promise<boolean> {
  if (!inTauri) return false;
  return invoke<boolean>('get_virtual_pad_status');
}

export async function startVirtualPad(id: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('start_virtual_pad', { id });
}

export async function stopVirtualPad(): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('stop_virtual_pad');
}

export async function listScreenshots(id: string): Promise<ScreenshotInfo[]> {
  if (!inTauri) return [];
  return invoke<ScreenshotInfo[]>('list_screenshots', { id });
}

export async function takeScreenshot(id: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('take_screenshot', { id });
}

export async function deleteScreenshot(id: string, name: string): Promise<void> {
  if (!inTauri) return;
  return invoke('delete_screenshot', { id, name });
}

export async function listMods(id: string): Promise<ModInfo[]> {
  if (!inTauri) return [];
  return invoke<ModInfo[]>('list_mods', { id });
}

export async function importMod(id: string, sourcePath: string): Promise<ModInfo> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<ModInfo>('import_mod', { id, sourcePath });
}

export async function setModEnabled(id: string, folder: string, enabled: boolean): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('set_mod_enabled', { id, folder, enabled });
}

export async function deleteMod(id: string, folder: string): Promise<void> {
  if (!inTauri) return;
  return invoke('delete_mod', { id, folder });
}

export async function exportCollectionJson(id: number): Promise<string> {
  if (!inTauri) return '{"version":1,"name":"","game_ids":[]}';
  return invoke<string>('export_collection_json', { id });
}

export async function importCollectionJson(json: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('import_collection_json', { json });
}

export async function listThemes(): Promise<ThemeInfo[]> {
  if (!inTauri) {
    return [
      { id: 'mono', name: 'Mono', custom: false },
      { id: 'light', name: 'Light', custom: false },
      { id: 'nord', name: 'Nord', custom: false },
      { id: 'sepia', name: 'Sepia', custom: false },
    ];
  }
  return invoke<ThemeInfo[]>('list_themes');
}

export async function getCustomTheme(id: string): Promise<ThemeVars> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<ThemeVars>('get_custom_theme', { id });
}

export async function openThemesFolder(): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('open_themes_folder');
}

export async function getPlayerHistory(id: string): Promise<PlayerPoint[]> {
  if (!inTauri) return [];
  return invoke<PlayerPoint[]>('get_player_history', { id });
}

export async function testCloud(remote: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('test_cloud', { remote });
}

export async function searchStoreGames(query: string): Promise<StoreSearchResult[]> {
  if (!inTauri) return [];
  return invoke<StoreSearchResult[]>('search_store_games', { query });
}

export async function getStoreTools(): Promise<StoreToolsStatus> {
  if (!inTauri) return { epic: false, gog: false, amazon: false, heroic: false };
  return invoke<StoreToolsStatus>('get_store_tools');
}

export async function installStoreGame(store: string, title: string, storeId?: string): Promise<Game> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<Game>('install_store_game', { store, title, storeId: storeId ?? null });
}

export async function refreshStoreLibraries(): Promise<StoreLibraryInfo> {
  if (!inTauri) return { epic: 0, gog: 0, amazon: 0, errors: [], updated_at: 0 };
  return invoke<StoreLibraryInfo>('refresh_store_libraries');
}

export async function listImageFiles(dir?: string): Promise<ImageBrowser> {
  if (!inTauri) return { path: '', parent: null, dirs: [], images: [] };
  return invoke<ImageBrowser>('list_image_files', { dir: dir ?? null });
}

export async function readBackgroundImage(path: string): Promise<string> {
  if (!inTauri) throw new Error(notInApp);
  return invoke<string>('read_background_image', { path });
}
