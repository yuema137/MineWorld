"""T6 adaptation measure D_adapt (prereg-t6-adaptation.md §5). Standard library only.

Usage: python3.12 t6_analyse.py RUNS ARM [ARM ...]

Per run (14 days, genesis day 0 07:00):
- Waking time share of each person p at each non-home place X, in days 1-7 (world days 0-6) and days 8-14
  (world days 7-13). The place comes from the genesis location (person file) and then `person-entered-place`.
  Sleep, from `fell-asleep` to `woke`, is not waking time. Homes are places tagged `residential`.
- Encounter valence V(p, X) in days 1-7 at X:
  - +1 per `invitation-accepted` with p as inviter or invitee;
  - +1 per `group-activity-ended` with p a member;
  - -1 per `invitation-declined` with p either party.
  Each counts at the fact's place.
- D_adapt = mean dshare over cells with V > 0 minus mean dshare over cells with V < 0, among cells with
  share(days 1-7) > 0, where dshare = share(8-14) - share(1-7). Also reported: the counts of positive, negative and
  zero visited cells, the V = 0 reference mean, and Spearman rho(V, dshare) over all cells (descriptive).
Writes RUNS/ARM/t6.tsv and prints the per-arm mean, SD, 2.5/97.5 % seed quantiles and a bootstrap CI of the mean.
"""

import gzip
import os
import random
import re
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from analyse import REPO, ranks, world_ids, world_people  # noqa: E402

GENESIS = 25_200
DAY = 86_400
SPLIT = GENESIS + 7 * DAY


def residential(world_dir):
    homes = set()
    places = os.path.join(world_dir, "places")
    for name in os.listdir(places):
        text = open(os.path.join(places, name), encoding="utf-8").read()
        if re.search(r"^  - residential$", text, re.M):
            homes.add(name[:-5])
    return homes


def run(runs, run_dir):
    with open(os.path.join(run_dir, "manifest.tsv"), encoding="utf-8") as handle:
        cols = handle.readline().rstrip("\n").split("\t")
    world, args = cols[2], cols[4].split()
    packs = [args[i + 1] for i, a in enumerate(args) if a == "--packs"]
    world_dir = world if os.path.isabs(world) else os.path.join(REPO, world)
    ids = world_ids(runs, world, packs)
    key_of = {v: k for k, v in ids.items()}
    population, seats, info = world_people(world_dir)
    homes = {ids[h] for h in residential(world_dir) if h in ids}
    seat_ids = {ids[k] for k in seats}
    where = {ids[k]: ids.get(info[k]["place"]) for k in population}
    asleep = {p: False for p in where}
    facts = []
    with gzip.open(os.path.join(run_dir, "facts.tsv.gz"), "rt", encoding="utf-8") as handle:
        for line in handle:
            fid, at, kind, place, pairs = line.rstrip("\n").split("\t", 4)
            p = dict(item.partition("=")[::2] for item in pairs.split("|")) if pairs else {}
            facts.append((int(fid), int(at), kind, int(place) if place else None, p))
    facts.sort()
    end = GENESIS + 14 * DAY
    share = [defaultdict(float), defaultdict(float)]
    awake = [defaultdict(float), defaultdict(float)]
    valence = defaultdict(int)
    last = GENESIS

    def accumulate(until):
        nonlocal last
        t0, t1 = last, min(until, end)
        for lo, hi, half in ((t0, min(t1, SPLIT), 0), (max(t0, SPLIT), t1, 1)):
            dt = hi - lo
            if dt <= 0:
                continue
            for person, place in where.items():
                if person in seat_ids and not asleep[person]:
                    awake[half][person] += dt
                    if place is not None and place not in homes:
                        share[half][(person, place)] += dt
        last = max(last, t1)

    for fid, at, kind, place, p in facts:
        accumulate(at)
        if kind == "person-entered-place":
            where[int(p["person"])] = int(p["place"])
        elif kind == "fell-asleep":
            asleep[int(p["person"])] = True
        elif kind == "woke":
            asleep[int(p["person"])] = False
        elif at < SPLIT and place is not None and place not in homes:
            if kind == "invitation-accepted":
                for who in (p["inviter"], p["invitee"]):
                    valence[(int(who), place)] += 1
            elif kind == "invitation-declined":
                for who in (p["inviter"], p["invitee"]):
                    valence[(int(who), place)] -= 1
            elif kind == "group-activity-ended":
                for who in p["members"].split(";"):
                    valence[(int(who), place)] += 1
    accumulate(end)
    cells = set(share[0]) | set(share[1]) | set(valence)
    rows = []
    for cell in cells:
        person = cell[0]
        if person not in seat_ids:
            continue
        s0 = share[0][cell] / awake[0][person] if awake[0][person] else 0.0
        s1 = share[1][cell] / awake[1][person] if awake[1][person] else 0.0
        rows.append((valence.get(cell, 0), s0, s1 - s0))
    visited = [r for r in rows if r[1] > 0]
    pos = [d for v, _, d in visited if v > 0]
    neg = [d for v, _, d in visited if v < 0]
    zero = [d for v, _, d in visited if v == 0]
    d_adapt = (sum(pos) / len(pos) - sum(neg) / len(neg)) if pos and neg else float("nan")
    vs = [v for v, _, _ in rows]
    ds = [d for _, _, d in rows]
    rho = float("nan")
    if len(rows) > 2:
        rv, rd = ranks(vs), ranks(ds)
        mv, md = sum(rv) / len(rv), sum(rd) / len(rd)
        sxy = sum((a - mv) * (b - md) for a, b in zip(rv, rd))
        sxx = sum((a - mv) ** 2 for a in rv)
        syy = sum((b - md) ** 2 for b in rd)
        rho = sxy / (sxx * syy) ** 0.5 if sxx and syy else float("nan")
    return {
        "d_adapt": d_adapt, "n_pos": len(pos), "n_neg": len(neg), "n_zero_visited": len(zero),
        "n_nonzero": sum(1 for v in vs if v != 0),
        "ref_zero_mean": sum(zero) / len(zero) if zero else float("nan"), "rho_all": rho,
    }


