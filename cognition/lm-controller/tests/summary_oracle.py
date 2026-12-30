"""The C-4 oracle (step-28 §9.2 (a) … (c), as read by pr-s28b F-S28b-8 … F-S28b-10; §6.3): summaries never contradict
the detail that survives them. Test-only; it imports nothing of the code under test.

Its inputs are a seat view's canonical dump, the facts the seat perceived (in order) and the seat's entity. The
dump is parsed with the column order of `ARC-101`'s note (the seat view's tables, written here, not read from
the schema module): ids and keys are numbers in the dump and are compared as numbers here.

The **oracle's own episode sequence** is derived from the facts by D-P4-7's three rules, transcribed from the
text of `compress/episodes.py`'s docstring, never by calling it: a record joins the open episode when it follows
the previous record by at most 1 800 s, falls on the episode's day (`at // 86 400`), and does not move the seat to
another place. Only the seat's own `arrived` and `person-entered-place` move it (#1090); while no place is known,
such a record or a `notable` one with a place gives it, and an open episode that holds only `ambient` records takes that
place and begins there. Otherwise it closes the open episode and opens the next, which keeps the
place where the seat is. Its counterparts are the union of those of its records that have no place or its own, a
record's being the fact's participants other than the seat. A
record is `ambient` when it is another person's coming or going (F-P4-2) or walk (QFGb-6): an `arrived`,
`person-entered-place`, `walk-started` or `walk-ended` fact whose `person` is not the seat. So is the seat's own
`arrived`, except where it stood when the world began. So is a fact of a kind without words, unless
an action stated it, and a name or a first acquaintance at genesis, which stand on the page of themselves.

Checks:

- **(a)** every episode in the dump is an episode of the oracle's sequence (same first key) with the same day,
  place, last key, record count and counterparts; every perceived id it spans falls on its day. Every chapter's
  cited ids (the perceived ids in its ranges) fall in its week; its first and last keys are the smallest and
  largest of them and its first and last times theirs.
- **(b)** every retained record lies in a surviving episode — never only in a chapter's ranges or the forgotten
  set — and in the oracle's episode that holds it.
- **(c)** a retained record's day is its episode's; a retained record of the seat's own movement has its episode's
  place.
"""

from __future__ import annotations

import json
from bisect import bisect_right
from collections.abc import Sequence
from dataclasses import dataclass, field

from mineworld_sdk.wire.contract import ActionCause, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId

DAY = 86_400
WEEK_DAYS = 7
GAP = 1_800
AMBIENT_KINDS = frozenset({"arrived", "person-entered-place", "walk-started", "walk-ended"})
TOLD_KINDS = frozenset(
    {
        "arrived",
        "became-acquainted",
        "conversation-ended",
        "conversation-started",
        "listed",
        "named",
        "person-entered-place",
        "price-set",
        "relationship-changed",
        "sold",
        "spoke",
        "walk-ended",
        "walk-started",
        "withdrawn",
    }
)
"""The kinds the controller has a sentence for, written here. A fact its pack worded carries the words itself."""
STANDING_KINDS = frozenset({"acquaintance-authored", "named"})
COLUMNS: dict[str, tuple[str, ...]] = {
    "meta": ("key", "value"),
    "l0": ("event_id", "at", "kind", "place", "salience"),
    "episodes": (
        "episode",
        "day",
        "place",
        "first_key",
        "last_key",
        "opened_at",
        "closed_at",
        "closed",
        "records",
    ),
    "episode_who": ("episode", "entity"),
    "chapters": (
        "week",
        "first_episode",
        "last_episode",
        "text",
        "prose",
        "prose_key",
        "first_key",
        "last_key",
        "first_at",
        "last_at",
    ),
    "chapter_ranges": ("week", "first_key", "last_key"),
}
"""The leading columns read, per table, in the seat view's dump order (`ARC-101`'s note; pr-s28a §5.4)."""

type Row = dict[str, object]


def _number(value: object) -> int:
    assert isinstance(value, int), value
    return value


def parse(dump: bytes) -> dict[str, list[Row]]:
    tables: dict[str, list[Row]] = {}
    for line in dump.decode("utf-8").splitlines():
        cells: list[object] = json.loads(line)
        table = str(cells[0])
        if table in COLUMNS:
            tables.setdefault(table, []).append(dict(zip(COLUMNS[table], cells[1:], strict=False)))
    return tables


@dataclass
class OracleEpisode:
    first: int
    last: int
    day: int
    place: str | None
    opened_at: int
    records: int = 0
    told: bool = False
    people: list[tuple[str | None, set[str]]] = field(
        default_factory=list[tuple[str | None, set[str]]]
    )
    who: set[str] = field(default_factory=set[str])


def _moved(fact: PerceivedEvent, me: EntityId) -> bool:
    return fact.event_type in ("arrived", "person-entered-place") and _person(fact) == me


def _person(fact: PerceivedEvent) -> object:
    body = fact.payload.payload
    person = body.get("person") if isinstance(body, dict) else None
    return person.get("entity") if isinstance(person, dict) else None


