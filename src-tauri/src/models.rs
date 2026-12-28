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
    pub blur: bool,
    pub density: String,
    pub onboarded: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "mono".to_string(),
            accent: "#ffffff".to_string(),
            blur: true,
            density: "comfortable".to_string(),
            onboarded: false,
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
