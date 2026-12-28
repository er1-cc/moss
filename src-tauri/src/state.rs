use crate::services::artwork::IgdbToken;
use crate::services::hltb::HltbAuth;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub db_path: PathBuf,
    pub keys_path: PathBuf,
    pub agent: ureq::Agent,
    pub hltb_auth: Mutex<HltbAuth>,
    pub igdb_token: Mutex<IgdbToken>,
    pub vpad: Mutex<Option<std::process::Child>>,
}
