interface Props {
  title: string;
  phase: string;
  points: string[];
}

export default function Placeholder({ title, phase, points }: Props) {
  return (
    <div>
      <h1>{title}</h1>
      <p className="sub">Planned - {phase}</p>
      <div className="panel pad">
        <ul style={{ margin: 0, paddingLeft: 18, lineHeight: 1.9 }}>
          {points.map((p) => (
            <li key={p}>{p}</li>
          ))}
        </ul>
        <p className="note" style={{ marginBottom: 0 }}>
          This screen is a stub in the Phase 1 MVP. No fake data is shown.
        </p>
      </div>
    </div>
  );
}
