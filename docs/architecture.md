# Architecture

Frame of Mind has three parts:

1. **The catalogue** (`catalog/`): one YAML file per artwork, validated against
   `catalog/schema/artwork.schema.json`.
2. **The image library**: 3840×2160 JPEGs named `<id>.jpg`, published on a
   public bucket together with a generated `catalog.json` index. They are not
   tracked in git.
3. **The integration** (`custom_components/frame_of_mind/`): a Home
   Assistant integration installed through the Marketplace that picks the day's work,
   uploads it to the TV and exposes controls.

```
catalog/artworks/*.yaml ──fom publish──▶ bucket: catalog.json + images/<id>.jpg
                                              │
                                              ▼
                          Home Assistant: frame_of_mind
                    (choose work ─▶ cache image ─▶ upload ─▶ select on TV)
```

## Talking to the TV

The integration does not talk to the TV directly. It calls the Art Mode
services of the [SamsungTV Smart and Art Mode](https://github.com/TheFab21/ha-samsungtv-smart) integration (`art_upload`, `art_select_image`,
`art_delete`, `art_available`, `art_change_matte`), which work over the TV's
local WebSocket API. Frame of Mind keeps a small number of its own uploads on
the TV and removes older ones, and it never touches photos you uploaded yourself.

## Choosing the day's work

Each day at a set time (and on *Next*), the integration builds a pool of
candidates and draws one from it, weighted by how well each work fits.

### Settings

| Setting | Values | Default |
|---|---|---|
| Season mode | on / off | on |
| Weather mode | on / off | on |
| Each season (spring, summer, autumn, winter) | Auto / Always / Never | Auto |
| Each weather type | Auto / Always / Never | Auto |
| Freezing threshold | °C | 0 |
| Hot threshold | °C | 25 |
| Do not repeat within | days | 60 |

The weather types are: sunny, calm, wind, storm, rain, fog, snow, freezing,
hot and clear night.

### Rules

1. **Never always wins.** A work tagged with a season or weather type set to
   *Never* is not chosen, whatever else applies.
2. **Season sets the pool.** With season mode on, the pool holds works tagged
   with the current season, works with no season tag (they suit any time of
   year), and works tagged with a season set to *Always*. With season mode off,
   every work is in the pool.
3. **Weather adjusts the odds.** With weather mode on, today's forecast is turned
   into weather types. Works tagged with a matching type are much more likely to
   be chosen; works whose tags contradict the forecast (snow on a hot day) are
   left out; untagged works keep their normal chance. A weather type set to
   *Always* is treated as if it were always forecast. Works marked *topical*
   (a rainy street, say) are only chosen when one of their weather types is
   forecast or set to *Always*. Weather never empties the pool: if nothing is
   left, the rule is dropped for that day. With weather mode off, none of this
   applies and topical works are treated like any other.
4. **No repeats.** Works shown within the repeat window are left out. If that
   would empty the pool, the oldest shown work is allowed back.
5. **Hand-picked works win.** A work you choose manually is shown until the
   next daily change.

Seasons are meteorological (spring is March to May in the northern
hemisphere), and the hemisphere follows Home Assistant's location.

### From forecast to weather types

The forecast for today (or for the coming hours, when the change happens in the
evening) is mapped as follows:

| Forecast | Weather type |
|---|---|
| condition `sunny` | sunny |
| condition `clear-night` | clear night |
| condition `rainy`, `pouring` | rain |
| condition `snowy`, `snowy-rainy` | snow |
| condition `lightning`, `lightning-rainy` | storm |
| condition `fog` | fog |
| condition `windy`, `windy-variant`, or wind ≥ 39 km/h | wind |
| wind ≤ 11 km/h and no precipitation | calm |
| minimum temperature ≤ freezing threshold | freezing |
| maximum temperature ≥ hot threshold | hot |

## Controls in Home Assistant

| Entity | What it does |
|---|---|
| Sensor *Artwork* | The title of the work on screen. Attributes hold the artist, date, collection, credit, description, colours, tags, the forecast used and why the work was chosen. Its picture is the work itself. |
| Sensors *Artist*, *Description* | The artist (with life dates as attributes) and a short description of the work on screen, for dashboards. |
| Sensor *Candidates* | How many works the next change would be drawn from. The `works` attribute lists each with its title, artist and chance in percent (most likely first); `rules` says which rules shaped the pool. It uses the same rules as the change itself, and is updated when settings or the catalogue change, after each change, and hourly with the forecast. The list is not stored in the recorder. |
| Button *Next artwork* | Choose another work now, by the same rules. |
| Button *Never show this artwork* | Leave the work on screen out from now on, and move on. |
| Select *Artwork* | Show a work of your choice until the next daily change. |
| Switch *Daily change* | Pause or resume the daily change. |
| Switches *Season mode*, *Weather mode* | Turn either mode on or off. |
| Switches *Show nudity*, *Show violence* | Off by default. Allow works marked with nudity or violence to be chosen. A work you pick by hand is always shown. |
| Selects *Season: …*, *Weather: …* | Auto, Always or Never for each season and weather type. |
| Number *Do not repeat within* | Days before a work may come back. |

Two actions do the same from scripts: `frame_of_mind.show` and
`frame_of_mind.hide`, each taking an `artwork_id`.

The blueprint in `blueprints/automation/frame_of_mind/` sends a notification
with the title and description of each new work, with *Skip* and *Never show
again* buttons.

The daily change time, weather entity, catalogue address and the freezing and
hot thresholds are set in the integration's options.

## Images and the TV

Images are fetched from the catalogue when a work is first shown and kept in
`/config/www/frame_of_mind/`, checked against the `sha256` in the catalogue;
the most recent 24 are kept. Each is uploaded to the TV without a matte and
shown. Frame of Mind remembers the TV's content id for its last 8 uploads, so
a work shown again is selected rather than uploaded again, and deletes older
uploads of its own. It never deletes anything it did not upload.

If the TV is unreachable at the daily change, the work is chosen anyway and
shown as soon as the TV comes back.

The catalogue index is refreshed once a day, so new works appear without
updating the integration.

## Publishing

`fom publish` builds `catalog.json` from `catalog/artworks` (never from
`catalog/pending`) and uploads it with any new or changed images to a
Cloudflare R2 bucket. `fom publish --folder <path>` writes the same to a
local folder instead; with `--include-pending` that folder also holds the
pending works, for private use.
