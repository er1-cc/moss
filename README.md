# Moss

**A fast, beautiful Linux game launcher for Linux.**

Moss finds your games for you, tells you how long they take, and lets you play them your way - with a calm frosted-glass UI.

> **Status:** First public release (v0.1.0). Working Tauri app. Phases 1 to 4 are in: library and real game data, Proton tools, MangoHud overlay, performance profiles, save backups, rclone cloud sync, emulator ROM scan, themes, plugins with actions, mod manager, screenshots, virtual controller output, RetroAchievements, shareable collection files, player history, update install, and English / German UI labels. The launch release adds a new glass UI, a background image with blur and dim sliders, glass blur and opacity sliders, a live preview, a game page backdrop, Discover store installs for games owned on Epic, GOG or Amazon, store library refresh, keyboard and gamepad navigation, and Rust unit tests.

**Website:** https://er1-cc.github.io/moss/ (GitHub Pages: Deploy from branch, main, /docs)

**Download:** https://github.com/er1-cc/moss/releases/latest - take the AppImage, make it executable with `chmod +x`, then run it. The release also has a .deb package.

## Decided

- **App:** Tauri 2 (Rust + web UI) - small, fast, native blur, tray, updater
- **UI:** TypeScript + React (locked).
- **Launchers:** Steam, Lutris, Heroic (Epic / GOG). Other sources later.
- **License:** MIT
- **Theme:** black and white by default (Mono). The user can change the accent colour with a colour picker in Settings. The choice is saved in settings.
- **Cloud sync (locked):** No Moss account and no Moss cloud server. Saves and library sync to your own cloud with rclone, or export/import as JSON. You keep your data. Moss costs nothing to run.

## Core features

- Auto game detection - Steam, Lutris, Heroic, .desktop files, custom folders. No manual adding.
- HowLongToBeat - Main Story / Main + Extra / Completionist time on each card
- SteamDB - achievements, peak players, price history, tags (cached locally)
- **Achievements (real data only)** - Moss never invents achievements. Steam games: Moss reads real achievement data from Steam (Steam Web API) and adds icons, text and unlock rates from SteamDB. Unlocking happens in Steam when you play. Moss shows your real unlocks. Non-Steam games: Moss shows achievements only if a real source has them (Epic/GOG via Heroic, RetroAchievements for emulators). If no real source exists, Moss shows no achievements for that game. Moss caches real data locally. No dummy or made-up achievements.
- Custom overlay - FPS, frame time, CPU/GPU, temps, clock - move, resize, toggle (MangoHud-style)
- **Glass UI and background image** - set a background picture behind the app. Tune background blur and dim, glass blur and glass opacity with sliders and a live preview. Each game page can use the game cover as a soft backdrop.
- **Discover** - search games you do not own. Moss reads your Epic, GOG and Amazon libraries from Heroic. If you own a game there, Moss shows Install. If you own it on more than one store, pick the store. Refresh the store libraries inside Moss.
- **Keyboard and gamepad navigation** - arrow keys or a gamepad move the focus. Enter or A selects. Escape or B goes back.
- **Rust unit tests** - `cargo test --manifest-path src-tauri/Cargo.toml --lib` checks store matching, library parsing, settings defaults and background image checks.
- Auto update - check GitHub Releases and download / install the new AppImage or .deb from Settings
- **Proton/Wine manager** - install Proton-GE and UMU, per-game prefix, per-game Proton version, launch options, install missing DLLs
- **Controller emulator** - DualSense / DS4 style and Xbox style virtual controllers, remap buttons (A/B, X/Y), dead-zone, vibration setting, one profile per game. The virtual pad uses Linux uinput and needs access to the controller device and /dev/uinput.
- **Cover art** - SteamGridDB + IGDB art, local cache, one-click fix for wrong covers, good for non-Steam games
- **Performance profiles** - MangoHud profiles, GameMode, CPU governor, HDR hints. One profile per game, auto-applied on launch
- **Library tools** - collections, tags, favourites, search, sort by play time or HLTB time, export/import as JSON, shareable collection JSON files
- **Play time and recap** - Moss tracks play time for every game. A Recap screen shows each month and each year: total hours played, games played, achievements unlocked, most played game, new games added, and a compare to the month or year before. Built from your real play sessions.
- **Saves and backups** - save backup to a folder or cloud (rclone), restore in one click, per-game screenshots
- **Emulator support** - RetroArch and other emulators as game sources, with RetroAchievements progress for matched ROM titles
- **Mods, plugins, themes** - per-game mod manager that copies enabled mods into a game mod folder, plugins with env values and runnable / before-launch actions, built-in themes and custom theme JSON files

## Roadmap

| Phase | What |
|---|---|
| 0 - Design | This page. Agree features, look and tech. |
| 1 - MVP | Detect Steam + Lutris + Heroic games, launch, library grid, frosted UI, cover art |
| 2 - Data | Done: HowLongToBeat, Steam chart stats, SteamGridDB / IGDB covers and cover picker, search, tags and collections, play time, recap (month / year), real achievements |
| 3 - Power | Done: Proton-GE install and prefix tools, non-Steam Proton launch, MangoHud overlay, performance profiles, save backups, .deb / AppImage build config, update check and install, virtual controller output |
| 4 - Polish | Done: themes (Mono, Light, Nord, Sepia, custom theme files), plugins with actions, RetroArch ROM scan, RetroAchievements, rclone cloud sync and setup guide, JSON export / import, mod manager, screenshots, collection files, player history, English / German labels |
| Launch | Done: glass UI refresh, background image, store ownership check, store choice, library refresh, game backdrop, keyboard / gamepad navigation, Rust tests, AppImage release |

## Proposed tech (locked)

- App: Tauri 2 (Rust + web UI)
- UI: TypeScript + React (locked)
- Data: SQLite locally, cached API results, keys in an owner-only local JSON keys.json file
- Distribute: GitHub Releases (.AppImage, .deb)

## GitHub Pages

Source is in /docs. In repo Settings, Pages, choose Deploy from a branch, branch main, folder /docs.
