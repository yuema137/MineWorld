"""Who drove each act of a session: the `controller` column of the evidence scripts (MC-0, `mt-conversation.md` §8.2,
`pr-mc0-fallback-tagging.md` §2 item 3).

A session directory is what `session.sh` leaves: `seats.json`, `people.tsv`, `all.jsonl[.gz]`, the cognition store
with `<seat>.decisions.jsonl` and its rotated `<seat>.decisions.jsonl.1`, and `save/` (with `drivers.jsonl`, the host
journal, for runs made after MC-0).

controller of an act by person P at world second T (fact F):
  P's seat not hosted       the seat's model id from seats.json (`rule`, `drive`, `legacy`, ...); `other` when the
                            un-hosted seats do not share one model (a session map is then needed, and none is guessed)
  P's seat hosted (an LM)   `fallback:<cause>` or `lm`, from
    journal   (exact)       F's request id (`caused_by.action` in all.jsonl) is a `fallback` row of save/drivers.jsonl;
                            without F, a row of P's seat at T
    inferred  (no journal)  P's decision record whose consult instant (`input.situation.at`) is T hands back
                            (`fell_back`, `budget`, `disconnected`); its cause's class. Limit: a request the cognition
                            process itself made at a handed-back instant (a walk stride) is labelled fallback too
Decision logs are always read with every rotated file (`*.decisions.jsonl*`; diagnosis-mixed-loops.md §5.1).

Usage as a library: `Drivers(SESSION).of(person, at, fact)`; `Drivers(SESSION).source` is `journal` or `inferred`.
Usage as a script:  drivers.py SESSION      prints the hosted seats, the source, and the acts per controller.
"""
import gzip
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROTATED = re.compile(r"\.decisions\.jsonl(\.\d+)?$")
HANDBACK = {"fell_back", "budget", "disconnected"}
CLASS = {
    "budget": "budget", "content": "content", "semantic": "content", "cap": "content",
    "disconnected": "disconnected", "transport": "disconnected", "frame": "disconnected",
    "deadline": "stale", "stale-streak": "stale",
}
"""A consult cause's fallback class: mirrors `FALLBACK_CLASS` in `cognition/lm-controller/.../controller/lockstep.py`."""


def fallback_class(record):
    cause = record.get("cause")
    if cause is not None:
        return CLASS[cause]
    return record["outcome"]


def decision_logs(session):
    """Every decision log of the session: `<seat>.decisions.jsonl` and its rotated `<seat>.decisions.jsonl.<n>`."""
    return sorted(p for p in Path(session).rglob("*.decisions.jsonl*") if ROTATED.search(p.name))


def decisions(session):
    """The decision records of the session, one per (seat, world_instance, consult)."""
    seen = {}
    for path in decision_logs(session):
        with open(path, encoding="utf-8") as handle:
            for line in handle:
                row = json.loads(line)
                if row.get("kind") != "decision":
                    continue
                seen[(row["seat"], row.get("world_instance"), row["consult"])] = row
    return list(seen.values())


def consult_at(row):
    return ((row.get("input") or {}).get("situation") or {}).get("at")


def controller_of_record(row):
    """`fallback:<class>` for a consult that handed back, else `lm`."""
    record = row["record"]
    return f"fallback:{fallback_class(record)}" if record["outcome"] in HANDBACK else "lm"


def people(session):
    """Display name -> person id, from people.tsv."""
    out = {}
    path = Path(session) / "people.tsv"
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            pid, _, name = line.partition("\t")
            out[name] = pid
    return out


class Drivers:
    def __init__(self, session):
        self.session = Path(session)
        seats = json.loads((self.session / "seats.json").read_text(encoding="utf-8"))["seats"]
        self.hosted_seats = {s["seat"] for s in seats if (s.get("model") or {}).get("assigned")}
        others = {(s.get("model") or {}).get("id") for s in seats if s["seat"] not in self.hosted_seats}
        self.other = others.pop() if len(others) == 1 else "other"
        self.records = decisions(self.session)
        journal = self.session / "save" / "drivers.jsonl"
        self.source = "journal" if journal.exists() else "inferred"
        self.person_of_seat = {}
        self.fallback_rows = {}
        self.fallback_at = {}
        self._actions = None
        if self.source == "journal":
            for line in journal.read_text(encoding="utf-8").splitlines():
                row = json.loads(line)
                if row["kind"] == "opened":
                    for seat in row["seats"]:
                        self.person_of_seat[seat["seat"]] = str(seat["entity"])
                elif row["kind"] == "fallback":
                    tag = f"fallback:{row['cause']}"
                    self.fallback_rows[str(row["action"])] = tag
                    self.fallback_at[(str(row["entity"]), int(row["at"]))] = tag
        names = people(self.session)
        for row in self.records:
            me = ((row.get("input") or {}).get("situation") or {}).get("me")
            if row["seat"] not in self.person_of_seat and me in names:
                self.person_of_seat[row["seat"]] = names[me]
        self.lm_people = {self.person_of_seat[s] for s in self.hosted_seats if s in self.person_of_seat}
        self.inferred_at = {}
        for row in self.records:
            person = self.person_of_seat.get(row["seat"])
            at = consult_at(row)
            if person is not None and at is not None and row["record"]["outcome"] in HANDBACK:
                self.inferred_at[(person, int(at))] = controller_of_record(row)

    def actions(self):
        """Fact id -> request id (`caused_by.action`), read once from all.jsonl[.gz]."""
        if self._actions is None:
            self._actions = {}
            for name in ("all.jsonl.gz", "all.jsonl"):
                path = self.session / name
                if path.exists():
                    opener = gzip.open if name.endswith(".gz") else open
                    with opener(path, "rt", encoding="utf-8") as handle:
                        for line in handle:
                            if '"caused_by":{"action"' not in line:
                                continue
                            fact = json.loads(line)
                            self._actions[int(fact["id"])] = str(fact["caused_by"]["action"])
                    break
        return self._actions

    def of(self, person, at, fact=None):
        """The controller of the act by `person` at world second `at` (fact id `fact`, when known)."""
        person = str(person)
        if person not in self.lm_people:
            return self.other
        if self.source == "journal":
            if fact is not None:
                action = self.actions().get(int(fact))
                if action is not None:
                    return self.fallback_rows.get(action, "lm")
            return self.fallback_at.get((person, int(at)), "lm")
        return self.inferred_at.get((person, int(at)), "lm")


def main(argv):
    if len(argv) != 1:
        raise SystemExit(__doc__)
    drivers = Drivers(argv[0])
    print(f"source\t{drivers.source}")
    print(f"hosted\t{','.join(sorted(drivers.person_of_seat[s] for s in drivers.hosted_seats if s in drivers.person_of_seat))}")
    print(f"other\t{drivers.other}")
    counts = Counter(controller_of_record(row) for row in drivers.records)
    for controller, n in sorted(counts.items()):
        print(f"consults\t{controller}\t{n}")


if __name__ == "__main__":
    main(sys.argv[1:])
