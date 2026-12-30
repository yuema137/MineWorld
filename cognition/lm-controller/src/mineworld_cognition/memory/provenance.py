"""What links a fact my own act caused to the decision behind it (`pr-da-words-and-act.md` D-DA-2; `person-memory.md`
D2, `ARC-402`).

One row per fact the world accepted for a request of a consult: the act, the consult, the recalls it rested on, and the
person's own reason. It is the Controller's private memory: never a fact, and never sent anywhere. A fact of my own
without a row is one whose decision is not known (`chosen`).

A row is a `meta` row of the seat, `chose:<event key>`, written only with `[controller] keep_reasons`, so a home without
the switch is the home it always was and one written earlier reads as "none". A row goes once its fact is no longer held.
#885's MA-1 extends this module; nothing else knows how a row is stored.
"""

from __future__ import annotations

import re
from collections.abc import Iterable
from typing import TYPE_CHECKING

from mineworld_sdk.wire.ids import EventId, EventIdField
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.memory.records import EventKey, event_key

if TYPE_CHECKING:
    from mineworld_cognition.memory.home import SeatView

WHY_MAX_CHARS = 120
"""The most characters of a reason."""
LINE_REASON_BYTES = 160
"""The most UTF-8 bytes of a reason beside a memory line."""
CHOSE_META = "chose:"
_AFTER_CHOSE = "chose;"
"""The first key after every `chose:` key."""
_SPACE = re.compile(r"\s+")
_SAFE = str.maketrans({**dict.fromkeys('«»“”"', "'"), "<": chr(0x2039), ">": chr(0x203A)})
"""A reason is quoted in lines that mark speech and heard words with these."""
_MORE = re.compile(r"[!?;,/—–。！？；：，、()（）\[\]]|[.:…-]\s")  # noqa: RUF001
"""What can end the purpose and begin something else: "to eat. The shop is closed" would state the rest as a fact."""


class Reason(CognitionModel):
    """Why a person did something, as they said it then, and how they felt then."""

    why: str | None = None
    felt: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """Their felt words at that moment, without those at their first value."""
    invented: bool = Field(default=False, exclude_if=lambda value: not value)
    """`why` holds a name nobody they were shown bears: reading it again does not make that name known."""

    @staticmethod
    def clean(why: str | None) -> str | None:
        """The person's words on one line, at most `WHY_MAX_CHARS`; `None` for none."""
        line = _SPACE.sub(" ", why or "").strip().translate(_SAFE)
        if not any(letter.isalnum() for letter in line):
            return None
        return line if len(line) <= WHY_MAX_CHARS else f"{line[: WHY_MAX_CHARS - 1]}…"

    def said(self, did: str, when: str) -> str:
        """The reason as part of a sentence about the past: "I came" and "when I set out" give "I came to get something
        to eat", "I came for this reason: "I am hungry"" or "I felt famished when I set out"; empty with neither. The
        words are the person's own and stay as they wrote them. Anything but a plain purpose is quoted, so that what it
        says of the world reads as their word and not as a fact."""
        if self.why is not None:
            own = self._to()
            return f'{did} for this reason: "{self._plain()}"' if own is None else f"{did} {own}"
        return f"I felt {' and '.join(self.felt)} {when}" if self.felt else ""

    def beside(self) -> str:
        """The reason as it stands in brackets after a memory line."""
        if self.why is None:
            return _cut(self.said("", "then"))
        return _cut(self._to() or f'my reason then: "{self._plain()}"')

    def _plain(self) -> str:
        """The words without their full stop: they stand inside a sentence."""
        return (self.why or "").rstrip(" .")

    def _to(self) -> str | None:
        why = self._plain()
        plain = why[:3].casefold() == "to " and _MORE.search(why) is None
        return f"to {why[3:]}" if plain else None


class Chosen(CognitionModel):
    """One row: a fact of mine and the decision behind it."""

    event: EventIdField
    act: EventIdField
    """The first fact of the same request: one act can cause several."""
    consult: int | None
    """The decision's number in the seat's log; `None` for a thought that newer words ended before the world answered,
    which the log does not hold. A hosted seat's numbers start again with its process."""
    recalls: tuple[str, ...] = ()
    reason: Reason = Reason()


def keep(store: SeatView, rows: Iterable[Chosen]) -> None:
    """Writes the rows, and removes those whose fact the seat took in and no longer holds. Under the home's lock."""
    with store.transaction() as db:
        for row in rows:
            store.set_meta(CHOSE_META + event_key(row.event), row.model_dump_json())
        db.execute(
            "DELETE FROM meta WHERE seat = ? AND key >= ? AND key <= ? AND NOT EXISTS (SELECT 1 FROM access a "
            "WHERE a.seat = meta.seat AND a.event_key = substr(meta.key, ?))",
            (
                store.seat_id,
                CHOSE_META,
                CHOSE_META + (store.newest() or ""),
                len(CHOSE_META) + 1,
            ),
        )


def chosen(store: SeatView, event: EventId) -> Chosen | None:
    """The row of `event`. `None` says only that its decision is not known, never that somebody else took it: no row is
    written with the switch off, a memory rebuilt from the stream has none, and a process that dies between the world's
    acceptance and the write loses it."""
    try:
        return Chosen.model_validate_json(store.meta(CHOSE_META + event_key(event)))
    except KeyError:
        return None


def reasons(store: SeatView) -> dict[EventKey, Reason]:
    """The reason of each act, under one notable fact of it: the first that is a record of my own, or else the first. A
    row is the proof that my request caused the fact; `mine` is not needed, and a gift, which is about both sides, has
    none (#940)."""
    rows: list[tuple[str, str]] = store.connection.execute(
        "SELECT a.event_key, m.value FROM meta m JOIN access a ON a.seat = m.seat "
        "AND a.event_key = substr(m.key, ?) WHERE m.seat = ? AND m.key >= ? AND m.key < ? "
        "AND a.salience = 'notable' ORDER BY a.mine DESC, a.event_key",
        (len(CHOSE_META) + 1, store.seat_id, CHOSE_META, _AFTER_CHOSE),
    ).fetchall()
    found: dict[EventKey, Reason] = {}
    acts: set[EventId] = set()
    for key, value in rows:
        row = Chosen.model_validate_json(value)
        if row.act not in acts and row.reason.beside():
            found[EventKey(key)] = row.reason
            acts.add(row.act)
    return found


def _cut(text: str) -> str:
    encoded = text.encode("utf-8")
    if len(encoded) <= LINE_REASON_BYTES:
        return text
    return encoded[: LINE_REASON_BYTES - 3].decode("utf-8", errors="ignore").rstrip() + "…"
