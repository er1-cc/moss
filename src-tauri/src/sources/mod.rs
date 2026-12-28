pub mod desktop;
pub mod emulator;
pub mod heroic;
pub mod lutris;
pub mod steam;

use crate::models::Game;
use std::collections::HashSet;

pub fn detect_all() -> Vec<Game> {
    let mut out: Vec<Game> = Vec::new();
    out.extend(steam::detect());
    out.extend(lutris::detect());
    out.extend(heroic::detect());
    out.extend(desktop::detect());
    out.extend(emulator::detect());

    let mut seen = HashSet::new();
    out.retain(|g| seen.insert(g.id.clone()));
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}
