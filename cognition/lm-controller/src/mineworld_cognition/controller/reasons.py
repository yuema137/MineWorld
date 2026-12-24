"""The reasons a person is shown again, and how they are worded (`pr-da-words-and-act.md` D-DA-2, `[controller]
keep_reasons`). Pure: `reason_keeper` keeps them.

```text
the end of a walk    "I have arrived at High Street. I came to get something to eat."
a thing they hold    "I still have: Bread (I got it to have for lunch)."
an act they recall   in brackets after its memory line (`memory.provenance`, `memory.retrieve`)
```

Always about the past, and never asking whether the purpose was met. Without a reason of their own the line says what
they felt then, or nothing. The Controller words no reason for anybody.
"""

from __future__ import annotations

from dataclasses import dataclass

from mineworld_sdk.wire.contract import ActionRequest
from mineworld_sdk.wire.ids import EntityIdField, EventIdField
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.memory.provenance import Reason

HOLDING_BYTES = 640
"""The most UTF-8 bytes of the line about things held: whole entries, the newest first."""


@dataclass(frozen=True)
class Sending:
    """A request about to be sent, and what the person said it is for."""

    request: ActionRequest
    why: str | None
    invented: bool
    recalls: tuple[str, ...]
    speech: bool
    """A line or a farewell. Its words speak for themselves: how the person felt is not kept for it."""


class Walk(CognitionModel):
    """A walk the person set out on, until its end has been told."""

    act: EventIdField | None
    to: EntityIdField
    reason: Reason
    ended: str = ""
    """How it ended, as `daily.reached_line` says it; empty while it goes on."""
    arrived: bool = False
    at: int = 0

    def why(self) -> str:
        did = "I came" if self.arrived else "I had set out"
        return self.reason.said(did, "when I set out")


class Got(CognitionModel):
    """A kind of item the person got by an act of theirs and still holds."""

    item: EntityIdField
    act: EventIdField
    """The first fact of the act it came by, as in its row (`memory.provenance.Chosen`)."""
    name: str = "an item"
    reason: Reason
    at: int


class ToldReasons(CognitionModel):
    """What one prompt says of them. Its being there, even empty, is the switch: the answer may hold a `why`."""

    walk: Walk | None = Field(default=None, exclude_if=lambda value: value is None)
    """A walk that has ended and whose end no model has been told."""
    got: tuple[Got, ...] = Field(default=(), exclude_if=lambda value: not value)

    def happened(self, heard: str) -> str:
        """`heard`, with the reason of the walk that ended: after the line that says so, or before everything with the
        walk's own time, since that can be a night ago."""
        if self.walk is None:
            return heard
        ended, why = self.walk.ended, f" {self.walk.why()}."
        lines = heard.split("\n")
        if ended in lines:
            return "\n".join(line + why if line == ended else line for line in lines)
        return f"Day {day_number(self.walk.at)} {clock(self.walk.at)}: {ended}{why}\n{heard}"

    def holding(self) -> list[str]:
        line = ""
        for each in self.got:
            entry = f"{each.name} ({each.reason.said('I got it', 'when I got it')})"
            longer = f"{line}; {entry}" if line else f"I still have: {entry}"
            if len(longer.encode("utf-8")) >= HOLDING_BYTES:
                break
            line = longer
        return [f"{line}."] if line else []

    def words(self) -> str:
        """Everything it says, for a reader of what the person was shown."""
        return "\n".join([*self.holding(), self.happened("")])

    def known(self) -> ToldReasons:
        """Without the reasons that hold an invented name."""
        walk = None if self.walk is None or self.walk.reason.invented else self.walk
        return ToldReasons(
            walk=walk, got=tuple(each for each in self.got if not each.reason.invented)
        )
