import { useLibrary } from '../stores/library';

export default function TopBar() {
  const query = useLibrary((s) => s.query);
  const setQuery = useLibrary((s) => s.setQuery);
  return (
    <header className="topbar">
      <input
        className="search"
        placeholder="Search games... (Ctrl+K)"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        aria-label="Search games"
      />
      <span className="note" style={{ fontSize: 12, marginLeft: 'auto' }}>
        Local library - online data is cached
      </span>
    </header>
  );
}
