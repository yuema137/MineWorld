"""The section "What I did and know" (`ARC-405`; `person-memory.md` §3.4, T-13): what the world keeps of what a
person perceived, as the pages of a consult show it. The rows are written by hand in the shape `recollection`
discloses, with the sentences economy, governance and consumption give them; so are the expected lines.
"""

from __future__ import annotations

from collections.abc import Iterator

import pytest
from memory_fixtures import INSTANCE, seat_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, JsonValue

from mineworld_cognition.controller.recollection import (
    HEADER,
    RESERVED,
    SECTION_BYTES,
    with_recollection,
)
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import Citation, StoreIdentity
from mineworld_cognition.memory.retrieve import SECTION_BYTES as MEMORY_BYTES
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.memory.scopes.interface import SectionLine

ANN = EntityId("11")
MART = EntityId("4")
BREAD, COFFEE = "60", "61"
DAY = 86_400
NINE = 9 * 3_600
EMPTY = MemorySection(lines=())

type Row = dict[str, JsonValue]
type Rows = list[Row]


def money(amount: int) -> JsonValue:
    return {"amount": {"value": amount, "unit": "money"}}


def row(
    subject: JsonValue,
    slot: str,
    at: int,
    cite: int,
    text: str,
    *refs: JsonValue,
    **more: JsonValue,
) -> Row:
    return {
        "subject": subject,
        "slot": slot,
        "value": 1,
        "source": "witnessed",
        "first_at": at,
        "last_at": at,
        "days": 1,
        "cites": [str(cite), str(cite)],
        "lasting": False,
        "newest_only": False,
        "wording": {"text": text, "refs": list(refs)},
        **more,
    }


def saw(item: str, cite: int, at: int = NINE) -> Row:
    at_mart: JsonValue = {"entity": {"id": str(MART), "as": "place"}}
    text = "I saw {0} for {1} at {2}."
    return row(
        {"entity": item}, "economy.price-at", at, cite, text, {"kind": item}, money(267), at_mart
    )


def bought(item: str, cite: int, at: int = NINE) -> Row:
    text = "I bought {0} for {1}."
    refs: list[JsonValue] = [{"kind": item}, money(267)]
    return row({"entity": item}, "economy.i-bought", at, cite, text, *refs, source="mine")


def ate(item: str, cite: int, at: int) -> Row:
    mine: Row = {"source": "mine", "newest_only": True}
    return row(
        {"entity": item}, "consumption.i-ate", at, cite, "I ate {0}.", {"kind": item}, **mine
    )


def voted(ballot: int, cite: int, at: int = NINE) -> Row:
    subject: JsonValue = {"named": {"kind": "ballot", "id": str(ballot)}}
    text = f"I voted yes on ballot {ballot}."
    return row(subject, "governance.my-vote", at, cite, text, source="mine", lasting=True)


def thing(number: int, *, source: str = "witnessed") -> Row:
    """A row about something that is not here. Its line is shorter than a price's, so where these fill a part no
    price fits in what is left."""
    subject: JsonValue = {"named": {"kind": "thing", "id": f"far-{number}"}}
    text = f"I heard of far thing {number:03}."
    return row(subject, "teller.seen", NINE + number * 60, 500 + number, text, source=source)


def _entity(entity: EntityId, kind: str, component: str, payload: JsonValue) -> JsonValue:
    """An entity with one component; none when its payload is `None`."""
    record: JsonValue = {
        "component_type": component,
        "schema_version": 1,
        "entity": str(entity),
        "payload": payload,
    }
    return {
        "id": str(entity),
        "entity_type": kind,
        "location": None,
        "tags": [],
        "components": [] if payload is None else [record],
    }


def observation(rows: Rows | None, *, bread_here: bool = True) -> Observation:
    bread: JsonValue = {"entity": BREAD, "entity_type": "item"}
    coffee: JsonValue = {"entity": COFFEE, "entity_type": "item"}
    catalogue: JsonValue = {
        "kinds": [{"item": bread, "name": "bread"}, {"item": coffee, "name": "coffee"}]
    }
    own: JsonValue = None if rows is None else {"rows": list(rows)}
    offer: JsonValue = {
        "action_type": "buy",
        "target": None,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": False,
        },
        "payload": {"item": bread, "price": 267},
        "wording": {"text": "buy one {0}", "refs": [{"kind": BREAD}]},
    }
    return Observation.model_validate(
        {
            "observer": str(ANN),
            "at": 40 * DAY,
            "self_location": None,
            "entities": [
                _entity(ANN, "person", "recollection", own),
                _entity(MART, "place", "item-catalogue", catalogue),
            ],
            "relations": [],
            "events": [],
            "affordances": [offer] if bread_here else [],
        }
    )


@pytest.fixture(name="names", scope="module")
def _names() -> Iterator[NameBook]:
    identity = StoreIdentity(world_instance=INSTANCE, seat=EntityKey("ann"), self_entity=ANN)
    with seat_view(identity) as store:
        names = NameBook.load(store)
        names.learn(MART, "the mart")
        names.learn_unit("money", "$", 2)
        yield names


def shown(
    names: NameBook,
    rows: Rows | None,
    *,
    words: str = "",
    memory: MemorySection = EMPTY,
    bread_here: bool = True,
) -> list[str]:
    section = with_recollection(memory, observation(rows, bread_here=bread_here), names, words)
    text = section.render(for_model=True)
    return text.partition(HEADER + "\n")[2].splitlines()


