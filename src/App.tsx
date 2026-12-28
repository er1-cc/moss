import { useEffect } from 'react';
import { Navigate, Route, Routes } from 'react-router-dom';
import Sidebar from './components/Sidebar';
import TopBar from './components/TopBar';
import Library from './screens/Library';
import GameDetail from './screens/GameDetail';
import Settings from './screens/Settings';
import Achievements from './screens/Achievements';
import Onboarding from './screens/Onboarding';
import { api, isTauri } from './lib/tauri';
import { useLibrary } from './stores/library';
import type { Settings as SettingsType } from './types';

function applySettings(s: SettingsType) {
  const root = document.documentElement;
  root.dataset.theme = s.theme;
  root.style.setProperty('--accent', s.accent);
  root.dataset.blur = s.blur ? 'on' : 'off';
}

export default function App() {
  const load = useLibrary((s) => s.load);
  const loaded = useLibrary((s) => s.loaded);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const s = await api.getSettings();
        if (cancelled) return;
        applySettings(s);
        if (!s.onboarded && !isTauri) {
          document.documentElement.dataset.onboarded = 'true';
          return;
        }
        try {
          const existing = await api.listGames();
          if (cancelled) return;
          if (existing.length === 0 && !s.onboarded) {
            window.location.replace('/onboarding');
            return;
          }
        } catch {
          // The list command may not be ready yet; the main app still loads.
        }
      } catch {
        // Settings are optional until the user saves them.
      }
      if (!loaded) void load();
    })();
    return () => {
      cancelled = true;
    };
  }, [load, loaded]);

  return (
    <div className="app-shell">
      <Sidebar />
      <div className="main">
        <div className="ambient" />
        <div className="content">
          <TopBar />
          <Routes>
            <Route path="/" element={<Navigate to="/library" replace />} />
            <Route path="/library" element={<Library />} />
            <Route path="/game/:id" element={<GameDetail />} />
            <Route path="/achievements" element={<Achievements />} />
            <Route path="/settings" element={<Settings />} />
            <Route path="/onboarding" element={<Onboarding />} />
            <Route path="*" element={<Navigate to="/library" replace />} />
          </Routes>
        </div>
      </div>
    </div>
  );
}
