"""`mineworld-memory recollection`: how full "What I did and know" was, and whether decisions used it (`ARC-405`;
`person-memory.md` §7, the conditions of the first language-model run).

Counted from people's decision logs and the save's facts alone: no home, no server, no model. For each person and world
day: the section's bytes at every consult, and the rows the person held that found no room in it. Then, over all of
them:

- **Left out.** Those rows by slot, whose act they record, their age, and whether the moment was about them.
- **Cited.** The decisions whose recalls quote a line of the section and state what that line states, by slot. The
  prompt asks for no quote of a record of my own act, and the controller keeps none, so the share that can mean
  something is that of what I saw or was told (`seen`); own acts are counted after it (`own`), kept recall or not. Words
  that rows of more than one fact hold name none of them, and are credited to none.
- **Said.** Prices and hours somebody spoke of, beside the rows about the same thing: agrees or differs.

What another part of the page also showed is counted apart in both, for there the row may not be the source; what the
person said earlier themself is such a part. A use that was not cited is not seen, so every share is a lower bound, and
the report says so beside the figure.
"""

from __future__ import annotations

import re
from collections import Counter, defaultdict
from collections.abc import Iterable, Iterator, Mapping, Sequence
from dataclasses import dataclass
from functools import cached_property
from statistics import median_low
from typing import Literal

from mineworld_sdk.wire.contract import EntityRef, KindRef, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityKey, WorldInstanceId
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.controller.log import DecisionRecord
from mineworld_cognition.controller.recollection import (
    HAPPENED,
    HEADER,
    KEY,
    MINE,
    MYSELF,
    SECTION_BYTES,
    Row,
    held,
    here,
    kinds_of,
    rows_of,
)
from mineworld_cognition.controller.situation import learn_from
from mineworld_cognition.controller.validate import Quoted
from mineworld_cognition.inspect.claims.lines import line_of
from mineworld_cognition.inspect.claims.owned import mentions, plain
from mineworld_cognition.inspect.claims.shown import Sources, same
from mineworld_cognition.inspect.claims.values import Value, values_of
from mineworld_cognition.inspect.inputs import InspectRefusal
from mineworld_cognition.inspect.report import table
from mineworld_cognition.memory.attribution import FactWords, anchored, states, value_words
from mineworld_cognition.memory.home import MemoryHome
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import StoreIdentity
from mineworld_cognition.memory.retrieve import QUOTE_MIN_WORDS, holds, normal_words
from mineworld_cognition.memory.scopes.interface import SectionLine

VERSION = 2
"""The reading's version. Two reports are comparable only with the same one. 2: the counts in a day's summary that ends
in a quote are the memory's, not spoken words."""
LOWER_BOUND = "lower bound"
type Whose = Literal["my own act", "done to me", "about me", "seen or told"]
_WHEN = re.compile(r"^Day \d+ \d\d:\d\d: ")
"""What a line of the section begins with: when it happened, which is no price and no opening hour."""


class Fullness(CognitionModel):
    """One person's section over one world day."""

    day: int
    person: str
    consults: int = Field(ge=0)
    shown: int = Field(ge=0)
    """Consults with the section on the page."""
    median_bytes: int = Field(ge=0)
    largest_bytes: int = Field(ge=0)
    no_room: int = Field(ge=0)
    """Consults where a row the person held found no room in the section's bytes."""
    rows_without_room: int = Field(ge=0)
    """The most such rows at one consult."""
    squeezed: int = Field(ge=0)
    """Consults where a row would have fitted the section, but the whole memory part was full."""
    unnamed: int = Field(ge=0)
    """Consults with a row about a kind of thing whose name the log does not hold: not shown, or not known why."""


class LeftOut(CognitionModel):
    """The rows of one slot that found no room, over every consult: a row left out at ten consults counts ten times."""

    slot: str
    whose: Whose
    lasting: bool
    """Whether the slot's owner keeps such rows for longer, as a vote."""
    held: int = Field(ge=0)
    """Rows held, over every consult: shown, left out, or given up to the whole memory part, which was full."""
    left_out: int = Field(ge=0)
    in_question: int = Field(ge=0)
    """Of those left out, the ones about something present, on offer or named in the words just heard."""
    newest_hours: int = Field(ge=0)
    median_hours: int = Field(ge=0)
    oldest_hours: int = Field(ge=0)
    """How long before the consult the rows left out were last met with."""


