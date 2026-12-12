"""Per-run metrics for batch 1 (experiments-1.md §3). Standard library only.

Usage: python3.12 analyse.py RUNS_DIR ARM [ARM ...]
Writes RUNS_DIR/ARM/metrics.tsv: one row per run (seed, days) with every metric named in §3/§4.

World facts not in the save (genesis places, routines, entity ids) are read from the arm's World Pack,
named by the run's manifest row, and from `mineworld validate` (cached in RUNS_DIR/_world-ids/).
"""

import gzip
import itertools
import json
import os
import re
import subprocess
import sys
from collections import defaultdict

REPO = "/Users/yuema137/mineworld-worktrees/exp-social-2"
MW = "/Users/yuema137/mineworld-worktrees/_targets/exp-social-2/release/mineworld"
INCREMENTS = {"spoke_familiarity": 10, "accepted_regard": 50, "declined_regard": -30,
              "activity_familiarity": 50, "activity_regard": 20}


# ---------------------------------------------------------------- world reading


def increments(world_dir):
    """The relationships increments in force: defaults, overridden by the world's
    configure/relationships.yaml first parameter entry (world-wide; no class or place entries are used in
    batch 1). Decay is not folded: a world with a decay curve fails the fold check by design."""
    inc = dict(INCREMENTS)
    path = os.path.join(world_dir, "configure", "relationships.yaml")
    if os.path.exists(path):
        text = open(path, encoding="utf-8").read()
        for key, value in re.findall(r"(\w+):\s*(-?\d+)", text):
            if key in inc:
                inc[key] = int(value)
    return inc


# relationships' half-life table (systems/relationships/src/decay.rs HALF), integer, as the pack computes it.
HALF = [
    65_536, 64_830, 64_132, 63_441, 62_757, 62_081, 61_413, 60_751, 60_097, 59_449, 58_809, 58_176,
    57_549, 56_929, 56_316, 55_709, 55_109, 54_515, 53_928, 53_347, 52_773, 52_204, 51_642, 51_085,
    50_535, 49_991, 49_452, 48_920, 48_393, 47_871, 47_356, 46_846, 46_341, 45_842, 45_348, 44_859,
    44_376, 43_898, 43_425, 42_958, 42_495, 42_037, 41_584, 41_136, 40_693, 40_255, 39_821, 39_392,
    38_968, 38_548, 38_133, 37_722, 37_316, 36_914, 36_516, 36_123, 35_734, 35_349, 34_968, 34_591,
    34_219, 33_850, 33_486, 33_125, 32_768,
]


def decay_days(world_dir):
    """(familiarity half-life days, regard half-life days) when the world configures `half-life` decay; None
    otherwise. Only the half-life curve with floor 0 is folded (the arms of research-plan-social-sim use no other)."""
    path = os.path.join(world_dir, "configure", "relationships.yaml")
    if not os.path.exists(path):
        return None
    text = open(path, encoding="utf-8").read()
    if "half-life" not in text:
        return None
    fam = re.search(r"familiarity_decay_days:\s*(\d+)", text)
    reg = re.search(r"regard_decay_days:\s*(\d+)", text)
    return (int(fam.group(1)) if fam else 365, int(reg.group(1)) if reg else 365)


def half_life(magnitude, elapsed, days):
    """decay.rs `half_life` with floor 0: ((excess × HALF[i]) >> 16) >> k."""
    big_t = days * 86_400
    whole = elapsed // big_t
    if whole >= 16:
        return 0
    step = (elapsed % big_t) * 64 // big_t
    return ((magnitude * HALF[step]) >> 16) >> whole


