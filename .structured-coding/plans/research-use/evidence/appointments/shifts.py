"""How model-driven people came to their shifts, from recorded sessions.

    python3 -I shifts.py [--each] SESSION_DIR...

Reads `all.jsonl.gz` (the facts) and `cognition-state/*.decisions.jsonl*` (one line per consult), and writes nothing.
One case is one `shift-started` of a person whose seat a model drove, later than the session's first hour. Terms:

    leave by    the shift's start less the walk, as the person's own plan line gives it ("about N minutes")
    asleep      at the instant an hour before the start, where `upcoming` first asks
    woken by    the `reason` of the last `woke` in the 12 hours before the start; `upcoming` if an `upcoming` consult
                logged asleep chose an act at most 60 s before that `woke`
    left on     the trigger of the consult whose `go` led to the workplace for the stay that the start fell in
    other       consults of other kinds while awake, in the hour before leave-by

A second count takes every accepted `sleep` act: its minutes, and for one with a shift of that person in the next 12
hours, whether the prompt's situation gave the shift's start and whether the alarm was set after it.

A third count takes the awake time of everybody a model drove, from the first fact of the session to the last, cut at each
awake consult that is not `upcoming`: the share of that time in gaps of more than two hours.

`--each` prints every case. Standard library only.
"""

import collections
import gzip
import json
import pathlib
import re
import sys

HOUR = 3600


def ident(value):
    return str(value["entity"] if isinstance(value, dict) else value)


def read_facts(session):
    facts = {}
    with gzip.open(session / "all.jsonl.gz", "rt") as lines:
        for line in lines:
            fact = json.loads(line)
            facts[int(fact["id"])] = fact
    return [facts[key] for key in sorted(facts)]


def read_consults(session, names):
    consults, walk = collections.defaultdict(list), {}
    for path in sorted((session / "cognition-state").glob("*.decisions.jsonl*")):
        with open(path) as lines:
            for line in lines:
                row = json.loads(line)
                if row.get("kind") != "decision":
                    continue
                seen, record = row["input"]["situation"], row["record"]
                who, now = names[seen["me"]], seen["at"]
                proposal, request = record.get("proposal") or {}, record.get("request") or {}
                consults[who].append(
                    {
                        "at": now,
                        "kind": row["input"]["trigger"]["kind"],
                        "asleep": seen.get("asleep_since") is not None,
                        "act": request.get("action_type"),
                        "to": str(proposal.get("place")),
                        "minutes": ((request.get("payload") or {}).get("payload") or {}).get("for"),
                        "starts": re.findall(r"starts at (\d\d:\d\d)", " ".join(seen.get("plans") or ())),
                        "ok": "accepted" in (row.get("answers") or []),
                    }
                )
                for plan in seen.get("plans") or ():
                    found = re.search(r"starts at (\d\d):(\d\d);.*about (\d+) minutes", plan)
                    if found:
                        begins = now - now % 86400 + (int(found[1]) * 60 + int(found[2])) * 60
                        begins += 86400 * (begins < now)
                        walk[who, begins] = max(int(found[3]), walk.get((who, begins), 0))
    for mine in consults.values():
        mine.sort(key=lambda one: one["at"])
    return consults, walk


def cases(session):
    names, work, late, shifts = {}, {}, {}, []
    sleeps, arrivals = collections.defaultdict(list), collections.defaultdict(list)
    log = read_facts(session)
    for fact in log:
        body, at, kind = fact["payload"]["payload"], fact["at"], fact["event_type"]
        if kind == "named" and "person" in body:
            names[body["name"]] = ident(body["person"])
        elif kind == "hired":
            work[ident(body["employee"])] = ident(body["job"]["workplace"])
        elif kind == "alarm-set":
            sleeps[ident(body["person"])].append({"from": at, "alarm": body["alarm"], "to": float("inf"), "why": None,
                                                       "how": body.get("how", "chosen")})
        elif kind == "woke":
            sleeps[ident(body["person"])][-1].update(to=at, why=body["reason"])
        elif kind == "arrived":
            arrivals[ident(body["person"])].append((at, ident((body.get("location") or body)["place"])))
        elif kind == "late-for-shift":
            late[ident(body["employee"]), body["shift"]] = (body["late_by"], body["absent"])
        elif kind == "shift-started" and at > log[0]["at"] + HOUR:
            shifts.append((ident(body["employee"]), at, body["present"]))
    consults, walk = read_consults(session, names)
    yield from ({"gap": gap} for who, mine in consults.items() for gap in gaps(log[0]["at"], log[-1]["at"], mine, sleeps[who]))
    for who, mine in consults.items():
        for one in mine:
            if one["act"] == "sleep" and one["ok"]:
                ahead = [at for person, at, _ in shifts if person == who and one["at"] < at <= one["at"] + 12 * HOUR]
                clock = f"{ahead[0] % 86400 // 3600:02}:{ahead[0] % 3600 // 60:02}" if ahead else None
                yield {
                    "bedtime": one["minutes"],
                    "shift_ahead": bool(ahead),
                    "start_shown": clock in one["starts"],
                    "alarm_after_start": bool(ahead) and one["at"] + 60 * one["minutes"] > ahead[0],
                }
    for who, at, present in shifts:
        if who in consults:
            yield case(session.name, who, at, present, consults[who], walk.get((who, at)), sleeps[who], arrivals[who],
                       work.get(who), late.get((who, at)))


def gaps(first, last, mine, sleeps):
    """Seconds between one occasion to think and the next, inside each stretch of being awake."""
    begin = first
    for rest in [*sleeps, {"from": last, "to": last}]:
        inside = [c["at"] for c in mine if not c["asleep"] and c["kind"] != "upcoming" and begin <= c["at"] <= rest["from"]]
        points = [begin, *inside, rest["from"]]
        yield from (later - earlier for earlier, later in zip(points, points[1:]))
        begin = rest["to"]
        if begin > last:
            return


