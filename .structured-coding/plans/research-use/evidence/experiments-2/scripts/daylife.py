"""The normal-life validity check: per person-day time shares and gross-deviation flags (prereg block "Normal
life", operator direction 2026-12-12: "社会模拟我们一定要让人们正常生活 而不是纯对话；越真实越好").

Input: facts.tsv(.gz) from extract.py (it keeps fell-asleep, woke, meal-ended, shift-started, shift-ended,
walk-started, walk-ended, conversation-ended, person-entered-place). The world begins at 07:00 (ARC-371), so
person-day d runs from BEGIN + 86 400 d for 86 400 s; a session of D days has D person-days per person.

Intervals per person (world seconds):
  sleep    fell-asleep -> the next woke (or the run's end)
  meal     meal-ended: [started, at]
  work     shift-ended: [at - worked, at]   (worked = seconds present during the shift)
  travel   walk-started -> the next walk-ended
  talk     conversation-ended where the person is speaker or listener: [first_line_at, last_line_at], at least 60 s
Exclusive shares assign each minute once, in the order sleep > meal > work > travel > talk > idle. `talk_h` is also
reported non-exclusively (the union of conversation time, overlaps with work included), because talk at work is
exactly what round 1's loops were.

Flags per person-day (thresholds pre-registered 2026-12-12, before any run; reference ATUS 2025 Table 1):
  sleep_low     sleep < 4 h            (ATUS: sleeping 9.03 h per day)
  sleep_high    sleep > 16 h
  no_meal       no meal ended that day (ATUS: eating and drinking 1.21 h; 96.9 % eat on a given day)
  talk_high     talk_h > 4 h           (ATUS: socializing and communicating 1.92 h among those who did; 4 h ~ 2x)
  work_low      a shift ended that day with worked < 50 % of its scheduled length (shift-ended.at - shift-started.at)
  still         no person-entered-place that day (never moved between places)
A person-day with any flag is abnormal. A session is INVALID when more than 25 % of its LM person-days are abnormal.

Usage: daylife.py --days D [--lm-speakers ID,...] [--rows FILE] [--controllers] LABEL=FACTS ...
  Without --lm-speakers every person is in scope and the result is a reference (never INVALID/valid).
  --controllers (MC-0): each row of --rows gains `controller`, the person-day's consults by controller
  (`lm=N;fallback:budget=M;...`, drivers.py over every decision log, rotated files included, of the session
  directory FACTS lies in), and each summary row gains the session's totals, so a person-day the fallback drove
  is visible beside its flags. A person with no decision record (not an LM seat) shows `-`.
"""
import gzip
import sys
from collections import Counter
from pathlib import Path
from collections import defaultdict

BEGIN = 25200
DAY = 86400
ORDER = ("sleep", "meal", "work", "travel", "talk")
THRESH = {"sleep_low_h": 4.0, "sleep_high_h": 16.0, "talk_high_h": 4.0, "work_low": 0.5, "abnormal_share": 0.25}


def facts(path):
    opener = gzip.open if path.endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 5:
                continue
            payload = {}
            for item in parts[4].split("|text=")[0].split("|"):
                if "=" in item:
                    k, v = item.split("=", 1)
                    payload[k] = v
            yield int(parts[1]), parts[2], payload


