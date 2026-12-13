"""People, routines, personas and money (pr-large-towns.md §6.2 C4), on a sampled cast made here, so no binary is
needed; test_town_real.py runs the attribute sampler itself."""

from __future__ import annotations

import random
import re
from collections import Counter
from typing import cast

import pytest

from conftest import REPOSITORY
from town_data import Table, TownRefused, load_spec, load_tables
from town_geometry import frontages, read_base
from town_people import (
    Resident,
    Sampled,
    check_persona,
    persona,
    proof_bound,
    read_economy,
    residents,
    routine,
)
from town_plan import Household, TownPlan, plan

SPEC = REPOSITORY / "worlds" / "_specs" / "larkfield.yaml"
BASE = REPOSITORY / "worlds" / "market-town"
TABLES = load_tables()
LABEL = re.compile(r"^[a-z0-9-]{1,32}$")


def _cast(n: int, seed: int = 3) -> list[Sampled]:
    rng = random.Random(seed)
    ancestries = ["white", "hispanic-or-latino", "asian", "black", "multiracial-or-other"]
    return [
        Sampled(rng.choice(["female", "male"]), rng.randint(20, 88), rng.choice(ancestries))
        for _ in range(n)
    ]


def _town(n: int) -> tuple[TownPlan, list[Resident]]:
    town = plan(load_spec(SPEC), TABLES, n, 1, frontages(read_base(BASE)))
    return town, residents(town, TABLES, _cast(n))


@pytest.mark.parametrize("n", [30, 100])
def test_households_names_and_jobs(n: int) -> None:
    town, people = _town(n)
    assert len(people) == n
    assert len({p.key for p in people}) == n  # full names unique, so keys are too
    assert sum(1 for p in people if p.job) == len(town.jobs)
    by_home = Counter(p.household.home for p in people)
    assert all(by_home[h.home] == h.adults for h in town.households)
    for household in town.households:
        members = [p for p in people if p.household.home == household.home]
        if household.kind == "couple":
            assert len({p.name.split(" ", 1)[1] for p in members}) == 1, members
            assert members[0].sampled.sex != members[1].sampled.sex, members


def test_older_adults_are_employed_less_often_than_prime_age_adults() -> None:
    _, people = _town(300)

    def rate(lo: int, hi: int) -> float:
        group = [p for p in people if lo <= p.sampled.age < hi]
        return sum(1 for p in group if p.job) / len(group)

    assert rate(65, 120) < rate(25, 55)


def test_a_duplicate_full_name_is_redrawn() -> None:
    town = plan(load_spec(SPEC), TABLES, 30, 1, frontages(read_base(BASE)))
    tables = dict(TABLES)
    # A surname table with a single name forces collisions; the given names are redrawn until unique.
    surnames = tables["names-surname"]
    first = cast(dict[str, object], cast(list[object], surnames.section("surnames")["rows"])[0])
    row: dict[str, object] = dict(first)
    row["percent"] = {
        a: 100.0 for a in ("white", "hispanic-or-latino", "asian", "black", "multiracial-or-other")
    }
    section: dict[str, object] = {**surnames.section("surnames"), "rows": [row]}
    document: dict[str, object] = {**surnames.document, "surnames": section}
    tables["names-surname"] = Table("names-surname", document)
    people = residents(town, tables, _cast(30))
    assert len({p.name for p in people}) == 30
    assert {p.name.split(" ", 1)[1] for p in people} == {"Smith"}


@pytest.mark.parametrize("n", [30, 100])
def test_every_routine_keeps_schedule_s_rules_and_work_is_punctual(n: int) -> None:
    town, people = _town(n)
    rng = random.Random(1)
    places = {w.key for w in town.workplaces} | {h.key for h in town.homes}
    for person in people:
        day = routine(person, person.household.home, TABLES, ["cafe", "store"], ["park"], rng)
        assert 2 <= len(day) <= 24
        times = [str(s["from"]) for s in day]
        assert times == sorted(times) and len(set(times)) == len(times)
        assert all(LABEL.match(str(s["label"])) and s["place"] in places for s in day)
        work = [s for s in day if s["label"] == "work"]
        if person.job:
            assert work == [day[0]] and work[0]["punctual"] is True
            assert work[0]["place"] == (person.job.workplace or person.household.home)
        else:
            assert not work
        assert day[-1]["place"] == person.household.home


def test_meal_and_errand_hours_come_from_the_atus_rows() -> None:
    _, people = _town(100)
    idle = next(p for p in people if p.job is None)
    hours = Counter(
        str(routine(idle, "home", TABLES, ["cafe"], ["park"], random.Random(s))[1]["from"])
        for s in range(50)
    )
    assert hours == Counter({"12:00": 50})  # lunch: the eating row's midday peak, ATUS A-3 2025


def test_personas_hold_only_the_person_s_own_facts() -> None:
    _, people = _town(100)
    names = {p.name for p in people}
    workplaces = _all_places()
    for person in people:
        text = str(persona(person, workplaces, "a house at 101 Elm Street")["summary"])
        assert not any(other in text for other in names), text
        assert len(text.encode()) <= 280


def _all_places() -> dict[str, str]:
    town = plan(load_spec(SPEC), TABLES, 100, 1, frontages(read_base(BASE)))
    return {w.key: w.name for w in town.workplaces}


@pytest.mark.parametrize(
    "text",
    [
        "Is friends with Ana Lee.",
        "Prefers the café.",
        "Likes to spread the word.",
        "Reads the news.",
    ],
)
def test_a_persona_with_a_preregistered_forbidden_word_is_refused(text: str) -> None:
    with pytest.raises(TownRefused, match="forbidden word"):
        check_persona("someone", text)


def test_a_persona_naming_a_neighbour_as_a_friend_is_refused() -> None:
    _, people = _town(30)
    person = people[0]
    household = Household(
        person.household.index,
        person.household.adults,
        person.household.kind,
        "is friends with " + people[1].name,
    )
    with pytest.raises(TownRefused, match="forbidden word"):
        persona(
            Resident(person.key, person.name, person.sampled, household, person.job),
            _all_places(),
            household.home,
        )


def test_savings_outlast_300_days_of_the_dearest_food() -> None:
    town, _ = _town(100)
    bound = proof_bound(read_economy(BASE), town.workplaces)
    assert bound <= 1_000_000  # USD 10 000, Market Town's smallest savings (FE-b §5)
    assert bound == 960_000  # 300 days x 2 000 kcal x 1.60 cents per kcal (the croissant, FE-b §3)
