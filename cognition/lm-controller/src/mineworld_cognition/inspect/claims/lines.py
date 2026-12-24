"""Every line said in the world's record, and who said each value first (`pr-spoken-claims.md` §4.2).

The lines come from the world's `spoke` facts, so a player's, an outside agent's and a rule's count like a model's. A
value's descent is followed through who it was said to: a decision log would show it only as something the person was
told.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field

from mineworld_sdk.wire.contract import PerceivedEvent

from mineworld_cognition.inspect.claims.values import Value

TRACED = ("money", "time", "name")
"""The kinds whose descent is followed. A bare number ("two of us") is said too often about other things."""


@dataclass(frozen=True)
class Line:
    event: int
    at: int
    speaker: str
    listener: str
    words: str
    values: tuple[Value, ...]


def line_of(fact: PerceivedEvent, values: tuple[Value, ...]) -> Line | None:
    """The line a `spoke` fact records; `None` for any other fact."""
    body = fact.payload.payload
    if str(fact.event_type) != "spoke" or not isinstance(body, dict):
        return None
    speaker, listener = body.get("speaker"), body.get("listener")
    if not isinstance(speaker, dict) or not isinstance(listener, dict):
        return None
    return Line(
        event=int(fact.id),
        at=fact.at,
        speaker=str(speaker.get("entity")),
        listener=str(listener.get("entity")),
        words=str(body.get("utterance")),
        values=values,
    )


@dataclass
class Descent:
    """The first line of each value as each person came by it: heard, or said without having heard it."""

    _first: dict[tuple[str, str, str], Line] = field(
        default_factory=dict[tuple[str, str, str], Line]
    )
    said_by: dict[tuple[str, str], dict[str, None]] = field(
        default_factory=dict[tuple[str, str], dict[str, None]]
    )
    """(kind, value) → everybody who said it, in order."""
    opened: dict[tuple[str, str], Line] = field(default_factory=dict[tuple[str, str], Line])
    """(kind, value) → the first line of the record that says it."""

    def take(self, line: Line) -> None:
        """Lines in id order: what somebody holds is settled by the first line that gave it to them."""
        for value in line.values:
            if value.kind not in TRACED:
                continue
            held = (value.kind, value.key)
            origin = self._first.setdefault((line.speaker, *held), line)
            self._first.setdefault((line.listener, *held), origin)
            self.said_by.setdefault(held, {})[line.speaker] = None
            self.opened.setdefault(held, line)

    def origin(self, line: Line, value: Value) -> Line | None:
        """The first line of the chain of tellings this value reached the speaker by; `line` itself when they had not
        heard it; `None` for a kind that is not traced."""
        return self._first.get((line.speaker, value.kind, value.key))


def names_said(words: str, people: Sequence[str], places: Sequence[str]) -> tuple[Value, ...]:
    """The people of the world a line names, by full or first name, and its places by name, once each."""
    found: dict[str, Value] = {}
    forms = {name: (name.removeprefix("The "),) for name in places} | {
        name: (name, name.split()[0]) for name in people
    }
    for name, written in forms.items():
        for form in written:
            start = find_name(words, form)
            if start is not None:
                found.setdefault(name, Value("name", 0, form, start))
                break
    return tuple(found.values())


def find_name(words: str, name: str) -> int | None:
    """Where `name` stands in `words` as whole words, written as given."""
    at = words.find(name)
    while at >= 0:
        end = at + len(name)
        if not (at and words[at - 1].isalnum()) and not words[end : end + 1].isalnum():
            return at
        at = words.find(name, at + 1)
    return None