class SlotUse(CognitionModel):
    """How often decisions cited the rows of one slot."""

    slot: str
    mine: bool
    """Rows that record the person's own act. The prompt asks for no quote of those, so few or none are expected."""
    on_page: int = Field(ge=0)
    """Decisions with such a row on the page."""
    cited: int = Field(ge=0)
    """Of those, the ones that cited it where nothing else on the page stated the fact."""
    cited_shown_twice: int = Field(ge=0)
    """The ones that cited it, but another part of the page stated the fact as well."""


class Use(CognitionModel):
    """How often decisions cited rows of one kind: what I saw or was told, or my own acts."""

    on_page: int = Field(ge=0)
    """Decisions with an answer, made with such a row on the page."""
    cited: int = Field(ge=0)
    cited_shown_twice: int = Field(ge=0)
    unclear: int = Field(ge=0)
    """Decisions whose quote stands in rows of more than one fact: nobody can say which was meant. Credited to none."""
    misquoted: int = Field(ge=0)
    """Decisions that quoted a row for a fact it does not state, and cited none rightly."""


class SaidRow(CognitionModel):
    """A value somebody said that differs from every row they were shown about the same thing."""

    event: int
    day: int
    at: str
    person: str
    value: str
    rows: tuple[str, ...]
    line: str


class Agreement(CognitionModel):
    """Values said beside a row about the same thing."""

    agrees: int = Field(ge=0)
    agrees_shown_twice: int = Field(ge=0)
    """The row and another part of the page both had the value."""
    differs: tuple[SaidRow, ...]
    differs_shown_twice: tuple[SaidRow, ...]
    """Another part of the page had the value said, such as a price heard just now: no slip of memory."""
    no_row: int = Field(ge=0)
    """Prices and hours said about anything no row of the section told of: compared with nothing."""


class RecollectionReport(CognitionModel):
    view: Literal["recollection"] = "recollection"
    version: int = VERSION
    section_bytes: int = SECTION_BYTES
    decisions: int = Field(ge=0)
    superseded: int = Field(ge=0)
    """Decisions of a stretch that was run again after a stop: left out."""
    not_in_save: int = Field(ge=0)
    """Decisions whose section cites a fact the streams do not hold: left out."""
    fullness: tuple[Fullness, ...]
    left_out: tuple[LeftOut, ...]
    """Every slot of which a row was held."""
    seen: Use
    """Rows of what I saw or was told: the figure to read."""
    own: Use
    """Records of my own acts, which the prompt asks people not to quote."""
    slots: tuple[SlotUse, ...]
    shares_are: Literal["lower bound"] = LOWER_BOUND
    said: Agreement

    def text(self) -> str:
        shown = sum(row.shown for row in self.fullness)
        no_room = sum(row.no_room for row in self.fullness)
        out = [
            f"recollection v{self.version}: {self.decisions} decisions; {self.superseded} left out as run again after a"
            f" stop, {self.not_in_save} as resting on facts not in the save",
            "",
            f"a held row found no room in the {self.section_bytes} bytes: {_share(no_room, shown)} of consults with the"
            " section",
        ]
        out += table(
            (
                "day",
                "person",
                "consults",
                "with it",
                "median bytes",
                "largest",
                "no room",
                "most rows out",
                "memory full",
                "unnamed",
            ),
            [
                (
                    row.day,
                    row.person,
                    row.consults,
                    row.shown,
                    row.median_bytes,
                    row.largest_bytes,
                    _share(row.no_room, row.shown),
                    row.rows_without_room,
                    row.squeezed,
                    row.unnamed,
                )
                for row in self.fullness
            ],
        )
        out += [
            "",
            "rows left out for want of room, by slot (hours since the person last met with them)",
        ]
        full = any(row.no_room or row.squeezed for row in self.fullness)
        if any(row.shown for row in self.fullness) and not full:
            out.append("  NEVER FULL: every row held found room in the section")
        out += table(
            (
                "slot",
                "whose",
                "kept longer",
                "left out",
                "in question",
                "newest",
                "median",
                "oldest",
            ),
            [
                (
                    row.slot,
                    row.whose,
                    "yes" if row.lasting else "no",
                    _share(row.left_out, row.held),
                    row.in_question,
                    *(
                        (row.newest_hours, row.median_hours, row.oldest_hours)
                        if row.left_out
                        else ("-", "-", "-")
                    ),
                )
                for row in self.left_out
            ],
        )
        bound = f"({LOWER_BOUND}: a use that was not cited is not seen)"
        out.append("")
        for what, use, note in (
            ("what they saw or were told", self.seen, ""),
            ("their own act", self.own, "; the prompt asks people not to quote these"),
        ):
            out.append(
                f"decisions that cited a row of {what} that alone stated the fact: {_share(use.cited, use.on_page)} {bound}{note}"
            )
            out.append(
                f"  cited one, and another part of the page stated the fact too: {_share(use.cited_shown_twice, use.on_page)};"
                f" unclear which row: {use.unclear}; quoted for something it does not state: {use.misquoted}"
            )
        if not any(use.cited + use.cited_shown_twice for use in (self.seen, self.own)):
            out.append(
                "  NO USE FOUND: no decision cited a row, which is no proof that none was used"
            )
        out += table(
            ("slot", "record of", "on the page", f"cited ({LOWER_BOUND})", "cited, shown twice"),
            [
                (
                    row.slot,
                    "my own act" if row.mine else "what I saw or was told",
                    row.on_page,
                    _share(row.cited, row.on_page),
                    _share(row.cited_shown_twice, row.on_page),
                )
                for row in self.slots
            ],
        )
        said = self.said
        out += [
            "",
            f"values said beside a row about the same thing: {said.agrees} agree, {said.agrees_shown_twice} agree with"
            f" another part of the page too, {len(said.differs)} differ, {len(said.differs_shown_twice)} differ but stand elsewhere on the page;"
            f" {said.no_row} said beside no such row",
        ]
        for note, rows in (
            ("", said.differs),
            (" (elsewhere on the page)", said.differs_shown_twice),
        ):
            out += [
                f"  #{row.event} day {row.day} {row.at} {row.person}: {row.value}{note}; «{row.line}» The rows:"
                f" {' / '.join(row.rows)}"
                for row in rows
            ]
        return "\n".join(out) + "\n"


