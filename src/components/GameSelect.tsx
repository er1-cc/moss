import { useLibrary } from '../stores/library';

interface Props {
  value: string;
  onChange: (id: string) => void;
  label?: string;
}

export default function GameSelect({ value, onChange, label = 'Game' }: Props) {
  const games = useLibrary((s) => s.games);
  return (
    <div className="field">
      <label>{label}</label>
      <select
        className="inp"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        aria-label={label}
      >
        <option value="">Choose a game...</option>
        {games.map((g) => (
          <option key={g.id} value={g.id}>
            {g.name}
          </option>
        ))}
      </select>
    </div>
  );
}
