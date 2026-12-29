import { NavLink } from 'react-router-dom';
import { useT } from '../lib/i18n';

const links = [
  ['/', 'nav.library'],
  ['/search', 'nav.search'],
  ['/recap', 'nav.recap'],
  ['/achievements', 'nav.achievements'],
  ['/proton', 'nav.proton'],
  ['/controllers', 'nav.controllers'],
  ['/overlay', 'nav.overlay'],
  ['/performance', 'nav.performance'],
  ['/cloud', 'nav.cloud'],
  ['/mods', 'nav.mods'],
  ['/plugins', 'nav.plugins'],
  ['/settings', 'nav.settings'],
] as const;

export default function Sidebar() {
  const t = useT();
  return (
    <aside className="sidebar">
      <div className="brand">moss</div>
      {links.map(([to, label]) => (
        <NavLink
          key={to}
          to={to}
          end={to === '/'}
          className={({ isActive }) => 'navlink' + (isActive ? ' active' : '')}
        >
          {t(label)}
        </NavLink>
      ))}
      <div className="side-foot">
        Phases 1-4
        <br />
        v0.1.0 - MIT
      </div>
    </aside>
  );
}