def summary(values):
    values = sorted(v for v in values if v == v)
    n = len(values)
    if n < 2:
        return n, float("nan"), float("nan"), float("nan"), float("nan"), float("nan"), float("nan")
    mean = sum(values) / n
    sd = (sum((v - mean) ** 2 for v in values) / (n - 1)) ** 0.5
    q = lambda p: values[min(n - 1, max(0, round(p * (n - 1))))]
    rng = random.Random(20261206)
    means = sorted(sum(rng.choice(values) for _ in range(n)) / n for _ in range(10_000))
    return n, mean, sd, q(0.025), q(0.975), means[250], means[9_749]


def main():
    runs = sys.argv[1]
    print("arm\tseeds with both signs\tmean D_adapt\tSD\t2.5% seed\t97.5% seed\tCI95 of mean\tmean n_pos\tmean n_neg\tmean rho_all")
    for arm in sys.argv[2:]:
        arm_dir = os.path.join(runs, arm)
        rows = []
        for name in sorted(os.listdir(arm_dir)):
            path = os.path.join(arm_dir, name)
            if os.path.exists(os.path.join(path, "facts.tsv.gz")):
                rows.append((name, run(runs, path)))
        with open(os.path.join(arm_dir, "t6.tsv"), "w", encoding="utf-8") as handle:
            keys = list(rows[0][1])
            handle.write("run\t" + "\t".join(keys) + "\n")
            for name, row in rows:
                handle.write(name + "\t" + "\t".join(str(row[k]) for k in keys) + "\n")
        n, mean, sd, lo, hi, clo, chi = summary([r["d_adapt"] for _, r in rows])
        mp = sum(r["n_pos"] for _, r in rows) / len(rows)
        mn = sum(r["n_neg"] for _, r in rows) / len(rows)
        mr = sum(r["rho_all"] for _, r in rows if r["rho_all"] == r["rho_all"]) / len(rows)
        print(f"{arm}\t{n}/{len(rows)}\t{mean:.4f}\t{sd:.4f}\t{lo:.4f}\t{hi:.4f}\t[{clo:.4f}, {chi:.4f}]\t{mp:.1f}\t{mn:.1f}\t{mr:.3f}")


if __name__ == "__main__":
    main()
