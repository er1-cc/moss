# Moss

**A fast, beautiful Linux game launcher - in design phase.**

Moss finds your games for you, tells you how long they take, and lets you play them your way - with a calm frosted-glass UI.

> **Status:** Design only. No app code yet. This repo holds the GitHub Pages site and the project plan.

**Website:** https://er1-cc.github.io/moss/ (enable GitHub Pages: Deploy from branch, main, /docs)

## Decided

- **App:** Tauri 2 (Rust + web UI)
- **UI:** TypeScript + React (locked)
- **Launchers:** Steam, Lutris, Heroic (Epic / GOG)
- **License:** MIT
- **Cloud sync (locked):** No Moss account and no Moss cloud server. Saves and library sync to your own cloud with rclone, or export/import as JSON. You keep your data. Moss costs nothing to run.

## Core features

- Auto game detection - Steam, Lutris, Heroic, .desktop files, custom folders
- HowLongToBeat - Main Story / Main + Extra / Completionist time on each card
- SteamDB - achievements, peak players, price history, tags (cached locally)
- Achievements (real data only) - Moss never invents achievements. Steam: real Steam Web API data + SteamDB icons, text, unlock rates. Unlock in Steam. Non-Steam: only real sources (Epic/GOG via Heroic, RetroAchievements). No source = no achievements shown.
- Custom overlay - FPS, frame time, CPU/GPU, temps, clock - move, resize, toggle (MangoHud-style)
- Frosted-glass UI - blur, transparency, accent color, themes
- Auto update - background updates + GitHub Releases
- Proton/Wine manager - Proton-GE and UMU, per-game prefix and version, launch options, missing DLLs
- Controller emulator - DualSense / DS4 style and Xbox style virtual controllers, remap, dead-zone, vibration, one profile per game
- Cover art - SteamGridDB + IGDB art, local cache, one-click fix for wrong covers
- Performance profiles - MangoHud profiles, GameMode, CPU governor, HDR hints, per game
- Library tools - collections, tags, favourites, search, sort, export/import JSON
- **Play time and recap** - Moss tracks play time for every game. A Recap screen shows each month and each year: total hours played, games played, achievements unlocked, most played game, new games added, and a compare to the month or year before. Built from your real play sessions.
- Saves and backups - screenshot manager, save backup with rclone, restore in one click
- Emulator support - RetroArch and other emulators as game sources (later phase)
- Mods, plugins, themes - plugin system and theme marketplace (later phase)

## Roadmap

| Phase | What |
|---|---|
| 0 - Design | This page. Tech and features decided. Phase 1 design done (screens, layout, file tree). |
| 1 - MVP | Detect Steam + Lutris + Heroic games, launch, library grid, frosted UI, cover art, play time |
| 2 - Data | HowLongToBeat, SteamDB, SteamGridDB, search, collections, recap (month / year), real achievements |
| 3 - Power | Proton/Wine manager, controller emulator, overlay, performance profiles, AppImage/.deb/Flatpak, auto update, save backups, cloud sync |
| 4 - Polish | Themes, plugins, emulator support, translations |

## Tech (locked)

- App: Tauri 2 (Rust + web UI)
- UI: TypeScript + React
- Data: SQLite locally, cached API results, keys in system keyring
- Distribute: GitHub Releases (.AppImage, .deb, Flatpak to Flathub)

## Design docs

- docs/design.md - Phase 1 spec: screens, layout, Tauri 2 + React file structure
- docs/phase1.html - visual mockup

## GitHub Pages

Source is in /docs. In repo Settings, Pages, choose Deploy from a branch, branch main, folder /docs.
