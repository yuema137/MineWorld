"""B1-CONT at scale: what is bought, per person, by population; and who gets sandwiches.

Usage: python3.12 food_scale.py RUNS ARM [ARM ...]
Per arm: mean items sold per person-day by item kind; sandwich share of each person's purchases grouped by the
base person they copy (alice, alice2, alice3 … share a routine), averaged over seeds. A shortage shows as a
falling sandwich share; refusals are not recorded because an out-of-stock kind is simply not offered.
"""

import json
import os
import re
import sys
from collections import defaultdict


def main():
    runs = sys.argv[1]
    for arm in sys.argv[2:]:
        path = os.path.join(runs, arm, "metrics.tsv")
        with open(path, encoding="utf-8") as handle:
            keys = handle.readline().rstrip("\n").split("\t")
            rows = [dict(zip(keys, line.rstrip("\n").split("\t"))) for line in handle]
        kinds = defaultdict(float)
        share = defaultdict(list)
        per = defaultdict(list)
        people = set()
        days = int(rows[0]["days"])
        for row in rows:
            sold = json.loads(row["_sold_by_buyer"])
            for buyer, items in sold.items():
                people.add(buyer)
                for kind, n in items.items():
                    kinds[kind] += n
                base = re.sub(r"\d+$", "", buyer)
                total = sum(items.values())
                share[base].append(items.get("sandwich", 0) / total if total else 0.0)
                per[base].append(total / days)
        n_people = len({p for p in people})
        print(f"== {arm}: {len(rows)} seeds, {n_people} buyers")
        for kind, n in sorted(kinds.items(), key=lambda kv: -kv[1]):
            print(f"  {kind}\t{n / len(rows) / days:.1f} per day")
        for base in sorted(share):
            v = share[base]
            print(f"  {base}\tsandwich share {sum(v) / len(v):.2f}\titems per person-day {sum(per[base]) / len(per[base]):.2f}")


if __name__ == "__main__":
    main()
