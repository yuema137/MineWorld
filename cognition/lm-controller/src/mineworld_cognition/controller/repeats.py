"""What my memory holds of one conversation, up to a line spoken to me (pr-conversation-closings D-CC-9 G3, G5).

Read from the seat's memory store only, never from process memory, so a resumed lockstep seat reads the same thing an
uninterrupted one did (`ARC-383`). The store holds each `spoke` as its gist, `<who> said to me: «<words>»`, with the
words cut at `QUOTE_LIMIT` characters; the words are read back from between the last `«` and the closing `»`, which
`quote` guarantees are the gist's own (a `«` or `»` inside the words becomes `"`).

A conversation is the pack's own: it begins with the `conversation-started` fact between the pair and ends with
their `conversation-ended` (D-CC-3). Only facts whose people are exactly me and the speaker count.

Memory does not always hold the boundaries. The day's retention pass consolidates the day's records into episodes and
keeps the `spoke` lines but not a conversation's start or end (ledger §14, D-b7), and a loop that runs on overnight is
exactly the case the repeat guard is for. So the boundary is rebuilt from the held lines with the pack's own start rule
(`continues_a_conversation`): a line more than `GAP_S` after the pair's previous line begins a new conversation. The
current conversation therefore begins at the nearest of: a held `conversation-started`; the first line after a held
`conversation-ended`; the first line after a silence longer than `GAP_S`; the oldest held line. `GAP_S` is the pack's
default `gap`. A world that sets a longer gap is undercounted here (fewer lines, a later start), which errs towards
consulting; red team #819 (ledger §14.9).
"""

from __future__ import annotations

import unicodedata
from dataclasses import dataclass

from mineworld_sdk.wire.ids import EntityId, EventId

from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.records import event_key
from mineworld_cognition.memory.render import QUOTE_LIMIT

GAP_S = 300
"""conversation's default `gap` in world seconds: a pair silent longer than this begins a new conversation."""
WINDOW = 3
"""The speaker's previous lines to me a repeat is judged against: `loop_share.py`'s pre-registered window."""
SPOKE = "spoke"
STARTED = "conversation-started"
ENDED = "conversation-ended"
CUT = "…"


@dataclass(frozen=True)
class Exchange:
    """A line spoken to me and its conversation, as my memory holds them.

    `words`: the line's words as held, or `None` when the line is not held; `at`: its world second. `since`: the world second the
    current conversation started as memory holds it (the module's rule); `None` only when the line is not held.
    `lines`: the current conversation's held lines up to and including this one. `earlier`: the speaker's previous lines to me as held,
    newest first, at most `WINDOW`, across conversations (the measure's window is per speaker and listener)."""

    words: str | None
    at: int
    since: int | None
    lines: int
    earlier: tuple[str, ...]


UNKNOWN = Exchange(words=None, at=0, since=None, lines=0, earlier=())


def exchange(store: SeatView, speaker: EntityId, line: EventId) -> Exchange:
    """The conversation of `line`, a `spoke` of `speaker` to me, from the facts my memory holds at or before it."""
    key = event_key(line)
    rows = store.connection.execute(
        "SELECT a.event_key, f.kind, f.at, a.gist, a.mine FROM access a "
        "JOIN fact f ON f.event_key = a.event_key "
        "WHERE a.seat = ? AND a.event_key <= ? AND f.kind IN (?, ?, ?) "
        "AND EXISTS (SELECT 1 FROM fact_who w WHERE w.event_key = a.event_key AND w.entity = ?) "
        "AND NOT EXISTS (SELECT 1 FROM fact_who w WHERE w.event_key = a.event_key "
        "AND w.entity NOT IN (?, ?)) "
        "ORDER BY a.event_key DESC",
        (store.seat_id, key, SPOKE, STARTED, ENDED, speaker, store.me, speaker),
    )
    first = rows.fetchone()
    if first is None or first[0] != key or first[1] != SPOKE or first[4]:
        return UNKNOWN
    words = held_words(first[3])
    talking, since, lines = True, first[2], 1
    earlier: list[str] = []
    for _, kind, at, gist, mine in rows:
        if kind == SPOKE:
            if talking and since - at > GAP_S:
                talking = False
            elif talking:
                lines, since = lines + 1, at
            if not mine and len(earlier) < WINDOW:
                earlier.append(held_words(gist))
        elif talking:
            talking = False
            if kind == STARTED:
                since = at
        if not talking and len(earlier) == WINDOW:
            break
    return Exchange(words=words, at=first[2], since=since, lines=lines, earlier=tuple(earlier))


def normal(text: str) -> str:
    """The guard's normal form (G5): `loop_share.py`'s (NFC, casefold, punctuation removed, whitespace collapsed)
    with one deliberate difference, M1 of red team #811: digits are **kept**, so "I'll pay 5" and "I'll pay 7"
    differ. A consult guard must never drop content; the measure may fold digits. The shared vectors in
    `tests/fixtures/loop_share_vectors.json` pin both the agreement and the difference."""
    text = unicodedata.normalize("NFC", text).casefold()
    text = "".join(" " if unicodedata.category(ch).startswith("P") else ch for ch in text)
    return " ".join(text.split())


def repeated(held: Exchange) -> bool:
    """G5 (a): the line, in the guard's normal form, equals one of the speaker's previous `WINDOW` lines to me. A
    line memory holds cut is never a repeat, nor a line memory does not hold."""
    if held.words is None or cut(held.words):
        return False
    form = normal(held.words)
    return any(not cut(words) and normal(words) == form for words in held.earlier)


def held_words(gist: str) -> str:
    """The words of a `spoke` gist: between its last `«` and its closing `»`."""
    opened = gist.rfind("«")
    if opened < 0 or not gist.endswith("»"):
        return gist
    return gist[opened + 1 : -1]


def cut(words: str) -> bool:
    """Whether held words were cut at `QUOTE_LIMIT`: what follows the cut is not held, so two cut lines are never
    known to be equal."""
    return len(words) == QUOTE_LIMIT and words.endswith(CUT)
