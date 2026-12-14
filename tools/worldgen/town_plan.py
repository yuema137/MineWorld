"""Stage 1 of the town generator: the plan (pr-large-towns.md §5.3 step 1, §6.2 C2).

`plan(spec, tables, residents, seed, frontages)` decides, without writing anything:

```text
households   how many, and how many adults in each: the CPS distribution, largest remainder (D-LT-2)
kinds        which multi-adult households are couples: the married share, largest remainder
homes        each household's home: a house or a flat, by ACS structure shares (D-LT-3, Q-LT-4)
blocks       flats grouped into walk-up blocks of `per_floor` flats a floor, at most `floors_max` floors
streets      the main street's lots (workplaces, the park, the junctions) and residential streets' lots
jobs         round(ratio x residents) jobs (D-LT-5): the ATUS all-at-home share at home, the rest over
             the workplaces' positions by weight, every shop staffed
```

Every count is an allocation against a cited table; no marginal is set here (I-LT-3). A seed changes which
household gets which home and which multi-adult households are couples, never the marginals. An infeasible
request is refused by name (`TownRefused`).
"""

from __future__ import annotations

import math
import random
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import cast

from town_data import Node, Spec, Table, TownRefused, square_feet_to_mm2

RESIDENTS_MIN = 2
STRUCTURES = ("detached", "attached", "flat")


def largest_remainder(total: int, shares: Mapping[str, float]) -> dict[str, int]:
    """`total` split over `shares` in whole numbers summing to `total`; ties to the earlier key."""
    exact = {key: total * share for key, share in shares.items()}
    counts = {key: math.floor(value) for key, value in exact.items()}
    left = total - sum(counts.values())
    order = sorted(exact, key=lambda k: (-(exact[k] - counts[k]), list(shares).index(k)))
    for key in order[:left]:
        counts[key] += 1
    return counts


@dataclass(frozen=True)
class Household:
    index: int
    adults: int
    kind: str
    """`single`, `couple` (the first two adults; any others are their adult relatives) or `roommates`."""
    home: str
    same_sex: bool = False
    """A couple of two people of the same sex (ACS B09019's share of married couples, allocated)."""


@dataclass(frozen=True)
class Home:
    key: str
    structure: str
    area_mm2: int
    block: str | None
    floor: int | None


@dataclass(frozen=True)
class Block:
    key: str
    floors: int
    flats: tuple[tuple[str, ...], ...]
    """The flats of each floor, ground floor first."""


@dataclass(frozen=True)
class Lot:
    segment: str
    side: str
    """`north` or `south`."""
    index: int
    """The first lot it takes on its side, counted from the segment's west end."""
    width: int
    """How many lots it takes."""
    occupant: str
    """The place whose door is on this lot: a home, a block's ground landing, a workplace, or a street."""


@dataclass(frozen=True)
class Segment:
    key: str
    kind: str
    """`main` or `residential`."""
    lots_per_side: int


@dataclass(frozen=True)
class Position:
    workplace: str
    soc: str
    title: str
    weight: int
    shifts: tuple[tuple[str, str], ...]
    remote: bool


@dataclass(frozen=True)
class Job:
    employer: str
    workplace: str | None
    """None: the holder's own home (all work at home, D-LT-5)."""
    soc: str
    title: str
    wage_cents: int
    shift: tuple[str, str]


@dataclass(frozen=True)
class Workplace:
    key: str
    name: str
    template: str
    tags: tuple[str, ...]
    shop: tuple[tuple[str, tuple[str, ...]], ...]
    """(Market Town organization, the kinds sold at its prices), in spec order."""
    organization: str
    station: bool


@dataclass(frozen=True)
class TownPlan:
    residents: int
    seed: int
    households: tuple[Household, ...]
    homes: tuple[Home, ...]
    blocks: tuple[Block, ...]
    segments: tuple[Segment, ...]
    lots: tuple[Lot, ...]
    workplaces: tuple[Workplace, ...]
    jobs: tuple[Job, ...]
    targets: Mapping[str, Mapping[str, float]]
    """The exact (fractional) target of every allocated category, for the report's residuals."""


