/*
 * Frame of Mind card: the work on screen with a museum-style label.
 * Registered by the integration itself; add it as "Frame of Mind" in the card picker,
 * or in YAML as `type: custom:frame-of-mind-card`.
 */
const TAG = "frame-of-mind-card";
const DOMAIN = "frame_of_mind";

const STYLE = `
  :host { display: block; }
  ha-card { overflow: hidden; }
  .frame { display: flex; flex-direction: column; }
  .side .frame { flex-direction: row; }
  .side .picture { flex: 0 0 58%; }
  .picture { position: relative; background: #111; cursor: pointer; }
  .picture img { display: block; width: 100%; aspect-ratio: 16 / 9; object-fit: cover; }
  .side .picture img { height: 100%; aspect-ratio: auto; }
  .palette { display: flex; height: 6px; }
  .side .palette { position: absolute; left: 0; right: 0; bottom: 0; }
  .palette span { flex: 1; }
  .label { padding: 16px 18px 18px; display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .title { margin: 0; font-family: "Iowan Old Style", "Palatino Linotype", Palatino, Georgia, serif;
           font-style: italic; font-weight: 500; font-size: 1.45em; line-height: 1.2; color: var(--primary-text-color); }
  .artist { font-weight: 600; color: var(--primary-text-color); }
  .life { font-weight: 400; color: var(--secondary-text-color); }
  .meta { color: var(--secondary-text-color); font-size: 0.92em; }
  .description { margin: 6px 0 0; line-height: 1.5; color: var(--primary-text-color); }
  .credit { margin-top: 4px; font-size: 0.8em; color: var(--secondary-text-color); }
  .credit a { color: inherit; }
  .empty { padding: 24px 18px; color: var(--secondary-text-color); }
  .top { display: flex; align-items: center; gap: 8px; min-height: 14px; }
  .top .swatches, .top .spacer { flex: 1; }
  .star { all: unset; cursor: pointer; display: grid; place-items: center; width: 36px; height: 36px; margin: -10px -10px -10px 0;
          border-radius: 50%; color: var(--secondary-text-color); }
  .star:hover { background: rgba(127, 127, 127, 0.12); }
  .star:focus-visible { outline: 2px solid var(--primary-color, #03a9f4); }
  .star[aria-pressed="true"] { color: var(--frame-of-mind-star-color, #e0a526); }
  .star svg { width: 22px; height: 22px; fill: currentColor; }

  /* Framed: the picture hangs on the card like a painting on a wall. */
  .framed .picture { background: none; margin: 18px 18px 4px; }
  .side.framed .picture { margin: 18px 4px 18px 18px; align-self: center; }
  .framed .picture img { height: auto; aspect-ratio: 16 / 9; }
  .swatches { display: flex; gap: 5px; margin-bottom: 2px; }
  .swatches span { width: 14px; height: 14px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.18); }

  /* Modern: a slim black frame with a wide white mat. */
  .framed .picture.modern { padding: 9px; background: #1b1b1b;
            box-shadow: 0 1px 0 rgba(255, 255, 255, 0.08) inset, 0 0 0 1px rgba(255, 255, 255, 0.1), 0 10px 22px rgba(0, 0, 0, 0.35), 0 2px 5px rgba(0, 0, 0, 0.25); }
  .modern .mat { padding: 7%; background: #f6f4ef; box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.18); }
  .modern img { box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.12), 0 1px 3px rgba(0, 0, 0, 0.25); }

  /* Classical: a gilded moulding with a dark inner sight edge. */
  .framed .picture.classical { padding: 16px; border-radius: 2px;
               background:
                 repeating-linear-gradient(45deg, rgba(255, 255, 255, 0.05) 0 2px, rgba(0, 0, 0, 0.05) 2px 4px),
                 linear-gradient(135deg, #6f4f12 0%, #e4c672 18%, #a27a26 36%, #f2dc91 52%, #9a7222 70%, #e0c06a 85%, #6a4b10 100%);
               box-shadow: inset 0 0 0 1px #4a340a, inset 0 0 0 4px #caa64c, inset 0 0 0 5px #5c420e,
                           inset 0 0 10px 6px rgba(80, 52, 8, 0.45), 0 12px 24px rgba(0, 0, 0, 0.45), 0 3px 6px rgba(0, 0, 0, 0.3); }
  .classical .mat { padding: 5px; background: linear-gradient(135deg, #3a2a10, #7a5a1e 50%, #2e200b);
                    box-shadow: 0 0 0 1px #2b1d06, inset 0 0 0 1px rgba(255, 230, 160, 0.35); }
  .classical img { box-shadow: inset 0 0 8px rgba(0, 0, 0, 0.5); }
`;

