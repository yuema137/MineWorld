"""RI-a: somebody a person knew before the world began, in that person's prompt (`ARC-400`).

The world discloses the tie in the holder's own `acquaintances` record, in the owner's words; the memory only
renders them. Expected lines are written by hand from the design's sentence table, never captured.

```text
T-12  the line under "People I know", before any fact names the person and after they talked; never "met on day 1",
      never "someone", whichever of the two was seeded first (M-17, M-18); no line at all until I know the name (#995)
T-15  no tie: the section is today's, whoever is present (M-21's half in cognition)
T-16  fifteen ties and somebody met in the world who is here: that person has a line (M-22)
```
"""

from __future__ import annotations

import pytest
from memory_fixtures import (
    ALICE,
    BOB,
    CAFE,
    CAROL,
    DAY,
    DEV,
    HOUR,
    INSTANCE,
    fact,
    named,
    seat_view,
    spoke,
)
from mineworld_sdk.wire.contract import Observation, PerceivedEvent, Wording
from mineworld_sdk.wire.ids import EntityId, EntityKey, JsonValue
from pydantic import ValidationError
from reporter_fixtures import dollar, settings
from reporter_harness import due

from mineworld_cognition.compress.stable import stable_facts
from mineworld_cognition.config import ControllerConfig
from mineworld_cognition.controller.consult_inputs import prepare
from mineworld_cognition.controller.prompt import build_request
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.situation import ties_of
from mineworld_cognition.memory.home import MemoryHome
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import Citation, StoreIdentity
from mineworld_cognition.memory.retention.selection import DEFAULT_CHOICE
from mineworld_cognition.memory.retrieve import RecallQuery, retrieve
from mineworld_cognition.memory.scopes.interface import SectionLine, Tie
from mineworld_cognition.memory.scopes.registry import ScopeRegistry
from mineworld_cognition.memory.scopes.stack import resolve_stack


def _words(person: EntityId, feeling: str = " I feel close to {0}.") -> dict[str, JsonValue]:
    return {
        "text": "I already knew {0} when day 1 began." + feeling,
        "refs": [{"entity": {"id": str(person), "as": "person"}}],
    }


def _tie(person: EntityId, feeling: str = " I feel close to {0}.") -> Tie:
    return Tie(entity=person, words=Wording.model_validate(_words(person, feeling)))


def _authored(event: int, person: EntityId) -> PerceivedEvent:
    """The genesis fact as its holder perceives it: the holder is the only participant."""
    base = fact(
        event,
        0,
        "acquaintance-authored",
        {"familiarity": 900, "regard": 600},
        subjects=[ALICE],
        participants=[ALICE],
        place=None,
        genesis=True,
    )
    return PerceivedEvent.model_validate(
        {**base.model_dump(mode="json"), "wording": _words(person)}
    )


def _known(facts: list[PerceivedEvent], query: RecallQuery) -> tuple[list[str], str]:
    """The lines under "People I know", and the whole memory section as the model reads it."""
    with seat_view() as store:
        ingest(store, facts, facts[-1].id)
        section = retrieve(store, query)
    return [line.text for line in section.lines if line.level == "L3"], section.render(
        for_model=True
    )


TALKS = [
    spoke(10, 2 * DAY + 9 * HOUR, BOB, ALICE, "Did you sleep?", CAFE),
    spoke(11, 2 * DAY + 9 * HOUR + 60, ALICE, BOB, "A little.", CAFE),
]
ON_DAY_3 = RecallQuery(at=2 * DAY + 10 * HOUR, counterparts=(BOB,), ties=(_tie(BOB),))


@pytest.mark.parametrize("bob_is_seeded_first", [True, False])
def test_a_spouse_is_somebody_i_already_knew_and_never_met_today(bob_is_seeded_first: bool) -> None:
    first, second = (named(1, BOB, "Bob"), _authored(2, BOB))
    if not bob_is_seeded_first:
        first, second = (_authored(1, BOB), named(2, BOB, "Bob"))
    lines, prompt = _known([first, second, *TALKS], ON_DAY_3)
    assert lines == [
        "Bob: I already knew Bob when day 1 began. I feel close to Bob. "
        "Last seen day 3, met 1 time, 2 exchanges."
    ]  # The one closed episode is day 1's, when Bob's name was given.
    assert "someone" not in prompt
    assert "met on day" not in prompt