def _households(residents: int, table: Table) -> tuple[list[int], dict[str, float]]:
    shares = table.distribution("adults-per-household")
    mean = sum(int(k) * p for k, p in shares.items())
    count = max(1, round(residents / mean))
    counts = largest_remainder(count, shares)
    targets = {k: count * p for k, p in shares.items()}

    def adults() -> int:
        return sum(int(k) * n for k, n in counts.items())

    # Move one household at a time to the neighbouring size until the adults sum to the residents, each time the
    # move that leaves the allocation closest to its targets (least squares): it keeps the household count.
    def misfit(k: str, step: int) -> float:
        moved = dict(counts)
        moved[k] -= 1
        moved[str(int(k) + step)] += 1
        return sum((moved[key] - targets[key]) ** 2 for key in moved)

    while adults() != residents:
        step = -1 if adults() > residents else 1
        movable = [k for k in counts if counts[k] > 0 and str(int(k) + step) in counts]
        if not movable:
            count += 1
            counts["1"] += 1
            targets = {k: count * p for k, p in shares.items()}
            continue
        k = min(movable, key=lambda key: (misfit(key, step), int(key)))
        counts[k] -= 1
        counts[str(int(k) + step)] += 1
    sizes = [int(k) for k in sorted(counts, key=int) for _ in range(counts[k])]
    return sizes, targets


