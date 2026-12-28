# Moss

**A fast, beautiful Linux game launcher - in design phase.**

Moss finds your games for you, tells you how long they take, and lets you play them your way - with a calm frosted-glass UI.

> **Status:** Design only. No app code yet. This repo holds the GitHub Pages site and the project plan.

**Website:** https://er1-cc.github.io/moss/ (enable GitHub Pages: Deploy from branch, main, /docs)

## Decided

- **App:** Tauri 2 (Rust + web UI) - small, fast, native blur, tray, updater
- **UI:** TypeScript + React (locked)
- **Launchers:** Steam, Lutris, Heroic (Epic / GOG). Other sources later.
- **License:** MIT
- **Cloud sync (locked):** No Moss account and no Moss cloud server. Saves and library sync to your own cloud with rclone, or export/import as JSON. You keep your data. Moss costs nothing to run.

## Core features

- Auto game detection - Steam, Lutris, Heroic, .desktop files, custom folders. No manual adding.
- HowLongToBeat - Main Story / Main + Extra / Completionist time on each card
- SteamDB - achievements, peak players, price history, tags (cached locally)
- **Achievements (real data only)** - Moss never invents achievements. Steam games: Moss reads real achievement data from Steam (Steam Web API) and adds icons, text and unlock rates from SteamDB. Unlocking happens in Steam when you play. Moss shows your real unlocks. Non-Steam games: Moss shows achievements only if a real source has them (Epic/GOG via Heroic, RetroAchievements for emulators). If no real source exists, Moss shows no achievements for that game. Moss caches real data locally. No dummy or made-up achievements.
- Custom overlay - FPS, frame time, CPU/GPU, temps, clock - move, resize, toggle (MangoHud-style)
- Frosted-glass UI - blur, transparency, accent color, themes
- Auto update - background updates + GitHub Releases
- **Proton/Wine manager** - install Proton-GE and UMU, per-game prefix, per-game Proton version, launch options, install missing DLLs
- **Controller emulator** - DualSense / DS4 style and Xbox style virtual controllers, remap buttons, dead-zone, vibration, one profile per game
- **Cover art** - SteamGridDB + IGDB art, local cache, one-click fix for wrong covers, good for non-Steam games
- **Performance profiles** - MangoHud profiles, GameMode, CPU governor, HDR hints. One profile per game, auto-applied on launch
- **Library tools** - collections, tags, favourites, search, sort by play time or HLTB time, export/import as JSON
- **Saves and backups** - play-time tracking, screenshot manager, save backup to a folder or cloud (rclone), restore in one click
- **Emulator support** - RetroArch and other emulators as game sources (later phase)
- **Mods, plugins, themes** - plugin system and theme marketplace (later phase)

## Roadmap

| Phase | What |
|---|---|
| 0 - Design | This page. Tech and features are now decided. |
| 1 - MVP | Detect Steam + Lutris + Heroic games, launch, library grid, frosted UI, cover art |
| 2 - Data | HowLongToBeat, SteamDB, SteamGridDB, search, play time, collections, real achievements |
| 3 - Power | Proton/Wine manager, controller emulator, overlay, performance profiles, AppImage/.deb/Flatpak, auto update, save backups, cloud sync |
| 4 - Polish | Themes, plugins, emulator support, translations |

## Tech (locked)

- App: Tauri 2 (Rust + web UI)
- UI: TypeScript + React
- Data: SQLite locally, cached API results, keys in system keyring
- Distribute: GitHub Releases (.AppImage, .deb, Flatpak to Flathub)

## GitHub Pages

Source is in /docs. In repo Settings, Pages, choose Deploy from a branch, branch main, folder /docs.
