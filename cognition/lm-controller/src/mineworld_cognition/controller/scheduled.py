"""Scheduled acts on an `lm` seat (`pr-scheduled-acts.md` §4.3, ruling D-SA-1).

A seat's decision list may carry acts it performs at set world instants (`mineworld decisions --json` format 4,
`scheduled`). The LM seat runs the same band as the in-process hosts (`cognition/scheduled/src/band.rs`), before
its triggers, and calls no model for it:

```text
due        the acts with P ≤ t ≤ P + 60·window_minutes, earliest by (P, list order)
skipped    an act already submitted (its answer logged: the world's outcome, a refusal final) or waiting
           (`SeatBand`); an act my own notice-board shows done since P
offered    the first remaining act, if the world offers it now (publish-notice, no target, available) → its
           request; when it is not offered, nothing (the seat decides as usual; red team 807 N3)
```

The pure half is the same function as the Rust band, held to it by the shared vectors
(`cognition/scheduled/tests/vectors.json`). `SeatBand` adds what a hosted seat needs because its observations
arrive asynchronously (red team 799 R2, N3): an act submitted and not yet answered is *waiting* and never sent again;
its answer makes it submitted (the world considered it) or, for a request the server refused before the world saw
it, free again; a submit whose connection ended (`AnswerLost`, `NotConnected`) waits for an observation of a later
connection, and one unanswered for `SCHEDULED_ANSWER_S` wall seconds for an observation received after that — and
then the board decides. What it submitted is logged as `scheduled` records and rebuilt from the log when the seat
opens (D-SA-1), as `SaidFrom` is.
"""

from __future__ import annotations

import json
from collections.abc import Iterable, Sequence
from dataclasses import dataclass, field
from pathlib import Path
from typing import Literal, cast

from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import Accepted, ActionRecord, ActionRequest, Observation, Rejected
from mineworld_sdk.wire.ids import ActionTypeId, JsonValue, WorldInstanceIdField
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel

PUBLISH_NOTICE = ActionTypeId("publish-notice")
NOTICE_BOARD = "notice-board"
SCHEDULED_ANSWER_S = 30.0
"""Wall seconds a hosted seat waits for a scheduled submit's answer before letting the board decide (N3). A hosted
answer normally takes milliseconds; the wait only decides when to look again, never what the seat does."""
CONSIDERED = ("accepted", "rejected", "unavailable")
"""The logged answers the world gave after considering the request: the act is submitted, its outcome final."""


class PublishNoticeFields(CognitionModel):
    """A scheduled `publish-notice`'s own fields, as the Rust adapter writes them back (bounds checked there)."""

    text: str
    topic: str
    valid_for_minutes: int = Field(ge=1, le=43_200)


class SourceSpan(CognitionModel):
    file: str
    line: int
    column: int


class ScheduledAct(CognitionModel):
    """One act of `decisions --json` format 4: its instant computed once, by the Rust reader."""

    act: Literal["publish-notice"]
    day: int = Field(ge=0)
    at: str
    instant: int
    window_minutes: int = Field(ge=15, le=1_440)
    fields: PublishNoticeFields
    source: SourceSpan

    def covers(self, at: int) -> bool:
        """Whether `at` lies in the window `[P, P + W]`, both edges included."""
        return self.instant <= at <= self.instant + 60 * self.window_minutes

    def identity(self) -> str:
        """What a log record names the act by: its instant, kind and fields (list positions may change)."""
        return json.dumps(
            [self.instant, self.act, self.fields.model_dump(mode="json")], sort_keys=True
        )


# ── The pure band: the Rust band's rules ───────────────────────────────────────────────────────────


def offered(act: ScheduledAct, observation: Observation) -> bool:
    """`act`'s offer is available now: for `publish-notice`, offered with no target and available. Per act, as the
    Rust adapter's `offered`, so an act kind whose offer differs per act (`send-message`, #798) fits unchanged."""
    del act  # every publish-notice act shares the one offer
    return any(
        affordance.action_type == PUBLISH_NOTICE
        and affordance.target is None
        and affordance.available
        for affordance in observation.affordances
    )


def done(act: ScheduledAct, observation: Observation) -> bool:
    """My own `notice-board` holds a current notice by me, on this topic, with this text, issued at or after P
    (red team 799 R1(b)). No record means not done."""
    me = str(observation.observer)
    for entity in observation.entities:
        if str(entity.id) != me:
            continue
        for record in entity.components:
            if record.component_type != NOTICE_BOARD or not isinstance(record.payload, dict):
                continue
            notices = cast(dict[str, object], record.payload).get("notices")
            if isinstance(notices, list) and any(
                _mine(act, me, notice) for notice in cast(list[object], notices)
            ):
                return True
    return False


def _mine(act: ScheduledAct, me: str, notice: object) -> bool:
    if not isinstance(notice, dict):
        return False
    fields = cast(dict[str, object], notice)
    publisher = fields.get("publisher")
    issued_at = fields.get("issued_at")
    return (
        isinstance(publisher, dict)
        and cast(dict[str, object], publisher).get("entity") == me
        and fields.get("topic") == act.fields.topic
        and fields.get("body") == {"text": act.fields.text}
        and isinstance(issued_at, int)
        and issued_at >= act.instant
    )


def request_for(act: ScheduledAct, observation: Observation) -> ActionRequest:
    """The request the seat makes: the notices pack's `publish-notice` payload, as the Rust adapter builds it."""
    payload: dict[str, JsonValue] = {
        "topic": act.fields.topic,
        "body": {"text": act.fields.text},
        "valid_for": act.fields.valid_for_minutes * 60,
    }
    return ActionRequest(
        actor=observation.observer,
        action_type=PUBLISH_NOTICE,
        target=None,
        payload=ActionRecord(action_type=PUBLISH_NOTICE, payload=payload),
    )


