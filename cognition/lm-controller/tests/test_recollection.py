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
from test_memory_render import _economy  # pyright: ignore[reportPrivateUsage]

from mineworld_cognition.controller.recollection import (
    HEADER,
    KEY,
    RESERVED,
    SECTION_BYTES,
    with_recollection,
    without_recollection,
)
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.provenance import Reason
from mineworld_cognition.memory.records import Citation, StoreIdentity
from mineworld_cognition.memory.render import render
from mineworld_cognition.memory.retrieve import SECTION_BYTES as MEMORY_BYTES
from mineworld_cognition.memory.retrieve import (
    GaveWay,
    MemorySection,
    RecallQuery,
    SectionHeading,
    retrieve,
)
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


def _sale(names: NameBook, buyer: EntityId, observer: EntityId = ANN) -> SectionLine:
    """The memory home's own line about fact 95, somebody buying the bread, as `observer` reads it."""
    shop = EntityId("48")
    place: JsonValue = {"entity": str(MART), "entity_type": "place"}
    item: JsonValue = {"entity": BREAD, "entity_type": "item"}
    payload: dict[str, JsonValue] = {"seller": str(shop), "buyer": str(buyer), "item": item}
    payload |= {"count": 1, "price": 267, "place": place}
    fact = _economy(95, "sold", payload, [shop, buyer])
    text = render(fact, observer, names).gist
    cite = Citation.of(fact.id)
    return SectionLine(level="L0", text=text, citation=cite, mine=buyer == observer)


def test_my_own_act_is_shown_once_in_its_owners_words(names: NameBook) -> None:
    """The home knows no more than "an item"; the row names it. Mutants: the row gives way; both are shown; a
    summary over many facts goes with it."""
    line = _sale(names, ANN)
    assert line.text.startswith("I bought an item"), line.text
    summary = SectionLine(
        level="L2",
        text="A morning out.",
        citation=Citation.span(EventId("90"), EventId("99")),
        mine=True,
    )
    memory = MemorySection(lines=(summary, line))
    page = with_recollection(memory, observation([bought(BREAD, 95)]), names, "")
    text = page.render()
    assert "an item" not in text and "A morning out." in text
    assert [each.line for each in page.gave_way or ()] == [line]
    assert without_recollection(page) == memory
    assert text.count("I bought bread for $2.67.") == 1
    # Another purchase's row leaves this line alone.
    other = with_recollection(memory, observation([bought(BREAD, 96)]), names, "").render()
    assert line.render() in other and "I bought bread" in other


def test_a_sale_i_only_witnessed_may_stand_in_both(names: NameBook) -> None:
    """One says who bought, the other what it cost. Mutant: whose act it was is not looked at."""
    line = _sale(names, EntityId("12"))
    memory = MemorySection(lines=(line,))
    text = with_recollection(memory, observation([saw(BREAD, 95)]), names, "").render()
    assert line.render() in text and "I saw bread for $2.67 at the mart." in text


def test_a_wage_i_was_paid_is_shown_once(names: NameBook) -> None:
    """Both say the same words. The home's line is no act of mine, and neither is the row: it happened to me, which
    is my own all the same, and does not become a deed. Mutants: only what I did counts; the home's line must be mine."""
    ben: JsonValue = {"entity": {"id": "12", "as": "person"}}
    text, refs = "{0} paid me {1}.", [ben, money(800)]
    paid = _economy(
        95,
        "money-transferred",
        {"from": "12", "to": str(ANN), "amount": 800},
        [EntityId("12"), ANN],
    )
    worded_by_its_owner: JsonValue = {"text": text, "refs": list(refs)}
    told = paid.model_dump(mode="json", by_alias=True) | {"wording": worded_by_its_owner}
    read = render(type(paid).model_validate(told), ANN, names)
    line = SectionLine(
        level="L0", text=read.gist, citation=Citation.of(EventId("95")), mine=read.mine
    )
    assert not line.mine and "paid me $8.00." in line.text
    wage = row(
        {"entity": "12"}, "economy.i-was-paid", NINE, 95, text, *refs, source="happened-to-me"
    )
    page = with_recollection(MemorySection(lines=(line,)), observation([wage]), names, "")
    assert page.render().count("paid me $8.00.") == 1
    [only] = page.lines
    assert only.level == "recollection" and not only.mine