def _share(some: int, of: int) -> str:
    return f"{some} of {of} ({100 * some / of:.1f} %)" if of else "none"


# --- One page ----------------------------------------------------------------------------------------------------


@dataclass(frozen=True)
class Shown:
    """A row on the page, its line, and what it is about, by the names the person knew."""

    row: Row
    line: SectionLine
    kinds: list[str]
    others: list[str]

    @property
    def text(self) -> str:
        return _WHEN.sub("", self.line.text)

    def about(self, words: str) -> bool:
        """Whether `words` name what the row is about: the thing, or, for a row about no thing, a person or place."""
        text = words.lower()
        return any(mentions(text, name) for name in self.kinds or self.others)


@dataclass(frozen=True)
class Page:
    """One decision, and the section it was made with."""

    record: DecisionRecord
    shown: tuple[Shown, ...]
    bytes: int
    out: tuple[tuple[Row, bool], ...]
    """The rows that found no room, and whether each was about what the moment was about."""
    squeezed: tuple[Row, ...]
    """The rows that would have fitted the section, but the whole memory part was full."""
    unnamed: bool

    @property
    def no_room(self) -> int:
        return len(self.out)

    @property
    def person(self) -> str:
        return self.record.input.situation.me

    @property
    def at(self) -> int:
        return self.record.input.observation.at

    @cached_property
    def others(self) -> Sources:
        """The page without the section."""
        given = self.record.input
        lines = tuple(line for line in given.memory.lines if line.level != KEY)
        memory = given.memory.model_copy(update={"lines": lines})
        return Sources(
            self.record.model_copy(update={"input": given.model_copy(update={"memory": memory})})
        )


def _pages(records: Sequence[DecisionRecord]) -> Iterator[Page]:
    """One seat's decisions in order. The names are learned as the seat learned them, from what it was shown; the log
    holds the lines themselves, so a name it learned elsewhere costs no line, only the reason a row was left out."""
    first = records[0]
    instance = WorldInstanceId("0" * 32)
    with MemoryHome.open(":memory:", instance) as home:
        identity = StoreIdentity(
            world_instance=instance,
            seat=EntityKey(first.seat),
            self_entity=first.input.observation.observer,
        )
        names = NameBook.load(home.seat(identity))
        for record in records:
            learn_from(record.input.observation, names)
            yield _page(record, names)


