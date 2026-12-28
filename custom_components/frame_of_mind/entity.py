"""Base entity for Frame of Mind."""

from __future__ import annotations

from homeassistant.config_entries import ConfigEntry
from homeassistant.helpers.device_registry import DeviceEntryType, DeviceInfo
from homeassistant.helpers.entity import Entity

from .const import DOMAIN, PANEL_URL
from .manager import FrameManager


def device_info(entry: ConfigEntry, group: str | None = None) -> DeviceInfo:
    """The main device, or one of the devices that groups its settings (occasions, seasons, weather).

    The settings are split up because Home Assistant shows all of a device's settings in one long list.
    """
    if group is None:
        return DeviceInfo(
            identifiers={(DOMAIN, entry.entry_id)},
            name=entry.title,
            manufacturer="Frame of Mind",
            entry_type=DeviceEntryType.SERVICE,
            configuration_url=f"homeassistant://{PANEL_URL}",  # the device page's link to the Frame of Mind page
        )
    return DeviceInfo(
        identifiers={(DOMAIN, f"{entry.entry_id}_{group}")},
        translation_key=group,
        translation_placeholders={"title": entry.title},
        manufacturer="Frame of Mind",
        entry_type=DeviceEntryType.SERVICE,
        via_device=(DOMAIN, entry.entry_id),
    )


class FrameOfMindEntity(Entity):
    """An entity that follows the manager's state."""

    _attr_has_entity_name = True
    _attr_should_poll = False

    def __init__(self, manager: FrameManager, key: str, group: str | None = None) -> None:
        self.manager = manager
        entry = manager.entry
        self._attr_unique_id = f"{entry.entry_id}_{key}"
        self._attr_translation_key = key
        self._attr_device_info = device_info(entry, group)

    async def async_added_to_hass(self) -> None:
        self.async_on_remove(self.manager.add_listener(self.async_write_ha_state))
