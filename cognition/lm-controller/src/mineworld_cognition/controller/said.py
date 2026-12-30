"""What the words of an act may not hold: an internal identifier, and the name of nobody (`pr-spoken-claims.md` §3).

Everything else a person says is said as written, true or not: a wrong price or a misremembered hour is the listener's to
doubt and the `claims` report's to count, never a refusal.

The name check is a content guard in the sense of `ENGINEERING_RULES.md` §23.2: declared, switched by `[controller]
name_check`, and counted (`Counters.unsaid_names`). It looks for a run of capitalised words inside a sentence none of
which stands anywhere in what the person was shown. So it misses a name that opens a sentence or is written small, and a
known name used for the wrong person. The rule is English; a language without a rule is not checked.
"""

from __future__ import annotations

import re
import unicodedata

from mineworld_cognition.controller.situation import Situation


def _plain(word: str) -> str:
    """Without its case, accents, possessive and plural s: "Café's" and "cafes" are one word."""
    bare = "".join(
        letter
        for letter in unicodedata.normalize("NFKD", re.split("['\u2019]", word)[0])
        if not unicodedata.combining(letter)
    ).casefold()
    return bare[:-1] if len(bare) > 3 and bare.endswith("s") else bare


def _plain_words(words: str) -> frozenset[str]:
    return frozenset(_plain(word) for word in words.split())


_CAPITALISED: dict[str, frozenset[str]] = {
    "en": _plain_words(
        "monday tuesday wednesday thursday friday saturday sunday january february march april may june july august"
        " september october november december christmas easter halloween english french italian spanish german"
        " chinese japanese american british european god lord ok okay mum mom dad granny grandma grandpa sir madam"
    )
}
"""Words written with a capital that name no person and no place of the world, by language."""
_TITLES = _plain_words("mr mrs ms miss dr sir madam the")
"""Beside an invented name these are no evidence that it is known, although a prompt may hold them."""
_CONTROLLER_ACTS = frozenset({"walk-to", "walk-step", "end-conversation", "sleep-until"})
"""The act identifiers the Controller sends without listing them as an offer."""
_WORD = re.compile(r"[^\W\d_]+(?:['\u2019][^\W\d_]+)?")
_BREAKS = '.!?…:;\n"“”«»*(\u2014\u2013'
"""After one of these a capital may only open a sentence or a quotation, so it says nothing."""


SPEECH_RULE = "record-1"
"""The rule a decision's words were judged by, as its log says it. A log without one was written when a line could be
refused for its citations (before `pr-spoken-claims.md`): what people say in the two is not comparable (§8)."""


def checks_names(locale: str) -> bool:
    """Whether the name check has a rule for the seat's language."""
    return _language(locale) in _CAPITALISED


def identifier_in(words: str, situation: Situation, heard: str = "") -> str | None:
    """The first internal identifier in `words`: an act's id that is no plain word, or a place's tag path; or what
    a listed place has in its brackets, which stands there for the eye only, unless a place bears it in its name. One that
    stands in wording the person was given (a ballot's text, an offer's detail, the line just `heard`) may be said."""
    acts = _CONTROLLER_ACTS | {str(offer.action_type) for offer in situation.offers}
    given = "\n".join(
        [heard, *situation.governance, *(offer.detail or "" for offer in situation.offers)]
    ).casefold()
    labels = (
        situation.place,
        *(text for place in situation.places for text in (place.label, place.kind)),
    )
    said = words.casefold()
    for identifier in sorted(
        {act for act in acts if "-" in act} | {label for label in labels if _tag_path(label)}
    ):
        if re.search(rf"(?<![\w-]){re.escape(identifier.casefold())}(?![\w-])", said) and (
            identifier.casefold() not in given
        ):
            return identifier
    named = "\n".join(
        [given, situation.place, *(place.label for place in situation.places)]
    ).casefold()
    brackets = {f"({place.kind})" for place in situation.places if place.kind}
    brackets |= {place.beside for place in situation.places if place.uses}
    for beside in sorted(brackets):
        if beside.casefold() in said and beside.casefold() not in named:
            return beside
    return None


def invented_name(words: str, shown: str, locale: str) -> str | None:
    """The first of `invented_names`, or `None`."""
    return next(iter(invented_names(words, shown, locale)), None)


def invented_names(words: str, shown: str, locale: str) -> list[str]:
    """Each run of capitalised words inside a sentence of which `shown` holds none. `shown` is the whole request without
    its re-asks: a re-ask repeats the refused answer, and would make its name a known one."""
    ordinary = _CAPITALISED.get(_language(locale))
    if ordinary is None:
        return []
    found: list[str] = []
    known: set[str] | None = None
    for run in _runs(words):
        telling = [word for word in run if _plain(word) not in _TITLES]
        if not telling or any(_plain(word) in ordinary for word in telling):
            continue
        if known is None:
            known = {_plain(match[0]) for match in _WORD.finditer(shown)}
        if known.isdisjoint(_plain(word) for word in telling):
            found.append(" ".join(run))
    return found


def unknown_words(name: str, known: str) -> list[str]:
    """The words of `name` that `known` holds in no form, without its titles."""
    held = {_plain(match[0]) for match in _WORD.finditer(known)} | _TITLES
    return [match[0] for match in _WORD.finditer(name) if _plain(match[0]) not in held]


def _runs(words: str) -> list[list[str]]:
    """Each run of capitalised words that stand side by side, without the ones that open a sentence."""
    runs: list[list[str]] = []
    end = -1
    for match in _WORD.finditer(words):
        word, before = match[0], words[: match.start()].rstrip(" ")
        opens = not before or before[-1] in _BREAKS
        name = word[0].isupper() and len(word) > 1 and not word.isupper()
        if not name or opens or word.split("\u2019")[0].split("'")[0] == "I":
            continue
        if runs and words[end : match.start()] in (" ", "-"):
            runs[-1].append(word)
        else:
            runs.append([word])
        end = match.end()
    return runs


def _tag_path(label: str) -> bool:
    return re.fullmatch(r"[a-z0-9-]+(?:/[a-z0-9-]+)+", label) is not None


def _language(locale: str) -> str:
    return locale.replace("-", "_").split("_", 1)[0].casefold()
