"""Person-seconds within reach of a loose object, walking and still, and who kicked or threw while walking.

Usage: loose_objects.py SAVE/world.sqlite ... (needs the `zstd` command; reads the save, never writes it).
"""

import collections
import json
import math
import sqlite3
import struct
import subprocess
import sys

REACH = 800  # the offer's reach to the object's ground point (offer.rs)


def rows(save):
    c = sqlite3.connect(f"file:{save}?immutable=1", uri=True)
    un = lambda b: (
        subprocess.run(
            ["zstd", "-dc"], input=b, stdout=subprocess.PIPE, check=True
        ).stdout
    )
    facts, journal = [], []
    for j, f in c.execute("select journal, facts from sealed order by first_revision"):
        j, f, i = un(j), un(f), 0
        while i < len(j):
            _, at = struct.unpack_from("<Qq", j, i)
            i += 16
            i += 9 if j[i] else 1
            (n,) = struct.unpack_from("<I", j, i)
            i += 4
            journal.append((at, j[i : i + n]))
            i += n
        i = 0
        while i < len(f):
            (n,) = struct.unpack_from("<I", f, i + 16)
            i += 20
            facts.append(json.loads(f[i : i + n]))
            i += n
    journal += list(c.execute("select at, entry from journal order by revision"))
    facts += [
        json.loads(b) for (b,) in c.execute("select fact from facts order by event_id")
    ]
    return facts, journal


def main(save):
    facts, journal = rows(save)
    at_, objects, walking = {}, {}, {}
    since, near = {}, collections.Counter()

    def state(p):
        if p not in at_:
            return None
        place, x, y = at_[p]
        if any(
            o[0] == place and math.hypot(o[1] - x, o[2] - y) <= REACH
            for o in objects.values()
        ):
            return "walking" if walking.get(p) else "still"
        return None

    def who(p):
        place, x, y = at_[p]
        return min(
            (math.hypot(o[1] - x, o[2] - y), k)
            for k, o in objects.items()
            if o[0] == place
        )[1]

    def settle(p, now):
        s, t = since.get(p, (None, now))
        if s:
            near[s] += now - t
            if s == "still":
                near[s + " " + who(p)] += now - t
        since[p] = (state(p), now)

    moves = collections.defaultdict(list)
    for d in facts:
        t, now, body = d["event_type"], d["at"], d["payload"]["payload"]
        if isinstance(body, list):
            body = json.loads(bytes(body))
        if t in ("object-placed", "object-moved"):
            loc = body.get("to") or body.get("at") or body.get("ground") or {}
            if "local" in loc:
                loc = loc["local"]
            o = body["object"]["entity"]
            place = body["place"]["entity"] if "place" in body else None
            if "x" not in loc:
                print("?", json.dumps(body)[:300])
                continue
            objects[o] = (place, loc["x"], loc["y"])
            for p in at_:
                settle(p, now)
        elif t in ("arrived", "person-entered-place"):
            p = body["person"]["entity"]
            loc = body.get("location") or body.get("to")
            if loc and loc.get("local"):
                at_[p] = (loc["place"]["entity"], loc["local"]["x"], loc["local"]["y"])
            settle(p, now)
        elif t in ("walk-started", "walk-ended"):
            p = body["person"]["entity"]
            walking[p] = t == "walk-started"
            moves[p].append((now, t))
            settle(p, now)
    did = collections.Counter()
    after = []
    for at, e in journal:
        if b'"kick"' in e[:4000] or b'"throw"' in e[:4000]:
            d = json.loads(e)["input"].get("dispatch")
            r = d and d["intent"]
            if not r or r["action_type"] not in ("kick", "throw"):
                continue
            p = str(r["actor"])
            last = [m for m in moves[p] if m[0] <= at]
            did["walking" if last and last[-1][1] == "walk-started" else "still"] += 1
            after.append(at - last[-1][0] if last else None)
    hours = {k: round(v / 3600, 1) for k, v in near.items()}
    print(
        save.split("/")[-2],
        "person-hours near an object",
        hours,
        "kicks+throws by state",
        dict(did),
        "seconds since the walk began or ended",
        after,
    )


for s in sys.argv[1:]:
    main(s)
