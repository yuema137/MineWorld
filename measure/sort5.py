"""How near people pass each other in a saved run: python passings.py <save dir> <label>. Reads facts only."""
import json, math, re, sqlite3, struct, sys
from collections import Counter, defaultdict
from pathlib import Path
import zstandard
db = sqlite3.connect(str(Path(sys.argv[1]) / "world.sqlite"))
WANT = (b'"event_type":"arrived"', b'"event_type":"sat-down"', b'"event_type":"stood-up"', b'"event_type":"walk-started"', b'"event_type":"walk-ended"', b'"event_type":"stopped-short"')
def facts():
    for (blob,) in db.execute("select facts from sealed order by first_revision"):
        raw = zstandard.ZstdDecompressor().decompress(blob); o = 0
        while o < len(raw):
            n, = struct.unpack_from("<I", raw, o + 16); yield raw[o + 20:o + 20 + n]; o += 20 + n
    for (b,) in db.execute("select fact from facts order by event_id"): yield b
rank = defaultdict(list); strode = set(); waits = defaultdict(int); steer = {}; enters = {}; idle = {}
state = {}                      # person -> (t, place, x, y)
walking, seated = set(), set()
MODEL = sys.argv[3]; aside = {}; order = {}; seq = 0; began = {}; moves = defaultdict(dict)   # (place, t) -> who -> [first from, last to]
V = 1340
strides = defaultdict(list)     # (place, t) -> [(person, x0, y0, x1, y1)]
where = defaultdict(list)       # person -> [(t, place, x, y, seated)]
held_row = {}; rows_ = Counter(); lower_ = {}; kinds = Counter(); yield_row = {}; longest_ = [0]; out_ = Counter(); moved_for = defaultdict(list)
ended = Counter(); short = Counter(); span = defaultdict(list)
for raw in facts():
    if not any(w in raw[:400] for w in WANT): continue
    f = json.loads(raw); kind = f["event_type"]; t = f["at"]
    p = json.loads(bytes(f["payload"]["payload"])); who = p["person"]["entity"]
    if kind == "stopped-short":
        short["all"] += 1; by = p.get("by") or p.get("stopped_by"); by = by.get("entity") if isinstance(by, dict) else by
        if p.get("waits_until") is not None:
            short["held"] += 1; n = held_row.get(who, (0, 0)); held_row[who] = (t, n[1] + 1 if n[0] == t - 1 else 1); rows_[held_row[who][1]] += 1
            higher = by in walking and (began.get(by, 0), int(by)) < (began.get(who, 0), int(who)); lower_[who] = (t, higher)
            asked = any(x[0] == who for x in moved_for.get(t, ())); kinds["asks for room" if asked else "yields to a higher rank" if higher else "yields to a lower rank or nobody"] += 1
            y = yield_row.get(who, (0, 0)); yield_row[who] = (t, 0) if asked else (t, y[1] + 1 if y[0] == t - 1 else 1); longest_[0] = max(longest_[0], yield_row[who][1])
        continue
    if kind == "walk-started": began[who] = t; rank[who].append(t); walking.add(who); span[who].append([t, None])
    elif kind == "walk-ended":
        walking.discard(who); o = p["outcome"]
        if o == "stalled": l_ = lower_.get(who, (-9, 0)); out_[("held, by a higher rank" if l_[1] else "held, by others") if l_[0] >= t - 1 else "not held"] += 1
        ended[o if isinstance(o, str) else json.dumps(o)[:30]] += 1
        if span[who]: span[who][-1][1] = t
    elif kind in ("sat-down", "stood-up"):
        (seated.add if kind == "sat-down" else seated.discard)(who)
        if where[who]: a = where[who][-1]; where[who].append((t, a[1], a[2], a[3], who in seated))
    else:
        l = p["location"]; at = l.get("local")
        if at is None: continue
        place = l["place"]["entity"]; x, y = at["x"], at["y"]
        by = [x_ for x_ in f.get("participants", []) if x_ != who]
        if by:
            moved_for[t].append((by[0], who))
            h = where[by[0]]; came = len(h) < 2 or h[-1][0] != t or h[-2][1] != h[-1][1]
            waits[(by[0], t)] |= 2 if came else 1; steer[(by[0], t)] = by[0] in walking
            enters[(who, t)] = came; aside.setdefault((who, t), (by[0], who in walking, math.dist(where[who][-1][2:4], (x, y)) if where[who] and where[who][-1][1] == place else 0))
        else: strode.add((who, t))
        seq += 1; order.setdefault((who, t), seq); idle[who, t] = who not in walking
        if where[who] and where[who][-1][1] == place:
            old = where[who][-1]; m = moves[place, t]
            if who in m: m[who][1] = (x, y)
            else: m[who] = [(old[2], old[3]), (x, y)]
        where[who].append((t, place, x, y, False)); seated.discard(who)
