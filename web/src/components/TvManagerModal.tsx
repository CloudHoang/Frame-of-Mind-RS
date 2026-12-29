import { useState } from 'preact/hooks';
import { Link2, Plus, Radar, Trash2, Tv, X } from 'lucide-preact';
import { api } from '../api/client';
import type { ApiMode, CatalogMode, DiscoveredTv, FrameStyle, TvConfig } from '../api/types';
import { formatStr, type TranslationDict } from '../i18n';

interface TvManagerModalProps {
  open: boolean;
  tvs: TvConfig[];
  t: TranslationDict;
  onClose: () => void;
  onChanged: (selectId?: string) => void;
  onToast: (msg: string, type?: 'success' | 'error') => void;
}

const EMPTY_FORM = {
  name: 'Living Room Frame',
  ip: '',
  port: 8002,
  mac: '',
  api_mode: 'auto' as ApiMode,
  change_time: '08:00:00',
  freezing_c: 5,
  hot_c: 32,
  catalog_mode: 'mixed' as CatalogMode,
  frame_style: 'modern' as FrameStyle,
};

export function TvManagerModal({ open, tvs, t, onClose, onChanged, onToast }: TvManagerModalProps) {
  const [scanning, setScanning] = useState(false);
  const [discovered, setDiscovered] = useState<DiscoveredTv[] | null>(null);
  const [editingId, setEditingId] = useState<string | 'new' | null>(null);
  const [form, setForm] = useState({ ...EMPTY_FORM });
  const [saving, setSaving] = useState(false);
  const [pairingId, setPairingId] = useState<string | null>(null);

  if (!open) return null;

  const handleScan = async () => {
    setScanning(true);
    try {
      const list = await api.discoverTvs();
      setDiscovered(list);
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setScanning(false);
    }
  };

  const startNew = (prefill?: DiscoveredTv) => {
    setEditingId('new');
    setForm({
      ...EMPTY_FORM,
      name: prefill?.name || 'Samsung Frame',
      ip: prefill?.ip || '',
      mac: prefill?.mac || '',
    });
  };

  const startEdit = (tv: TvConfig) => {
    setEditingId(tv.id);
    setForm({
      name: tv.name,
      ip: tv.ip,
      port: tv.port,
      mac: tv.mac ?? '',
      api_mode: tv.api_mode,
      change_time: tv.change_time,
      freezing_c: tv.freezing_c,
      hot_c: tv.hot_c,
      catalog_mode: tv.catalog_mode,
      frame_style: tv.frame_style,
    });
  };

  const handleSave = async (e: Event) => {
    e.preventDefault();
    setSaving(true);
    try {
      if (editingId === 'new') {
        const created = await api.createTv({
          ...form,
          mac: form.mac.trim() || null,
          token: null,
          power_schedule: {
            enabled: false,
            off_time: '23:00',
            on_time: '07:00',
            days: [1, 2, 3, 4, 5, 6, 7],
            wake_on_end: true,
          },
        });
        setEditingId(null);
        onChanged(created.id);
      } else if (editingId) {
        await api.updateTv(editingId, {
          ...form,
          mac: form.mac.trim() || null,
        });
        setEditingId(null);
        onChanged(editingId);
      }
      onToast(t.settings.saved, 'success');
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async (tv: TvConfig) => {
    if (!confirm(formatStr(t.tvManager.deleteConfirm, { name: tv.name }))) return;
    try {
      await api.deleteTv(tv.id);
      onChanged();
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    }
  };

  const handlePair = async (tv: TvConfig) => {
    setPairingId(tv.id);
    try {
      const res = await api.pairTv(tv.id);
      onToast(res.message || (res.ok ? t.tvManager.pairedToken : t.common.error), res.ok ? 'success' : 'error');
      onChanged(tv.id);
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setPairingId(null);
    }
  };

  return (
    <div class="modal-backdrop" onClick={onClose}>
      <div class="modal" style={{ maxWidth: '760px' }} onClick={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h3 class="modal-title">{t.tvManager.title}</h3>
          <button class="btn btn-ghost btn-icon" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div class="modal-body stack">
          {/* Toolbar */}
          <div class="row">
            <button class="btn btn-primary" onClick={() => startNew()}>
              <Plus size={15} />
              {t.tvManager.addTv}
            </button>
            <button class="btn" onClick={handleScan} disabled={scanning}>
              <Radar size={15} />
              {scanning ? t.tvManager.scanning : t.tvManager.scanLan}
            </button>
          </div>

          {/* Discovered */}
          {discovered !== null && (
            <div class="card" style={{ background: 'var(--bg-subtle)' }}>
              <div class="card-body">
                <div class="form-label" style={{ marginBottom: '8px' }}>{t.tvManager.discovered}</div>
                {discovered.length === 0 ? (
                  <div class="form-hint">{t.tvManager.noDiscovered}</div>
                ) : (
                  <div class="stack" style={{ gap: '8px' }}>
                    {discovered.map((d, i) => (
                      <div key={i} class="row" style={{ justifyContent: 'space-between' }}>
                        <div>
                          <strong>{d.name || d.model}</strong>
                          <div class="form-hint">{d.ip} · {d.model} {d.mac ? `· ${d.mac}` : ''}</div>
                        </div>
                        <button class="btn btn-sm btn-primary" onClick={() => startNew(d)}>
                          {t.tvManager.useThis}
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          )}

          {/* Add/Edit Form */}
          {editingId && (
            <form class="card" onSubmit={handleSave}>
              <div class="card-body stack">
                <div class="section-title" style={{ fontSize: '1.05rem' }}>
                  {editingId === 'new' ? t.tvManager.addTv : t.tvManager.editTv}
                </div>
                <div class="form-grid">
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.name}</label>
                    <input class="input" required value={form.name} onInput={(e) => setForm({ ...form, name: (e.target as HTMLInputElement).value })} />
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.ip}</label>
                    <input class="input" required placeholder="192.168.1.50" value={form.ip} onInput={(e) => setForm({ ...form, ip: (e.target as HTMLInputElement).value })} />
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.port}</label>
                    <input class="input" type="number" value={form.port} onInput={(e) => setForm({ ...form, port: Number((e.target as HTMLInputElement).value) || 8002 })} />
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.mac}</label>
                    <input class="input" value={form.mac} onInput={(e) => setForm({ ...form, mac: (e.target as HTMLInputElement).value })} />
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.apiMode}</label>
                    <select class="select" value={form.api_mode} onChange={(e) => setForm({ ...form, api_mode: (e.target as HTMLSelectElement).value as ApiMode })}>
                      <option value="auto">Auto</option>
                      <option value="v4">v4</option>
                      <option value="legacy">Legacy</option>
                    </select>
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.changeTime}</label>
                    <input class="input" value={form.change_time} placeholder="08:00:00" onInput={(e) => setForm({ ...form, change_time: (e.target as HTMLInputElement).value })} />
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.freezingC}</label>
                    <input class="input" type="number" value={form.freezing_c} onInput={(e) => setForm({ ...form, freezing_c: Number((e.target as HTMLInputElement).value) })} />
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.hotC}</label>
                    <input class="input" type="number" value={form.hot_c} onInput={(e) => setForm({ ...form, hot_c: Number((e.target as HTMLInputElement).value) })} />
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.frameStyle}</label>
                    <select class="select" value={form.frame_style} onChange={(e) => setForm({ ...form, frame_style: (e.target as HTMLSelectElement).value as FrameStyle })}>
                      <option value="modern">{t.tvManager.frameModern}</option>
                      <option value="classical">{t.tvManager.frameClassical}</option>
                    </select>
                  </div>
                  <div class="form-group">
                    <label class="form-label">{t.tvManager.catalogMode}</label>
                    <select class="select" value={form.catalog_mode} onChange={(e) => setForm({ ...form, catalog_mode: (e.target as HTMLSelectElement).value as CatalogMode })}>
                      <option value="mixed">{t.tvManager.catalogMixed}</option>
                      <option value="personal_only">{t.tvManager.catalogPersonal}</option>
                      <option value="catalog_only">{t.tvManager.catalogOnly}</option>
                    </select>
                  </div>
                </div>
                <div class="row" style={{ justifyContent: 'flex-end' }}>
                  <button type="button" class="btn" onClick={() => setEditingId(null)}>{t.tvManager.cancel}</button>
                  <button type="submit" class="btn btn-primary" disabled={saving}>{t.tvManager.save}</button>
                </div>
              </div>
            </form>
          )}

          {/* Configured TVs list */}
          {tvs.length === 0 ? (
            <div class="empty-state">{t.nav.noTv}</div>
          ) : (
            <div class="stack" style={{ gap: '10px' }}>
              {tvs.map((tv) => (
                <div key={tv.id} class="card">
                  <div class="card-body row" style={{ justifyContent: 'space-between' }}>
                    <div class="row" style={{ gap: '12px' }}>
                      <Tv size={20} style={{ color: 'var(--accent)' }} />
                      <div>
                        <strong>{tv.name}</strong>
                        <div class="form-hint">
                          {tv.ip}:{tv.port} · API: {tv.api_mode} · {tv.frame_style}
                        </div>
                        <div style={{ marginTop: '4px' }}>
                          <span class={`badge ${tv.token ? 'badge-success' : 'badge-warning'}`}>
                            {tv.token ? t.tvManager.pairedToken : t.tvManager.notPaired}
                          </span>
                        </div>
                      </div>
                    </div>
                    <div class="row">
                      <button
                        class="btn btn-sm"
                        disabled={pairingId === tv.id}
                        onClick={() => handlePair(tv)}
                      >
                        <Link2 size={14} />
                        {pairingId === tv.id ? t.tvManager.pairing : t.tvManager.pairTv}
                      </button>
                      <button class="btn btn-sm" onClick={() => startEdit(tv)}>
                        {t.personal.edit}
                      </button>
                      <button class="btn btn-sm btn-danger" onClick={() => handleDelete(tv)}>
                        <Trash2 size={14} />
                      </button>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
