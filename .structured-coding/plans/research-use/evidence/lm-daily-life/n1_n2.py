"""Red team #850 N1 and N2, from a Gate session folder (no re-run).

Usage: n1_n2.py SESSION_DIR

N1: the LM seats' `spoken_to` consults split by the speaker's controller (LM seat or rule), from the decision logs and
    the session's seats.json.
N2: every LM person's `woke` fact by `reason` (sleep's own: alarm, acted, talk, ...); for `acted`, the consult of that
    seat at that instant (its trigger kind and the act it submitted), so a wake caused by answering a line is told
    from the LM's own choice to get up.
"""

import json
import sys
from collections import Counter, defaultdict
from pathlib import Path


def lines(path):
    for line in path.read_text(encoding="utf-8").splitlines():
        if line:
            yield json.loads(line)


def logs_of(store):
    logs = defaultdict(list)
    for current in sorted(store.glob("*.decisions.jsonl")):
        parts = sorted(store.glob(current.name + ".*"), key=lambda p: -int(p.suffix[1:]))
        for part in (*parts, current):
            logs[current.name.split(".")[0]].extend(d for d in lines(part) if d.get("kind") == "decision")
    return logs


def main(session):
    logs = logs_of(session / "cognition-state")
    observer = {seat: str(log[0]["input"]["observation"]["observer"]) for seat, log in logs.items() if log}
    lm_people = set(observer.values())
    print(f"LM people: {sorted(lm_people, key=int)}")

    print("\n## N1: LM spoken_to consults by the speaker's controller")
    split = defaultdict(Counter)
    for seat, log in logs.items():
        for d in log:
            trigger = d["input"]["trigger"]
            if trigger["kind"] != "spoken_to":
                continue
            speaker = str(trigger.get("speaker"))
            split[seat]["lm" if speaker in lm_people else "rule"] += 1
            split[seat]["refused (budget)" if d["record"]["outcome"] == "budget" else "consulted"] += 1
    total = Counter()
    for seat, counts in sorted(split.items()):
        total.update(counts)
        print(f"{seat}\t" + json.dumps(dict(sorted(counts.items()))))
    print(f"all\t{json.dumps(dict(sorted(total.items())))}")
    if total["lm"] + total["rule"]:
        print(f"share from rule speakers: {total['rule'] / (total['lm'] + total['rule']):.2f}")

    print("\n## N2: LM woke facts by reason")
    facts = {}
    for fact in lines(session / "all.jsonl"):
        facts[fact["id"]] = fact
    by_at = defaultdict(list)
    seat_of = {person: seat for seat, person in observer.items()}
    for seat, log in logs.items():
        for d in log:
            by_at[(seat, d["input"]["observation"]["at"])].append(d)
    reasons = Counter()
    acted = Counter()
    slept = defaultdict(list)
    for fact in sorted(facts.values(), key=lambda f: f["at"]):
        if fact["event_type"] != "woke":
            continue
        body = fact["payload"]["payload"]
        person = str(body["person"]["entity"])
        if person not in lm_people:
            continue
        reason = body.get("reason", "?")
        reasons[reason] += 1
        slept[reason].append(body.get("slept", 0) / 3600)
        if reason == "acted":
            seat = seat_of[person]
            near = [d for at in range(fact["at"] - 30, fact["at"] + 1) for d in by_at.get((seat, at), [])]
            if near:
                d = near[-1]
                request = d["record"].get("request") or {}
                acted[f"{d['input']['trigger']['kind']} -> {request.get('action_type', '-')}"] += 1
            else:
                acted["no consult in the step (fallback rule at a handback)"] += 1
    for reason, count in reasons.most_common():
        hours = slept[reason]
        print(f"{reason}\t{count}\tmean slept {sum(hours) / len(hours):.2f} h")
    print("acted wakes by the consult that woke them (trigger -> act):")
    for key, count in acted.most_common():
        print(f"  {key}\t{count}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))