def test_a_summary_that_rests_on_one_fact_stays() -> None:
    """All that Ann's home knows of Ben is that he paid her once. Who he is to her says more than the wage does, and
    stays when the wage's row takes the place of the line in "The last day". Mutant: any line with the same citation
    gives way."""
    ben = EntityId("12")
    refs: list[JsonValue] = [{"entity": {"id": "12", "as": "person"}}, money(800)]
    text = "{0} paid me {1}."
    paid = _economy(
        95, "money-transferred", {"from": "12", "to": str(ANN), "amount": 800}, [ben, ANN]
    )
    wording: JsonValue = {"text": text, "refs": refs}
    told = paid.model_dump(mode="json", by_alias=True) | {"at": NINE, "wording": wording}
    identity = StoreIdentity(world_instance=INSTANCE, seat=EntityKey("ann"), self_entity=ANN)
    with seat_view(identity) as store:
        names = NameBook.load(store)
        names.learn(ben, "Ben")
        names.learn_unit("money", "$", 2)
        ingest(store, [type(paid).model_validate(told)], paid.id)
        names = NameBook.load(store)
        memory = retrieve(store, RecallQuery(at=NINE + 7_300, counterparts=(ben,), words=""))
        wage = row(
            {"entity": "12"}, "economy.i-was-paid", NINE, 95, text, *refs, source="happened-to-me"
        )
        page = with_recollection(memory, observation([wage]), names, "")
    cite = Citation.of(paid.id)
    known = [line for line in memory.lines if line.level != "L0" and line.citation == cite]
    assert any(line.level == "L3" and "Ben" in line.text for line in known), memory.render()
    assert any(line.level == "L0" and line.citation == cite for line in memory.lines)
    assert all(line in page.lines for line in known)
    assert not any(line.level == "L0" and line.citation == cite for line in page.lines)
    assert page.render().count("paid me $8.00.") == 1


def test_a_row_without_room_leaves_the_homes_line_where_it_was(names: NameBook) -> None:
    """The page has room for the newer row alone. Mutant: the home's lines are left out before the rows are cut."""
    line = _sale(names, ANN)
    long = bought(BREAD, 95)
    long["wording"] = {"text": "I bought {0}. " + "x" * 120, "refs": [{"kind": BREAD}]}
    newer = thing(1)
    alone = with_recollection(MemorySection(lines=(line,)), observation([newer]), names, "")
    filler = SectionLine(level="L0", text="", citation=Citation.of(EventId("7")))
    free = MEMORY_BYTES - len(alone.render().encode()) - len(filler.render()) - 1
    filler = filler.model_copy(update={"text": "y" * free})
    memory = MemorySection(lines=(filler, line))
    text = with_recollection(memory, observation([newer, long]), names, "").render()
    assert len(text.encode()) == MEMORY_BYTES, "full to the last byte"
    assert line.render() in text and "far thing 001" in text and "xxx" not in text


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


def in_force(cite: int, at: int = NINE) -> Row:
    subject: JsonValue = {"named": {"kind": "provision", "id": "fines"}}
    text = 'The provision "Fines for lateness" came into force.'
    return row(subject, "governance.provision-in-force", at, cite, text, lasting=True)


def test_a_rule_in_force_stands_before_seen_prices_and_after_my_own_acts(names: NameBook) -> None:
    """Forty newer things, seen, or on offer here, do not push it out. My own acts do: they come first.
    Mutants: no part of its own; before my own acts."""
    rule = 'Day 1 09:00: The provision "Fines for lateness" came into force.'
    seen = [thing(200 + n) for n in range(40)]
    offered = [saw(BREAD, 300 + n, at=DAY + n * 60) for n in range(40)]
    assert rule in shown(names, [*seen, in_force(90)])
    assert rule in shown(names, [*offered, in_force(90)])
    mine = [thing(200 + n, source="mine") for n in range(40)]
    assert shown(names, [*mine, in_force(90)]) == shown(names, mine)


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
    assert without_recollection(page) == memory


def test_what_gave_way_is_in_the_log_and_puts_the_page_back(names: NameBook) -> None:
    """Lines cut for room and a line that a row of mine states, from the middle of the page, in one decision. Mutants: the places are those of the smaller page; the cut lines are not
    recorded; the section stays."""
    sale = _sale(names, ANN)
    people = tuple(
        SectionLine(
            level="L3", text=f"Person {n:03} " + "x" * 80, citation=Citation.of(EventId(str(n + 1)))
        )
        for n in range(57)
    )
    after = SectionLine(
        level="L0", text="I heard a bell.", citation=Citation.of(EventId("99")), mine=False
    )
    memory = MemorySection(lines=(*people, sale, after))
    rows = [bought(BREAD, 95), *(thing(n) for n in range(60))]
    page = with_recollection(memory, observation(rows), names, "")
    gone = [each.line for each in page.gave_way or ()]
    assert sale in gone and len(gone) > 2 and after in page.lines
    logged = MemorySection.model_validate_json(page.model_dump_json())
    assert without_recollection(logged) == memory
    assert not any(line.text in page.render() for line in gone), "logged, never shown"


