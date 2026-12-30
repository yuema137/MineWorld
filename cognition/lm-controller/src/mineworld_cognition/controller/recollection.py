"""The section "What I did and know": the person's own recollection, as the world keeps it (`ARC-405`;
`person-memory.md` §3.4).

The world discloses to each person, and to nobody else, the rows of what they perceived: a price they saw, how they
voted, what they ate. Each row carries its owner's sentence (`ARC-396`), so nothing here knows what a price or a vote
is. This chooses which rows a decision sees, in at most `SECTION_BYTES`:

```text
here   the row's subject is present, is on offer, or is named in the words just heard: newest first. The first
       RESERVED bytes are theirs
own    what I did, what was done to me, and what is about me: what its owner calls lasting first, then newest
rest   anything else I know, where room is left: what its owner calls lasting first (a rule in force), then what is
       here, then newest first
```

What one part leaves, the next may use. A slot its owner declares `newest_only` has one row at most (when I last ate).
Two rows of one subject taught by one fact are one line, and my own act is the one shown. Where "The last day" has a
line of a fact that a row of my own states, the row is the one shown: it is in its owner's words. My own is what I did
and what was done to me, such as a wage. What I only witnessed may stand in both, for the two say different things
(who bought it; what it cost). The rows are world state and the memory home is not, so a row
is shown, and may be cited, also when the home has forgotten its fact.

A person without the component, so every person of a world without the pack, keeps the memory part they had, to the
byte. Pure: integers and strings only.
"""

from __future__ import annotations

from collections.abc import Iterable, Mapping, Sequence
from dataclasses import dataclass

from mineworld_sdk.wire.contract import EntityRef, KindRef, Observation, Wording
from mineworld_sdk.wire.ids import EntityId, EventId, JsonValue
from pydantic import ValidationError

from mineworld_cognition.controller.situation import item_names
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.nights import NEVER_ASLEEP, Nights
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.render import worded
from mineworld_cognition.memory.retrieve import (
    SECTION_BYTES as MEMORY_BYTES,
)
from mineworld_cognition.memory.retrieve import (
    UNCITED,
    GaveWay,
    MemorySection,
    SectionHeading,
    cut,
    normal_words,
)
from mineworld_cognition.memory.scopes.interface import SectionLine

COMPONENT = "recollection"
KEY = "recollection"
"""The section's key in the decision log."""
HEADER = "What I did and know:"
SECTION_BYTES = 600
"""The section's most bytes, its header, citations and newlines included."""
RESERVED = 200
"""Of those, the bytes kept for rows about what is here."""
MINE = "mine"
HAPPENED = "happened-to-me"
MYSELF = "myself"


@dataclass(frozen=True)
class Row:
    """One disclosed row, as far as choosing and showing it needs."""

    subject: JsonValue
    slot: str
    source: str
    last_at: int
    newest: EventId
    lasting: bool
    newest_only: bool
    wording: Wording

    @property
    def own(self) -> bool:
        return self.source in (MINE, HAPPENED) or self.subject == MYSELF

    @property
    def age(self) -> tuple[int, int]:
        """Newest last."""
        return (self.last_at, int(self.newest))


def rows_of(observation: Observation) -> list[Row]:
    """The worded rows the observer is shown of themself; none in a world without the pack. A row this version cannot
    read is left out: the section only ever says what it was told."""
    found: list[Row] = []
    for entity in observation.entities:
        if entity.id != observation.observer:
            continue
        for record in entity.components:
            payload = record.payload
            rows = payload.get("rows") if isinstance(payload, dict) else None
            if record.component_type == COMPONENT and isinstance(rows, list):
                found += [row for row in map(_row, rows) if row is not None]
    return found


def _row(value: JsonValue) -> Row | None:
    if not isinstance(value, dict):
        return None
    slot, source, last_at, cites = (value.get(k) for k in ("slot", "source", "last_at", "cites"))
    if (
        not isinstance(slot, str)
        or not isinstance(source, str)
        or not isinstance(last_at, int)
        or not isinstance(cites, list)
        or len(cites) != 2
        or not isinstance(cites[1], str)
        or not cites[1].isdigit()
    ):
        return None
    try:
        wording = Wording.model_validate(value.get("wording"))
    except ValidationError:
        return None
    return Row(
        subject=value.get("subject"),
        slot=slot,
        source=source,
        last_at=last_at,
        newest=EventId(cites[1]),
        lasting=value.get("lasting") is True,
        newest_only=value.get("newest_only") is True,
        wording=wording,
    )


