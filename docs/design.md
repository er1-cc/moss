# Moss - Phase 1 Design

App: Tauri 2 (Rust) + React (TypeScript, Vite). Launchers: Steam, Lutris, Heroic. License: MIT.

Visual mockup: docs/phase1.html

---

## 1. Layout rules

Moss is one window with 3 fixed parts:

```
+----------------------------------------------------------+
|  Sidebar (220px)  |  Top bar (56px)                       |
|  - Library        |  [ search games ]        [status]     |
|  - Recap          +---------------------------------------+
|  - Achievements   |                                       |
|  - Proton         |   Main area (changes per screen)      |
|  - Controllers    |                                       |
|  - Overlay        |                                       |
|  - Performance    |                                       |
|  - Cloud          |                                       |
|  - Settings       |                                       |
+----------------------------------------------------------+
```

- Frosted glass: panels use backdrop-filter: blur(var(--blur)) and a 1px light border.
- Theme: black and white by default (Mono). The user can change the accent colour in Settings > Appearance with a colour picker. The chosen colour is the accent (buttons, active item, highlights). It is saved in settings and applies at once, no restart.
- Accent color: default is white #ffffff (Mono theme). User picks any colour. Light theme is also available.
- Density: Comfortable (default) or Compact.
- Nav: sidebar on desktop. On narrow windows, sidebar becomes a top tab bar.
- States: every screen has Loading, Empty and Error states.
- No fake data: if a source has no data, show "No data". Never show invented values.

---

## 2. Screens

### S1 - First run (Onboarding)
3 steps: Welcome + Scan, Scan result, Appearance (theme + accent colour picker, default white). Done opens Library.

### S2 - Library (home)
- Top bar: search box, filter chips (All, Steam, Lutris, Heroic, Desktop), Rescan.
- Grid: cover cards. Card shows cover art (Steam CDN when Steam), store badge, play time from real sessions, last played, Play button.
- Play time: Moss records every session (start, end). One play_sessions row per launch. Play time is the sum of real sessions.
- Empty state: "No games found" + Scan now.

### S3 - Game detail
Cover, name, source, Play, play time, last played, app ID, install folder, launch command. Phase 2 adds HowLongToBeat and SteamDB stats. Phase 3 adds Proton and profiles.

### S4 - Achievements (Phase 2)
Real data only: Steam Web API + SteamDB. Non-Steam only from real sources.

### S5 - Proton / Wine (Phase 3)
Proton-GE, UMU, prefixes, per-game runner.

### S6 - Controllers (Phase 3)
DualSense (DS4) and Xbox virtual pads, remap, dead-zone, vibration.

### S7 - Overlay (Phase 3)
FPS, frame time, CPU / GPU, temps, clock. MangoHud config per game.

### S8 - Performance (Phase 3)
MangoHud, GameMode, CPU governor, HDR, FPS cap.

### S9 - Cloud sync (Phase 3)
No Moss account and no Moss server. rclone to your own cloud, JSON export / import.

### S10 - Settings
- Appearance: theme (Mono black and white default, Light), accent colour picker (default white), blur, density.
- Library: rescan, counts per source.
- About: version, license.

### S11 - Recap (month and year)
Real sessions only. Month and year totals, games played, compare to previous period, top games. Empty state when no sessions.

---

## 3. File structure (as built in Phase 1 MVP)

```
moss/
├─ package.json, vite.config.ts, tsconfig.json, index.html
├─ src/
│  ├─ main.tsx, App.tsx, types.ts
│  ├─ styles/theme.css
│  ├─ components/ (Sidebar.tsx, TopBar.tsx)
│  ├─ screens/ (Onboarding, Library, GameDetail, Recap, Settings, Placeholder)
│  ├─ stores/ (settings.ts, library.ts)
│  └─ lib/ (tauri.ts, format.ts)
└─ src-tauri/
   ├─ Cargo.toml, build.rs, tauri.conf.json, capabilities/default.json, icons/icon.png
   └─ src/
      ├─ main.rs, lib.rs, models.rs, db.rs, launcher.rs, commands.rs
      └─ sources/ (mod.rs, steam.rs, lutris.rs, heroic.rs, desktop.rs)
```

### Rules

1. UI never runs system commands. React calls invoke("command"). All file and process work is in Rust.
2. One source = one file.
3. Real data only.
4. Secrets in keyring (Phase 2+).
5. Commands are small and return typed data or an error string.

---

## 4. Phase 1 status

Done: Tauri 2 + React scaffold, black and white theme + colour picker, SQLite (games, sessions, settings), detection for Steam / Lutris / Heroic / desktop entries, library grid, game detail, launch, play-time sessions, recap (month / year), onboarding, settings.

Next (Phase 2): HowLongToBeat, SteamDB, SteamGridDB cover art for non-Steam games, search, collections, real achievements, day by day recap chart.
