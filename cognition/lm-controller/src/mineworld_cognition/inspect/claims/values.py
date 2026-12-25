"""The typed values of a text, normalised, so that "half five", "17:30" and "5:30 pm" compare (English only).

A time is minutes on a twelve-hour dial, since people seldom say which half of the day they mean; money is cents.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from typing import Literal, NamedTuple

Kind = Literal["money", "time", "number", "name"]


class Value(NamedTuple):
    kind: Kind
    amount: int
    words: str
    start: int
    """Where the words stand in the text."""
    named: str = ""
    """For a name nobody bears: the name as it was first said, however this line writes it."""

    @property
    def key(self) -> str:
        """The value as a report writes it, equal for every wording: "$2.49", "5:30", "7", a name in small letters."""
        match self.kind:
            case "money":
                return f"${self.amount // 100}.{self.amount % 100:02}"
            case "time":
                return f"{self.amount // 60 or 12}:{self.amount % 60:02}"
            case "number":
                return str(self.amount)
            case "name":
                return (self.named or self.words).casefold()


_UNITS = {
    word: number
    for number, word in enumerate(
        (
            "zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen"
            " seventeen eighteen nineteen"
        ).split()
    )
}
_TENS = {
    word: number * 10
    for number, word in enumerate(
        "twenty thirty forty fifty sixty seventy eighty ninety".split(), 2
    )
}
_ONES = "|".join([*_UNITS][1:10])
_WORD = "|".join([*_TENS, *sorted(_UNITS, key=len, reverse=True)])
_HOUR = "|".join([*_UNITS][1:13]) + r"|1[0-2]|0?[1-9]"
_MINUTE = rf"(?:{'|'.join([*_TENS][:4])})(?:[- ](?:{_ONES}))?|{'|'.join([*_UNITS][10:])}|oh[- ](?:{_ONES})"
_NOT_AN_HOUR = (
    r"(?![:.]?\d| ?%| (?:minutes?|hours?|more|of|people|days?|portions?|others?|dollars?|bucks?)\b)"
)


def _number(words: str) -> int:
    total = 0
    for word in re.split(r"[- ]", words.lower()):
        if word.isdigit():
            total += int(word)
        else:
            total += _UNITS.get(word, _TENS.get(word, 0))
    return total


def _dial(hour: str, minutes: int = 0) -> int:
    return (_number(hour) % 12 * 60 + minutes) % 720


def _money(match: re.Match[str]) -> int:
    return _number(match[1]) * 100 + (_number(match[2]) if match[2] else 0)


_RULES: tuple[tuple[Kind, str, Callable[[re.Match[str]], int]], ...] = (
    ("time", rf"\bhalf (?:past )?({_HOUR})\b", lambda m: _dial(m[1], 30)),
    ("time", rf"\b(?:a )?quarter past ({_HOUR})\b", lambda m: _dial(m[1], 15)),
    ("time", rf"\b(?:a )?quarter to ({_HOUR})\b", lambda m: _dial(m[1], -15)),
    ("time", r"\b(\d{1,2}):(\d{2})(?::\d{2})?\b", lambda m: _dial(m[1], int(m[2]))),
    ("money", r"\$ ?(\d+)(?:\.(\d{2}))?", _money),
    ("money", r"\b(\d+)\.(\d{2}) dollars?\b", _money),
    (
        "money",
        rf"\b((?:{_WORD})(?:[- ](?:{_ONES}))?|\d+) (?:dollars?|bucks?)"
        rf"(?: (?:and )?((?:{_WORD})(?:[- ](?:{_ONES}))?|\d+)(?: cents?)?)?\b",
        _money,
    ),
    ("time", r"\b(?:noon|midday|midnight)\b", lambda _: 0),
    ("time", rf"\b({_HOUR})(?: o'clock| ?[ap]\.?m\b)", lambda m: _dial(m[1])),
    (
        "time",
        rf"\b(?:at|by|until|till|before|after|from|since|around) ({_HOUR})[ -]({_MINUTE})\b"
        r"(?! (?:minutes?|dollars?|bucks?)\b)",
        lambda m: _dial(m[1], _number(m[2])),
    ),
    (
        "time",
        rf"\b(?:at|by|until|till|before|after|from|since|around) ({_HOUR})\b{_NOT_AN_HOUR}",
        lambda m: _dial(m[1]),
    ),
    ("number", rf"\b({'|'.join(_TENS)})[- ]({_ONES})\b", lambda m: _number(m[0])),
    ("number", rf"\b({_WORD}|\d+)\b", lambda m: _number(m[1])),
)
"""Tried in order; the words one rule takes are not read by a later one."""


def values_of(text: str) -> tuple[Value, ...]:
    """In the order they stand. "One" is mostly no number ("this one"), so it is left out."""
    left = text.lower().replace("\u2019", "'")
    found: list[Value] = []
    for kind, pattern, amount in _RULES:
        for match in re.finditer(pattern, left):
            if kind == "number" and match[0] in ("one", "zero"):
                continue
            found.append(Value(kind, amount(match), match[0], match.start()))
        left = re.sub(pattern, lambda match: ";" * len(match[0]), left)
    return tuple(sorted(found, key=lambda value: value.start))
