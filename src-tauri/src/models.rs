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
