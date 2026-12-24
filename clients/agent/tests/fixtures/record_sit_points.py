"""Records the sit-point observations the view tests read (pr-s34d S34-d2 C1, AC-d-10; how and when: `SOURCE.md`).

Run by hand, never by a test: `uv run --locked python clients/agent/tests/fixtures/record_sit_points.py` from the
repository root, with the binary built (`cargo build -p mineworld-cli`, or `MINEWORLD_BIN`). It starts the real
`mineworld server worlds/social-cafe` (no `--town`: only the two player seats act, so the scene is the one written
here), joins the visitor and the wanderer through the SDK exactly as a client does, and writes each
observation as the server sent it:

- `social-cafe-seated.json`: the wanderer's, after walking to the café's first sit point by its disclosed `at` and
  sitting on it: its own `posture-state` and the `stand` offer;
- `social-cafe-sit-points.json`: the visitor's, in the same café at the same moment: the place's `sit-points`, the
  wanderer's `posture-state`, and one `sit` offer per sit point with the server's verdict on each;
- `renamed-sit-points.json`: the visitor's first observation on the renamed-sit-points variant of Social Café
  (`tests/sit_points_variant.py`), whose sit points carry other keys and groups.
"""

from __future__ import annotations

import asyncio
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from mineworld_sdk import Answered, ResumingSeat, Seen, offers
from mineworld_sdk.wire.contract import Accepted, Observation
from mineworld_sdk.wire.ids import ActionTypeId, JsonValue

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from fixtures.record import INVITE, REPOSITORY, binary, seat, write
from sit_points_variant import renamed_sit_points

LISTENING = re.compile(r"listening on (?P<http>http://\S+) \((?P<url>ws://[^)\s]+)\)")
STEPS = 200
"""The most observations one walk to a sit point may take before the recording fails by name."""


def sit_points(observation: Observation) -> list[dict[str, JsonValue]]:
    """The observer's place's `sit-points`, raw."""
    here = observation.self_location
    for entity in observation.entities:
        if here is None or entity.id != here.place.entity:
            continue
        for component in entity.components:
            if component.component_type == "sit-points" and isinstance(component.payload, list):
                return [point for point in component.payload if isinstance(point, dict)]
    raise LookupError("the observer's place discloses no sit-points")


def sit_available(observation: Observation, key: JsonValue) -> bool:
    return any(
        a.action_type == "sit" and a.available and a.payload == {"point": key}
        for a in observation.affordances
    )


async def accepted(who: ResumingSeat, seen: Seen, action: str, payload: JsonValue) -> None:
    request = offers.request(
        seen.frame.observation, ActionTypeId(action), target=None, payload=payload
    )
    answer = await who.submit(request)
    assert isinstance(answer, Answered) and isinstance(answer.result, Accepted), answer


async def scene(url: str) -> None:
    wanderer = await seat(url, "wanderer")
    seen = await wanderer.changed()
    first = sit_points(seen.frame.observation)[0]
    here = seen.frame.observation.self_location
    assert here is not None
    at = first["at"]
    assert isinstance(at, dict)
    target: JsonValue = {"place": here.place.model_dump(mode="json"), "local": {**at, "z": 0}}
    await accepted(wanderer, seen, "walk-to", {"to": {"place": target}})
    for _ in range(STEPS):
        seen = await asyncio.wait_for(wanderer.changed(seen), 30)
        if sit_available(seen.frame.observation, first["key"]):
            break
        # The world walks it (`ARC-391`): nothing to send, only the next observation to wait for.
    else:
        raise RuntimeError(f"the wanderer did not reach {first['key']!r} in {STEPS} steps")
    await accepted(wanderer, seen, "sit", {"point": first["key"]})
    seen = await asyncio.wait_for(wanderer.changed(seen), 30)
    write("social-cafe-seated.json", seen.frame.observation)
    visitor = await seat(url, "visitor")
    looked = await visitor.changed()
    write("social-cafe-sit-points.json", looked.frame.observation)
    await visitor.leave()
    await wanderer.leave()


async def first_look(url: str) -> None:
    visitor = await seat(url, "visitor")
    seen = await visitor.changed()
    write("renamed-sit-points.json", seen.frame.observation)
    await visitor.leave()


def start(world: Path) -> tuple[subprocess.Popen[str], str]:
    """`mineworld server <world> --listen 127.0.0.1:0`, with no town: only the recorded player seats act."""
    environment = dict(os.environ)
    environment["MINEWORLD_INVITE"] = INVITE
    process = subprocess.Popen(
        [str(binary()), "server", str(world), "--listen", "127.0.0.1:0"],
        cwd=REPOSITORY,
        env=environment,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
    )
    assert process.stdout is not None
    for line in process.stdout:
        if match := LISTENING.search(line):
            return process, match.group("url")
    raise RuntimeError("the server ended before it listened")


def main() -> None:
    process, url = start(REPOSITORY / "worlds" / "social-cafe")
    try:
        asyncio.run(scene(url), loop_factory=asyncio.SelectorEventLoop)
    finally:
        process.kill()
        process.wait()
    with tempfile.TemporaryDirectory() as scratch:
        world = renamed_sit_points(
            REPOSITORY / "worlds" / "social-cafe", Path(scratch) / "social-cafe"
        )
        process, url = start(world)
        try:
            asyncio.run(first_look(url), loop_factory=asyncio.SelectorEventLoop)
        finally:
            process.kill()
            process.wait()


if __name__ == "__main__":
    main()
