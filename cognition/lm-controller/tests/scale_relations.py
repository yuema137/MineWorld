"""AS28-12''s measurements and relations (step-28 §15.1, approved 2026-12-06), apart from the scale harness's runs.

- **The shareable part (a):** a home's `fact`, `access` and `fact_who` lines against the seats' `l0` and `l0_who`
  bytes, and rho (distinct held facts ÷ held copies, §7.3).
- **Private bytes (b):** a seat view's bytes less its `l0` and `l0_who`: what sharing can never deduplicate.
- **The window relations of the probe (§15.1.6):** R-W0, no L0 record older than the last daily pass outside the
  open episode except a keepsake; R-W1, no closed episode past `l1_weeks` in a week with a chapter except one that
  holds a keepsake. Each also counts what it covered, so a relation that examined nothing is reported, never passed.

Everything is read through `SeatView.row_bytes` and the home's dump lines: the same rows and bytes the bound is
measured on. Nothing here writes.
"""

from __future__ import annotations

from collections import Counter
from dataclasses import dataclass

from mineworld_cognition.forgetting.consolidate import ConsolidateParameters
from mineworld_cognition.memory.home import MemoryHome, SeatView
from mineworld_cognition.memory.home.encoding import Cell
from mineworld_cognition.memory.render.conversation import EXCHANGE_KINDS

DAY = 86_400
WEEK = 604_800
SHARED_TAGS = ('["fact",', '["access",', '["fact_who",')
"""The home dump's lines that hold what seats share: the fact envelope, its holders and its participants."""
SHAREABLE_TABLES = ("l0", "l0_who")
"""The seat-view tables those lines stand for."""

type Row = dict[str, Cell]


@dataclass(frozen=True)
class HomeShare:
    shared_physical: int
    """The bytes of the home's `fact`, `access` and `fact_who` lines, newlines included."""
    distinct_held: int
    held_copies: int


@dataclass(frozen=True)
class Windows:
    """R-W0 and R-W1 for one seat: how much each covered and how many items broke it."""

    rw0_covered: int
    rw0_broken: int
    rw1_covered: int
    rw1_broken: int


def home_share(home: MemoryHome) -> HomeShare:
    """The shareable part's physical bytes and rho's counts, from the dump lines and the held-copy relation."""
    shared = sum(
        len(line.encode("utf-8")) + 1 for line in home.dump_lines() if line.startswith(SHARED_TAGS)
    )
    db = home.connection
    distinct: int = db.execute("SELECT count(*) FROM fact").fetchone()[0]
    copies: int = db.execute("SELECT count(*) FROM access").fetchone()[0]
    return HomeShare(shared, distinct, copies)


def shareable_bytes(view: SeatView) -> int:
    """The seat view's `l0` and `l0_who` bytes: what the seat would store alone of the shareable part."""
    return sum(size for table in SHAREABLE_TABLES for _, size in view.row_bytes(table))


def private_bytes(view: SeatView) -> int:
    """The seat view's bytes that sharing cannot deduplicate (AS28-12' (b))."""
    return view.size() - shareable_bytes(view)


def _text(row: Row, name: str) -> str:
    value = row[name]
    assert isinstance(value, str), name
    return value


def _number(row: Row, name: str) -> int:
    value = row[name]
    assert isinstance(value, int), name
    return value


def windows(view: SeatView, last_pass: int, parameters: ConsolidateParameters) -> Windows:
    """R-W0 and R-W1 at `last_pass`, the world instant of the seat's last daily pass, for `consolidate`."""
    who: dict[str, list[str]] = {}
    for row, _ in view.row_bytes("l0_who"):
        who.setdefault(_text(row, "event_key"), []).append(_text(row, "entity"))
    records = [row for row, _ in view.row_bytes("l0")]
    episodes = [row for row, _ in view.row_bytes("episodes")]
    chapters = [row for row, _ in view.row_bytes("chapters")]

    def keepsake(row: Row) -> bool:
        """An exchange record with exactly one counterpart: what `consolidate`'s keepsakes may keep."""
        return (
            _text(row, "kind") in EXCHANGE_KINDS and len(who.get(_text(row, "event_key"), [])) == 1
        )

    open_ranges = [
        (_text(one, "first_key"), _text(one, "last_key"))
        for one in episodes
        if _number(one, "closed") == 0
    ]

    def in_open(key: str) -> bool:
        return any(first <= key <= last for first, last in open_ranges)

    # R-W0: every held record older than the last pass lies in the open episode or is a keepsake, at most
    # `keepsakes` per counterpart. Covered: the records of the closed episodes older than the pass, held or merged.
    stale = [
        row
        for row in records
        if _number(row, "at") < last_pass and not in_open(_text(row, "event_key"))
    ]
    per_counterpart: Counter[str] = Counter()
    broken0 = 0
    for row in stale:
        if not keepsake(row):
            broken0 += 1
            continue
        per_counterpart[who[_text(row, "event_key")][0]] += 1
    broken0 += sum(max(0, count - parameters.keepsakes) for count in per_counterpart.values())
    covered0 = sum(
        _number(one, "records")
        for one in episodes
        if _number(one, "closed") == 1 and _number(one, "closed_at") < last_pass
    )

    # R-W1: a closed episode past the window, in a week that has a chapter, survives only with a keepsake.
    # Covered: every episode a past-window chapter stands for, merged or surviving.
    horizon = last_pass - parameters.l1_weeks * WEEK
    weeks = {_number(one, "week") for one in chapters}
    kept_in: set[int] = set()
    for row in records:
        if keepsake(row):
            key = _text(row, "event_key")
            for one in episodes:
                if _text(one, "first_key") <= key <= _text(one, "last_key"):
                    kept_in.add(_number(one, "episode"))
    broken1 = sum(
        1
        for one in episodes
        if _number(one, "closed") == 1
        and _number(one, "closed_at") < horizon
        and _number(one, "day") // 7 in weeks
        and _number(one, "episode") not in kept_in
    )
    covered1 = sum(
        _number(one, "last_episode") - _number(one, "first_episode") + 1
        for one in chapters
        if _number(one, "last_at") < horizon
    )
    return Windows(covered0, broken0, covered1, broken1)
