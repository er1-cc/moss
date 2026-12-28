export type Store = 'steam' | 'lutris' | 'heroic' | 'desktop';

export interface Game {
  id: string;
  name: string;
  store: Store;
  app_id: string;
  install_dir: string;
  launch_cmd: string;
  cover_url: string | null;
  play_seconds: number;
  last_played: number | null;
  hidden: boolean;
  favourite: boolean;
}

export interface Settings {
  theme: 'mono' | 'light';
  accent: string;
  blur: boolean;
  density: 'comfortable' | 'compact';
  onboarded: boolean;
}

export interface RecapTop {
  id: string;
  name: string;
  seconds: number;
}

export interface Recap {
  period: string;
  label: string;
  available: boolean;
  total_seconds: number;
  prev_total_seconds: number;
  games_played: number;
  days_played: number;
  top: RecapTop[];
}
