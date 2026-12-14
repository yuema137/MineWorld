"""Stage 3 of the town generator: people, organizations and routines (pr-large-towns.md §5.3 steps 3-5, §6.2 C4).

```text
sample        sex, age and ancestry from the attribute sampler (`mineworld attributes resolve`), profile
              san-diego-county, the town's seed: the same draws the world's own sampler would make
households    couples are the nearest in age; housemates take the plan's household sizes
names         a given name by sex (Census 1990 first-name frequencies), a surname by ancestry (Census 2010
              surname shares); a couple and their relatives share one; full names unique (redrawn)
jobs          the plan's jobs to adults drawn by the BLS employment ratio of their age
routines      the shift, then one hour of errands at a food shop; or, without a job, errands at a food shop,
              then lunch, leisure and the evening at home (R1), at hours drawn from ATUS Table A-3's rows (D-LT-6)
persona       a summary of the person's own facts only (I-LT-4), refused if it holds a pre-registered phrase
money         Market Town's savings (USD 10 000 employed, 25 000 not), checked against 300 days of the
              dearest food per kcal the town sells (FE-b §5), refused if short
organizations one per employer: wages for 1 000 full shifts; a shop's stock, prices and hours from Market Town
```
"""

from __future__ import annotations

import json
import math
import random
import re
import subprocess
import tempfile
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

import yaml

from town_data import Node, Spec, Table, TownRefused
from town_plan import Household, Job, TownPlan, Workplace

type Doc = dict[str, object]

YEAR_SECONDS = 31_556_952
"""The Gregorian mean year in seconds, to turn the sampler's birth instant into an age in whole years."""
FORBIDDEN = re.compile(
    r"\b(friend|avoid|prefer|dislike|tell|spread|mention|news)\w*", re.IGNORECASE
)
"""The pre-registrations' forbidden words: T1 friend/avoid/prefer/dislike, T2 tell/spread/mention/news
(research plan §2.1 item 4). A persona that holds one, in any form, is refused."""
NAME_TRIES = 100
PROOF_DAYS = 300
"""Market Town's liquidity horizon (FE-b §5): no rule-driven resident runs out of money within 300 days."""
WAGE_SHIFTS = 1000
"""FE-b §4: an employer opens with the wages of 1 000 full shifts and no sale at all."""
OPENING_SHIFTS = 2
"""FE-b §4, §5.3: a shop opens with two full shifts' worth of stock."""
ERRAND_MINUTES = 60
"""An errand lasts one hour: ATUS Table A-3's resolution, the table the hours are drawn from."""


@dataclass(frozen=True)
class Sampled:
    sex: str
    age: int
    ancestry: str