def kinds_of(rows: Iterable[Row], observation: Observation, names: NameBook) -> dict[EntityId, str]:
    """What the kinds of thing in sight and those my rows tell of are called: a kind I saw in a shop has its name also
    where no catalogue is (`NameBook.item`)."""
    kinds = item_names(observation)
    told = {
        EntityId(ref.kind) for row in rows for ref in row.wording.refs if isinstance(ref, KindRef)
    }
    return kinds | {kind: name for kind in told if (name := names.item(kind, kinds)) is not None}


def with_recollection(
    memory: MemorySection,
    observation: Observation,
    names: NameBook,
    words: str,
    nights: Nights = NEVER_ASLEEP,
) -> MemorySection:
    """`memory` with the section added after its others, still at most `MEMORY_BYTES` in all: where the rows need the
    room, the last of "People I know" gives way. A line of "The last day" about a fact that a row of my own states is
    left out, and stays where that row found no room. A summary never is, even one that rests on that fact alone.
    Unchanged when there is nothing to add. What gave way is recorded (`MemorySection.gave_way`)."""
    rows = rows_of(observation)
    kinds = kinds_of(rows, observation, names)
    picked = chosen(rows, here(observation, names, kinds, words), names, kinds, nights)
    if not picked:
        return memory
    heading = SectionHeading(key=KEY, header=HEADER)
    kept = list(enumerate(memory.lines))
    while True:
        # `Row.own`, not the line's `mine`: that a wage came to me is my own, and is not a record of my own act.
        stated = [line.citation for row, line in picked if row.own]
        others = [
            (at, line) for at, line in kept if line.level != "L0" or line.citation not in stated
        ]
        stayed = {at for at, _ in others}
        lines = [line for _, line in picked]
        grown = memory.model_copy(
            update={
                "lines": (*(line for _, line in others), *lines),
                "sections": (*memory.sections, heading),
                "gave_way": tuple(
                    GaveWay(at=at, line=line)
                    for at, line in enumerate(memory.lines)
                    if at not in stayed
                ),
            }
        )
        if len(grown.render().encode("utf-8")) <= MEMORY_BYTES:
            return grown
        last = next((i for i in range(len(kept) - 1, -1, -1) if kept[i][1].level == "L3"), None)
        if last is not None:
            del kept[last]
        elif len(picked) > 1:
            picked = picked[:-1]
        else:
            return memory


def without_recollection(memory: MemorySection) -> MemorySection:
    """The page `with_recollection` was given: the section leaves, and what gave way to it returns to its place. For the
    question what the section changes, asked of a logged decision (`person-memory.md` §7). Refuses a page logged before
    that record existed: it may lack a line, and nothing says so."""
    sections = tuple(heading for heading in memory.sections if heading.key != KEY)
    if sections == memory.sections:
        return memory
    if memory.gave_way is None:
        raise ValueError("this page was logged before what gave way to its section was recorded")
    lines = [line for line in memory.lines if line.level != KEY]
    # The reason of my act moved to the row that replaced its line (`with_reasons`), and comes back with that line only:
    # other rows and lines may rest on the same fact.
    beside = {
        line.citation: line.reason
        for line in memory.lines
        if line.level == KEY and line.reason is not None
    }
    for at, line in ((each.at, each.line) for each in memory.gave_way):
        act = line.mine and line.level not in UNCITED
        reason = beside.get(line.citation) if act else None
        lines.insert(at, line.model_copy(update={"reason": reason}))
    return memory.model_copy(update={"lines": tuple(lines), "sections": sections, "gave_way": None})


@dataclass(frozen=True)
class Here:
    """What the moment is about: entities present, on offer or named, and the words heard."""

    entities: frozenset[EntityId]
    words: str

    def holds(self, subject: JsonValue) -> bool:
        if not isinstance(subject, dict):
            return False
        entity = subject.get("entity")
        if isinstance(entity, str):
            return EntityId(entity) in self.entities
        named = subject.get("named")
        if isinstance(named, dict):
            return _said(f"{named.get('kind')} {named.get('id')}", self.words)
        return False


