import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import {
  Frame,
  Image,
  LogOut,
  Moon,
  RefreshCw,
  Server,
  Settings,
  Sliders,
  Sun,
  Tv,
} from 'lucide-preact';
import { api, subscribeEvents } from './api/client';
import type {
  ArtworkSummary,
  AuthStatus,
  LangChoice,
  ThemeChoice,
  TvConfig,
  TvDashboardState,
  TvStatus,
} from './api/types';
import { getDict, getInitialLang, saveLang } from './i18n';
import { ArtworkModal, type ModalArtworkItem } from './components/ArtworkModal';
import { GalleryView } from './components/GalleryView';
import { PersonalPhotosView } from './components/PersonalPhotosView';
import { SettingsView } from './components/SettingsView';
import { SystemView } from './components/SystemView';
import { TvManagerModal } from './components/TvManagerModal';

type ViewKey = 'gallery' | 'settings' | 'personal' | 'system';

interface ToastItem {
  id: number;
  message: string;
  type: 'success' | 'error';
}

const THEME_KEY = 'fom_theme';

function getInitialTheme(): ThemeChoice {
  try {
    const saved = localStorage.getItem(THEME_KEY);
    if (saved === 'light' || saved === 'dark' || saved === 'system') return saved;
  } catch {
    // ignore
  }
  return 'system';
}

