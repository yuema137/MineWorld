"""How often a lonely, waking person's word would change if being among people eased it (`pr-fn2-company.md` D-FN2-1).

Usage: python3 among_people.py SESSION_DIR...

Reads decision logs; no model call. Who is present is known only at the person's decisions and is held until the next
one (at most 2 h), and a lonely person's level is taken as 1 000, so the figures are rough and probably low."""

import json
import sys
from pathlib import Path


def seats(session):
    found = {}
    for path in sorted((Path(session) / "cognition-state").glob("*.decisions.jsonl*")):
        with path.open(encoding="utf-8") as lines:
            for line in lines:
                row = json.loads(line)
                if row.get("kind") == "decision":
                    found.setdefault(row["seat"], []).append(row["input"]["situation"])
    for situations in found.values():
        situations.sort(key=lambda s: s["at"])
    return found.values()


def main(sessions):
    people = [s for session in sessions for s in seats(session)]
    days = 3 * len(people)
    for half_life in (10, 20, 40):
        for ease in (400, 500, 600):
            rises = falls = minutes = 0
            for situations in people:
                among, last = 0.0, None
                for now, after in zip(situations, situations[1:]):
                    word = next((f["word"] for f in now.get("feelings") or [] if f["need"] == "Company"), None)
                    target = 1000.0 if any(not p.get("asleep") for p in now["present"]) else 0.0
                    lonely = word == "lonely" and now.get("asleep_since") is None
                    for _ in range(min(after["at"] - now["at"], 7_200) // 60):
                        among = target + (among - target) * 2 ** (-1 / half_life)
                        felt = 1000 * (1 - ease / 1000 * among / 1000)
                        band = (felt >= 300) + (felt >= 600) if lonely else None
                        if band is not None and last is not None and band != last:
                            rises, falls = rises + (band > last), falls + (band < last)
                        last = band
                        minutes += lonely
            print(f"half-life {half_life} min, ease {ease}: lonely {minutes / 60 / days:.1f} h a person-day; comes back {rises / days:.2f}, eases {falls / days:.2f} times")


if __name__ == "__main__":
    main(sys.argv[1:])