def _blocks(flats: int, per_floor: int, floors_max: int) -> list[int]:
    """Flats per block: as few blocks as fit, the flats spread evenly, the earlier blocks fuller."""
    if flats == 0:
        return []
    blocks = math.ceil(flats / (per_floor * floors_max))
    return [flats // blocks + (1 if b < flats % blocks else 0) for b in range(blocks)]


def _positions(spec: Spec, residents: int) -> tuple[list[Workplace], list[Position]]:
    workplaces: list[Workplace] = []
    positions: list[Position] = []
    entries: list[tuple[Node, bool]] = [
        (cast(Node, entry), False) for entry in cast(list[object], spec.get("places"))
    ]
    entries.append((cast(Node, spec.get("station")), True))
    for entry, station in entries:
        if int(cast(int, entry.get("min_residents", 0))) > residents:
            continue
        key = str(entry["hall"] if station else entry["key"])
        shop = tuple(
            (str(org), tuple(str(kind) for kind in cast(list[object], kinds)))
            for org, kinds in cast(Node, entry.get("shop", {})).items()
        )
        organization = "station-news" if station else f"{key}-co"
        has_positions = bool(entry.get("positions"))
        workplaces.append(
            Workplace(
                key=key,
                name=str(entry.get("name", key)),
                template=str(entry.get("from", key)),
                tags=tuple(str(tag) for tag in cast(list[object], entry.get("tags", []))),
                shop=shop,
                organization=organization if has_positions or shop else "",
                station=station,
            )
        )
        for raw in cast(list[object], entry.get("positions", [])):
            position = cast(Node, raw)
            positions.append(
                Position(
                    workplace=key,
                    soc=str(position["soc"]),
                    title=str(position["title"]),
                    weight=int(cast(int, position["weight"])),
                    shifts=tuple(
                        (str(pair[0]), str(pair[1]))
                        for pair in cast(list[list[object]], position["shifts"])
                    ),
                    remote=bool(position.get("remote", False)),
                )
            )
    return workplaces, positions


def _allocate(total: int, positions: Sequence[Position], what: str) -> list[int]:
    weight = sum(p.weight for p in positions)
    if total and not weight:
        raise TownRefused(what, f"{total} jobs and no position to hold them")
    shares = {str(i): p.weight / weight for i, p in enumerate(positions)} if weight else {}
    counts = largest_remainder(total, shares) if shares else {}
    return [counts.get(str(i), 0) for i in range(len(positions))]


def _jobs(
    residents: int,
    tables: Mapping[str, Table],
    spec: Spec,
    workplaces: Sequence[Workplace],
    positions: Sequence[Position],
) -> list[Job]:
    labour = tables["labour"]
    employed = round(labour.value("employment-population-ratio") * residents)
    remote_positions = [p for p in positions if p.remote]
    at_home = round(labour.value("all-work-at-home-share") * employed) if remote_positions else 0
    on_site = employed - at_home
    onsite_positions = list(positions)
    counts = _allocate(on_site, onsite_positions, "jobs on site")
    # Every shop is staffed: its stock is made by its staff's shifts (FE-b), so an unstaffed shop would empty.
    shops = [w.key for w in workplaces if w.shop]
    total_weight = sum(p.weight for p in onsite_positions)
    target = [on_site * p.weight / total_weight for p in onsite_positions]

    def staff(shop: str) -> int:
        return sum(n for p, n in zip(onsite_positions, counts, strict=True) if p.workplace == shop)

    for shop in shops:
        if staff(shop):
            continue
        # The donor is the position most over its target whose workplace keeps a holder if it is a shop.
        donors = [
            i
            for i, (p, n) in enumerate(zip(onsite_positions, counts, strict=True))
            if n > 0 and (p.workplace not in shops or staff(p.workplace) > 1)
        ]
        if not donors:
            raise TownRefused(
                f"shop {shop}", f"{on_site} jobs on site cannot staff every shop ({len(shops)})"
            )
        donor = max(donors, key=lambda i: (counts[i] - target[i], -i))
        counts[donor] -= 1
        first = next(i for i, p in enumerate(onsite_positions) if p.workplace == shop)
        counts[first] += 1
    wages = tables["wages"].section("occupations")
    by_soc = cast(Node, wages["by_soc"])
    minimum = spec.cited("wages", "minimum_cents")
    organization = {w.key: w.organization for w in workplaces}

    def job(position: Position, holder: int, at_home: bool) -> Job:
        occupation = by_soc.get(position.soc)
        if occupation is None:
            raise TownRefused(
                f"position {position.workplace} {position.soc}", "has no wage in wages.yaml"
            )
        cell = cast(Node, occupation)
        return Job(
            employer=organization[position.workplace],
            workplace=None if at_home else position.workplace,
            soc=position.soc,
            title=position.title,
            wage_cents=max(minimum, int(cast(int, cell["median_hourly_cents"]))),
            shift=position.shifts[holder % len(position.shifts)],
        )

    jobs = [
        job(position, holder, False)
        for position, count in zip(onsite_positions, counts, strict=True)
        for holder in range(count)
    ]
    remote_counts = _allocate(at_home, remote_positions, "jobs at home")
    jobs += [
        job(position, holder, True)
        for position, count in zip(remote_positions, remote_counts, strict=True)
        for holder in range(count)
    ]
    if len(jobs) > residents:
        raise TownRefused("jobs", f"{len(jobs)} jobs for {residents} adults")
    return jobs


def _streets(
    spec: Spec,
    workplaces: Sequence[Workplace],
    homes: Sequence[Home],
    blocks: Sequence[Block],
    frontages: Mapping[str, int],
) -> tuple[list[Segment], list[Lot]]:
    lot_mm = spec.cited("geometry", "lot", "width_mm")
    segment_max = spec.cited("geometry", "street", "segment_max_mm")
    end = spec.cited("geometry", "street", "end_mm")
    per_side_max = (segment_max - 2 * end) // lot_mm
    if per_side_max < 1:
        raise TownRefused("geometry.street", "a segment holds no lot")

    def width(template: str) -> int:
        frontage = frontages.get(template)
        if frontage is None:
            raise TownRefused(f"template {template}", "has no frontage")
        lots = max(1, math.ceil(frontage / lot_mm))
        if lots > per_side_max:
            raise TownRefused(
                f"lot of {template}", f"is {lots} lots wide; a segment side holds {per_side_max}"
            )
        return lots

    # Residential occupants, houses then blocks, each block as wide as its floor's flats side by side.
    residential: list[tuple[str, int]] = [(h.key, 1) for h in homes if h.structure != "flat"]
    residential += [(f"{b.key}-0", width(f"block:{b.key}")) for b in blocks]
    residential_segments: list[list[tuple[str, int]]] = []
    for occupant, wide in residential:
        if (
            not residential_segments
            or sum(n for _, n in residential_segments[-1]) + wide > 2 * per_side_max
        ):
            residential_segments.append([])
        residential_segments[-1].append((occupant, wide))

    main: list[tuple[str, int]] = [(w.key, width(w.template)) for w in workplaces if not w.station]
    names = [f"street-{chr(ord('a') + i)}" for i in range(len(residential_segments))]
    # A residential street meets the main street at a junction lot, spread among the workplaces.
    places = len(main)
    for i, name in enumerate(names):
        main.insert(round((i + 1) * places / (len(names) + 1)) + i, (name, 1))

    segments: list[Segment] = []
    lots: list[Lot] = []

    def lay(
        prefix: str, kind: str, occupants: Sequence[tuple[str, int]], keys: Sequence[str] | None
    ) -> None:
        chunks: list[list[tuple[str, int]]] = [[]]
        for occupant in occupants:
            if sum(n for _, n in chunks[-1]) + occupant[1] > 2 * per_side_max:
                chunks.append([])
            chunks[-1].append(occupant)
        for c, chunk in enumerate(chunks):
            key = keys[c] if keys else (prefix if len(chunks) == 1 else f"{prefix}-{c + 1}")
            # North side west to east, then south side west to east, keeping each occupant on one side.
            north: list[tuple[str, int]] = []
            south: list[tuple[str, int]] = []
            half = math.ceil(sum(n for _, n in chunk) / 2)
            for occupant in chunk:
                (north if sum(n for _, n in north) + occupant[1] <= half else south).append(
                    occupant
                )
            per_side = max(sum(n for _, n in north), sum(n for _, n in south), 1)
            if per_side > per_side_max:
                raise TownRefused(
                    f"street {key}", f"needs {per_side} lots a side; at most {per_side_max}"
                )
            segments.append(Segment(key, kind, per_side))
            for side, row in (("north", north), ("south", south)):
                index = 0
                for occupant, n in row:
                    lots.append(Lot(key, side, index, n, occupant))
                    index += n

    lay("main-street", "main", main, None)
    for name, chunk in zip(names, residential_segments, strict=True):
        lay(name, "residential", chunk, [name])
    return segments, lots


def plan(
    spec: Spec,
    tables: Mapping[str, Table],
    residents: int,
    seed: int,
    frontages: Mapping[str, int],
) -> TownPlan:
    """The town for `residents` adults: deterministic in (spec, tables, residents, seed)."""
    if residents < RESIDENTS_MIN:
        raise TownRefused("residents", f"{residents}: a town needs at least {RESIDENTS_MIN}")
    rng = random.Random(f"larkfield-plan:{seed}:{residents}")

    sizes, household_targets = _households(residents, tables["households"])
    count = len(sizes)
    structure_shares = tables["housing"].distribution("structure")
    structures = largest_remainder(count, structure_shares)
    floor_areas = tables["floor-areas"]

    per_floor = spec.cited("geometry", "flats", "per_floor")
    floors_max = spec.cited("geometry", "flats", "floors_max")
    homes: list[Home] = []
    blocks: list[Block] = []
    houses = [s for s in STRUCTURES if s != "flat" for _ in range(structures[s])]
    for i, structure in enumerate(houses):
        area = square_feet_to_mm2(floor_areas.value(structure))
        homes.append(Home(f"house-{i + 1:02d}", structure, area, None, None))
    flat_area = square_feet_to_mm2(floor_areas.value("flat"))
    for b, flats in enumerate(_blocks(structures["flat"], per_floor, floors_max)):
        key = f"flats-{chr(ord('a') + b)}"
        floors = math.ceil(flats / per_floor)
        layout: list[tuple[str, ...]] = []
        n = 0
        for floor in range(floors):
            here = min(per_floor, flats - n)
            keys = tuple(f"{key}-{floor}{chr(ord('a') + k)}" for k in range(here))
            homes += [Home(k, "flat", flat_area, key, floor) for k in keys]
            layout.append(keys)
            n += here
        blocks.append(Block(key, floors, tuple(layout)))

    # Which household lives where: a seeded shuffle of the homes (no marginal depends on it).
    order = list(range(len(homes)))
    rng.shuffle(order)
    multi = [i for i, size in enumerate(sizes) if size >= 2]
    couple_count = round(
        tables["households"].value("married-share-of-two-adult-households") * len(multi)
    )
    couples = set(rng.sample(multi, couple_count))
    same_sex_share = tables["households"].value("same-sex-share-of-married-couples")
    couple_shares = {"same-sex": same_sex_share, "opposite-sex": 1 - same_sex_share}
    same_sex_count = largest_remainder(couple_count, couple_shares)["same-sex"]
    same_sex = set(rng.sample(sorted(couples), same_sex_count))
    households = tuple(
        Household(
            index=i,
            adults=size,
            kind="single" if size == 1 else ("couple" if i in couples else "roommates"),
            home=homes[order[i]].key,
            same_sex=i in same_sex,
        )
        for i, size in enumerate(sizes)
    )

    workplaces, positions = _positions(spec, residents)
    jobs = _jobs(residents, tables, spec, workplaces, positions)
    block_widths = {f"block:{b.key}": per_floor * math.isqrt(flat_area) for b in blocks}
    segments, lots = _streets(spec, workplaces, homes, blocks, {**frontages, **block_widths})
    return TownPlan(
        residents=residents,
        seed=seed,
        households=households,
        homes=tuple(homes),
        blocks=tuple(blocks),
        segments=tuple(segments),
        lots=tuple(lots),
        workplaces=tuple(workplaces),
        jobs=tuple(jobs),
        targets={
            "adults-per-household": household_targets,
            "structure": {k: count * p for k, p in structure_shares.items()},
            "couples": {k: couple_count * p for k, p in couple_shares.items()},
            "employed": {
                "employed": tables["labour"].value("employment-population-ratio") * residents,
            },
        },
    )
