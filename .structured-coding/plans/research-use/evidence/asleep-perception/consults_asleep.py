"""How often a model-driven person was consulted while asleep, by kind of trigger.

    python3 -I consults_asleep.py SESSION_DIR...

Reads each session's `cognition-state/*.decisions.jsonl*`, one line per consult. The person was asleep if the
Observation of that consult said so (`asleep_since`). A consult logged twice is counted once. Exit code 1 if a kind
other than the three accepted ones was consulted asleep, 2 if there is no consult to read. Standard library only.
"""

import collections
import json
import pathlib
import sys

ACCEPTED = {"complaint", "spoken_to", "upcoming"}


def main():
    asleep, every, seen, twice = collections.Counter(), collections.Counter(), set(), 0
    for session in map(pathlib.Path, sys.argv[1:]):
        for path in sorted((session / "cognition-state").glob("*.decisions.jsonl*")):
            with open(path) as lines:
                for line in lines:
                    row = json.loads(line)
                    if row.get("kind") != "decision":
                        continue
                    key = (session.name, row["seat"], row["consult"])
                    if key in seen:
                        twice += 1
                        continue
                    seen.add(key)
                    kind = row["input"]["trigger"]["kind"]
                    every[kind] += 1
                    asleep[kind] += row["input"]["situation"].get("asleep_since") is not None
    print(f"{sum(every.values())} consults ({twice} logged twice)", every.most_common())
    print(f"{sum(asleep.values())} while asleep", [(kind, count) for kind, count in asleep.most_common() if count])
    sys.exit(2 if not every else 1 if any(asleep[kind] for kind in asleep if kind not in ACCEPTED) else 0)


main()
