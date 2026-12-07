"""Summaries and paired comparisons over seeds (experiments-1.md §3 Statistics). Standard library only.

Usage:
  compare.py summary RUNS ARM [ARM ...]                 per-arm distribution of every numeric metric
  compare.py paired RUNS BASE ARM METRIC [METRIC ...]  paired difference ARM − BASE over common seeds
  compare.py shift RUNS BASE ARM MOVED_KEYS            pair-class difference in differences (B1-SHIFT)
  compare.py food RUNS BASE ARM ITEM                   per-buyer change in ITEM bought (B1-CONT)
  compare.py placebo RUNS BASE ARM                     spoke-row identity check seed by seed

Intervals: 95 % percentile bootstrap of the mean, 10 000 resamples, resampling seed 20261206.
"""

import gzip
import json
import math
import os
import random
import sys
from collections import defaultdict

B = 10_000
RNG_SEED = 20261206


def load(runs, arm):
    path = os.path.join(runs, arm, "metrics.tsv")
    with open(path, encoding="utf-8") as handle:
        keys = handle.readline().rstrip("\n").split("\t")
        rows = [dict(zip(keys, line.rstrip("\n").split("\t"))) for line in handle]
    only = os.environ.get("DAYS")  # an arm holding several horizons (dur-*) is summarised one horizon at a time
    return {(r["seed"], r["days"]): r for r in rows if not only or r["days"] == only}


def num(value):
    try:
        x = float(value)
    except (TypeError, ValueError):
        return None
    return None if math.isnan(x) else x


def boot(values):
    rng = random.Random(RNG_SEED)
    n = len(values)
    if n == 0:
        return (float("nan"),) * 3
    means = sorted(sum(rng.choice(values) for _ in range(n)) / n for _ in range(B))
    return sum(values) / n, means[int(0.025 * B)], means[int(0.975 * B) - 1]


def quantiles(values):
    v = sorted(values)
    n = len(v)

    def q(p):
        i = (n - 1) * p
        lo = int(i)
        hi = min(lo + 1, n - 1)
        return v[lo] + (v[hi] - v[lo]) * (i - lo)

    return q(0.25), q(0.5), q(0.75)


def fmt(x):
    if x is None or (isinstance(x, float) and math.isnan(x)):
        return "nan"
    return f"{x:.3g}" if abs(x) < 1000 else f"{x:.0f}"


def summary(runs, arms):
    print("arm\tmetric\tn\tmedian\tIQR\tmean\tCI95")
    for arm in arms:
        rows = list(load(runs, arm).values())
        keys = [k for k in rows[0] if not k.startswith("_") and k not in ("seed", "days", "fingerprint")]
        for k in keys:
            vals = [num(r.get(k)) for r in rows]
            vals = [v for v in vals if v is not None]
            if not vals:
                continue
            q1, med, q3 = quantiles(vals)
            mean, lo, hi = boot(vals)
            print(f"{arm}\t{k}\t{len(vals)}\t{fmt(med)}\t{fmt(q1)}–{fmt(q3)}\t{fmt(mean)}\t[{fmt(lo)}, {fmt(hi)}]")


def paired(runs, base, arm, metrics):
    a, b = load(runs, base), load(runs, arm)
    common = sorted(set(a) & set(b), key=lambda k: (int(k[1]), int(k[0])))
    print(f"paired {arm} − {base}, seeds in common: {len(common)}")
    print("metric\tbase mean\tarm mean\tdiff mean\tCI95\tdiff>0 seeds")
    for m in metrics:
        diffs, xs, ys = [], [], []
        for key in common:
            x, y = num(a[key].get(m)), num(b[key].get(m))
            if x is None or y is None:
                continue
            xs.append(x)
            ys.append(y)
            diffs.append(y - x)
        mean, lo, hi = boot(diffs)
        pos = sum(1 for d in diffs if d > 0)
        print(f"{m}\t{fmt(sum(xs) / len(xs) if xs else None)}\t{fmt(sum(ys) / len(ys) if ys else None)}"
              f"\t{fmt(mean)}\t[{fmt(lo)}, {fmt(hi)}]\t{pos}/{len(diffs)}")


def shift(runs, base, arm, moved):
    moved = set(moved.split(","))
    a, b = load(runs, base), load(runs, arm)
    common = sorted(set(a) & set(b))
    classes = defaultdict(list)
    for key in common:
        pa = json.loads(a[key]["_pairs"])
        pb = json.loads(b[key]["_pairs"])
        per = defaultdict(list)
        for pair, (w0, c0, s0) in pa.items():
            w1, c1, s1 = pb[pair]
            x, y = pair.split("|")
            n_moved = (x in moved) + (y in moved)
            cls = {0: "unmoved-unmoved", 1: "moved-unmoved", 2: "moved-moved"}[n_moved]
            sched = "S-changed" if s0 != s1 else "S-same"
            per[f"{cls}/{sched}"].append((w1 - w0, (c1 - c0) / 3600))
            per[f"{cls}/all"].append((w1 - w0, (c1 - c0) / 3600))
        for cls, items in per.items():
            classes[cls].append((sum(d for d, _ in items) / len(items),
                                 sum(c for _, c in items) / len(items), len(items)))
    print("pair class\tpairs\tmean ΔW per pair\tCI95\tmean Δco-presence h per pair\tCI95")
    for cls in sorted(classes):
        dw = [x for x, _, _ in classes[cls]]
        dc = [y for _, y, _ in classes[cls]]
        m, lo, hi = boot(dw)
        mc, loc, hic = boot(dc)
        print(f"{cls}\t{classes[cls][0][2]}\t{fmt(m)}\t[{fmt(lo)}, {fmt(hi)}]\t{fmt(mc)}\t[{fmt(loc)}, {fmt(hic)}]")


