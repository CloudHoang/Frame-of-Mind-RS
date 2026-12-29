import { useMemo, useState } from 'preact/hooks';
import { AlertTriangle, EyeOff, Heart, RotateCcw, Search, SkipForward, Trash2, X } from 'lucide-preact';
import { api } from '../api/client';
import type { ArtworkSummary, TvDashboardState } from '../api/types';
import { formatStr, type TranslationDict } from '../i18n';
import type { ModalArtworkItem } from './ArtworkModal';

interface GalleryViewProps {
  state: TvDashboardState;
  catalog: ArtworkSummary[];
  t: TranslationDict;
  onRefresh: () => void;
  onSelectArtwork: (item: ModalArtworkItem | ArtworkSummary) => void;
  onToast: (msg: string, type?: 'success' | 'error') => void;
}

function relativeDate(dateStr: string, t: TranslationDict): string {
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  const d = new Date(dateStr + 'T00:00:00');
  const diff = Math.round((today.getTime() - d.getTime()) / 86400000);
  if (diff <= 0) return t.gallery.today;
  if (diff === 1) return t.gallery.yesterday;
  return formatStr(t.gallery.daysAgo, { n: diff });
}

export function GalleryView({ state, catalog, t, onRefresh, onSelectArtwork, onToast }: GalleryViewProps) {
  const [busy, setBusy] = useState(false);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [pickerQuery, setPickerQuery] = useState('');
  const [showAllCandidates, setShowAllCandidates] = useState(false);

  const tvId = state.tv.id;
  const frameStyle = state.tv.frame_style || 'modern';
  const current = state.current;

  const filteredCatalog = useMemo(() => {
    const q = pickerQuery.trim().toLowerCase();
    const list = q
      ? catalog.filter((a) => a.title.toLowerCase().includes(q) || a.artist.toLowerCase().includes(q))
      : catalog;
    return list.slice(0, 40);
  }, [catalog, pickerQuery]);

  const runAction = async (fn: () => Promise<unknown>) => {
    setBusy(true);
    try {
      await fn();
      onRefresh();
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setBusy(false);
    }
  };

  const handleHideCurrent = () => {
    if (!current) return;
    if (!confirm(t.gallery.neverShowConfirm)) return;
    runAction(() => api.hideArtwork(tvId, current.id));
  };

  const handleForgetRecent = () => {
    if (!confirm(t.gallery.forgetRecentConfirm)) return;
    runAction(() => api.forgetRecent(tvId));
  };

  const visibleCandidates = showAllCandidates ? state.candidates : state.candidates.slice(0, 8);
  const recentItems = state.recent.slice(0, 12);

  return (
    <div class="gallery-grid">
      {/* Left Column: Current Artwork */}
      <div class="card">
        {current ? (
          <>
            <div class="artwork-frame-wrap">
              <div class={`picture ${frameStyle}`} onClick={() => onSelectArtwork(current)}>
                <div class="mat">
                  <img src={current.image_url} alt={current.title} />
                </div>
              </div>
            </div>

            <div class="museum-label">
              <div class="label-top">
                <div class="swatches">
                  {current.colors.map((c, i) => (
                    <span key={i} style={{ background: c.hex }} title={c.hex} />
                  ))}
                </div>
                <button
                  class={`star-btn ${current.favorite ? 'active' : ''}`}
                  aria-pressed={current.favorite}
                  aria-label={current.favorite ? t.gallery.unfavorite : t.gallery.favorite}
                  onClick={() =>
                    runAction(() =>
                      current.favorite
                        ? api.unfavoriteArtwork(tvId, current.id)
                        : api.favoriteArtwork(tvId, current.id)
                    )
                  }
                >
                  <Heart size={20} fill={current.favorite ? 'currentColor' : 'none'} />
                </button>
              </div>

              <h1 class="artwork-title">{current.title}</h1>
              <div class="artwork-artist">
                {current.artist}
                {current.artist_life && <span class="artwork-life"> ({current.artist_life})</span>}
              </div>

              {(current.date || current.medium || current.collection) && (
                <div class="artwork-meta">
                  {[current.date, current.medium, current.collection].filter(Boolean).join(' · ')}
                </div>
              )}

              {current.description && <p class="artwork-desc">{current.description}</p>}

              {current.colors.length > 0 && (
                <div class="palette-bar">
                  {current.colors.map((c, i) => (
                    <span key={i} style={{ background: c.hex, flex: c.share || 1 }} title={c.hex} />
                  ))}
                </div>
              )}

              {(current.credit || current.collection_url) && (
                <div class="artwork-credit">
                  {current.collection_url ? (
                    <a href={current.collection_url} target="_blank" rel="noreferrer">
                      {current.credit || current.collection || current.collection_url}
                    </a>
                  ) : (
                    current.credit
                  )}
                </div>
              )}
            </div>
          </>
        ) : (
          <div class="empty-state">{t.gallery.noArtwork}</div>
        )}

        {/* Status Badges */}
        {(state.waiting_for_tv || state.in_power_off_window || state.error || state.manual || state.reason || state.forecast.length > 0) && (
          <div class="badges-row">
            {state.in_power_off_window && <span class="badge badge-warning">{t.gallery.poweredOffBySchedule}</span>}
            {state.waiting_for_tv && <span class="badge badge-warning">{t.gallery.waitingForTv}</span>}
            {state.error && <span class="badge badge-danger">{state.error}</span>}
            {state.manual && <span class="badge badge-accent">{t.gallery.manualSelection}</span>}
            {state.reason && <span class="badge">{state.reason}</span>}
            {state.forecast.map((f, i) => (
              <span key={i} class="badge">{f}</span>
            ))}
          </div>
        )}

        {/* Actions Bar */}
        <div class="actions-bar">
          <button class="btn btn-primary" disabled={busy} onClick={() => runAction(() => api.nextArtwork(tvId))}>
            <SkipForward size={15} />
            {t.gallery.nextArtwork}
          </button>
          <button class="btn" disabled={busy} onClick={() => setPickerOpen((v) => !v)}>
            <Search size={15} />
            {t.gallery.pickArtwork}
          </button>
          {current && (
            <button class="btn btn-danger" disabled={busy} onClick={handleHideCurrent}>
              <EyeOff size={15} />
              {t.gallery.neverShow}
            </button>
          )}
        </div>

        {/* Picker */}
        {pickerOpen && (
          <div class="picker-box">
            <div class="row" style={{ gap: '6px' }}>
              <input
                class="input"
                placeholder={t.gallery.pickSearchPlaceholder}
                value={pickerQuery}
                onInput={(e) => setPickerQuery((e.target as HTMLInputElement).value)}
              />
              <button class="btn btn-ghost btn-icon" onClick={() => setPickerOpen(false)}>
                <X size={16} />
              </button>
            </div>
            <div class="picker-list">
              {filteredCatalog.length === 0 ? (
                <div class="form-hint" style={{ padding: '8px' }}>{t.gallery.pickEmpty}</div>
              ) : (
                filteredCatalog.map((item) => (
                  <button
                    key={item.id}
                    class="picker-item"
                    onClick={() => {
                      onSelectArtwork(item);
                      setPickerOpen(false);
                    }}
                  >
                    <img class="picker-thumb" src={item.thumb_url} alt={item.title} loading="lazy" />
                    <div style={{ minWidth: 0, flex: 1 }}>
                      <div class="candidate-title">{item.title}</div>
                      <div class="candidate-artist">{item.artist}</div>
                    </div>
                  </button>
                ))
              )}
            </div>
          </div>
        )}
      </div>

      {/* Right Column: Up Next & Recently Shown */}
      <div class="gallery-side">
        {/* Up Next */}
        <div class="card">
          <div class="card-body">
            <div class="section-header">
              <h2 class="section-title">{t.gallery.upNext}</h2>
            </div>

            {state.queued && (
              <div class="queued-banner" onClick={() => onSelectArtwork(state.queued!)}>
                <img class="queued-thumb" src={state.queued.thumb_url} alt={state.queued.title} />
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div class="badge badge-accent" style={{ marginBottom: '4px' }}>{t.gallery.queuedNext}</div>
                  <div class="candidate-title">{state.queued.title}</div>
                  <div class="candidate-artist">{state.queued.artist}</div>
                </div>
                <button
                  class="btn btn-sm"
                  onClick={(e) => {
                    e.stopPropagation();
                    runAction(() => api.clearNextArtwork(tvId));
                  }}
                >
                  <Trash2 size={13} />
                </button>
              </div>
            )}

            {state.rules.length > 0 && (
              <div class="form-hint" style={{ marginBottom: '10px' }}>
                <strong>{t.gallery.shapedBy}</strong> {state.rules.join(' · ')}
              </div>
            )}

            {state.few_works_warning && (
              <div class="notice-box row" style={{ gap: '8px', alignItems: 'flex-start' }}>
                <AlertTriangle size={16} style={{ flexShrink: 0, marginTop: '2px' }} />
                <span>{formatStr(t.gallery.fewWorksWarning, { count: state.everyday_works })}</span>
              </div>
            )}

            {visibleCandidates.length === 0 ? (
              <div class="form-hint">{t.gallery.noCandidates}</div>
            ) : (
              <div class="candidate-list">
                {visibleCandidates.map((c) => (
                  <button key={c.id} class="candidate-row" onClick={() => onSelectArtwork(c)}>
                    <img class="candidate-thumb" src={c.thumb_url} alt={c.title} loading="lazy" />
                    <div class="candidate-info">
                      <div class="candidate-title">{c.title}</div>
                      <div class="candidate-artist">{c.artist}</div>
                      <div class="chance-wrap">
                        <div class="chance-bar">
                          <div class="chance-fill" style={{ width: `${Math.max(2, Math.min(100, c.chance))}%` }} />
                        </div>
                        <span class="chance-label">{Math.round(c.chance)}%</span>
                      </div>
                    </div>
                  </button>
                ))}
              </div>
            )}

            {state.candidates.length > 8 && (
              <div style={{ marginTop: '10px', textAlign: 'center' }}>
                <button class="btn btn-sm btn-ghost" onClick={() => setShowAllCandidates((v) => !v)}>
                  {showAllCandidates
                    ? t.gallery.showLess
                    : formatStr(t.gallery.showAll, { count: state.candidates.length })}
                </button>
              </div>
            )}
          </div>
        </div>

        {/* Recently Shown */}
        <div class="card">
          <div class="card-body">
            <div class="section-header">
              <h2 class="section-title">{t.gallery.recentlyShown}</h2>
              {recentItems.length > 0 && (
                <button class="btn btn-sm btn-ghost" disabled={busy} onClick={handleForgetRecent}>
                  <RotateCcw size={13} />
                  {t.gallery.forgetRecent}
                </button>
              )}
            </div>

            {recentItems.length === 0 ? (
              <div class="form-hint">{t.gallery.noRecent}</div>
            ) : (
              <div class="recent-grid">
                {recentItems.map((item) => {
                  const isOnScreen = current?.id === item.id;
                  return (
                    <button key={`${item.id}-${item.shown_on}`} class="recent-card" onClick={() => onSelectArtwork(item)}>
                      <img src={item.thumb_url} alt={item.title} loading="lazy" />
                      {isOnScreen && <span class="on-screen-pill">{t.gallery.onScreen}</span>}
                      <div class="recent-card-meta">
                        <div class="recent-card-title">{item.title}</div>
                        <div class="recent-card-date">{relativeDate(item.shown_on, t)}</div>
                      </div>
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
