"""Keep only units whose line the model wrote: the unit's controller is `lm` (drivers.py, MC-0), so lines a fallback
spoke on an LM seat (after the call cap or a failed consult) are left out, and a model's `end`-act farewell is kept.

Usage: model_lines.py UNITS_JSONL SESSION OUT_JSONL [--cassette CALLS_JSONL]
  UNITS_JSONL  code_prepare.py's units (unit = the spoke fact id, at, speaker by display name)
  SESSION      the session directory (seats.json, people.tsv, decision logs, all.jsonl[.gz], save/drivers.jsonl)
  --cassette   also print how many kept units the earlier rule would have kept: the text equals the `words` of a
               `say` answer in the cassette (EXPLORATORY; it misses `end`-act farewells, diagnosis-mixed-loops.md §5.2)
Prints: kept N of M (source journal|inferred)[; cassette rule K].
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from drivers import Drivers, people


def cassette_words(calls):
    said = set()
    with open(calls, encoding="utf-8") as handle:
        for line in handle:
            row = json.loads(line)
            try:
                answer = json.loads(row["completion"]["text"])
            except (KeyError, json.JSONDecodeError, TypeError):
                continue
            if isinstance(answer, dict) and answer.get("act") == "say" and answer.get("words"):
                said.add(" ".join(answer["words"].split()))
    return said


def main(argv):
    if len(argv) not in (3, 5) or (len(argv) == 5 and argv[3] != "--cassette"):
        raise SystemExit(__doc__)
    units, session, out_path = argv[:3]
    drivers = Drivers(session)
    pid = people(session)
    said = cassette_words(argv[4]) if len(argv) == 5 else None
    kept = total = by_cassette = 0
    with open(units, encoding="utf-8") as handle, open(out_path, "w", encoding="utf-8") as out:
        for line in handle:
            unit = json.loads(line)
            total += 1
            speaker = pid.get(unit["speaker"], unit["speaker"])
            if drivers.of(speaker, unit["at"], unit["unit"]) == "lm":
                kept += 1
                out.write(line)
            if said is not None and " ".join(unit["text"].split()) in said:
                by_cassette += 1
    tail = f"; cassette rule {by_cassette}" if said is not None else ""
    print(f"kept {kept} of {total} (source {drivers.source}){tail}")


if __name__ == "__main__":
    main(sys.argv[1:])
