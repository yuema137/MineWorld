"""Retrieval: the memory section a decision's context holds, bounded by construction (D-P4-9, D-P4-11).

Sections, in order, each filled in its order of preference until its line count or byte budget is
reached; a line that does not fit is not emitted, even in part:

- **with** (pr-p6c-fgd §4.1), only when the query names the person speaking to me: what we said to each
  other before — records of an exchange kind (`EXCHANGE_KINDS`) I took part in whose only counterpart is
  them, other than the line just heard: the first `WITH_FIRST` (the first words, which `consolidate` keeps)
  and then the newest, shown oldest first;
- **L3** stable facts: the counterparts met most often (ties: the earliest first meeting, then the
  entity id string). When the world discloses standing ties in words (`RecallQuery.ties`, `ARC-400`), the
  people the query names come first, then the other ties in their record's order, then the rest as above;
  a tie's line holds the owner's words, and is shown before any fact involves the person. Whoever I know no name
  of has no line, a tie included, until I learn one: a stranger's would tell nobody apart, and a shop that sells
  to me is a counterpart too and nobody I know (#995);
- **L2** chapters, newest first;
- **L1** episodes: first those with a counterpart the query names, newest first; then, for the trigger's
  words, those holding a notable record FTS5 (or `LIKE`) matches, ranked by the number of distinct terms
  matched, then by recency, then by the first Event ID;
- **L0** notable records of the last 86 400 s before the query's time, newest first, except those an
  episode or the **with** section shown above already covers.

Every line is cut to 160 bytes at a character boundary, its citation token included, so the rendered
section never exceeds 6 000 bytes. Ordering is integers and strings only: no clock, no randomness, no
float (P4-3); `bm25()` is never read.
"""

from __future__ import annotations

import re
import unicodedata
from collections.abc import Iterable, Mapping, Sequence
from dataclasses import dataclass
from typing import Annotated, Literal

from mineworld_sdk.wire.ids import EventId
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.compress.chapters import chapters
from mineworld_cognition.compress.episodes import load_episodes
from mineworld_cognition.compress.stable import (
    stable_facts,
    stable_facts_about,
    stable_text,
    tie_text,
)
from mineworld_cognition.compress.summarize import DAY_S
from mineworld_cognition.memory import fts, provenance
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.nights import Nights
from mineworld_cognition.memory.provenance import Reason
from mineworld_cognition.memory.records import (
    Citation,
    Episode,
    EventKey,
    EventRange,
    event_key,
    event_of,
)
from mineworld_cognition.memory.render.conversation import EXCHANGE_KINDS
from mineworld_cognition.memory.render.worded import read
from mineworld_cognition.memory.scopes.interface import RecallQuery as RecallQuery
from mineworld_cognition.memory.scopes.interface import SectionKey
from mineworld_cognition.memory.scopes.interface import SectionLine as SectionLine

LINE_BYTES = 320
"""One memory line, its citation token included. 160 until FR-1 (N2 of `_reviews/861-20261214.md`, the
coordinator's ruling of 2026-12-22): an owner's wording may be 280 bytes (`MAX_WORDING_BYTES`,
`contracts/src/wording.rs`), and its line adds the `Day n HH:MM: ` prefix, a rule title and the citation, so a
160-byte cut ended a staff notice before its cap. Section budgets are unchanged."""
SECTION_BYTES = 6000
ELLIPSIS = "…"


@dataclass(frozen=True)
class Budget:
    header: str
    lines: int
    bytes: int


SectionLevel = Literal["with", "L3", "L2", "L1", "L0"]
"""A section of the memory part: the four levels, and `with`, what the speaker and I said before."""

BUDGETS: dict[SectionLevel, Budget] = {
    "with": Budget("What {name} and I said to each other before:", 6, 1000),
    "L3": Budget("People I know:", 16, 1600),
    "L2": Budget("Recent weeks:", 4, 800),
    "L1": Budget("Episodes I remember:", 8, 1600),
    "L0": Budget("The last day:", 48, 1000),
}
"""Lines and bytes per section; a section's bytes include its header and every newline (QP4-7). `with`'s
1 000 bytes were L0's (2 000 before pr-p6c-fgd), so the sum, and the ceiling, stay 6 000 (`ARC-59`). The
person scope's defaults (`memory.scopes.person`), which a world may only shrink."""
LEVELS: tuple[SectionLevel, ...] = tuple(BUDGETS)
"""The person scope's sections in render order; equal to `memory.scopes.interface.PERSON_SECTIONS`."""
UNCITED: frozenset[str] = frozenset({"L3"})
"""Sections rendered without citation tokens (DM-20261128-4 A5): "People I know"."""
ONE_FACT: frozenset[str] = frozenset({"with", "L0"})
"""Sections of which every line is one fact; a line of the others may stand for more than one, or for a person."""
WITH_FIRST = 2
"""How many of the first exchanges with the speaker the `with` section shows before the newest."""

