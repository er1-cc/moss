export type Store = 'steam' | 'lutris' | 'heroic' | 'desktop' | 'emulator';

export interface Game {
  id: string;
  name: string;
  store: Store;
  app_id: string;
  install_dir: string;
  launch_cmd: string;
  cover_url: string | null;
  play_seconds: number;
  last_played: number | null;
  hidden: boolean;
  favourite: boolean;
}

export interface Settings {
  theme: string;
  accent: string;
  density: 'comfortable' | 'compact';
  onboarded: boolean;
  language: string;
  bg_image: string;
  bg_blur: number;
  bg_dim: number;
  glass_blur: number;
  glass_opacity: number;
  game_bg: boolean;
}

export interface ImageEntry {
  name: string;
  path: string;
}

export interface ImageBrowser {
  path: string;
  parent: string | null;
  dirs: ImageEntry[];
  images: ImageEntry[];
}

export interface RecapTop {
  id: string;
  name: string;
  seconds: number;
}

export interface Recap {
  period: string;
  label: string;
  available: boolean;
  total_seconds: number;
  prev_total_seconds: number;
  games_played: number;
  days_played: number;
  top: RecapTop[];
}

export interface Hltb {
  id: number;
  matched_name: string;
  main_seconds: number;
  extra_seconds: number;
  completionist_seconds: number;
  all_styles_seconds: number;
  url: string;
  fetched_at: number;
}

export interface SteamStats {
  app_id: string;
  current_players: number | null;
  peak_players: number | null;
  peak_scope: string;
  review_percent: number | null;
  review_positive: number | null;
  review_total: number | null;
  review_label: string;
  source: string;
  fetched_at: number;
}

export interface GameMeta {
  hltb_checked: boolean;
  hltb: Hltb | null;
  hltb_fetched_at: number | null;
  stats_checked: boolean;
  stats: SteamStats | null;
  stats_fetched_at: number | null;
  achievements_unlocked: number;
  achievements_total: number;
  achievements_source: string | null;
  achievements_synced_at: number | null;
  cover_source: string | null;
  cover_fetched_at: number | null;
}

export interface Achievement {
  apiname: string;
  name: string;
  description: string;
  hidden: boolean;
  icon_url: string;
  icon_gray: string;
  global_percent: number | null;
  unlocked: boolean;
  unlocked_at: number | null;
}

export interface AchievementSync {
  total: number;
  unlocked: number;
  fetched_at: number;
  status: string;
  message: string | null;
  source: string;
}

export interface AchievementsView {
  game_id: string;
  supported: boolean;
  has_key: boolean;
  steam_id: string | null;
  sync: AchievementSync | null;
  achievements: Achievement[];
}

export interface AchievementSummary {
  game_id: string;
  name: string;
  cover_url: string | null;
  total: number;
  unlocked: number;
  last_unlocked_at: number | null;
  source: string;
  fetched_at: number;
}

export interface AchievementSummaryView {
  has_key: boolean;
  steam_id: string | null;
  total_unlocked: number;
  total_available: number;
  games: AchievementSummary[];
}

export interface DataStatus {
  steam_id: string;
  steam_id_detected: string | null;
  has_steam_key: boolean;
  has_steamgriddb_key: boolean;
  igdb_client_id: string;
  has_igdb_secret: boolean;
  ra_username: string;
  has_ra_key: boolean;
}

export interface KeysInput {
  steam_id: string;
  steam_api_key?: string | null;
  steamgriddb_api_key?: string | null;
  igdb_client_id?: string | null;
  igdb_client_secret?: string | null;
  ra_username?: string | null;
  ra_api_key?: string | null;
}

export interface RefreshReport {
  checked: number;
  hltb_found: number;
  stats_found: number;
  covers_found: number;
  achievements_synced: number;
  errors: string[];
}

export interface GameProfile {
  game_id: string;
  proton_name: string;
  launch_options: string;
  gamemode: boolean;
  hdr: boolean;
  fps_limit: number;
  save_paths: string;
  controller_layout: string;
  controller_deadzone: number;
  controller_vibration: boolean;
  controller_remap: string;
  controller_device: string;
  virtual_pad: boolean;
  mod_dir: string;
  proton_exe: string;
}

export interface OverlayConfig {
  enabled: boolean;
  fps: boolean;
  frametime: boolean;
  cpu: boolean;
  gpu: boolean;
  temps: boolean;
  vram: boolean;
  clock: boolean;
  battery: boolean;
  position: string;
  scale: number;
  opacity: number;
  font: string;
  accent: string;
}

export interface ProtonTool {
  name: string;
  path: string;
}

export interface ProtonStatus {
  tools: ProtonTool[];
  umu: boolean;
  protontricks: boolean;
  wine: boolean;
  mangohud: boolean;
  gamemoderun: boolean;
  rclone: boolean;
  retroarch: boolean;
}

export interface Collection {
  id: number;
  name: string;
  game_ids: string[];
}

export interface CoverOption {
  url: string;
  source: string;
}

export interface BackupInfo {
  name: string;
  created_at: number;
  files: number;
  bytes: number;
}

export interface CloudStatus {
  rclone: boolean;
  remotes: string[];
}

export interface PluginActionInfo {
  label: string;
  command: string;
  show_in_menu: boolean;
  before_launch: boolean;
}

export interface PluginInfo {
  name: string;
  version: string;
  description: string;
  enabled: boolean;
  env_count: number;
  actions: PluginActionInfo[];
}

export interface ThemeInfo {
  id: string;
  name: string;
  custom: boolean;
}

export interface ThemeVars {
  bg: string;
  bg_glow: string;
  panel: string;
  panel_strong: string;
  line: string;
  text: string;
  muted: string;
  accent_ink: string;
}

export interface ScreenshotInfo {
  name: string;
  created_at: number;
  bytes: number;
  data_url: string;
}

export interface ModInfo {
  folder: string;
  files: number;
  bytes: number;
  enabled: boolean;
}

export interface PlayerPoint {
  at: number;
  players: number;
}

export interface UpdateInfo {
  current: string;
  latest: string;
  url: string;
  available: boolean;
  notes: string;
}

export interface LaunchPreview {
  command: string;
  env: string[];
  actions: string[];
}

export interface ControllerDevice {
  name: string;
  path: string;
}

export interface StoreToolsStatus {
  epic: boolean;
  gog: boolean;
  amazon: boolean;
  heroic: boolean;
}

export interface StoreLibraryInfo {
  epic: number;
  gog: number;
  amazon: number;
  errors: string[];
  updated_at: number;
}

export interface StoreMatch {
  store: string;
  id: string;
  title: string;
}

export interface StoreSearchResult {
  id: string;
  title: string;
  summary: string;
  platforms: string[];
  image_url: string | null;
  release_date: string | null;
  rating: number | null;
  review_text: string | null;
  review_count: number | null;
  lowest_price: string | null;
  lowest_price_store: string | null;
  deal_url: string | null;
  store_url: string | null;
  hltb_main_seconds: number | null;
  hltb_url: string | null;
  owned: boolean;
  source: string;
  store_matches: StoreMatch[];
}