def _page(record: DecisionRecord, names: NameBook) -> Page:
    observation = record.input.observation
    rows = rows_of(observation)
    kinds = kinds_of(rows, observation, names)
    left = held(rows, names, kinds)
    # A reason beside a row has room of its own (`REASONS_BYTES`): it is no part of the row, nor of the section's bytes.
    lines = [
        line.model_copy(update={"reason": None})
        for line in record.input.memory.lines
        if line.level == KEY
    ]
    shown: list[Shown] = []
    for line in lines:
        # Two rows may rest on one fact: the text tells them apart, unless a name was learned elsewhere.
        pair = next((pair for pair in left if pair[1] == line), None) or next(
            (pair for pair in left if pair[1].citation == line.citation), None
        )
        if pair is None:
            row = next((row for row in rows if line.citation.token() == f"[#{row.newest}]"), None)
        else:
            left.remove(pair)
            row = pair[0]
        if row is not None:
            shown.append(Shown(row, line, *_called(row, names, kinds)))
    used = _size(HEADER) + sum(_size(line.render()) for line in lines) if lines else 0
    room = SECTION_BYTES - (used or _size(HEADER))
    out = [row for row, line in left if _size(line.render()) > room]
    now = here(observation, names, kinds, record.input.trigger.words)
    return Page(
        record=record,
        shown=tuple(shown),
        bytes=used,
        out=tuple((row, now.holds(row.subject)) for row in out),
        squeezed=tuple(row for row, line in left if _size(line.render()) <= room),
        unnamed=_unnamed(rows, names, kinds),
    )


def _size(text: str) -> int:
    """A line's bytes, its newline included."""
    return len(text.encode("utf-8")) + 1


def _name(entity: str, names: NameBook, kinds: Mapping[EntityId, str]) -> str | None:
    return kinds.get(EntityId(entity)) or names.name(EntityId(entity))


def _called(
    row: Row, names: NameBook, kinds: Mapping[EntityId, str]
) -> tuple[list[str], list[str]]:
    """The names of the kinds of thing a row tells of, and of its people and places, where they are known."""
    things = [ref.kind for ref in row.wording.refs if isinstance(ref, KindRef)]
    others = [str(ref.entity.id) for ref in row.wording.refs if isinstance(ref, EntityRef)]
    known = [[_name(each, names, kinds) for each in ids] for ids in (things, others)]
    called = [[plain(name) for name in some if name] for some in known]
    return called[0], called[1]


def _unnamed(rows: Sequence[Row], names: NameBook, kinds: Mapping[EntityId, str]) -> bool:
    return any(
        isinstance(ref, KindRef) and not _name(ref.kind, names, kinds)
        for row in rows
        for ref in row.wording.refs
    )


# --- What was cited, and what was said -----------------------------------------------------------------------------

type Cited = Literal["only", "twice", "unclear", "wrongly"]
"""The best a decision did, in this order (`_best`)."""


def _cites(page: Page) -> dict[int, Cited]:
    """The rows a decision's recalls quote, by their place in the section: stated by nothing else on the page, stated
    by another part too, held by rows of more than one fact, or quoted for a fact the row does not state."""
    proposal = page.record.record.proposal
    found: dict[int, Cited] = {}
    for claim in () if proposal is None else proposal.quoted:
        wanted = normal_words(claim.quote).split()
        if len(wanted) < QUOTE_MIN_WORDS:
            continue
        quoted = [i for i, each in enumerate(page.shown) if holds(each.line.text, wanted)]
        if not quoted:
            continue
        if len({page.shown[i].row.newest for i in quoted}) > 1:
            found.update({i: "unclear" for i in quoted if found.get(i) in (None, "wrongly")})
            continue
        fact = _fact(claim, page.record)
        right = [i for i in quoted if _states(fact, page.shown[i].line.text)]
        if not right:
            found.update({i: "wrongly" for i in quoted if i not in found})
            continue
        twice = any(
            holds(line.text, wanted) for line in page.record.input.memory.lines if line.level != KEY
        ) or any(_tells(fact, line) for line in page.others.everything().splitlines())
        for i in right:
            if found.get(i) != "only":
                found[i] = "twice" if twice else "only"
    return found


