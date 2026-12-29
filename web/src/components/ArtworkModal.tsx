import { EyeOff, Heart, Play, SkipForward, X } from 'lucide-preact';
import type { ArtworkSummary, DominantColor, FrameStyle } from '../api/types';
import { formatStr, type TranslationDict } from '../i18n';

export interface ModalArtworkItem {
  id: string;
  title: string;
  artist: string;
  thumb_url: string;
  image_url?: string;
  colors?: DominantColor[];
  favorite?: boolean;
  chance?: number;
  artist_life?: string | null;
  date?: string | null;
  medium?: string | null;
  collection?: string | null;
  description?: string | null;
}

interface ArtworkModalProps {
  artwork: ModalArtworkItem | ArtworkSummary | null;
  frameStyle: FrameStyle;
  isQueued: boolean;
  t: TranslationDict;
  onClose: () => void;
  onShowNow: (id: string) => void;
  onToggleQueue: (id: string, currentlyQueued: boolean) => void;
  onToggleFavorite: (id: string, currentlyFav: boolean) => void;
  onHide: (id: string) => void;
}

export function ArtworkModal({
  artwork,
  frameStyle,
  isQueued,
  t,
  onClose,
  onShowNow,
  onToggleQueue,
  onToggleFavorite,
  onHide,
}: ArtworkModalProps) {
  if (!artwork) return null;

  const imgSrc = ('image_url' in artwork && artwork.image_url) ? artwork.image_url : artwork.thumb_url;
  const fav = Boolean(artwork.favorite);
  const chance = 'chance' in artwork ? artwork.chance : undefined;
  const artistLife = 'artist_life' in artwork ? artwork.artist_life : null;
  const date = 'date' in artwork ? artwork.date : null;
  const medium = 'medium' in artwork ? artwork.medium : null;
  const collection = 'collection' in artwork ? artwork.collection : null;
  const description = 'description' in artwork ? artwork.description : null;
  const colors = artwork.colors ?? [];

  const handleHide = () => {
    if (confirm(t.gallery.neverShowConfirm)) {
      onHide(artwork.id);
    }
  };

  return (
    <div class="modal-backdrop" onClick={onClose}>
      <div class="modal" onClick={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h3 class="modal-title">{artwork.title}</h3>
          <button class="btn btn-ghost btn-icon" onClick={onClose} aria-label={t.modal.close}>
            <X size={18} />
          </button>
        </div>

        <div class="modal-body">
          <div style={{ marginBottom: '16px' }}>
            <div class={`picture ${frameStyle}`}>
              <div class="mat">
                <img src={imgSrc} alt={artwork.title} />
              </div>
            </div>
          </div>

          {colors.length > 0 && (
            <div class="palette-bar" style={{ marginBottom: '14px' }}>
              {colors.map((c, i) => (
                <span key={i} style={{ background: c.hex, flex: c.share || 1 }} title={c.hex} />
              ))}
            </div>
          )}

          <div class="artwork-artist">
            {artwork.artist}
            {artistLife && <span class="artwork-life"> ({artistLife})</span>}
          </div>

          {(date || medium || collection) && (
            <div class="artwork-meta" style={{ marginTop: '4px' }}>
              {[date, medium, collection].filter(Boolean).join(' · ')}
            </div>
          )}

          {typeof chance === 'number' && (
            <div style={{ marginTop: '10px' }}>
              <span class="badge badge-accent">{formatStr(t.modal.chance, { n: Math.round(chance) })}</span>
            </div>
          )}

          {description && <p class="artwork-desc">{description}</p>}
        </div>

        <div class="modal-footer">
          <button class="btn btn-danger" onClick={handleHide}>
            <EyeOff size={15} />
            {t.gallery.neverShow}
          </button>
          <button class="btn" onClick={() => onToggleFavorite(artwork.id, fav)}>
            <Heart size={15} fill={fav ? 'currentColor' : 'none'} style={{ color: fav ? 'var(--star)' : undefined }} />
            {fav ? t.gallery.unfavorite : t.gallery.favorite}
          </button>
          <button class="btn" onClick={() => onToggleQueue(artwork.id, isQueued)}>
            <SkipForward size={15} />
            {isQueued ? t.modal.dontShowNext : t.modal.showNext}
          </button>
          <button class="btn btn-primary" onClick={() => onShowNow(artwork.id)}>
            <Play size={15} />
            {t.modal.showNow}
          </button>
        </div>
      </div>
    </div>
  );
}
