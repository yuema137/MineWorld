"""Attribution: whether a memory line states a fact, and whether the words said state it (`pr-dialogue-b2-fact-recalls.md`).

A recall is `{"fact": ..., "quote": ...}`: one fact the answer states, and words copied from the memory line that states
it. The controller resolves the quote to a line (`MemorySection.quoted`, or `trace` through a line of mine) and checks,
with token sets from one function, `value_words`:

- **C1, anchoring:** the fact's non-stop tokens (`FactWords.terms`, question words included) and the line share at
  least one token (`anchored`).
- **C2, the line holds the value:** every *value token* of the fact (`FactWords.values`: a token with a digit, or one
  not among the words the person was just told) is in the line (`states`).
- **C3, the fact was said:** every value token is in the words said (`states`, against the words).
- **C4, every spoken number is covered:** every digit-bearing token of the words said that is not among the words
  heard is a value token of some supported fact (`uncovered`).

Normalization is deliberately small and symmetric (§2): `normal_words`, then the clitic fragments are dropped and one
trailing plural `s` is removed from a token of four or more letters without a digit. Spelling variants, inflection
beyond that `s`, hyphen and space variants, and numbers written as words are not normalized: they fail closed, so a
value must be said as it is remembered. A person's name is the one exception, and it is made before these functions:
`memory.short_names` writes "Grace Liu" in the fact as "Grace" where the text does and only one Grace is known (#785).

The functions are pure and know nothing of prompts, seats or models; `controller/validate.py` applies them to an
answer. They are also the shared piece for MA-4's quote-anchored beliefs (`research-use/memory-architecture.md`):
C1 and C2 are "the value is in the cited line".
"""

from __future__ import annotations

from collections.abc import Iterable, Mapping, Sequence
from dataclasses import dataclass

from mineworld_cognition.memory.retrieve import normal_words

CLITICS: frozenset[str] = frozenset({"s", "t", "d", "ll", "re", "ve", "m"})
"""What "Vera's", "don't", "I'd", "we'll", "we're", "I've" and "I'm" leave after `normal_words` splits them: no
value, so dropped (§2 step 2)."""

PLURAL_MIN_LETTERS = 4
"""The shortest token whose one trailing `s` is removed (§2 step 3): "keys" → "key", never "is" or "bus"."""

_ENGLISH_STOP = (
    # articles
    "a an the "
    # personal and possessive pronouns
    "i me my mine myself you your yours yourself yourselves he him his himself she her hers herself it its itself "
    "we us our ours ourselves they them their theirs themselves "
    # auxiliaries and copulas, with the negated stems a clitic split leaves ("don't" → "don")
    "be am is are was were been being have has had having do does did done will would shall should can could may "
    "might must don doesn didn isn aren wasn weren haven hasn hadn won wouldn shan shouldn couldn mightn mustn "
    # prepositions
    "about above across after against along among around at before behind below beneath beside between beyond by "
    "down during except for from in inside into like near of off on onto out outside over past since through "
    "throughout till to toward towards under underneath until up upon with within without "
    # conjunctions
    "and or but nor yet because although though if unless while whereas as than that whether "
    # discourse words
    "now still same again yes no just also here there then so"
)

STOP_WORDS: dict[str, frozenset[str]] = {"en": frozenset(_ENGLISH_STOP.split())}
"""The closed stop lists by locale (§2, Q4): English only for now. Reviewed as a list."""

DEFAULT_LOCALE = "en"


def value_words(text: str) -> tuple[str, ...]:
    """`text` as the tokens every check compares (§2), in order: `normal_words` (NFKC, case-folded, `\\w+` runs),
    the clitic fragments dropped, and one trailing plural `s` removed from a token of `PLURAL_MIN_LETTERS` or more
    letters, with no digit, not ending in `ss`."""
    return tuple(_singular(token) for token in normal_words(text).split() if token not in CLITICS)


def _singular(token: str) -> str:
    if (
        len(token) >= PLURAL_MIN_LETTERS
        and token.endswith("s")
        and not token.endswith("ss")
        and not has_digit(token)
    ):
        return token[:-1]
    return token


def has_digit(token: str) -> bool:
    return any(character.isdigit() for character in token)


def by_locale(words: Mapping[str, frozenset[str]], locale: str) -> frozenset[str]:
    """The list of `locale`'s language part; English when the language has none yet."""
    return words.get(locale.replace("-", "_").split("_", 1)[0].casefold(), words[DEFAULT_LOCALE])


def stop_words(locale: str) -> frozenset[str]:
    """The stop list of a seat's `locale` (its language part), normalized the way every token is, so that a listed
    word and the token it becomes ("does" → "doe") are both stopped. English when the locale has none yet."""
    words = by_locale(STOP_WORDS, locale)
    return words | frozenset(token for word in words for token in value_words(word))


@dataclass(frozen=True)
class FactWords:
    """One fact as the checks read it: `terms`, its tokens without stop words (`F`), and `values`, the terms that
    carry a digit or that the person was not just told (§3, the value tokens)."""

    terms: frozenset[str]
    values: frozenset[str]

    @staticmethod
    def of(fact: str, heard: Iterable[str], locale: str = DEFAULT_LOCALE) -> FactWords:
        """`heard` is `value_words` of the words that triggered the answer. Subtracting them only decides which
        tokens must be present beyond C1; a digit-bearing token is a value even when it was heard."""
        stop = stop_words(locale)
        told = frozenset(heard)
        terms = frozenset(token for token in value_words(fact) if token not in stop)
        values = frozenset(token for token in terms if has_digit(token) or token not in told)
        return FactWords(terms=terms, values=values)

    def digit_values(self) -> tuple[str, ...]:
        """The value tokens with a digit, sorted: what the safety rule (§5) refuses to speak unsupported."""
        return tuple(sorted(token for token in self.values if has_digit(token)))


def anchored(fact: FactWords, line: Iterable[str]) -> bool:
    """C1: the line shares at least one non-stop token with the fact."""
    return not fact.terms.isdisjoint(line)


def missing(fact: FactWords, words: Iterable[str]) -> tuple[str, ...]:
    """The fact's value tokens not among `words`, sorted. Empty means C2 holds against a line's `value_words`, or
    C3 against the words said."""
    have = frozenset(words)
    return tuple(sorted(token for token in fact.values if token not in have))


def states(fact: FactWords, words: Iterable[str]) -> bool:
    """C2 (against a line) or C3 (against the words said): every value token of the fact is present."""
    return not missing(fact, words)


def uncovered(
    words: Sequence[str], heard: Iterable[str], covered: Iterable[str]
) -> tuple[str, ...]:
    """C4: the digit-bearing tokens of the words said (`value_words`), in order and once each, that were not heard
    and are not a value token of a supported fact (`covered`). Empty means C4 holds."""
    exempt = frozenset(heard) | frozenset(covered)
    found: dict[str, None] = {}
    for token in words:
        if has_digit(token) and token not in exempt:
            found.setdefault(token, None)
    return tuple(found)