type Budgets = Mapping[SectionLevel, Budget]


def header(level: SectionLevel, speaker: str | None) -> str:
    """A section's header; `with`'s names the speaker by label, never by id (I-10)."""
    return BUDGETS[level].header.replace("{name}", speaker or "someone")


class SectionHeading(CognitionModel):
    """A non-person section of the stack (pr-s28c §5.6): its key and its one-line header."""

    key: SectionKey
    header: str


REASONS_BYTES = 640
"""All reasons beside memories together (`with_reasons`), in UTF-8 bytes with their brackets: over and above the section's
budgets, so that a reason never costs a memory. An exception to ARC-59's bound (`ARC-402`, item 9)."""


class GaveWay(CognitionModel):
    """A line left off the page for a section that stated it better or needed its room."""

    at: Annotated[int, Field(ge=0)]
    """Its place among the lines of the page it was left off."""
    line: SectionLine


def _not_recorded(value: tuple[GaveWay, ...] | None) -> bool:
    return value is None


class MemorySection(CognitionModel):
    lines: tuple[SectionLine, ...]
    speaker: str | None = None
    """The label of the person the `with` section is about, when it has lines."""
    sections: tuple[SectionHeading, ...] = ()
    """The stack's other sections, in render order, after the person scope's five (F-S28c-2). Empty under the
    default stack, so a logged section parses and renders as before."""
    gave_way: tuple[GaveWay, ...] | None = Field(default=None, exclude_if=_not_recorded)
    """What `controller.recollection` left off, in order: never rendered, never citable. It is here for the decision log,
    so that the page can be put back as it was without the section (`without_recollection`). Empty when the section took
    nothing away. `None`, and left out of the log, when the page has no such section, or was logged before this record
    existed and cannot say."""

    def render(self, *, for_model: bool = False) -> str:
        """One header per non-empty section, one line per entry: the person scope's five in `BUDGETS`'
        order, then each of `sections`; at most 6 000 bytes, and `REASONS_BYTES` more with reasons. `for_model` (the consult prompt) shows every line
        without its token: the model cites by quoting a line's words, and the controller resolves the quote to
        the line (`quoted`; DM-20261128-4 A2', operator 2026-11-29). Every other reader sees every token."""
        out: list[str] = []
        for level in BUDGETS:
            self._render(out, level, header(level, self.speaker), for_model)
        for heading in self.sections:
            self._render(out, heading.key, heading.header, for_model)
        return "".join(out)

    def _render(self, out: list[str], key: str, heading: str, for_model: bool) -> None:
        mine = [
            line.shown if for_model else line.render() for line in self.lines if line.level == key
        ]
        if mine:
            out.append(heading + "\n" + "".join(t + "\n" for t in mine))

    def quoted(self, quote: str) -> tuple[str, ...]:
        """The distinct tokens of the citable lines (`citable`) that `holds` the quote (DM-20261128-4 A2', §11.12
        to §11.14, §11.17). Empty when none does, and for a quote of fewer than `QUOTE_MIN_WORDS` words; more than
        one when the quote does not tell lines apart."""
        return tuple(dict.fromkeys(line.citation.token() for line in self.holding(quote)))

    def holding(self, quote: str) -> tuple[SectionLine, ...]:
        """The citable lines that `holds` the quote, in render order: another line of the same fact is not one."""
        wanted = normal_words(quote).split()
        if len(wanted) < QUOTE_MIN_WORDS:
            return ()
        return tuple(line for line in self.lines if citable(line) and holds(line.text, wanted))

    def quotes_my_own(self, quote: str) -> bool:
        """Whether the quote is held only by lines of my own acts or words (`SectionLine.mine`), which are never
        evidence of what someone told me (§11.17): the audit's reason for refusing it."""
        return bool(self.own_lines_holding(quote))

    def own_lines_holding(self, quote: str) -> tuple[SectionLine, ...]:
        """The lines of mine (`SectionLine.mine`, not `UNCITED`) that `holds` the quote, one per token. A quote that needs
        the line's reason is my own whatever the line is, and comes back without citations: what I cited then supports
        what I said, never why I did it."""
        wanted = normal_words(quote).split()
        if len(wanted) < QUOTE_MIN_WORDS:
            return ()
        found: dict[str, SectionLine] = {}
        for line in self.lines:
            if line.level in UNCITED:
                continue
            if holds(line.text, wanted):
                if line.mine:
                    found.setdefault(line.citation.token(), line)
            elif line.reason is not None and _within(line.shown, wanted):
                found.setdefault(line.citation.token(), line.model_copy(update={"cites": ()}))
        return tuple(found.values())

    def trace(self, line: SectionLine) -> tuple[tuple[str, ...], tuple[str, ...]]:
        """(sources, chain) for a line of mine (operator ruling 2026-11-30, §11.20): its recorded citations
        (`SectionLine.cites`) followed back, recursively, to shown citable lines of another person.

        A cite naming a line of mine is followed in turn, at most `TRACE_DEPTH` lines deep, never twice (the cycle
        guard). A cite naming no shown line, or ending only in lines of mine, gives nothing: the trace must end at
        another person's line or it fails. `chain` is every token visited, in order, for the evidence."""
        sources: dict[str, None] = {}
        chain: list[str] = []
        seen: set[str] = set()

        def follow(current: SectionLine, depth: int) -> None:
            token = current.citation.token()
            if token in seen:
                return
            seen.add(token)
            chain.append(token)
            for cite in current.cites:
                target = self._shown(cite)
                if target is None:
                    continue
                if citable(target):
                    sources.setdefault(target.citation.token(), None)
                    if target.citation.token() not in chain:
                        chain.append(target.citation.token())
                elif target.mine and depth < TRACE_DEPTH:
                    follow(target, depth + 1)

        follow(line, 1)
        return tuple(sources), tuple(chain)

    def _shown(self, token: str) -> SectionLine | None:
        """The shown line a recorded token names: its first event inside the line's cited ranges."""
        inner = token.strip("[]").split(",", 1)[0].lstrip("#").split("-", 1)[0]
        if not inner.isdigit():
            return None
        key = event_key(EventId(inner))
        for line in self.lines:
            if any(event_key(r.first) <= key <= event_key(r.last) for r in line.citation.ranges):
                return line
        return None

    def citations(self, *, for_model: bool = False) -> tuple[EventRange, ...]:
        """Every range any line cites, sorted. `for_model`: only the citable lines (`citable`), which are what a
        decision's `recalls` may resolve to (P6; DM-20261128-4 A5, A2'; §11.17)."""
        ranges = {
            (r.first, r.last): r
            for line in self.lines
            if not for_model or citable(line)
            for r in line.citation.ranges
        }
        return tuple(sorted(ranges.values(), key=lambda r: (event_key(r.first), event_key(r.last))))