def test_the_genesis_fact_is_not_a_second_and_frozen_telling_of_the_tie() -> None:
    # The first day, when the last day's lines reach back to genesis: the tie is told once, as it stands now.
    facts = [_authored(1, BOB), named(2, BOB, "Bob")]
    lines, prompt = _known(facts, RecallQuery(at=HOUR, ties=(_tie(BOB, ""),)))
    assert lines[0].startswith("Bob: I already knew Bob when day 1 began.")
    assert prompt.count("already knew") == 1
    assert "close" not in prompt and "someone" not in prompt


def test_a_tie_no_fact_involves_yet_shows_the_words_alone_and_cites_nothing() -> None:
    with seat_view() as store:
        NameBook.load(store).learn(BOB, "Bob")
        section = retrieve(store, RecallQuery(at=HOUR, ties=(_tie(BOB),)))
    (line,) = section.lines
    assert line.text == "Bob: I already knew Bob when day 1 began. I feel close to Bob."
    assert line.citation == Citation.of()
    assert line.render() == line.text


SHOP = EntityId("7300000000")


def test_whoever_has_no_name_yet_has_no_line_and_takes_no_place() -> None:
    # #995: a tie to a stranger, and a shop, which is a counterpart of every purchase and has no name to learn.
    sales = [
        fact(
            20 + n,
            (9 + n) * HOUR,
            "sold",
            {},
            subjects=[ALICE, SHOP],
            participants=[ALICE, SHOP],
            place=CAFE,
        )
        for n in range(3)
    ]
    named_later = named(40, BOB, "Bob")
    query = RecallQuery(at=20 * HOUR, counterparts=(BOB, SHOP), ties=(_tie(BOB),))
    with seat_view() as store:
        ingest(store, [named(1, CAROL, "Carol"), *sales], sales[-1].id)
        before = [line.text for line in retrieve(store, query).lines if line.level == "L3"]
        assert [fact.entity for fact in stable_facts(store, 1)] == [CAROL], (
            "the shop fills no place"
        )
        ingest(store, [named_later], named_later.id)
        after = [line.text for line in retrieve(store, query).lines if line.level == "L3"]
    assert [line.split(":")[0] for line in before] == ["Carol"]
    assert after[0].startswith("Bob: I already knew Bob when day 1 began. I feel close to Bob.")
    assert [line.split(":")[0] for line in after] == ["Bob", "Carol"]


def test_a_name_only_another_seat_of_the_home_knows_is_no_name_of_mine() -> None:
    # Every seat of a session shares one memory home (#1183 review).
    met = [
        spoke(10, 9 * HOUR, BOB, ALICE, "Tea?", CAFE),
        spoke(11, 9 * HOUR + 60, CAROL, ALICE, "Tea!", CAFE),
    ]
    carols_name = named(12, CAROL, "Carol")
    with MemoryHome.open(":memory:", INSTANCE) as home:
        alice, dev = (
            home.seat(StoreIdentity(world_instance=INSTANCE, seat=EntityKey(key), self_entity=me))
            for key, me in (("alice", ALICE), ("dev", DEV))
        )
        ingest(alice, met, met[-1].id)
        NameBook.load(dev).learn(BOB, "Bob")
        ingest(alice, [carols_name], carols_name.id)
        assert [fact.entity for fact in stable_facts(alice, 1)] == [CAROL], "Bob takes no place"
        lines = retrieve(alice, RecallQuery(at=10 * HOUR, counterparts=(BOB,))).lines
    assert [line.text.split(":")[0] for line in lines if line.level == "L3"] == ["Carol"]


def test_only_a_standing_tie_may_cite_nothing() -> None:
    assert SectionLine(level="L3", text="Bob: I know him.", citation=Citation.of()).render()
    with pytest.raises(ValidationError, match="cites at least one fact"):
        SectionLine(level="L0", text="Bob came in.", citation=Citation.of())


