"""Short names: when "Grace" in what was said is the "Grace Liu" of a fact (#785).

The attribution checks compare tokens exactly (`memory.attribution`), so a fact that names a person in full fails
against words that call them by their first name. Before a fact is compared with a text, `ShortNames.shorten` writes
the full name in the fact as the text does, and only when neither the page nor the text names another person so:

- **One bearer.** Exactly one of the people on the page has that first name, me included and titles aside ("Dr Grace
  Kim" is a Grace). Two people called Grace, or another "Grace Kim", "Grace K.", "Grace O'Neil", "Grace-Kim" or "Grace's
  Diner" in a line of the page, in the words heard or in the text, and the full name stays required.
- **The first name only,** with a capital. "Liu" or "Ms Liu" alone does not stand for "Grace Liu". A first name that is
  also a stop word ("Will", "May") is never a short name: the checks drop such a word, so nothing of the name would be
  required.
- **Nothing else.** The text must name them: "you" and "she" do not. A name with a digit is never shortened, so the digit
  rule (C4 and its safety rule) sees what it saw before. Codes, places and things are compared as they were.

What counts is the page the answer was written from, not every name the seat ever learned: the decision log holds the
page, so a logged answer is judged again as it was.

**Not seen,** so taken for the one Grace: a second Grace whom the page does not show; one written in lower case
("grace kim"), with the surname first ("Kim, Grace"), or by the initial "A" or "I"; and one named without a surname
("the other Grace").
"""

from __future__ import annotations

import re
from collections import Counter
from collections.abc import Iterable, Mapping
from dataclasses import dataclass, field

from mineworld_cognition.memory.attribution import (
    DEFAULT_LOCALE,
    by_locale,
    stop_words,
    value_words,
)

TITLES: dict[str, frozenset[str]] = {
    "en": frozenset({"mr", "mrs", "ms", "miss", "mx", "dr", "prof", "professor"})
}
"""By language: what may stand before a first name, without its point and in lower case: no part of the name."""

NO_SURNAMES: dict[str, frozenset[str]] = {"en": frozenset({"I", "A"})}
"""By language: words of one capital letter that may follow a name and are no initial of a surname."""

_NEXT_WORD = r"(?:'s)?(?:\s+|-)([^\W\d_]+(?:['-][^\W\d_]+)*)(\u2026|\.\.\.)?"
"""The word after a first name, joined to it or not, and the mark the page leaves where it cut a line."""


@dataclass(frozen=True)
class ShortNames:
    """The people a first name alone names, by their full name as the page writes it."""

    full: tuple[str, ...] = field(default=())
    no_surnames: frozenset[str] = field(default=NO_SURNAMES[DEFAULT_LOCALE])

    @staticmethod
    def of(
        people: Mapping[str, int], page: Iterable[str] = (), locale: str = DEFAULT_LOCALE
    ) -> ShortNames:
        """`people`: every person on the page by name, with how many bear it. `page`: its lines and the words heard,
        read for others with the same first name. `locale`: whose stop words the checks drop, and whose titles and
        single letters are no part of a name."""
        bearers: Counter[str] = Counter()
        untitled = {name: _untitled(name, by_locale(TITLES, locale)) for name in people}
        for name, count in people.items():
            if untitled[name]:
                bearers[_first(untitled[name]).casefold()] += count
        lines = tuple(page)
        dropped = stop_words(locale)
        no_surnames = by_locale(NO_SURNAMES, locale)
        return ShortNames(
            tuple(
                name
                for name in dict.fromkeys(untitled.values())
                if len(name.split()) > 1
                and not dropped.issuperset(value_words(_first(name)))
                and not any(character.isdigit() for character in name)
                and bearers[_first(name).casefold()] == 1
                and not any(_names_another(name, line, no_surnames) for line in lines)
            ),
            no_surnames,
        )

    def shorten(self, fact: str, text: str) -> str:
        """`fact`, with each full name that `text` shortens written as `text` writes it."""
        for name in self.full:
            called = any(found[0].isupper() for found in _word(_first(name)).findall(text))
            if called and not _names_another(name, text, self.no_surnames):
                full = _word(r"\s+".join(map(re.escape, name.split())), raw=True)
                fact = full.sub(lambda found: _first(found.group()), fact)
        return fact


def _first(name: str) -> str:
    return name.split()[0]


def _untitled(name: str, titles: frozenset[str]) -> str:
    words = name.split()
    while words and words[0].rstrip(".").casefold() in titles:
        words = words[1:]
    return " ".join(words)


def _word(text: str, *, raw: bool = False) -> re.Pattern[str]:
    return re.compile(rf"\b{text if raw else re.escape(text)}\b", re.IGNORECASE)


def _names_another(name: str, text: str, no_surnames: frozenset[str]) -> bool:
    """Whether `text` holds the first name of `name` with another capitalised word after it: "Grace Kim"."""
    first, second = name.replace("\u2019", "'").split()[:2]
    own = second.casefold()
    following = re.findall(
        rf"\b{re.escape(first)}{_NEXT_WORD}", text.replace("\u2019", "'"), re.IGNORECASE
    )
    return any(
        word[0].isupper()
        and word.split("'")[0] not in no_surnames
        and word.casefold().removesuffix("'s") != own
        and not (cut and own.startswith(word.casefold()))
        for word, cut in following
    )
