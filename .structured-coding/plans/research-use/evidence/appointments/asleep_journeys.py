"""Journeys that begin while their person is asleep, and how much of it the wake spread explains.

    python3 -I asleep_journeys.py --seed N [--spread 180] FACTS.jsonl.gz

FACTS is one world's fact log, one JSON line per fact: `{"at": world seconds, "t": event type, "p": payload}`. Writes
nothing. For Market Town with every seat driven by `rule`. Standard library only. Terms:

    journey     an `agenda-changed` of a seated person whose last `arrived` was at another place, and whose part ended in
                the run (as in `tools/cli/tests/fx24.rs`)
    asleep      a `fell-asleep` without a `woke` before the part began
    late by     minutes from the start of the part until that `woke`, or until the part ended
    offset      the person's own wake offset: mix(seed XOR "wak", entity id) mod (spread + 1) minutes after 06:00, the
                formula of `seeded_offset` in `cognition/rule-controller/src/needs.rs`
    by spread   the person's alarm rang within a minute of 06:00 plus their offset, so nothing but the spread set it

Hours asleep count the sleeps begun between two noons, without the first and the last day.

The last table is arithmetic and reads no log: a person awake at 60 tiredness an hour (at most 1,000), asleep at a time
constant of 300/125 hours, seven nights of the same length from 0.
"""

import argparse
import collections
import gzip
import json
import math

DAY, NIGHT_END, MASK = 86_400, 6 * 3_600, 2**64 - 1
WAKE_TAG = 0x0077_616B
SEATS = {10: "alice", 11: "bob", 12: "carol", 13: "dev", 14: "erin", 15: "felix"}
SEATS |= {16: "grace", 17: "hana", 18: "ivan", 20: "visitor", 21: "wanderer"}


def mix(a, b):
    z = a ^ (b * 0x9E37_79B9_7F4A_7C15 & MASK)
    z = (z ^ (z >> 30)) * 0xBF58_476D_1CE4_E5B9 & MASK
    z = (z ^ (z >> 27)) * 0x94D0_49BB_1331_11EB & MASK
    return z ^ (z >> 31)


def ident(value):
    return int(value["entity"] if isinstance(value, dict) else value)


def journeys(lines):
    """The journeys, and the hours slept per whole night: from noon to noon, without the first and the last day."""
    place, sleeping, part, done, slept = {}, {}, {}, [], collections.Counter()
    for line in lines:
        fact = json.loads(line)
        kind, body, at = fact["t"], fact["p"], fact["at"]
        if kind not in ("arrived", "fell-asleep", "woke", "agenda-changed"):
            continue
        who = ident(body["person"])
        if kind == "arrived":
            place[who] = ident(body["location"]["place"])
        elif kind == "fell-asleep":
            sleeping[who] = at
        elif kind == "woke":
            slept[who, (sleeping.pop(who) - DAY // 2) // DAY] += body["slept"]
            if who in part and part[who]["asleep"] and part[who]["woke"] is None:
                part[who].update(woke=at, reason=body["reason"])
        else:
            if who in part:
                part[who]["end"] = at
                done.append(part[who])
            there = place.get(who) == ident(body["place"])
            part[who] = {"who": who, "at": at, "label": body["label"], "there": there, "asleep": who in sleeping}
            part[who] |= {"woke": None, "reason": None}
    last = at // DAY - 1
    nights = {key: seconds / 3600 for key, seconds in slept.items() if key[0] in SEATS and 0 < key[1] < last}
    return [one for one in done if not one["there"] and one["who"] in SEATS], nights


def clock(at):
    return f"{at % DAY // 3600:02}:{at % 3600 // 60:02}"


def seven_nights(hours):
    tired = 0.0
    for _ in range(7):
        bed = min(1000.0, tired + 60 * (24 - hours))
        tired = bed * math.exp(-hours * 125 / 300)
    return round(bed), round(tired)


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--seed", type=int, required=True)
    ask.add_argument("--spread", type=int, default=180)
    ask.add_argument("facts")
    args = ask.parse_args()
    with gzip.open(args.facts, "rt") as lines:
        every, nights = journeys(lines)
    late = [one for one in every if one["asleep"]]
    offset = {who: mix(args.seed ^ WAKE_TAG, who) % (args.spread + 1) for who in SEATS}
    print(f"seed {args.seed}: {len(every)} journeys, {len(late)} begin while the person is asleep")
    by_spread, groups = 0, collections.defaultdict(list)
    for one in late:
        wake = one["at"] - one["at"] % DAY + NIGHT_END + offset[one["who"]] * 60
        one["spread"] = one["reason"] == "alarm" and abs(wake - one["woke"]) <= 60
        by_spread += one["spread"]
        groups[one["who"], one["label"], clock(one["at"])].append(one)
    before_six = sum(one["at"] % DAY < NIGHT_END for one in late)
    print(f"  {by_spread} of the {len(late)} sleeps end with the alarm at 06:00 plus the person's own wake offset")
    print(f"  {before_six} of the {len(late)} parts begin before 06:00, so they would begin asleep without a spread too")
    print("  person    part      starts  times  late by, min  woke        offset  woke by        by spread")
    for (who, label, starts), rows in sorted(groups.items(), key=lambda item: -len(item[1])):
        mins = sorted(round(((one["woke"] or one["end"]) - one["at"]) / 60) for one in rows)
        wakes = sorted({clock(one["woke"]) for one in rows if one["woke"] is not None})
        span = f"{mins[0]}" if mins[0] == mins[-1] else f"{mins[0]} to {mins[-1]}"
        woke = wakes[0] if len(wakes) == 1 else f"{wakes[0]}-{wakes[-1]}" if wakes else "-"
        why = ",".join(sorted({str(one["reason"]) for one in rows}))
        spread = sum(one["spread"] for one in rows)
        print(f"  {SEATS[who]:9} {label:9} {starts:7} {len(rows):5}  {span:12}  {woke:11} {offset[who]:5}   {why:14} {spread}")
    print("  wake offsets, min: " + ", ".join(f"{SEATS[who]} {offset[who]}" for who in sorted(SEATS)))
    each = {name: [nights[key] for key in nights if key[0] == who] for who, name in SEATS.items()}
    print("  mean hours asleep a night: " + ", ".join(f"{name} {sum(h) / len(h):.1f}" for name, h in each.items() if h))
    print(f"  over all {len(nights)} nights: {sum(nights.values()) / len(nights):.2f} h")
    print("  tiredness after seven nights of the same length (at bedtime, on waking):")
    for hours in (7.5, 6.5, 6, 4, 3.3, 2, 1.2):
        print("    {} h: {}, {}".format(hours, *seven_nights(hours)))


main()
