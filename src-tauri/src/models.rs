use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub store: String,
    pub app_id: String,
    pub install_dir: String,
    pub launch_cmd: String,
    pub cover_url: Option<String>,
    pub play_seconds: i64,
    pub last_played: Option<i64>,
    pub hidden: bool,
    pub favourite: bool,
}

impl Game {
    pub fn new(store: &str, app_id: &str, name: &str, install_dir: &str, launch_cmd: &str, cover_url: Option<String>) -> Self {
        Self {
            id: format!("{}:{}", store, app_id),
            name: name.to_string(),
            store: store.to_string(),
            app_id: app_id.to_string(),
            install_dir: install_dir.to_string(),
            launch_cmd: launch_cmd.to_string(),
            cover_url,
            play_seconds: 0,
            last_played: None,
            hidden: false,
            favourite: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub accent: String,
    pub density: String,
    pub onboarded: bool,
    pub language: String,
    pub bg_image: String,
    pub bg_blur: i64,
    pub bg_dim: i64,
    pub glass_blur: i64,
    pub glass_opacity: i64,
    pub game_bg: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "mono".to_string(),
            accent: "#ffffff".to_string(),
            density: "comfortable".to_string(),
            onboarded: false,
            language: "en".to_string(),
            bg_image: String::new(),
            bg_blur: 12,
            bg_dim: 45,
            glass_blur: 22,
            glass_opacity: 70,
            game_bg: true,
        }
    }
}

#[derive(Serialize)]
pub struct RecapTop {
    pub id: String,
    pub name: String,
    pub seconds: i64,
}

