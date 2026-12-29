import { invoke } from '@tauri-apps/api/core';
import { inTauri } from './tauri';

export interface RecapTop {
  id: string;
  name: string;
  seconds: number;
}

export interface RecapPoint {
  label: string;
  seconds: number;
}

export interface RecapUnlock {
  game_id: string;
  game_name: string;
  title: string;
  icon_url: string;
  unlocked_at: number;
}

export interface RecapDetail {
  period: string;
  offset: number;
  year: number;
  month: number;
  label: string;
  available: boolean;
  total_seconds: number;
  prev_total_seconds: number;
  games_played: number;
  days_played: number;
  achievements_unlocked: number;
  new_games: number;
  top: RecapTop[];
  chart: RecapPoint[];
  unlocks: RecapUnlock[];
}

export async function getRecapFull(period: 'month' | 'year', offset = 0): Promise<RecapDetail> {
  if (!inTauri) {
    return {
      period,
      offset,
      year: 0,
      month: 0,
      label: '',
      available: false,
      total_seconds: 0,
      prev_total_seconds: 0,
      games_played: 0,
      days_played: 0,
      achievements_unlocked: 0,
      new_games: 0,
      top: [],
      chart: [],
      unlocks: [],
    };
  }
  return invoke<RecapDetail>('get_recap_ext', { period, offset });
}
