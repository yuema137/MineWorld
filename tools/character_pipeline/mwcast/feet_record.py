"""What the foot course is known to fail today, held as a number that may only fall (#1002, #1162).

The flat walking clip on kerbs and stairs leaves faults that need their own repair, so `cast.py feet` cannot
ask for none. `feet_record.json` writes down, per scene and body, how many there are. The course is
deterministic, so the numbers are compared exactly:

- more than is written down **FAILs**: something got worse, and the body and the number are named;
- fewer **FAILs** too, and says to run `--write-record`, so a repair is kept and cannot be lost again;
- a person in the file whom a whole run did not draw **FAILs** (`--write-record` takes them out);
- `--write-record` lowers a number and enters a body or a scene that is not in the file. It never raises
  one: that is a hand edit of the file, with its reason, in a reviewed change.

The nightly runs with `--record-only` until the course becomes a gate (Q-S36-P4-3): there nothing fails, and
`--note` puts whoever got worse into the night's text.

A body, seed or scene that is not in the file, and a run without the grounding, is held to no fault at all.

Standard library only.
"""

from __future__ import annotations

import json
from collections.abc import Mapping
from pathlib import Path
from typing import cast

from mwcast.feet import FeetError, Verdict

PATH = Path(__file__).resolve().parents[1] / "feet_record.json"
FORMAT = 1
ABOUT = (
    "The foot course's known faults per scene and body (cast.py feet, mwcast/feet_record.py; #1002, #1162, "
    "#1164). A number may only fall: cast.py feet --run OUT --write-record."
)

Counts = dict[str, int]
Record = dict[str, dict[str, Counts]]


def measured(verdict: Verdict) -> dict[str, Counts]:
    """Per body: planted feet out of bounds, and walked frames with neither foot down or with the hips jolted.

    The frames with no foot within bounds are printed (`Verdict.split`) and not held: there are over a
    thousand, and they fall when hops rise.
    """
    counts = {body: {"failing": 0, "hopping": 0, "jolting": 0} for body in verdict.bodies}
    for failure in verdict.failures:
        counts[failure.body]["failing"] += 1
    for hop in verdict.hops:
        counts[hop.body]["hopping"] += hop.frames
    for jolt in verdict.jolts:
        counts[jolt.body]["jolting"] += 1
    return counts


def key(report: Mapping[str, object]) -> str | None:
    """The record a report is held to: its scene and seed. None: a run with the grounding off."""
    if report.get("ik") is not True:
        return None
    return f"{report.get('scene')}, seed {report.get('seed')}"


def load() -> Record:
    if not PATH.exists():
        return {}
    document = json.loads(PATH.read_text(encoding="utf-8"))
    if document.get("format") != FORMAT:
        raise FeetError(f"{PATH.name}: format {document.get('format')!r}, expected {FORMAT}")
    return cast(Record, document["scenes"])


def compare(
    counts: Mapping[str, Counts], recorded: Mapping[str, Counts], whole: bool = False
) -> tuple[list[str], list[str]]:
    """What is worse than recorded, and what is better. `whole`: everybody should be in `counts`."""
    worse = [f"{body}: recorded, but not in this run" for body in recorded if whole and body not in counts]
    better: list[str] = []
    for body, now in counts.items():
        for name, count in now.items():
            was = recorded.get(body, {}).get(name, 0)
            line = f"{body}: {count} {name} frames, {was} are recorded"
            if count > was:
                worse.append(line)
            elif count < was:
                better.append(line)
    return worse, better


def write(scene: str, counts: Mapping[str, Counts], whole: bool = False) -> None:
    """Lower the scene's numbers to `counts` and enter what is new. Raises rather than raise a number."""
    record = load()
    bodies = record.setdefault(scene, {})
    known = {body: now for body, now in counts.items() if body in bodies}
    worse, _ = compare(known, bodies)
    if worse:
        raise FeetError("the record is not raised:\n" + "\n".join(worse))
    bodies.update(counts)
    if whole:
        for gone in set(bodies) - set(counts):
            del bodies[gone]
    document = {
        "format": FORMAT,
        "about": ABOUT,
        "scenes": {s: dict(sorted(b.items())) for s, b in record.items()},
    }
    PATH.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