def citable(line: SectionLine) -> bool:
    """Whether a recall may resolve to the line: not a "People I know" line (`UNCITED`, A5) and not a record of my
    own act or words (`mine`, §11.17)."""
    return line.level not in UNCITED and not line.mine


WORD = re.compile(r"\w+")


def normal_words(text: str) -> str:
    """`text` as its words only, for quote matching (DM-20261128-4 A2'): Unicode NFKC, case-folded, every run of
    letters and digits kept and joined by single spaces; punctuation, quote marks, dashes and spacing dropped.
    `«Same locker code.»` and `same locker code` are equal; `EZY-0795` is `ezy 0795`."""
    return " ".join(WORD.findall(unicodedata.normalize("NFKC", text).casefold()))


TRACE_DEPTH = 3
"""How many lines of mine a trace may pass through (§11.20): my reply, a reply it rested on, and one more."""
QUOTE_MIN_WORDS = 2
"""The fewest words a quote may have (red team 565-aprime §2): one word alone is too weak to name a line."""
SPEECH_OPEN = "«"
SPEECH_CLOSE = "»"


def holds(text: str, wanted: list[str]) -> bool:
    """Whether a memory line holds a quote's normalized words (`wanted`) as a whole run of its own words, with at
    least `QUOTE_MIN_WORDS` of the matched words inside the words said (`said_span`). The whole line may be quoted,
    its `Day 1 07:07: Vera said to me:` prefix included, as a model copies it (§11.14), and that prefix still tells an
    echoed line from its echo; but a quote never resolves on the time or the attribution alone (red team
    565-aprime §2)."""
    words = normal_words(text).split()
    first, end = said_span(text)
    size = len(wanted)
    for start in range(len(words) - size + 1):
        if words[start : start + size] == wanted:
            inside = min(start + size, end) - max(start, first)
            if inside >= QUOTE_MIN_WORDS:
                return True
    return False


