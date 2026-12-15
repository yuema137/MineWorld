"""Who drove each act of a session: the `controller` column of the evidence scripts (MC-0, `mt-conversation.md` §8.2,
`pr-mc0-fallback-tagging.md` §2 item 3).

A session directory is what `session.sh` leaves: `seats.json`, `people.tsv`, `all.jsonl[.gz]`, the cognition store
with `<seat>.decisions.jsonl` and its rotated `<seat>.decisions.jsonl.1`, and `save/` (with `drivers.jsonl`, the host
journal, for runs made after MC-0).

controller of an act by person P at world second T (fact F):
  P's seat not hosted       the seat's model id from seats.json (`rule`, `drive`, `legacy`, ...); `other` when the
                            un-hosted seats do not share one model (a session map is then needed, and none is guessed)
  P's seat hosted (an LM)   from
    journal   (exact)       F's request id (`caused_by.action` in all.jsonl): `fallback:<cause>` when it is a `fallback`
                            row; `unhosted:<model>` when the invocation that made it hosted no seat of P's (an `opened`
                            row without P: the run went on without `--cognition`); else `lm`. Without a request id, a
                            row of P's seat at T, else `lm`. Both `lm` paths are counted (`lm_by_absence`,
                            `no_request_id`) so a hole in the journal shows (red team C2 on #855)
    inferred  (no journal)  P's decision record whose consult instant (`input.situation.at`) is T hands back
                            (`fell_back`, `budget`, `disconnected`): `fallback:<class>`. Before the seat's covered
                            interval (its logs lost their oldest records to rotation: the lowest consult number kept is
                            above 1, so instants before its record are unknown) `unknown (log rotated)`, counted. Else
                            `lm`. Limit: a request the cognition process itself made at a handed-back instant (a walk
                            stride) is labelled fallback too
Decision logs are always read with every rotated file (`*.decisions.jsonl*`; diagnosis-mixed-loops.md §5.1).

Walk steps: until RP-a (#845) makes a walk one Process started by its `go`, the `walk-step`s the cognition process
submits after a fallback's `go` are its own requests, so they are `lm` (red team N5 on #855).

Usage as a library: `Drivers(SESSION).of(person, at, fact)`; `.source` is `journal` or `inferred`; `.summary()` the
counts every script prints beside its table.
Usage as a script:  drivers.py SESSION      prints the hosted seats, the source, and the consults per controller.
"""
import bisect
import gzip
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROTATED = re.compile(r"\.decisions\.jsonl(\.\d+)?$")
HANDBACK = {"fell_back", "budget", "disconnected"}
UNKNOWN = "unknown (log rotated)"
CLASS = {
    "budget": "budget", "content": "content", "semantic": "content", "cap": "content",
    "disconnected": "disconnected", "transport": "disconnected", "frame": "disconnected",
    "deadline": "stale", "stale-streak": "stale",
}
"""A consult cause's fallback class: mirrors `FALLBACK_CLASS` in `cognition/lm-controller/.../controller/lockstep.py`
(test_drivers.py checks they are equal)."""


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
        self.model_of_seat = {s["seat"]: (s.get("model") or {}).get("id") for s in seats}
        others = {self.model_of_seat[s["seat"]] for s in seats if s["seat"] not in self.hosted_seats}
        self.other = others.pop() if len(others) == 1 else "other"
        self.records = decisions(self.session)
        journal = self.session / "save" / "drivers.jsonl"
        self.source = "journal" if journal.exists() else "inferred"
        self.counts = Counter()
        self.person_of_seat = {}
        self.fallback_rows = {}
        self.fallback_at = {}
        self.invocations = []
        self._actions = None
        if self.source == "journal":
            self._read_journal(journal)
        names = people(self.session)
        for row in self.records:
            me = ((row.get("input") or {}).get("situation") or {}).get("me")
            if row["seat"] not in self.person_of_seat and me in names:
                self.person_of_seat[row["seat"]] = names[me]
        self.seat_of_person = {p: s for s, p in self.person_of_seat.items()}
        self.lm_people = {self.person_of_seat[s] for s in self.hosted_seats if s in self.person_of_seat}
        self.inferred_at = {}
        lowest = {}
        for row in self.records:
            person = self.person_of_seat.get(row["seat"])
            at = consult_at(row)
            if person is None or at is None:
                continue
            if row["record"]["outcome"] in HANDBACK:
                self.inferred_at[(person, int(at))] = controller_of_record(row)
            if person not in lowest or row["consult"] < lowest[person][0]:
                lowest[person] = (row["consult"], int(at))
        # A seat whose lowest consult number kept is above 1 lost its oldest records: covered from that record on.
        self.covered_from = {p: at for p, (consult, at) in lowest.items() if consult > 1}

    def _read_journal(self, journal):
        opened = []
        for line in journal.read_text(encoding="utf-8").splitlines():
            row = json.loads(line)
            if row["kind"] == "opened":
                entities = set()
                for seat in row["seats"]:
                    self.person_of_seat[seat["seat"]] = str(seat["entity"])
                    entities.add(str(seat["entity"]))
                opened.append((int(row["next_action"]), entities))
            elif row["kind"] == "fallback":
                tag = f"fallback:{row['cause']}"
                self.fallback_rows[int(row["action"])] = tag
                self.fallback_at[(str(row["entity"]), int(row["at"]))] = tag
        opened.sort(key=lambda item: item[0])
        self.invocations = opened

    def _hosting(self, action):
        """The entities the invocation that allocated request `action` hosted, or None before any `opened` row."""
        starts = [start for start, _ in self.invocations]
        i = bisect.bisect_right(starts, action) - 1
        return self.invocations[i][1] if i >= 0 else None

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
                            self._actions[int(fact["id"])] = int(fact["caused_by"]["action"])
                    break
        return self._actions

    def of(self, person, at, fact=None):
        """The controller of the act by `person` at world second `at` (fact id `fact`, when known)."""
        person = str(person)
        if person not in self.lm_people:
            return self.other
        if self.source == "journal":
            return self._journaled(person, int(at), fact)
        if person in self.covered_from and int(at) < self.covered_from[person]:
            self.counts["unknown_rotated"] += 1
            return UNKNOWN
        return self.inferred_at.get((person, int(at)), "lm")

    def _journaled(self, person, at, fact):
        action = self.actions().get(int(fact)) if fact is not None else None
        if action is None:
            tag = self.fallback_at.get((person, at))
            if tag is None:
                self.counts["no_request_id"] += 1
            return tag or "lm"
        if action in self.fallback_rows:
            return self.fallback_rows[action]
        hosting = self._hosting(action)
        if hosting is not None and person not in hosting:
            self.counts["unhosted"] += 1
            return f"unhosted:{self.model_of_seat.get(self.seat_of_person.get(person), 'other')}"
        self.counts["lm_by_absence"] += 1
        return "lm"

    def summary(self):
        """The source and the counts of labels that rest on an absence, for the line beside every table."""
        keys = ("lm_by_absence", "no_request_id", "unhosted") if self.source == "journal" else ("unknown_rotated",)
        return f"source={self.source}; " + "; ".join(f"{k}={self.counts[k]}" for k in keys)


def main(argv):
    if len(argv) != 1:
        raise SystemExit(__doc__)
    drivers = Drivers(argv[0])
    print(f"source\t{drivers.source}")
    print(f"hosted\t{','.join(sorted(drivers.person_of_seat[s] for s in drivers.hosted_seats if s in drivers.person_of_seat))}")
    print(f"other\t{drivers.other}")
    print(f"covered_from\t{','.join(f'{p}:{at}' for p, at in sorted(drivers.covered_from.items())) or 'all'}")
    counts = Counter(controller_of_record(row) for row in drivers.records)
    for controller, n in sorted(counts.items()):
        print(f"consults\t{controller}\t{n}")


if __name__ == "__main__":
    main(sys.argv[1:])
