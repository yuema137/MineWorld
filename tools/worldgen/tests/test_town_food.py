"""The first groceries (pr-day-one-residents.md §4.1, D1-a C2), in two towns: Larkfield, and Saltmarsh, which is made up
here and shipped nowhere. Saltmarsh's one shop sells hardtack, dried fish and cider; its people use 1 800 kcal a day; its
own settings replace every one of the table's but the share eaten at home."""

from __future__ import annotations

import random
import re
from collections.abc import Mapping, Sequence
from pathlib import Path
from statistics import mean
from typing import Any, cast

import pytest

from conftest import REPOSITORY, SCHEMAS
from town_data import Spec, TownRefused, load_spec, load_tables
from town_food import (
    Adult,
    Dealt,
    FirstFood,
    Food,
    deal,
    foods_on_sale,
    main_food,
    read_settings,
)
from town_people import Economy, read_economy
from town_plan import Workplace, plan

LARKFIELD = load_spec(REPOSITORY / "worlds" / "_specs" / "larkfield.yaml")
TABLE = load_tables()["groceries"]
RICH = 10**9
SHARE = 0.66

FISH_AND_CIDER = {"dried-fish": 250, "cider": 180}
SALTMARSH_KCAL = {"hardtack": 900, **FISH_AND_CIDER, "rope": 0}
CHANDLERY = Workplace(
    key="chandlery",
    name="The Chandlery",
    template="chandlery",
    tags=("provisions",),
    shop=(("chandler", tuple(SALTMARSH_KCAL)),),
    organization="chandler",
    station=False,
)
SALTMARSH_ECONOMY = Economy(
    prices={"chandler": {"hardtack": 300, "dried-fish": 200, "cider": 150, "rope": 900}},
    hours={"chandler": ["08:00", "20:00"]},
    kcal=SALTMARSH_KCAL,
    kcal_per_day=1800,
)


def _saltmarsh(**stated: float) -> Spec:
    numbers = {"days_least": 0.5, "days_most": 1.5, "items_most": 3, **stated}
    first: dict[str, Any] = {k: {"value": v, "source": "tide-book"} for k, v in numbers.items()}
    made = {"hardtack": 6, "dried-fish": 3, "cider": 3, "rope": 1}
    document = {
        "first_food": {"shops": ["chandlery"], **first},
        "food": {"production": {"chandler": {"produces": made, "source": "tide-book"}}},
    }
    source = {"cite": "made up", "url": "none", "status": "authored"}
    return Spec(document, {"tide-book": source}, Path("saltmarsh.yaml"))


SALTMARSH = read_settings(TABLE, _saltmarsh())
SALTMARSH_FOODS = foods_on_sale(_saltmarsh(), [CHANDLERY], SALTMARSH_ECONOMY)
WITHOUT_HARDTACK = [food for food in SALTMARSH_FOODS if food.kind != "hardtack"]


def _larkfield() -> tuple[FirstFood, list[Food], int]:
    base = LARKFIELD.base(REPOSITORY)
    economy = read_economy(base)
    town = plan(LARKFIELD, load_tables(), 30, 1, _frontages(base))
    foods = foods_on_sale(LARKFIELD, town.workplaces, economy)
    return read_settings(TABLE, LARKFIELD), foods, economy.kcal_per_day


def _frontages(base: Path) -> Mapping[str, int]:
    from town_geometry import frontages, read_base

    return frontages(read_base(base))


def _adults(n: int, kcal: int) -> list[Adult]:
    return [Adult(f"adult-{i}", kcal) for i in range(n)]


def _household(
    adults: Sequence[Adult],
    foods: Sequence[Food],
    settings: FirstFood,
    seed: int = 1,
    money: int = RICH,
) -> Dealt:
    main = main_food(foods, adults, settings)
    return deal(adults, money, foods, main, settings, random.Random(seed))