def _said(name: str, words: str) -> bool:
    """Whether `words` (normalized) holds `name` as a whole run of words."""
    wanted = normal_words(name)
    return bool(wanted) and f" {wanted} " in f" {words} "


def here(
    observation: Observation, names: NameBook, kinds: Mapping[EntityId, str], words: str
) -> Here:
    entities = {entity.id for entity in observation.entities if entity.id != observation.observer}
    for offer in observation.affordances:
        if offer.target is not None:
            entities.add(offer.target)
        for ref in offer.wording.refs if offer.wording is not None else ():
            if isinstance(ref, KindRef):
                entities.add(EntityId(ref.kind))
            elif isinstance(ref, EntityRef):
                entities.add(ref.entity.id)
    heard = normal_words(words)
    for known in (names.known(), kinds):
        entities |= {entity for entity, name in known.items() if _said(name, heard)}
    entities.discard(observation.observer)
    return Here(frozenset(entities), heard)


def held(
    rows: Sequence[Row],
    names: NameBook,
    kinds: Mapping[EntityId, str],
    nights: Nights = NEVER_ASLEEP,
) -> list[tuple[Row, SectionLine]]:
    """Every row the section could show, each with its line, newest first."""
    pairs = [
        (row, line)
        for row in _distinct(rows)
        if (line := _line(row, names, kinds, nights)) is not None
    ]
    pairs.sort(key=lambda pair: pair[0].age, reverse=True)
    return pairs


def chosen(
    rows: Sequence[Row],
    now: Here,
    names: NameBook,
    kinds: Mapping[EntityId, str],
    nights: Nights = NEVER_ASLEEP,
) -> list[tuple[Row, SectionLine]]:
    """The rows the section shows, each with its line, newest first."""
    pairs = held(rows, names, kinds, nights)
    about = [pair for pair in pairs if now.holds(pair[0].subject)]
    own = sorted((pair for pair in pairs if pair[0].own), key=lambda pair: not pair[0].lasting)

    room = SECTION_BYTES - len(HEADER.encode("utf-8")) - 1
    taken: dict[EventId, list[tuple[Row, SectionLine]]] = {}
    picked: list[tuple[Row, SectionLine]] = []
    used = 0

    def fill(some: Iterable[tuple[Row, SectionLine]], most: int) -> None:
        nonlocal used
        for pair in some:
            size = len(pair[1].render().encode("utf-8")) + 1
            if pair not in taken.get(pair[0].newest, []) and used + size <= most:
                taken.setdefault(pair[0].newest, []).append(pair)
                picked.append(pair)
                used += size

    fill(about, RESERVED)
    lasting = [pair for pair in pairs if pair[0].lasting]
    for part in (own, lasting, about, pairs):
        fill(part, room)
    picked.sort(key=lambda pair: pair[0].age, reverse=True)
    return picked


def _distinct(rows: Sequence[Row]) -> list[Row]:
    """Without the older rows of a `newest_only` slot, and without what I saw where the same fact is my own act."""
    newest: dict[str, tuple[int, int]] = {}
    for row in rows:
        if row.newest_only:
            newest[row.slot] = max(newest.get(row.slot, row.age), row.age)
    deeds = [(row.subject, row.newest) for row in rows if row.own]
    kept: list[Row] = []
    for row in rows:
        if row.newest_only and row.age != newest[row.slot]:
            continue
        if not row.own and (row.subject, row.newest) in deeds:
            continue
        kept.append(row)
    return kept


def _line(
    row: Row, names: NameBook, kinds: Mapping[EntityId, str], nights: Nights
) -> SectionLine | None:
    """The row as a line, or nothing when it is about a kind of thing whose name I never learned (`kinds_of`)."""
    if any(
        isinstance(ref, KindRef) and EntityId(ref.kind) not in kinds for ref in row.wording.refs
    ):
        return None
    citation = Citation.of(row.newest)
    text = worded.read(row.wording, names, kinds).text
    return SectionLine(
        level=KEY,
        text=cut(nights.told(row.last_at, row.newest, text), citation),
        citation=citation,
        mine=row.source == MINE,
    )
