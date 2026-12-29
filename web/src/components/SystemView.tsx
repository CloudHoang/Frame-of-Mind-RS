import { useEffect, useState } from 'preact/hooks';
import { RefreshCw, Save, Search, Send } from 'lucide-preact';
import { api } from '../api/client';
import type { SystemConfig, WeatherCityResult } from '../api/types';
import { formatStr, type TranslationDict } from '../i18n';

interface SystemViewProps {
  t: TranslationDict;
  onToast: (msg: string, type?: 'success' | 'error') => void;
  onAuthChanged: () => void;
}

export function SystemView({ t, onToast, onAuthChanged }: SystemViewProps) {
  const [cfg, setCfg] = useState<SystemConfig | null>(null);
  const [password, setPassword] = useState('');
  const [saving, setSaving] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [cityQuery, setCityQuery] = useState('');
  const [cityResults, setCityResults] = useState<WeatherCityResult[]>([]);
  const [testing, setTesting] = useState<'telegram' | 'webhook' | null>(null);

  useEffect(() => {
    api.getSystemConfig()
      .then(setCfg)
      .catch((err) => onToast(err instanceof Error ? err.message : t.common.error, 'error'));
  }, []);

  if (!cfg) {
    return <div class="card"><div class="empty-state">{t.common.loading}</div></div>;
  }

  const handleSave = async (e: Event) => {
    e.preventDefault();
    setSaving(true);
    try {
      const payload: Partial<SystemConfig> = { ...cfg };
      if (password.trim()) {
        payload.auth_password = password.trim();
      }
      const updated = await api.updateSystemConfig(payload);
      setCfg(updated);
      setPassword('');
      onToast(t.system.saved, 'success');
      onAuthChanged();
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setSaving(false);
    }
  };

  const handleRefreshCatalog = async () => {
    setRefreshing(true);
    try {
      const res = await api.refreshCatalog();
      onToast(formatStr(t.system.refreshed, { count: res.count }), 'success');
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setRefreshing(false);
    }
  };

  const handleSearchCity = async () => {
    if (!cityQuery.trim()) return;
    try {
      const list = await api.searchWeatherCity(cityQuery.trim());
      setCityResults(list);
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    }
  };

  const handleTestNotify = async (channel: 'telegram' | 'webhook') => {
    setTesting(channel);
    try {
      const res = await api.testNotification(channel);
      onToast(res.message || (res.ok ? 'OK' : t.common.error), res.ok ? 'success' : 'error');
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setTesting(null);
    }
  };

  return (
    <form class="stack" onSubmit={handleSave}>
      {/* Catalog */}
      <div class="card">
        <div class="card-body stack">
          <div class="section-header" style={{ marginBottom: 0 }}>
            <h2 class="section-title">{t.system.catalogSection}</h2>
            <button type="button" class="btn btn-sm" disabled={refreshing} onClick={handleRefreshCatalog}>
              <RefreshCw size={14} />
              {refreshing ? t.system.refreshing : t.system.refreshCatalog}
            </button>
          </div>
          <div class="form-group">
            <label class="form-label">{t.system.catalogUrl}</label>
            <input
              class="input"
              value={cfg.catalog_url}
              onInput={(e) => setCfg({ ...cfg, catalog_url: (e.target as HTMLInputElement).value })}
            />
          </div>
        </div>
      </div>

      {/* Weather */}
      <div class="card">
        <div class="card-body stack">
          <h2 class="section-title">{t.system.weatherSection}</h2>
          <div class="form-group">
            <label class="form-label">{t.system.weatherProvider}</label>
            <select
              class="select"
              value={cfg.weather.provider}
              onChange={(e) =>
                setCfg({
                  ...cfg,
                  weather: {
                    ...cfg.weather,
                    provider: (e.target as HTMLSelectElement).value as SystemConfig['weather']['provider'],
                  },
                })
              }
            >
              <option value="open_meteo">{t.system.providerOpenMeteo}</option>
              <option value="openweathermap">{t.system.providerOwm}</option>
              <option value="disabled">{t.system.providerDisabled}</option>
            </select>
          </div>

          {cfg.weather.provider === 'open_meteo' && (
            <div class="stack" style={{ gap: '8px' }}>
              <label class="form-label">{t.system.searchCity}</label>
              <div class="row">
                <input
                  class="input"
                  style={{ flex: 1 }}
                  placeholder={t.system.searchPlaceholder}
                  value={cityQuery}
                  onInput={(e) => setCityQuery((e.target as HTMLInputElement).value)}
                />
                <button type="button" class="btn" onClick={handleSearchCity}>
                  <Search size={14} />
                  {t.system.searchBtn}
                </button>
              </div>
              {cityResults.length > 0 && (
                <div class="chips-row">
                  {cityResults.map((c, i) => (
                    <button
                      type="button"
                      key={i}
                      class="chip"
                      onClick={() => {
                        setCfg({
                          ...cfg,
                          weather: {
                            ...cfg.weather,
                            city: c.name,
                            country_code: c.country_code,
                            lat: c.lat,
                            lon: c.lon,
                          },
                        });
                        setCityResults([]);
                      }}
                    >
                      {c.name}{c.admin1 ? `, ${c.admin1}` : ''} ({c.country_code})
                    </button>
                  ))}
                </div>
              )}
            </div>
          )}

          {cfg.weather.provider === 'openweathermap' && (
            <div class="form-group">
              <label class="form-label">{t.system.owmApiKey}</label>
              <input
                class="input"
                type="password"
                value={cfg.weather.owm_api_key}
                onInput={(e) =>
                  setCfg({ ...cfg, weather: { ...cfg.weather, owm_api_key: (e.target as HTMLInputElement).value } })
                }
              />
            </div>
          )}

          <div class="form-grid">
            <div class="form-group">
              <label class="form-label">{t.system.city}</label>
              <input
                class="input"
                value={cfg.weather.city}
                onInput={(e) => setCfg({ ...cfg, weather: { ...cfg.weather, city: (e.target as HTMLInputElement).value } })}
              />
            </div>
            <div class="form-group">
              <label class="form-label">{t.system.countryCode}</label>
              <input
                class="input"
                value={cfg.weather.country_code}
                onInput={(e) =>
                  setCfg({ ...cfg, weather: { ...cfg.weather, country_code: (e.target as HTMLInputElement).value } })
                }
              />
            </div>
            <div class="form-group">
              <label class="form-label">{t.system.lat}</label>
              <input
                class="input"
                type="number"
                step="any"
                value={cfg.weather.lat}
                onInput={(e) =>
                  setCfg({ ...cfg, weather: { ...cfg.weather, lat: Number((e.target as HTMLInputElement).value) || 0 } })
                }
              />
            </div>
            <div class="form-group">
              <label class="form-label">{t.system.lon}</label>
              <input
                class="input"
                type="number"
                step="any"
                value={cfg.weather.lon}
                onInput={(e) =>
                  setCfg({ ...cfg, weather: { ...cfg.weather, lon: Number((e.target as HTMLInputElement).value) || 0 } })
                }
              />
            </div>
          </div>
        </div>
      </div>

      {/* Notifications */}
      <div class="card">
        <div class="card-body stack">
          <h2 class="section-title">{t.system.notifySection}</h2>
          <div class="form-grid">
            <div class="form-group">
              <label class="form-label">{t.system.telegramToken}</label>
              <input
                class="input"
                type="password"
                value={cfg.notifications.telegram_token}
                onInput={(e) =>
                  setCfg({
                    ...cfg,
                    notifications: { ...cfg.notifications, telegram_token: (e.target as HTMLInputElement).value },
                  })
                }
              />
            </div>
            <div class="form-group">
              <label class="form-label">{t.system.telegramChatId}</label>
              <input
                class="input"
                value={cfg.notifications.telegram_chat_id}
                onInput={(e) =>
                  setCfg({
                    ...cfg,
                    notifications: { ...cfg.notifications, telegram_chat_id: (e.target as HTMLInputElement).value },
                  })
                }
              />
            </div>
          </div>
          <div>
            <button
              type="button"
              class="btn btn-sm"
              disabled={testing === 'telegram'}
              onClick={() => handleTestNotify('telegram')}
            >
              <Send size={13} />
              {t.system.testTelegram}
            </button>
          </div>

          <div class="form-grid" style={{ marginTop: '8px' }}>
            <div class="form-group">
              <label class="form-label">{t.system.webhookUrl}</label>
              <input
                class="input"
                value={cfg.notifications.webhook_url}
                onInput={(e) =>
                  setCfg({
                    ...cfg,
                    notifications: { ...cfg.notifications, webhook_url: (e.target as HTMLInputElement).value },
                  })
                }
              />
            </div>
            <div class="form-group">
              <label class="form-label">{t.system.webhookSecret}</label>
              <input
                class="input"
                type="password"
                value={cfg.notifications.webhook_secret}
                onInput={(e) =>
                  setCfg({
                    ...cfg,
                    notifications: { ...cfg.notifications, webhook_secret: (e.target as HTMLInputElement).value },
                  })
                }
              />
            </div>
          </div>
          <div>
            <button
              type="button"
              class="btn btn-sm"
              disabled={testing === 'webhook'}
              onClick={() => handleTestNotify('webhook')}
            >
              <Send size={13} />
              {t.system.testWebhook}
            </button>
          </div>
        </div>
      </div>

      {/* Security */}
      <div class="card">
        <div class="card-body stack">
          <h2 class="section-title">{t.system.authSection}</h2>
          <div class="setting-row" style={{ borderBottom: 'none', padding: 0 }}>
            <div class="setting-title">{t.system.authEnabled}</div>
            <label class="switch">
              <input
                type="checkbox"
                checked={cfg.auth_enabled}
                onChange={(e) => setCfg({ ...cfg, auth_enabled: (e.target as HTMLInputElement).checked })}
              />
              <span class="slider" />
            </label>
          </div>
          <div class="form-group">
            <label class="form-label">{t.system.authPassword}</label>
            <input
              class="input"
              type="password"
              value={password}
              onInput={(e) => setPassword((e.target as HTMLInputElement).value)}
            />
          </div>
        </div>
      </div>

      <div class="row" style={{ justifyContent: 'flex-end' }}>
        <button type="submit" class="btn btn-primary" disabled={saving}>
          <Save size={15} />
          {t.system.saveConfig}
        </button>
      </div>
    </form>
  );
}