export function App() {
  const [lang, setLang] = useState<LangChoice>(getInitialLang);
  const [theme, setTheme] = useState<ThemeChoice>(getInitialTheme);
  const [auth, setAuth] = useState<AuthStatus | null>(null);
  const [loginPassword, setLoginPassword] = useState('');
  const [loginError, setLoginError] = useState('');

  const [view, setView] = useState<ViewKey>('gallery');
  const [tvs, setTvs] = useState<TvConfig[]>([]);
  const [selectedTvId, setSelectedTvId] = useState<string | null>(null);
  const [tvState, setTvState] = useState<TvDashboardState | null>(null);
  const [tvStatus, setTvStatus] = useState<TvStatus | null>(null);
  const [tvStatusLoading, setTvStatusLoading] = useState(false);
  const [tvStatusError, setTvStatusError] = useState(false);
  const statusReqRef = useRef(0);
  const [catalog, setCatalog] = useState<ArtworkSummary[]>([]);
  const [tvManagerOpen, setTvManagerOpen] = useState(false);
  const [modalArtwork, setModalArtwork] = useState<ModalArtworkItem | ArtworkSummary | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);

  const t = getDict(lang);

  const pushToast = useCallback((message: string, type: 'success' | 'error' = 'success') => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [...prev, { id, message, type }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((item) => item.id !== id));
    }, 3200);
  }, []);

  // Apply theme attribute
  useEffect(() => {
    if (theme === 'system') {
      document.documentElement.removeAttribute('data-theme');
    } else {
      document.documentElement.setAttribute('data-theme', theme);
    }
    try {
      localStorage.setItem(THEME_KEY, theme);
    } catch {
      // ignore
    }
  }, [theme]);

  const toggleLang = () => {
    const next: LangChoice = lang === 'vi' ? 'en' : 'vi';
    setLang(next);
    saveLang(next);
  };

  const toggleTheme = () => {
    const next: ThemeChoice = theme === 'dark' ? 'light' : 'dark';
    setTheme(next);
  };

  const loadAuth = useCallback(async () => {
    try {
      const status = await api.getAuthStatus();
      setAuth(status);
    } catch {
      setAuth({ enabled: false, authenticated: true });
    }
  }, []);

  const loadTvs = useCallback(async (preferId?: string) => {
    try {
      const list = await api.listTvs();
      setTvs(list);
      setSelectedTvId((prev) => {
        if (preferId && list.some((x) => x.id === preferId)) return preferId;
        if (prev && list.some((x) => x.id === prev)) return prev;
        return list[0]?.id ?? null;
      });
    } catch (err) {
      pushToast(err instanceof Error ? err.message : t.common.error, 'error');
    }
  }, [pushToast, t.common.error]);

  const loadCatalog = useCallback(async () => {
    try {
      const list = await api.getCatalog();
      setCatalog(list);
    } catch {
      // ignore silently
    }
  }, []);

  const loadTvState = useCallback(async (tvId: string) => {
    try {
      const data = await api.getTvState(tvId);
      setTvState(data);
    } catch (err) {
      pushToast(err instanceof Error ? err.message : t.common.error, 'error');
    }
  }, [pushToast, t.common.error]);

  const loadTvStatus = useCallback(async (tvId: string) => {
    const reqId = ++statusReqRef.current;
    setTvStatusLoading(true);
    try {
      const st = await api.getTvStatus(tvId);
      if (statusReqRef.current === reqId) {
        setTvStatus(st);
        setTvStatusError(false);
      }
    } catch {
      if (statusReqRef.current === reqId) {
        setTvStatus(null);
        setTvStatusError(true);
      }
    } finally {
      if (statusReqRef.current === reqId) {
        setTvStatusLoading(false);
      }
    }
  }, []);

  useEffect(() => {
    loadAuth();
  }, [loadAuth]);

  const isAllowed = auth && (!auth.enabled || auth.authenticated);

  useEffect(() => {
    if (!isAllowed) return;
    loadTvs();
    loadCatalog();
  }, [isAllowed, loadTvs, loadCatalog]);

  useEffect(() => {
    if (!isAllowed || !selectedTvId) {
      setTvState(null);
      setTvStatus(null);
      setTvStatusError(false);
      return;
    }
    loadTvState(selectedTvId);
    loadTvStatus(selectedTvId);

    const timer = window.setInterval(() => {
      if (document.visibilityState === 'visible') {
        loadTvStatus(selectedTvId);
      }
    }, 30000);
    return () => window.clearInterval(timer);
  }, [isAllowed, selectedTvId, loadTvState, loadTvStatus]);

  // SSE subscription
  useEffect(() => {
    if (!isAllowed) return;
    return subscribeEvents({
      onTvUpdated: (tvId) => {
        if (tvId === selectedTvId) {
          loadTvState(tvId);
          loadTvStatus(tvId);
        }
      },
      onCatalogUpdated: () => {
        loadCatalog();
        if (selectedTvId) loadTvState(selectedTvId);
      },
    });
  }, [isAllowed, selectedTvId, loadTvState, loadTvStatus, loadCatalog]);

  const handleLogin = async (e: Event) => {
    e.preventDefault();
    setLoginError('');
    try {
      await api.login(loginPassword);
      setLoginPassword('');
      await loadAuth();
    } catch {
      setLoginError(t.auth.wrongPassword);
    }
  };

  const handleLogout = async () => {
    await api.logout();
    await loadAuth();
  };

  if (!auth) {
    return <div class="login-screen"><div class="form-hint">{t.common.loading}</div></div>;
  }

  if (auth.enabled && !auth.authenticated) {
    return (
      <div class="login-screen">
        <form class="card login-card stack" onSubmit={handleLogin}>
          <div class="row" style={{ justifyContent: 'center' }}>
            <div class="brand-mark"><Frame size={16} /></div>
            <span class="brand">{t.auth.title}</span>
          </div>
          <div class="form-hint">{t.auth.subtitle}</div>
          <input
            class="input"
            type="password"
            required
            placeholder={t.auth.passwordPlaceholder}
            value={loginPassword}
            onInput={(e) => setLoginPassword((e.target as HTMLInputElement).value)}
          />
          {loginError && <div class="badge badge-danger" style={{ justifyContent: 'center' }}>{loginError}</div>}
          <button type="submit" class="btn btn-primary">{t.auth.submit}</button>
        </form>
      </div>
    );
  }

  const refreshCurrent = () => {
    if (selectedTvId) {
      loadTvState(selectedTvId);
      loadTvStatus(selectedTvId);
    }
  };

  const selectedTv = tvs.find((x) => x.id === selectedTvId) ?? null;

  const statusMeta = (() => {
    if (!selectedTvId) return null;
    if (tvStatusLoading && !tvStatus && !tvStatusError) {
      return { cls: 'checking', label: t.tvStatus.checking };
    }
    if (tvStatusError) {
      return { cls: 'off', label: t.tvStatus.unknown };
    }
    if (tvStatus?.online && tvStatus.art_mode) {
      return { cls: 'art', label: t.tvStatus.artMode };
    }
    if (tvStatus?.online) {
      return { cls: 'on', label: t.tvStatus.tvOn };
    }
    if (tvState?.in_power_off_window) {
      return { cls: 'scheduled', label: t.tvStatus.scheduledOff };
    }
    return { cls: 'off', label: t.tvStatus.offline };
  })();

  const statusTooltip = selectedTv
    ? [
        selectedTv.name,
        selectedTv.ip,
        tvStatus?.model,
        t.tvStatus.clickToRefresh,
      ]
        .filter(Boolean)
        .join(' · ')
    : t.tvStatus.clickToRefresh;

  return (
    <div class="app-shell">
      <header class="app-header">
        <div class="header-inner">
          <div class="brand">
            <span class="brand-mark"><Frame size={16} /></span>
            <span>{t.app.title}</span>
          </div>

          <div class="tv-switcher">
            <select
              class="select select-compact"
              value={selectedTvId ?? ''}
              onChange={(e) => setSelectedTvId((e.target as HTMLSelectElement).value || null)}
            >
              {tvs.length === 0 ? (
                <option value="">{t.nav.noTv}</option>
              ) : (
                tvs.map((tv) => (
                  <option key={tv.id} value={tv.id}>{tv.name}</option>
                ))
              )}
            </select>
            <button class="btn btn-sm" onClick={() => setTvManagerOpen(true)} title={t.nav.manageTvs}>
              <Tv size={14} />
            </button>
          </div>

          <nav class="nav-tabs">
            <button class={`nav-tab ${view === 'gallery' ? 'active' : ''}`} onClick={() => setView('gallery')}>
              <Frame size={15} />
              {t.nav.gallery}
            </button>
            <button class={`nav-tab ${view === 'settings' ? 'active' : ''}`} onClick={() => setView('settings')}>
              <Sliders size={15} />
              {t.nav.settings}
            </button>
            <button class={`nav-tab ${view === 'personal' ? 'active' : ''}`} onClick={() => setView('personal')}>
              <Image size={15} />
              {t.nav.personal}
            </button>
            <button class={`nav-tab ${view === 'system' ? 'active' : ''}`} onClick={() => setView('system')}>
              <Server size={15} />
              {t.nav.system}
            </button>
          </nav>

          <div class="header-controls">
            {statusMeta && selectedTvId && (
              <button
                type="button"
                class={`tv-status-pill ${statusMeta.cls}`}
                onClick={() => loadTvStatus(selectedTvId)}
                disabled={tvStatusLoading}
                title={statusTooltip}
                aria-label={statusMeta.label}
              >
                <span class="tv-status-dot" />
                <span>{statusMeta.label}</span>
                {tvStatusLoading && <RefreshCw size={12} class="spin" />}
              </button>
            )}
            <button class="btn btn-sm" onClick={toggleLang}>{lang.toUpperCase()}</button>
            <button class="btn btn-sm btn-icon" onClick={toggleTheme} aria-label="Theme">
              {theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />}
            </button>
            {auth.enabled && (
              <button class="btn btn-sm btn-icon" onClick={handleLogout} title={t.nav.logout}>
                <LogOut size={15} />
              </button>
            )}
          </div>
        </div>
      </header>

      <main class="main-content">
        {view === 'personal' && <PersonalPhotosView t={t} onToast={pushToast} />}
        {view === 'system' && <SystemView t={t} onToast={pushToast} onAuthChanged={loadAuth} />}

        {(view === 'gallery' || view === 'settings') && (
          !selectedTvId ? (
            <div class="card">
              <div class="empty-state stack" style={{ alignItems: 'center' }}>
                <div>{t.nav.noTv}</div>
                <button class="btn btn-primary" onClick={() => setTvManagerOpen(true)}>
                  <Settings size={15} />
                  {t.nav.manageTvs}
                </button>
              </div>
            </div>
          ) : !tvState ? (
            <div class="card"><div class="empty-state">{t.common.loading}</div></div>
          ) : view === 'gallery' ? (
            <GalleryView
              state={tvState}
              catalog={catalog}
              t={t}
              onRefresh={refreshCurrent}
              onSelectArtwork={(item) => setModalArtwork(item)}
              onToast={pushToast}
            />
          ) : (
            <SettingsView state={tvState} t={t} onRefresh={refreshCurrent} onToast={pushToast} />
          )
        )}
      </main>

      <ArtworkModal
        artwork={modalArtwork}
        frameStyle={tvState?.tv.frame_style ?? 'modern'}
        isQueued={Boolean(modalArtwork && tvState?.queued?.id === modalArtwork.id)}
        t={t}
        onClose={() => setModalArtwork(null)}
        onShowNow={async (id) => {
          if (!selectedTvId) return;
          try {
            await api.showArtwork(selectedTvId, id);
            setModalArtwork(null);
            refreshCurrent();
          } catch (err) {
            pushToast(err instanceof Error ? err.message : t.common.error, 'error');
          }
        }}
        onToggleQueue={async (id, currentlyQueued) => {
          if (!selectedTvId) return;
          try {
            if (currentlyQueued) await api.clearNextArtwork(selectedTvId);
            else await api.showNextArtwork(selectedTvId, id);
            setModalArtwork(null);
            refreshCurrent();
          } catch (err) {
            pushToast(err instanceof Error ? err.message : t.common.error, 'error');
          }
        }}
        onToggleFavorite={async (id, currentlyFav) => {
          if (!selectedTvId) return;
          try {
            if (currentlyFav) await api.unfavoriteArtwork(selectedTvId, id);
            else await api.favoriteArtwork(selectedTvId, id);
            setModalArtwork((prev) => (prev && prev.id === id ? { ...prev, favorite: !currentlyFav } : prev));
            refreshCurrent();
          } catch (err) {
            pushToast(err instanceof Error ? err.message : t.common.error, 'error');
          }
        }}
        onHide={async (id) => {
          if (!selectedTvId) return;
          try {
            await api.hideArtwork(selectedTvId, id);
            setModalArtwork(null);
            refreshCurrent();
          } catch (err) {
            pushToast(err instanceof Error ? err.message : t.common.error, 'error');
          }
        }}
      />

      <TvManagerModal
        open={tvManagerOpen}
        tvs={tvs}
        t={t}
        onClose={() => setTvManagerOpen(false)}
        onChanged={(preferId) => loadTvs(preferId)}
        onToast={pushToast}
      />

      {toasts.length > 0 && (
        <div class="toast-container">
          {toasts.map((item) => (
            <div key={item.id} class={`toast ${item.type}`}>
              {item.message}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
