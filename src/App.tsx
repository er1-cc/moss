import { useEffect } from 'react';
import { Navigate, Route, Routes, useLocation, useNavigate } from 'react-router-dom';
import Sidebar from './components/Sidebar';
import TopBar from './components/TopBar';
import Library from './screens/Library';
import GameDetail from './screens/GameDetail';
import Recap from './screens/Recap';
import Settings from './screens/Settings';
import Onboarding from './screens/Onboarding';
import Placeholder from './screens/Placeholder';
import Achievements from './screens/Achievements';
import { useSettings } from './stores/settings';

export default function App() {
  const load = useSettings((s) => s.load);
  const loaded = useSettings((s) => s.loaded);
  const onboarded = useSettings((s) => s.settings.onboarded);
  const location = useLocation();
  const navigate = useNavigate();

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    if (loaded && !onboarded && location.pathname !== '/welcome') {
      navigate('/welcome', { replace: true });
    }
  }, [loaded, onboarded, location.pathname, navigate]);

  if (location.pathname === '/welcome') {
    return (
      <Routes>
        <Route path="/welcome" element={<Onboarding />} />
      </Routes>
    );
  }

  return (
    <div className="app">
      <Sidebar />
      <div className="content">
        <TopBar />
        <div className="page">
          <Routes>
            <Route path="/" element={<Library />} />
            <Route path="/game/:id" element={<GameDetail />} />
            <Route path="/recap" element={<Recap />} />
            <Route path="/achievements" element={<Achievements />} />
            <Route
              path="/proton"
              element={
                <Placeholder
                  title="Proton / Wine"
                  phase="Phase 3"
                  points={[
                    'Install Proton-GE and UMU with a progress bar',
                    'Default runner and per-game Proton version',
                    'Prefix tools: open folder, install DLL, winecfg, delete prefix',
                  ]}
                />
              }
            />
            <Route
              path="/controllers"
              element={
                <Placeholder
                  title="Controllers"
                  phase="Phase 3"
                  points={[
                    'DualSense (DS4) style and Xbox style virtual pads (uinput)',
                    'Remap buttons, dead-zone sliders, vibration strength',
                    'One profile per game plus a default profile',
                  ]}
                />
              }
            />
            <Route
              path="/overlay"
              element={
                <Placeholder
                  title="Overlay"
                  phase="Phase 3"
                  points={[
                    'Toggles: FPS, frame time, CPU / GPU, temps, VRAM, clock, battery',
                    'Position, scale, opacity, font and accent colour',
                    'Writes a per-game MangoHud config',
                  ]}
                />
              }
            />
            <Route
              path="/performance"
              element={
                <Placeholder
                  title="Performance"
                  phase="Phase 3"
                  points={[
                    'MangoHud config, GameMode, CPU governor, HDR hints, FPS cap',
                    'One profile per game, auto-applied on launch',
                    'Shows the final command line before launch',
                  ]}
                />
              }
            />
            <Route
              path="/cloud"
              element={
                <Placeholder
                  title="Cloud sync"
                  phase="Phase 3"
                  points={[
                    'No Moss account and no Moss server',
                    'Sync saves and library with rclone to your own cloud',
                    'Export and import as JSON, restore in one click',
                  ]}
                />
              }
            />
            <Route path="/settings" element={<Settings />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        </div>
      </div>
    </div>
  );
}
