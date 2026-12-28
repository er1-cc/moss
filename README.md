# Moss

**A fast, beautiful Linux game launcher - Phase 1 build started.**

Moss finds your games for you, tells you how long they take, and lets you play them your way - with a calm frosted-glass UI.

**Website:** https://er1-cc.github.io/moss/ (enable GitHub Pages: Deploy from branch, main, /docs)

## Decided

- **App:** Tauri 2 (Rust + web UI)
- **UI:** TypeScript + React (locked)
- **Launchers:** Steam, Lutris, Heroic (Epic / GOG)
- **License:** MIT
- **Theme:** black and white by default (Mono). The accent colour is user-selectable in Settings with a colour picker.
- **Cloud sync:** No Moss account, no Moss server. rclone to your own cloud, or JSON export/import.

## Core features

- Auto game detection - Steam, Lutris, Heroic, .desktop files, custom folders
- HowLongToBeat - Main Story / Main + Extra / Completionist time on each card
- SteamDB - achievements, peak players, price history, tags (cached locally)
- Achievements (real data only) - Steam Web API + SteamDB; non-Steam only from real sources
- Custom overlay - FPS, frame time, CPU/GPU, temps, clock (MangoHud)
- Frosted-glass UI - blur, transparency, accent color, themes. Default black and white.
- Auto update - background updates + GitHub Releases
- Proton/Wine manager - Proton-GE, UMU, per-game prefix and version
- Controller emulator - DualSense (DS4) and Xbox virtual pads
- Cover art - SteamGridDB + IGDB, local cache
- Performance profiles - MangoHud, GameMode, CPU governor, HDR
- Library tools - collections, tags, favourites, search, sort
- Play time and recap - real sessions; month and year recap
- Saves and backups - screenshot manager, rclone backup
- Emulator support - later phase
- Mods, plugins, themes - later phase

## Roadmap

| Phase | What |
|---|---|
| 0 - Design | Done: screens, layout, file tree (docs/design.md). |
| 1 - MVP | Tauri 2 + React scaffold, Steam/Lutris/Heroic detection, launch, library grid, frosted UI, play time, settings with colour picker |
| 2 - Data | HowLongToBeat, SteamDB, SteamGridDB, search, collections, recap, real achievements |
| 3 - Power | Proton/Wine manager, controller emulator, overlay, performance profiles, builds, auto update, saves, cloud sync |
| 4 - Polish | Themes, plugins, emulator support, translations |

## Tech (locked)

- App: Tauri 2 (Rust + web UI)
- UI: TypeScript + React + Vite
- Data: SQLite locally, cached API results, keys in system keyring
- Distribute: GitHub Releases (.AppImage, .deb, Flatpak to Flathub)

## Design docs

- docs/design.md - Phase 1 spec
- docs/phase1.html - visual mockup

## GitHub Pages

Source is in /docs. Repo Settings, Pages: Deploy from a branch, main, /docs.
