"""B1-DIFF-R: second-hand knowledge through rule replies. Standard library only.

Usage: python3.12 diff_r.py RUNS ARM [ARM ...]
For each run: the (listener, third party) pairs in which the listener was told a line naming the third party
(the listener of a `spoke` whose text names that person, excluding the speaker and the listener), and how many
of those pairs were told the name BEFORE the listener's first direct `spoke` with that person (either
direction). "Told" uses the listener field only (what the rule controller's history holds), not overhearing.
Output per arm: mean pairs told, mean pairs told before direct contact, mean share of all ordered seat pairs.
The quote-depth histogram of extract.py is NOT used: truncated quotations ("…") leave quotes unclosed, so
nesting depth scraped from text is unreliable (findings §platform gaps).
"""

import gzip
import os
import sys


def run(path):
    told_first = {}
    direct_first = {}
    seats = set()
    with gzip.open(path, "rt", encoding="utf-8") as handle:
        for line in handle:
            fid, at, kind, place, pairs = line.rstrip("\n").split("\t", 4)
            if kind != "spoke":
                continue
            p = dict(item.partition("=")[::2] for item in pairs.split("|"))
            s, l, at = p["speaker"], p["listener"], int(at)
            seats.update((s, l))
            for key in ((s, l), (l, s)):
                direct_first.setdefault(key, at)
            for item in filter(None, p.get("names", "").split(";")):
                who = item.partition("@")[0]
                if who not in (s, l):
                    told_first.setdefault((l, who), at)
    before = sum(1 for k, t in told_first.items() if t < direct_first.get(k, 10**12))
    never_direct = sum(1 for k in told_first if k not in direct_first)
    n = len(seats)
    return len(told_first), before, never_direct, n * (n - 1)


def main():
    runs = sys.argv[1]
    print("arm\truns\tpairs told (mean)\ttold before direct contact (mean)\tnever in direct contact (mean)\tordered pairs")
    for arm in sys.argv[2:]:
        rows = []
        for name in sorted(os.listdir(os.path.join(runs, arm))):
            path = os.path.join(runs, arm, name, "facts.tsv.gz")
            if os.path.exists(path):
                rows.append(run(path))
        k = len(rows)
        print(f"{arm}\t{k}\t{sum(r[0] for r in rows) / k:.1f}\t{sum(r[1] for r in rows) / k:.1f}"
              f"\t{sum(r[2] for r in rows) / k:.2f}\t{rows[0][3]}")


if __name__ == "__main__":
    main()
