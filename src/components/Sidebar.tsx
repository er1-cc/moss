import { NavLink } from 'react-router-dom';

const links = [
  ['/', 'Library'],
  ['/recap', 'Recap'],
  ['/achievements', 'Achievements'],
  ['/proton', 'Proton'],
  ['/controllers', 'Controllers'],
  ['/overlay', 'Overlay'],
  ['/performance', 'Performance'],
  ['/cloud', 'Cloud sync'],
  ['/settings', 'Settings'],
] as const;

export default function Sidebar() {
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
          {label}
        </NavLink>
      ))}
      <div className="side-foot">
        Phase 2 data
        <br />
        v0.1.0 - MIT
      </div>
    </aside>
  );
}
