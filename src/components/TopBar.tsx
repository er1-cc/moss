import { useT } from '../lib/i18n';
import { useLibrary } from '../stores/library';

export default function TopBar() {
  const t = useT();
  const query = useLibrary((s) => s.query);
  const setQuery = useLibrary((s) => s.setQuery);
  return (
    <header className="topbar">
      <input
        className="search"
        placeholder={t('top.search')}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        aria-label={t('top.search')}
      />
      <span className="note" style={{ fontSize: 12, marginLeft: 'auto' }}>
        {t('top.local')} - {t('top.cached')}
      </span>
    </header>
  );
}
