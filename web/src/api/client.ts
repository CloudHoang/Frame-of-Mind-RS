import type {
  ArtworkSummary,
  AuthStatus,
  CreateTvRequest,
  DiscoveredTv,
  PairTvResponse,
  PatchSettingsRequest,
  PersonalPhoto,
  SystemConfig,
  TvConfig,
  TvDashboardState,
  TvStatus,
  UpdateTvRequest,
  WeatherCityResult,
} from './types';

async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    credentials: 'same-origin',
    ...init,
    headers: {
      ...(init?.body instanceof FormData ? {} : { 'Content-Type': 'application/json' }),
      ...(init?.headers ?? {}),
    },
  });

  if (!res.ok) {
    let message = `HTTP ${res.status}`;
    try {
      const data = await res.json();
      if (data?.error) message = data.error;
      else if (data?.message) message = data.message;
    } catch {
      // ignore json parse error
    }
    throw new Error(message);
  }

  return res.json() as Promise<T>;
}

export const api = {
  // Auth
  getAuthStatus: () => request<AuthStatus>('/api/auth/status'),
  login: (password: string) =>
    request<{ ok: boolean }>('/api/auth/login', {
      method: 'POST',
      body: JSON.stringify({ password }),
    }),
  logout: () =>
    request<{ ok: boolean }>('/api/auth/logout', {
      method: 'POST',
    }),

  // TVs
  listTvs: () => request<TvConfig[]>('/api/tvs'),
  createTv: (body: CreateTvRequest) =>
    request<TvConfig>('/api/tvs', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateTv: (id: string, body: UpdateTvRequest) =>
    request<TvConfig>(`/api/tvs/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: JSON.stringify(body),
    }),
  deleteTv: (id: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(id)}`, {
      method: 'DELETE',
    }),
  discoverTvs: () => request<DiscoveredTv[]>('/api/tvs/discover'),
  pairTv: (id: string) =>
    request<PairTvResponse>(`/api/tvs/${encodeURIComponent(id)}/pair`, {
      method: 'POST',
    }),
  getTvStatus: (id: string) => request<TvStatus>(`/api/tvs/${encodeURIComponent(id)}/status`),
  getTvState: (id: string) => request<TvDashboardState>(`/api/tvs/${encodeURIComponent(id)}/state`),

  // TV Actions
  nextArtwork: (tvId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/next`, { method: 'POST' }),
  showArtwork: (tvId: string, artworkId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/show`, {
      method: 'POST',
      body: JSON.stringify({ artwork_id: artworkId }),
    }),
  hideArtwork: (tvId: string, artworkId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/hide`, {
      method: 'POST',
      body: JSON.stringify({ artwork_id: artworkId }),
    }),
  favoriteArtwork: (tvId: string, artworkId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/favorite`, {
      method: 'POST',
      body: JSON.stringify({ artwork_id: artworkId }),
    }),
  unfavoriteArtwork: (tvId: string, artworkId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/unfavorite`, {
      method: 'POST',
      body: JSON.stringify({ artwork_id: artworkId }),
    }),
  showNextArtwork: (tvId: string, artworkId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/show-next`, {
      method: 'POST',
      body: JSON.stringify({ artwork_id: artworkId }),
    }),
  clearNextArtwork: (tvId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/clear-next`, {
      method: 'POST',
    }),
  forgetRecent: (tvId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/forget-recent`, {
      method: 'POST',
    }),
  powerOffTv: (tvId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/power-off`, {
      method: 'POST',
    }),
  wakeTv: (tvId: string) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/actions/wake`, {
      method: 'POST',
    }),

  // Settings
  patchSettings: (tvId: string, body: PatchSettingsRequest) =>
    request<{ ok: boolean }>(`/api/tvs/${encodeURIComponent(tvId)}/settings`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),

  // Catalog
  getCatalog: () => request<ArtworkSummary[]>('/api/catalog'),
  refreshCatalog: () =>
    request<{ ok: boolean; count: number }>('/api/catalog/refresh', {
      method: 'POST',
    }),

  // Personal Photos
  listPersonal: () => request<PersonalPhoto[]>('/api/personal'),
  uploadPersonal: (formData: FormData) =>
    request<PersonalPhoto>('/api/personal', {
      method: 'POST',
      body: formData,
    }),
  updatePersonal: (id: string, body: Partial<PersonalPhoto>) =>
    request<PersonalPhoto>(`/api/personal/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: JSON.stringify(body),
    }),
  deletePersonal: (id: string) =>
    request<{ ok: boolean }>(`/api/personal/${encodeURIComponent(id)}`, {
      method: 'DELETE',
    }),

  // System & Notifications
  getSystemConfig: () => request<SystemConfig>('/api/system/config'),
  updateSystemConfig: (body: Partial<SystemConfig>) =>
    request<SystemConfig>('/api/system/config', {
      method: 'PUT',
      body: JSON.stringify(body),
    }),
  searchWeatherCity: (q: string) =>
    request<WeatherCityResult[]>(`/api/weather/search?q=${encodeURIComponent(q)}`),
  testNotification: (channel: 'telegram' | 'webhook') =>
    request<{ ok: boolean; message: string }>('/api/notify/test', {
      method: 'POST',
      body: JSON.stringify({ channel }),
    }),
};

export function subscribeEvents(handlers: {
  onTvUpdated?: (tvId: string) => void;
  onCatalogUpdated?: () => void;
}): () => void {
  const es = new EventSource('/api/events');

  es.addEventListener('tv_updated', (e) => {
    try {
      const data = JSON.parse((e as MessageEvent).data);
      if (data?.tv_id && handlers.onTvUpdated) handlers.onTvUpdated(data.tv_id);
    } catch {
      // ignore malformed event
    }
  });

  es.addEventListener('catalog_updated', () => {
    if (handlers.onCatalogUpdated) handlers.onCatalogUpdated();
  });

  return () => es.close();
}
