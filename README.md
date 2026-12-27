# Frame of Mind

A Home Assistant integration that puts a new public-domain painting on a
Samsung The Frame TV every day, chosen to suit the season and the weather.

> **Status:** early development. The catalogue and its tools are in place; the
> Home Assistant integration itself is being built. Not ready for general use yet.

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