def intervals(path, end):
    iv = defaultdict(lambda: defaultdict(list))
    open_sleep, open_walk, shift_start = {}, {}, {}
    entered = defaultdict(set)
    people = set()
    for at, kind, p in sorted(facts(path), key=lambda r: r[0]):
        if kind == "fell-asleep":
            open_sleep[p["person"]] = at
        elif kind == "woke" and p.get("person") in open_sleep:
            iv[p["person"]]["sleep"].append((open_sleep.pop(p["person"]), at))
        elif kind == "meal-ended":
            iv[p["person"]]["meal"].append((int(p["started"]), at))
        elif kind == "shift-started":
            shift_start[p["employee"]] = at
        elif kind == "shift-ended":
            e = p["employee"]
            iv[e]["work"].append((at - int(p["worked"]), at))
            if e in shift_start:
                iv[e]["shift"].append((shift_start.pop(e), at, int(p["worked"])))
        elif kind == "walk-started":
            open_walk[p["person"]] = at
        elif kind == "walk-ended" and p.get("person") in open_walk:
            iv[p["person"]]["travel"].append((open_walk.pop(p["person"]), at))
        elif kind == "conversation-ended":
            a, b = int(p["first_line_at"]), int(p["last_line_at"])
            for who in (p["speaker"], p["listener"]):
                iv[who]["talk"].append((a, max(b, a + 60)))
        elif kind == "person-entered-place":
            entered[p["person"]].add((at - BEGIN) // DAY)
        for key in ("person", "employee", "speaker", "listener"):
            if key in p and kind != "named":
                people.add(p[key])
    for who, start in open_sleep.items():
        iv[who]["sleep"].append((start, end))
    for who, start in open_walk.items():
        iv[who]["travel"].append((start, end))
    return iv, entered, people


def minutes(spans, lo, hi):
    out = set()
    for a, b in spans:
        a, b = max(a, lo), min(b, hi)
        out.update(range((a - lo) // 60, (b - lo + 59) // 60) if b > a else ())
    return out


def person_days(path, days, scope):
    end = BEGIN + days * DAY
    iv, entered, people = intervals(path, end)
    who_all = sorted(scope if scope is not None else people, key=lambda x: int(x) if x.isdigit() else 0)
    rows = []
    for who in who_all:
        for d in range(days):
            lo, hi = BEGIN + d * DAY, BEGIN + (d + 1) * DAY
            taken, share = set(), {}
            for cat in ORDER:
                mins = minutes(iv[who][cat], lo, hi) - taken
                share[cat] = len(mins) / 60
                taken |= mins
            share["idle"] = (1440 - len(taken)) / 60
            talk_h = len(minutes(iv[who]["talk"], lo, hi)) / 60
            meals = sum(1 for a, b in iv[who]["meal"] if lo <= b < hi)
            shifts = [(s, e, w) for s, e, w in iv[who]["shift"] if lo <= e < hi]
            flags = []
            if share["sleep"] < THRESH["sleep_low_h"]:
                flags.append("sleep_low")
            if share["sleep"] > THRESH["sleep_high_h"]:
                flags.append("sleep_high")
            if meals == 0:
                flags.append("no_meal")
            if talk_h > THRESH["talk_high_h"]:
                flags.append("talk_high")
            if any(e > s and w < THRESH["work_low"] * (e - s) for s, e, w in shifts):
                flags.append("work_low")
            if d not in entered[who]:
                flags.append("still")
            rows.append((who, d, share, talk_h, meals, flags))
    return rows


def consults_by_day(session):
    """{(person id, day): Counter of consult controllers} over the session's decision logs (drivers.py)."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from drivers import UNKNOWN, Drivers, consult_at, controller_of_record

    drivers = Drivers(session)
    out = defaultdict(Counter)
    for row in drivers.records:
        at, person = consult_at(row), drivers.person_of_seat.get(row["seat"])
        if at is not None and person is not None:
            out[(person, (at - BEGIN) // DAY)][controller_of_record(row)] += 1
    # A person-day up to the first record its rotated logs kept is (partly) unknown: marked, never counted as lm.
    for person, at in drivers.covered_from.items():
        for day in range((at - BEGIN) // DAY + 1):
            out[(person, day)][UNKNOWN] = 1
    return out


def listed(counts):
    return ";".join(f"{k}={v}" for k, v in sorted(counts.items())) if counts else "-"


def main(argv):
    days, scope, rows_out, items, controllers = None, None, None, [], False
    args = iter(argv)
    for arg in args:
        if arg == "--days":
            days = int(next(args))
        elif arg == "--lm-speakers":
            scope = set(next(args).split(","))
        elif arg == "--controllers":
            controllers = True
        elif arg == "--rows":
            rows_out = next(args)
        elif "=" in arg:
            items.append(arg.split("=", 1))
        else:
            raise SystemExit(__doc__)
    if days is None or not items:
        raise SystemExit(__doc__)
    detail = ["label\tperson\tday\t" + "\t".join(f"{c}_h" for c in (*ORDER, "idle")) + "\ttalk_union_h\tmeals\tflags"
              + ("\tcontroller" if controllers else "")]
    print("label\tscope\tperson_days\tabnormal\tabnormal_share\tverdict\t"
          + "\t".join(f"mean_{c}_h" for c in (*ORDER, "idle")) + "\tmean_talk_union_h\tflag_counts"
          + ("\tcontrollers" if controllers else ""))
    for label, path in items:
        rows = person_days(path, days, scope)
        by_day = consults_by_day(Path(path).parent) if controllers else {}
        n = len(rows)
        abnormal = sum(1 for r in rows if r[5])
        share = abnormal / n if n else 0.0
        verdict = ("INVALID" if share > THRESH["abnormal_share"] else "valid") if scope is not None else "reference"
        means = [sum(r[2][c] for r in rows) / n if n else 0 for c in (*ORDER, "idle")]
        counts = defaultdict(int)
        for r in rows:
            for f in r[5]:
                counts[f] += 1
            detail.append(f"{label}\t{r[0]}\t{r[1]}\t" + "\t".join(f"{r[2][c]:.2f}" for c in (*ORDER, "idle"))
                          + f"\t{r[3]:.2f}\t{r[4]}\t{','.join(r[5]) or '-'}"
                          + (f"\t{listed(by_day.get((r[0], r[1])))}" if controllers else ""))
        talk_mean = sum(r[3] for r in rows) / n if n else 0
        print(f"{label}\t{'lm' if scope is not None else 'all'}\t{n}\t{abnormal}\t{share:.2f}\t{verdict}\t"
              + "\t".join(f"{m:.2f}" for m in means) + f"\t{talk_mean:.2f}\t"
              + (",".join(f"{k}:{v}" for k, v in sorted(counts.items())) or "-")
              + (f"\t{listed(sum(by_day.values(), Counter()))}" if controllers else ""))
    if rows_out:
        with open(rows_out, "w", encoding="utf-8") as handle:
            handle.write("\n".join(detail) + "\n")


if __name__ == "__main__":
    main(sys.argv[1:])
