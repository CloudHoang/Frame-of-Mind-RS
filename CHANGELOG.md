# Changelog

All notable changes to Frame of Mind are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

This file covers the Home Assistant integration. Additions to the art
catalogue are published separately and reach every installation without a
new release.

## [Unreleased]

### Added

- A star on each work in the *recently shown* card, to add it to or remove it
  from your favourites.

### Changed

- On the Frame of Mind page, the works up next and the recently shown works
  follow the painting on screen, and the settings take the right-hand column.
  On a phone, the works up next come before the recently shown ones.

### Fixed

- When the small copies of the paintings cannot be fetched, Frame of Mind now
  says so once in the log, and tries again each time it loads the catalogue.
- The occasion, season and weather devices are now linked to the main device
  in the way Home Assistant 2026.12 expects, which removes a deprecation
  warning.

## [0.2.1b2] - 2026-12-28

### Added

- The catalogue now comes with a small copy of each painting. The *recently
  shown* and *up next* cards show these, so they show the paintings and not
  only their colours, also for works not shown yet, without loading the full
  images.
- A Frame of Mind page in the sidebar with the painting on screen, the
  recently shown works, the works up next and all settings. Settings →
  Devices & services opens it for the integration.
- The Frame of Mind device page links to the Frame of Mind page, and the
  integration's options say where the other settings are.

## [0.2.1b1] - 2026-12-28

### Added

- Three more dashboard cards: *recently shown* (the works shown lately, with
  small pictures), *up next* (the works most likely to come next, with their
  chances) and *settings* (every setting, grouped as general, occasions,
  seasons and weather).
- The Artwork sensor has a `recent` attribute with the works shown lately, and
  each work in the Candidates sensor's `works` now has its main colours and,
  once shown, a small picture.

### Changed

- The settings for occasions, seasons and weather moved to three devices of
  their own, linked to the main device, so each device's settings list stays
  short. The season and weather selects are now called *Spring*, *Rain* and so
  on, as their device already names the group. Existing entity IDs stay the
  same.

## [0.2.0] - 2026-12-28

### Added

- *Show nudity* and *Show violence* switches, both off by default. Works
  marked with nudity or violence can now be part of the catalogue and are
  only chosen when the matching switch is on.
- Occasions: Christmas, New Year's Eve, King's Day, the Fourth of July,
  Bastille Day, Armistice Day and WWII remembrance (4 and 5 May in the
  Netherlands, 8 May elsewhere). On an occasion, its works take the place of
  the usual choice; on other days they are left out. Each occasion has a switch; the national
  days are on by default in their own country. *Show nudity on occasions* and
  *Show violence on occasions* allow such content in occasion works on their day.
- Easter, from Good Friday to Easter Monday; off by default.
- Subjects: nature, cityscapes, still lifes and people in the foreground, each
  with a switch. A work with any subject switched off is left out.
- *Show religious works* (off by default) and *Show mythology* (on), which work
  like the nudity and violence switches, and *Show religious works on
  occasions* (on, so Christmas keeps its nativities).
- Catalogue tiers and a *Selection* setting: *Curated* (tiers S and A),
  *Broad* (S, A and B; the default) or *Everything* (every tier). S works, the
  catalogue's top picks, are chosen twice as often as A; B and C works less
  often.
- Favourites: a *Favourite* switch for the work on screen, a star on the
  dashboard card, and `frame_of_mind.favorite` and `frame_of_mind.unfavorite`
  actions. A favourite is chosen like a tier S work. The catalogue's S works
  start as favourites and can be unstarred; the choice survives new releases
  and catalogue updates.
- A *Palette* setting: *Warm*, *Cool*, *Light* or *Dark* makes works with that
  mood of colour three times as likely, without leaving any out.
- A dashboard card, *Frame of Mind*, that shows the painting with its title,
  artist, date and description, unframed or in a modern or classical frame.
  It is loaded with the integration, so it needs no manual resource.
- A warning under Settings → Repairs when the settings leave fewer works than
  the repeat window has days (and at least 20), so works would repeat sooner.

### Fixed

- With weather mode on and no forecast, a topical work could make the daily
  choice fail.

## [0.1.0] - 2026-12-28

First release. Frame of Mind is not stable yet: entities, settings and
behaviour may still change between 0.x versions.

### Added

- Daily public-domain painting on a Samsung The Frame TV, uploaded without a
  matte through the SamsungTV Smart integration.
- Selection by season and weather forecast, with season mode and weather mode
  switches and Auto / Always / Never for each season and weather type.
- Topical works, such as rainy street scenes, which only appear when their
  weather is forecast.
- No repeats within a configurable number of days.
- Entities: Artwork, Artist, Description and Candidates sensors; Next artwork and Never
  show this artwork buttons; an Artwork select to pick a work by hand; switches
  for the daily change, season mode and weather mode.
- Actions `frame_of_mind.show` and `frame_of_mind.hide`.
- Blueprint for a daily notification with Skip and Never show again buttons.
- Retry of failed uploads when the TV comes back and every 15 minutes.
- Catalogue of 145 works with sources, licences, colours and descriptions.
- Icon and logo for Home Assistant and the Marketplace.

[Unreleased]: https://github.com/fjwillemsen/ha_frame_of_mind/compare/v0.2.1b2...HEAD
[0.2.1b2]: https://github.com/fjwillemsen/ha_frame_of_mind/compare/v0.2.1b1...v0.2.1b2
[0.2.1b1]: https://github.com/fjwillemsen/ha_frame_of_mind/compare/v0.2.0...v0.2.1b1
[0.2.0]: https://github.com/fjwillemsen/ha_frame_of_mind/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/fjwillemsen/ha_frame_of_mind/releases/tag/v0.1.0