# positions by second, only while somebody walks
import bisect
times = {w: [r[0] for r in rows] for w, rows in where.items()}
STRIDE = 1                      # a stride is told when it ends, one second after it began
def pos(w, t):                  # where w is drawn at t, and whether seated; None before the first arrival
    i = bisect.bisect_right(times[w], t) - 1
    if i < 0: return None
    a = where[w][i]
    if i + 1 < len(where[w]):
        n = where[w][i + 1]; t0 = max(a[0], n[0] - STRIDE)
        if n[1] == a[1] and t > t0 and n[2:4] != a[2:4]:
            u = (t - t0) / (n[0] - t0)
            if MODEL == "drawn" and not idle.get((w, n[0])): u = min(1, u * V / max(1, math.hypot(n[2] - a[2], n[3] - a[3])))
            return (t, a[1], a[2] + u * (n[2] - a[2]), a[3] + u * (n[3] - a[3]), False)
    return a
def done(m):
    return 1 if MODEL == "even" or (len(m) > 2 and m[2]) else min(1, math.dist(m[0], m[1]) / V)
def at(m, t):
    e = done(m); u = 1 if e == 0 else min(1, t / e); return (m[0][0] + u * (m[1][0] - m[0][0]), m[0][1] + u * (m[1][1] - m[0][1]))
def near(p, q):                 # nearest distance of two people over one second, and when
    cuts = sorted({0, done(p), done(q), 1}); best = (9e9, 0)
    for a, b in zip(cuts, cuts[1:]):
        (px, py), (qx, qy), (rx, ry), (sx, sy) = at(p, a), at(q, a), at(p, b), at(q, b)
        ax, ay = px - qx, py - qy; bx, by = rx - sx - ax, ry - sy - ay
        n = bx * bx + by * by; s = 0 if n == 0 else max(0, min(1, -(ax * bx + ay * by) / n))
        best = min(best, (math.hypot(ax + s * bx, ay + s * by), a + s * (b - a)))
    return best
def ranked(w, t):
    i = bisect.bisect_left(rank[w], t) - 1; return (rank[w][i] if i >= 0 else -1, w)
def way(m, x, t): return (*m[x][:2], idle.get((x, t)))
def shorter(m, w, t, others):   # how far w may go beside the ways of others
    q0, q1 = m[w][:2]
    for k in (1, 2, 4, 8, 0):
        end = q0 if k == 0 else (q0[0] + (q1[0] - q0[0]) / k, q0[1] + (q1[1] - q0[1]) / k)
        if all(near((q0, end, False), way(m, x, t))[0] >= min(510, math.dist(q0, m[x][0])) - 1 for x in others): return "stand" if k == 0 else f"1/{k}"
    return "not even standing"
