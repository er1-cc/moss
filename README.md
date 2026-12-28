# Moss

**A fast, beautiful Linux game launcher - in design phase.**

Moss finds your games for you, tells you how long they take, and lets you play them your way - with a calm frosted-glass UI.

> **Status:** Design only. No app code yet. This repo holds the GitHub Pages site and the project plan. We decide features and tech together before we build the launcher.

**Website:** https://er1-cc.github.io/moss/ (enable GitHub Pages: Deploy from branch, main, /docs)

## Your core ideas

- Auto game detection - Steam, Flatpak, Lutris, Heroic (Epic/GOG), itch.io, .desktop files, custom folders
- HowLongToBeat - Main Story / Main + Extra / Completionist time on each card
- SteamDB - achievements, peak players, price history, tags (cached locally)
- Custom overlay - FPS, frame time, CPU/GPU, temps, clock - move, resize, toggle (MangoHud-style)
- Frosted-glass UI - blur, transparency, accent color, themes
- Auto update - background updates + GitHub Releases

## Extra ideas to discuss

- Proton/Wine manager (Proton-GE, UMU, per-game prefixes)
- Controller profiles per game
- Cover art via SteamGridDB / IGDB
- Performance profiles (MangoHud, GameMode, CPU governor)
- Collections, tags, favourites, library export/import
- Save backups, screenshot manager, play-time tracking
- Emulator support (RetroArch), mod support, plugins, themes

## Roadmap

| Phase | What |
|---|---|
| 0 - Design | This page. Agree features, look and tech. |
| 1 - MVP | Detect Steam + .desktop games, launch, library grid, frosted UI |
| 2 - Data | HowLongToBeat, SteamDB, SteamGridDB, search, play time |
| 3 - Power | Proton manager, overlay, perf profiles, AppImage/.deb/Flatpak, auto update |
| 4 - Polish | Themes, plugins, emulators, cloud saves, translations |

## Proposed tech (to decide together)

- App: Tauri 2 (Rust + web UI) - small, fast, native blur, tray, updater
- UI: TypeScript + React (or Svelte)
- Data: SQLite locally, cached API results, keys in system keyring
- Distribute: GitHub Releases (.AppImage, .deb, Flatpak to Flathub)

Open questions: Tauri or Electron? Which launchers first? Account/cloud sync needed? License MIT or GPL-3.0?

## GitHub Pages

Source is in /docs. In repo Settings, Pages, choose Deploy from a branch, branch main, folder /docs.
