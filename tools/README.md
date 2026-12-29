# fom-tools

**English** | [Tiếng Việt](README-VI.md)

Command-line tools for validating, analyzing, and publishing the curated artwork catalog for **Frame of Mind RS** (`frame-of-mind-rs`).

```sh
uv run --project tools fom validate          # check every catalog YAML file against the schema
uv run --project tools fom analyze           # fill in image size, SHA-256 checksum, and colors from library/images
uv run --project tools fom analyze --force   # recompute for every work, not only missing ones
uv run --project tools --extra publish fom publish            # upload new images and catalog.json to Cloudflare R2
uv run --project tools --extra publish fom publish --dry-run  # preview what would be uploaded
uv run --project tools fom publish --folder ./published       # write a local self-hosted copy instead
```

## Publishing to Cloudflare R2

`fom publish` reads bucket and credential settings from the environment:
`R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, and `R2_BUCKET`.

Store them in a `.env` file in the repository root (listed in `.gitignore`) and run:

```sh
uv run --env-file .env --project tools --extra publish fom publish
```

## Using a Local Catalog with Docker Standalone

If you export a local copy using `--folder ./published`, mount it into the container in `docker-compose.yml`:

```yaml
volumes:
  - ./data:/data
  - ./published:/catalog:ro
```

Then open the Web UI → **System Settings** → change **Catalog URL** to `/catalog`.

> Run all `fom` commands from the repository root with the 4K source images in `library/images/<id>.jpg` (not tracked by git). See [docs/catalog.md](../docs/catalog.md) for the catalog format.
