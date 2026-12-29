import { useState } from 'preact/hooks';
import { AlertTriangle, Moon, Power, Sun } from 'lucide-preact';
import { api } from '../api/client';
import {
  OCCASIONS,
  PALETTES,
  SEASONS,
  SELECTION_TIERS,
  SUBJECTS,
  WEATHER_CONDITIONS,
  type ModeChoice,
  type PaletteChoice,
  type PowerSchedule,
  type SelectionTier,
  type TvConfig,
  type TvDashboardState,
  type TvSettings,
} from '../api/types';
import type { TranslationDict } from '../i18n';

interface SettingsViewProps {
  state: TvDashboardState;
  t: TranslationDict;
  onRefresh: () => void;
  onToast: (msg: string, type?: 'success' | 'error') => void;
}

type SettingsTab = 'general' | 'occasions' | 'seasons' | 'weather';

export function SettingsView({ state, t, onRefresh, onToast }: SettingsViewProps) {
  const [tab, setTab] = useState<SettingsTab>('general');
  const [powerBusy, setPowerBusy] = useState(false);
  const tvId = state.tv.id;
  const s = state.settings;
  const ps: PowerSchedule = state.tv.power_schedule ?? {
    enabled: false,
    off_time: '23:00',
    on_time: '07:00',
    days: [1, 2, 3, 4, 5, 6, 7],
    wake_on_end: true,
  };

  const patch = async (payload: { rotation?: boolean; settings?: Partial<TvSettings>; tv?: Partial<TvConfig> }) => {
    try {
      await api.patchSettings(tvId, payload);
      onToast(t.settings.saved, 'success');
      onRefresh();
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    }
  };

  const patchPowerSchedule = (partial: Partial<PowerSchedule>) => {
    patch({ tv: { power_schedule: { ...ps, ...partial } } });
  };

  const toggleDay = (day: number) => {
    const exists = ps.days.includes(day);
    const nextDays = exists
      ? ps.days.filter((d) => d !== day)
      : [...ps.days, day].sort((a, b) => a - b);
    patchPowerSchedule({ days: nextDays });
  };

  const runPowerAction = async (action: 'off' | 'wake') => {
    setPowerBusy(true);
    try {
      if (action === 'off') {
        await api.powerOffTv(tvId);
        onToast(t.settings.powerSchedule.powerOffSent, 'success');
      } else {
        await api.wakeTv(tvId);
        onToast(t.settings.powerSchedule.wakeSent, 'success');
      }
      onRefresh();
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setPowerBusy(false);
    }
  };

  return (
    <div class="card">
      <div class="card-body">
        <div class="sub-tabs">
          {(['general', 'occasions', 'seasons', 'weather'] as SettingsTab[]).map((k) => (
            <button key={k} class={`sub-tab ${tab === k ? 'active' : ''}`} onClick={() => setTab(k)}>
              {t.settings.tabs[k]}
            </button>
          ))}
        </div>

        {tab === 'general' && (
          <div>
            <div class="setting-row">
              <div class="setting-info">
                <div class="setting-title">{t.settings.rotation}</div>
                <div class="setting-desc">{t.settings.rotationDesc}</div>
              </div>
              <label class="switch">
                <input
                  type="checkbox"
                  checked={state.rotation}
                  onChange={(e) => patch({ rotation: (e.target as HTMLInputElement).checked })}
                />
                <span class="slider" />
              </label>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <div class="setting-title">{t.settings.selection}</div>
              </div>
              <select
                class="select select-compact"
                value={s.selection}
                onChange={(e) => patch({ settings: { selection: (e.target as HTMLSelectElement).value as SelectionTier } })}
              >
                {SELECTION_TIERS.map((tier) => (
                  <option key={tier} value={tier}>{t.tiers[tier]}</option>
                ))}
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <div class="setting-title">{t.settings.palette}</div>
              </div>
              <select
                class="select select-compact"
                value={s.palette}
                onChange={(e) => patch({ settings: { palette: (e.target as HTMLSelectElement).value as PaletteChoice } })}
              >
                {PALETTES.map((p) => (
                  <option key={p} value={p}>{t.palettes[p]}</option>
                ))}
              </select>
            </div>

            <div class="setting-row" style={{ alignItems: 'flex-start', flexDirection: 'column' }}>
              <div class="setting-title">{t.settings.subjects}</div>
              <div class="chips-row">
                {SUBJECTS.map((subj) => {
                  const active = s.subjects[subj] !== false;
                  return (
                    <button
                      key={subj}
                      type="button"
                      class={`chip ${active ? 'active' : ''}`}
                      onClick={() => patch({ settings: { subjects: { ...s.subjects, [subj]: !active } } })}
                    >
                      {t.subjects[subj]}
                    </button>
                  );
                })}
              </div>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <div class="setting-title">{t.settings.repeatDays}</div>
                <div class="setting-desc">{t.settings.repeatDaysDesc}</div>
              </div>
              <input
                class="input"
                type="number"
                min={0}
                max={365}
                style={{ width: '92px' }}
                value={s.repeat_days}
                onChange={(e) => patch({ settings: { repeat_days: Math.max(0, Number((e.target as HTMLInputElement).value) || 0) } })}
              />
            </div>

            <div style={{ marginTop: '16px' }}>
              <div class="form-label" style={{ marginBottom: '6px' }}>{t.settings.contentFilters}</div>
              {(
                [
                  ['allow_nudity', t.settings.allowNudity],
                  ['allow_violence', t.settings.allowViolence],
                  ['allow_religious', t.settings.allowReligious],
                  ['allow_mythology', t.settings.allowMythology],
                ] as const
              ).map(([key, label]) => (
                <div key={key} class="setting-row">
                  <div class="setting-title">{label}</div>
                  <label class="switch">
                    <input
                      type="checkbox"
                      checked={Boolean(s[key])}
                      onChange={(e) => patch({ settings: { [key]: (e.target as HTMLInputElement).checked } })}
                    />
                    <span class="slider" />
                  </label>
                </div>
              ))}
            </div>

            <div class="card" style={{ marginTop: '20px' }}>
              <div class="card-body">
                <div class="setting-row" style={{ paddingTop: 0 }}>
                  <div class="setting-info">
                    <div class="setting-title" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                      <Moon size={16} />
                      <span>{t.settings.powerSchedule.title}</span>
                    </div>
                    <div class="setting-desc">{t.settings.powerSchedule.desc}</div>
                  </div>
                  <label class="switch" aria-label={t.settings.powerSchedule.enabled}>
                    <input
                      type="checkbox"
                      checked={ps.enabled}
                      onChange={(e) => patchPowerSchedule({ enabled: (e.target as HTMLInputElement).checked })}
                    />
                    <span class="slider" />
                  </label>
                </div>

                <div class="form-grid" style={{ marginTop: '12px' }}>
                  <div class="form-group">
                    <label class="form-label" for="ps-off-time">{t.settings.powerSchedule.offTime}</label>
                    <input
                      id="ps-off-time"
                      class="input"
                      type="time"
                      value={ps.off_time}
                      onChange={(e) => patchPowerSchedule({ off_time: (e.target as HTMLInputElement).value })}
                    />
                  </div>
                  <div class="form-group">
                    <label class="form-label" for="ps-on-time">{t.settings.powerSchedule.onTime}</label>
                    <input
                      id="ps-on-time"
                      class="input"
                      type="time"
                      value={ps.on_time}
                      onChange={(e) => patchPowerSchedule({ on_time: (e.target as HTMLInputElement).value })}
                    />
                  </div>
                </div>

                <div class="form-group" style={{ marginTop: '12px' }}>
                  <div class="form-label">{t.settings.powerSchedule.days}</div>
                  <div class="chips-row">
                    {[1, 2, 3, 4, 5, 6, 7].map((day, idx) => {
                      const active = ps.days.includes(day);
                      return (
                        <button
                          key={day}
                          type="button"
                          class={`chip ${active ? 'active' : ''}`}
                          onClick={() => toggleDay(day)}
                        >
                          {t.settings.powerSchedule.dayLabels[idx]}
                        </button>
                      );
                    })}
                  </div>
                </div>

                <label class="setting-row" style={{ cursor: 'pointer', marginTop: '8px' }}>
                  <div class="setting-title" style={{ fontSize: '0.9rem' }}>
                    {t.settings.powerSchedule.wakeOnEnd}
                  </div>
                  <input
                    type="checkbox"
                    checked={ps.wake_on_end}
                    onChange={(e) => patchPowerSchedule({ wake_on_end: (e.target as HTMLInputElement).checked })}
                  />
                </label>

                {!state.tv.mac && (
                  <div class="notice-box row" style={{ gap: '8px', alignItems: 'flex-start', marginTop: '10px' }}>
                    <AlertTriangle size={16} style={{ flexShrink: 0, marginTop: '2px' }} />
                    <span>{t.settings.powerSchedule.macWarning}</span>
                  </div>
                )}

                <div class="row" style={{ gap: '8px', flexWrap: 'wrap', marginTop: '14px' }}>
                  <button
                    type="button"
                    class="btn btn-danger"
                    disabled={powerBusy}
                    onClick={() => runPowerAction('off')}
                  >
                    <Power size={15} />
                    {t.settings.powerSchedule.powerOffNow}
                  </button>
                  <button
                    type="button"
                    class="btn"
                    disabled={powerBusy}
                    onClick={() => runPowerAction('wake')}
                  >
                    <Sun size={15} />
                    {t.settings.powerSchedule.wakeNow}
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}

        {tab === 'occasions' && (
          <div>
            {OCCASIONS.map((occ) => {
              const checked = s.occasions[occ] !== false;
              return (
                <div key={occ} class="setting-row">
                  <div class="setting-title">{t.occasions[occ]}</div>
                  <label class="switch">
                    <input
                      type="checkbox"
                      checked={checked}
                      onChange={(e) =>
                        patch({ settings: { occasions: { ...s.occasions, [occ]: (e.target as HTMLInputElement).checked } } })
                      }
                    />
                    <span class="slider" />
                  </label>
                </div>
              );
            })}

            <div style={{ marginTop: '18px' }}>
              <div class="form-label" style={{ marginBottom: '6px' }}>{t.settings.occasionOverrides}</div>
              {(
                [
                  ['occasion_nudity', t.settings.occasionNudity],
                  ['occasion_violence', t.settings.occasionViolence],
                  ['occasion_religious', t.settings.occasionReligious],
                ] as const
              ).map(([key, label]) => (
                <div key={key} class="setting-row">
                  <div class="setting-title">{label}</div>
                  <label class="switch">
                    <input
                      type="checkbox"
                      checked={Boolean(s[key])}
                      onChange={(e) => patch({ settings: { [key]: (e.target as HTMLInputElement).checked } })}
                    />
                    <span class="slider" />
                  </label>
                </div>
              ))}
            </div>
          </div>
        )}

        {tab === 'seasons' && (
          <div>
            <div class="setting-row">
              <div class="setting-info">
                <div class="setting-title">{t.settings.seasonMode}</div>
                <div class="setting-desc">{t.settings.seasonModeDesc}</div>
              </div>
              <label class="switch">
                <input
                  type="checkbox"
                  checked={s.season_mode}
                  onChange={(e) => patch({ settings: { season_mode: (e.target as HTMLInputElement).checked } })}
                />
                <span class="slider" />
              </label>
            </div>

            {SEASONS.map((season) => (
              <div key={season} class="setting-row">
                <div class="setting-title">{t.seasons[season]}</div>
                <select
                  class="select select-compact"
                  value={s.seasons[season] ?? 'auto'}
                  onChange={(e) =>
                    patch({
                      settings: {
                        seasons: { ...s.seasons, [season]: (e.target as HTMLSelectElement).value as ModeChoice },
                      },
                    })
                  }
                >
                  <option value="auto">{t.settings.modeAuto}</option>
                  <option value="always">{t.settings.modeAlways}</option>
                  <option value="never">{t.settings.modeNever}</option>
                </select>
              </div>
            ))}
          </div>
        )}

        {tab === 'weather' && (
          <div>
            <div class="setting-row">
              <div class="setting-info">
                <div class="setting-title">{t.settings.weatherMode}</div>
                <div class="setting-desc">{t.settings.weatherModeDesc}</div>
              </div>
              <label class="switch">
                <input
                  type="checkbox"
                  checked={s.weather_mode}
                  onChange={(e) => patch({ settings: { weather_mode: (e.target as HTMLInputElement).checked } })}
                />
                <span class="slider" />
              </label>
            </div>

            {WEATHER_CONDITIONS.map((cond) => (
              <div key={cond} class="setting-row">
                <div class="setting-title">{t.weather[cond]}</div>
                <select
                  class="select select-compact"
                  value={s.weather[cond] ?? 'auto'}
                  onChange={(e) =>
                    patch({
                      settings: {
                        weather: { ...s.weather, [cond]: (e.target as HTMLSelectElement).value as ModeChoice },
                      },
                    })
                  }
                >
                  <option value="auto">{t.settings.modeAuto}</option>
                  <option value="always">{t.settings.modeAlways}</option>
                  <option value="never">{t.settings.modeNever}</option>
                </select>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
