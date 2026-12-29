# The catalogue

Each artwork is described by one YAML file, `catalog/artworks/<id>.yaml`, that
must validate against [`catalog/schema/artwork.schema.json`](../catalog/schema/artwork.schema.json).
Run `uv run --project tools fom validate` to check.

Works whose image source or rights are not yet recorded live in
`catalog/pending/` instead. They follow the same format but are never
published; move a file to `catalog/artworks/` once its source is known.

## Ids

The id is `<artist surname>-<title>` in lowercase ASCII with hyphens, at most
seven words of the title, without a leading article: `monet-ice-floes`,
`van-gogh-almond-blossom`. Add `-2`, `-3` for a second work with the same id.
The file name, the id and `image.file` must match.

## Fields

```yaml
schema_version: 1
id: avercamp-scene-on-the-ice
title: A Scene on the Ice
artist:
  name: Hendrick Avercamp      # as the collection gives it, first name first
  born: 1585
  died: 1634                   # needed to show the work is out of copyright
  nationality: Dutch
date:
  display: c. 1625             # as the collection writes it
  year: 1625                   # for sorting; null when unknown
medium: oil on panel           # optional
dimensions_cm: {height: 39.2, width: 77}   # optional
collection:                    # where the original hangs; optional
  institution: National Gallery of Art, Washington
  accession_number: 1967.3.1
  url: https://www.nga.gov/collection/art-object-page.50721.html
source:                        # the file the image was made from
  provider: wikimedia_commons  # nga, wikimedia_commons, rijksmuseum, met, getty, cleveland, artic, other
  page_url: https://commons.wikimedia.org/wiki/File:...
  file_url: https://upload.wikimedia.org/...
  width: 10718
  height: 5438
  retrieved: '2026-12-27'
rights:
  artwork: public_domain
  artwork_basis: The artist died in 1634; ...
  reproduction: pd_art         # cc0, public_domain_mark, pd_art, cc_by, cc_by_sa, unknown
  license_url: https://...
  credit: Courtesy National Gallery of Art, Washington
image:
  file: avercamp-scene-on-the-ice.jpg
  width: 3840                  # filled in by `fom analyze`
  height: 2160
  bytes: 3141592
  sha256: ...
  crop: {x: 669, y: 81, width: 9380, height: 5276}   # in source pixels; null if not recorded
  upscaled: false              # true when the crop was smaller than 3840 wide
colors:                        # filled in by `fom analyze`
  dominant:
    - {hex: '#9aa3a1', share: 0.31}
  brightness: 0.62             # mean lightness, 0 dark to 1 light
  key: 0.58                    # perceived lightness of mid-tones and highlights
  shadows: 0.21                # lightness of the darkest tenth
  warmth: -0.08                # -1 cool (blue) to 1 warm (yellow/orange)
tier: a                        # a, b or c
tags:
  seasons: [winter]            # empty: suits any season
  weather: [freezing]          # empty: neutral
  topical: false               # optional; true: only when this weather is forecast
  occasions: []                # e.g. [christmas]: only on that day; empty: none
  subjects: [nature]           # at least one; see below
content:
  nudity: false
  violence: false
  religious: false
  mythology: false
  notes: null
description:                   # optional; one short paragraph per language
  en: ...
review:
  identity: verified           # verified, probable, unverified
  source: verified             # verified, unverified
  notes: null
```

`image.width`, `height`, `bytes`, `sha256` and `colors` are computed from the
image by `fom analyze`; do not edit them by hand.

## Tagging

Tags decide when a work is likely to be shown (see
[architecture.md](architecture.md#choosing-the-days-work)), so tag what the
painting *looks like*, not when it was painted.

**Seasons.** Tag the season you can see: snow or bare trees is winter, blossom
is spring, harvest or ripe fields is summer, coloured leaves is autumn. A work
can have two seasons (late summer fields: summer and autumn). Leave it empty
when the season does not show, as in many harbour and city scenes.

**Weather.** Tag only weather that clearly shows:

| Tag | Use for |
|---|---|
| sunny | bright sun, strong shadows |
| calm | still water, no wind |
| wind | bending trees, rough water, full sails |
| storm | thunderclouds, lightning, gales at sea |
| rain | visible rain, wet streets, umbrellas |
| fog | mist, haze |
| snow | falling or lying snow |
| freezing | ice, skaters, frozen rivers |
| hot | glaring midday heat |
| clear_night | moonlight, starry skies, dusk after sunset |

**Topical.** Most weather tags only make a work more likely on a matching day; on
other days it is neutral. Set `topical: true` for a work that is *about* its
weather and looks out of place otherwise, such as umbrellas in the rain. It is
then shown only when one of its weather types is forecast. Use it sparingly: a
snowy landscape suits any winter day, so it should not be topical.

**Tier.** `s` for the very best, chosen twice as often as A works; `a` for the
core selection; `b` and `c` for works that are good but not at that level. B
works are chosen half as often as A works, C works a quarter as often, and the
*Selection* setting can leave them out altogether. S works start as every
user's favourites; users can unstar them, and star other works, which are then
chosen as S works on their installation.

**Subjects.** Every work has at least one subject, and the user can switch
each off; a work with any subject switched off is not shown.

| Subject | Use for |
|---|---|
| `nature` | Landscapes, seascapes, skies, gardens |
| `cityscape` | Towns, streets, squares, buildings and harbours seen as places |
| `still_life` | Flowers, fruit, objects on a table |
| `people` | People in the foreground: portraits, genre scenes, figures that carry the picture |

Small figures in a landscape do not make it `people`.

**Occasions.** Tag a work with an occasion (`christmas`, `new_years_eve`,
`easter`, `kings_day`, `independence_day`, `bastille_day`, `armistice_day`,
`ww2_remembrance`, `tet`, `mid_autumn`, `vn_national_day`) when it is made for
that day, such as a nativity scene, *Washington Crossing the Delaware*, or a
Vietnamese Lunar New Year (*Tết*) / Mid-Autumn (*Trung Thu*) scene. It is then
shown only on that day, and never on others. Leave a merely wintry scene
untagged: it can appear any winter day. Give each occasion several works, so
that an occasion of more than one day, like Christmas, can show a different one
each day, and so that a milder work is available when an occasion's best-known
work shows nudity or violence.

**Content.** Set `nudity` or `violence` to true when the work shows them, even
in small figures. Such works may be in the catalogue, but they are left out
unless the user turns on the *Show nudity* or *Show violence* switch. Each
switch only covers its own flag: a work marked with both is shown only when
both are on. Set `religious` for biblical
scenes and saints, and `mythology` for classical myth and literature such as
Orpheus or Tasso's Armida. Religious works are left out unless the user turns
on *Show religious works* (or, on an occasion, *Show religious works on
occasions*); mythology is shown unless *Show mythology* is off. A biblical
subject in a landscape, like a Flight into Egypt, is `religious` with the
subject `nature`.

## Rejected works

`catalog/rejected.yaml` lists works that were considered and not added, with
the reason (`quality`, `format`, `copyright`, `not_painting` or `choice`), so
they are not suggested again by mistake. Works marked `revisit: true` are worth
another look when something changes: a larger scan, the copyright running out,
or support for portrait works. `fom validate` checks the list and that none of
its works is also in the catalogue. When a work is removed from the catalogue,
add it here.

## Review status

`review.identity` records how sure we are of the title, artist and date:
*verified* when matched to a collection record, *probable* when matched by
title or composition but not checked against the record, *unverified* when not
yet identified. `review.source` is *verified* when the source file is
recorded. Works migrated from an earlier collection carry notes about what is
still to be checked.
