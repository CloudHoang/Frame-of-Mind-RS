"""Base entity for Frame of Mind."""

from __future__ import annotations

import inspect
from typing import Any

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import device_registry as dr
from homeassistant.helpers.device_registry import DeviceEntryType, DeviceInfo
from homeassistant.helpers.entity import Entity

from .const import DOMAIN, GROUPS, PANEL_URL
from .manager import FrameManager


def device_info(entry: ConfigEntry, group: str | None = None, *, link: bool = False) -> DeviceInfo:
    """The main device, or one of the devices that groups its settings (occasions, seasons, weather).

    The settings are split up because Home Assistant shows all of a device's settings in one long list.
    The group devices are created with the entry (see ``async_create_devices``), linked to the main
    device; their entities then only point at them (``link``).
    """
    if group is None:
        return DeviceInfo(
            identifiers={(DOMAIN, entry.entry_id)},
            name=entry.title,
            manufacturer="Frame of Mind",
            entry_type=DeviceEntryType.SERVICE,
            configuration_url=f"homeassistant://{PANEL_URL}",  # the device page's link to the Frame of Mind page
        )
    if link:
        return DeviceInfo(identifiers={(DOMAIN, f"{entry.entry_id}_{group}")})
    return DeviceInfo(
        identifiers={(DOMAIN, f"{entry.entry_id}_{group}")},
        translation_key=group,
        translation_placeholders={"title": entry.title},
        manufacturer="Frame of Mind",
        entry_type=DeviceEntryType.SERVICE,
    )


@callback
def async_create_devices(hass: HomeAssistant, entry: ConfigEntry) -> None:
    """Create the main device and the group devices linked to it, before the entities are added."""
    registry = dr.async_get(hass)
    main = registry.async_get_or_create(config_entry_id=entry.entry_id, **device_info(entry))
    # Newer Home Assistant links devices by device id; older releases only know `via_device`.
    if "via_device_id" in inspect.signature(registry.async_get_or_create).parameters:
        via: dict[str, Any] = {"via_device_id": main.id}
    else:
        via = {"via_device": (DOMAIN, entry.entry_id)}
    for group in GROUPS:
        registry.async_get_or_create(config_entry_id=entry.entry_id, **device_info(entry, group), **via)


class FrameOfMindEntity(Entity):
    """An entity that follows the manager's state."""

    _attr_has_entity_name = True
    _attr_should_poll = False

    def __init__(self, manager: FrameManager, key: str, group: str | None = None) -> None:
        self.manager = manager
        entry = manager.entry
        self._attr_unique_id = f"{entry.entry_id}_{key}"
        self._attr_translation_key = key
        self._attr_device_info = device_info(entry, group, link=True)

    async def async_added_to_hass(self) -> None:
        self.async_on_remove(self.manager.add_listener(self.async_write_ha_state))
