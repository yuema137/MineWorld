"""The town plan: allocations against the cited tables, invariants, refusals (pr-large-towns.md §6.2 C2)."""

from __future__ import annotations

from collections import Counter
from typing import cast

import pytest

from conftest import REPOSITORY
from town_data import TownRefused, load_spec, load_tables
from town_geometry import frontages, read_base
from town_plan import TownPlan, largest_remainder, plan

SPEC = REPOSITORY / "worlds" / "_specs" / "larkfield.yaml"
TABLES = load_tables()
FRONTAGES = frontages(read_base(REPOSITORY / "worlds" / "market-town"))


def _plan(residents: int, seed: int = 1) -> TownPlan:
    return plan(load_spec(SPEC), TABLES, residents, seed, FRONTAGES)


def _sizes(town: TownPlan) -> Counter[str]:
    return Counter(str(h.adults) for h in town.households)


@pytest.mark.parametrize("residents", [30, 100])
def test_households_match_the_census_distribution_within_one_household(residents: int) -> None:
    town = _plan(residents)
    assert sum(h.adults for h in town.households) == residents
    for size, target in town.targets["adults-per-household"].items():
        assert abs(_sizes(town)[size] - target) <= 1, (size, _sizes(town)[size], target)
    structures = Counter(h.structure for h in town.homes)
    for structure, target in town.targets["structure"].items():
        assert abs(structures[structure] - target) <= 1, (structure, structures[structure], target)


@pytest.mark.parametrize("residents", [30, 100])
def test_employment_is_the_bls_ratio_and_every_shop_is_staffed(residents: int) -> None:
    town = _plan(residents)
    assert abs(len(town.jobs) - round(0.601 * residents)) <= 1
    at_home = sum(1 for job in town.jobs if job.workplace is None)
    assert at_home == round(0.275984 * len(town.jobs))
    staffed = {job.workplace for job in town.jobs}
    assert all(w.key in staffed for w in town.workplaces if w.shop)
    assert all(job.wage_cents >= 1775 for job in town.jobs)
    for job in town.jobs:
        assert job.shift[0] < job.shift[1]


@pytest.mark.parametrize("residents", [30, 100, 300])
def test_same_sex_couples_are_allocated_at_the_acs_share(residents: int) -> None:
    town = _plan(residents)
    couples = [h for h in town.households if h.kind == "couple"]
    same = sum(1 for h in couples if h.same_sex)
    assert all(h.kind == "couple" for h in town.households if h.same_sex)
    target = town.targets["couples"]["same-sex"]
    assert target == pytest.approx(0.020417 * len(couples))
    assert abs(same - target) <= 0.5  # largest remainder over two cells


def test_every_household_has_a_home_of_its_own() -> None:
    town = _plan(100)
    homes = [h.home for h in town.households]
    assert len(homes) == len(set(homes)) == len(town.homes)


def test_the_same_seed_gives_the_same_plan_and_another_seed_moves_only_who_lives_where() -> None:
    assert _plan(30, 1) == _plan(30, 1)
    one, two = _plan(30, 1), _plan(30, 2)
    assert [h.home for h in one.households] != [h.home for h in two.households]
    assert _sizes(one) == _sizes(two)
    assert Counter(h.structure for h in one.homes) == Counter(h.structure for h in two.homes)
    assert len(one.jobs) == len(two.jobs)


@pytest.mark.parametrize("residents", [10, 17, 30, 45, 73, 100, 150, 220, 300])
def test_the_plan_is_feasible_and_consistent_from_10_to_300(residents: int) -> None:
    town = _plan(residents)
    assert sum(h.adults for h in town.households) == residents
    for size, target in town.targets["adults-per-household"].items():
        assert abs(_sizes(town)[size] - target) <= 1.5, (residents, size)
    occupants = [lot.occupant for lot in town.lots]
    assert len(occupants) == len(set(occupants))
    for home in town.homes:
        assert home.key in occupants or home.block is not None
    for segment in town.segments:
        for side in ("north", "south"):
            row = sorted(
                (lot for lot in town.lots if lot.segment == segment.key and lot.side == side),
                key=lambda lot: lot.index,
            )
            assert sum(lot.width for lot in row) <= segment.lots_per_side


def test_largest_remainder_keeps_the_total() -> None:
    assert largest_remainder(15, {"a": 0.337654, "b": 0.494967, "c": 0.110868, "d": 0.056511}) == {
        "a": 5,
        "b": 7,
        "c": 2,
        "d": 1,
    }  # 5.06, 7.42, 1.66, 0.85: the floors leave 2, which go to the largest remainders, d then c


def test_fewer_than_two_residents_is_refused() -> None:
    with pytest.raises(TownRefused, match="at least 2"):
        _plan(1)


def test_a_spec_whose_shops_outnumber_the_jobs_on_site_is_refused() -> None:
    spec = load_spec(SPEC)
    places = cast(list[object], spec.document["places"])
    for i in range(12):
        places.append(
            {
                "key": f"kiosk-{i}",
                "from": "store",
                "name": f"Kiosk {i}",
                "tags": ["shop"],
                "shop": {"corner-store": ["apple"]},
                "positions": [
                    {
                        "soc": "412011",
                        "title": "cashier",
                        "weight": 1,
                        "shifts": [["08:00", "16:00"]],
                    }
                ],
            }
        )
    with pytest.raises(TownRefused, match="cannot staff every shop"):
        plan(spec, TABLES, 10, 1, FRONTAGES)


def test_a_street_segment_too_short_for_one_lot_is_refused() -> None:
    spec = load_spec(SPEC)
    geometry = cast(dict[str, dict[str, dict[str, int]]], spec.document["geometry"])
    geometry["street"]["segment_max_mm"]["value"] = 15000
    with pytest.raises(TownRefused, match="a segment holds no lot"):
        plan(spec, TABLES, 30, 1, FRONTAGES)


def test_a_lot_wider_than_its_segment_is_refused() -> None:
    with pytest.raises(TownRefused, match="lots wide"):
        plan(load_spec(SPEC), TABLES, 30, 1, {**FRONTAGES, "cafe": 400_000})