def due(
    acts: Sequence[ScheduledAct], observation: Observation, skipped: Iterable[int]
) -> int | None:
    """The act to perform now: the earliest due act, by (P, list order), neither skipped nor done — and only if the
    world offers it; when it is not offered, none (the seat decides as usual; no later act fires in its place)."""
    skip = set(skipped)
    order = sorted(range(len(acts)), key=lambda index: (acts[index].instant, index))
    for index in order:
        act = acts[index]
        if index in skip or not act.covers(observation.at) or done(act, observation):
            continue
        return index if offered(act, observation) else None
    return None


# ── The seat's band: waiting and submitted acts ───────────────────────────────────────────────────


@dataclass(frozen=True, slots=True)
class _Sent:
    """Submitted on `connection` at wall `since`, no answer yet."""

    connection: int
    since: float


@dataclass(frozen=True, slots=True)
class _Lost:
    """Its submit's connection ended, or nothing was sent: an observation of a later connection decides."""

    connection: int


@dataclass(slots=True)
class SeatBand:
    """One seat's acts, the acts it has submitted (rebuilt from its log, D-SA-1) and the acts waiting for an answer."""

    acts: tuple[ScheduledAct, ...]
    submitted: set[int] = field(default_factory=set[int])
    _waiting: dict[int, _Sent | _Lost] = field(default_factory=dict[int, "_Sent | _Lost"])

    def next(
        self, observation: Observation, connection: int, now: float
    ) -> tuple[int, ActionRequest] | None:
        """The act to submit on this observation, received at wall `now` on `connection`, now waiting; or none."""
        skipped = set(self.submitted)
        for index, state in list(self._waiting.items()):
            free = (
                now - state.since >= SCHEDULED_ANSWER_S
                if isinstance(state, _Sent)
                else connection > state.connection
            )
            if free:
                del self._waiting[index]
            else:
                skipped.add(index)
        index = due(self.acts, observation, skipped)
        if index is None:
            return None
        self._waiting[index] = _Sent(connection, now)
        return index, request_for(self.acts[index], observation)

    def answered(self, index: int, considered: bool) -> None:
        """The world answered (`considered`: the act is submitted, its outcome final), or the server refused the
        request before the world saw it (never journaled: the act may fire again)."""
        self._waiting.pop(index, None)
        if considered:
            self.submitted.add(index)

    def lost(self, index: int, connection: int) -> None:
        """The submit's connection ended before its answer, or nothing was sent (N3)."""
        self._waiting[index] = _Lost(connection)

    def rejoined(self) -> None:
        """A new seat serves after a handback, and numbers its connections from 1 again: any observation it receives
        is later than the loss, so a lost act is decided on the first one, by the board and the log. An act still
        without an answer keeps its wait, which runs on the clock."""
        for index, state in list(self._waiting.items()):
            if isinstance(state, _Lost):
                del self._waiting[index]


# ── The log: what was submitted, rebuilt when the seat opens ──────────────────────────────────────


class ScheduledRecord(CognitionModel):
    """One scheduled act submitted by the seat, and the world's answer. Not a consult: no model was called."""

    kind: Literal["scheduled"] = "scheduled"
    seat: str
    world_instance: WorldInstanceIdField
    act: str
    """The act's identity (`ScheduledAct.identity`)."""
    instant: int
    at: int
    """The world instant of the observation it was submitted on."""
    answer: str
    """`accepted`, `rejected:<code>`, `unavailable`, `refused:<code>`, `lost`, `not_connected` or `timeout`."""


def logged_answer(answer: Answered | RefusedRequest) -> str:
    """A scheduled act's answer as its log record writes it: `accepted`, `rejected:<code>`, `unavailable`, or
    `refused:<code>` (the server's, before the world saw it). The first three are the world's (`considered`)."""
    if isinstance(answer, RefusedRequest):
        return f"refused:{answer.code}"
    result = answer.result
    if isinstance(result, Accepted):
        return "accepted"
    if isinstance(result, Rejected):
        reason = result.rejected
        return f"rejected:{reason if isinstance(reason, str) else reason.system.code}"
    return "unavailable"


def considered(answer: str) -> bool:
    """Whether a logged answer is the world's: the act was journaled, and is submitted."""
    return answer.split(":", 1)[0] in CONSIDERED


def submitted_from_logs(
    log: Path, instance: WorldInstanceIdField, acts: Sequence[ScheduledAct]
) -> set[int]:
    """The acts this world instance's `scheduled` records say were submitted, from `log` and its rotated `<log>.1`.
    A missing or unreadable file adds nothing."""
    identities = {act.identity(): index for index, act in enumerate(acts)}
    submitted: set[int] = set()
    for path in (Path(f"{log}.1"), log):
        try:
            lines = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
        except OSError:
            lines = []
        for line in lines:
            try:
                loaded: object = json.loads(line) if line else None
            except ValueError:
                continue
            if (
                not isinstance(loaded, dict)
                or cast(dict[str, object], loaded).get("kind") != "scheduled"
            ):
                continue
            record = ScheduledRecord.model_validate(loaded, strict=False)
            index = identities.get(record.act)
            if (
                record.world_instance == instance
                and index is not None
                and considered(record.answer)
            ):
                submitted.add(index)
    return submitted