def test_a_person_is_shown_what_they_did_and_saw_newest_first(names: NameBook) -> None:
    """The day, the sentence its owner gave it, and names in place of references."""
    assert shown(
        names, [voted(1, 90), saw(COFFEE, 100, at=2 * DAY + NINE), bought(BREAD, 95, at=DAY)]
    ) == [
        "Day 3 09:00: I saw coffee for $2.67 at the mart.",
        "Day 2 00:00: I bought bread for $2.67.",
        "Day 1 09:00: I voted yes on ballot 1.",
    ]


def test_without_rows_the_page_is_the_one_it_was(names: NameBook) -> None:
    """Mutant: the heading is added although there is nothing under it."""
    line = SectionLine(level="L3", text="Ben is a friend.", citation=Citation.of(EventId("7")))
    memory = MemorySection(lines=(line,))
    nothing: list[Rows | None] = [None, []]
    for rows in nothing:
        assert with_recollection(memory, observation(rows), names, "bread") == memory


def test_one_fact_is_one_line_and_my_own_act_is_the_one_shown(names: NameBook) -> None:
    assert shown(names, [saw(BREAD, 95), bought(BREAD, 95)]) == [
        "Day 1 09:00: I bought bread for $2.67."
    ]
    # Two facts are two lines.
    assert len(shown(names, [saw(BREAD, 96), bought(BREAD, 95)])) == 2


def test_of_what_i_ate_only_the_last_is_shown(names: NameBook) -> None:
    rows = [ate(BREAD, 95, NINE), ate(COFFEE, 97, DAY + NINE)]
    assert shown(names, rows) == ["Day 2 09:00: I ate coffee."]


def test_a_fact_shown_as_a_line_of_its_own_is_not_shown_twice(names: NameBook) -> None:
    """A line that stands for several facts is a summary, and does not hide the row."""
    alone = SectionLine(level="L0", text="I paid $2.67.", citation=Citation.of(EventId("95")))
    summary = SectionLine(
        level="L2", text="A morning out.", citation=Citation.span(EventId("90"), EventId("99"))
    )
    rows = [bought(BREAD, 95)]
    assert shown(names, rows, memory=MemorySection(lines=(alone,))) == []
    assert len(shown(names, rows, memory=MemorySection(lines=(summary,)))) == 1


def test_what_is_here_has_room_of_its_own_and_so_have_i(names: NameBook) -> None:
    """Forty of my own rows and forty of what is not here: the price of the bread on offer is still shown.
    Mutant: no reservation."""
    crowd = [thing(n, source="mine") for n in range(40)]
    price = saw(BREAD, 95)
    here = shown(names, [*crowd, price])
    assert here[-1] == "Day 1 09:00: I saw bread for $2.67 at the mart."
    assert len(here) > 5, "the rest is still mine"
    assert not any("bread" in line for line in shown(names, [*crowd, price], bread_here=False))
    # Named in the words just heard, it is here again, by its name and not by a part of one.
    assert any(
        "bread" in line
        for line in shown(names, [*crowd, price], words="Any Bread?", bread_here=False)
    )
    assert not any(
        "bread" in line for line in shown(names, [*crowd, price], words="breadth", bread_here=False)
    )


def test_what_is_here_does_not_push_out_what_is_lasting(names: NameBook) -> None:
    """Forty purchases of what is on offer, all newer than my vote. Mutants: the reservation has no end; what is
    lasting is not first among my own."""
    purchases = [bought(BREAD, 200 + n, at=DAY + n * 60) for n in range(40)]
    assert RESERVED < SECTION_BYTES
    assert "Day 1 09:00: I voted yes on ballot 1." in shown(names, [*purchases, voted(1, 90)])


def test_the_section_and_the_page_keep_their_bounds(names: NameBook) -> None:
    """600 bytes for the section, as the log keeps it, and 6 000 for the memory part: of "People I know" the last
    lines give way. Mutant: the citations are not counted."""
    people = tuple(
        SectionLine(
            level="L3", text=f"Person {n:03} " + "x" * 80, citation=Citation.of(EventId(str(n + 1)))
        )
        for n in range(57)
    )
    memory = MemorySection(lines=people)
    assert len(memory.render().encode()) <= MEMORY_BYTES
    rows = [thing(n) for n in range(60)]
    page = with_recollection(memory, observation(rows), names, "")
    text = page.render()
    assert len(text.encode()) <= MEMORY_BYTES
    own = text[text.index(HEADER) :]
    assert SECTION_BYTES - 60 < len(own.encode()) <= SECTION_BYTES
    kept = [line for line in page.lines if line.level == "L3"]
    assert 0 < len(kept) < len(people) and tuple(kept) == people[: len(kept)]


def test_a_row_that_cannot_be_named_or_read_is_left_out(names: NameBook) -> None:
    """Never "something" for a kind whose name is not at hand, and never a guess at a row of another shape."""
    unknown = bought("99", 96)
    broken: Row = {**bought(BREAD, 97), "wording": {"text": "I bought {4}.", "refs": []}}
    unworded: Row = {key: value for key, value in bought(BREAD, 98).items() if key != "wording"}
    assert shown(names, [unknown, broken, unworded, voted(1, 90)]) == [
        "Day 1 09:00: I voted yes on ballot 1."
    ]


def test_my_own_act_is_not_evidence_of_what_somebody_told_me(names: NameBook) -> None:
    page = with_recollection(EMPTY, observation([saw(COFFEE, 100), voted(1, 90)]), names, "")
    assert page.quoted("I saw coffee for $2.67 at the mart") == ("[#100]",)
    assert page.quoted("I voted yes on ballot 1") == ()
    assert page.quotes_my_own("I voted yes on ballot 1")
