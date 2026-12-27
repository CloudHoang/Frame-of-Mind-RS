# fom-tools

Command-line tools for maintaining the Frame of Mind catalogue.

```sh
uv run --project tools fom validate          # check every catalogue file against the schema
uv run --project tools fom analyze           # fill in image size, checksum and colours from library/images
uv run --project tools fom analyze --force   # recompute for every work, not only missing ones
```

The tools expect to run from the repository root, with the 4K images in
`library/images/<id>.jpg` (that folder is not tracked by git). See
`docs/catalog.md` for the catalogue format.
