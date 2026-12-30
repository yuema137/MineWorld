"""What one person learned while asleep that names them in no way. After G-29 the count must be 0.

    mineworld perceived WORLD --save DIR --person KEY --json > KEY.jsonl
    python3 -I check_asleep.py KEY.jsonl...

Each file holds what that person really learned, so nothing is judged again here. `alarm-set` reaches the sleeper
alone, so it also tells whose file it is. A file may hold several exports one after the other (a session's
`all.jsonl.gz`): a new export begins where the fact ids stop rising. Exit code 1 if the count is not 0, and 2 if nobody
slept, which is not a pass. Use it only for a world whose `perceives_while_asleep` is false. Standard library only.
"""

import collections
import gzip
import json
import sys


def exports(path):
    one, last = [], -1
    with gzip.open(path, "rt") if path.endswith(".gz") else open(path) as lines:
        for line in lines:
            fact = json.loads(line)
            if int(fact["id"]) <= last:
                yield one
                one = []
            last = int(fact["id"])
            one.append(fact)
    yield one


def main():
    learned, sleeps, kinds = 0, 0, collections.Counter()
    for path in sys.argv[1:]:
        for facts in exports(path):
            sleeper = None
            for fact in facts:
                if fact["event_type"] == "alarm-set":
                    sleeper = str(fact["payload"]["payload"]["person"]["entity"])
                    sleeps += 1
                    continue
                if sleeper is None:
                    continue
                named = {str(who) for who in fact["participants"] + fact["subjects"]}
                audience = fact["visibility"]
                if fact["event_type"] == "woke" and sleeper in named:
                    sleeper = None
                    continue
                learned += 1
                if sleeper not in named and (audience == "public" or "place" in audience):
                    kinds[fact["event_type"]] += 1
    print(f"{sleeps} sleeps, {learned} facts learned asleep, {sum(kinds.values())} without a part in them")
    print(kinds.most_common())
    sys.exit(2 if not sleeps else 1 if kinds else 0)


main()
