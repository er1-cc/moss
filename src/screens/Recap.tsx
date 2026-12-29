import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { getRecapFull } from '../lib/recapApi';
import { useT } from '../lib/i18n';
import { formatDate } from '../lib/format';
import type { RecapDetail as RecapData } from '../lib/recapApi';

const MONTHS = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];

const MONTHS_SHORT = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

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
  const t = useT();
  const [period, setPeriod] = useState<'month' | 'year'>('month');
  const [offset, setOffset] = useState(0);
  const [data, setData] = useState<RecapData | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    setError(null);
    getRecapFull(period, offset)
      .then((r) => live && setData(r))
      .catch((e) => live && setError(String(e)));
    return () => {
      live = false;
    };
  }, [period, offset]);

  function compare(now: number, prev: number): string {
    if (prev <= 0) return t(now > 0 ? 'Your first period with play time' : 'No play time in the period before');
    const pct = Math.round(((now - prev) / prev) * 100);
    return `${pct >= 0 ? '+' : ''}${pct}%${t(' hours vs the period before')}`;
  }

  function periodLabel(d: RecapData): string {
    if (d.period === 'year') return `${d.year}`;
    const name = MONTHS[(d.month || 1) - 1] ?? '';
    return `${t(name)} ${d.year}`;
  }

  function tick(d: RecapData, label: string): string {
    if (d.period === 'year') {
      const m = Number(label);
      return t(MONTHS_SHORT[(m || 1) - 1] ?? '');
    }
    return label;
  }

  const chartMax = data ? Math.max(1, ...data.chart.map((c) => c.seconds)) : 1;
  const hasChart = data ? data.chart.some((c) => c.seconds > 0) : false;

  return (
    <div>
      <style>{`
.recap-nav{display:flex;align-items:center;gap:12px;margin-bottom:16px}
.recap-nav b{min-width:140px;text-align:center;font-size:14px}
.recap-chart{display:flex;align-items:flex-end;gap:3px;height:120px}
.recap-col{flex:1;min-width:0;display:flex;flex-direction:column;align-items:center;gap:4px;height:100%}
.recap-bar-wrap{flex:1;width:100%;display:flex;align-items:flex-end;border-radius:4px;background:var(--panel)}
.recap-bar-wrap i{display:block;width:100%;border-radius:4px;background:var(--accent)}
.recap-col small{font-size:9px;color:var(--muted);white-space:nowrap;overflow:hidden;max-width:100%}
.recap-unlocks{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:8px}
.recap-unlock{display:flex;align-items:center;gap:10px;padding:8px 10px;border-radius:12px;border:1px solid var(--line);background:var(--panel);text-decoration:none;color:inherit}
.recap-unlock:hover{border-color:var(--accent)}
.recap-unlock img,.recap-unlock-icon{width:40px;height:40px;border-radius:8px;object-fit:cover;flex:0 0 auto;display:flex;align-items:center;justify-content:center;background:var(--panel-strong);color:var(--muted)}
.recap-unlock-main{min-width:0;display:flex;flex-direction:column}
.recap-unlock-main b{font-size:12px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.recap-unlock-main small{font-size:11px;color:var(--muted);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
`}</style>
      <h1>{t('Recap')}</h1>
      <p className="sub">{t('A new recap arrives after each month and year ends. Real play time only.')}</p>

      {error && <p className="error">{error}</p>}

      <div className="recap-tabs">
        <button
          className={'recap-tab' + (period === 'month' ? ' on' : '')}
          onClick={() => {
            setPeriod('month');
            setOffset(0);
          }}
        >
          {t('Month in review')}
        </button>
        <button
          className={'recap-tab' + (period === 'year' ? ' on' : '')}
          onClick={() => {
            setPeriod('year');
            setOffset(0);
          }}
        >
          {t('Year in review')}
        </button>
      </div>

      {data && (
        <div className="recap-nav">
          <button
            className="btn small"
            aria-label={t('Previous period')}
            title={t('Previous period')}
            onClick={() => setOffset(offset + 1)}
          >
            &#8592;
          </button>
          <b>{periodLabel(data)}</b>
          <button
            className="btn small"
            aria-label={t('Next period')}
            title={t('Next period')}
            disabled={offset === 0}
            onClick={() => setOffset(Math.max(0, offset - 1))}
          >
            &#8594;
          </button>
        </div>
      )}

      {!data && !error && <div className="panel pad note">{t('Loading recap...')}</div>}

      {data && !data.available && (
        <div className="panel pad">
          <h2>{t('No recap yet')}</h2>
          <p className="note" style={{ marginTop: 0 }}>
            {t('Your first recap appears here after this month ends. Play games in Moss and come back next month.')}
          </p>
        </div>
      )}

      {data && data.available && (
        <div className="replay">
          <div className="replay-head">
            <span className="replay-kicker">Moss Recap</span>
            <h2>{t(data.period === 'year' ? 'Your Year in Games' : 'Your Month in Games')}</h2>
            <div className="replay-label">{periodLabel(data)}</div>
          </div>

          <div className="replay-hero">
            <div className="replay-big">
              {hours(data.total_seconds)}
              <span>{t('hours played')}</span>
            </div>
            <div className="replay-cmp">{compare(data.total_seconds, data.prev_total_seconds)}</div>
          </div>

          <div className="replay-grid">
            <div className="replay-tile">
              <b>{data.games_played}</b>
              <small>{t(data.games_played === 1 ? 'game played' : 'games played')}</small>
            </div>
            <div className="replay-tile">
              <b>{data.days_played}</b>
              <small>{t(data.days_played === 1 ? 'day played' : 'days played')}</small>
            </div>
            <div className="replay-tile">
              <b>{data.top[0] ? data.top[0].name : '-'}</b>
              <small>{t('your top game')}</small>
            </div>
            <div className="replay-tile">
              <b>
                {data.games_played > 0
                  ? clock(Math.round(data.total_seconds / data.games_played))
                  : '0m'}
              </b>
              <small>{t('average per game')}</small>
            </div>
            <div className="replay-tile">
              <b>{data.achievements_unlocked}</b>
              <small>{t('achievements unlocked')}</small>
            </div>
            <div className="replay-tile">
              <b>{data.new_games}</b>
              <small>{t('new games added')}</small>
            </div>
          </div>

          <div className="replay-top">
            <h3>{t(data.period === 'year' ? 'Play time per month' : 'Play time per day')}</h3>
            {!hasChart ? (
              <p className="note" style={{ margin: 0 }}>
                {t('No data yet')}
              </p>
            ) : (
              <div className="recap-chart" role="img" aria-label={t('Play time')}>
                {data.chart.map((c) => (
                  <div
                    className="recap-col"
                    key={c.label}
                    title={`${tick(data, c.label)}: ${clock(c.seconds)}`}
                  >
                    <div className="recap-bar-wrap">
                      {c.seconds > 0 && (
                        <i style={{ height: `${Math.max(4, Math.round((c.seconds / chartMax) * 100))}%` }} />
                      )}
                    </div>
                    {(data.period === 'year' || data.chart.length <= 12 || Number(c.label) % 5 === 1) && (
                      <small>{tick(data, c.label)}</small>
                    )}
                  </div>
                ))}
              </div>
            )}
          </div>

          {data.top.length > 0 && (
            <div className="replay-top">
              <h3>{t('Most played')}</h3>
              {data.top.map((row, i) => {
                const pct = data.top[0].seconds > 0 ? Math.max(4, Math.round((row.seconds / data.top[0].seconds) * 100)) : 4;
                return (
                  <div className="replay-row" key={row.id}>
                    <span className="replay-rank">{i + 1}</span>
                    <span className="replay-name">{row.name}</span>
                    <div className="replay-bar">
                      <i style={{ width: `${pct}%` }} />
                    </div>
                    <span className="replay-val">{clock(row.seconds)}</span>
                  </div>
                );
              })}
            </div>
          )}

          {data.unlocks.length > 0 && (
            <div className="replay-top">
              <h3>{t('Latest achievements unlocked')}</h3>
              <div className="recap-unlocks">
                {data.unlocks.map((u) => (
                  <Link
                    className="recap-unlock"
                    key={`${u.game_id}-${u.title}-${u.unlocked_at}`}
                    to={`/game/${encodeURIComponent(u.game_id)}?tab=achievements`}
                  >
                    {u.icon_url ? (
                      <img
                        src={u.icon_url}
                        alt=""
                        loading="lazy"
                        onError={(e) => {
                          e.currentTarget.style.display = 'none';
                        }}
                      />
                    ) : (
                      <span className="recap-unlock-icon">★</span>
                    )}
                    <span className="recap-unlock-main">
                      <b>{u.title}</b>
                      <small>
                        {u.game_name} - {formatDate(u.unlocked_at)}
                      </small>
                    </span>
                  </Link>
                ))}
              </div>
            </div>
          )}

          <div className="replay-foot">
            <span>{t('Moss - local play time, no fake numbers')}</span>
            <span>{periodLabel(data)}</span>
          </div>
        </div>
      )}
    </div>
  );
}