def _ambient(fact: PerceivedEvent, me: EntityId) -> bool:
    if fact.wording is None and fact.event_type not in TOLD_KINDS:
        return not isinstance(fact.caused_by, ActionCause)
    if fact.caused_by == "world_genesis" and fact.event_type in STANDING_KINDS:
        return True
    if fact.event_type not in AMBIENT_KINDS:
        return False
    entity = _person(fact)
    if entity == me:
        return fact.event_type == "arrived" and fact.caused_by != "world_genesis"
    return isinstance(entity, str)


def episodes(facts: Sequence[PerceivedEvent], me: EntityId) -> list[OracleEpisode]:
    """D-P4-7's sequence over `facts` (module docstring)."""
    out: list[OracleEpisode] = []
    last_at = 0
    for fact in facts:
        number = int(fact.id)
        place = None if fact.place is None else str(fact.place.entity)
        current = out[-1] if out else None
        shows = place is not None and (_moved(fact, me) or not _ambient(fact, me))
        fits = current is not None and fact.at - last_at <= GAP and fact.at // DAY == current.day
        if current is not None and fits and shows and place != current.place:
            if current.place is None and not current.told:
                current.place, current.opened_at = place, fact.at
            elif current.place is None or _moved(fact, me):
                fits = False
        if not fits:
            here = None if current is None else current.place
            if _moved(fact, me) or (here is None and not _ambient(fact, me)):
                here = place or here
            current = OracleEpisode(number, number, fact.at // DAY, here, fact.at)
            out.append(current)
        assert current is not None
        current.last = number
        current.records += 1
        current.told = current.told or not _ambient(fact, me)
        current.people.append((place, {str(p) for p in fact.participants if p != me}))
        last_at = fact.at
    for each in out:
        each.who = {
            one for place, some in each.people if place in (None, each.place) for one in some
        }
    return out


def check(dump: bytes, perceived: Sequence[PerceivedEvent], me: EntityId) -> None:
    """C-4 (a) … (c) for one seat view, against the facts it perceived up to its `newest`."""
    tables = parse(dump)
    meta = {str(row["key"]): row["value"] for row in tables.get("meta", [])}
    newest = meta.get("newest")
    upto = [f for f in perceived if newest is not None and int(f.id) <= _number(newest)]
    at = {int(f.id): f.at for f in upto}
    ids = sorted(at)
    moved = {int(f.id) for f in upto if _moved(f, me)}
    sequence = {each.first: each for each in episodes(upto, me)}
    who: dict[int, set[str]] = {}
    for row in tables.get("episode_who", []):
        who.setdefault(_number(row["episode"]), set()).add(str(row["entity"]))
    dumped = tables.get("episodes", [])
    for row in dumped:
        first, last = _number(row["first_key"]), _number(row["last_key"])
        derived = sequence.get(first)
        assert derived is not None, (
            f"(a) episode {row['episode']} at {first} is no episode of the facts"
        )
        opened = _number(row["opened_at"])
        found = (_number(row["day"]), row["place"], last, _number(row["records"]), opened)
        assert found == (
            derived.day,
            derived.place,
            derived.last,
            derived.records,
            derived.opened_at,
        ), f"(a) episode {row['episode']}: {found} against the facts' {derived}"
        assert who.get(_number(row["episode"]), set()) == derived.who, (
            f"(a) counterparts of {first}"
        )
        spanned = ids[bisect_right(ids, first - 1) : bisect_right(ids, last)]
        assert all(at[i] // DAY == derived.day for i in spanned), f"(a) episode {first} spans days"
    ranges: dict[int, list[tuple[int, int]]] = {}
    for row in tables.get("chapter_ranges", []):
        ranges.setdefault(_number(row["week"]), []).append(
            (_number(row["first_key"]), _number(row["last_key"]))
        )
    for row in tables.get("chapters", []):
        week = _number(row["week"])
        cited = [
            i
            for a, b in ranges.get(week, [])
            for i in ids[bisect_right(ids, a - 1) : bisect_right(ids, b)]
        ]
        assert cited, f"(a) chapter {week} cites no perceived id"
        assert all(at[i] // DAY // WEEK_DAYS == week for i in cited), (
            f"(a) chapter {week} spans weeks"
        )
        assert (_number(row["first_key"]), _number(row["last_key"])) == (min(cited), max(cited)), (
            f"(a) chapter {week}'s keys"
        )
        assert (_number(row["first_at"]), _number(row["last_at"])) == (
            at[min(cited)],
            at[max(cited)],
        ), f"(a) chapter {week}'s times"
    spans = sorted((_number(r["first_key"]), _number(r["last_key"]), r) for r in dumped)
    starts = [first for first, _, _ in spans]
    for record in tables.get("l0", []):
        key = _number(record["event_id"])
        index = bisect_right(starts, key) - 1
        assert index >= 0 and spans[index][1] >= key, (
            f"(b) record {key} lies in no surviving episode"
        )
        _, _, episode = spans[index]
        assert _number(record["at"]) // DAY == _number(episode["day"]), f"(c) record {key}'s day"
        if key in moved:
            assert record["place"] == episode["place"], f"(c) record {key}'s place"
