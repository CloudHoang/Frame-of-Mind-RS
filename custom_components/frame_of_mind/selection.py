"""Choosing the day's artwork.

This module has no Home Assistant imports so it can be tested on its own.
The rules are described in docs/architecture.md.
"""

from __future__ import annotations

import datetime as dt
import random
from collections.abc import Iterable, Mapping
from dataclasses import dataclass, field
from enum import StrEnum

SEASONS = ("spring", "summer", "autumn", "winter")
WEATHER_TYPES = (
    "sunny",
    "calm",
    "wind",
    "storm",
    "rain",
    "fog",
    "snow",
    "freezing",
    "hot",
    "clear_night",
)

# A work tagged with the key is left out when the forecast holds any of the values.
CONFLICTS: dict[str, frozenset[str]] = {
    "snow": frozenset({"hot"}),
    "freezing": frozenset({"hot"}),
    "hot": frozenset({"freezing", "snow"}),
    "calm": frozenset({"storm"}),
    "storm": frozenset({"calm"}),
}

MATCH_WEIGHT = 5.0  # how much more likely a work is when its weather matches the forecast


class Preference(StrEnum):
    """How a season or weather type takes part in the choice."""

    AUTO = "auto"
    ALWAYS = "always"
    NEVER = "never"


@dataclass(frozen=True)
class Work:
    """The parts of a catalogue entry that the choice depends on."""

    id: str
    seasons: frozenset[str] = frozenset()
    weather: frozenset[str] = frozenset()
    nudity: bool = False
    violence: bool = False
    topical: bool = False  # only shown when its weather is forecast

    @classmethod
    def from_catalog(cls, entry: Mapping) -> Work:
        tags = entry.get("tags", {})
        content = entry.get("content", {})
        return cls(
            id=entry["id"],
            seasons=frozenset(tags.get("seasons", ())),
            weather=frozenset(tags.get("weather", ())),
            nudity=bool(content.get("nudity")),
            violence=bool(content.get("violence")),
            topical=bool(tags.get("topical")),
        )


@dataclass
class Settings:
    """User settings that shape the choice."""

    season_mode: bool = True
    weather_mode: bool = True
    seasons: dict[str, Preference] = field(default_factory=lambda: dict.fromkeys(SEASONS, Preference.AUTO))
    weather: dict[str, Preference] = field(default_factory=lambda: dict.fromkeys(WEATHER_TYPES, Preference.AUTO))
    repeat_days: int = 60
    allow_nudity: bool = False
    allow_violence: bool = False


@dataclass(frozen=True)
class Choice:
    """The chosen work and why it was chosen."""

    id: str
    reason: str
    pool_size: int


def season_for(day: dt.date, southern: bool = False) -> str:
    """Return the meteorological season for a date."""
    index = (day.month % 12) // 3  # Dec-Feb 0, Mar-May 1, Jun-Aug 2, Sep-Nov 3
    if southern:
        index = (index + 2) % 4
    return ("winter", "spring", "summer", "autumn")[index]


@dataclass
class Pool:
    """The works the next choice is drawn from, each with its relative weight."""

    works: list[Work]
    weights: list[float]
    reasons: list[str]

    def chances(self) -> dict[str, float]:
        """The chance of each work being chosen, from 0 to 1."""
        total = sum(self.weights)
        return {w.id: weight / total for w, weight in zip(self.works, self.weights, strict=True)}


def candidates(
    works: Iterable[Work],
    settings: Settings,
    *,
    today: dt.date,
    season: str,
    forecast: frozenset[str] = frozenset(),
    history: Mapping[str, dt.date] | None = None,
    exclude: Iterable[str] = (),
) -> Pool | None:
    """Return the works a choice would be drawn from, or None when no work is allowed at all.

    ``history`` maps work ids to the date each was last shown. ``exclude``
    holds ids that must not be chosen (the work on screen now, works the
    user has hidden).
    """
    history = history or {}
    excluded = set(exclude)

    never_seasons = {s for s, p in settings.seasons.items() if p is Preference.NEVER}
    never_weather = {w for w, p in settings.weather.items() if p is Preference.NEVER}

    # 1. Never always wins, and so do the content rules.
    allowed = [
        w
        for w in works
        if w.id not in excluded
        and not (w.seasons & never_seasons)
        and not (w.weather & never_weather)
        and (settings.allow_nudity or not w.nudity)
        and (settings.allow_violence or not w.violence)
    ]
    if not allowed:
        return None

    reasons: list[str] = []

    # 2. Season sets the pool.
    pool = allowed
    if settings.season_mode:
        wanted = {season} | {s for s, p in settings.seasons.items() if p is Preference.ALWAYS}
        wanted -= never_seasons
        in_season = [w for w in allowed if not w.seasons or w.seasons & wanted]
        if in_season:
            pool = in_season
            reasons.append(season)

    # 3. Weather adjusts the odds and leaves out contradictions. Topical works
    #    (a rainy street, a thunderstorm) only appear when their weather is forecast.
    weights = [1.0] * len(pool)
    if settings.weather_mode:
        active = (set(forecast) | {t for t, p in settings.weather.items() if p is Preference.ALWAYS}) - never_weather
        untopical = [w for w in pool if not w.topical or w.weather & active]
        if untopical:
            pool = untopical
        if active:
            fitting = [w for w in pool if not any(CONFLICTS.get(tag, frozenset()) & active for tag in w.weather)]
            if fitting:
                pool = fitting
            weights = [MATCH_WEIGHT if w.weather & active else 1.0 for w in pool]

    # 4. No repeats within the window; fall back to the least recently shown.
    cutoff = today - dt.timedelta(days=settings.repeat_days)
    fresh = [i for i, w in enumerate(pool) if history.get(w.id, dt.date.min) <= cutoff]
    if fresh:
        chosen_from = [pool[i] for i in fresh]
        weights = [weights[i] for i in fresh]
    else:
        oldest = min(history.get(w.id, dt.date.min) for w in pool)
        indices = [i for i, w in enumerate(pool) if history.get(w.id, dt.date.min) == oldest]
        chosen_from = [pool[i] for i in indices]
        weights = [weights[i] for i in indices]
    return Pool(works=chosen_from, weights=weights, reasons=reasons)


def choose(
    works: Iterable[Work],
    settings: Settings,
    *,
    today: dt.date,
    season: str,
    forecast: frozenset[str] = frozenset(),
    history: Mapping[str, dt.date] | None = None,
    exclude: Iterable[str] = (),
    rng: random.Random | None = None,
) -> Choice | None:
    """Choose a work from the candidates, or return None when no work is allowed at all."""
    rng = rng or random.Random()
    pool = candidates(works, settings, today=today, season=season, forecast=forecast, history=history, exclude=exclude)
    if pool is None:
        return None
    chosen = rng.choices(pool.works, weights=pool.weights, k=1)[0]
    reasons = list(pool.reasons)
    if settings.weather_mode and forecast and chosen.weather & set(forecast):
        reasons.append("matches the forecast: " + ", ".join(sorted(chosen.weather & set(forecast))))
    return Choice(id=chosen.id, reason="; ".join(reasons) or "any", pool_size=len(pool.works))
