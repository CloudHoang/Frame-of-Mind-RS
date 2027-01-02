export type ApiMode = 'auto' | 'v4' | 'legacy';
export type CatalogMode = 'mixed' | 'personal_only' | 'catalog_only';
export type FrameStyle = 'modern' | 'classical';
export type ModeChoice = 'auto' | 'always' | 'never';
export type SelectionTier = 'curated' | 'broad' | 'everything';
export type PaletteChoice = 'any' | 'warm' | 'cool' | 'light' | 'dark';
export type ThemeChoice = 'system' | 'light' | 'dark';
export type LangChoice = 'vi' | 'en';

export interface AuthStatus {
  enabled: boolean;
  authenticated: boolean;
}

export interface PowerScheduleWindow {
  id: string;
  label?: string;
  enabled: boolean;
  off_time: string; // "HH:MM" (VD: "23:00")
  on_time: string;  // "HH:MM" (VD: "07:00")
  days: number[];   // 1=Mon .. 7=Sun
  wake_on_end: boolean;
}

export interface PowerSchedule {
  enabled: boolean;
  off_time: string; // Legacy fallback "HH:MM"
  on_time: string;  // Legacy fallback "HH:MM"
  days: number[];   // Legacy fallback 1=Mon .. 7=Sun
  wake_on_end: boolean;
  windows?: PowerScheduleWindow[];
}

export interface TvConfig {
  id: string;
  name: string;
  ip: string;
  mac?: string | null;
  port: number;
  token?: string | null;
  api_mode: ApiMode;
  change_time: string; // "HH:MM:SS"
  freezing_c: number;
  hot_c: number;
  catalog_mode: CatalogMode;
  frame_style: FrameStyle;
  power_schedule: PowerSchedule;
}

export type CreateTvRequest = Omit<TvConfig, 'id'>;
export type UpdateTvRequest = Partial<CreateTvRequest>;

export interface DiscoveredTv {
  ip: string;
  name: string;
  model: string;
  mac: string;
}

export interface PairTvResponse {
  ok: boolean;
  message: string;
  token?: string;
  api_mode?: string;
}

export interface TvStatus {
  online: boolean;
  art_mode: boolean;
  model?: string;
  api_mode: string;
}

export interface DominantColor {
  hex: string;
  share: number;
}

export interface ArtworkSummary {
  id: string;
  title: string;
  artist: string;
  artist_life?: string | null;
  date?: string | null;
  medium?: string | null;
  collection?: string | null;
  collection_url?: string | null;
  credit?: string | null;
  description?: string | null;
  tier: string;
  favorite: boolean;
  is_personal: boolean;
  colors: DominantColor[];
  seasons: string[];
  weather: string[];
  occasions: string[];
  subjects: string[];
  image_url: string;
  thumb_url: string;
}

export interface CandidateItem {
  id: string;
  title: string;
  artist: string;
  colors: DominantColor[];
  chance: number; // 0..100
  thumb_url: string;
}

export interface RecentItem {
  id: string;
  title: string;
  artist: string;
  shown_on: string; // YYYY-MM-DD
  favorite: boolean;
  colors: DominantColor[];
  thumb_url: string;
}

export interface TvSettings {
  season_mode: boolean;
  weather_mode: boolean;
  seasons: Record<string, ModeChoice>;
  weather: Record<string, ModeChoice>;
  repeat_days: number;
  allow_nudity: boolean;
  allow_violence: boolean;
  allow_religious: boolean;
  allow_mythology: boolean;
  occasions: Record<string, boolean>;
  occasion_nudity: boolean;
  occasion_violence: boolean;
  occasion_religious: boolean;
  selection: SelectionTier;
  palette: PaletteChoice;
  subjects: Record<string, boolean>;
}

export interface TvDashboardState {
  tv: TvConfig;
  current?: ArtworkSummary | null;
  shown_on?: string | null;
  manual: boolean;
  reason: string;
  forecast: string[];
  rotation: boolean;
  waiting_for_tv: boolean;
  in_power_off_window: boolean;
  error?: string | null;
  catalogue_size: number;
  everyday_works: number;
  few_works_warning: boolean;
  rules: string[];
  queued?: ArtworkSummary | null;
  candidates: CandidateItem[];
  recent: RecentItem[];
  settings: TvSettings;
}

export interface PatchSettingsRequest {
  rotation?: boolean;
  settings?: Partial<TvSettings>;
  tv?: Partial<TvConfig>;
}

export interface PersonalPhoto {
  id: string;
  title: string;
  artist: string;
  description?: string | null;
  fit_mode: 'fill' | 'fit';
  matte_color: string;
  tier: string;
  seasons: string[];
  weather: string[];
  occasions: string[];
  subjects: string[];
  image_url: string;
  thumb_url: string;
  created_at?: string;
}

export interface SystemConfig {
  language: LangChoice;
  theme: ThemeChoice;
  catalog_url: string;
  auth_enabled: boolean;
  auth_password?: string;
  weather: {
    provider: 'open_meteo' | 'openweathermap' | 'disabled';
    city: string;
    country_code: string;
    lat: number;
    lon: number;
    owm_api_key: string;
  };
  notifications: {
    telegram_token: string;
    telegram_chat_id: string;
    webhook_url: string;
    webhook_secret: string;
  };
}

export interface WeatherCityResult {
  name: string;
  country: string;
  country_code: string;
  lat: number;
  lon: number;
  admin1?: string;
}

export const SEASONS = ['spring', 'summer', 'autumn', 'winter'] as const;

export const WEATHER_CONDITIONS = [
  'clear',
  'partly_cloudy',
  'cloudy',
  'fog',
  'rain',
  'storm',
  'snow',
  'windy',
  'hot',
  'freezing',
] as const;

export const OCCASIONS = [
  'christmas',
  'easter',
  'new_year',
  'valentines',
  'halloween',
  'lunar_new_year',
  'midsummer',
  'winter_solstice',
  'tet',
  'mid_autumn',
  'vn_national_day',
] as const;

export const SUBJECTS = ['landscape', 'portrait', 'still_life', 'abstract'] as const;
export const SELECTION_TIERS: SelectionTier[] = ['curated', 'broad', 'everything'];
export const PALETTES: PaletteChoice[] = ['any', 'warm', 'cool', 'light', 'dark'];
