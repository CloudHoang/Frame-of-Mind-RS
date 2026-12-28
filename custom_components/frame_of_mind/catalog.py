"""Fetching the published catalogue and its images."""

from __future__ import annotations

import asyncio
import hashlib
import json
import logging
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import aiohttp

_LOGGER = logging.getLogger(__name__)

TIMEOUT = aiohttp.ClientTimeout(total=120)


class CatalogError(Exception):
    """The catalogue or an image could not be fetched."""


@dataclass(frozen=True)
class Artwork:
    """One published work, as the integration sees it."""

    data: dict[str, Any]

    @property
    def id(self) -> str:
        return self.data["id"]

    @property
    def title(self) -> str:
        return self.data["title"]

    @property
    def artist(self) -> str:
        return self.data["artist"]["name"]

    @property
    def file(self) -> str:
        return self.data["image"]["file"]

    @property
    def sha256(self) -> str | None:
        return self.data["image"].get("sha256")

    @property
    def thumb(self) -> dict[str, Any] | None:
        """The small copy published with the catalogue (``file`` and ``sha256``), if any."""
        thumb = self.data["image"].get("thumb")
        return thumb if isinstance(thumb, dict) and thumb.get("file") else None

    def description(self, language: str = "en") -> str | None:
        texts = self.data.get("description") or {}
        return texts.get(language) or texts.get("en")

    @property
    def label(self) -> str:
        """Short label for menus."""
        return f"{self.title} — {self.artist}"


class CatalogSource:
    """Reads the catalogue from a web address or a local folder.

    The source holds ``catalog.json``, an ``images/`` folder with one
    file per work and, in newer catalogues, a ``thumbs/`` folder with a small
    copy of each.
    """

    def __init__(self, session: aiohttp.ClientSession, location: str) -> None:
        self._session = session
        self._location = location.rstrip("/")
        self._local = not location.startswith(("http://", "https://"))

    async def _read(self, name: str) -> bytes:
        if self._local:
            path = Path(self._location) / name
            try:
                return await asyncio.to_thread(path.read_bytes)
            except OSError as err:
                raise CatalogError(f"cannot read {path}: {err}") from err
        url = f"{self._location}/{name}"
        try:
            async with self._session.get(url, timeout=TIMEOUT) as response:
                response.raise_for_status()
                return await response.read()
        except (aiohttp.ClientError, TimeoutError) as err:
            raise CatalogError(f"cannot fetch {url}: {err}") from err

    async def load(self) -> list[Artwork]:
        try:
            data = json.loads(await self._read("catalog.json"))
        except ValueError as err:
            raise CatalogError(f"catalog.json is not valid JSON: {err}") from err
        if data.get("schema_version") != 1:
            raise CatalogError(f"unsupported catalogue version {data.get('schema_version')!r}")
        return [Artwork(entry) for entry in data["works"]]

    async def fetch_image(self, artwork: Artwork, target: Path) -> Path:
        """Download a work's image into ``target`` (a folder) and check it."""
        path = target / artwork.file
        if path.exists() and artwork.sha256:
            current = await asyncio.to_thread(_sha256, path)
            if current == artwork.sha256:
                return path
        body = await self._read(f"images/{artwork.file}")
        if artwork.sha256 and hashlib.sha256(body).hexdigest() != artwork.sha256:
            raise CatalogError(f"checksum mismatch for {artwork.file}")
        await asyncio.to_thread(_write, path, body)
        return path

    async def fetch_thumb(self, artwork: Artwork, folder: Path) -> bool:
        """Download a work's small copy into ``folder`` as ``<id>.jpg``; False if it has none."""
        thumb = artwork.thumb
        if thumb is None:
            return False
        path = folder / f"{artwork.id}.jpg"
        body = await self._read(f"thumbs/{thumb['file']}")
        if thumb.get("sha256") and hashlib.sha256(body).hexdigest() != thumb["sha256"]:
            raise CatalogError(f"checksum mismatch for thumbs/{thumb['file']}")
        await asyncio.to_thread(_write, path, body)
        return True


def _sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def _write(path: Path, body: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(".part")
    temporary.write_bytes(body)
    temporary.replace(path)