def food(runs, base, arm, item):
    a, b = load(runs, base), load(runs, arm)
    common = sorted(set(a) & set(b))
    per = defaultdict(list)
    totals = []
    for key in common:
        fa = json.loads(a[key]["_sold_by_buyer"])
        fb = json.loads(b[key]["_sold_by_buyer"])
        buyers = set(fa) | set(fb)
        totals.append((sum(v.get(item, 0) for v in fa.values()), sum(v.get(item, 0) for v in fb.values())))
        for buyer in buyers:
            x = fa.get(buyer, {})
            y = fb.get(buyer, {})
            per[buyer].append((y.get(item, 0) - x.get(item, 0), sum(y.values()) - sum(x.values())))
    m0 = sum(x for x, _ in totals) / len(totals)
    m1 = sum(y for _, y in totals) / len(totals)
    print(f"{item} sold per run: base {fmt(m0)}, arm {fmt(m1)} (seeds {len(totals)})")
    print(f"buyer\tΔ{item}\tCI95\tΔall items\tCI95")
    for buyer in sorted(per, key=lambda k: sum(d for d, _ in per[k]) / len(per[k])):
        d1 = [d for d, _ in per[buyer]]
        d2 = [d for _, d in per[buyer]]
        m, lo, hi = boot(d1)
        n, lo2, hi2 = boot(d2)
        print(f"{buyer}\t{fmt(m)}\t[{fmt(lo)}, {fmt(hi)}]\t{fmt(n)}\t[{fmt(lo2)}, {fmt(hi2)}]")


def spoke_rows(path):
    out = []
    with gzip.open(path, "rt", encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split("\t")
            if parts[2] == "spoke":
                out.append("\t".join(parts[1:]))
    return out


def placebo(runs, base, arm):
    same = diff = 0
    for name in sorted(os.listdir(os.path.join(runs, base))):
        pa = os.path.join(runs, base, name, "facts.tsv.gz")
        pb = os.path.join(runs, arm, name, "facts.tsv.gz")
        if not (os.path.exists(pa) and os.path.exists(pb)):
            continue
        if spoke_rows(pa) == spoke_rows(pb):
            same += 1
        else:
            diff += 1
    print(f"placebo {arm} vs {base}: spoke rows (time, place, payload) identical in {same} runs, differ in {diff}")


def within(runs, arm, m1, m2):
    """Paired difference m1 − m2 inside one arm, over its seeds."""
    rows = load(runs, arm).values()
    diffs = [num(r.get(m1)) - num(r.get(m2)) for r in rows
             if num(r.get(m1)) is not None and num(r.get(m2)) is not None]
    mean, lo, hi = boot(diffs)
    print(f"{arm}\t{m1} − {m2}\t{len(diffs)}\t{fmt(mean)}\t[{fmt(lo)}, {fmt(hi)}]")


def pairs(runs, base, arm, wanted):
    """Mean paired change in talk W for a named set of pairs ("a|b,c|d"), per pair, over common seeds."""
    a, b = load(runs, base), load(runs, arm)
    keys = [p for p in wanted.split(",")]
    diffs = []
    for key in sorted(set(a) & set(b)):
        pa, pb = json.loads(a[key]["_pairs"]), json.loads(b[key]["_pairs"])
        sel = [k if k in pa else "|".join(reversed(k.split("|"))) for k in keys]
        diffs.append(sum(pb[k][0] - pa[k][0] for k in sel) / len(sel))
    mean, lo, hi = boot(diffs)
    print(f"{arm} − {base}\tpairs {wanted}\tseeds {len(diffs)}\tmean ΔW per pair {fmt(mean)}\t[{fmt(lo)}, {fmt(hi)}]")


def main():
    cmd, runs = sys.argv[1], sys.argv[2]
    if cmd == "pairs":
        pairs(runs, sys.argv[3], sys.argv[4], sys.argv[5])
        return
    if cmd == "within":
        within(runs, sys.argv[3], sys.argv[4], sys.argv[5])
        return
    if cmd == "summary":
        summary(runs, sys.argv[3:])
    elif cmd == "paired":
        paired(runs, sys.argv[3], sys.argv[4], sys.argv[5:])
    elif cmd == "shift":
        shift(runs, sys.argv[3], sys.argv[4], sys.argv[5])
    elif cmd == "food":
        food(runs, sys.argv[3], sys.argv[4], sys.argv[5])
    elif cmd == "placebo":
        placebo(runs, sys.argv[3], sys.argv[4])


if __name__ == "__main__":
    main()