def sample(binary: Path, packs: Path, residents: int, seed: str) -> list[Sampled]:
    """`residents` adults from the population profile, through the attribute sampler's own CLI."""
    with tempfile.TemporaryDirectory(prefix="larkfield-sample-") as raw:
        root = Path(raw) / "sample"
        (root / "people").mkdir(parents=True)
        (root / "places").mkdir()
        (root / "configure").mkdir()
        keys = [f"p{i:04d}" for i in range(residents)]
        world = {
            "world": {"id": "sample", "name": "Sample", "version": "0.1.0", "license": "MIT"},
            "mineworld": "^0.1",
            "requires": {"person-attributes": "^1", "populations-us": "^1"},
            "systems": ["presence", "attributes"],
            "configure": ["attributes"],
            "places": ["hall"],
            "population": keys,
            "seats": keys[:1],
        }
        (root / "world.yaml").write_text(yaml.safe_dump(world, sort_keys=False), encoding="utf-8")
        configure = {"format": 1, "profile": "san-diego-county", "seed": seed}
        (root / "configure" / "attributes.yaml").write_text(
            yaml.safe_dump(configure), encoding="utf-8"
        )
        (root / "places" / "hall.yaml").write_text("tags: [public]\n", encoding="utf-8")
        for key in keys:
            (root / "people" / f"{key}.yaml").write_text(
                "location: { place: hall }\n", encoding="utf-8"
            )
        command = [str(binary), "attributes", "resolve", str(root), "--json", "--packs", str(packs)]
        done = subprocess.run(command, capture_output=True, text=True, check=False)
        if done.returncode != 0:
            raise TownRefused("attribute sampler", done.stderr.strip() or f"exit {done.returncode}")
    people = cast(Node, json.loads(done.stdout)["people"])
    found: list[Sampled] = []
    for key in keys:
        values = cast(Node, cast(Node, people[key])["values"])

        def category(attribute: str, values: Node = values) -> str:
            return str(cast(Node, cast(Node, values[attribute])["value"])["category"])

        birth = int(cast(int, cast(Node, cast(Node, values["core.birth"])["value"])["instant"]))
        found.append(
            Sampled(category("core.natal-sex"), -birth // YEAR_SECONDS, category("core.ancestry"))
        )
    return found


def _draw(rng: random.Random, weights: Mapping[str, float]) -> str:
    keys = list(weights)
    return rng.choices(keys, weights=[weights[k] for k in keys])[0]


def _surname_weights(table: Table) -> dict[str, dict[str, float]]:
    rows = cast(list[Node], table.section("surnames")["rows"])
    by_ancestry: dict[str, dict[str, float]] = {}
    for row in rows:
        count = float(cast(float, row["count"]))
        for ancestry, percent in cast(Node, row["percent"]).items():
            weight = count * float(cast(float, percent)) / 100
            if weight > 0:
                by_ancestry.setdefault(ancestry, {})[str(row["name"])] = weight
    return by_ancestry


def slug(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


@dataclass(frozen=True)
class Resident:
    key: str
    name: str
    sampled: Sampled
    household: Household
    job: Job | None


def _households(plan: TownPlan, sampled: Sequence[Sampled], rng: random.Random) -> list[list[int]]:
    """The cast's indices for each household, in the plan's order.

    Couples are formed first, so that a partner of the wanted sex is still in the pool: each the nearest in age
    of the other sex, or of the same sex for a same-sex couple (ACS B09019's share, allocated in the plan),
    where the cast has one."""
    pool = list(range(len(sampled)))
    rng.shuffle(pool)
    groups: dict[int, list[int]] = {}
    for household in sorted(plan.households, key=lambda h: (h.kind != "couple", h.index)):
        first = pool.pop(0)
        group = [first]
        if household.kind == "couple":
            partner = min(
                pool,
                key=lambda i: (
                    (sampled[i].sex == sampled[first].sex) != household.same_sex,
                    abs(sampled[i].age - sampled[first].age),
                    i,
                ),
            )
            pool.remove(partner)
            group.append(partner)
        while len(group) < household.adults:
            group.append(pool.pop(0))
        groups[household.index] = group
    return [groups[household.index] for household in plan.households]


def _names(
    plan: TownPlan,
    tables: Mapping[str, Table],
    sampled: Sequence[Sampled],
    members: Sequence[Sequence[int]],
    rng: random.Random,
) -> dict[int, str]:
    """A unique full name per person: a couple and their relatives share a surname drawn by the first member's
    ancestry; everyone else draws their own."""
    given = {sex: tables["names-given"].distribution(sex) for sex in ("female", "male")}
    surnames = _surname_weights(tables["names-surname"])
    used: set[str] = set()
    names: dict[int, str] = {}
    for household, group in zip(plan.households, members, strict=True):
        shared = (
            _draw(rng, surnames[sampled[group[0]].ancestry]) if household.kind == "couple" else None
        )
        for person in group:
            surname = shared or _draw(rng, surnames[sampled[person].ancestry])
            for _ in range(NAME_TRIES):
                full = f"{_draw(rng, given[sampled[person].sex])} {surname}"
                if full not in used and slug(full) not in {slug(u) for u in used}:
                    break
            else:
                raise TownRefused(
                    f"name of {surname}", f"no unique full name in {NAME_TRIES} draws"
                )
            used.add(full)
            names[person] = full
    return names


def employment_ratio(tables: Mapping[str, Table], age: int) -> float:
    """The BLS employment-population ratio of the band `age` falls in; refused by name below the first band."""
    section = cast(Node, tables["labour"].section("by_age")["employment-population-ratio"])
    bands = cast(list[Node], section["bands"])
    below = [b for b in bands if int(cast(int, b["from"])) <= age]
    if not below:
        lowest = min(int(cast(int, b["from"])) for b in bands)
        raise TownRefused(f"age {age}", f"below the labour table's first band ({lowest})")
    return float(cast(float, max(below, key=lambda b: int(cast(int, b["from"])))["value"]))


def residents(
    plan: TownPlan, tables: Mapping[str, Table], sampled: Sequence[Sampled]
) -> list[Resident]:
    """Who lives in each household, their names and their jobs: deterministic in (plan, tables, sampled)."""
    rng = random.Random(f"larkfield-people:{plan.seed}:{plan.residents}")
    members = _households(plan, sampled, rng)
    names = _names(plan, tables, sampled, members, rng)
    # Who is employed: weighted by the BLS ratio of their age, without replacement (Efraimidis-Spirakis keys).
    ratio = {i: employment_ratio(tables, s.age) for i, s in enumerate(sampled)}
    keys = {i: rng.random() ** (1 / ratio[i]) for i in range(len(sampled))}
    employed = sorted(keys, key=lambda i: (-keys[i], i))[: len(plan.jobs)]
    jobs = list(plan.jobs)
    rng.shuffle(jobs)
    job_of = dict(zip(sorted(employed), jobs, strict=True))
    return [
        Resident(slug(names[p]), names[p], sampled[p], household, job_of.get(p))
        for household, group in zip(plan.households, members, strict=True)
        for p in group
    ]


def _hours(row: Sequence[int], window: range) -> dict[str, float]:
    return {str(h): float(row[h]) for h in window if row[h] > 0}


def _clock(minutes: int) -> str:
    return f"{minutes // 60:02d}:{minutes % 60:02d}"


def _minutes(clock: str) -> int:
    hours, minutes = clock.split(":")
    return int(hours) * 60 + int(minutes)


def _meal_peaks(row: Sequence[int]) -> list[int]:
    """The hours at which the eating row has a strict local maximum above the row's mean (ATUS A-3 2025: 08, 12,
    18; the same reading as LDL's `meal_times`, pr-lm-daily-life.md)."""
    mean = sum(row) / len(row)
    return [
        h for h in range(1, 23) if row[h] > row[h - 1] and row[h] > row[h + 1] and row[h] > mean
    ]


def routine(
    resident: Resident,
    home: str,
    tables: Mapping[str, Table],
    food: Sequence[str],
    rng: random.Random,
) -> list[Doc]:
    """The person's day (schedule's `routine`, ARC-32), from their job and ATUS's hours (D-LT-6)."""
    rows = cast(Node, tables["atus-timing"].section("by-hour")["rows"])
    eating = cast(list[int], rows["eating-and-drinking"])
    buying = cast(list[int], rows["purchasing-goods-and-services"])
    resting = cast(list[int], rows["leisure-and-sports"])
    breakfast, lunch, dinner = _meal_peaks(eating)
    job = resident.job
    if job is not None:
        start, end = _minutes(job.shift[0]), _minutes(job.shift[1])
        work_place = job.workplace or home
        segments: list[Doc] = [
            {"from": _clock(start), "place": work_place, "label": "work", "punctual": True}
        ]
        if end + ERRAND_MINUTES < 24 * 60:
            segments.append({"from": _clock(end), "place": rng.choice(food), "label": "errands"})
            segments.append({"from": _clock(end + ERRAND_MINUTES), "place": home, "label": "home"})
        else:
            segments.append({"from": _clock(end), "place": home, "label": "home"})
        return segments
    errand = int(_draw(rng, _hours(buying, range(breakfast, lunch))))
    outing = int(_draw(rng, _hours(resting, range(lunch + 1, dinner))))
    # Lunch and leisure are at home (operator ruling R1, 2026-12-13): ATUS A-3 says when people eat and rest,
    # not where, and whether to go out is the person's decision (needs, controllers), never authored here.
    return [
        {"from": _clock(errand * 60), "place": rng.choice(food), "label": "errands"},
        {"from": _clock(lunch * 60), "place": home, "label": "lunch"},
        {"from": _clock(outing * 60), "place": home, "label": "leisure"},
        {"from": _clock(dinner * 60), "place": home, "label": "home"},
    ]


def where_at(segments: Sequence[Doc], clock: str) -> str:
    """The place the routine names at `clock`: the last part begun by then, else the day's last part."""
    now = _minutes(clock)
    begun = [s for s in segments if _minutes(str(s["from"])) <= now]
    return str((begun or list(segments))[-1]["place"])


def persona(resident: Resident, workplace_names: Mapping[str, str], home_phrase: str) -> Doc:
    """A summary of the person's own facts and nothing else (I-LT-4); refused if a forbidden word appears."""
    decade = resident.sampled.age // 10 * 10
    job = resident.job
    if job is None:
        work = "Not in paid work."
    elif job.workplace is None:
        work = f"Works from home as {_article(job.title)} {job.title}."
    else:
        work = f"Works at {workplace_names[job.workplace]} as {_article(job.title)} {job.title}."
    others = resident.household.adults - 1
    household = (
        f"Lives alone in {home_phrase}."
        if others == 0
        else f"Shares {home_phrase} with {others} other adult{'s' if others > 1 else ''}."
    )
    summary = f"In their {decade}s. {work} {household}"
    check_persona(resident.key, summary)
    return {"summary": summary}


def _article(word: str) -> str:
    return "an" if word[:1].lower() in "aeiou" else "a"


def check_persona(key: str, text: str) -> None:
    match = FORBIDDEN.search(text)
    if match:
        raise TownRefused(
            f"persona of {key}", f"holds the pre-registered forbidden word {match.group(0)!r}"
        )


@dataclass(frozen=True)
class Economy:
    """What the base pack's shops charge and what its items nourish."""

    prices: Mapping[str, Mapping[str, int]]
    hours: Mapping[str, list[object]]
    kcal: Mapping[str, int]
    kcal_per_day: int


def read_economy(base: Path) -> Economy:
    prices: dict[str, dict[str, int]] = {}
    hours: dict[str, list[object]] = {}
    for path in sorted((base / "organizations").glob("*.yaml")):
        shop = cast(
            Node, cast(Node, yaml.safe_load(path.read_text(encoding="utf-8"))).get("economy", {})
        ).get("shop")
        if shop:
            prices[path.stem] = {
                str(k): int(cast(int, v)) for k, v in cast(Node, cast(Node, shop)["prices"]).items()
            }
            hours[path.stem] = cast(list[object], cast(Node, shop)["hours"])
    kcal: dict[str, int] = {}
    for path in sorted((base / "items").glob("*.yaml")):
        needs = cast(Node, yaml.safe_load(path.read_text(encoding="utf-8"))).get("needs")
        if needs:
            kcal[path.stem] = int(
                cast(int, cast(Node, cast(Node, needs)["nourishment"])["energy_kcal"])
            )
    needs_conf = cast(
        Node, yaml.safe_load((base / "configure" / "needs.yaml").read_text(encoding="utf-8"))
    )
    per_day = int(cast(int, cast(list[Node], needs_conf["parameters"])[0]["energy_kcal_per_day"]))
    return Economy(prices, hours, kcal, per_day)


def proof_bound(economy: Economy, workplaces: Sequence[Workplace]) -> int:
    """The most, in cents, 300 days of food can cost: every kcal at the dearest price per kcal on sale (FE-b §5)."""
    dearest = 0.0
    for workplace in workplaces:
        for org, kinds in workplace.shop:
            for kind in kinds:
                if (
                    economy.kcal.get(kind, 0) > 0
                ):  # a kind that does not nourish is never bought for food
                    dearest = max(dearest, economy.prices[org][kind] / economy.kcal[kind])
    return math.ceil(PROOF_DAYS * economy.kcal_per_day * dearest)


def production(plan: TownPlan, spec: Spec, workplace: Workplace, staff: int) -> dict[str, int]:
    """What one full shift of one of `staff` workers at `workplace` makes: Market Town's per-shift production of each
    kind, scaled by residents / its rule seats, shared among the places that sell the kind from the same base."""
    food = cast(Node, spec.get("food"))
    reference = spec.cited("food", "reference_seats")
    made = cast(Node, food["production"])
    out: dict[str, int] = {}
    for org, kinds in workplace.shop:
        produces = cast(Node, cast(Node, made[org])["produces"])
        for kind in kinds:
            sellers = sum(1 for w in plan.workplaces for o, ks in w.shop if o == org and kind in ks)
            daily = int(cast(int, produces[kind])) * plan.residents / reference / sellers
            out[kind] = max(1, math.ceil(daily / staff))
    return dict(sorted(out.items()))


def organizations(
    plan: TownPlan, spec: Spec, economy: Economy, people: Sequence[Resident]
) -> tuple[dict[str, Doc], dict[str, dict[str, int]]]:
    """Every employer's file, and what each worker's shift produces (`job.produces`), by person key."""
    docs: dict[str, Doc] = {}
    produces: dict[str, dict[str, int]] = {}
    for workplace in plan.workplaces:
        if not workplace.organization:
            continue
        staff = [p for p in people if p.job and p.job.employer == workplace.organization]
        if not staff and not workplace.shop:
            continue  # an employer nobody works for, in a town too small to staff it
        on_site = [p for p in staff if p.job and p.job.workplace == workplace.key]
        daily_wages = sum(
            p.job.wage_cents * (_minutes(p.job.shift[1]) - _minutes(p.job.shift[0])) / 60
            for p in staff
            if p.job
        )
        doc: Doc = {
            "tags": ["business", workplace.tags[0] if workplace.tags else workplace.key],
            "note": f"Runs {workplace.name}.",
        }
        money: Doc = {"wallet": math.ceil(WAGE_SHIFTS * daily_wages)}
        if workplace.shop:
            per_shift = production(plan, spec, workplace, max(1, len(on_site)))
            for person in on_site:
                produces[person.key] = per_shift
            doc["holdings"] = {
                k: OPENING_SHIFTS * n * max(1, len(on_site)) for k, n in per_shift.items()
            }
            prices = {
                kind: economy.prices[org][kind] for org, kinds in workplace.shop for kind in kinds
            }
            money["shop"] = {
                "at": workplace.key,
                "prices": dict(sorted(prices.items())),
                "hours": economy.hours[workplace.shop[0][0]],
            }
        doc["economy"] = money
        docs[workplace.organization] = doc
    return dict(sorted(docs.items())), produces
