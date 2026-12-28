# Moss - Phase 1 Design

Design only. No game detection code yet.
App: Tauri 2 (Rust) + React (TypeScript, Vite). Launchers: Steam, Lutris, Heroic. License: MIT.

Visual mockup: docs/phase1.html (after Pages is on: https://er1-cc.github.io/moss/phase1.html)

---

## 1. Layout rules

Moss is one window with 3 fixed parts:

```
+----------------------------------------------------------+
|  Sidebar (220px)  |  Top bar (56px)                       |
|  - Library        |  [ search games ]        [status]     |
|  - Recap          +---------------------------------------+
|  - Achievements   |                                       |
|  - Proton         |                                       |
|  - Controllers    |   Main area (changes per screen)      |
|  - Overlay        |                                       |
|  - Performance    |                                       |
|  - Cloud          |                                       |
|  - Settings       |                                       |
|  ---------------- |                                       |
|  Profile / version|                                       |
+----------------------------------------------------------+
```

- Frosted glass: main window has blur + dark tint. Panels use backdrop-filter: blur(18px) and a 1px light border. Tauri window uses native blur when the desktop supports it.
- Accent color: one accent per theme, default moss green #8fd694. Settings change it.
- Density: Comfortable (default) or Compact.
- Nav: sidebar on desktop. On narrow windows, sidebar becomes a top tab bar.
- Keyboard: Ctrl+K opens search. Enter launches the selected game. Esc closes dialogs.
- States: every screen has Loading (skeleton), Empty (help text + action), and Error (message + Retry) states.
- No fake data: if a source has no data, show "No data" with the source name. Never show invented values.

---

## 2. Screens

### S1 - First run (Onboarding)
Shown once, full window, 3 steps.
1. Welcome - short text, "Scan for games" button.
2. Sources - list of found launchers (Steam, Lutris, Heroic) with a checkbox each. Moss shows where it found them (path).
3. Appearance - light / dark, accent color, blur on/off. "Done" opens the Library.

### S2 - Library (home)
- Top bar: search box, sort (Name, Play time, HLTB time, Store), filter chips (All, Steam, Lutris, Heroic, Favourites, Installed).
- Grid: cover art cards, 3:4 ratio, rounded 14px. Hover lifts the card and shows a Play button and a more ( ... ) menu.
- Card shows: cover art, name, store badge, play time (total hours from all sessions), HLTB main story time (if known), achievement progress ring (x / y).
- Moss records every session: start time, end time, duration. One play_sessions row per launch. Play time is the sum of real sessions.
- Sidebar bottom: disk free, scanner status, version.
- Right-click menu: Play, Open store page, Show achievements, Proton version, Performance profile, Backup saves, Hide.
- Empty state: "No games found. Add a folder or rescan." with a Rescan button.

### S3 - Game detail
Opens on card click. Slides in from the right. Tabs:
- Overview - big cover art, name, store, Play button, play time, last played, HLTB times, SteamDB stats, tags.
- Achievements - list of real achievements with icon, name, description, global unlock %, your unlock time. Progress bar at top. Filter: All / Unlocked / Locked.
- Settings - per-game: Proton version, launch options, performance profile, controller profile, save folder, backup now.
- Activity - play sessions, screenshots, notes.

### S4 - Achievements (global)
- All games with achievements, sorted by completion % or recent unlock.
- Summary: total unlocked, total available, perfect games.
- Click a game opens S3 on the Achievements tab.

### S5 - Proton / Wine
- List of installed runners: Proton-GE, Proton Experimental, UMU, Wine. Version, path, disk size.
- Install: pick Proton-GE version, download with progress bar.
- Default runner selector.
- Per-game overrides table (game, runner, prefix path).
- Tools: open prefix folder, install missing DLL, run winecfg, delete prefix.

### S6 - Controllers
- Profiles list: one per game plus "Default".
- Editor: layout picture of a DualSense (DS4) and an Xbox controller. Click a button to remap. Dead-zone sliders, vibration toggle and strength, trigger range.
- Virtual pad: choose DualSense (DS4) or Xbox 360 / Xbox One style. Test mode shows live input.
- Note: emulation uses a virtual controller device (uinput). Kernel support is checked on start.

### S7 - Overlay
- Settings left: toggles for FPS, frame time, CPU use / temp, GPU use / temp, VRAM, clock, battery. Position, scale, opacity, font, accent color, background on/off.
- Preview right: live mock of the game with the overlay on top.
- Presets: Default, Minimal, Bench. Save as custom.
- Note: the overlay uses MangoHud when present. Moss writes a per-game MANGOHUD_CONFIG file.

### S8 - Performance
- Profiles list (Default + per game).
- Editor: MangoHud config, GameMode on/off, CPU governor, HDR hints, FPS cap.
- Auto-apply on launch toggle.
- Launch test: shows the final command line before you run a game.

### S9 - Cloud sync
- Provider: rclone remote picker + folder path.
- What to sync: library JSON, saves, settings, screenshots (checkboxes).
- Buttons: Sync now, Restore, Export JSON, Import JSON.
- Status: last sync time, file count, size. Conflict rule: newest wins, old file kept as .bak.
- No account. No Moss server.

### S10 - Settings
- General: start on login, close to tray, language.
- Appearance: theme, accent, blur, transparency, density.
- Library: folders to scan, launchers on/off, rescan button.
- Data and API: keys for Steam Web API, SteamGridDB, IGDB (stored in system keyring). HLTB and SteamDB cache lifetime.
- Updates: auto update on/off, channel (stable), Check now, version.
- About: license (MIT), credits, GitHub link.

### S11 - Recap (month and year)
- Nav item in the sidebar. Two tabs: Month and Year, with a picker for any past month or year.
- Hero numbers: total hours played, games played, achievements unlocked, new games added. Each shows a compare to the same month (or year) before, for example "+12% vs last month".
- Most played game: cover art + hours. Top 5 games by hours with small bars.
- Achievements: unlocked count and a list of the latest unlocks with game and time.
- Play-time chart: one bar per day (month view) or per month (year view).
- New games: list of games added in that period. Or the game you finished most (100% achievements).
- Empty state: "No sessions this month yet. Play a game to start your recap." Never shows fake numbers.
- All numbers come from play_sessions and real achievement unlock times in SQLite. Works offline.

### S12 - Dialogs and toasts
- Launch dialog (short): game art, progress steps (Preparing Proton, Applying profile, Running), then window opens.
- Toasts: bottom-right glass pill. Examples: "Game added", "Sync done", "DLC installed".
- Update banner: top of window when a new version is ready. "Restart to update".

---

## 3. Tauri 2 + React file structure

```
moss/
├─ package.json
├─ vite.config.ts
├─ tsconfig.json
├─ index.html                      # Vite entry (loads src/main.tsx)
├─ docs/                           # GitHub Pages + this design
│
├─ src/                            # React frontend (TypeScript)
│  ├─ main.tsx                     # React root
│  ├─ App.tsx                      # Router + window shell
│  ├─ routes.tsx                   # Screen routes
│  ├─ types.ts                     # Shared types (Game, Achievement, Profile...)
│  ├─ styles/
│  │  ├─ theme.css                 # Colors, accent, density variables
│  │  └─ glass.css                 # Frosted panel, blur, border
│  ├─ components/
│  │  ├─ Sidebar.tsx
│  │  ├─ TopBar.tsx
│  │  ├─ GameCard.tsx
│  │  ├─ AchievementRow.tsx
│  │  ├─ ProgressRing.tsx
│  │  ├─ Toggle.tsx
│  │  ├─ Slider.tsx
│  │  ├─ Dialog.tsx
│  │  ├─ Toast.tsx
│  │  └─ EmptyState.tsx
│  ├─ screens/
│  │  ├─ Onboarding.tsx            # S1
│  │  ├─ Library.tsx               # S2
│  │  ├─ Recap.tsx                 # S11
│  │  ├─ GameDetail.tsx            # S3
│  │  ├─ Achievements.tsx          # S4
│  │  ├─ Proton.tsx                # S5
│  │  ├─ Controllers.tsx           # S6
│  │  ├─ Overlay.tsx               # S7
│  │  ├─ Performance.tsx           # S8
│  │  ├─ CloudSync.tsx             # S9
│  │  └─ Settings.tsx              # S10
│  ├─ stores/                      # Zustand state
│  │  ├─ library.ts
│  │  ├─ settings.ts
│  │  └─ ui.ts
│  └─ lib/
│     ├─ tauri.ts                  # Typed invoke() wrappers
│     └─ format.ts                 # Time, size, percent helpers
│
├─ src-tauri/                      # Rust backend
│  ├─ Cargo.toml
│  ├─ tauri.conf.json              # Window, blur, updater, bundle
│  ├─ build.rs
│  ├─ capabilities/
│  │  └─ default.json              # Permissions (fs, shell, updater)
│  ├─ icons/
│  └─ src/
│     ├─ main.rs                   # Starts lib.rs
│     ├─ lib.rs                    # Tauri builder, plugin setup, command list
│     ├─ state.rs                  # App state (DB pool, config)
│     ├─ error.rs                  # One error type for commands
│     ├─ models/
│     │  ├─ mod.rs
│     │  ├─ game.rs                # Game, Store, PlayTime
│     │  ├─ achievement.rs         # Achievement, Unlock
│     │  ├─ profile.rs             # Proton, Controller, Performance profiles
│     │  └─ settings.rs
│     ├─ db/
│     │  ├─ mod.rs                 # SQLite (sqlx) connect
│     │  └─ migrations/            # 0001_init.sql (games, play_sessions, achievements, profiles, settings, cache)
│     ├─ sources/                  # Game detection (Phase 1 logic goes here)
│     │  ├─ mod.rs                 # Source trait: detect() -> Vec<Game>
│     │  ├─ steam.rs               # Steam libraryfolders + appmanifest + loginusers
│     │  ├─ lutris.rs              # ~/.config/lutris/games/*.yml
│     │  ├─ heroic.rs              # Heroic config + installed.json (Epic/GOG)
│     │  └─ desktop.rs             # .desktop entries
│     ├─ services/
│     │  ├─ mod.rs
│     │  ├─ launcher.rs            # Build command, env, run process
│     │  ├─ proton.rs              # Proton-GE / UMU install + prefixes
│     │  ├─ controller.rs          # uinput virtual pad (DS4 / Xbox)
│     │  ├─ overlay.rs             # MangoHud config writer
│     │  ├─ performance.rs         # GameMode, governor, FPS cap
│     │  ├─ achievements.rs        # Steam Web API + SteamDB (real data only)
│     │  ├─ recap.rs               # Month / year recap from play_sessions + unlocks
│     │  ├─ hltb.rs                # HowLongToBeat lookup + cache
│     │  ├─ steamdb.rs             # SteamDB page reader + cache
│     │  ├─ artwork.rs             # SteamGridDB + IGDB + local cache
│     │  ├─ cloud.rs               # rclone sync + JSON export/import
│     │  ├─ saves.rs               # Save backup / restore
│     │  └─ updater.rs             # Tauri updater check
│     └─ commands/                 # #[tauri::command] wrappers for the UI
│        ├─ mod.rs
│        ├─ library.rs             # scan_sources, list_games, rescan
│        ├─ launch.rs              # launch_game, stop_game, play_time
│        ├─ recap.rs               # get_recap(period), get_play_time(game_id)
│        ├─ achievements.rs        # list_achievements, sync_achievements
│        ├─ proton.rs              # list_runners, install_runner, set_default
│        ├─ controller.rs          # list_profiles, save_profile, test_pad
│        ├─ overlay.rs             # get_overlay, save_overlay, preview
│        ├─ performance.rs         # list_perf, save_perf, preview_command
│        ├─ cloud.rs               # sync_now, restore, export_json, import_json
│        └─ settings.rs            # get_settings, save_settings, check_update
│
└─ .github/workflows/
   ├─ build.yml                    # Build AppImage, .deb, Flatpak on tag
   └─ pages.yml                    # Publish /docs to GitHub Pages
```

### Rules for the code

1. UI never runs system commands. React calls invoke("command"). All file and process work is in Rust.
2. One source = one file. To add a launcher later, add sources/gog.rs and register it. Nothing else changes.
3. Real data only. A service returns None or "No data" when a source has nothing. No placeholder values.
4. Cache first. HLTB, SteamDB, artwork go to SQLite with a timestamp. UI reads cache, then refreshes in the background.
5. Secrets in keyring. API keys never go to SQLite or git.
6. Commands are small. Each command does one thing and returns typed data or an error string.

---

## 4. Phase 1 build order (after this design is approved)

1. Tauri 2 + React + Vite scaffold, window with blur, theme CSS.
2. Sidebar + router + empty screens for S1-S12.
3. SQLite schema: games, play_sessions, achievements, profiles, settings, cache.
4. sources/trait + desktop.rs first (simplest real source), then steam.rs, lutris.rs, heroic.rs.
5. Library grid with real detected games + cover art cache.
6. Launch via launcher.rs (no Proton yet), play-time timer (sessions saved to play_sessions).
7. Recap screen from sessions (month / year).
8. Onboarding + Settings + Rescan.

---

## Open points for you

1. Window size on first run: 1280 x 800 (my pick) or smaller?
2. Theme default: dark with moss green accent (matches this page) or follow the desktop theme?
3. Do you want a system tray icon? (my pick: yes)
