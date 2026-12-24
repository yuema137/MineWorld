"""Would a plain list of a person's own acts, newest first, fit the 600 bytes of "What I did and know"? Offline, read only.

Counted at the end of each recorded session, each fact once. Every line is given a long item name, so the fit is understated.
EXPLORATORY.

    own_lists.py SESSION_DIR...        each with all.jsonl.gz (the union of the seats' perceived facts)
"""

from __future__ import annotations

import gzip
import json
import sys
from collections import defaultdict
from pathlib import Path

BUDGET, HEADER = 600, 20
TAIL = ", last on Day 1 22:36 [#123456]"


def entity(x: object) -> str:
    return str(x["entity"]) if isinstance(x, dict) else str(x)


def size(text: str) -> int:
    return len((text + TAIL).encode()) + 1


people = acts_all = fitting = plain_over = keyed_over = 0
for root in map(Path, sys.argv[1:]):
    facts = {}
    for line in gzip.open(root / "all.jsonl.gz", "rt"):
        f = json.loads(line)
        facts[int(f["id"])] = f
    acts: dict[str, list[tuple[tuple, str]]] = defaultdict(list)
    for _, f in sorted(facts.items()):
        p, t = f["payload"]["payload"], f["event_type"]
        if t == "sold":
            acts[entity(p["buyer"])].append(
                (
                    ("bought", entity(p["item"]), entity(p["place"])),
                    "I bought Cold Coffee Bottle at The Daily Bean for $2.67",
                )
            )
        elif t == "voted":
            acts[entity(p["voter"])].append(
                (("voted", p["ballot"]), "I voted yes on ballot 1")
            )
        elif t == "items-consumed":
            acts[entity(p["holder"])].append(
                (("ate", entity(p["item"])), "I ate or drank Cold Coffee Bottle")
            )
        elif t == "late-for-shift":
            acts[entity(p["employee"])].append(
                (("late",), "I was late for work, 1 time(s) so far")
            )
        elif t == "wage-due":
            acts[entity(p["employee"])].append(
                (("paid",), "I earned $112.00 for a shift")
            )
    for mine in acts.values():
        used, fits = HEADER, 0
        for _, text in reversed(mine):
            if used + size(text) > BUDGET:
                break
            used += size(text)
            fits += 1
        people += 1
        acts_all += len(mine)
        fitting += fits
        plain_over += HEADER + sum(size(text) for _, text in mine) > BUDGET
        keyed_over += HEADER + sum(size(text) for text in dict(mine).values()) > BUDGET
print(
    f"people with own acts {people}; acts that fit a plain list {fitting} of {acts_all} ({100 * fitting // acts_all} %)"
)
print(f"people over {BUDGET} bytes: plain {plain_over}, one per subject {keyed_over}")
