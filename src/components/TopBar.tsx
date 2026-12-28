import { useLocation, useNavigate } from 'react-router-dom';
import { useLibrary } from '../stores/library';

export default function TopBar() {
  const navigate = useNavigate();
  const location = useLocation();
  const query = useLibrary((s) => s.query);
  const setQuery = useLibrary((s) => s.setQuery);
  const hidden = location.pathname === '/onboarding';

  return (
    <header className="topbar" hidden={hidden}>
      <input
        className="inp search"
        placeholder="Search games"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter') navigate('/library');
        }}
        aria-label="Search games"
      />
      <span className="note" style={{ fontSize: 12, marginLeft: 'auto' }}>
        Local library - online data is cached
      </span>
    </header>
  );
}
