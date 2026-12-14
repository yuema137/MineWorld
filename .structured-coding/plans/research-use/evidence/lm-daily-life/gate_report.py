"""LDL Gate 1 report (pr-lm-daily-life §9, r4): D-1 to D-5 from one session folder written by session.sh.

Usage: gate_report.py SESSION_DIR DAYS SCRIPTS_DIR

- D-1/D-2: extract.py then daylife.py (the pre-registered check, run from SCRIPTS_DIR, SHA-256 checked) over the LM
  people (each LM seat's own observer id, from its decision log);
- D-3: every LM fell-asleep began with an LM-choice (`acted`) sleep or sleep-until of that seat within one step;
  fallbacks by outcome; handbacks from the counters;
- D-4: US$ per LM seat-day from the cassette at US$0.20 / US$1.20 per 1M tokens;
- D-5: consults per LM person per world day, by trigger kind; consults while asleep by kind; asleep_dropped.
"""

import hashlib
import json
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

FROZEN = {
    "daylife.py": "365b0c2d6e52a18e5bfea75f4d10b7118307201886af1d82e64bd0ecd50b840c",
    "extract.py": "1f401272ed066700b976c5095393e62feb8f08a8720264d05aa0cc412ad43656",
}
IN, OUT = 0.20 / 1e6, 1.20 / 1e6
BEGIN, DAY = 25_200, 86_400


def lines(path):
    for line in path.read_text(encoding="utf-8").splitlines():
        if line:
            yield json.loads(line)


def main(session, days, scripts):
    for name, digest in FROZEN.items():
        actual = hashlib.sha256((scripts / name).read_bytes()).hexdigest()
        if actual != digest:
            raise SystemExit(f"{name}: SHA-256 {actual} is not the frozen {digest}")
    store = session / "cognition-state"
    logs = defaultdict(list)
    for current in sorted(store.glob("*.decisions.jsonl")):
        # Rotated parts first, oldest (highest suffix) first, then the current file.
        parts = sorted(store.glob(current.name + ".*"), key=lambda p: -int(p.suffix[1:]))
        for part in (*parts, current):
            logs[current.name.split(".")[0]].extend(lines(part))
    observer = {}
    for seat, log in logs.items():
        first = next((d for d in log if d.get("kind") == "decision"), None)
        if first is not None:
            observer[seat] = str(first["input"]["observation"]["observer"])
    ids = sorted(observer.values(), key=int)
    subprocess.run([sys.executable, "-I", str(scripts / "extract.py"), str(session / "all.jsonl"), str(session)],
                   check=True, capture_output=True)
    done = subprocess.run([sys.executable, "-I", str(scripts / "daylife.py"), "--days", str(days), "--lm-speakers",
                           ",".join(ids), "--rows", str(session / "daylife-rows.tsv"),
                           f"LDL={session / 'facts.tsv.gz'}"], check=True, capture_output=True, text=True)
    print("## D-1, D-2: daylife.py over the LM person-days")
    print(done.stdout.strip())
    print((session / "daylife-rows.tsv").read_text(encoding="utf-8").strip())

    facts = {}
    for fact in lines(session / "all.jsonl"):
        facts[fact["id"]] = fact
    acted_sleep = defaultdict(list)
    outcomes = Counter()
    per_day = defaultdict(Counter)
    asleep_kinds = Counter()
    for seat, log in logs.items():
        for d in log:
            if d.get("kind") != "decision":
                continue
            at = d["input"]["observation"]["at"]
            kind = d["input"]["trigger"]["kind"]
            outcomes[d["record"]["outcome"]] += 1
            per_day[(seat, (at - BEGIN) // DAY)][kind] += 1
            if d["input"]["situation"].get("asleep_since") is not None:
                asleep_kinds[kind] += 1
            request = d["record"].get("request") or {}
            if d["record"]["outcome"] == "acted" and request.get("action_type") in ("sleep", "sleep-until"):
                acted_sleep[observer[seat]].append(at)
    fell = [f for f in facts.values() if f["event_type"] == "fell-asleep"]
    lm_fell = [f for f in fell if str(f["payload"]["payload"]["person"]["entity"]) in acted_sleep or
               str(f["payload"]["payload"]["person"]["entity"]) in ids]
    unexplained = [(str(f["payload"]["payload"]["person"]["entity"]), f["at"]) for f in lm_fell
                   if not any(0 <= f["at"] - at <= 60 for at in acted_sleep[str(f["payload"]["payload"]["person"]["entity"])])]
    counters = {}
    for seat, log in logs.items():
        found = [d for d in log if d.get("kind") == "counters"]
        if found:
            counters[seat] = found[-1]
    print("\n## D-3: LM sleeps and fallbacks")
    print(f"LM fell-asleep facts: {len(lm_fell)}; begun by an LM-choice sleep: {len(lm_fell) - len(unexplained)}; "
          f"not: {unexplained}")
    print(f"consult outcomes: {dict(outcomes)}")
    print("handbacks: " + json.dumps({s: c.get("handbacks", 0) for s, c in counters.items()}))
    print("budget_refusals: " + json.dumps({s: c.get("budget_refusals", 0) for s, c in counters.items()}))
    print("asleep_dropped: " + json.dumps({s: c.get("asleep_dropped", 0) for s, c in counters.items()}))

    calls = tin = tout = 0
    for entry in lines(session / "calls.jsonl"):
        usage = (entry.get("completion") or {}).get("usage")
        if usage:
            calls += 1
            tin += usage["input_tokens"]
            tout += usage["output_tokens"]
    usd = tin * IN + tout * OUT
    seat_days = len(observer) * days
    print("\n## D-4: cost")
    print(f"calls {calls}, input {tin}, output {tout}, US${usd:.4f}; {seat_days} LM seat-days; "
          f"US${usd / seat_days:.4f} and {calls / seat_days:.1f} calls per LM seat-day (bound US$0.015)")

    print("\n## D-5: consults per LM person per world day, by trigger kind")
    for (seat, day), kinds in sorted(per_day.items()):
        print(f"{seat}\tday {day}\ttotal {sum(kinds.values())}\t" + json.dumps(dict(sorted(kinds.items()))))
    print(f"consults while asleep, by kind: {dict(asleep_kinds)}")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3]))
