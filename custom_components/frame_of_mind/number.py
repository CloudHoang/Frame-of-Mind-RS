"""Number: how many days before a work may come back."""

from __future__ import annotations

from homeassistant.components.number import NumberEntity, NumberMode
from homeassistant.const import EntityCategory, UnitOfTime
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from . import FrameOfMindConfigEntry
from .entity import FrameOfMindEntity


async def async_setup_entry(
    hass: HomeAssistant, entry: FrameOfMindConfigEntry, async_add_entities: AddConfigEntryEntitiesCallback
) -> None:
    async_add_entities([RepeatDays(entry.runtime_data, "repeat_days")])


class RepeatDays(FrameOfMindEntity, NumberEntity):
    """Works shown within this many days are not chosen again."""

    _attr_entity_category = EntityCategory.CONFIG
    _attr_native_min_value = 0
    _attr_native_max_value = 365
    _attr_native_step = 1
    _attr_mode = NumberMode.BOX
    _attr_native_unit_of_measurement = UnitOfTime.DAYS

    @property
    def native_value(self) -> float:
        return self.manager.settings.repeat_days

    async def async_set_native_value(self, value: float) -> None:
        await self.manager.async_update_settings(repeat_days=int(value))
