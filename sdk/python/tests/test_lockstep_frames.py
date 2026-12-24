"""`mineworld_sdk.wire.lockstep` encodes exactly what `tools/cli/src/lockstep/frames.rs` writes (ARC-383).

The oracle is `tools/cli/tests/lockstep_frames/*.json`, the files the Rust frames' own test round-trips too. Each
decodes on its side and re-encodes to a JSON value equal to the file, compared as parsed JSON, never as text.
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

from mineworld_sdk.errors import MalformedFrame
from mineworld_sdk.wire import lockstep
from mineworld_sdk.wire.ids import JsonValue

FRAMES = Path(__file__).resolve().parents[3] / "tools" / "cli" / "tests" / "lockstep_frames"
HOST = ("hello", "step", "answer-result", "answer-rejected", "answer-refused", "bye")
CHILD = ("ready", "fatal", "fatal-unseated", "submit", "done", "done-handback")


def golden(name: str) -> tuple[str, JsonValue]:
    text = (FRAMES / f"{name}.json").read_text(encoding="utf-8")
    value: JsonValue = json.loads(text)
    return text, value


def test_the_golden_files_are_the_ones_this_suite_reads() -> None:
    assert sorted(path.stem for path in FRAMES.glob("*.json")) == sorted((*HOST, *CHILD))


@pytest.mark.parametrize("name", HOST)
def test_a_host_frame_round_trips(name: str) -> None:
    text, expected = golden(name)
    frame = lockstep.decode_host(text)
    assert json.loads(lockstep.encode(frame)) == expected, f"{name}.json no longer round-trips"


@pytest.mark.parametrize("name", CHILD)
def test_a_child_frame_round_trips(name: str) -> None:
    text, expected = golden(name)
    frame = lockstep.decode_child(text)
    assert json.loads(lockstep.encode(frame)) == expected, f"{name}.json no longer round-trips"


def test_a_built_submit_encodes_to_the_golden_file() -> None:
    _, expected = golden("submit")
    frame = lockstep.decode_child(json.dumps(expected))
    assert isinstance(frame, lockstep.Submit)
    rebuilt = lockstep.Submit(t="submit", seat=frame.seat, request=frame.request)
    assert json.loads(lockstep.encode(rebuilt)) == expected


def test_an_unknown_field_or_kind_is_refused() -> None:
    _, done = golden("done")
    assert isinstance(done, dict)
    with pytest.raises(MalformedFrame, match="confidence"):
        lockstep.decode_child(json.dumps({**done, "confidence": 1}))
    # A handback names one of the four fallback classes (version 2); a bare `true` is version 1 and refused.
    _, handed = golden("done-handback")
    assert isinstance(handed, dict)
    with pytest.raises(MalformedFrame, match="tired"):
        lockstep.decode_child(json.dumps({**handed, "handback": {"cause": "tired", "consult": 1}}))
    with pytest.raises(MalformedFrame):
        lockstep.decode_child(json.dumps({**handed, "handback": True}))
    with pytest.raises(MalformedFrame):
        lockstep.decode_child(json.dumps({"t": "assert", "money": 5000}))
    with pytest.raises(MalformedFrame):
        lockstep.decode_host("I am thinking...")
    # The two directions are closed to each other.
    text, _ = golden("step")
    with pytest.raises(MalformedFrame):
        lockstep.decode_child(text)
    text, _ = golden("submit")
    with pytest.raises(MalformedFrame):
        lockstep.decode_host(text)
