import datetime as dt
import random

import pytest

from frame_of_mind.selection import Preference, Settings, Work, candidates, choose, season_for

TODAY = dt.date(2027, 1, 15)


def works():
    return [
        Work("skaters", frozenset({"winter"}), frozenset({"freezing"})),
        Work("snowfield", frozenset({"winter"}), frozenset({"snow"})),
        Work("harbour", frozenset(), frozenset()),
        Work("poppies", frozenset({"summer"}), frozenset({"sunny", "hot"})),
        Work("storm", frozenset({"summer"}), frozenset({"storm"})),
        Work("blossom", frozenset({"spring"}), frozenset()),
    ]


def run(settings=None, n=400, **kwargs):
    rng = random.Random(1)
    counts = {}
    for _ in range(n):
        c = choose(works(), settings or Settings(), today=TODAY, rng=rng, **kwargs)
        counts[c.id] = counts.get(c.id, 0) + 1
    return counts


@pytest.mark.parametrize(
    ("day", "southern", "season"),
    [
        (dt.date(2027, 1, 1), False, "winter"),
        (dt.date(2027, 3, 1), False, "spring"),
        (dt.date(2027, 8, 31), False, "summer"),
        (dt.date(2027, 11, 30), False, "autumn"),
        (dt.date(2027, 12, 1), False, "winter"),
        (dt.date(2027, 1, 1), True, "summer"),
        (dt.date(2027, 7, 1), True, "winter"),
    ],
)
def test_season_for(day, southern, season):
    assert season_for(day, southern) == season


def test_season_sets_the_pool():
    assert set(run(season="winter")) == {"skaters", "snowfield", "harbour"}


def test_season_mode_off_uses_everything():
    assert set(run(Settings(season_mode=False), season="winter")) == {w.id for w in works()}


def test_always_season_joins_the_pool():
    s = Settings()
    s.seasons["spring"] = Preference.ALWAYS
    assert "blossom" in run(s, season="winter")


def test_never_wins_over_always_and_season():
    s = Settings()
    s.seasons["winter"] = Preference.NEVER
    assert set(run(s, season="winter")) == {"harbour"}


def test_never_weather_excludes():
    s = Settings()
    s.weather["freezing"] = Preference.NEVER
    assert "skaters" not in run(s, season="winter", forecast=frozenset({"freezing"}))


def test_weather_boosts_matching_works():
    counts = run(season="winter", forecast=frozenset({"freezing"}))
    assert counts["skaters"] > 2 * counts["harbour"]


def test_weather_mode_off_ignores_forecast():
    counts = run(Settings(weather_mode=False), season="winter", forecast=frozenset({"freezing"}))
    assert counts["skaters"] < 2 * counts["harbour"]


def test_contradicting_works_left_out():
    assert set(run(Settings(season_mode=False), season="summer", forecast=frozenset({"hot"}))) == {
        "harbour",
        "poppies",
        "storm",
        "blossom",
    }


def test_weather_never_empties_the_pool():
    only_snow = [Work("snowfield", frozenset(), frozenset({"snow"}))]
    c = choose(only_snow, Settings(), today=TODAY, season="summer", forecast=frozenset({"hot"}))
    assert c.id == "snowfield"


def test_always_weather_counts_as_forecast():
    s = Settings()
    s.weather["freezing"] = Preference.ALWAYS
    counts = run(s, season="winter")
    assert counts["skaters"] > 2 * counts["harbour"]


def test_recent_works_are_skipped():
    history = {"skaters": TODAY - dt.timedelta(days=3), "snowfield": TODAY - dt.timedelta(days=100)}
    assert set(run(season="winter", history=history)) == {"snowfield", "harbour"}


def test_falls_back_to_least_recently_shown():
    history = {
        "skaters": TODAY - dt.timedelta(days=1),
        "snowfield": TODAY - dt.timedelta(days=5),
        "harbour": TODAY - dt.timedelta(days=2),
    }
    assert set(run(season="winter", history=history)) == {"snowfield"}


def test_excluded_ids():
    assert "harbour" not in run(season="winter", exclude={"harbour"})


def test_content_rules():
    ws = [Work("a", nudity=True), Work("b")]
    assert choose(ws, Settings(), today=TODAY, season="winter").id == "b"
    assert choose([Work("a", violence=True)], Settings(), today=TODAY, season="winter") is None


def test_nothing_allowed_returns_none():
    assert choose([], Settings(), today=TODAY, season="winter") is None


def topical_works():
    return [Work("rainy-street", weather=frozenset({"rain"}), topical=True), Work("harbour")]


def test_topical_work_needs_its_weather():
    rng = random.Random(1)
    chosen = {
        choose(topical_works(), Settings(), today=TODAY, season="winter", forecast=frozenset({"sunny"}), rng=rng).id
        for _ in range(100)
    }
    assert chosen == {"harbour"}


def test_topical_work_shown_when_forecast():
    rng = random.Random(1)
    chosen = {
        choose(topical_works(), Settings(), today=TODAY, season="winter", forecast=frozenset({"rain"}), rng=rng).id
        for _ in range(100)
    }
    assert "rainy-street" in chosen


def test_topical_work_with_always():
    s = Settings()
    s.weather["rain"] = Preference.ALWAYS
    rng = random.Random(1)
    chosen = {choose(topical_works(), s, today=TODAY, season="winter", rng=rng).id for _ in range(100)}
    assert "rainy-street" in chosen


def test_topical_work_ignored_when_weather_mode_off():
    rng = random.Random(1)
    chosen = {
        choose(topical_works(), Settings(weather_mode=False), today=TODAY, season="winter", rng=rng).id
        for _ in range(100)
    }
    assert chosen == {"rainy-street", "harbour"}


def test_topical_never_empties_the_pool():
    only = [Work("rainy-street", weather=frozenset({"rain"}), topical=True)]
    assert choose(only, Settings(), today=TODAY, season="winter").id == "rainy-street"


def test_candidates_match_choose():
    works = [Work("a", weather=frozenset({"sunny"})), Work("b"), Work("c", weather=frozenset({"snow"}))]
    pool = candidates(works, Settings(), today=TODAY, season="summer", forecast=frozenset({"sunny", "hot"}))
    assert [w.id for w in pool.works] == ["a", "b"]  # snow contradicts a hot day
    chances = pool.chances()
    assert chances["a"] > chances["b"]
    assert abs(sum(chances.values()) - 1) < 1e-9
    rng = random.Random(3)
    chosen = {
        choose(works, Settings(), today=TODAY, season="summer", forecast=frozenset({"sunny", "hot"}), rng=rng).id
        for _ in range(200)
    }
    assert chosen == {"a", "b"}
