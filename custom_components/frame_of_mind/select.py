"""Selects: pick a work by hand, and Auto/Always/Never per season and weather type."""

from __future__ import annotations

from homeassistant.components.select import SelectEntity
from homeassistant.const import EntityCategory
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from . import FrameOfMindConfigEntry
from .entity import FrameOfMindEntity
from .selection import SEASONS, WEATHER_TYPES, Preference


async def async_setup_entry(
    hass: HomeAssistant, entry: FrameOfMindConfigEntry, async_add_entities: AddConfigEntryEntitiesCallback
) -> None:
    manager = entry.runtime_data
    entities: list[SelectEntity] = [ArtworkSelect(manager, "artwork_select")]
    entities += [PreferenceSelect(manager, "season", name) for name in SEASONS]
    entities += [PreferenceSelect(manager, "weather", name) for name in WEATHER_TYPES]
    async_add_entities(entities)


class ArtworkSelect(FrameOfMindEntity, SelectEntity):
    """Choose the work on screen by hand."""

    def _labels(self) -> dict[str, str]:
        labels: dict[str, str] = {}
        for artwork in sorted(self.manager.works.values(), key=lambda a: (a.artist, a.title)):
            label = artwork.label
            if label in labels:
                label = f"{label} ({artwork.id})"
            labels[label] = artwork.id
        return labels

    @property
    def options(self) -> list[str]:
        return list(self._labels())

    @property
    def current_option(self) -> str | None:
        current = self.manager.state.current
        return next((label for label, id_ in self._labels().items() if id_ == current), None)

    async def async_select_option(self, option: str) -> None:
        await self.manager.async_show(self._labels()[option])


class PreferenceSelect(FrameOfMindEntity, SelectEntity):
    """Auto, Always or Never for one season or weather type."""

    _attr_entity_category = EntityCategory.CONFIG
    _attr_options = [p.value for p in Preference]

    def __init__(self, manager, kind: str, name: str) -> None:
        super().__init__(manager, f"{kind}_{name}")
        self._kind = kind
        self._name = name

    @property
    def current_option(self) -> str:
        prefs = self.manager.settings.seasons if self._kind == "season" else self.manager.settings.weather
        return prefs[self._name].value

    async def async_select_option(self, option: str) -> None:
        await self.manager.async_update_settings(**{self._kind: (self._name, option)})