def case(session, who, at, present, mine, minutes, sleeps, arrivals, workplace, lateness):
    leave = at - 60 * (minutes or 0)
    rest = next((s for s in sleeps if s["from"] <= at - HOUR < s["to"]), None)
    asked = [c for c in mine if c["kind"] == "upcoming" and at - HOUR - 60 <= c["at"] < at]
    woken = None
    ended = [s for s in sleeps if at - 12 * HOUR < s["to"] <= at]
    if ended:
        last = ended[-1]["to"]
        woken = ended[-1]["why"]
        if any(c["asleep"] and c["act"] and last - 60 <= c["at"] <= last for c in asked):
            woken = "upcoming"
    left = None
    came = [a for a in arrivals if a[0] <= at]
    if came and came[-1][1] == workplace:
        first = len(came) - 1
        while first and came[first - 1][1] == workplace:
            first -= 1
        gone = [c for c in mine if c["act"] == "walk-to" and c["to"] == workplace and c["ok"] and c["at"] <= came[first][0]]
        left = gone[-1]["kind"] if gone and gone[-1]["at"] > came[first][0] - 2 * HOUR else "no go found"
    result = "on time" if present else "late" if lateness and not lateness[1] else "absent"
    return {
        "session": session,
        "who": who,
        "start": f"day {at // 86400} {at % 86400 // 3600:02}:{at % 3600 // 60:02}",
        "walk": minutes,
        "result": result,
        "late_min": lateness[0] // 60 if lateness else 0,
        "asleep_hour_before": rest is not None,
        "sleep": None if rest is None else rest["how"],
        "alarm_min_before_leaving": None if rest is None else (leave - rest["alarm"]) // 60,
        "asleep_at_start": any(s["from"] <= at < s["to"] for s in sleeps),
        "woken_by": woken,
        "left_on": left,
        "asked": len(asked),
        "asked_asleep": [c["act"] for c in asked if c["asleep"]],
        "other": sum(not c["asleep"] and c["kind"] != "upcoming" and leave - HOUR <= c["at"] <= leave for c in mine),
    }


def table(title, rows, *keys):
    print(title)
    counted = collections.Counter(tuple(str(row[key]) for key in keys) for row in rows)
    for values, count in counted.most_common():
        print(f"  {count:4}  " + " | ".join(f"{key}={value}" for key, value in zip(keys, values)))


def main():
    paths = [argument for argument in sys.argv[1:] if argument != "--each"]
    found = [row for path in paths for row in cases(pathlib.Path(path))]
    beds = [row for row in found if "bedtime" in row]
    waits = [row["gap"] for row in found if "gap" in row]
    rows = [row for row in found if "result" in row]
    if "--each" in sys.argv:
        for row in rows:
            print(json.dumps(row))
    print("shifts", len(rows))
    table("result", rows, "result")
    slept = [row for row in rows if row["asleep_hour_before"]]
    awake = [row for row in rows if not row["asleep_hour_before"]]
    table("asleep an hour before", slept, "result", "woken_by", "asleep_at_start")
    table("awake an hour before", awake, "result", "left_on")
    table("asleep an hour before, how the sleep began", slept, "sleep", "woken_by")
    saved = [row for row in slept if row["woken_by"] == "upcoming"]
    table("woken by upcoming, how the sleep began", saved, "sleep", "result")
    for label, low, high in (("in time", 0, 9999), ("1 to 20 min too late", -20, -1), ("more than 20 min too late", -9999, -21)):
        some = [row for row in saved if low <= row["alarm_min_before_leaving"] <= high]
        print(f"  woken by upcoming, their own alarm {label}: {len(some)},",
              dict(collections.Counter(row["sleep"] for row in some)))
    lost = [row for row in saved if row["result"] == "on time" and row["alarm_min_before_leaving"] < 0]
    print("  woken by upcoming, on time, own alarm too late:", len(lost), dict(collections.Counter(r["sleep"] for r in lost)),
          "of them at most 20 min:", sum(row["alarm_min_before_leaving"] >= -20 for row in lost))
    alone = [row for row in awake if row["left_on"] == "upcoming"]
    print("awake, left on upcoming:", len(alone), "of them with another thought in the hour before leave-by:",
          sum(row["other"] > 0 for row in alone))
    silent = [row for row in awake if row["other"] == 0]
    print("awake, no thought but upcoming in the hour before leave-by:", len(silent), "of", len(awake),
          dict(collections.Counter(row["result"] for row in silent)))
    print(f"awake time in gaps of more than two hours: {sum(g for g in waits if g > 2 * HOUR) / sum(waits):.0%}")
    missed = [row for row in awake if row["result"] != "on time"]
    print("awake, late or absent:", len(missed), "of them asked by upcoming at least once:", sum(row["asked"] > 0 for row in missed))
    print("present at the start but asleep:", sum(row["asleep_at_start"] and row["result"] == "on time" for row in rows))
    in_time = sum(row["alarm_min_before_leaving"] >= 0 for row in slept)
    print("asleep an hour before, alarm set early enough for the walk:", in_time, "of", len(slept))
    print("accepted `sleep` acts:", len(beds), "of exactly 480 minutes:", sum(row["bedtime"] == 480 for row in beds))
    table("with a shift in the next 12 hours", [row for row in beds if row["shift_ahead"]], "start_shown", "alarm_after_start")
    for row in beds:
        row["length"] = "480" if row["bedtime"] == 480 else "another"
    table("the same, by length", [row for row in beds if row["shift_ahead"]], "length", "alarm_after_start")


main()
