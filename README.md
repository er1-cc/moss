# Moss

**A fast, beautiful Linux game launcher - in design phase.**

Moss finds your games for you, tells you how long they take, and lets you play them your way - with a calm frosted-glass UI.

> **Status:** Design only. No app code yet. This repo holds the GitHub Pages site and the project plan.

**Website:** https://er1-cc.github.io/moss/ (enable GitHub Pages: Deploy from branch, main, /docs)

## Decided

- **App:** Tauri 2 (Rust + web UI)
- **Launchers:** Steam, Lutris, Heroic (Epic / GOG)
- **License:** MIT

## Core features

- Auto game detection - Steam, Lutris, Heroic, .desktop files, custom folders
- HowLongToBeat - Main Story / Main + Extra / Completionist time on each card
- SteamDB - achievements, peak players, price history, tags (cached locally)
- Custom overlay - FPS, frame time, CPU/GPU, temps, clock - move, resize, toggle (MangoHud-style)
- Frosted-glass UI - blur, transparency, accent color, themes
- Auto update - background updates + GitHub Releases
- Proton/Wine manager - install Proton-GE and UMU, per-game prefix, per-game Proton version, launch options, install missing DLLs
- Controller emulator - DualSense / DS4 style and Xbox style virtual controllers, remap buttons, dead-zone, vibration, one profile per game
- Cover art - SteamGridDB + IGDB art, local cache, one-click fix for wrong covers
- Performance profiles - MangoHud profiles, GameMode, CPU governor, HDR hints. One profile per game, auto-applied on launch
- Library tools - collections, tags, favourites, search, sort by play time or HLTB time, export/import as JSON
- Saves and backups - play-time tracking, screenshot manager, save backup to a folder or cloud (rclone), restore in one click
- Emulator support - RetroArch and other emulators as game sources (later phase)
- Mods, plugins, themes - plugin system and theme marketplace (later phase)

## Roadmap

| Phase | What |
|---|---|
| 0 - Design | This page. Tech and features are now decided. |
| 1 - MVP | Detect Steam + Lutris + Heroic games, launch, library grid, frosted UI, cover art |
| 2 - Data | HowLongToBeat, SteamDB, SteamGridDB, search, play time, collections |
| 3 - Power | Proton/Wine manager, controller emulator, overlay, perf profiles, AppImage/.deb/Flatpak, auto update, save backups |
| 4 - Polish | Themes, plugins, emulator support, cloud saves, translations |

## Tech (locked)

- App: Tauri 2 (Rust + web UI)
- UI: TypeScript + React (or Svelte)
- Data: SQLite locally, cached API results, keys in system keyring
- Distribute: GitHub Releases (.AppImage, .deb, Flatpak to Flathub)

## GitHub Pages

Source is in /docs. In repo Settings, Pages, choose Deploy from a branch, branch main, folder /docs.