#[derive(Serialize)]
pub struct Recap {
    pub period: String,
    pub label: String,
    pub available: bool,
    pub total_seconds: i64,
    pub prev_total_seconds: i64,
    pub games_played: i64,
    pub days_played: i64,
    pub top: Vec<RecapTop>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Hltb {
    pub id: i64,
    pub matched_name: String,
    pub main_seconds: i64,
    pub extra_seconds: i64,
    pub completionist_seconds: i64,
    pub all_styles_seconds: i64,
    pub url: String,
    pub fetched_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct SteamStats {
    pub app_id: String,
    pub current_players: Option<i64>,
    pub peak_players: Option<i64>,
    pub peak_scope: String,
    pub review_percent: Option<f64>,
    pub review_positive: Option<i64>,
    pub review_total: Option<i64>,
    pub review_label: String,
    pub source: String,
    pub fetched_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct GameMeta {
    pub hltb_checked: bool,
    pub hltb: Option<Hltb>,
    pub hltb_fetched_at: Option<i64>,
    pub stats_checked: bool,
    pub stats: Option<SteamStats>,
    pub stats_fetched_at: Option<i64>,
    pub achievements_unlocked: i64,
    pub achievements_total: i64,
    pub achievements_source: Option<String>,
    pub achievements_synced_at: Option<i64>,
    pub cover_source: Option<String>,
    pub cover_fetched_at: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Achievement {
    pub apiname: String,
    pub name: String,
    pub description: String,
    pub hidden: bool,
    pub icon_url: String,
    pub icon_gray: String,
    pub global_percent: Option<f64>,
    pub unlocked: bool,
    pub unlocked_at: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct AchievementSync {
    pub total: i64,
    pub unlocked: i64,
    pub fetched_at: i64,
    pub status: String,
    pub message: Option<String>,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct AchievementsView {
    pub game_id: String,
    pub supported: bool,
    pub has_key: bool,
    pub steam_id: Option<String>,
    pub sync: Option<AchievementSync>,
    pub achievements: Vec<Achievement>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct AchievementSummary {
    pub game_id: String,
    pub name: String,
    pub cover_url: Option<String>,
    pub total: i64,
    pub unlocked: i64,
    pub last_unlocked_at: Option<i64>,
    pub source: String,
    pub fetched_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct AchievementSummaryView {
    pub has_key: bool,
    pub steam_id: Option<String>,
    pub total_unlocked: i64,
    pub total_available: i64,
    pub games: Vec<AchievementSummary>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DataStatus {
    pub steam_id: String,
    pub steam_id_detected: Option<String>,
    pub has_steam_key: bool,
    pub has_steamgriddb_key: bool,
    pub igdb_client_id: String,
    pub has_igdb_secret: bool,
    pub ra_username: String,
    pub has_ra_key: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct KeysInput {
    pub steam_id: String,
    #[serde(default)]
    pub steam_api_key: Option<String>,
    #[serde(default)]
    pub steamgriddb_api_key: Option<String>,
    #[serde(default)]
    pub igdb_client_id: Option<String>,
    #[serde(default)]
    pub igdb_client_secret: Option<String>,
    #[serde(default)]
    pub ra_username: Option<String>,
    #[serde(default)]
    pub ra_api_key: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct RefreshReport {
    pub checked: usize,
    pub hltb_found: usize,
    pub stats_found: usize,
    pub covers_found: usize,
    pub achievements_synced: usize,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct GameProfile {
    pub game_id: String,
    pub proton_name: String,
    pub launch_options: String,
    pub gamemode: bool,
    pub hdr: bool,
    pub fps_limit: i64,
    pub save_paths: String,
    pub controller_layout: String,
    pub controller_deadzone: i64,
    pub controller_vibration: bool,
    pub controller_remap: String,
    pub controller_device: String,
    pub virtual_pad: bool,
    pub mod_dir: String,
    pub proton_exe: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OverlayConfig {
    pub enabled: bool,
    pub fps: bool,
    pub frametime: bool,
    pub cpu: bool,
    pub gpu: bool,
    pub temps: bool,
    pub vram: bool,
    pub clock: bool,
    pub battery: bool,
    pub position: String,
    pub scale: f64,
    pub opacity: f64,
    pub font: String,
    pub accent: String,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            fps: true,
            frametime: true,
            cpu: true,
            gpu: true,
            temps: true,
            vram: true,
            clock: false,
            battery: false,
            position: "top-left".to_string(),
            scale: 1.0,
            opacity: 0.45,
            font: String::new(),
            accent: "#ffffff".to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ProtonTool {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ProtonStatus {
    pub tools: Vec<ProtonTool>,
    pub umu: bool,
    pub protontricks: bool,
    pub wine: bool,
    pub mangohud: bool,
    pub gamemoderun: bool,
    pub rclone: bool,
    pub retroarch: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub game_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct CoverOption {
    pub url: String,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct BackupInfo {
    pub name: String,
    pub created_at: i64,
    pub files: i64,
    pub bytes: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct CloudStatus {
    pub rclone: bool,
    pub remotes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PluginInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub enabled: bool,
    pub env_count: usize,
    pub actions: Vec<PluginActionInfo>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PluginActionInfo {
    pub label: String,
    pub command: String,
    pub show_in_menu: bool,
    pub before_launch: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ThemeInfo {
    pub id: String,
    pub name: String,
    pub custom: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ThemeVars {
    pub bg: String,
    pub bg_glow: String,
    pub panel: String,
    pub panel_strong: String,
    pub line: String,
    pub text: String,
    pub muted: String,
    pub accent_ink: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ScreenshotInfo {
    pub name: String,
    pub created_at: i64,
    pub bytes: i64,
    pub data_url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ModInfo {
    pub folder: String,
    pub files: i64,
    pub bytes: i64,
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PlayerPoint {
    pub at: i64,
    pub players: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct CollectionFile {
    pub version: u32,
    pub name: String,
    pub game_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub url: String,
    pub available: bool,
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct LaunchPreview {
    pub command: String,
    pub env: Vec<String>,
    pub actions: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ControllerDevice {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct StoreToolsStatus {
    pub epic: bool,
    pub gog: bool,
    pub amazon: bool,
    pub heroic: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct StoreMatch {
    pub store: String,
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct StoreSearchResult {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub platforms: Vec<String>,
    pub image_url: Option<String>,
    pub release_date: Option<String>,
    pub rating: Option<f64>,
    pub review_text: Option<String>,
    pub review_count: Option<i64>,
    pub lowest_price: Option<String>,
    pub lowest_price_store: Option<String>,
    pub deal_url: Option<String>,
    pub store_url: Option<String>,
    pub hltb_main_seconds: Option<i64>,
    pub hltb_url: Option<String>,
    pub owned: bool,
    pub source: String,
    pub store_matches: Vec<StoreMatch>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_defaults_are_stable() {
        let d = Settings::default();
        assert_eq!(d.theme, "mono");
        assert_eq!(d.bg_image, "");
        assert_eq!(d.bg_blur, 12);
        assert_eq!(d.bg_dim, 45);
        assert_eq!(d.glass_blur, 22);
        assert_eq!(d.glass_opacity, 70);
        assert!(d.game_bg);
    }

    #[test]
    fn old_settings_json_fills_new_fields() {
        // Old files had a "blur" flag and no background / glass fields.
        let old = r##"{"theme":"nord","accent":"#ff5c5c","density":"comfortable","onboarded":true,"language":"de","blur":true}"##;
        let s: Settings = serde_json::from_str(old).expect("old settings must parse");
        assert_eq!(s.theme, "nord");
        assert_eq!(s.accent, "#ff5c5c");
        assert_eq!(s.language, "de");
        assert_eq!(s.bg_blur, 12);
        assert_eq!(s.glass_opacity, 70);
        assert!(s.game_bg);
    }

    #[test]
    fn game_bg_false_is_kept() {
        let s: Settings = serde_json::from_str(r#"{"game_bg":false}"#).unwrap();
        assert!(!s.game_bg);
    }
}
