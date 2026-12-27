"""The current-artwork sensor."""

from __future__ import annotations

from typing import Any

from homeassistant.components.sensor import SensorEntity
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from . import FrameOfMindConfigEntry
from .const import DOMAIN
from .entity import FrameOfMindEntity


async def async_setup_entry(
    hass: HomeAssistant, entry: FrameOfMindConfigEntry, async_add_entities: AddConfigEntryEntitiesCallback
) -> None:
    async_add_entities([ArtworkSensor(entry.runtime_data)])


class ArtworkSensor(FrameOfMindEntity, SensorEntity):
    """The title of the work on screen, with its details as attributes."""

    def __init__(self, manager) -> None:
        super().__init__(manager, "artwork")

    @property
    def native_value(self) -> str | None:
        artwork = self.manager.current
        return artwork.title[:255] if artwork else None

    @property
    def entity_picture(self) -> str | None:
        artwork = self.manager.current
        return f"/local/{DOMAIN}/{artwork.file}" if artwork else None

    @property
    def extra_state_attributes(self) -> dict[str, Any]:
        state = self.manager.state
        attrs: dict[str, Any] = {
            "reason": state.reason,
            "forecast": state.forecast,
            "manual": state.manual,
            "waiting_for_tv": state.pending,
            "catalogue_size": len(self.manager.works),
            "error": self.manager.last_error,
        }
        artwork = self.manager.current
        if artwork is None:
            return attrs
        data = artwork.data
        collection = data.get("collection") or {}
        rights = data.get("rights") or {}
        attrs.update(
            {
                "artwork_id": artwork.id,
                "title": artwork.title,
                "artist": artwork.artist,
                "artist_life": _life(data["artist"]),
                "date": data.get("date", {}).get("display"),
                "medium": data.get("medium"),
                "collection": collection.get("institution"),
                "collection_url": collection.get("url"),
                "credit": rights.get("credit"),
                "description": artwork.description(self.hass.config.language),
                "colors": [c["hex"] for c in (data.get("colors") or {}).get("dominant", [])],
                "seasons": data.get("tags", {}).get("seasons", []),
                "weather": data.get("tags", {}).get("weather", []),
            }
        )
        return attrs


def _life(artist: dict[str, Any]) -> str | None:
    born, died = artist.get("born"), artist.get("died")
    if born and died:
        return f"{born}–{died}"
    return None