def _within(text: str, wanted: list[str]) -> bool:
    """Whether `wanted` is a whole run of the text's words."""
    words, size = normal_words(text).split(), len(wanted)
    return any(words[at : at + size] == wanted for at in range(len(words) - size + 1))


def said_span(text: str) -> tuple[int, int]:
    """The word positions `[first, end)` of the words said in a line, in `normal_words(text)`: those inside `«…»` (to
    the end of the line when it was cut before `»`); a line that reports no speech (an episode, a fact) is all
    said."""
    opened = text.find(SPEECH_OPEN)
    if opened < 0:
        return 0, len(normal_words(text).split())
    first = len(normal_words(text[:opened]).split())
    rest = text[opened + len(SPEECH_OPEN) :]
    closed = rest.rfind(SPEECH_CLOSE)
    said = rest if closed < 0 else rest[:closed]
    return first, first + len(normal_words(said).split())


def cut(text: str, citation: Citation) -> str:
    """`text`, shortened at a character boundary with an ellipsis so that the line with its citation
    token is at most `LINE_BYTES` bytes."""
    room = LINE_BYTES - len(citation.token().encode("utf-8")) - 1
    if len(text.encode("utf-8")) <= room:
        return text
    room -= len(ELLIPSIS.encode("utf-8"))
    kept = text.encode("utf-8")[:room].decode("utf-8", errors="ignore")
    return kept.rstrip() + ELLIPSIS


class _Section:
    def __init__(self, level: SectionLevel, budgets: Budgets, speaker: str | None = None) -> None:
        self.level: SectionLevel = level
        self.budget = budgets[level]
        self.used = len(header(level, speaker).encode("utf-8")) + 1
        self.lines: list[SectionLine] = []
        self.full = False

    def offer(self, text: str, citation: Citation, *, mine: bool = False) -> bool:
        """Adds the line if it fits the section's bounds; once one does not, the section is full."""
        if self.full:
            return False
        line = SectionLine(level=self.level, text=cut(text, citation), citation=citation, mine=mine)
        size = len(line.render().encode("utf-8")) + 1
        if len(self.lines) == self.budget.lines or self.used + size > self.budget.bytes:
            self.full = True
            return False
        self.lines.append(line)
        self.used += size
        return True


def retrieve(
    store: SeatView, query: RecallQuery, budgets: Budgets = BUDGETS, window_s: int = DAY_S
) -> MemorySection:
    """The person scope's five sections. `budgets` and `window_s` are its parameters (the defaults are
    today's, so every statement runs as before); headers are always `BUDGETS`'s."""
    names = NameBook.load(store)
    speaker = None if query.speaker is None else names.person(query.speaker)
    lines: list[SectionLine] = _with(store, query, speaker, budgets)
    lines += _stable(store, query, names, budgets)
    lines += _chapters(store, budgets)
    shown = _episodes(store, query, budgets)
    lines += shown.lines
    said = [event_key(line.citation.ranges[0].first) for line in lines if line.level == "with"]
    covered = shown.covered + [(key, key) for key in said]
    lines += _recent(store, query, covered, budgets, window_s)
    return MemorySection(lines=tuple(lines), speaker=speaker if said else None)


def with_reasons(section: MemorySection, store: SeatView) -> MemorySection:
    """`section` with my own reasons beside the acts it already remembers, the newest first, while they fit
    `REASONS_BYTES`. Called after the memories are chosen, which are then the same with a reason or without. Which facts
    are of my acts is what `provenance.reasons` knows; a line can carry one where it is a record of my own or tells one
    fact. A summary that begins with my act, or a row about somebody else's doing that rests on it, never does."""
    why, left = provenance.reasons(store), REASONS_BYTES
    beside: dict[str, Reason] = {}
    can = [line for line in section.lines if _can_carry_a_reason(line)]
    for line in sorted(can, key=_first_key, reverse=True):
        reason = why.get(_first_key(line))
        if reason is None:
            continue
        left -= len(f" ({reason.beside()})".encode())
        if left < 0:
            break
        beside[line.citation.token()] = reason
    lines = tuple(
        line.model_copy(update={"reason": beside.get(line.citation.token())})
        if _can_carry_a_reason(line)
        else line
        for line in section.lines
    )
    return section.model_copy(update={"lines": lines})


