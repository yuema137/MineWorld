"""The lockstep frames between `mineworld run --cognition` and a cognition process, as the Rust types write them.

Mirrors `tools/cli/src/lockstep/frames.rs` (`HostFrame`, `ChildFrame`, `Answered`), checked against the golden files
in `tools/cli/tests/lockstep_frames/` that the Rust tests read too (`pr-ma-3-world-day-budgets.md` §4.2, `ARC-383`).
One JSON object per line, UTF-8, LF, over the child's stdin (host frames) and stdout (child frames):

    run → cog   hello    {version, world_instance, step, seats:[{seat, entity}], since:{seat: cursor|null}}
    cog → run   ready    {version, cursors:{seat: cursor|null}}
    cog → run   fatal    {seat|null, reason}
    run → cog   step     {seat, at, observation, perceived, through}
    cog → run   submit   {seat, request}
    run → cog   answer   {seat, result, perceived, through}
    cog → run   done     {seat, handback: null|{cause, consult}}
    run → cog   bye      {}

The payloads are protocol revision 2's own models (`Observation`, `PerceivedEvent`, `ActionRequest`, `ActionResult`,
`RefusalCode`), unchanged. Not the WebSocket protocol: a headless run's host-to-controller transport, versioned by
`hello.version` (`LOCKSTEP_VERSION`). Every model is strict, frozen and closed, like the rest of `wire`.
"""

from __future__ import annotations

import json
from typing import Annotated, Literal

from pydantic import Field, TypeAdapter, ValidationError

from mineworld_sdk.errors import MalformedFrame
from mineworld_sdk.wire.contract import (
    I64,
    U32,
    U64,
    ActionRequest,
    ActionResult,
    Observation,
    PerceivedEvent,
    WireModel,
    Wording,
)
from mineworld_sdk.wire.frames import RefusalCode
from mineworld_sdk.wire.ids import (
    ActionIdField,
    EntityIdField,
    EntityKeyField,
    EventIdField,
    WorldInstanceIdField,
)

__all__ = [
    "LOCKSTEP_VERSION",
    "ActionAnswer",
    "ActionRefused",
    "Answer",
    "Bye",
    "ChildFrame",
    "Done",
    "FallbackCause",
    "Fatal",
    "Handback",
    "Hello",
    "HelloSeat",
    "HostFrame",
    "Ready",
    "Step",
    "Submit",
    "decode_child",
    "decode_host",
    "encode",
]

LOCKSTEP_VERSION = 2
"""The revision of these frames (`LOCKSTEP_VERSION` in `tools/cli/src/lockstep/frames.rs`)."""


class HelloSeat(WireModel):
    seat: EntityKeyField
    entity: EntityIdField


class Hello(WireModel):
    """The run's world, its step (`--step`: world seconds between two of a seat's instants; not a walking cadence,
    `ARC-391`) and its external seats; `since` is the save's newest fact, per seat."""

    t: Literal["hello"]
    version: U32
    world_instance: WorldInstanceIdField
    step: U32
    seats: list[HelloSeat]
    since: dict[EntityKeyField, EventIdField | None]


class Step(WireModel):
    """One instant of one seat: what it observes at `at`, and what it perceived since its last `through`."""

    t: Literal["step"]
    seat: EntityKeyField
    at: I64
    observation: Observation
    perceived: list[PerceivedEvent]
    through: EventIdField | None


class ActionAnswer(WireModel):
    """A `submit` dispatched: the identity `run` allocated, and the world's answer (the server's `result` frame
    without its token)."""

    t: Literal["result"]
    action_id: ActionIdField
    result: ActionResult
    wording: Wording | None = Field(default=None, exclude_if=lambda value: value is None)


class ActionRefused(WireModel):
    """A `submit` the world could not take, as the server would refuse it; nothing was dispatched."""

    t: Literal["refused"]
    code: RefusalCode
    detail: str | None = Field(default=None, exclude_if=lambda value: value is None)


class Answer(WireModel):
    """What one `submit` came to, at the step's instant, and what the seat perceived since."""

    t: Literal["answer"]
    seat: EntityKeyField
    result: Annotated[ActionAnswer | ActionRefused, Field(discriminator="t")]
    perceived: list[PerceivedEvent]
    through: EventIdField | None


class Bye(WireModel):
    """The run is over: exit 0."""

    t: Literal["bye"]


class Ready(WireModel):
    """The memory home is open: its cursor, per seat."""

    t: Literal["ready"]
    version: U32
    cursors: dict[EntityKeyField, EventIdField | None]


class Fatal(WireModel):
    """The process cannot go on; it exits next, and the run stops naming `reason`."""

    t: Literal["fatal"]
    seat: EntityKeyField | None = None
    reason: str


class Submit(WireModel):
    """One request of the stepped seat."""

    t: Literal["submit"]
    seat: EntityKeyField
    request: ActionRequest


FallbackCause = Literal["budget", "content", "disconnected", "stale"]
"""Why a consult handed its seat back (`FallbackCause` in `frames.rs`; `mt-conversation.md` §8.2): the class of the
consult's cause. The precise cause is in the seat's decision record, found by `Handback.consult`."""


class Handback(WireModel):
    """A seat handed back for this instant: why, and which of its consults did (the handback id)."""

    cause: FallbackCause
    consult: U64


class Done(WireModel):
    """The stepped seat is finished with this instant; a `handback` asks `run` to consult its fallback now."""

    t: Literal["done"]
    seat: EntityKeyField
    handback: Handback | None


HostFrame = Annotated[Hello | Step | Answer | Bye, Field(discriminator="t")]
"""What `run` sends."""

ChildFrame = Annotated[Ready | Fatal | Submit | Done, Field(discriminator="t")]
"""What the cognition process sends."""

_HOST = TypeAdapter[HostFrame](HostFrame)
_CHILD = TypeAdapter[ChildFrame](ChildFrame)


def encode(frame: Ready | Fatal | Submit | Done | Hello | Step | Answer | Bye) -> str:
    """One frame's line, without its line feed."""
    return json.dumps(frame.model_dump(mode="json"), ensure_ascii=False, separators=(",", ":"))


def decode_host(text: str | bytes) -> HostFrame:
    """A frame `run` sent, or `MalformedFrame` naming what did not fit."""
    try:
        return _HOST.validate_json(text)
    except ValidationError as error:
        raise MalformedFrame(str(error)) from None


def decode_child(text: str | bytes) -> ChildFrame:
    """A frame a cognition process sent (for tests and tools that play `run`'s side)."""
    try:
        return _CHILD.validate_json(text)
    except ValidationError as error:
        raise MalformedFrame(str(error)) from None