def sort(w, o, t, place):
    m = moves.get((place, t), {})
    if w not in m or o not in m: return "other"
    d0 = "" if math.dist(m[w][0], m[o][0]) >= 510 else ", <510 at start"
    for a, b in ((w, o), (o, w)):
        if (b, t) in aside and aside[b, t][0] == a:
            by, walks, far = aside[b, t]
            return f"{'E' if enters[b, t] else 'A'}: {'walker' if walks else 'idle person'} {'nudged' if far <= 260 else 'steps aside'} for the other{d0}: other goes {shorter(m, a, t, [b])}"
    if (w, t) in aside or (o, t) in aside:
        b, a = (w, o) if (w, t) in aside else (o, w)
        if (a, t) in aside: return f"B: both moved aside by a third{d0}"
        late = order[a, t] > order[b, t]
        return f"C: one moved aside by a third, the other strode {'later' if late else 'earlier'}{d0}" + (f": goes {shorter(m, a, t, [b])}" if late else "")
    late = o if order[o, t] > order[w, t] else w
    return f"D: two strides{d0}: later goes {shorter(m, late, t, [w if late == o else o])}"
inspan = {w: sorted((x, y if y is not None else 9e18) for x, y in v) for w, v in span.items()}
def on_walk(w, t):
    v = inspan.get(w, []); k = bisect.bisect_right(v, (t, 9e19)) - 1
    return k >= 0 and v[k][0] <= t < v[k][1]
def drawn(w, S, here):          # figures.gd at 30 frames a second, told once a world second; frames from S - 1 to S + 2.5
    rng = random.Random(f"{w} {S}"); at = None; yaw = rng.uniform(-math.pi, math.pi); way = []; going = False; goal = None; speed = 0.0; changed = S - 13; was = False; out = []
    for t in range(S - 12, S + 3):
        k = bisect.bisect_right(times[w], t) - 1; r = where[w][k] if k >= 0 else None
        if r is None or r[1] != here: at = None; way = []; out += [None] * 30 if t >= S - 1 else []; continue
        now = (r[2], r[3]); walks = on_walk(w, t)
        if at is None: at = now; goal = now; speed = 0.0
        moved = math.dist(now, goal)
        if moved > 0.5:
            if not (not walks and was): speed = min(moved / max(0.1, min(1.0, t - changed)), 3100)
            changed = t; way.append(now)
        if walks: speed = V
        goal = now; was = walks
        for f in range(30):
            if t >= S - 1: out.append([round(at[0]), round(at[1])])
            step = 1 / 30
            while len(way) > 1 and math.dist(way[0], at) <= 10: way.pop(0)
            if not way: continue
            d = math.dist(way[0], at)
            if d <= 10: going = False; at = way[0]; continue
            left = d + sum(math.dist(x, y) for x, y in zip(way, way[1:]))
            v = min(max(3100, speed), max(speed, left / 2))
            ahead = math.atan2(way[0][1] - at[1], way[0][0] - at[0])
            if going: yaw = ahead
            else:
                off = (ahead - yaw + math.pi) % (2 * math.pi) - math.pi; turn = math.radians(125) * step
                yaw += max(-turn, min(turn, off)); off = (ahead - yaw + math.pi) % (2 * math.pi) - math.pi
                going = abs(off) < 1e-6; v *= max(0.0, math.cos(off))
            go = min(v * step, left)
            while len(way) > 1 and go >= d: go -= d; at = way.pop(0); d = math.dist(way[0], at)
            if d > 0: g = min(go, d); at = (at[0] + (way[0][0] - at[0]) * g / d, at[1] + (way[0][1] - at[1]) * g / d)
    return out[:105]
