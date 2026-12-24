"""What sleeping people did, and what they were counted as doing, in recorded sessions (#907 and #908).

    python3 -I asleep_acts.py SESSION_DIR...

Reads `all.jsonl.gz` (the facts) and `cognition-state/*.decisions.jsonl*` (one line per consult), and writes nothing.

`acts`    every accepted act chosen at a consult whose own situation says the person was asleep, by how the sleep began.
`ends`    how sleeps ended, by how they began; for a collapse ended by an act, the minutes slept and the minutes left.
`shifts`  every shift of a person, cut into seconds at the workplace and, of those, asleep. "Attended" takes the sleep
          out: the shift is attended from the first second at the workplace and awake. The recorded numbers are printed
          beside it. Shifts that had not ended when the session ended are left out, and the wage is the job's own.

Standard library only.
"""

import collections
import gzip
import json
import pathlib
import statistics
import sys

DAY = 86400


def ident(value):
    return str(value["entity"] if isinstance(value, dict) else value)


def read_facts(session):
    facts = {}
    with gzip.open(session / "all.jsonl.gz", "rt") as lines:
        for line in lines:
            fact = json.loads(line)
            facts[int(fact["id"])] = fact
    return [facts[key] for key in sorted(facts)]


def read_acts(session, names):
    for path in sorted((session / "cognition-state").glob("*.decisions.jsonl*")):
        with open(path) as lines:
            for line in lines:
                row = json.loads(line)
                request = (row.get("record") or {}).get("request") or {}
                if row.get("kind") == "decision" and request.get("action_type") and "accepted" in (row["answers"] or []):
                    seen = row["input"]["situation"]
                    if seen.get("asleep_since") is not None:
                        yield names[seen["me"]], seen["at"], request["action_type"], row["input"]["trigger"]["kind"]


def overlap(spans, low, high):
    return [(max(low, a), min(high, b)) for a, b in spans if a < high and b > low]


def seconds(spans):
    return sum(b - a for a, b in spans)


def main():
    acts, ends, cut, shifts = collections.Counter(), collections.Counter(), [], []
    for argument in sys.argv[1:]:
        session = pathlib.Path(argument)
        log = read_facts(session)
        names, jobs = {}, {}
        sleeps, stays = collections.defaultdict(list), collections.defaultdict(list)
        begun, late = {}, {}
        for fact in log:
            body, at, kind = fact["payload"]["payload"], fact["at"], fact["event_type"]
            if kind == "named" and "person" in body:
                names[body["name"]] = ident(body["person"])
            elif kind == "hired":
                jobs[ident(body["employee"])] = body["job"]
            elif kind == "alarm-set":
                sleeps[ident(body["person"])].append([at, float("inf"), body.get("how", "chosen"), body["alarm"], None])
            elif kind == "woke":
                sleeps[ident(body["person"])][-1][1::3] = [at, body["reason"]]
            elif kind == "arrived":
                who, place = ident(body["person"]), ident((body.get("location") or body)["place"])
                if not stays[who] or stays[who][-1][1] != place:
                    stays[who].append((at, place))
            elif kind == "late-for-shift":
                late[ident(body["employee"]), body["shift"]] = body
            elif kind == "shift-started":
                begun[ident(body["employee"])] = (at, body["present"])
            elif kind == "shift-ended" and ident(body["employee"]) in begun:
                who = ident(body["employee"])
                start, present = begun.pop(who)
                shifts.append((who, start, at, present, body["worked"], jobs[who], late.get((who, start)), sleeps[who], stays[who]))
        for who, at, act, trigger in read_acts(session, names):
            rest = [s for s in sleeps[who] if s[0] <= at <= s[1]]
            acts[rest[-1][2] if rest else "?", act, trigger] += 1
        for mine in sleeps.values():
            for start, end, how, alarm, why in mine:
                ends[how, why or "asleep at the end of the session"] += 1
                if how == "overcome" and why in ("acted", "addressed"):
                    cut.append(((end - start) // 60, (alarm - end) // 60))
    print("accepted acts chosen while asleep", sum(acts.values()))
    for key, count in acts.most_common():
        print(f"  {count:4}  {' | '.join(key)}")
    print("sleeps, by beginning and end")
    for key, count in sorted(ends.items()):
        print(f"  {count:4}  {' | '.join(key)}")
    if cut:
        print("collapses ended before the alarm:", len(cut), "median minutes slept", statistics.median(c[0] for c in cut),
              "median minutes left", statistics.median(c[1] for c in cut))
    report(shifts)


def report(shifts):
    counted = collections.Counter()
    worked = slept = lost = paid = mismatch = 0
    lateness, during = [], collections.Counter()
    for who, start, end, present, recorded, job, late, sleeps, stays in shifts:
        place = ident(job["workplace"])
        there = [(at, stays[i + 1][0] if i + 1 < len(stays) else float("inf")) for i, (at, p) in enumerate(stays) if p == place]
        there = overlap(there, start, end)
        asleep = [span for low, high in there for span in overlap([(s[0], s[1]) for s in sleeps], low, high)]
        mismatch += abs(seconds(there) - recorded) > 120
        worked += recorded
        slept += seconds(asleep)
        paid += job["wage"] * recorded / 3600
        lost += job["wage"] * seconds(asleep) / 3600
        at_start = next((s for s in asleep if s[0] == start), None) if present else None
        was = "on time" if present else "late" if late and not late["absent"] else "absent"
        if seconds(there) - seconds(asleep) <= 0:
            now = "absent"
        elif at_start:
            now = "late"
            lateness.append((at_start[1] - start) // 60)
        else:
            now = was
        counted[was, now] += 1
        during["fell asleep at work after the start"] += sum(low > start for low, _ in asleep)
        for low, _ in asleep:
            how = next(s[2] for s in sleeps if s[0] <= low <= s[1])
            during["of them " + how] += low > start
            during["asleep at the start, " + how] += low == start and present
    print("shifts ended", len(shifts), "| rebuilt time at work differs from the record by over 2 minutes:", mismatch)
    for (was, now), count in sorted(counted.items()):
        print(f"  {count:4}  recorded {was} | attended {now}")
    if lateness:
        print("  asleep at the start and awake later in the shift: minutes late, median", statistics.median(lateness), "max", max(lateness))
    print(f"hours at work {worked / 3600:.0f}, of them asleep {slept / 3600:.0f} ({slept / worked:.0%})")
    print(f"wages {paid / 100:.0f}, of them for time asleep {lost / 100:.0f} ({lost / paid:.0%})")
    print(dict(during))


main()
