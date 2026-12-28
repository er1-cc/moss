import { useEffect, useState } from 'react';
import { getRecap } from '../lib/tauri';
import { formatHours } from '../lib/format';
import type { Recap as RecapData } from '../types';

function compare(now: number, prev: number): string {
  if (prev <= 0) return now > 0 ? 'First period with play time' : 'No data for the period before';
  const pct = Math.round(((now - prev) / prev) * 100);
  return `${pct >= 0 ? '+' : ''}${pct}% vs the period before`;
}

export default function Recap() {
  const [period, setPeriod] = useState<'month' | 'year'>('month');
  const [data, setData] = useState<RecapData | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    setData(null);
    setError(null);
    getRecap(period)
      .then((d) => live && setData(d))
      .catch((e) => live && setError(String(e)));
    return () => { live = false; };
  }, [period]);

  return (
    <div>
      <h1>Recap</h1>
      <p className="sub">Real play time from your sessions. No fake numbers.</p>

      <div className="chips">
        <button className={'chip' + (period === 'month' ? ' on' : '')} onClick={() => setPeriod('month')}>This month</button>
        <button className={'chip' + (period === 'year' ? ' on' : '')} onClick={() => setPeriod('year')}>This year</button>
      </div>

      {error && <p className="error">{error}</p>}
      {!data && !error && <div className="panel pad note">Loading recap...</div>}

      {data && (
        <>
          <div className="stats">
            <div className="stat">
              <b>{formatHours(data.total_seconds)}</b>
              <small>played - {compare(data.total_seconds, data.prev_total_seconds)}</small>
            </div>
            <div className="stat">
              <b>{data.games_played}</b>
              <small>{data.games_played === 1 ? 'game played' : 'games played'}</small>
            </div>
            <div className="stat">
              <b>{period === 'month' ? new Date().toLocaleString('en', { month: 'long' }) : new Date().getFullYear()}</b>
              <small>current period</small>
            </div>
          </div>

          {data.top.length === 0 ? (
            <div className="panel pad note">
              No sessions this {period} yet. Play a game to start your recap. Moss counts time when a game closes.
            </div>
          ) : (
            <div className="list">
              {data.top.map((t) => (
                <div className="item" key={t.id}>
                  <span>{t.name}</span>
                  <small>{formatHours(t.seconds)}</small>
                </div>
              ))}
            </div>
          )}
          <p className="note" style={{ marginTop: 12 }}>
            Achievements unlocked and a day by day chart come in Phase 2.
          </p>
        </>
      )}
    </div>
  );
}
