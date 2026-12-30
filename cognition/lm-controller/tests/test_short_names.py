"""A person named in full in a fact, and by first name in the words (#785): `memory.short_names` and its use by
`validate`. The first names, lines and verdicts are written by hand."""

from __future__ import annotations

import json

import pytest
from mineworld_sdk.wire.ids import EntityId, EventId, JsonValue
from test_fact_recalls import MESSAGE

from mineworld_cognition.controller.choice import SocialChoice
from mineworld_cognition.controller.parts_choice import PartsChoice, judged
from mineworld_cognition.controller.situation import Person, Situation
from mineworld_cognition.controller.validate import Fill, Say, Unattributed, validate
from mineworld_cognition.memory import short_names
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine
from mineworld_cognition.memory.short_names import ShortNames

GRACE = Person(label="Grace Liu", entity=EntityId("11"))
KIM = Person(label="Grace Kim", entity=EntityId("12"))
HEARD = "How is everyone?"
BUSY = "Day 1 07:19: Grace Liu said to me: «The bakery sold 350 loaves.»"
QUOTE = "The bakery sold 350 loaves"
FACT = "Grace Liu sold 350 loaves"


def _page(*lines: str, known: tuple[str, ...] = ()) -> MemorySection:
    cited = [
        SectionLine(level="L0", text=text, citation=Citation.of(EventId(str(340 + n))))
        for n, text in enumerate(lines)
    ]
    people = [
        SectionLine(
            level="L3", text=f"{name}: met on day 1.", citation=Citation.of(EventId(str(n)))
        )
        for n, name in enumerate(known, 1)
    ]
    return MemorySection(lines=(*people, *cited))


def _situation(*present: Person, me: str = "Alice Moreau") -> Situation:
    return Situation(
        me=me,
        place="Bakery",
        at=25912,
        present=present,
        talk_to=tuple(person.label for person in present),
        offers=(),
    )


def _outcome(
    words: str,
    *,
    fact: str = FACT,
    quote: str = QUOTE,
    situation: Situation | None = None,
    memory: MemorySection | None = None,
    heard: str = HEARD,
) -> str:
    """The recorded outcome of the one recall; a recall is kept exactly when it is supported."""
    situation = _situation(GRACE) if situation is None else situation
    said = validate(
        SocialChoice(
            act="say",
            to=situation.talk_to[0],
            words=words,
            offer=None,
            recalls=[{"fact": fact, "quote": quote}],
        ),
        situation,
        _page(BUSY) if memory is None else memory,
        heard=heard,
    )
    assert isinstance(said, Say), said
    assert bool(said.recalls) == (said.quoted[0].outcome == "resolved")
    return said.quoted[0].outcome


@pytest.mark.parametrize(
    "words",
    [
        "Grace sold 350 loaves.",
        "I heard Grace's bakery sold 350 loaves.",
        "I told Grace I know she sold 350 loaves.",
        "Grace Liu sold 350 loaves.",
        "I told Grace I'd heard she sold 350 loaves.",
        "Grace Liu's bakery, or Grace's, sold 350 loaves.",
    ],
)
def test_a_first_name_says_the_person_the_fact_names_in_full(words: str) -> None:
    assert _outcome(words) == "resolved"


def test_a_fact_in_full_is_held_by_a_line_with_the_first_name() -> None:
    """C2, against the line instead of the words."""
    line = "Day 1 07:19: Bob Achterberg said to me: «Grace sold 350 loaves.»"
    outcome = _outcome("Grace sold 350 loaves.", quote="Grace sold 350 loaves", memory=_page(line))
    assert outcome == "resolved"