def _fact(claim: Quoted, record: DecisionRecord) -> FactWords:
    given = record.input
    return FactWords.of(claim.fact, value_words(given.trigger.words), given.locale)


def _states(fact: FactWords, line: str) -> bool:
    """What the controller asks of a quoted line (`validate`, C1 and C2), with a person's full name always required (#785):
    this report's figures are compared across dates, so its rule stays the one they were made with."""
    words = value_words(line)
    return anchored(fact, words) and states(fact, words)


def _tells(fact: FactWords, line: str) -> bool:
    """Whether another part of the page, in its own words, has the fact: its figures and one of its other words
    ("buy one soup for $2.49"); all of its words when it has no figure."""
    figures = set(fact.digit_values())
    words = set(value_words(line))
    if not figures:
        return _states(fact, line)
    return figures <= words and not words.isdisjoint(fact.terms - figures)


def _used(pages: Sequence[Page]) -> tuple[tuple[SlotUse, ...], Use, Use]:
    """By slot, over what was seen or told, and over own acts: one decision counts once in each, whatever it cited
    more."""
    on_page: Counter[tuple[str, bool]] = Counter()
    cited: Counter[tuple[tuple[str, bool], Cited]] = Counter()
    shown: Counter[bool] = Counter()
    overall: Counter[tuple[bool, Cited]] = Counter()
    for page in pages:
        keys = [(each.row.slot, each.line.mine) for each in page.shown]
        on_page.update(set(keys))
        shown.update({mine for _, mine in keys})
        cites = _cites(page)
        for key in {keys[i] for i in cites}:
            cited[key, _best(how for i, how in cites.items() if keys[i] == key)] += 1
        for mine in {keys[i][1] for i in cites}:
            overall[mine, _best(how for i, how in cites.items() if keys[i][1] == mine)] += 1
    slots = tuple(
        SlotUse(
            slot=key[0],
            mine=key[1],
            on_page=count,
            cited=cited[key, "only"],
            cited_shown_twice=cited[key, "twice"],
        )
        for key, count in sorted(on_page.items())
    )
    seen, own = (
        Use(
            on_page=shown[mine],
            cited=overall[mine, "only"],
            cited_shown_twice=overall[mine, "twice"],
            unclear=overall[mine, "unclear"],
            misquoted=overall[mine, "wrongly"],
        )
        for mine in (False, True)
    )
    return slots, seen, own


def _best(hows: Iterable[Cited]) -> Cited:
    order: tuple[Cited, ...] = ("only", "twice", "unclear", "wrongly")
    return min(hows, key=order.index)


def _agreement(pages: Sequence[Page], spoken: Mapping[tuple[int, str], str]) -> Agreement:
    """`spoken`: the save's lines, by event and speaker. A line the world never took is not said."""
    counts: Counter[str] = Counter()
    differs: dict[bool, list[SaidRow]] = {False: [], True: []}
    for page in pages:
        proposal = page.record.record.proposal
        words = None if proposal is None else proposal.delivered()
        me = str(page.record.input.observation.observer)
        event = next((e for e in page.record.said if spoken.get((int(e), me)) == words), None)
        if words is None or event is None:
            continue
        for value in values_of(words):
            if value.kind not in ("money", "time"):
                continue
            rows = [
                (each, read)
                for each in page.shown
                if each.about(words)
                and (read := [v for v in values_of(each.text) if v.kind == value.kind])
            ]
            elsewhere = page.others.status(value) != "unshown"
            if not rows:
                counts["no_row"] += 1
            elif any(same(value, held, spoken=False) for _, read in rows for held in read):
                counts["twice" if elsewhere else "alone"] += 1
            else:
                differs[elsewhere].append(
                    _differs(page, int(event), value, [each.text for each, _ in rows], words)
                )
    return Agreement(
        agrees=counts["alone"],
        agrees_shown_twice=counts["twice"],
        differs=tuple(differs[False]),
        differs_shown_twice=tuple(differs[True]),
        no_row=counts["no_row"],
    )


def _differs(page: Page, event: int, value: Value, rows: list[str], words: str) -> SaidRow:
    return SaidRow(
        event=event,
        day=day_number(page.at),
        at=clock(page.at),
        person=page.person,
        value=value.key,
        rows=tuple(rows),
        line=words,
    )


# --- The whole -----------------------------------------------------------------------------------------------------