def test_a_reason_returns_to_the_line_of_my_act_and_to_no_other_of_the_same_fact() -> None:
    """Two rows and three lines that left rest on one fact, my purchase. Mutants: the last row decides, though it has no
    reason; a line of "People I know" gets one, or a line about somebody else's act."""
    why = Reason(why="to have for lunch")

    def line(level: str, text: str, *, mine: bool, reason: Reason | None = None) -> SectionLine:
        cite = Citation.of(EventId("95"))
        return SectionLine(level=level, text=text, citation=cite, mine=mine, reason=reason)

    person = line("L3", "The mart sold me bread.", mine=True)
    act = line("L0", "I bought an item.", mine=True)
    other = line("L0", "The mart sold an item.", mine=False)
    page = MemorySection(
        lines=(
            line(KEY, "I bought bread.", mine=True, reason=why),
            line(KEY, "The mart has less bread.", mine=False),
        ),
        sections=(SectionHeading(key=KEY, header=HEADER),),
        gave_way=tuple(GaveWay(at=at, line=each) for at, each in enumerate((person, act, other))),
    )
    back = without_recollection(page).lines
    assert back == (person, act.model_copy(update={"reason": why}), other)


def test_a_page_that_lost_nothing_is_told_from_one_logged_before_the_record(
    names: NameBook,
) -> None:
    """Mutants: an empty record is left out of the log; an older page is put back as if nothing had given way."""
    page = with_recollection(EMPTY, observation([bought(BREAD, 95)]), names, "")
    logged = page.model_dump_json()
    assert page.gave_way == () and '"gave_way":[]' in logged
    assert without_recollection(MemorySection.model_validate_json(logged)) == EMPTY

    older = MemorySection.model_validate_json(logged.replace(',"gave_way":[]', ""))
    assert older.lines == page.lines and older.gave_way is None
    with pytest.raises(ValueError, match="before what gave way"):
        without_recollection(older)

    # A page without the section has nothing to say, and its log is as it always was.
    assert without_recollection(EMPTY) == EMPTY and "gave_way" not in EMPTY.model_dump_json()


def test_a_row_that_cannot_be_named_or_read_is_left_out(names: NameBook) -> None:
    """Never "something" for a kind whose name was never learned, and never a guess at a row of another shape."""
    unknown = bought("99", 96)
    broken: Row = {**bought(BREAD, 97), "wording": {"text": "I bought {4}.", "refs": []}}
    unworded: Row = {key: value for key, value in bought(BREAD, 98).items() if key != "wording"}
    assert shown(names, [unknown, broken, unworded, voted(1, 90)]) == [
        "Day 1 09:00: I voted yes on ballot 1."
    ]


def test_a_kind_i_saw_elsewhere_keeps_its_name_where_no_catalogue_is(names: NameBook) -> None:
    """Shown by the name I remember, and in question when somebody says it. Mutants: only the catalogue in sight
    names a row; the words heard are matched with that catalogue alone."""
    cheese = "7731"
    price = saw(cheese, 95)
    assert shown(names, [price]) == []
    names.learn_kind(EntityId(cheese), "cheese")
    assert shown(names, [price]) == ["Day 1 09:00: I saw cheese for $2.67 at the mart."]
    crowd = [thing(n, source="mine") for n in range(40)]
    assert not any("cheese" in line for line in shown(names, [*crowd, price]))
    assert any("cheese" in line for line in shown(names, [*crowd, price], words="Any cheese?"))


def test_my_own_act_is_not_evidence_of_what_somebody_told_me(names: NameBook) -> None:
    page = with_recollection(EMPTY, observation([saw(COFFEE, 100), voted(1, 90)]), names, "")
    assert page.quoted("I saw coffee for $2.67 at the mart") == ("[#100]",)
    assert page.quoted("I voted yes on ballot 1") == ()
    assert page.quotes_my_own("I voted yes on ballot 1")