@pytest.mark.parametrize(
    ("situation", "memory"),
    [
        (_situation(GRACE, KIM), _page(BUSY)),
        (_situation(GRACE, Person(label="Grace", entity=EntityId("13"))), _page(BUSY)),
        (_situation(GRACE, Person(label="Grace Liu (2)", entity=EntityId("14"))), _page(BUSY)),
        (_situation(GRACE, me="Grace Kim"), _page(BUSY)),
        (_situation(GRACE, me="Grace Liu"), _page(BUSY)),
        (_situation(GRACE), _page(BUSY, known=("Grace Liu", "Grace Kim"))),
        (_situation(GRACE), _page(BUSY, known=("Grace Liu", "Grace Liu"))),
        (_situation(GRACE), _page(BUSY, "Day 1 07:30: I saw Grace Kim in the park.")),
        (_situation(GRACE), _page(BUSY, "Day 1 07:30: I saw Grace K. in the park.")),
        (_situation(GRACE), _page(BUSY, "Day 1 07:30: I saw Grace Liu-Kim in the park.")),
        (_situation(GRACE, Person(label="Dr. Grace Kim", entity=EntityId("15"))), _page(BUSY)),
    ],
    ids=[
        *("here", "one-name", "same-name", "me", "me-same", "known", "known-same", "in-a-line"),
        *("initial-in-a-line", "double-in-a-line", "title"),
    ],
)
def test_two_people_with_one_first_name_are_not_one(
    situation: Situation, memory: MemorySection
) -> None:
    assert _outcome("Grace sold 350 loaves.", situation=situation, memory=memory) == "fact_not_said"
    assert _outcome("Grace Liu sold 350 loaves.", situation=situation, memory=memory) == "resolved"


@pytest.mark.parametrize(
    "words",
    [
        "Grace Kim sold 350 loaves.",
        "Grace K. sold 350 loaves.",
        "Grace O'Neil sold 350 loaves.",
        "Grace O\u2019Neil sold 350 loaves.",
        "Grace-Kim sold 350 loaves.",
        "Grace's Diner sold 350 loaves.",
        "Grace\u2019s Diner sold 350 loaves.",
        "By the grace of God, 350 loaves sold.",
        "Liu sold 350 loaves.",
        "You sold 350 loaves.",
        "Gracefully, 350 loaves sold.",
    ],
)
def test_words_that_do_not_name_the_person_do_not_say_the_fact(words: str) -> None:
    assert _outcome(words) == "fact_not_said"


def test_one_person_here_known_and_speaking_is_one() -> None:
    page = _page(BUSY, known=("Grace Liu",)).model_copy(update={"speaker": "Grace Liu"})
    assert _outcome("Grace sold 350 loaves.", memory=page) == "resolved"


def test_the_speaker_counts_though_the_page_holds_them_nowhere_else() -> None:
    page = _page(BUSY).model_copy(update={"speaker": "Grace Kim"})
    assert _outcome("Grace sold 350 loaves.", memory=page) == "fact_not_said"


def test_what_belongs_to_the_person_names_nobody_else() -> None:
    page = _page(BUSY, "Day 1 07:30: I saw Grace Liu's bakery.")
    assert _outcome("Grace sold 350 loaves.", memory=page) == "resolved"


def test_a_line_the_page_cut_within_the_surname_names_nobody_else() -> None:
    page = _page(BUSY, "Day 1 07:30: Bob Achterberg said to me: «Is it Grace L\u2026»")
    assert _outcome("Grace sold 350 loaves.", memory=page) == "resolved"
    page = _page(BUSY, "Day 1 07:30: Bob Achterberg said to me: «Is it Grace K\u2026»")
    assert _outcome("Grace sold 350 loaves.", memory=page) == "fact_not_said"


def test_another_person_in_the_words_heard_counts() -> None:
    assert _outcome("Grace sold 350 loaves.", heard="Grace Kim was here.") == "fact_not_said"


def test_a_first_name_that_is_a_stop_word_is_never_short() -> None:
    will = _situation(Person(label="Will Stone", entity=EntityId("16")))
    line = _page("Day 1 07:19: Will Stone said to me: «The bakery sold 350 loaves.»")
    for words, outcome in {
        "I will say 350 loaves were sold.": "fact_not_said",
        "Will sold 350 loaves.": "fact_not_said",
        "Will Stone sold 350 loaves.": "resolved",
    }.items():
        fact = "Will Stone sold 350 loaves"
        assert _outcome(words, fact=fact, situation=will, memory=line) == outcome


