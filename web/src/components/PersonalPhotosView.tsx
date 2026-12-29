import { useEffect, useRef, useState } from 'preact/hooks';
import { ExternalLink, Trash2, Upload } from 'lucide-preact';
import { api } from '../api/client';
import {
  OCCASIONS,
  SEASONS,
  SELECTION_TIERS,
  SUBJECTS,
  WEATHER_CONDITIONS,
  type PersonalPhoto,
} from '../api/types';
import { formatStr, type TranslationDict } from '../i18n';

interface PersonalPhotosViewProps {
  t: TranslationDict;
  onToast: (msg: string, type?: 'success' | 'error') => void;
}

function toggleItem(list: string[], item: string): string[] {
  return list.includes(item) ? list.filter((x) => x !== item) : [...list, item];
}

export function PersonalPhotosView({ t, onToast }: PersonalPhotosViewProps) {
  const [photos, setPhotos] = useState<PersonalPhoto[]>([]);
  const [loading, setLoading] = useState(true);
  const [uploading, setUploading] = useState(false);
  const [dragOver, setDragOver] = useState(false);
  const fileInputRef = useRef<HTMLInputElement>(null);

  const [file, setFile] = useState<File | null>(null);
  const [title, setTitle] = useState('');
  const [artist, setArtist] = useState('');
  const [description, setDescription] = useState('');
  const [fitMode, setFitMode] = useState<'fill' | 'fit'>('fill');
  const [matteColor, setMatteColor] = useState('#f6f4ef');
  const [tier, setTier] = useState('curated');
  const [seasons, setSeasons] = useState<string[]>([]);
  const [weather, setWeather] = useState<string[]>([]);
  const [occasions, setOccasions] = useState<string[]>([]);
  const [subjects, setSubjects] = useState<string[]>([]);

  const load = async () => {
    try {
      const list = await api.listPersonal();
      setPhotos(list);
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    load();
  }, []);

  const handleFilePick = (f: File | null) => {
    setFile(f);
    if (f && !title) {
      setTitle(f.name.replace(/\.[^.]+$/, ''));
    }
  };

  const handleUpload = async (e: Event) => {
    e.preventDefault();
    if (!file) return;
    setUploading(true);
    try {
      const fd = new FormData();
      fd.append('file', file);
      fd.append('title', title.trim() || file.name);
      fd.append('artist', artist.trim());
      fd.append('description', description.trim());
      fd.append('fit_mode', fitMode);
      fd.append('matte_color', matteColor);
      fd.append('tier', tier);
      fd.append('seasons', JSON.stringify(seasons));
      fd.append('weather', JSON.stringify(weather));
      fd.append('occasions', JSON.stringify(occasions));
      fd.append('subjects', JSON.stringify(subjects));

      await api.uploadPersonal(fd);
      setFile(null);
      setTitle('');
      setArtist('');
      setDescription('');
      setSeasons([]);
      setWeather([]);
      setOccasions([]);
      setSubjects([]);
      if (fileInputRef.current) fileInputRef.current.value = '';
      onToast(t.settings.saved, 'success');
      await load();
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    } finally {
      setUploading(false);
    }
  };

  const handleDelete = async (p: PersonalPhoto) => {
    if (!confirm(formatStr(t.personal.deleteConfirm, { title: p.title }))) return;
    try {
      await api.deletePersonal(p.id);
      await load();
    } catch (err) {
      onToast(err instanceof Error ? err.message : t.common.error, 'error');
    }
  };

  return (
    <div class="stack">
      {/* Upload Form */}
      <form class="card" onSubmit={handleUpload}>
        <div class="card-body stack">
          <div>
            <h2 class="section-title">{t.personal.title}</h2>
            <div class="form-hint">{t.personal.subtitle}</div>
            <div class="form-hint" style="margin-top: 6px;">
              {t.personal.sourceHint}{' '}
              <a
                href="https://www.reframed.gallery/"
                target="_blank"
                rel="noopener noreferrer"
                style="display: inline-flex; align-items: center; gap: 4px; color: var(--accent, inherit); text-decoration: underline;"
              >
                reframed.gallery <ExternalLink size={13} />
              </a>
            </div>
          </div>

          <div
            class={`dropzone ${dragOver ? 'dragover' : ''}`}
            onClick={() => fileInputRef.current?.click()}
            onDragOver={(e) => {
              e.preventDefault();
              setDragOver(true);
            }}
            onDragLeave={() => setDragOver(false)}
            onDrop={(e) => {
              e.preventDefault();
              setDragOver(false);
              const f = e.dataTransfer?.files?.[0] ?? null;
              if (f) handleFilePick(f);
            }}
          >
            <Upload size={24} style={{ marginBottom: '6px', color: 'var(--accent)' }} />
            <div>
              {file ? formatStr(t.personal.selectedFile, { name: file.name }) : t.personal.dropzone}
            </div>
            <input
              ref={fileInputRef}
              type="file"
              accept="image/*"
              style={{ display: 'none' }}
              onChange={(e) => handleFilePick((e.target as HTMLInputElement).files?.[0] ?? null)}
            />
          </div>

          <div class="form-grid">
            <div class="form-group">
              <label class="form-label">{t.personal.fieldTitle}</label>
              <input class="input" value={title} onInput={(e) => setTitle((e.target as HTMLInputElement).value)} />
            </div>
            <div class="form-group">
              <label class="form-label">{t.personal.fieldArtist}</label>
              <input class="input" value={artist} onInput={(e) => setArtist((e.target as HTMLInputElement).value)} />
            </div>
            <div class="form-group">
              <label class="form-label">{t.personal.fitMode}</label>
              <select class="select" value={fitMode} onChange={(e) => setFitMode((e.target as HTMLSelectElement).value as 'fill' | 'fit')}>
                <option value="fill">{t.personal.fitFill}</option>
                <option value="fit">{t.personal.fitContain}</option>
              </select>
            </div>
            {fitMode === 'fit' && (
              <div class="form-group">
                <label class="form-label">{t.personal.matteColor}</label>
                <div class="row">
                  <input type="color" value={matteColor} onInput={(e) => setMatteColor((e.target as HTMLInputElement).value)} />
                  <input class="input" value={matteColor} onInput={(e) => setMatteColor((e.target as HTMLInputElement).value)} />
                </div>
              </div>
            )}
            <div class="form-group">
              <label class="form-label">{t.personal.tier}</label>
              <select class="select" value={tier} onChange={(e) => setTier((e.target as HTMLSelectElement).value)}>
                {SELECTION_TIERS.map((tr) => (
                  <option key={tr} value={tr}>{t.tiers[tr]}</option>
                ))}
              </select>
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">{t.personal.fieldDescription}</label>
            <textarea class="textarea" value={description} onInput={(e) => setDescription((e.target as HTMLTextAreaElement).value)} />
          </div>

          <div class="form-group">
            <label class="form-label">{t.settings.tabs.seasons}</label>
            <div class="chips-row">
              {SEASONS.map((s) => (
                <button type="button" key={s} class={`chip ${seasons.includes(s) ? 'active' : ''}`} onClick={() => setSeasons(toggleItem(seasons, s))}>
                  {t.seasons[s]}
                </button>
              ))}
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">{t.settings.tabs.weather}</label>
            <div class="chips-row">
              {WEATHER_CONDITIONS.map((w) => (
                <button type="button" key={w} class={`chip ${weather.includes(w) ? 'active' : ''}`} onClick={() => setWeather(toggleItem(weather, w))}>
                  {t.weather[w]}
                </button>
              ))}
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">{t.settings.tabs.occasions}</label>
            <div class="chips-row">
              {OCCASIONS.map((o) => (
                <button type="button" key={o} class={`chip ${occasions.includes(o) ? 'active' : ''}`} onClick={() => setOccasions(toggleItem(occasions, o))}>
                  {t.occasions[o]}
                </button>
              ))}
            </div>
          </div>

          <div class="form-group">
            <label class="form-label">{t.settings.subjects}</label>
            <div class="chips-row">
              {SUBJECTS.map((sub) => (
                <button type="button" key={sub} class={`chip ${subjects.includes(sub) ? 'active' : ''}`} onClick={() => setSubjects(toggleItem(subjects, sub))}>
                  {t.subjects[sub]}
                </button>
              ))}
            </div>
          </div>

          <div class="row" style={{ justifyContent: 'flex-end' }}>
            <button type="submit" class="btn btn-primary" disabled={!file || uploading}>
              <Upload size={15} />
              {uploading ? t.personal.uploading : t.personal.upload}
            </button>
          </div>
        </div>
      </form>

      {/* Uploaded List */}
      <div class="card">
        <div class="card-body">
          <div class="section-header">
            <h3 class="section-title">{formatStr(t.personal.uploadedList, { count: photos.length })}</h3>
          </div>
          {loading ? (
            <div class="empty-state">{t.common.loading}</div>
          ) : photos.length === 0 ? (
            <div class="empty-state">{t.personal.empty}</div>
          ) : (
            <div class="photos-grid">
              {photos.map((p) => (
                <div key={p.id} class="card photo-card">
                  <img src={p.thumb_url} alt={p.title} loading="lazy" />
                  <div class="photo-card-body">
                    <div class="candidate-title">{p.title}</div>
                    {p.artist && <div class="candidate-artist">{p.artist}</div>}
                    <div class="row" style={{ justifyContent: 'space-between', marginTop: '4px' }}>
                      <span class="badge">{p.fit_mode}</span>
                      <button class="btn btn-sm btn-danger" onClick={() => handleDelete(p)}>
                        <Trash2 size={13} />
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
