"""The LM speakers of one session, derived mechanically (loop-share block, red-team N4, 2026-12-09).

Usage: lm_speakers.py WORLD_DIR SEATS_JSON PEOPLE_TSV
  SEATS_JSON  `mineworld decisions WORLD --decisions FILE --json` (format 3): a seat is an LM seat when its
              model's `assigned` is "lm".
  PEOPLE_TSV  extract.py's people.tsv (person id, display name, from `named`).
Each LM seat key is mapped to its display name by WORLD_DIR/people/<key>.yaml's `name:` line, and the name to
its person id by PEOPLE_TSV. Prints the ids comma-separated, for loop_share.py --lm-speakers. Refuses when a seat
cannot be mapped or a name is ambiguous.
"""
import json
import sys
from pathlib import Path


def main(world, seats_json, people_tsv):
    seats = json.loads(Path(seats_json).read_text(encoding="utf-8"))["seats"]
    lm = [s["seat"] for s in seats if (s.get("model") or {}).get("assigned") == "lm"]
    by_name = {}
    for line in Path(people_tsv).read_text(encoding="utf-8").splitlines():
        pid, _, name = line.partition("\t")
        if name in by_name:
            raise SystemExit(f"lm_speakers: the name {name!r} is held by two people")
        by_name[name] = pid
    ids = []
    for key in lm:
        person = Path(world) / "people" / f"{key}.yaml"
        names = [ln.split(":", 1)[1].strip() for ln in person.read_text(encoding="utf-8").splitlines()
                 if ln.startswith("name:")]
        if len(names) != 1 or names[0] not in by_name:
            raise SystemExit(f"lm_speakers: cannot map seat {key!r} to a person id")
        ids.append(by_name[names[0]])
    if not ids:
        raise SystemExit("lm_speakers: the decision list assigns no LM seat")
    print(",".join(sorted(ids, key=int)))


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
