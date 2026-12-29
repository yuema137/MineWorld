"""Short names: when "Grace" in what was said is the "Grace Liu" of a fact (#785).

The attribution checks compare tokens exactly (`memory.attribution`), so a fact that names a person in full fails
against words that call them by their first name. Before a fact is compared with a text, `ShortNames.shorten` writes
the full name in the fact as the text does, and only when the text can mean nobody else:

- **One bearer.** Exactly one of the people on the page has that first name, me included. Two people called Grace, or
  another "Grace Kim" in a line of the page, and the full name stays required.
- **The first name only.** "Liu" or "Ms Liu" alone does not stand for "Grace Liu".
- **Nothing else.** The text must name them: "you" and "she" do not. A name with a digit is never shortened, so the digit
  rule (C4 and its safety rule) sees what it saw before. Codes, places and things are compared as they were.

What counts is the page the answer was written from, not every name the seat ever learned: the decision log holds the
page, so a logged answer is judged again as it was. A second Grace whom the page does not show is therefore not seen.
"""

from __future__ import annotations

import re
from collections import Counter
from collections.abc import Iterable, Mapping
from dataclasses import dataclass, field

_NEXT_WORD = r"\s+([^\W\d_]{2,})"


@dataclass(frozen=True)
class ShortNames:
    """The people a first name alone names, by their full name as the page writes it."""

    full: tuple[str, ...] = field(default=())

    @staticmethod
    def of(people: Mapping[str, int], page: Iterable[str] = ()) -> ShortNames:
        """`people`: every person on the page by name, with how many bear it. `page`: its lines, read for others with
        the same first name."""
        bearers: Counter[str] = Counter()
        for name, count in people.items():
            if name.strip():
                bearers[_first(name).casefold()] += count
        lines = tuple(page)
        return ShortNames(
            tuple(
                name
                for name in people
                if len(name.split()) > 1
                and not any(character.isdigit() for character in name)
                and bearers[_first(name).casefold()] == 1
                and not any(_names_another(name, line) for line in lines)
            )
        )

    def shorten(self, fact: str, text: str) -> str:
        """`fact`, with each full name that `text` shortens written as `text` writes it."""
        for name in self.full:
            if _word(_first(name)).search(text) and not _names_another(name, text):
                full = _word(r"\s+".join(map(re.escape, name.split())), raw=True)
                fact = full.sub(lambda found: _first(found.group()), fact)
        return fact


def _first(name: str) -> str:
    return name.split()[0]


def _word(text: str, *, raw: bool = False) -> re.Pattern[str]:
    return re.compile(rf"\b{text if raw else re.escape(text)}\b", re.IGNORECASE)


def _names_another(name: str, text: str) -> bool:
    """Whether `text` holds the first name of `name` with another capitalised word after it: "Grace Kim"."""
    first, second = name.split()[:2]
    following = re.findall(rf"\b{re.escape(first)}{_NEXT_WORD}", text, re.IGNORECASE)
    return any(word[0].isupper() and word.casefold() != second.casefold() for word in following)
