"""RP-a a6 (`pr-research-parity.md` §4.11): walk durations, outcomes and give-way per 1 000 walks, and the
no-interpenetration check, from the union of every Person's `mineworld perceived --json` (as `extract.py`
reads it: deduplicated by fact id, in id order).

Usage: python3 -I walkstats.py ALL_JSONL [--doors PLACE_ID,...]

Reports one JSON object:
  walks              walk-started count; ended by outcome (arrived, stalled, no-route, replaced, stopped)
  duration_s         walk-ended.at - walk-started.at per walk: mean, p50, p90, max
  per_1000_walks     stalled, gave-way (split: by a walker / an idle person — a gave-way whose `person` has a
                     walk in progress at that instant is a walker), stopped-short (split: by a person / by a
                     solid), person-shoved
  late_for_shift     count
  interpenetration   after the facts of each instant, every pair of people in one place with known positions
                     closer than 2 x PERSON_RADIUS = 500 mm: count, and the first few
Positions come from `arrived` facts (presence's), the only fact that moves a person; genesis placements are
`arrived` too. A person moved by no fact keeps their last position.
"""

import json
import sys
from collections import Counter, defaultdict

PERSON_RADIUS_MM = 250
CLEAR_MM = 2 * PERSON_RADIUS_MM


def entity(value):
    if isinstance(value, dict):
        return str(value.get("entity"))
    return str(value)


def facts(path):
    seen = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line.startswith("{"):
                continue
            fact = json.loads(line)
            seen[int(fact["id"])] = fact
    return [seen[k] for k in sorted(seen)]


def pct(values, q):
    if not values:
        return None
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(q * len(ordered)))]


def main(path):
    walking = {}  # person -> walk-started at
    durations = []
    outcomes = Counter()
    started = 0
    gave_way = Counter()
    stopped_short = Counter()
    shoved = 0
    late = 0
    where = {}  # person -> (place, x, y)
    touched_at = None
    touched = set()
    overlaps = []
    overlap_count = 0
    seated = set()

    def check(at, people):
        nonlocal overlap_count
        by_place = defaultdict(list)
        for person, (place, x, y) in where.items():
            if x is not None:
                by_place[place].append((person, x, y))
        for person in people:
            if person not in where or where[person][1] is None:
                continue
            place, x, y = where[person]
            for other, ox, oy in by_place[place]:
                if other == person or (other, person) in pairs_seen:
                    continue
                if person in seated and other in seated:
                    continue
                d2 = (x - ox) ** 2 + (y - oy) ** 2
                if d2 < CLEAR_MM * CLEAR_MM:
                    overlap_count += 1
                    pairs_seen.add((person, other))
                    if len(overlaps) < 10:
                        overlaps.append({"at": at, "a": person, "b": other, "mm": round(d2 ** 0.5)})

    pairs_seen = set()
    for fact in facts(path):
        at = int(fact["at"])
        if touched_at is not None and at != touched_at:
            pairs_seen = set()
            check(touched_at, touched)
            touched = set()
        touched_at = at
        kind = fact["event_type"]
        body = fact["payload"]["payload"]
        if kind == "arrived":
            person = entity(body["person"])
            location = body["location"]
            local = location.get("local") or {}
            where[person] = (entity(location["place"]), local.get("x"), local.get("y"))
            touched.add(person)
        elif kind == "sat-down":
            seated.add(entity(body["person"]))
        elif kind == "stood-up":
            seated.discard(entity(body["person"]))
        elif kind == "walk-started":
            started += 1
            walking[entity(body["person"])] = at
        elif kind == "walk-ended":
            person = entity(body["person"])
            outcomes[body["outcome"]] += 1
            if person in walking:
                durations.append(at - walking.pop(person))
        elif kind == "gave-way":
            mover = entity(body.get("person"))
            gave_way["by a walker" if mover in walking else "by an idle person"] += 1
        elif kind == "stopped-short":
            stopped_short["by a person" if body.get("by") else "by a solid"] += 1
        elif kind == "person-shoved":
            shoved += 1
        elif kind == "late-for-shift":
            late += 1
    if touched_at is not None:
        pairs_seen = set()
        check(touched_at, touched)
    ended = sum(outcomes.values())
    per = (lambda n: round(1000 * n / ended, 1)) if ended else (lambda n: None)
    print(json.dumps({
        "walks": {"started": started, "ended": ended, "by_outcome": dict(outcomes)},
        "duration_s": {
            "mean": round(sum(durations) / len(durations), 1) if durations else None,
            "p50": pct(durations, 0.5), "p90": pct(durations, 0.9), "max": max(durations) if durations else None,
        },
        "per_1000_walks": {
            "stalled": per(outcomes.get("stalled", 0)),
            "gave_way": {k: per(v) for k, v in gave_way.items()},
            "stopped_short": {k: per(v) for k, v in stopped_short.items()},
            "person_shoved": per(shoved),
        },
        "late_for_shift": late,
        "interpenetration": {"count": overlap_count, "first": overlaps},
    }, indent=1, sort_keys=True))


if __name__ == "__main__":
    main(sys.argv[1])