def _kcal(dealt: Dealt, foods: Sequence[Food]) -> dict[str, int]:
    energy = {food.kind: food.kcal for food in foods}
    return {k: sum(energy[i] * n for i, n in held.items()) for k, held in dealt.holdings.items()}


def test_a_town_states_its_own_numbers_and_keeps_the_tables_others() -> None:
    assert FirstFood(SHARE, 0.5, 1.5, 3) == SALTMARSH
    assert read_settings(TABLE, LARKFIELD) == FirstFood(SHARE, 1.0, 2.5, 4)
    assert read_settings(TABLE, _saltmarsh(at_home=0.9)).at_home == 0.9


def test_the_ceiling_of_items_is_what_the_inventory_lets_a_person_hold() -> None:
    schema = (SCHEMAS / "section-holdings.schema.json").read_text(encoding="utf-8")
    said = re.search(r"at most (\d+) items", schema)
    assert said and int(said[1]) == TABLE.value("person_holds")


@pytest.mark.parametrize(
    ("stated", "named"),
    [
        ({"items_most": 7}, "items_most.*7 is not a whole number from 1 to 6"),
        ({"items_most": 2.5}, "items_most"),
        ({"items_most": 0}, "items_most"),
        ({"days_least": 0}, "days_least"),
        ({"days_least": 2}, "days_least.*days_most"),
        ({"at_home": 1.2}, "at_home"),
    ],
)
def test_a_setting_that_cannot_be_is_refused_by_name(stated: dict[str, float], named: str) -> None:
    with pytest.raises(TownRefused, match=named):
        read_settings(TABLE, _saltmarsh(**stated))


def test_the_foods_are_what_nourishes_in_the_shops_the_town_names() -> None:
    assert [(f.kind, f.price, f.weight) for f in SALTMARSH_FOODS] == [
        ("cider", 150, 3),
        ("dried-fish", 200, 3),
        ("hardtack", 300, 6),
    ]
    _, foods, _ = _larkfield()
    assert "coffee" not in {f.kind for f in foods}
    ropewalk = Workplace(
        "ropewalk", "Ropes", "x", (), (("chandler", ("rope",)),), "chandler", False
    )
    for shops, why in (
        (["ropewalk"], "ropewalk.*sells no food"),
        (["inn"], "inn"),
        ([], "no shop"),
    ):
        spec = _saltmarsh()
        cast(dict[str, Any], spec.document["first_food"])["shops"] = shops
        with pytest.raises(TownRefused, match=why):
            foods_on_sale(spec, [CHANDLERY, ropewalk], SALTMARSH_ECONOMY)


def test_the_main_food_is_chosen_by_energy() -> None:
    people = _adults(3, 1800)
    assert main_food(SALTMARSH_FOODS, people, SALTMARSH).kind == "hardtack"
    # Of two that cover the least days, the smaller; it must cover them for the hungriest adult.
    cheese = Food("cheese", 700, 500, 1)
    assert main_food([*SALTMARSH_FOODS, cheese], people, SALTMARSH).kind == "cheese"
    hungrier = [*people, Adult("rower", 2400)]
    assert main_food([*SALTMARSH_FOODS, cheese], hungrier, SALTMARSH).kind == "hardtack"


def test_food_too_small_for_the_least_days_takes_more_items_or_refuses_the_town() -> None:
    people = _adults(1, 1800)
    # 594 kcal at least: three fish at 250, which is also all that three hands hold.
    capped = 0
    for seed in range(200):
        dealt = _household(people, WITHOUT_HARDTACK, SALTMARSH, seed)
        assert dealt.holdings == {"adult-0": {"dried-fish": 3}}
        assert dealt.short == ()
        capped += dealt.capped
        assert dealt.capped == (round(1188 * dealt.days / 250) > 3)
    assert 0 < capped < 200
    two = read_settings(TABLE, _saltmarsh(items_most=2))
    with pytest.raises(
        TownRefused, match=r"dried-fish.*250 kcal.*0\.5 days.*days_least.*items_most"
    ):
        _household(people, WITHOUT_HARDTACK, two)


