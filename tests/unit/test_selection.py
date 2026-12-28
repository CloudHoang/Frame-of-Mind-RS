import datetime as dt
import random

import pytest

from frame_of_mind.selection import Preference, Settings, Work, candidates, choose, occasions_on, season_for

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


@pytest.mark.parametrize(
    ("day", "expected"),
    [
        (dt.date(2026, 12, 24), {"christmas"}),
        (dt.date(2026, 12, 26), {"christmas"}),
        (dt.date(2026, 12, 27), set()),
        (dt.date(2026, 12, 31), {"new_years_eve"}),
        (dt.date(2027, 4, 27), {"kings_day"}),
        (dt.date(2025, 4, 26), {"kings_day"}),  # the 27th was a Sunday
        (dt.date(2025, 4, 27), set()),
        (dt.date(2027, 7, 4), {"independence_day"}),
        (dt.date(2027, 7, 14), {"bastille_day"}),
        (dt.date(2027, 11, 11), {"armistice_day"}),
        (dt.date(2027, 5, 8), {"ww2_remembrance"}),
        (dt.date(2027, 5, 4), set()),
    ],
)
def test_occasions_on(day, expected):
    assert occasions_on(day) == expected


def test_ww2_remembrance_in_the_netherlands():
    assert occasions_on(dt.date(2027, 5, 4), "NL") == {"ww2_remembrance"}
    assert occasions_on(dt.date(2027, 5, 5), "NL") == {"ww2_remembrance"}
    assert occasions_on(dt.date(2027, 5, 8), "NL") == set()


def festive_works():
    return [
        Work("nativity", frozenset({"winter"}), occasions=frozenset({"christmas"})),
        Work("liberty", occasions=frozenset({"bastille_day"}), nudity=True, violence=True),
        Work("harbour"),
        Work("skaters", frozenset({"winter"})),
    ]


def ids(pool):
    return {w.id for w in pool.works}


def test_occasion_works_take_over_on_their_day():
    s = Settings(occasions={"christmas": True})
    pool = candidates(festive_works(), s, today=dt.date(2026, 12, 25), season="winter")
    assert ids(pool) == {"nativity"}
    assert pool.reasons == ["christmas"]


def test_occasion_works_stay_out_on_other_days():
    s = Settings(occasions={"christmas": True})
    assert ids(candidates(festive_works(), s, today=dt.date(2026, 12, 28), season="winter")) == {"harbour", "skaters"}


def test_occasion_off():
    s = Settings(occasions={"christmas": False})
    assert ids(candidates(festive_works(), s, today=dt.date(2026, 12, 25), season="winter")) == {"harbour", "skaters"}


def test_occasion_content_switches():
    day = dt.date(2027, 7, 14)
    on = {"bastille_day": True}
    assert "liberty" not in ids(candidates(festive_works(), Settings(occasions=on), today=day, season="summer"))
    only_nudity = Settings(occasions=on, occasion_nudity=True)
    assert "liberty" not in ids(candidates(festive_works(), only_nudity, today=day, season="summer"))
    both = Settings(occasions=on, occasion_nudity=True, occasion_violence=True)
    assert ids(candidates(festive_works(), both, today=day, season="summer")) == {"liberty"}
    general = Settings(occasions=on, allow_nudity=True, occasion_violence=True)
    assert ids(candidates(festive_works(), general, today=day, season="summer")) == {"liberty"}
    # The occasion switches do not apply on other days.
    assert "liberty" not in ids(candidates(festive_works(), both, today=dt.date(2027, 7, 15), season="summer"))


def test_occasion_works_do_not_repeat_within_the_occasion():
    works = [Work(f"xmas-{i}", occasions=frozenset({"christmas"})) for i in range(3)] + [Work("harbour")]
    s = Settings(occasions={"christmas": True})
    history = {"xmas-0": dt.date(2026, 12, 24), "xmas-1": dt.date(2025, 12, 25)}
    assert ids(candidates(works, s, today=dt.date(2026, 12, 25), season="winter", history=history)) == {
        "xmas-1",
        "xmas-2",
    }  # last year is fine


def test_occasion_defaults_by_country():
    nl = Settings.occasion_defaults("NL")
    assert nl == {
        "christmas": True,
        "new_years_eve": True,
        "kings_day": True,
        "independence_day": False,
        "bastille_day": False,
        "armistice_day": False,
        "ww2_remembrance": True,
    }
    assert Settings.occasion_defaults(None)["kings_day"] is False
    assert Settings.occasion_defaults("US")["independence_day"] is True
