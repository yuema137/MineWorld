"""Do people seek out acquaintances over strangers, and how does it change over days? (codebook-talk.md §4;
operator question 2026-12-12.)

For every conversation-started (the initiator is its speaker): the initiator's tie class toward the partner at that
instant, and the share of acquainted people (any level above stranger) among everyone co-present with the
initiator then. Per day: starts, the share started with an acquaintance, the mean base share among co-present
people (the chance rate if partners were picked at random from those present), and lift = share / base.

Usage: ties.py [--initiators ID,...] LABEL=FACTS ...   (--initiators: only these people's starts, e.g. LM seats)
"""
import sys
from collections import Counter, defaultdict

from pathlib import Path as _Path

sys.path.insert(0, str(_Path(__file__).resolve().parent))
from facts_lib import Places, Ties, day_of, load


def analyse(path, initiators):
    ties, places = Ties(), Places()
    per_day = defaultdict(lambda: {"n": 0, "acq": 0, "base": 0.0, "based": 0, "classes": Counter()})
    for _, at, kind, p in load(path):
        ties.see(kind, p)
        places.see(kind, p)
        if kind != "conversation-started":
            continue
        who, partner = p["speaker"], p["listener"]
        if initiators is not None and who not in initiators:
            continue
        row = per_day[day_of(at)]
        cls = ties.of(who, partner)
        row["n"] += 1
        row["acq"] += cls != "stranger"
        row["classes"][cls] += 1
        present = places.with_(who)
        if present:
            row["base"] += sum(ties.of(who, o) != "stranger" for o in present) / len(present)
            row["based"] += 1
    return per_day


def main(argv):
    initiators, items = None, []
    args = iter(argv)
    for arg in args:
        if arg == "--initiators":
            initiators = set(next(args).split(","))
        elif "=" in arg:
            items.append(arg.split("=", 1))
        else:
            raise SystemExit(__doc__)
    if not items:
        raise SystemExit(__doc__)
    print("label\tday\tstarts\tshare_with_acquaintance\tbase_share_present\tlift\tby_tie_class")
    for label, path in items:
        for day, r in sorted(analyse(path, initiators).items()):
            share = r["acq"] / r["n"] if r["n"] else 0.0
            base = r["base"] / r["based"] if r["based"] else 0.0
            lift = f"{share / base:.2f}" if base else "n/a"
            classes = ",".join(f"{k}:{v}" for k, v in sorted(r["classes"].items()))
            print(f"{label}\t{day}\t{r['n']}\t{share:.2f}\t{base:.2f}\t{lift}\t{classes}")


if __name__ == "__main__":
    main(sys.argv[1:])