def _can_carry_a_reason(line: SectionLine) -> bool:
    return line.level in ONE_FACT or (line.mine and line.level not in UNCITED)


def _first_key(line: SectionLine) -> EventKey:
    return event_key(line.citation.ranges[0].first)


def _with(
    store: SeatView, query: RecallQuery, speaker: str | None, budgets: Budgets
) -> list[SectionLine]:
    """The first `WITH_FIRST` and then the newest exchanges with the speaker, shown oldest first. Two
    bounded reads of the seat's held records (`access ⋈ fact`) whose participants (`fact_who` roles 1
    and 3) are exactly the seat and the speaker: schema 3's `l0`/`l0_who` read, ported to schema 4 with
    the same order and limits (pr-p6c-fgd §9, D-P6c-3); `involved` is derived, as S28-a does (F-S28a-7)."""
    if query.speaker is None:
        return []
    section = _Section("with", budgets, speaker)
    kinds = ",".join("?" * len(EXCHANGE_KINDS))
    sql = (
        "SELECT a.event_key, f.at, a.gist, a.mine FROM access a JOIN fact f ON f.event_key = a.event_key "
        "JOIN fact_who w ON w.event_key = a.event_key AND w.role IN (1, 3) AND w.entity = ? "
        f"WHERE a.seat = ? AND f.kind IN ({kinds}) AND f.at <= ? AND a.event_key != ? "
        "AND EXISTS (SELECT 1 FROM fact_who m WHERE m.event_key = a.event_key "
        "AND m.role IN (1, 3) AND m.entity = ?) "
        "AND NOT EXISTS (SELECT 1 FROM fact_who o WHERE o.event_key = a.event_key "
        "AND o.role IN (1, 3) AND o.entity != ? AND o.entity != ?) ORDER BY a.event_key "
    )
    heard = "" if query.heard is None else event_key(query.heard)
    me = store.me
    arguments = (
        query.speaker,
        store.seat_id,
        *EXCHANGE_KINDS,
        query.at,
        heard,
        me,
        query.speaker,
        me,
    )
    rows: list[tuple[str, int, str, int]] = store.connection.execute(
        sql + "ASC LIMIT ?", (*arguments, WITH_FIRST)
    ).fetchall()
    rows += store.connection.execute(
        sql + "DESC LIMIT ?", (*arguments, max(0, section.budget.lines - WITH_FIRST))
    ).fetchall()
    nights = Nights.load(store)
    for key, at, gist, mine in sorted(set(rows)):
        if not section.offer(
            nights.told(at, event_of(key), gist),
            Citation.of(event_of(key)),
            mine=bool(mine),
        ):
            break
    return section.lines


def _stable(
    store: SeatView, query: RecallQuery, names: NameBook, budgets: Budgets
) -> list[SectionLine]:
    section = _Section("L3", budgets)
    met = {fact.entity: fact for fact in stable_facts(store, section.budget.lines)}
    words = {tie.entity: read(tie.words, names).text for tie in query.ties}
    order = list(met)
    if words:
        met |= stable_facts_about(store, {*query.counterparts, *words})
        present = [person for person in query.counterparts if person in words or person in met]
        order = list(dict.fromkeys([*present, *words, *order]))
    for person in order:
        fact = met.get(person)
        if names.name(person) is None:
            continue
        if person in words:
            text = tie_text(person, words[person], fact, names)
        elif fact is not None:
            text = stable_text(fact, names)
        else:
            continue
        if not section.offer(text, Citation.of() if fact is None else fact.citation()):
            break
    return section.lines


def _chapters(store: SeatView, budgets: Budgets) -> list[SectionLine]:
    section = _Section("L2", budgets)
    for chapter in chapters(store, section.budget.lines):
        if not section.offer(chapter.prose or chapter.text, chapter.citation()):
            break
    return section.lines


@dataclass(frozen=True)
class _Shown:
    lines: list[SectionLine]
    covered: list[tuple[EventKey, EventKey]]