def test_somebody_here_has_a_line_however_many_ties_i_have() -> None:
    kin = [EntityId(str(7_200_000_000 + n)) for n in range(15)]
    facts = [
        *(named(1 + n, person, f"Relative Number {n:02d}") for n, person in enumerate(kin)),
        named(20, CAROL, "Carol"),
        spoke(30, 9 * HOUR, CAROL, ALICE, "New here?", CAFE),
    ]
    query = RecallQuery(
        at=10 * HOUR, counterparts=(CAROL,), ties=tuple(_tie(person) for person in kin)
    )
    lines, _ = _known(facts, query)
    assert lines[0].startswith("Carol: met on day 1"), "present, though met in the world"
    assert lines[1].startswith("Relative Number 00: I already knew"), "then the ties in order"
    assert 5 < len(lines) < 16, "the section's bytes still bound it"


def test_without_a_tie_the_section_is_in_its_usual_order() -> None:
    facts = [
        named(1, BOB, "Bob"),
        named(2, CAROL, "Carol"),
        spoke(10, 9 * HOUR, BOB, ALICE, "Tea?", CAFE),
        spoke(11, 9 * HOUR + 60, CAROL, ALICE, "Tea!", CAFE),
    ]
    absent, _ = _known(facts, RecallQuery(at=10 * HOUR))
    present, _ = _known(facts, RecallQuery(at=10 * HOUR, counterparts=(CAROL,)))
    assert present == absent
    assert [line.split(":")[0] for line in absent] == ["Bob", "Carol"]


def _observation(known: list[JsonValue], *, of_another: bool = False) -> Observation:
    """`dollar()` with an `acquaintances` record on the observer, or on somebody else."""
    observation = dollar()
    wanted = next(e for e in observation.entities if (e.id == observation.observer) != of_another)
    template = next(e for e in observation.entities if e.components).components[0]
    record = template.model_copy(
        update={"component_type": "acquaintances", "payload": {"known": known}}
    )
    entities = [
        e.model_copy(update={"components": [*e.components, record]}) if e.id == wanted.id else e
        for e in observation.entities
    ]
    return observation.model_copy(update={"entities": entities})


def _entry(person: EntityId, words: JsonValue = None) -> dict[str, JsonValue]:
    entry: dict[str, JsonValue] = {
        "counterpart": {"entity": str(person), "entity_type": "person"},
        "values": {"familiarity": 900, "regard": 600},
    }
    return entry if words is None else {**entry, "words": words}


def test_only_my_own_worded_entries_are_ties() -> None:
    known: list[JsonValue] = [_entry(CAROL), _entry(BOB, _words(BOB))]
    assert ties_of(_observation(known)) == (_tie(BOB),)
    assert ties_of(_observation(known, of_another=True)) == ()
    assert ties_of(dollar()) == ()


def test_an_entry_whose_words_do_not_read_is_left_out() -> None:
    broken: JsonValue = {"text": "I knew {1}.", "refs": []}
    assert ties_of(
        _observation([_entry(BOB, broken), "nonsense", _entry(CAROL, _words(CAROL))])
    ) == (_tie(CAROL),)


def _prompt(observation: Observation) -> str:
    """The whole prompt of one consult on `observation`, with Bob's name perceived."""
    with seat_view() as store:
        ingest(store, [named(1, BOB, "Bob")], named(1, BOB, "Bob").id)
        consult = prepare(
            seat=EntityKey("alice"),
            store=store,
            stack=resolve_stack(DEFAULT_CHOICE, ScopeRegistry.installed(), seat=EntityKey("alice")),
            controller=ControllerConfig(),
            fill_config=settings(),
            said_from=SaidFrom(),
            observation=observation,
            trigger=due(),
            heard_at=observation.at,
        ).consult
    request = build_request(
        consult.seat,
        consult.persona,
        consult.situation,
        consult.memory,
        consult.trigger,
        (),
        fillables=consult.fillables,
    )
    return "\n".join(message.text for message in request.messages)


def test_the_tie_reaches_the_prompt_and_a_world_without_one_keeps_its_prompt() -> None:
    told = _prompt(_observation([_entry(BOB, _words(BOB))]))
    assert "I already knew Bob when day 1 began. I feel close to Bob." in told
    # T-15: an acquaintance formed in the world adds nothing to what the model reads.
    assert _prompt(_observation([_entry(BOB)])) == _prompt(dollar())
