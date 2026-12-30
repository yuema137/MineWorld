"""A changed feeling told with the word before, through a whole seat (`[controller] feeling_change`, `ARC-401`;
`pr-fn-felt-needs.md` D-FN-5, T-10). `test_needs_triggers.py` owns the line itself.

```text
reaches   both kinds of run, the lockstep one and the hosted one, put the setting into the prompt
off       the line is the one from before the setting existed
before    is the word of the previous observation, not the word I was last told
```
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any

import pytest
from mineworld_sdk.wire.contract import Observation
from scripted_seat import OBSERVER, PLACE, FakeClock, Link, ScriptedServer, spoke, until
from support import completion, run
from test_lockstep_seat import NOTHING, hello, serve, step
from test_speaking_hold import (
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest

ROSE, FELL, PLAIN = (
    "I notice how I feel: Thirst: dry (before: fine).",
    "I notice how I feel: Thirst: dry (before: parched).",
    "I notice how I feel: Thirst: dry.",
)


class _Model:
    def __init__(self) -> None:
        self.told: list[str] = []

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self.told.append(request.messages[1].text.rsplit("WHAT JUST HAPPENED\n", 1)[1])
        return completion(NOTHING)

    async def aclose(self) -> None:
        return None


def _feels(frame: dict[str, Any], word: str) -> dict[str, Any]:
    """`frame`, in which I feel `word` of a state no pack of this repository has."""
    text = {"en": {"state": "Thirst", "word": word}}
    felt = [{"state": "thirst", "word": word, "band": 1, "bands": 3, "texts": text}]
    here = {"entity": PLACE, "entity_type": "place"}
    record = {"entity": OBSERVER, "component_type": "body", "schema_version": 1}
    frame["observation"]["entities"] = [
        {
            "id": OBSERVER,
            "entity_type": "person",
            "location": {"place": here, "local": None, "facing": None},
            "tags": [],
            "components": [record | {"payload": {"felt": felt}}],
        }
    ]
    Observation.model_validate(frame["observation"])
    return frame


def _lockstep(tmp_path: Path, *steps: dict[str, Any], on: bool) -> list[str]:
    model = _Model()
    controller: dict[str, object] = {"think_every_minutes": 0}
    if on:
        controller["feeling_change"] = True
    first = hello() | {"since": {"alice": None}}
    status, _ = serve(tmp_path, [first, *steps, {"t": "bye"}], model, controller=controller)
    assert status == 0
    return model.told


@pytest.mark.parametrize(
    ("before", "on", "line"),
    [("fine", True, ROSE), ("parched", True, FELL), ("fine", False, PLAIN)],
)
def test_a_lockstep_seat_is_told_the_word_before(
    tmp_path: Path, before: str, on: bool, line: str
) -> None:
    assert _lockstep(tmp_path, _feels(step(30), before), _feels(step(60), "dry"), on=on) == [line]


async def _hosted(tmp_path: Path, model: _Model, *words: str) -> list[str]:
    head = {"t": "observation", "revision": 1, "acted_through": None}
    frames = [
        json.dumps(head | {"seq": n, "observation": _feels(step(30 * n), word)["observation"]})
        for n, word in enumerate(words, 1)
    ]
    link = Link(_welcome_at_scale(12), frames[0])
    runner = _runner(tmp_path, ScriptedServer(link), model, FakeClock(), feeling_change=True)
    task = asyncio.create_task(runner.run())
    await until(lambda: "join" in link.kinds(), "the join")
    await _settle()
    for frame in frames[1:]:
        link.say(frame)
        await _settle()
    await _stop(task)
    return model.told


def test_a_hosted_seat_is_told_the_word_before(tmp_path: Path) -> None:
    assert run(_hosted(tmp_path, _Model(), "parched", "dry", "dry")) == [FELL]


def test_the_word_before_is_the_previous_observations_though_i_was_never_told_it(
    tmp_path: Path,
) -> None:
    """At 60 s a line said to me is answered, and nobody tells me that I am `parched` by then."""
    told = _lockstep(
        tmp_path,
        _feels(step(30), "fine"),
        _feels(step(60, spoke("2", speaker="5", at=60)), "parched"),
        _feels(step(90), "dry"),
        on=True,
    )
    assert not any("parched (before" in line for line in told)
    assert told[-1] == FELL
