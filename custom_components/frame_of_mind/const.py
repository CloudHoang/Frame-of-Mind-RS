"""Constants for Frame of Mind."""

from __future__ import annotations

import datetime as dt
from typing import Final

DOMAIN: Final = "frame_of_mind"

CONF_TV: Final = "tv"
CONF_WEATHER: Final = "weather"
CONF_CATALOG_URL: Final = "catalog_url"
CONF_CHANGE_TIME: Final = "change_time"
CONF_FREEZING: Final = "freezing_threshold"
CONF_HOT: Final = "hot_threshold"

DEFAULT_CATALOG_URL: Final = "https://fjwillemsen.com/frame-of-mind"
DEFAULT_CHANGE_TIME: Final = "07:00:00"
DEFAULT_FREEZING: Final = 0.0
DEFAULT_HOT: Final = 25.0
DEFAULT_REPEAT_DAYS: Final = 60

SAMSUNG_DOMAIN: Final = "samsungtv_smart"

# How many of our own uploads to keep on the TV, and images to keep cached.
TV_KEEP: Final = 8
CACHE_KEEP: Final = 24
# Small copies of shown works for the dashboard cards: how many, and how wide.
THUMB_KEEP: Final = 400  # about 40 kB each, so the whole catalogue fits
UP_NEXT_THUMBS: Final = 20  # small copies fetched ahead for the most likely next works
THUMB_WIDTH: Final = 480
RECENT_COUNT: Final = 12  # works listed in the Artwork sensor's `recent` attribute

CATALOG_REFRESH_HOURS: Final = 24
FORECAST_INTERVAL: Final = dt.timedelta(hours=1)  # keeps the candidates sensor current
RETRY_INTERVAL: Final = dt.timedelta(minutes=15)
STORAGE_VERSION: Final = 1
CARD_URL: Final = "/frame_of_mind/frame-of-mind-card.js"  # served from the integration's frontend folder
PANEL_URL: Final = "frame-of-mind"  # the Frame of Mind page in the sidebar

# Devices that group the settings, linked to the main device.
GROUPS = ("occasions", "seasons", "weather")
