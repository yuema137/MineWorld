"""The free check on stored pages (`pr-what-i-have-and-who-sleeps.md` §3): every page that a model person read in a stored
run is written again with the sentences that the packs now say of the person's own state (`ARC-421`).

```text
pages.py asked  RUN              prints "seat seconds", ascending by seconds: whose world to restore, and when
pages.py check  RUN  WORLDS      WORLDS holds one line of JSON for each of them, with the observation that a build
                                 with this change gives there: { "person", "wanted", "at", "observation" }
```

RUN holds `cognition-state/*.decisions.jsonl`. The sentences come from the world, restored from the run's save, never from a
copy of a pack's rule here. A page whose world was not restored, or was restored at another instant or with other things
than its stored observation shows, is counted as not checked. No model is called.
"""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
from collections.abc import Iterator
from pathlib import Path
from typing import Any

from mineworld_cognition.controller.log import DecisionRecord, read_decisions
from mineworld_cognition.controller.prompt import build_request
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.memory.home import MemoryHome
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import StoreIdentity
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityKey

BYTES_PER_TOKEN = 3.6
"""A rough figure for English prose; the growth is stated in bytes too."""
OLD_LINE = "Food I have started: "
WAKES = "Talking to somebody asleep wakes them."
"""Told in the stored run's world wherever a sleeper can be talked to."""
CARRIED = ("holdings", "opened-units", "wallet")
"""What the new sentences are about: the restored world must agree with the stored observation in these."""


def decisions(run: Path) -> Iterator[DecisionRecord]:
    for log in sorted((run / "cognition-state").glob("*.decisions.jsonl")):
        yield from read_decisions(log)


def page(decision: DecisionRecord, situation: Situation) -> str:
    given = decision.input.model_copy(update={"situation": situation})
    seat = EntityKey(decision.seat)
    request = build_request(
        seat,
        given.persona,
        given.shown(seat),
        given.memory,
        given.trigger,
        (),
        attributes=given.attributes,
        open_choice=given.open_choice,
    )
    return "\n".join(message.text for message in request.messages)


def mine(observation: Observation) -> dict[str, Any]:
    me = next(each for each in observation.entities if each.id == observation.observer)
    return {
        record.component_type: record.payload
        for record in me.components
        if record.component_type in CARRIED
    }


def check(run: Path, worlds: Path) -> int:
    restored: dict[tuple[str, int], dict[str, Any]] = {}
    with worlds.open(encoding="utf-8") as lines:
        for line in lines:
            row = json.loads(line)
            restored[row["person"], int(row["wanted"])] = row
    counts: Counter[str] = Counter()
    grown: list[int] = []
    problems: list[str] = []
    examples: list[tuple[str, ...]] = []
    for decision in decisions(run):
        counts["pages"] += 1
        stored = decision.input.situation
        row = restored.get((decision.seat, stored.at))
        if row is None or row["at"] != stored.at:
            counts["not checked: no world at that instant"] += 1
            continue
        observation = Observation.model_validate(row["observation"])
        if mine(observation) != mine(decision.input.observation):
            counts["not checked: I carry other things in the restored world"] += 1
            continue
        counts["checked"] += 1
        told = Situation.of(observation, fresh_names()).own_state
        old = page(decision, stored.model_copy(update={"own_state": ()})).splitlines()
        new = page(decision, stored.model_copy(update={"own_state": told})).splitlines()
        started = [
            f"{food.name} ({food.left} of {food.of} portions left)"
            for food in stored.opened
        ]
        gone = len((OLD_LINE + "; ".join(started)).encode()) + 1 if started else 0
        where = f"{decision.seat} {stored.at}"
        rest = list(new)
        for sentence in told:
            counts["line: " + " ".join(sentence.split()[:2]) + " …"] += 1
            if sentence in rest:
                rest.remove(sentence)
            else:
                problems.append(f"{where}: missing {sentence!r}")
            if re.search(
                r"\{\d+\}|an item|an amount", sentence
            ) or not sentence.endswith("."):
                problems.append(f"{where}: {sentence!r}")
        sleepers = [
            person
            for person in stored.present
            if person.asleep and person.label in stored.talk_to
        ]
        counts["with a sleeper I can talk to"] += bool(sleepers)
        if told.count(WAKES) != (1 if sleepers else 0):
            problems.append(f"{where}: {len(sleepers)} sleepers, and {told!r}")
        marks = sum(len(each.listed) - len(each.label) for each in sleepers)
        if rest != old:
            problems.append(f"{where}: another line differs")
        lines = sum(len(sentence.encode()) + 1 for sentence in told)
        grown.append(lines + marks - gone)
        if counts["checked"] % 150 == 1:
            examples.append(told)
    for what, count in counts.most_common():
        print(f"{count:6}  {what}")
    if grown:
        mean, most = sum(grown) / len(grown), max(grown)
        print(f"grown by {mean:.0f} bytes on average, at most {most}", end="")
        print(
            f" (about {mean / BYTES_PER_TOKEN:.0f} and {most / BYTES_PER_TOKEN:.0f} tokens)"
        )
    print(*(" | ".join(example) for example in examples), sep="\n")
    print(f"{len(problems)} problems", *problems[:20], sep="\n")
    return 1 if problems else 0


def fresh_names() -> NameBook:
    """Names learned from the restored observation alone."""
    who = StoreIdentity.model_validate(
        {"world_instance": "0" * 32, "seat": "reader", "self_entity": "1"}
    )
    return NameBook.load(MemoryHome.open(":memory:", who.world_instance).seat(who))


def main() -> int:
    match sys.argv[1:]:
        case ["asked", run]:
            asked = {
                (each.input.situation.at, each.seat) for each in decisions(Path(run))
            }
            for at, seat in sorted(asked):
                print(seat, at)
            return 0
        case ["check", run, worlds]:
            return check(Path(run), Path(worlds))
        case _:
            print(__doc__)
            return 2


if __name__ == "__main__":
    raise SystemExit(main())
