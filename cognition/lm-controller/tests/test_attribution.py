"""The attribution checks as pure functions (`pr-dialogue-b2-fact-recalls.md` §2, §3, §8.1).

Lines are the luna gate's turn-7 memory (`fixtures/luna_turn7_memory.json`, from
`live-gate-20261206-luna/alice.decisions.jsonl`): #284 states the code and the old place, #340 is the correction
("Same locker code"). Expected tokens and verdicts are literals worked by hand from §2 and §3, never computed by the
code under test.
"""

from __future__ import annotations

from mineworld_cognition.memory.attribution import (
    FactWords,
    anchored,
    missing,
    states,
    stop_words,
    uncovered,
    value_words,
)

CODE_LINE = (
    "Day 1 07:03: Vera Lindgren said to me: «Please remember this: my locker code is CSK-9106 and my bag is at the "
    "theatre.»"
)
"""#284."""
CORRECTION = (
    "Day 1 07:04: Vera Lindgren said to me: «Correction: my bag is now at the harbour, not the theatre. Same locker "
    "code.»"
)
"""#340."""
LAST = "Where is my bag now, and what is my locker code?"
WORDS = "Your bag is at the harbour, and your locker code is CSK-9106."


def _fact(fact: str, heard: str = LAST) -> FactWords:
    return FactWords.of(fact, value_words(heard))


def _supported(fact: str, line: str, words: str = WORDS, heard: str = LAST) -> bool:
    """C1 to C3 for one fact against one line, as `validate` applies them."""
    checked = _fact(fact, heard)
    return (
        anchored(checked, value_words(line))
        and states(checked, value_words(line))
        and states(checked, value_words(words))
    )


def test_value_words_drop_clitics_and_one_trailing_plural_s() -> None:
    assert value_words("Vera's keys") == ("vera", "key")
    assert value_words("I'd say we're sure you'll see I've done it, don't worry, I'm here") == (
        "i",
        "say",
        "we",
        "sure",
        "you",
        "see",
        "i",
        "done",
        "it",
        "don",
        "worry",
        "i",
        "here",
    )
    assert value_words("lockers glass bus 9s CSK-9106s") == (
        "locker",
        "glass",
        "bus",
        "9s",
        "csk",
        "9106s",
    )


def test_the_english_stop_list_holds_the_listed_classes_and_their_normalized_forms() -> None:
    stop = stop_words("en")
    for word in (
        "the",
        "your",
        "is",
        "at",
        "and",
        "same",
        "still",
        "now",
        "yes",
        "so",
        "doe",
        "your",
    ):
        assert word in stop, word
    for word in ("bag", "harbour", "locker", "code", "where", "what", "not"):
        assert word not in stop, word
    assert stop_words("en_GB") == stop and stop_words("zh_Hans") == stop, (
        "English until a locale has its own"
    )


def test_the_worked_turn_7_table() -> None:
    """§3's table: each fact against #284 and #340, and the words."""
    bag = _fact("Your bag is at the harbour")
    assert bag.terms == {"bag", "harbour"} and bag.values == {"harbour"}
    assert anchored(bag, value_words(CODE_LINE)) and not states(bag, value_words(CODE_LINE))
    assert _supported("Your bag is at the harbour", CORRECTION)

    code = _fact("Your locker code is CSK-9106")
    assert code.terms == {"locker", "code", "csk", "9106"} and code.values == {"csk", "9106"}
    assert _supported("Your locker code is CSK-9106", CODE_LINE)
    assert anchored(code, value_words(CORRECTION))
    assert missing(code, value_words(CORRECTION)) == ("9106", "csk"), (
        "Same locker code does not state it"
    )

    decoupled = _fact("Your code is CSK-9106")
    assert anchored(decoupled, value_words(CODE_LINE)) and states(decoupled, value_words(CODE_LINE))
    assert not states(decoupled, value_words("Your code is 1234.")), "C3: fact_not_said"
    assert uncovered(value_words("Your code is 1234."), value_words(LAST), ()) == ("1234",), "C4"


def test_a_confirmation_question_is_refused_on_a_mention_only_line() -> None:
    """M1: the question holds the value, so the fact has no value token left; C1 still needs a line that names it."""
    heard = "Is my bag at the harbour?"
    confirmed = _fact("Your bag is at the harbour", heard)
    assert confirmed.values == frozenset(), "no value token: only C1 can refuse it"
    mention = "Day 1 07:04: Vera Lindgren said to me: «Same locker code as before.»"
    assert not anchored(confirmed, value_words(mention))
    assert anchored(confirmed, value_words(CORRECTION))


def test_the_trigger_is_subtracted_but_never_its_digits() -> None:
    told_the_place = (
        "Day 1 07:04: Vera Lindgren said to me: «Correction: it is at the harbour now.»"
    )
    assert _supported("Your bag is at the harbour", told_the_place), (
        "bag was asked, so it is not required"
    )
    asked = "Is my code still CSK-9106?"
    assert _fact("Your code is CSK-9106", asked).values == {"9106"}, (
        "csk was heard; 9106 has a digit"
    )
    assert not _supported("Your code is CSK-9106", CORRECTION, "Yes, your code is CSK-9106.", asked)


def test_the_stop_list_is_applied_to_the_fact() -> None:
    assert _fact("Your bag is at the harbour").terms == {"bag", "harbour"}
    assert _supported("Yes, your bag is still at the harbour now", CORRECTION)


def test_a_plural_matches_its_singular_on_either_side() -> None:
    heard = "Where did I leave my things?"
    line = "Day 1 07:04: Vera Lindgren said to me: «I left my key at the harbour.»"
    assert _supported("Your keys are at the harbour", line, "Your keys are at the harbour.", heard)
    plural_line = "Day 1 07:04: Vera Lindgren said to me: «I left my keys at the harbour.»"
    assert _supported(
        "Your key is at the harbour", plural_line, "Your key is at the harbour.", heard
    )


def test_spelling_inflection_hyphenation_and_numbers_as_words_fail_closed() -> None:
    heard = "Do you remember?"
    cases = [
        ("Your bag is at the harbor", "my bag is at the harbour"),
        ("She bakes bread", "she baked bread"),
        ("I bought icecream", "I bought ice-cream"),
        ("The code is nine", "the code is 9"),
        ("We meet at 8:30", "we meet at half past eight"),
        ("We meet at half past eight", "we meet at 8:30"),
    ]
    for fact, said in cases:
        line = f"Day 1 07:04: Vera Lindgren said to me: «{said}»"
        assert not _supported(fact, line, fact, heard), (fact, said)


def test_c4_covers_every_spoken_number_not_heard() -> None:
    words = value_words("Your code is CSK-9106 and your box is 77.")
    assert uncovered(words, value_words(LAST), {"csk", "9106"}) == ("77",)
    assert uncovered(words, value_words("Is box 77 still mine?"), {"csk", "9106"}) == ()
    assert uncovered(words, value_words(LAST), {"csk", "9106", "77"}) == ()
    assert uncovered(value_words("Room 12, room 12."), (), ()) == ("12",), "each token once"