def test_a_person_of_one_name_has_no_shorter_one() -> None:
    assert ShortNames.of({"Bob": 1, "": 1, "Dr": 1}, ["Bob sold bread."]).full == ()


def test_only_a_person_on_the_page_has_a_short_name() -> None:
    line = "Day 1 07:19: Bob Achterberg said to me: «Harbour Lane has 350 lamps.»"
    outcome = _outcome(
        "The Harbour has 350 lamps.",
        fact="Harbour Lane has 350 lamps",
        quote="Harbour Lane has 350 lamps",
        memory=_page(line),
    )
    assert outcome == "fact_not_said"


def test_a_wrong_number_beside_a_first_name_is_still_wrong() -> None:
    assert _outcome("Grace sold 530 loaves.") == "fact_not_said"
    assert _outcome("Grace sold 530 loaves.", fact="Grace Liu sold 530 loaves") == "value_missing"


def test_a_name_with_a_digit_is_never_shortened() -> None:
    names = ShortNames.of({"Unit 7": 1, "Grace Liu": 1})
    assert names.shorten("Unit 7 met Grace Liu", "Unit met Grace") == "Unit 7 met Grace"


def _answer(text: str, *recalls: dict[str, JsonValue], words: str = "") -> PartsChoice:
    return PartsChoice(
        talk="say" if words else "none",
        to="Grace Liu" if words else None,
        words=words,
        act="fill",
        recalls=list(recalls),
        fill=json.loads(json.dumps({"offer": "F1", "message": {"text": text}})),
    )


def test_a_published_text_with_a_first_name_and_a_right_number_stands() -> None:
    """The act the issue saw handed back: the number was right, and its recall failed for the name alone. A wrong
    number is refused as before."""
    recall: dict[str, JsonValue] = {"fact": FACT, "quote": QUOTE}

    def halves(text: str, words: str = "") -> tuple[object, object]:
        return judged(
            _answer(text, recall, words=words),
            _situation(GRACE),
            _page(BUSY),
            (MESSAGE,),
            heard=HEARD,
            locale="en",
        )

    assert isinstance(halves("Grace sold 350 loaves.")[1], Fill)
    words, beside = halves("Grace sold 350 loaves.", words="Grace, you sold 350 loaves!")
    assert isinstance(beside, Fill) and beside.recalls == ("[#340]",)
    assert isinstance(words, Say) and words.recalls == ("[#340]",), "the fact is the words' as well"
    wrong = halves("Grace sold 530 loaves.")[1]
    assert isinstance(wrong, Unattributed) and wrong.unsafe


def test_another_world_and_another_language_bring_their_own_names_and_words(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Nobody of a bundled world, and a language with titles and single letters of its own: both are data."""
    monkeypatch.setitem(short_names.TITLES, "nb", frozenset({"fru", "doktor"}))
    monkeypatch.setitem(short_names.NO_SURNAMES, "nb", frozenset({"I", "Å"}))
    fact = "Solveig Brekke mended 12 nets"
    seen = {"Fru Solveig Brekke": 1, "Doktor Torvald Nygaard": 1}
    names = ShortNames.of(seen, ["I går kom Torvald I regnet."], "nb-NO")
    assert names.shorten(fact, "Solveig Å mended 12 nets") == "Solveig mended 12 nets"
    # a second Solveig, known only by a title of that language, keeps the full name required
    assert (
        ShortNames.of({**seen, "Doktor Solveig Aune": 1}, (), "nb-NO").shorten(fact, "Solveig")
        == fact
    )
    # English knows neither the title nor the letter
    assert ShortNames.of(seen).shorten(fact, "Solveig mended 12 nets") == fact
    assert ShortNames.of({"Solveig Brekke": 1}).shorten(fact, "Solveig Å mended 12 nets") == fact