import random
sorted_ = Counter(); causes = Counter(); hours = Counter()
first = defaultdict(list); mins = []; geo = defaultdict(list); once = defaultdict(list)
for w, spans in span.items():
    for a, b in spans:
        if b is None or b - a > 3600: continue
        track = {}
        for t in range(a, b + 1): track[t] = pos(w, t)
        for o in where:
            if o == w: continue
            series = []
            for t in range(a, b):
                p0, p1 = track[t], track[t + 1]; q0, q1 = pos(o, t), pos(o, t + 1)
                if None in (p0, p1, q0, q1) or not (p0[1] == p1[1] == q0[1] == q1[1]): series.append(None); continue
                d, at_s = near(((p0[2], p0[3]), (p1[2], p1[3]), idle.get((w, t + 1))), ((q0[2], q0[3]), (q1[2], q1[3]), idle.get((o, t + 1))))
                series.append((d, math.dist(p0[2:4], q0[2:4]), math.dist(p1[2:4], q1[2:4]), "seated" if q0[4] else "still" if q0[2:4] == q1[2:4] else "walking", at_s))
            i = 0
            while i < len(series):          # one passing: a run of seconds nearer than 1.2 m, further off before and after
                if series[i] is None or series[i][0] > 1200: i += 1; continue
                j = i
                while j < len(series) and series[j] is not None and series[j][0] <= 1200: j += 1
                m = min(range(i, j), key=lambda q: series[q][0]); d, kind = series[m][0], series[m][3]
                if series[i][1] > d + 100 and series[j - 1][2] > d + 100:
                    mins.append((d, kind)); at_ = []
                    pair, when = tuple(sorted((w, o))), a + m      # both walk: the same moment is met from both sides
                    if any(abs(when - t) <= 2 for t in once[pair]): i = j; continue
                    once[pair].append(when); first[kind].append(round(d))
                    why = sort(w, o, when + 1, track[a + m][1]) if kind == "walking" else kind
                    if kind == "walking" and d < 490: sorted_[why] += 1
                    causes[why.split(":")[0] + (why.split(":")[1][:22] if why[1:2] == ":" else "")] += 1
                    here = track[a + m][1]
                    fa, fb = drawn(w, when + 1, here), drawn(o, when + 1, here); at_ = [[p_, q_] for p_, q_ in zip(fa, fb)]
                    geo[kind].append([round(d), track[a + m][1], at_, why])
                i = j
B = [0, 505, 520, 555, 575, 620, 700, 800, 900, 1000]
out = {"label": sys.argv[2], "ended": dict(ended)}
for name, flag in (("walking", "walking"), ("still", "still"), ("seated", "seated")):
    v = [d for d, s in mins if s == flag]; out[name] = {"n": len(v), "d": [round(x) for x in v if x < 1000]}
import random
random.seed(1)
out["sorted"] = dict(sorted_); out["strides"] = sum(len(v) for v in moves.values()); out["aside"] = len(aside); out["waits"] = {"in place": sum(v == 1 for v in waits.values()), "coming in": sum(v & 2 > 0 for v in waits.values()), "in place, mover not on a walk": sum(v == 1 and not steer[k] for k, v in waits.items())}; out["causes"] = dict(causes)
out["geo"] = {k: random.sample(v, min(len(v), 120)) for k, v in geo.items()}
out["once"] = {k: {"n": len(v), "d": [x for x in v if x < 1000]} for k, v in first.items()}
again = [b - a for v in once.values() for a, b in zip(sorted(v), sorted(v)[1:])]
dur = [b - a for v in span.values() for a, b in v if b is not None]
out["extra"] = {"stopped_short": dict(short), "stalled": dict(out_), "held_kinds": dict(kinds), "longest_yield": longest_[0], "longest_held": max(rows_, default=0), "held_rows_over_5": rows_[6], "met_again_within_5s": sum(x <= 5 for x in again), "walks": len(dur), "walk_seconds": sum(dur), "nearer_490": {k: sum(d < 490 for d in v) for k, v in first.items()}}
print("SUM " + json.dumps({"label": sys.argv[2], "ended": dict(ended), "sorted": dict(sorted_), "strides": out["strides"], "aside": out["aside"], "waits": out["waits"], **out["extra"]}))
print("PASSINGS " + json.dumps(out, separators=(",", ":")))
print(sys.argv[2], dict(ended), {n: [sum(a <= d < b for d in out[n]["d"]) for a, b in zip(B, B[1:])] for n in ("walking", "still", "seated")}, file=sys.stderr)
