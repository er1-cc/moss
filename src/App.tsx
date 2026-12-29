import { useEffect } from 'react';
import { Navigate, Route, Routes, useLocation, useNavigate } from 'react-router-dom';
import Sidebar from './components/Sidebar';
import TopBar from './components/TopBar';
import Library from './screens/Library';
import StoreSearch from './screens/StoreSearch';
import GameDetail from './screens/GameDetail';
import Recap from './screens/Recap';
import Settings from './screens/Settings';
import Onboarding from './screens/Onboarding';
import Achievements from './screens/Achievements';
import Proton from './screens/Proton';
import Controllers from './screens/Controllers';
import Overlay from './screens/Overlay';
import Performance from './screens/Performance';
import Cloud from './screens/Cloud';
import Mods from './screens/Mods';
import Plugins from './screens/Plugins';
import { useSettings } from './stores/settings';
import { useBackdrop } from './stores/backdrop';

export default function App() {
  const load = useSettings((s) => s.load);
  const loaded = useSettings((s) => s.loaded);
  const onboarded = useSettings((s) => s.settings.onboarded);
  const bgUrl = useSettings((s) => s.bgUrl);
  const gameBg = useSettings((s) => s.settings.game_bg);
  const gameCover = useBackdrop((s) => s.cover);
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
      {bgUrl && (
        <div className="bg" aria-hidden="true">
          <div className="bg-img" style={{ backgroundImage: `url("${bgUrl}")` }} />
          <div className="bg-dim" />
        </div>
      )}
      {gameBg && gameCover && (
        <div className="game-bg" aria-hidden="true">
          <div className="game-bg-img" style={{ backgroundImage: `url("${gameCover}")` }} />
          <div className="game-bg-dim" />
        </div>
      )}
      <Sidebar />
      <div className="content">
        <TopBar />
        <div className="page">
          <Routes>
            <Route path="/" element={<Library />} />
            <Route path="/search" element={<StoreSearch />} />
            <Route path="/game/:id" element={<GameDetail />} />
            <Route path="/recap" element={<Recap />} />
            <Route path="/achievements" element={<Achievements />} />
            <Route path="/proton" element={<Proton />} />
            <Route path="/controllers" element={<Controllers />} />
            <Route path="/overlay" element={<Overlay />} />
            <Route path="/performance" element={<Performance />} />
            <Route path="/cloud" element={<Cloud />} />
            <Route path="/mods" element={<Mods />} />
            <Route path="/plugins" element={<Plugins />} />
            <Route path="/settings" element={<Settings />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        </div>
      </div>
    </div>
  );
}