class FrameOfMindCard extends HTMLElement {
  static getStubConfig(hass) {
    return { entity: findArtworkSensor(hass) ?? "" };
  }

  static getConfigForm() {
    return {
      schema: [
        { name: "entity", required: true, selector: { entity: { domain: "sensor", integration: DOMAIN } } },
        {
          name: "layout",
          selector: {
            select: {
              mode: "dropdown",
              options: [
                { value: "stacked", label: "Picture above the label" },
                { value: "side", label: "Picture beside the label" },
              ],
            },
          },
        },
        {
          name: "frame",
          selector: {
            select: {
              mode: "dropdown",
              options: [
                { value: "none", label: "No frame" },
                { value: "modern", label: "Modern: black frame with a white mat" },
                { value: "classical", label: "Classical: gilded frame" },
              ],
            },
          },
        },
        {
          type: "grid",
          name: "",
          schema: [
            { name: "show_description", selector: { boolean: {} } },
            { name: "show_palette", selector: { boolean: {} } },
            { name: "show_credit", selector: { boolean: {} } },
            { name: "show_favorite", selector: { boolean: {} } },
          ],
        },
      ],
      computeLabel: (s) =>
        ({
          entity: "Artwork sensor",
          layout: "Layout",
          frame: "Frame",
          show_description: "Description",
          show_palette: "Colour strip",
          show_credit: "Collection and credit",
          show_favorite: "Favourite button",
        })[s.name],
    };
  }

  setConfig(config) {
    this._config = {
      layout: "stacked",
      frame: "none",
      show_description: true,
      show_palette: true,
      show_credit: false,
      show_favorite: true,
      ...config,
    };
    this._key = null;
    if (!this.shadowRoot) this.attachShadow({ mode: "open" });
    this._render();
  }

  set hass(hass) {
    this._hass = hass;
    const id = this._config?.entity || findArtworkSensor(hass);
    const state = id ? hass.states[id] : undefined;
    const key = state
      ? `${state.last_changed}|${state.attributes.artwork_id}|${state.attributes.entity_picture}|${state.attributes.favorite}`
      : "none";
    if (key !== this._key) {
      this._key = key;
      this._entity = id;
      this._render();
    }
  }

  getCardSize() {
    return this._config?.show_description === false ? 6 : 9;
  }

  getGridOptions() {
    return { columns: 12, min_columns: 6, rows: "auto" };
  }

