<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="custom_components/frame_of_mind/brand/dark_logo@2x.png">
    <img alt="Frame of Mind" src="custom_components/frame_of_mind/brand/logo@2x.png" width="460">
  </picture>
</p>

# Frame of Mind

A Home Assistant integration that puts a new public-domain painting on a
Samsung The Frame TV every day, chosen to suit the season and the weather.

> **Status:** early development. Not ready for general use yet.

## What it does

- **A painting a day.** Each morning Frame of Mind picks a work from a curated
  catalogue of 4K (3840×2160) public-domain paintings and shows it in Art Mode.
- **Season and weather aware.** Skaters on the ice when it freezes, blossom in
  spring, a stormy sky when a storm is forecast. Both modes can be switched off,
  and every season and weather type can be set to *Auto*, *Always* or *Never*.
- **You stay in charge.** Skip today's work, pick one by hand, or pause the rotation.
- **Know what you're looking at.** Each work comes with its title, artist, date
  and a short description, exposed as sensor attributes and in an optional
  morning notification.
- **Local.** The TV is controlled over your local network. No Samsung Art Store
  subscription and no SmartThings cloud are needed. Images are downloaded once
  and cached in Home Assistant.
- **Family friendly.** The catalogue avoids nudity and violence.

## Requirements

- Home Assistant 2026.12 or later
- A Samsung The Frame TV, controlled by a version of the SamsungTV Smart
  integration (`samsungtv_smart`) that provides the Art Mode services
- A weather entity with a daily forecast, for weather mode

## Installation

1. In HACS, add this repository as a custom repository (type *Integration*)
   and install **Frame of Mind**. Restart Home Assistant.
2. Go to **Settings → Devices & services → Add integration → Frame of Mind**.
3. Choose your Frame TV, a weather entity with a daily forecast and the time
   of the daily change. The catalogue address is filled in for you.

To get a notification with each new work, import the blueprint:

[![Import blueprint](https://my.home-assistant.io/badges/blueprint_import.svg)](https://my.home-assistant.io/redirect/blueprint_import/?blueprint_url=https%3A%2F%2Fgithub.com%2Ffjwillemsen%2Fha_frame_of_mind%2Fblob%2Fmain%2Fblueprints%2Fautomation%2Fframe_of_mind%2Fdaily_notification.yaml)

See [docs/architecture.md](docs/architecture.md#controls-in-home-assistant)
for the entities it creates.

## The catalogue

The catalogue lives in [`catalog/artworks`](catalog/artworks): one YAML file per
work, with its source, collection, licence and review status, its season and
weather tags, and its dominant colours. Every image is cropped to 16:9 at
3840×2160 so it fills the screen without a matte.

The images themselves are not in this repository. They are published on a
public bucket and downloaded by the integration as needed.

- [Catalogue format and tagging guide](docs/catalog.md)
- [Licensing and sources](docs/licensing.md)
- [Architecture and selection rules](docs/architecture.md)

## Development

```sh
uv venv && uv pip install -r requirements_test.txt
uv run pytest
```

## Releasing

1. Update `version` in `custom_components/frame_of_mind/manifest.json`.
2. In `CHANGELOG.md`, rename *Unreleased* to the new version and date, and
   start a new empty *Unreleased* section.
3. Commit and push, then create a GitHub release with the tag `v<version>`.
   The *Release* workflow checks that the tag, the manifest and the changelog
   agree, and runs all checks on the tagged code.

## Contributing a work

1. Find a high-resolution, public-domain reproduction (museum open-access
   collections and Wikimedia Commons are good sources).
2. Crop it to 16:9 at 3840×2160 and save it as `library/images/<id>.jpg`.
3. Add `catalog/artworks/<id>.yaml` (see [docs/catalog.md](docs/catalog.md)).
4. Run the tools from the repository root:

   ```sh
   uv run --project tools fom analyze <id>
   uv run --project tools fom validate --images
   ```

## Licence

The code is MIT licensed (see [LICENSE](LICENSE)). The catalogue metadata and
descriptions are dedicated to the public domain under CC0 1.0 (see
[catalog/LICENSE](catalog/LICENSE)). The artworks are in the public domain;
see [docs/licensing.md](docs/licensing.md) for the status of each reproduction.

Frame of Mind is not affiliated with Samsung. "The Frame" is a trademark of
Samsung Electronics.
