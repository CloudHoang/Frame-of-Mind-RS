"""Switches: rotation, season mode, weather mode, and whether nudity or violence may be shown."""

from __future__ import annotations

from typing import Any

from homeassistant.components.switch import SwitchEntity
from homeassistant.const import EntityCategory
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from . import FrameOfMindConfigEntry
from .entity import FrameOfMindEntity


async def async_setup_entry(
    hass: HomeAssistant, entry: FrameOfMindConfigEntry, async_add_entities: AddConfigEntryEntitiesCallback
) -> None:
    manager = entry.runtime_data
    async_add_entities(
        [
            RotationSwitch(manager, "rotation"),
            ModeSwitch(manager, "season_mode"),
            ModeSwitch(manager, "weather_mode"),
            ModeSwitch(manager, "allow_nudity"),
            ModeSwitch(manager, "allow_violence"),
        ]
    )


class RotationSwitch(FrameOfMindEntity, SwitchEntity):
    """Pause or resume the daily change."""

    @property
    def is_on(self) -> bool:
        return self.manager.state.rotation

    async def async_turn_on(self, **kwargs: Any) -> None:
        await self.manager.async_set_rotation(True)

    async def async_turn_off(self, **kwargs: Any) -> None:
        await self.manager.async_set_rotation(False)


class ModeSwitch(FrameOfMindEntity, SwitchEntity):
    """A setting that is on or off: season mode, weather mode, nudity, violence."""

    _attr_entity_category = EntityCategory.CONFIG

    def __init__(self, manager, key: str) -> None:
        super().__init__(manager, key)
        self._key = key

    @property
    def is_on(self) -> bool:
        return getattr(self.manager.settings, self._key)

    async def async_turn_on(self, **kwargs: Any) -> None:
        await self.manager.async_update_settings(**{self._key: True})

    async def async_turn_off(self, **kwargs: Any) -> None:
        await self.manager.async_update_settings(**{self._key: False})
