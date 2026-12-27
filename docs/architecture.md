# Architecture

Frame of Mind has three parts:

1. **The catalogue** (`catalog/`): one YAML file per artwork, validated against
   `catalog/schema/artwork.schema.json`.
2. **The image library**: 3840×2160 JPEGs named `<id>.jpg`, published on a
   public bucket together with a generated `catalog.json` index. They are not
   tracked in git.
3. **The integration** (`custom_components/frame_of_mind/`, planned): a Home
   Assistant integration installed through HACS that picks the day's work,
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
services of the SamsungTV Smart integration (`art_upload`, `art_select_image`,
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
   *Always* is treated as if it were always forecast. Weather never empties the
   pool: if nothing is left, the rule is dropped for that day.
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

## Controls in Home Assistant (planned)

- **Sensor** *Current artwork*: the title, with artist, date, description,
  collection, credit and colours as attributes.
- **Button** *Next artwork*: skip to another work now.
- **Select** *Artwork*: choose a work by hand.
- **Switch** *Rotation*: pause and resume the daily change.
- **Switch** and **select** entities for the settings above.
- A **blueprint** that sends a morning notification with the description and a
  *Skip* action.

## Images

Images are fetched from the bucket on first use and kept in Home Assistant's
storage, checked against the `sha256` in the catalogue. The catalogue index is
refreshed once a day, so new works appear without updating the integration.