def divergence_gap(opps):
    """prereg-t1-relations.md §4: within familiarity terciles of the run's invitation opportunities,
    P(invited | regard < 0) − P(invited | regard ≥ 100), averaged over the terciles where both classes occur,
    weighted by the tercile's opportunities. NaN when no tercile has both classes."""
    if not opps:
        return float("nan")
    fams = sorted(f for f, _, _ in opps)
    cut1, cut2 = fams[len(fams) // 3], fams[2 * len(fams) // 3]
    total, weight = 0.0, 0
    for lo, hi in ((-1, cut1), (cut1, cut2), (cut2, 10_000)):
        cell = [(r, c) for f, r, c in opps if lo < f <= hi] if lo >= 0 else [(r, c) for f, r, c in opps if f <= hi]
        neg = [c for r, c in cell if r < 0]
        pos = [c for r, c in cell if r >= 100]
        if neg and pos:
            total += len(cell) * (sum(neg) / len(neg) - sum(pos) / len(pos))
            weight += len(cell)
    return total / weight if weight else float("nan")


def world_ids(runs, world, packs):
    """key -> entity id, from `mineworld validate` (cached)."""
    cache = os.path.join(runs, "_world-ids")
    os.makedirs(cache, exist_ok=True)
    name = re.sub(r"[^A-Za-z0-9]+", "_", world) + ".tsv"
    path = os.path.join(cache, name)
    if not os.path.exists(path):
        args = [MW, "validate", world] + sum((["--packs", p] for p in packs), [])
        out = subprocess.run(args, cwd=REPO, capture_output=True, text=True, check=True).stdout
        with open(path, "w", encoding="utf-8") as handle:
            for line in out.splitlines():
                m = re.match(r"^\s+(\d+)\s+(\S+)$", line)
                if m:
                    handle.write(f"{m.group(2)}\t{m.group(1)}\n")
    ids = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            key, eid = line.rstrip("\n").split("\t")
            ids[key] = int(eid)
    return ids


def world_people(world_dir):
    """seats, population, and per person: genesis place key, routine [(minute, place key)]."""
    text = open(os.path.join(world_dir, "world.yaml"), encoding="utf-8").read()

    def block(name):
        m = re.search(rf"^{name}:\n((?:  - .*\n|\s*#.*\n|\s*\n)+)", text, re.M)
        return [l.strip()[2:].strip() for l in m.group(1).splitlines() if l.strip().startswith("- ")]

    population = block("population")
    seats = block("seats")
    info = {}
    for key in population:
        body = open(os.path.join(world_dir, "people", f"{key}.yaml"), encoding="utf-8").read()
        m = re.search(r"^location:\n(?:\s*#.*\n)*\s+place:\s*(\S+)", body, re.M)
        routine = [(int(h) * 60 + int(mi), place) for h, mi, place in
                   re.findall(r'^\s+- \{ from: "(\d\d):(\d\d)", place: ([a-z0-9-]+)', body, re.M)]
        info[key] = {"place": m.group(1) if m else None, "routine": sorted(routine)}
    return population, seats, info


def day_places(routine):
    """Place key for each minute of the day (cyclic routine); None without a routine."""
    if not routine:
        return [None] * 1440
    out = []
    for minute in range(1440):
        current = routine[-1][1]
        for start, place in routine:
            if start <= minute:
                current = place
        out.append(current)
    return out


# ---------------------------------------------------------------- run reading


def read_facts(run_dir):
    rows = []
    with gzip.open(os.path.join(run_dir, "facts.tsv.gz"), "rt", encoding="utf-8") as handle:
        for line in handle:
            fid, at, kind, place, pairs = line.rstrip("\n").split("\t", 4)
            payload = {}
            if pairs:
                for item in pairs.split("|"):
                    k, _, v = item.partition("=")
                    payload[k] = v
            rows.append((int(fid), int(at), kind, int(place) if place else None, payload))
    return rows


def manifest(run_dir):
    with open(os.path.join(run_dir, "manifest.tsv"), encoding="utf-8") as handle:
        cols = handle.readline().rstrip("\n").split("\t")
    keys = ["arm", "commit", "world", "world_hash", "args", "decisions", "seed", "days", "facts",
            "fingerprint", "faults", "wall", "status"]
    return dict(zip(keys, cols))


def rejected(run_dir):
    out = defaultdict(int)
    for line in open(os.path.join(run_dir, "run.txt"), encoding="utf-8"):
        m = re.match(r"^requests\s+(\S+) rejected .*RejectionCode\(\"([^\"]+)\"\).* (\d+)$", line)
        if m:
            out[f"{m.group(1)}:{m.group(2)}"] += int(m.group(3))
    return dict(out)


# ---------------------------------------------------------------- statistics helpers


def ranks(values):
    order = sorted(range(len(values)), key=lambda i: values[i])
    r = [0.0] * len(values)
    i = 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and values[order[j + 1]] == values[order[i]]:
            j += 1
        for k in range(i, j + 1):
            r[order[k]] = (i + j) / 2 + 1
        i = j + 1
    return r


def spearman(x, y):
    if len(x) < 3:
        return float("nan")
    rx, ry = ranks(x), ranks(y)
    mx, my = sum(rx) / len(rx), sum(ry) / len(ry)
    sxy = sum((a - mx) * (b - my) for a, b in zip(rx, ry))
    sxx = sum((a - mx) ** 2 for a in rx)
    syy = sum((b - my) ** 2 for b in ry)
    return sxy / (sxx * syy) ** 0.5 if sxx and syy else float("nan")


def gini(values):
    values = sorted(values)
    n = len(values)
    total = sum(values)
    if not n or not total:
        return float("nan")
    return sum((2 * (i + 1) - n - 1) * v for i, v in enumerate(values)) / (n * total)


def clustering(nodes, edges):
    adj = {n: set() for n in nodes}
    for a, b in edges:
        adj[a].add(b)
        adj[b].add(a)
    values = []
    for n in nodes:
        k = len(adj[n])
        if k < 2:
            continue
        links = sum(1 for a, b in itertools.combinations(adj[n], 2) if b in adj[a])
        values.append(2 * links / (k * (k - 1)))
    return sum(values) / len(values) if values else 0.0


# ---------------------------------------------------------------- one run


def metrics(runs, run_dir, groups=None):
    man = manifest(run_dir)
    args = man["args"].split()
    packs = [args[i + 1] for i, a in enumerate(args) if a == "--packs"]
    world = man["world"]
    world_dir = world if os.path.isabs(world) else os.path.join(REPO, world)
    ids = world_ids(runs, world, packs)
    population, seats, info = world_people(world_dir)
    key_of = {v: k for k, v in ids.items()}
    persons = [ids[k] for k in population]
    seat_ids = [ids[k] for k in seats]
    facts = read_facts(run_dir)
    start = min(at for _, at, _, _, _ in facts) if facts else 0
    end = max(at for _, at, _, _, _ in facts) if facts else 0
    # Location timeline and co-presence (seconds in the same place).
    where = {ids[k]: ids.get(info[k]["place"]) for k in population}
    copres = defaultdict(int)
    copres_place = defaultdict(int)
    last = start
    moves = [(at, int(p["person"]), int(p["place"])) for _, at, kind, _, p in facts
             if kind == "person-entered-place"]

    def accumulate(until):
        dt = until - last
        if dt <= 0:
            return
        by_place = defaultdict(list)
        for person, place in where.items():
            if place is not None:
                by_place[place].append(person)
        for place, members in by_place.items():
            for a, b in itertools.combinations(sorted(members), 2):
                copres[(a, b)] += dt
                copres_place[place] += dt

    # Partner choice test (experiments-1 §4, B1-NET H5 / B1-CTRL H4): for each greeting, the chosen
    # listener's rank, among everybody awake-or-not in the speaker's place at that instant, by the
    # speaker's prior folded familiarity (and regard) toward them. Under choice independent of the
    # relation, the mean percentile is 0.5. Events are processed in fact order so "prior" is exact.
    choice_f, choice_r = [], []
    inc0 = increments(world_dir)
    decay0 = decay_days(world_dir)

    class Faded(dict):
        """Directed values with the pack's clamps and (half-life) fading since each pair's last contact, so a
        candidate's 'prior familiarity' is what relationships would read at the instant of the choice."""

        def __init__(self, lo, which):
            super().__init__()
            self.lo, self.which, self.at = lo, which, {}

        def read(self, pair, now):
            value = self.get(pair, 0)
            if decay0 is None or pair not in self.at:
                return value
            faded_ = half_life(abs(value), max(0, now - self.at[pair]), decay0[self.which])
            return faded_ if value >= 0 else -faded_

        def add(self, pair, delta, now):
            self[pair] = max(self.lo, min(1000, self.read(pair, now) + delta))
            self.at[pair] = now

    pf = Faded(0, 0)
    pr_ = Faded(-1000, 1)
    invite_opps = []
    order = sorted(facts, key=lambda f: f[0])
    live_where = {ids[k]: ids.get(info[k]["place"]) for k in population}
    for fid, at, kind, place, p in order:
        if kind == "person-entered-place":
            live_where[int(p["person"])] = int(p["place"])
        elif kind == "spoke":
            s, l = int(p["speaker"]), int(p["listener"])
            if p.get("recall") == "0" and p.get("depth") == "0":
                here = live_where.get(s)
                cands = [x for x, pl in live_where.items() if pl == here and x != s and x in seat_ids]
                if l in cands and len(cands) > 1:
                    for store, values in ((choice_f, pf), (choice_r, pr_)):
                        mine = values.read((s, l), at)
                        below = sum(1 for x in cands if values.read((s, x), at) < mine)
                        ties = sum(1 for x in cands if values.read((s, x), at) == mine) - 1
                        store.append((below + ties / 2) / (len(cands) - 1))
            for pair in ((s, l), (l, s)):
                pf.add(pair, inc0["spoke_familiarity"], at)
                pr_.add(pair, 0, at)
        elif kind == "invited":
            # T1 divergence (prereg-t1-relations.md §4): every person co-present with the inviter is an
            # opportunity; the invitee is the chosen one. Values are read at this instant.
            i, j = int(p["inviter"]), int(p["invitee"])
            here = live_where.get(i)
            for x, pl in live_where.items():
                if pl == here and x != i and x in seat_ids:
                    invite_opps.append((pf.read((i, x), at), pr_.read((i, x), at), int(x == j)))
        elif kind == "invitation-accepted":
            i, j = int(p["inviter"]), int(p["invitee"])
            for pair in ((i, j), (j, i)):
                pr_.add(pair, inc0["accepted_regard"], at)
                pf.add(pair, 0, at)
        elif kind == "invitation-declined":
            pair = (int(p["inviter"]), int(p["invitee"]))
            pr_.add(pair, inc0["declined_regard"], at)
            pf.add(pair, 0, at)
        elif kind == "group-activity-ended":
            members = [int(x) for x in p["members"].split(";")]
            for a in members:
                for b in members:
                    if a != b:
                        pf.add((a, b), inc0["activity_familiarity"], at)
                        pr_.add((a, b), inc0["activity_regard"], at)

    for at, person, place in moves:
        accumulate(at)
        last = max(last, at)
        where[person] = place
    accumulate(end)
    # Authored schedule overlap, minutes per day.
    daily = {ids[k]: day_places(info[k]["routine"]) for k in population}
    sched = {}
    for a, b in itertools.combinations(sorted(seat_ids), 2):
        sched[(a, b)] = sum(1 for x, y in zip(daily[a], daily[b]) if x is not None and x == y)
    # Talk.
    spoke = [(at, int(p["speaker"]), int(p["listener"]), place, p) for _, at, kind, place, p in facts
             if kind == "spoke"]
    w = defaultdict(int)
    wdir = defaultdict(int)
    greet_dir = defaultdict(int)
    talk_place = defaultdict(int)
    depth_hist = defaultdict(int)
    seen_pairs = set()
    repeat = 0
    greets = 0
    for at, s, l, place, p in spoke:
        pair = tuple(sorted((s, l)))
        w[pair] += 1
        wdir[(s, l)] += 1
        talk_place[place] += 1
        is_greet = p.get("recall") == "0" and p.get("depth") == "0"
        if is_greet:
            greets += 1
            greet_dir[(s, l)] += 1
            if pair in seen_pairs:
                repeat += 1
        seen_pairs.add(pair)
        for item in filter(None, p.get("names", "").split(";")):
            _, _, d = item.partition("@")
            depth_hist[int(d)] += 1
    pairs = list(sched)
    wv = [w.get(pr, 0) for pr in pairs]
    cv = [copres.get(pr, 0) for pr in pairs]
    sv = [sched[pr] for pr in pairs]
    out = {"seed": man["seed"], "days": man["days"], "facts": man["facts"],
           "fingerprint": man["fingerprint"], "faults": man["faults"],
           "spoke": len(spoke), "greetings": greets, "distinct_pairs": sum(1 for v in wv if v),
           "pairs": len(pairs), "rho_W_C": spearman(wv, cv), "rho_C_S": spearman(cv, sv),
           "rho_W_S": spearman(wv, sv), "gini_W": gini(wv),
           "repeat_greet_share": repeat / greets if greets else float("nan"),
           "choice_pct_familiarity": sum(choice_f) / len(choice_f) if choice_f else float("nan"),
           "choice_pct_regard": sum(choice_r) / len(choice_r) if choice_r else float("nan"),
           "choice_n": len(choice_f),
           "divergence_gap": divergence_gap(invite_opps),
           "invite_opps": len(invite_opps)}
    # Talk rate per co-present pair-hour, overall and per place.
    total_c = sum(cv)
    out["rate_per_pair_hour"] = len(spoke) / (total_c / 3600) if total_c else float("nan")
    for place in sorted(copres_place):
        name = key_of.get(place, str(place))
        hours = copres_place[place] / 3600
        out[f"rate_{name}"] = talk_place.get(place, 0) / hours if hours else float("nan")
        out[f"spoke_{name}"] = talk_place.get(place, 0)
    for d in range(0, 6):
        out[f"names_depth{d}"] = depth_hist.get(d, 0)
    # Reciprocity of greeting initiation.
    gpairs = {tuple(sorted(k)) for k in greet_dir}
    both = sum(1 for a, b in gpairs if greet_dir.get((a, b)) and greet_dir.get((b, a)))
    out["greet_reciprocity"] = both / len(gpairs) if gpairs else float("nan")
    # Invitations and activities.
    invited = [(at, int(p["inviter"]), int(p["invitee"])) for _, at, k, _, p in facts if k == "invited"]
    acc = [(at, int(p["inviter"]), int(p["invitee"])) for _, at, k, _, p in facts
           if k == "invitation-accepted"]
    dec = [(at, int(p["inviter"]), int(p["invitee"])) for _, at, k, _, p in facts
           if k == "invitation-declined"]
    ended = [[int(x) for x in p["members"].split(";")] for _, _, k, _, p in facts
             if k == "group-activity-ended"]
    out.update({"invited": len(invited), "accepted": len(acc), "declined": len(dec),
                "accept_rate": len(acc) / (len(acc) + len(dec)) if acc or dec else float("nan"),
                "activities": len(ended),
                "mean_activity_size": sum(map(len, ended)) / len(ended) if ended else float("nan")})
    # Decline feedback: does B invite A again after A declined B, relative to after an acceptance?
    answers = sorted([(at, i, j, "a") for at, i, j in acc] + [(at, i, j, "d") for at, i, j in dec])
    again = {"a": [0, 0], "d": [0, 0]}
    for at, i, j, kind in answers:
        later = any(t > at and x == i and y == j for t, x, y in invited)
        again[kind][0] += 1
        again[kind][1] += int(later)
    out["reinvite_after_accept"] = again["a"][1] / again["a"][0] if again["a"][0] else float("nan")
    out["reinvite_after_decline"] = again["d"][1] / again["d"][0] if again["d"][0] else float("nan")
    # Fold of relationship values, checked against relationship-changed.
    fam = defaultdict(int)
    reg = defaultdict(int)
    known = set()
    crossings = []

    def level(f, r):
        if f >= 900 and r >= 600:
            return "close"
        if f >= 600 and r >= 300:
            return "friend"
        if f >= 300 and r >= 100:
            return "friendly"
        return "acquaintance"

    decay = decay_days(world_dir)
    last_contact = {}

    def faded(pair, at):
        """component.rs `reading`: each value's magnitude fades since the pair's last contact; sign kept."""
        f, r = fam[pair], reg[pair]
        if decay is None or pair not in last_contact:
            return f, r
        elapsed = max(0, at - last_contact[pair])
        f = half_life(f, elapsed, decay[0])
        r = (1 if r >= 0 else -1) * half_life(abs(r), elapsed, decay[1])
        return f, r

    def change(a, b, df, dr, at):
        if a == b:
            return
        pair = (a, b)
        # system.rs `apply`: the level last stated is the stored values'; the contact adds to the values as
        # they read now, faded (rebase), then `adjust` records the contact.
        before = level(fam[pair], reg[pair]) if pair in known else None
        known.add(pair)
        f, r = faded(pair, at)
        fam[pair] = max(0, min(1000, f + df))
        reg[pair] = max(-1000, min(1000, r + dr))
        last_contact[pair] = at
        after = level(fam[pair], reg[pair])
        if before is not None and before != after:
            crossings.append((a, b, before, after))

    inc = increments(world_dir)
    for _, at, kind, _, p in facts:
        if kind == "spoke":
            s, l = int(p["speaker"]), int(p["listener"])
            change(s, l, inc["spoke_familiarity"], 0, at)
            change(l, s, inc["spoke_familiarity"], 0, at)
        elif kind == "invitation-accepted":
            i, j = int(p["inviter"]), int(p["invitee"])
            change(i, j, 0, inc["accepted_regard"], at)
            change(j, i, 0, inc["accepted_regard"], at)
        elif kind == "invitation-declined":
            change(int(p["inviter"]), int(p["invitee"]), 0, inc["declined_regard"], at)
        elif kind == "group-activity-ended":
            members = [int(x) for x in p["members"].split(";")]
            for a in members:
                for b in members:
                    change(a, b, inc["activity_familiarity"], inc["activity_regard"], at)
    # Values as read at the end of the run (faded under decay), for the tie measures below.
    for pair in list(known):
        fam[pair], reg[pair] = faded(pair, end)
        last_contact[pair] = end
    observed = sorted((int(p["person"]), int(p["counterpart"]), p["from"], p["to"])
                      for _, _, k, _, p in facts if k == "relationship-changed")
    out["fold_check"] = int(sorted(crossings) == observed)
    # Levels as the save states them (valid with decay too): last `to` per directed pair, acquaintance for a
    # pair acquainted with no crossing.
    final = {}
    for _, _, k, _, p in facts:
        if k == "became-acquainted":
            final.setdefault((int(p["person"]), int(p["counterpart"])), "acquaintance")
        elif k == "relationship-changed":
            final[(int(p["person"]), int(p["counterpart"]))] = p["to"]
    out["levels_observed"] = json.dumps({lv: sum(1 for v in final.values() if v == lv)
                                         for lv in ("acquaintance", "friendly", "friend", "close")})
    out["close_observed"] = sum(1 for v in final.values() if v == "close")
    out["friend_or_close_observed"] = sum(1 for v in final.values() if v in ("friend", "close"))
    out["relationship_changed"] = len(observed)
    friendly = [pr for pr in pairs
                if level(fam[pr], reg[pr]) != "acquaintance"
                and level(fam[(pr[1], pr[0])], reg[(pr[1], pr[0])]) != "acquaintance"]
    out["friendly_ties"] = len(friendly)
    deg = defaultdict(int)
    for a, b in friendly:
        deg[a] += 1
        deg[b] += 1
    out["isolates"] = sum(1 for s in seat_ids if deg[s] == 0)
    out["clustering_friendly"] = clustering(seat_ids, friendly)
    top_c = sorted(pairs, key=lambda pr: copres.get(pr, 0), reverse=True)[:len(friendly)]
    out["clustering_copresence_null"] = clustering(seat_ids, top_c)
    out["friendly_in_top_copresence"] = (len(set(friendly) & set(top_c)) / len(friendly)
                                         if friendly else float("nan"))
    directed = [(a, b) for a in seat_ids for b in seat_ids if a != b and (a, b) in known]
    out["rho_F_R"] = spearman([fam[d] for d in directed], [reg[d] for d in directed])
    out["negative_regard_edges"] = sum(1 for d in directed if reg[d] < 0)
    out["levels"] = json.dumps({lv: sum(1 for d in directed if level(fam[d], reg[d]) == lv)
                                for lv in ("acquaintance", "friendly", "friend", "close")})
    out["familiarity_at_max"] = sum(1 for d in directed if fam[d] >= 1000)
    # Homophily by group (groups: key -> label), raw and per co-present hour.
    if groups:
        within = [pr for pr in pairs if groups.get(key_of[pr[0]]) == groups.get(key_of[pr[1]])]
        between = [pr for pr in pairs if pr not in within]
        for name, sel in (("within", within), ("between", between)):
            out[f"W_{name}"] = sum(w.get(pr, 0) for pr in sel) / len(sel) if sel else float("nan")
            hours = sum(copres.get(pr, 0) for pr in sel) / 3600
            out[f"rate_{name}"] = sum(w.get(pr, 0) for pr in sel) / hours if hours else float("nan")
    # Food: sandwiches (and all items) sold per buyer.
    sold = [(at, p) for _, at, k, _, p in facts if k == "sold"]
    out["sold_items"] = sum(int(p.get("count", 1)) for _, p in sold)
    for k, v in rejected(run_dir).items():
        out[f"rejected_{k}"] = v
    # Pair-level vectors for the paired analyses (kept compactly).
    out["_pairs"] = json.dumps({f"{key_of[a]}|{key_of[b]}": [w.get((a, b), 0), copres.get((a, b), 0),
                                                            sched[(a, b)]] for a, b in pairs})
    out["_sold_by_buyer"] = json.dumps(_sold_by_buyer(sold, key_of, ids))
    return out


def _sold_by_buyer(sold, key_of, ids):
    item_key = {v: k for k, v in ids.items()}
    table = defaultdict(lambda: defaultdict(int))
    first = {}
    for at, p in sold:
        buyer = key_of.get(int(p["buyer"]), p["buyer"])
        item = item_key.get(int(p["item"]), p["item"])
        table[buyer][item] += int(p.get("count", 1))
        first.setdefault((buyer, item), at)
    return {b: dict(v) for b, v in table.items()}


GROUPS = {
    # Lakeside's two homes (genesis place), read from the person files at analysis time.
}


def home_groups(world_dir):
    _, _, info = world_people(world_dir)
    return {k: v["routine"][-1][1] if v["routine"] else None for k, v in info.items()}


def main():
    runs = sys.argv[1]
    for arm in sys.argv[2:]:
        arm_dir = os.path.join(runs, arm)
        rows = []
        for name in sorted(os.listdir(arm_dir)):
            run_dir = os.path.join(arm_dir, name)
            if not os.path.exists(os.path.join(run_dir, "facts.tsv.gz")):
                continue
            man = manifest(run_dir)
            world_dir = man["world"] if os.path.isabs(man["world"]) else os.path.join(REPO, man["world"])
            rows.append(metrics(runs, run_dir, home_groups(world_dir)))
        keys = []
        for row in rows:
            for k in row:
                if k not in keys:
                    keys.append(k)
        with open(os.path.join(arm_dir, "metrics.tsv"), "w", encoding="utf-8") as handle:
            handle.write("\t".join(keys) + "\n")
            for row in rows:
                handle.write("\t".join(str(row.get(k, "")) for k in keys) + "\n")
        print(f"{arm}: {len(rows)} runs")


if __name__ == "__main__":
    main()
