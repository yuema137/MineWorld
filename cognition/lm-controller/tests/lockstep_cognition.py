"""The cognition process `test_lockstep_run.py` hands to `mineworld run --cognition`: the shipped `--lockstep` entry
with a scripted model (MA-3b C-b5).

Everything but the model is the shipped controller: `python -m mineworld_cognition --lockstep --config FILE`. The model
is `replies`, a pure function of the request: answer the person who just spoke to me, if I can talk to them, with a
line naming them; otherwise nothing. Its arguments, before the shipped ones:

    --record FILE   the scripted model wrapped in the recorder, so the run leaves a cassette (`recording.mode` stays
                    "scripted"); without it and with `recording.mode = "replay"`, the cassette answers instead
    --delay S       wall seconds each model call takes (A-3: latency)
    --stall S       wall seconds slept before reading every 97th frame (A-3: the wall interval between steps)
    --fail-from N   every model call from the N-th on times out (the run then stops `fatal`)
"""

from __future__ import annotations

import argparse
import asyncio
import json
import sys
from collections.abc import Callable
from pathlib import Path

from milestone_d_cognition import speaker_of, talk_to

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    ModelBackend,
    Usage,
)
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.controller.lockstep_host import StdioChannel
from mineworld_cognition.record import RecordingBackend


def replies(request: CompletionRequest) -> Completion | BackendFailure:
    """Say something to the person who just spoke to me, by the label the prompt gives them; else nothing."""
    user = request.messages[1].text if len(request.messages) > 1 else ""
    speaker = speaker_of(user)
    if speaker is None or speaker not in talk_to(user):
        choice: dict[str, object] = {
            "act": "nothing",
            "to": None,
            "words": "",
            "offer": None,
            "recalls": [],
        }
    else:
        choice = {
            "act": "say",
            "to": speaker,
            "words": f"Good to hear from you, {speaker}.",
            "offer": None,
            "recalls": [],
        }
    text = json.dumps(choice)
    return Completion(
        text=text,
        finish="complete",
        usage=Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True),
    )


def failing_from(n: int) -> Callable[[CompletionRequest], Completion | BackendFailure]:
    """`replies` for the first n - 1 calls, then a timeout on every call."""
    calls = 0

    def answer(request: CompletionRequest) -> Completion | BackendFailure:
        nonlocal calls
        calls += 1
        return replies(request) if calls < n else BackendFailure(reason="timeout")

    return answer


def stalled(every: int, seconds: float) -> None:
    """Slows the child's reading: a sleep before every `every`-th frame read."""
    read = StdioChannel.read
    count = 0

    async def slow_read(self: StdioChannel) -> str | None:
        nonlocal count
        count += 1
        if count % every == 0:
            await asyncio.sleep(seconds)
        return await read(self)

    StdioChannel.read = slow_read  # type: ignore[method-assign]


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--record", type=Path, default=None)
    parser.add_argument("--delay", type=float, default=0.0)
    parser.add_argument("--stall", type=float, default=0.0)
    parser.add_argument("--fail-from", type=int, default=0)
    ours, shipped = parser.parse_known_args(sys.argv[1:])
    if ours.stall:
        stalled(97, ours.stall)
    script = replies if not ours.fail_from else failing_from(ours.fail_from)
    scripted: ModelBackend = ScriptedBackend(script, delay_s=ours.delay)
    if ours.record is not None:
        scripted = RecordingBackend(scripted, ours.record, binding="local", model="replies")
    raise SystemExit(main(shipped, scripted=scripted))