def _once(records: Iterable[DecisionRecord]) -> list[DecisionRecord]:
    """One seat's decisions without a stretch that was run again: a resumed run begins at an earlier instant than the
    last one logged, and everything logged from that instant on was made in a stretch the save lost."""
    kept: list[DecisionRecord] = []
    for record in records:
        at = record.input.observation.at
        if kept and at < kept[-1].input.observation.at:
            while kept and kept[-1].input.observation.at >= at:
                kept.pop()
        kept.append(record)
    return kept


def _fullness(pages: Sequence[Page]) -> Iterator[Fullness]:
    days: dict[tuple[int, str], list[Page]] = defaultdict(list)
    for page in pages:
        days[day_number(page.at), page.person].append(page)
    for (day, person), some in sorted(days.items()):
        sizes = [page.bytes for page in some if page.shown]
        yield Fullness(
            day=day,
            person=person,
            consults=len(some),
            shown=len(sizes),
            median_bytes=median_low(sizes) if sizes else 0,
            largest_bytes=max(sizes, default=0),
            no_room=sum(page.no_room > 0 for page in some),
            rows_without_room=max(page.no_room for page in some),
            squeezed=sum(bool(page.squeezed) for page in some),
            unnamed=sum(page.unnamed for page in some),
        )


type SlotKey = tuple[str, Whose, bool]


def _whose(row: Row) -> Whose:
    if row.source == MINE:
        return "my own act"
    if row.source == HAPPENED:
        return "done to me"
    return "about me" if row.subject == MYSELF else "seen or told"


def _left_out(pages: Sequence[Page]) -> Iterator[LeftOut]:
    kept: Counter[SlotKey] = Counter()
    gone: dict[SlotKey, list[tuple[int, bool]]] = defaultdict(list)
    for page in pages:
        for row in (*(each.row for each in page.shown), *page.squeezed):
            kept[row.slot, _whose(row), row.lasting] += 1
        for row, asked in page.out:
            age = (page.at - row.last_at) // 3_600
            gone[row.slot, _whose(row), row.lasting].append((age, asked))
    for key in sorted({*kept, *gone}):
        ages = sorted(age for age, _ in gone[key])
        yield LeftOut(
            slot=key[0],
            whose=key[1],
            lasting=key[2],
            held=kept[key] + len(ages),
            left_out=len(ages),
            in_question=sum(asked for _, asked in gone[key]),
            newest_hours=ages[0] if ages else 0,
            median_hours=median_low(ages) if ages else 0,
            oldest_hours=ages[-1] if ages else 0,
        )


def recollection(
    facts: Iterable[PerceivedEvent], decisions: Sequence[DecisionRecord]
) -> RecollectionReport:
    """`facts`: the perceived streams of everybody whose log is given, joined. `decisions`: each seat's in the order
    they were made. Refused when the logs tell of two worlds, or of another save than the streams."""
    worlds = {record.world_instance for record in decisions}
    if len(worlds) > 1:
        raise InspectRefusal(f"the logs hold decisions of {len(worlds)} worlds: give those of one")
    held_facts = {fact.id: fact for fact in facts}
    seats: dict[str, list[DecisionRecord]] = defaultdict(list)
    for record in decisions:
        seats[record.seat].append(record)
    made = [page for seat in sorted(seats) for page in _pages(_once(seats[seat]))]
    if not any(rows_of(page.record.input.observation) for page in made):
        raise InspectRefusal(
            "nobody in these logs was shown a row: did the world list `recollection`?"
        )
    pages = [page for page in made if all(each.row.newest in held_facts for each in page.shown)]
    if made and not any(page.shown for page in pages) and any(page.shown for page in made):
        raise InspectRefusal("no section cites a fact of these streams: they are of another save")
    lines = [line for fact in held_facts.values() if (line := line_of(fact, ())) is not None]
    decided = [page for page in pages if page.shown and page.record.record.proposal is not None]
    slots, seen, own = _used(decided)
    return RecollectionReport(
        decisions=len(decisions),
        superseded=len(decisions) - len(made),
        not_in_save=len(made) - len(pages),
        fullness=tuple(_fullness(pages)),
        left_out=tuple(_left_out(pages)),
        seen=seen,
        own=own,
        slots=slots,
        said=_agreement(decided, {(line.event, line.speaker): line.words for line in lines}),
    )
