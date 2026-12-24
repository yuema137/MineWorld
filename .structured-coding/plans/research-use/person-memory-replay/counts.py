"""Counts of what the memory homes of recorded sessions still hold, each fact once. Offline, read only. EXPLORATORY.

counts.py SESSION_DIR...        each with all.jsonl.gz (the union of the seats' perceived facts) and cognition-state/
"""

from __future__ import annotations

import gzip
import json
import re
import sqlite3
import sys
from collections import Counter, defaultdict
from pathlib import Path


def entity(x: object) -> str:
    return str(x["entity"]) if isinstance(x, dict) else str(x)


held_count: Counter = Counter()
nameless: Counter = Counter()
votes: Counter = Counter()
for root in map(Path, sys.argv[1:]):
    db = sqlite3.connect(
        f"file:{next(root.glob('cognition-state/0*/memory.sqlite'))}?mode=ro&immutable=1",
        uri=True,
    )
    seats = {
        str(e): (s, k)
        for s, k, e in db.execute("SELECT seat, key, self_entity FROM seats")
    }
    held = defaultdict(set)
    for seat, event in db.execute(
        "SELECT a.seat, f.event_id FROM access a JOIN fact f USING (event_key)"
    ):
        held[seat].add(str(event))
    episodes = defaultdict(list)
    for seat, first, last, text in db.execute(
        "SELECT seat, first_key, last_key, text FROM episodes"
    ):
        episodes[seat].append((int(first), int(last), text))
    last_day = max(at for (at,) in db.execute("SELECT max(at) FROM fact")) // 86400
    facts = {}
    for line in gzip.open(
        root / "all.jsonl.gz", "rt"
    ):  # one row per person who perceived it: keep each fact once
        held_count["rows in the file"] += 1
        f = json.loads(line)
        facts[str(f["id"])] = f
    held_count["distinct facts"] += len(facts)
    voted_at = {}
    for i, f in facts.items():
        p, t = f["payload"]["payload"], f["event_type"]
        if t == "voted":
            voted_at[entity(p["voter"])] = f["at"]
        if f["at"] // 86400 >= last_day or f["at"] <= 25200:
            continue
        looked = {
            "sold": [("purchase", "buyer")],
            "voted": [("vote", "voter")],
            "spoke": [("line said to me", "listener"), ("line I said", "speaker")],
        }
        for kind, role in looked.get(t, []):
            seat = seats.get(entity(p[role]), (None,))[0]
            if seat is None:
                continue
            probe = (
                f"for {p['price']}"
                if t == "sold"
                else "I voted"
                if t == "voted"
                else p["utterance"].replace("\n", " ")[:20]
            )
            episode = next((e for e in episodes[seat] if e[0] <= int(i) <= e[1]), None)
            how = (
                "kept as a record"
                if i in held[seat]
                else "in an episode's text"
                if episode and probe in episode[2]
                else "only counted"
            )
            held_count[f"{kind}, earlier day: total"] += 1
            held_count[f"{kind}, earlier day: {how}"] += 1
    for me, (_, key) in seats.items():
        for path in root.glob(f"cognition-state/{key}.decisions.jsonl*"):
            for r in map(json.loads, path.open()):
                if r.get("kind") != "decision":
                    continue
                lines = r["input"]["memory"]["lines"]
                for x in lines:
                    nameless[x["level"], "lines"] += 1
                    nameless[x["level"], "nameless"] += bool(
                        re.search(
                            r"\b(someone|an item|somewhere|something)\b",
                            x["text"].split("«")[0],
                        )
                    )
                if me in voted_at and r["input"]["situation"]["at"] > voted_at[me]:
                    votes["consults after my vote"] += 1
                    votes["a line of mine says I have not voted"] += any(
                        x.get("mine")
                        and re.search(
                            r"haven't (yet )?(voted|cast)|have not (yet )?voted|not voted",
                            x["text"],
                        )
                        for x in lines
                    )
for k, v in sorted(held_count.items()):
    print(k, v)
for level in sorted({k[0] for k in nameless}):
    n, all_ = nameless[level, "nameless"], nameless[level, "lines"]
    print(f"{level}: {n} of {all_} lines name nothing or nobody ({100 * n // all_} %)")
print(dict(votes))
