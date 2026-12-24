"""What reached sleeping people in recorded sessions, and what `pr-asleep-perception.md` would hold back.

    python3 -I count_asleep.py SESSION_DIR...

Reads each session's `all.jsonl.gz` (every person's `mineworld perceived` lines) and writes nothing. A fact appears
there once per person who learned it; it is counted once here and judged again for each person by the audience rule
of `ARC-43`. Facts nobody learned (`system_internal`) are not in the export. Standard library only.
"""

import collections
import gzip
import json
import pathlib
import sys


def facts(session):
    seen = {}
    with gzip.open(session / "all.jsonl.gz", "rt") as lines:
        for line in lines:
            fact = json.loads(line)
            seen[int(fact["id"])] = fact
    return [seen[key] for key in sorted(seen)]


def entity(value):
    return str(value["entity"] if isinstance(value, dict) else value)


def count(session):
    where, asleep, people = {}, {}, set()
    total, held, kept, ballots = collections.Counter(), collections.Counter(), collections.Counter(), []
    log = facts(session)
    for fact in log:
        kind, body, audience = fact["event_type"], fact["payload"]["payload"], fact["visibility"]
        name = audience if isinstance(audience, str) else next(iter(audience))
        if kind == "arrived":
            person = entity(body["person"])
            people.add(person)
            where[person] = entity((body.get("location") or body)["place"])
        if kind == "alarm-set":
            asleep[entity(body["person"])] = fact["at"]
        if kind == "woke":
            began = asleep.pop(entity(body["person"]), None)
            if began is not None:
                total["sleeps"] += 1
                total["seconds_asleep"] += fact["at"] - began
        taking_part = {str(who) for who in fact["participants"]}
        involved = taking_part | {str(who) for who in fact["subjects"]}
        for person in people:
            learned = {
                "public": lambda: True,
                "participants": lambda: person in taking_part,
                "entities": lambda: person in {entity(who) for who in audience["entities"]},
                "place": lambda: person in involved or where.get(person) == entity(audience["place"]),
            }[name]()
            if not learned:
                continue
            total["learned"] += 1
            if person in asleep:
                total["learned_asleep"] += 1
                hold = name in ("public", "place") and person not in involved
                total["held_back"] += hold
                (held if hold else kept)[f"{name} {kind}"] += 1
        if kind == "ballot-closed":
            ballots.append(len(asleep))
    total["person_days"] = len(people) * (log[-1]["at"] - log[0]["at"]) / 86400
    return total, held, kept, ballots


def main():
    total, held, kept, ballots = collections.Counter(), collections.Counter(), collections.Counter(), []
    for session in map(pathlib.Path, sys.argv[1:]):
        one = count(session)
        total.update(one[0])
        held.update(one[1])
        kept.update(one[2])
        ballots += one[3]
        print(session.name, dict(one[0]))
    print("total", dict(total))
    print("held back", held.most_common())
    print("still learned asleep", kept.most_common())
    print("people asleep at each ballot's close", ballots, "sum", sum(ballots))


main()