  _render() {
    if (!this.shadowRoot || !this._config) return;
    const root = this.shadowRoot;
    root.innerHTML = "";
    const style = document.createElement("style");
    style.textContent = STYLE;
    root.append(style);

    const card = document.createElement("ha-card");
    const frameStyle = ["modern", "classical"].includes(this._config.frame) ? this._config.frame : null;
    if (this._config.layout === "side") card.classList.add("side");
    if (frameStyle) card.classList.add("framed");
    root.append(card);

    const state = this._entity && this._hass ? this._hass.states[this._entity] : undefined;
    const a = state?.attributes ?? {};
    if (!state || !a.artwork_id) {
      card.append(el("div", "empty", state ? "No artwork is on screen yet." : "Choose the Frame of Mind artwork sensor."));
      return;
    }

    const frame = el("div", "frame");
    card.append(frame);

    const picture = el("div", "picture");
    picture.title = "Show details";
    picture.addEventListener("click", () => this._moreInfo());
    if (frameStyle) picture.classList.add(frameStyle);
    if (a.entity_picture) {
      const img = document.createElement("img");
      img.src = this._hass.hassUrl ? this._hass.hassUrl(a.entity_picture) : a.entity_picture;
      img.alt = a.artist ? `${a.title}, by ${a.artist}` : a.title ?? "";
      img.loading = "lazy";
      if (frameStyle) {
        const mat = el("div", "mat");
        mat.append(img);
        picture.append(mat);
      } else {
        picture.append(img);
      }
    }
    const colors = this._config.show_palette && Array.isArray(a.colors) ? a.colors.filter((c) => /^#[0-9a-f]{6}$/i.test(c)) : [];
    // Unframed, the colours run as a strip along the picture; framed, as small swatches on the label.
    const palette = el("div", frameStyle ? "swatches" : "palette");
    for (const color of colors) {
      const swatch = document.createElement("span");
      swatch.style.background = color;
      palette.append(swatch);
    }
    if (colors.length && !frameStyle) picture.append(palette);
    frame.append(picture);

    const label = el("div", "label");
    const top = el("div", "top");
    top.append(colors.length && frameStyle ? palette : el("span", "spacer"));
    if (this._config.show_favorite) top.append(this._star(a));
    if (top.childElementCount > 1 || (colors.length && frameStyle)) label.append(top);
    label.append(el("h2", "title", a.title ?? state.state));
    if (a.artist) {
      const artist = el("div", "artist", a.artist);
      if (a.artist_life) artist.append(" ", el("span", "life", `(${a.artist_life})`));
      label.append(artist);
    }
    const meta = [a.date, a.medium].filter(Boolean).join(" · ");
    if (meta) label.append(el("div", "meta", meta));
    if (this._config.show_description && a.description) label.append(el("p", "description", a.description));
    if (this._config.show_credit && (a.collection || a.credit)) {
      // The credit line often already names the collection; then it is shown alone.
      const text = a.credit && (!a.collection || a.credit.includes(a.collection)) ? a.credit : [a.collection, a.credit].filter(Boolean).join(". ");
      const credit = el("div", "credit");
      if (a.collection_url && /^https?:\/\//.test(a.collection_url)) {
        const link = el("a", "", text);
        link.href = a.collection_url;
        link.target = "_blank";
        link.rel = "noreferrer";
        credit.append(link);
      } else {
        credit.append(text);
      }
      label.append(credit);
    }
    frame.append(label);
  }

  _star(a) {
    const on = Boolean(a.favorite);
    const button = el("button", "star");
    button.type = "button";
    button.setAttribute("aria-pressed", String(on));
    button.title = on ? "Remove from favourites" : "Add to favourites: chosen twice as often";
    button.setAttribute("aria-label", button.title);
    const path = on
      ? "M12,17.27L18.18,21L16.54,13.97L22,9.24L14.81,8.62L12,2L9.19,8.62L2,9.24L7.45,13.97L5.82,21L12,17.27Z"
      : "M12,15.39L8.24,17.66L9.23,13.38L5.91,10.5L10.29,10.13L12,6.09L13.71,10.13L18.09,10.5L14.77,13.38L15.76,17.66M22,9.24L14.81,8.63L12,2L9.19,8.63L2,9.24L7.45,13.97L5.82,21L12,17.27L18.18,21L16.54,13.97L22,9.24Z";
    button.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${path}"></path></svg>`;
    button.addEventListener("click", (event) => {
      event.stopPropagation();
      this._toggleFavorite(a, on);
    });
    return button;
  }

  _toggleFavorite(a, on) {
    // Use the Favourite switch of the same Frame of Mind entry, so the right TV is changed.
    const sensor = this._hass.entities?.[this._entity];
    const sw = Object.values(this._hass.entities ?? {}).find(
      (e) => e.platform === DOMAIN && e.translation_key === "favorite" && sensor && e.device_id === sensor.device_id,
    );
    if (sw) {
      this._hass.callService("switch", on ? "turn_off" : "turn_on", { entity_id: sw.entity_id });
    } else {
      this._hass.callService(DOMAIN, on ? "unfavorite" : "favorite", { artwork_id: a.artwork_id });
    }
  }

  _moreInfo() {
    this.dispatchEvent(new CustomEvent("hass-more-info", { detail: { entityId: this._entity }, bubbles: true, composed: true }));
  }
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function findArtworkSensor(hass) {
  if (!hass) return undefined;
  const fromRegistry = Object.values(hass.entities ?? {}).find(
    (e) => e.platform === DOMAIN && e.entity_id.startsWith("sensor.") && e.translation_key === "artwork",
  );
  if (fromRegistry) return fromRegistry.entity_id;
  return Object.keys(hass.states).find((id) => id.startsWith("sensor.") && "artwork_id" in hass.states[id].attributes);
}

if (!customElements.get(TAG)) {
  customElements.define(TAG, FrameOfMindCard);
  window.customCards = window.customCards || [];
  window.customCards.push({
    type: TAG,
    name: "Frame of Mind",
    description: "The painting on your Frame, with its title, artist, date and description.",
    preview: true,
    documentationURL: "https://github.com/fjwillemsen/ha_frame_of_mind#dashboard-card",
  });
}
