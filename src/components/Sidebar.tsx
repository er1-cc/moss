import { NavLink } from 'react-router-dom';

export default function Sidebar() {
  return (
    <aside className="sidebar">
      <div className="brand">
        <span className="brand-dot" />
        Moss
      </div>
      <nav>
        <NavLink to="/library">Library</NavLink>
        <NavLink to="/achievements">Achievements</NavLink>
        <NavLink to="/settings">Settings</NavLink>
      </nav>
      <div className="side-foot">
        <span>Phase 2 data</span>
        <span>v0.1.0</span>
      </div>
    </aside>
  );
}