def _episodes(store: SeatView, query: RecallQuery, budgets: Budgets) -> _Shown:
    section = _Section("L1", budgets)
    seen: set[int] = set()
    covered: list[tuple[EventKey, EventKey]] = []

    def offer(episodes: Iterable[Episode]) -> None:
        for episode in episodes:
            if episode.number in seen:
                continue
            if not section.offer(episode.prose or episode.text, episode.citation()):
                return
            seen.add(episode.number)
            covered.append((event_key(episode.first), event_key(episode.last)))

    if query.counterparts:
        marks = ",".join("?" * len(query.counterparts))
        offer(
            load_episodes(
                store,
                f"closed = 1 AND episode IN (SELECT episode FROM episode_who WHERE seat = ? AND "
                f"entity IN ({marks})) ORDER BY episode DESC",
                (store.seat_id, *query.counterparts),
            )
        )
    terms = fts.query_terms(query.words)
    if terms and not section.full:
        offer(_matching(store, terms))
    return _Shown(section.lines, covered)


def _matching(store: SeatView, terms: Sequence[str]) -> list[Episode]:
    """Closed episodes holding a notable record that matches a term, or whose own text or prose holds
    it, most distinct terms first, then newest, then by first Event ID. The second set reaches an episode
    whose records retention merged into it (pr-fg-b §5.10)."""
    matched: dict[int, int] = {}
    for term in terms:
        found = set(_episodes_matching(store, term))
        found |= set(_episode_text_matching(store, term))
        for number in found:
            matched[number] = matched.get(number, 0) + 1
    if not matched:
        return []
    marks = ",".join("?" * len(matched))
    found = load_episodes(store, f"episode IN ({marks})", tuple(matched))
    return sorted(found, key=lambda e: (-matched[e.number], -e.closed_at, event_key(e.first)))


def _episodes_matching(store: SeatView, term: str) -> list[int]:
    """This seat's closed episodes holding a notable record of its own whose gist matches `term`."""
    if store.fts:
        sql = (
            "SELECT DISTINCT e.episode FROM access_text JOIN access a ON a.rowid = access_text.rowid "
            "JOIN episodes e ON e.seat = a.seat AND a.event_key BETWEEN e.first_key AND e.last_key "
            "WHERE access_text MATCH ? AND a.seat = ? AND e.closed = 1"
        )
        argument = fts.fts_string(term)
    else:
        sql = (
            "SELECT DISTINCT e.episode FROM access a JOIN episodes e "
            "ON e.seat = a.seat AND a.event_key BETWEEN e.first_key AND e.last_key "
            "WHERE a.salience = 'notable' AND a.gist LIKE ? ESCAPE '\\' AND a.seat = ? "
            "AND e.closed = 1"
        )
        argument = fts.like_pattern(term)
    rows: list[tuple[int]] = store.connection.execute(sql, (argument, store.seat_id)).fetchall()
    return [number for (number,) in rows]


def _episode_text_matching(store: SeatView, term: str) -> list[int]:
    """Closed episodes whose summary text or prose holds `term` literally (`LIKE … ESCAPE`, P4-4). Over at
    most the seat's episodes, which the retention bound limits."""
    pattern = fts.like_pattern(term)
    rows: list[tuple[int]] = store.connection.execute(
        "SELECT episode FROM episodes WHERE seat = ? AND closed = 1 AND "
        "(text LIKE ? ESCAPE '\\' OR prose LIKE ? ESCAPE '\\')",
        (store.seat_id, pattern, pattern),
    ).fetchall()
    return [number for (number,) in rows]


def _recent(
    store: SeatView,
    query: RecallQuery,
    covered: list[tuple[EventKey, EventKey]],
    budgets: Budgets,
    window_s: int,
) -> list[SectionLine]:
    section = _Section("L0", budgets)
    rows: list[tuple[str, int, str, int]] = store.connection.execute(
        "SELECT a.event_key, f.at, a.gist, a.mine FROM access a JOIN fact f ON f.event_key = a.event_key "
        "WHERE a.seat = ? AND a.salience = 'notable' AND f.at > ? AND f.at <= ? "
        "ORDER BY a.event_key DESC",
        (store.seat_id, query.at - window_s, query.at),
    ).fetchall()
    nights = Nights.load(store)
    for key, at, gist, mine in rows:
        if any(first <= key <= last for first, last in covered):
            continue
        event = event_of(key)
        if not section.offer(
            nights.told(at, event_of(key), gist),
            Citation.of(event),
            mine=bool(mine),
        ):
            break
    return section.lines