def test_everybody_gets_their_own_least_first() -> None:
    # Of two adults one uses much more: with fish only, 0.5 days are 2 fish for one and 3 for the other.
    people = [Adult("keeper", 1200), Adult("rower", 2200)]
    settings = FirstFood(SHARE, 0.5, 0.5, 3)
    dealt = _household(people, [Food("dried-fish", 250, 200, 1)], settings)
    assert dealt.holdings == {
        "keeper": {"dried-fish": 2},
        "rower": {"dried-fish": 3},
    }


def test_money_is_a_ceiling_and_a_poor_household_is_named() -> None:
    people = _adults(2, 1800)
    one = _household(people, SALTMARSH_FOODS, SALTMARSH, money=300)
    assert one.holdings == {"adult-0": {"hardtack": 1}, "adult-1": {}}
    assert one.short == ("adult-1",)
    # Too poor for the main food, it still gets what its money buys.
    cider = _household(people, SALTMARSH_FOODS, SALTMARSH, money=199)
    assert sorted(cider.holdings.values(), key=len) == [{}, {"cider": 1}]
    assert cider.short == ("adult-0", "adult-1")
    for seed in range(200):
        dealt = _household(people, SALTMARSH_FOODS, SALTMARSH, seed, money=1000)
        price = {food.kind: food.price for food in SALTMARSH_FOODS}
        spent = sum(price[k] * n for held in dealt.holdings.values() for k, n in held.items())
        assert spent <= 1000
    assert _household(people, SALTMARSH_FOODS, SALTMARSH, money=0).holdings == {
        "adult-0": {},
        "adult-1": {},
    }


@pytest.mark.parametrize(("adults", "furthest"), [(1, 0.6), (2, 0.3), (4, 0.15)])
def test_what_is_dealt_follows_the_days_drawn(adults: int, furthest: float) -> None:
    settings, foods, kcal = _larkfield()
    people = _adults(adults, kcal)
    main = main_food(foods, people, settings)
    rng = random.Random(adults)
    gaps: list[float] = []
    for _ in range(1000):
        dealt = deal(people, RICH, foods, main, settings, rng)
        energy = _kcal(dealt, foods)
        a_day = kcal * settings.at_home
        gaps.append(sum(energy.values()) / (a_day * adults) - dealt.days)
        assert settings.days_least <= dealt.days <= settings.days_most
        assert min(energy.values()) >= a_day * settings.days_least
        assert max(sum(h.values()) for h in dealt.holdings.values()) <= settings.items_most
        assert not dealt.capped and not dealt.short
    assert abs(mean(gaps)) < 0.1
    assert max(abs(gap) for gap in gaps) <= furthest


def test_the_same_seed_deals_the_same() -> None:
    settings, foods, kcal = _larkfield()
    people = _adults(3, kcal)
    assert _household(people, foods, settings, 7) == _household(people, foods, settings, 7)
    assert len({str(_household(people, foods, settings, s).holdings) for s in range(20)}) > 3


def test_a_small_thing_is_dealt_only_if_it_brings_the_household_nearer() -> None:
    """Over 200 draws, a fish somebody was dealt left them nearer to their target than without it."""
    foods = [Food("hardtack", 900, 300, 6), Food("dried-fish", 250, 200, 3)]
    with_fish = 0
    for seed in range(200):
        dealt = _household([Adult("ada", 1800)], foods, SALTMARSH, seed)
        target, total = 1800 * SHARE * dealt.days, _kcal(dealt, foods)["ada"]
        if dealt.holdings["ada"].get("dried-fish"):
            with_fish += 1
            assert abs(total - target) < abs(total - 250 - target), (seed, dealt)
    assert with_fish > 20
