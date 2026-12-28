import { useEffect, useState } from 'react';
import { getRecap } from '../lib/tauri';
import type { Recap as RecapData } from '../types';

function compare(now: number, prev: number): string {
  if (prev <= 0) return now > 0 ? 'Your first period with play time' : 'No play time in the period before';
  const pct = Math.round(((now - prev) / prev) * 100);
  return `${pct >= 0 ? '+' : ''}${pct}% hours vs the period before`;
}

function hours(seconds: number): string {
  return (seconds / 3600).toFixed(1);
}

function clock(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  if (h > 0) return `${h}h ${m}m`;
  return `${m}m`;
}

export default function Recap() {
  const [month, setMonth] = useState<RecapData | null>(null);
  const [year, setYear] = useState<RecapData | null>(null);
  const [picked, setPicked] = useState<'month' | 'year' | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    Promise.all([getRecap('month'), getRecap('year')])
      .then(([m, y]) => {
        if (!live) return;
        setMonth(m);
        setYear(y);
      })
      .catch((e) => live && setError(String(e)));
    return () => {
      live = false;
    };
  }, []);

  const tabs: RecapData[] = [month, year].filter(
    (r): r is RecapData => r !== null && r.available,
  );
  const active =
    tabs.find((t) => t.period === picked) ?? tabs[0] ?? null;

  return (
    <div>
      <h1>Recap</h1>
      <p className="sub">A new recap arrives after each month and year ends. Real play time only.</p>

      {error && <p className="error">{error}</p>}
      {!month && !year && !error && <div className="panel pad note">Loading recap...</div>}

      {month && year && (
        <>
          {tabs.length > 0 && (
            <div className="recap-tabs">
              {tabs.map((t) => (
                <button
                  key={t.period}
                  className={'recap-tab' + (active?.period === t.period ? ' on' : '')}
                  onClick={() => setPicked(t.period as 'month' | 'year')}
                >
                  {t.period === 'year' ? 'Year in review' : 'Month in review'}
                  <small>{t.label}</small>
                </button>
              ))}
            </div>
          )}

          {!active ? (
            <div className="panel pad">
              <h2>No recap yet</h2>
              <p className="note" style={{ marginTop: 0 }}>
                Your first recap appears here after this month ends. Play games in Moss and come back next month.
              </p>
            </div>
          ) : (
            <div className="replay">
              <div className="replay-head">
                <span className="replay-kicker">Moss Recap</span>
                <h2>{active.period === 'year' ? 'Your Year in Games' : 'Your Month in Games'}</h2>
                <div className="replay-label">{active.label}</div>
              </div>

              <div className="replay-hero">
                <div className="replay-big">
                  {hours(active.total_seconds)}
                  <span>hours played</span>
                </div>
                <div className="replay-cmp">{compare(active.total_seconds, active.prev_total_seconds)}</div>
              </div>

              <div className="replay-grid">
                <div className="replay-tile">
                  <b>{active.games_played}</b>
                  <small>{active.games_played === 1 ? 'game played' : 'games played'}</small>
                </div>
                <div className="replay-tile">
                  <b>{active.days_played}</b>
                  <small>{active.days_played === 1 ? 'day played' : 'days played'}</small>
                </div>
                <div className="replay-tile">
                  <b>{active.top[0] ? active.top[0].name : '-'}</b>
                  <small>your top game</small>
                </div>
                <div className="replay-tile">
                  <b>
                    {active.games_played > 0
                      ? clock(Math.round(active.total_seconds / active.games_played))
                      : '0m'}
                  </b>
                  <small>average per game</small>
                </div>
              </div>

              {active.top.length > 0 && (
                <div className="replay-top">
                  <h3>Most played</h3>
                  {active.top.map((t, i) => {
                    const pct = active.top[0].seconds > 0 ? Math.max(4, Math.round((t.seconds / active.top[0].seconds) * 100)) : 4;
                    return (
                      <div className="replay-row" key={t.id}>
                        <span className="replay-rank">{i + 1}</span>
                        <span className="replay-name">{t.name}</span>
                        <div className="replay-bar">
                          <i style={{ width: `${pct}%` }} />
                        </div>
                        <span className="replay-val">{clock(t.seconds)}</span>
                      </div>
                    );
                  })}
                </div>
              )}

              <div className="replay-foot">
                <span>Moss - local play time, no fake numbers</span>
                <span>{active.label}</span>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}
