"""Replays recorded sessions through the memory home and measures what each retrieval design would have shown.

Offline and read only: no model, no network. For every recorded consult the seat's perceived facts up to that consult are
ingested again, each arm fills the memory section, and every own act is looked up in the lines shown, by cited fact.

    replay.py --sessions DIR --streams DIR SESSION...

`--sessions/SESSION/cognition-state` holds the recorded decision logs and home; `--streams/SESSION/<seat>.jsonl` holds
`mineworld perceived --save SAVE --person SEAT --json WORLD`. Run it with the `mineworld_cognition` package of the build that
recorded the sessions; `validate` reports how many recorded lines the replay reproduces. EXPLORATORY.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import re
import sqlite3
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass, replace
from pathlib import Path

import mineworld_cognition.memory  # noqa: F401 - first: `compress` and `memory` import each other
from mineworld_cognition.compress import summarize
from mineworld_cognition.memory.home import MemoryHome
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import (
    Citation,
    StoreIdentity,
    event_key,
    event_of,
)
from mineworld_cognition.memory.retention.absorb import absorb
from mineworld_cognition.memory.retention import Merge
from mineworld_cognition.memory.retention.registry import (
    PolicyRegistry,
    RegisteredPolicy,
)
from mineworld_cognition.memory.retention.selection import MemoryPolicyChoice, resolve
from mineworld_cognition.memory.scopes.interface import RecallQuery
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, WorldInstanceId

# The package exports functions of these two names, which hide the modules.
ingest_module = sys.modules["mineworld_cognition.memory.ingest"]
R = sys.modules["mineworld_cognition.memory.retrieve"]
DAY = 86_400
PROMISE = re.compile(r"\bI('ll| will| promise|'m going to| am going to)\b", re.I)
ANSWER_S = 600
HOUSEKEEPING = {
    "arrived",
    "person-entered-place",
    "walk-started",
    "walk-ended",
    "stopped-short",
    "gave-way",
    "named",
    "appeared",
    "agenda-changed",
    "alarm-set",
    "place-shaped",
    "conversation-started",
    "conversation-ended",
}


# ---------------------------------------------------------------- recorded gists: owners' wordings are not in `perceived --json`
class Wordings:
    """The recorded line of a fact where the log shows one; for `voted` and other worded kinds, the owner's sentence."""

    def __init__(self) -> None:
        self.text: dict[int, str] = {}
        self.stand_in: dict[tuple[str, bool], str] = {}

    def of(self, fact: PerceivedEvent, me: EntityId) -> str | None:
        if (known := self.text.get(int(fact.id))) is not None:
            return known
        if fact.event_type == "voted" and me in fact.participants:
            p = fact.payload.payload
            return f"I voted {p['choice']} on ballot {p['ballot']}."
        return self.stand_in.get((fact.event_type, me in fact.participants))


WORDED = {
    "money-transferred",
    "shift-started",
    "shift-ended",
    "wage-due",
    "late-for-shift",
    "ballot-opened",
    "ballot-closed",
    "hired",
    "provision-enacted",
    "provision-repealed",
    "wage-deduction-due",
    "notice-published",
}
wordings = Wordings()
original_render = ingest_module.render


def render(fact: PerceivedEvent, me: EntityId, names: NameBook):  # noqa: ANN201
    rendered = original_render(fact, me, names)
    worded = wordings.of(fact, me)
    return rendered if worded is None else replace(rendered, gist=worded)


ingest_module.render = render


# ---------------------------------------------------------------- the store variants (D2, D5)
class ImportantMoment(summarize.StructuralSummarizer):
    """D2: the episode's one gist is its most important moment; own before others; then the newest."""

    def episode(self, records, names, *, place):  # noqa: ANN001, ANN201
        text = super().episode(records, names, place=place)
        notable = [r for r in records if r.salience == "notable"]
        if not notable:
            return text
        theirs = [r for r in notable if not r.mine]
        last = (theirs or notable)[-1].gist
        best = max(
            enumerate(notable),
            key=lambda p: (_importance.get(p[1].event, 0), p[1].mine, p[0]),
        )[1].gist
        return text[: len(text) - len(last)] + best


_importance: dict[str, int] = {}


class Moments(RegisteredPolicy):
    """D5: `consolidate`, and each day's most important notable records stay (8 a day, 2 of a kind)."""

    def plan(self, items, budget):  # noqa: ANN001, ANN201
        by_day: dict[int, list] = defaultdict(list)
        for item in items:
            if item.level == 0 and item.kind not in HOUSEKEEPING:
                by_day[item.last_at // DAY].append(item)
        kept = set()
        for day in by_day.values():
            kinds: Counter = Counter()
            for item in sorted(
                day, key=lambda i: (-i.importance, -int(i.citation.ranges[0].first))
            ):
                if kinds[item.kind] < 2 and kinds.total() < 8:
                    kinds[item.kind] += 1
                    kept.add(item.item)
        out = []
        for step in super().plan(items, budget):
            if getattr(step, "into", None) == 1:
                rest = tuple(i for i in step.items if i not in kept)
                if rest:
                    out.append(Merge(items=rest, into=1))
            else:
                out.append(step)
        return out


# ---------------------------------------------------------------- arms
@dataclass(frozen=True)
class Arm:
    name: str
    store: str = "today"  # today | d2 | d2d5
    says: bool = False  # D1: a line hides only what it says
    fold: bool = False  # D1: equal gists of a day are one line
    order: str = "newest"  # newest | important | kinds (one line of every kind first, then the newest)
    older: bool = False  # kept moments of earlier days may be shown
    own_first: int = 0  # bytes of the section offered to own acts first
    rows: int = (
        0  # bytes of one-line-per-subject rows, taken from the section unless `extra`
    )
    extra: bool = False
    plain: bool = False  # the rows are not merged: every own act is a line of its own
    words: str = (
        ""  # newest | scan: 600 B, added, of lines exchanged with the people present
    )


ARMS = (
    Arm("today"),
    Arm("D1", says=True, fold=True),
    Arm("D1+D2", "d2", True, True),
    Arm("D1+D2+D5 (MA-1 as first drafted)", "d2d5", True, True),
    Arm(
        "... and ranked by importance, any age",
        "d2d5",
        True,
        True,
        order="important",
        older=True,
    ),
    Arm(
        "... and one line of each kind first, any age",
        "d2d5",
        True,
        True,
        order="kinds",
        older=True,
    ),
    Arm("D1 and 400 B for own acts first", "today", True, True, own_first=400),
    Arm(
        "D1, D5 and 400 B for own acts first, any age",
        "d2d5",
        True,
        True,
        older=True,
        own_first=400,
    ),
    Arm("one row per subject, 600 B, inside the 1000 B", "today", rows=600),
    Arm("one row per subject, 600 B, added", "today", rows=600, extra=True),
    Arm("D1 and rows, 600 B, added", "today", True, True, rows=600, extra=True),
    Arm(
        "D1, rows, and the newest words of each person present, 600 B, added",
        "today",
        True,
        True,
        rows=600,
        extra=True,
        words="newest",
    ),
    Arm(
        "D1, rows, and picked words of each person present, 600 B, added",
        "today",
        True,
        True,
        rows=600,
        extra=True,
        words="scan",
    ),
    Arm("one row per subject, 400 B, added", "today", rows=400, extra=True),
    Arm(
        "a plain list of own acts, 600 B, added",
        "today",
        rows=600,
        extra=True,
        plain=True,
    ),
)


@dataclass
class Shown:
    level: str
    text: str
    events: frozenset[int]  # facts whose content the line states
    ranges: tuple[tuple[int, int], ...]
    size: int


def recent(view, at: int, covered, arm: Arm, budget: int) -> list[Shown]:  # noqa: ANN001
    since = 0 if arm.older else at - DAY
    rows = view.connection.execute(
        "SELECT a.event_key, f.at, a.gist, a.mine, a.importance, f.kind FROM access a JOIN fact f ON f.event_key = a.event_key "
        "WHERE a.seat = ? AND a.salience = 'notable' AND f.at > ? AND f.at <= ? ORDER BY a.event_key DESC",
        (view.seat_id, since, at),
    ).fetchall()
    if arm.older:  # not the keepsake lines, which have their own section
        rows = [r for r in rows if r[1] > at - DAY or r[5] != "spoke"]
    left = []
    for key, when, gist, mine, weight, kind in rows:
        if arm.says:
            if any(f <= key <= l and gist[:60] in t for (f, l), t in covered):
                continue
        elif any(f <= key <= l for (f, l), _ in covered):
            continue
        left.append((key, when, gist, mine, weight, kind))
    groups: dict = {}
    for r in left:
        groups.setdefault((r[1] // DAY, r[2]) if arm.fold else r[0], []).append(r)
    lines = list(groups.values())
    if arm.order == "important":
        lines.sort(key=lambda g: -g[0][4])  # stable: newest first inside a weight
    elif arm.order == "kinds":
        seen: set = set()
        first = [
            g
            for g in lines
            if (g[0][5], g[0][3]) not in seen and not seen.add((g[0][5], g[0][3]))
        ]
        lines = first + [g for g in lines if g not in first]
    out: list[Shown] = []
    used = len(b"The last day:") + 1
    taken: set = set()

    def offer(candidates, limit: int) -> None:  # noqa: ANN001
        nonlocal used
        for g in candidates:
            if g[0][0] in taken:
                continue
            key, when, gist, *_ = g[0]
            c = Citation.of(event_of(key))
            text = f"Day {when // DAY + 1} {when % DAY // 3600:02d}:{when % 3600 // 60:02d}: {gist}"
            if len(g) > 1:
                text += f" ({len(g)} times)"
            text = R.cut(text, c)
            size = len(f"{text} {c.token()}".encode()) + 1
            if used + size > limit or len(out) == 48:
                return
            used += size
            taken.add(key)
            out.append(Shown("L0", text, frozenset(int(r[0]) for r in g), (), size))

    if arm.own_first:
        offer(
            [
                g
                for g in lines
                if g[0][3]
                and g[0][4] >= 400
                and g[0][5] not in HOUSEKEEPING | {"spoke"}
            ],
            used + arm.own_first,
        )
    offer(lines, budget)
    return out


def state_rows(
    facts, me: str, at: int, names: NameBook, budget: int, plain: bool = False
) -> list[Shown]:  # noqa: ANN001
    """One line per (slot, subject), newest first, from typed facts alone: what MA-2 would hold of a person's own acts."""
    rows: dict = {}
    called = {
        f.payload.payload["item"]["entity"]: f.payload.payload["name"]
        for f in facts
        if f.event_type == "item-kind-declared"
    }
    for f in facts:
        p, t = f.payload.payload, f.event_type
        if t == "sold" and str(p["buyer"]) == me:
            key, value = (
                ("i-bought", p["item"]["entity"], p["place"]["entity"]),
                p["price"],
            )
            say = f"I bought {called.get(p['item']['entity'], 'an item')} at {names.place(EntityId(p['place']['entity']))} for ${p['price'] / 100:.2f}"
        elif t == "voted" and p["voter"]["entity"] == me:
            key, value, say = (
                ("my-vote", p["ballot"]),
                p["choice"],
                f"I voted {p['choice']} on ballot {p['ballot']}",
            )
        elif t == "items-consumed" and str(p["holder"]) == me:
            key, value, say = (
                ("i-ate", p["item"]["entity"]),
                0,
                f"I ate or drank {called.get(p['item']['entity'], 'an item')}",
            )
        elif t == "late-for-shift" and p["employee"]["entity"] == me:
            key, value, say = (
                ("i-was-late",),
                p["count"],
                f"I was late for work, {p['count']} time(s) so far",
            )
        elif t == "ballot-closed":
            key, value, say = (
                ("ballot-result", p["ballot"]),
                p["outcome"],
                f"Ballot {p['ballot']} {p['outcome']}: {p['yes']} for, {p['no']} against",
            )
        elif t == "wage-due" and p["employee"]["entity"] == me:
            key, value, say = (
                ("i-was-paid",),
                p["amount"],
                f"I earned ${p['amount'] / 100:.2f} for a shift",
            )
        else:
            continue
        if plain:
            key = (*key, f.id)
        old = rows.get(key)
        same = old is not None and old[0] == value
        rows[key] = (
            value,
            say,
            f.at,
            (old[3] if same else frozenset()) | {int(f.id)},
            (old[4] if old else 0) + 1,
        )
    out, used = [], len(b"What I know and did:") + 1
    for value, say, when, events, count in sorted(rows.values(), key=lambda r: -r[2]):
        text = (
            f"{say}, last on Day {when // DAY + 1} {when % DAY // 3600:02d}:{when % 3600 // 60:02d}"
            + (f", {count} times in all" if count > 1 else "")
        )
        size = len(f"{text} [#{max(events)}]".encode()) + 1
        if used + size > budget:
            break
        used += size
        out.append(Shown("rows", text, events, (), size))
    return out


def word_lines(
    facts, me: str, query: RecallQuery, names: NameBook, how: str, shown: set[int]
) -> list[Shown]:  # noqa: ANN001
    """For each person present, the speaker first: the newest line each way, or the newest `said I would` and `was answered`."""
    found: dict = {}
    if how == "scan":
        for kind, acts in own_acts(facts, me).items():
            if kind in ("said I would", "was answered"):
                found.update({(a[3], kind): a[0] for a in acts if a[1] <= query.at})
    else:
        for f in facts:
            if f.event_type == "spoke" and f.at <= query.at:
                a, b = (
                    f.payload.payload["speaker"]["entity"],
                    f.payload.payload["listener"]["entity"],
                )
                if me in (a, b):
                    found[(b if a == me else a, "mine" if a == me else "theirs")] = int(
                        f.id
                    )
    byid = {int(f.id): f for f in facts}
    out, used = [], len(b"Between us:") + 1
    people = sorted(set(query.counterparts), key=lambda p: p != query.speaker)
    for person in people:
        for (who, _), event in found.items():
            if (
                who != person
                or event in shown
                or (query.heard is not None and event == int(query.heard))
            ):
                continue
            f = byid[event]
            gist = render(f, EntityId(me), names).gist
            c = Citation.of(f.id)
            text = R.cut(
                f"Day {f.at // DAY + 1} {f.at % DAY // 3600:02d}:{f.at % 3600 // 60:02d}: {gist}",
                c,
            )
            size = len(f"{text} {c.token()}".encode()) + 1
            if used + size > 600:
                return out
            used += size
            out.append(Shown("words", text, frozenset({event}), (), size))
    return out


def section(view, facts, me: str, query: RecallQuery, arm: Arm) -> list[Shown]:  # noqa: ANN001
    names = NameBook.load(view)
    speaker = None if query.speaker is None else names.person(query.speaker)
    fixed = (
        R._with(view, query, speaker, R.BUDGETS)
        + R._stable(view, names, R.BUDGETS)
        + R._chapters(view, R.BUDGETS)
    )
    episodes = R._episodes(view, query, R.BUDGETS).lines
    out, covered = [], []
    for line in fixed + episodes:
        ranges = tuple((int(r.first), int(r.last)) for r in line.citation.ranges)
        exact = (
            frozenset(a for a, b in ranges if a == b)
            if line.level == "with"
            else frozenset()
        )
        out.append(
            Shown(line.level, line.text, exact, ranges, len(line.render().encode()) + 1)
        )
        if line.level in ("L1", "with"):
            covered += [
                ((event_key(r.first), event_key(r.last)), line.text)
                for r in line.citation.ranges
            ]
    budget = R.BUDGETS["L0"].bytes
    if arm.rows:
        out += state_rows(facts, me, query.at, names, arm.rows, arm.plain)
        budget -= 0 if arm.extra else arm.rows
    if arm.words:
        spoken = word_lines(
            facts, me, query, names, arm.words, {e for s in out for e in s.events}
        )
        out += spoken
        covered += [
            ((event_key(EventId(str(e))),) * 2, s.text)
            for s in spoken
            for e in s.events
        ]
    return out + recent(view, query.at, covered, arm, budget)


# ---------------------------------------------------------------- what is looked for
def own_acts(facts, me: str) -> dict[str, list[tuple[int, int, str, str | None]]]:  # noqa: ANN001
    """kind → (event, at, subject key, the other person). Words are found by a declared word scan, never by judgement."""
    out: dict[str, list] = defaultdict(list)
    asked: dict[str, int] = {}
    for f in facts:
        p, t, i = f.payload.payload, f.event_type, int(f.id)
        if t == "sold" and str(p["buyer"]) == me:
            out["bought"].append((i, f.at, str(p["item"]["entity"]), None))
        elif t == "voted" and p["voter"]["entity"] == me:
            out["voted"].append((i, f.at, str(p["ballot"]), None))
        elif t == "items-consumed" and str(p["holder"]) == me:
            out["ate"].append((i, f.at, "", None))
        elif t == "late-for-shift" and p["employee"]["entity"] == me:
            out["late"].append((i, f.at, "", None))
        elif t == "spoke":
            a, b = p["speaker"]["entity"], p["listener"]["entity"]
            if a == me:
                if PROMISE.search(p["utterance"]):
                    out["said I would"].append((i, f.at, b, b))
                asked[b] = f.at if "?" in p["utterance"] else -DAY
            elif b == me and f.at - asked.pop(a, -DAY) <= ANSWER_S:
                out["was answered"].append((i, f.at, a, a))
    return out


def stated(shown: list[Shown], event: int, gist: str) -> bool:
    head = gist[:60]
    return any(
        event in s.events
        or (
            any(a <= event <= b for a, b in s.ranges)
            and s.level != "L3"
            and head in s.text
        )
        for s in shown
    )


def main() -> None:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--sessions", type=Path, required=True)
    ap.add_argument("--streams", type=Path, required=True)
    ap.add_argument(
        "--arms",
        nargs="+",
        type=int,
        help="only these designs, by their place in ARMS from 0",
    )
    ap.add_argument("names", nargs="+")
    args = ap.parse_args()
    arms = ARMS if args.arms is None else tuple(ARMS[i] for i in args.arms)
    pair: Counter = Counter()
    size: dict[str, list[int]] = defaultdict(list)
    speech: Counter = Counter()
    valid: Counter = Counter()
    facts_seen: Counter = Counter()
    consults = 0
    policies = PolicyRegistry.installed()
    base = resolve(
        MemoryPolicyChoice.model_validate({"policy": "consolidate", "parameters": {}}),
        policies,
    )
    moments = replace(
        base, policy=Moments(base.policy._checked, base.policy._parameters)
    )
    for name in args.names:
        root, streams = args.sessions / name / "cognition-state", args.streams / name
        seats = {
            s["seat"]: s["entity"]
            for s in json.loads((streams / "save/drivers.jsonl").open().readline())[
                "seats"
            ]
        }
        home_db = sqlite3.connect(
            f"file:{next(root.glob('0*/memory.sqlite'))}?mode=ro&immutable=1", uri=True
        )
        for seat, me in sorted(seats.items()):
            stream = streams / f"{seat}.jsonl"
            if not stream.exists():
                continue
            facts = [PerceivedEvent.model_validate_json(line) for line in stream.open()]
            decisions = []
            for path in root.glob(f"{seat}.decisions.jsonl*"):
                decisions += [
                    r
                    for r in map(json.loads, path.open())
                    if r.get("kind") == "decision"
                ]
            decisions.sort(key=lambda r: r["consult"])
            wordings.text, wordings.stand_in = {}, {}
            kinds = {int(f.id): f for f in facts}
            for r in decisions:
                for x in r["input"]["memory"]["lines"]:
                    if x["level"] == "L0" and not x["text"].endswith("…"):
                        i = int(x["citation"]["ranges"][0]["first"])
                        wordings.text[i] = x["text"].split(": ", 1)[1]
                        f = kinds.get(i)
                        if f is not None and f.event_type in WORDED:
                            wordings.stand_in.setdefault(
                                (f.event_type, me in f.participants), wordings.text[i]
                            )
            acts = own_acts(facts, me)
            for k, v in acts.items():
                facts_seen[k] += len(v)
            observed = home_db.execute(
                "SELECT n.entity, n.name FROM names n JOIN seats s ON s.seat = n.seat WHERE s.key = ? AND n.source_key IS NULL",
                (seat,),
            ).fetchall()
            views = {}
            homes = []
            for variant in ("today", "d2", "d2d5"):
                home = MemoryHome.open(":memory:", WorldInstanceId("0" * 32))
                homes.append(home)
                views[variant] = home.seat(
                    StoreIdentity(
                        world_instance=WorldInstanceId("0" * 32),
                        seat=EntityKey(seat),
                        self_entity=EntityId(me),
                    )
                )
                with views[variant].transaction():
                    book = NameBook.load(views[variant])
                    for entity, known in observed:
                        book.learn(EntityId(entity), known)
            book = NameBook.load(views["today"])
            _importance.clear()
            _importance.update(
                {f.id: original_render(f, EntityId(me), book).importance for f in facts}
            )
            done = 0
            for r in decisions:
                q = r["input"]
                at, trigger = q["situation"]["at"], q["trigger"]
                recorded = q["memory"]["lines"]
                newest = max(
                    [int(trigger["event"])]
                    + [
                        int(g["last"])
                        for x in recorded
                        for g in x["citation"]["ranges"]
                    ]
                )
                end = done
                while end < len(facts) and (
                    int(facts[end].id) <= newest or facts[end].at < at
                ):
                    end += 1
                batch, done = facts[done:end], end
                if batch:
                    for variant, view in views.items():
                        ingest_module.StructuralSummarizer = (
                            summarize.StructuralSummarizer
                            if variant == "today"
                            else ImportantMoment
                        )
                        asyncio.run(
                            absorb(
                                view,
                                batch,
                                batch[-1].id,
                                moments if variant == "d2d5" else base,
                            )
                        )
                heard = [
                    f.at
                    for f in facts[max(0, end - 40) : end]
                    if f.id == trigger["event"]
                ]
                now = max(at, heard[0] if heard else at)
                present = tuple(
                    EntityId(p["entity"]) for p in q["situation"]["present"]
                )
                who = trigger["speaker"]
                if who is not None and who not in present:
                    present = (*present, EntityId(who))
                query = RecallQuery(
                    at=now,
                    counterparts=present,
                    words=trigger["words"],
                    speaker=who,
                    heard=EventId(trigger["event"])
                    if trigger["kind"] == "spoken_to"
                    else None,
                )
                consults += 1
                for arm in arms:
                    shown = section(views[arm.store], facts[:end], me, query, arm)
                    size[arm.name].append(sum(s.size for s in shown))
                    speech[arm.name] += sum("said to me: «" in s.text for s in shown)
                    if arm.name == "today":
                        want, got = (
                            Counter(x["text"] for x in recorded),
                            Counter(s.text for s in shown),
                        )
                        valid["recorded"] += sum(want.values())
                        valid["replayed"] += sum(got.values())
                        valid["same"] += sum((want & got).values())
                        valid["sections equal"] += want == got
                    for kind, all_acts in acts.items():
                        before = [
                            a
                            for a in all_acts
                            if a[1] < now
                            and a[0] <= newest
                            and a[0] != int(trigger["event"])
                        ]
                        if kind in ("said I would", "was answered"):
                            before = [a for a in before if a[3] in present]
                        for age, some in (
                            ("<24h", [a for a in before if now - a[1] < DAY]),
                            (">24h", [a for a in before if now - a[1] >= DAY]),
                        ):
                            if not some:
                                continue
                            seen = {}
                            for a in some:
                                gist = GIST(kinds[a[0]], EntityId(me), views["today"])
                                seen[a[0]] = stated(shown, a[0], gist)
                            newest_of = {
                                a[2]: a for a in some
                            }  # the newest per subject (item, ballot, person)
                            pair[arm.name, kind, age, "pairs"] += len(some)
                            pair[arm.name, kind, age, "pairs stated"] += sum(
                                seen.values()
                            )
                            pair[arm.name, kind, age, "pairs hidden"] += sum(
                                not seen[a[0]]
                                and any(
                                    s.level == "L1"
                                    and any(x <= a[0] <= y for x, y in s.ranges)
                                    for s in shown
                                )
                                for a in some
                            )
                            pair[arm.name, kind, age, "newest"] += len(newest_of)
                            pair[arm.name, kind, age, "newest stated"] += sum(
                                seen[a[0]] for a in newest_of.values()
                            )
                            pair[arm.name, kind, age, "consults"] += 1
                            pair[arm.name, kind, age, "consults stated"] += any(
                                seen.values()
                            )
            for home in homes:
                home.close()
    print("consults", consults, dict(valid))
    print("distinct facts", dict(facts_seen))
    for arm in arms:
        s = sorted(size[arm.name])
        print(
            f"\n{arm.name}: bytes median {s[len(s) // 2]}, mean {sum(s) // len(s)}, max {s[-1]}; lines said to me shown per consult {speech[arm.name] / consults:.2f}"
        )
        for kind in ("bought", "ate", "voted", "late", "said I would", "was answered"):
            for age in ("<24h", ">24h"):
                c = {
                    w: pair[arm.name, kind, age, w]
                    for w in (
                        "consults",
                        "consults stated",
                        "newest",
                        "newest stated",
                        "pairs",
                        "pairs stated",
                        "pairs hidden",
                    )
                }
                if c["consults"]:
                    print(
                        f"  {kind:13}{age}  consults {c['consults stated']:5}/{c['consults']:5} {100 * c['consults stated'] / c['consults']:5.1f}%"
                        f"   newest per subject {100 * c['newest stated'] / c['newest']:5.1f}%   all pairs {c['pairs stated']:6}/{c['pairs']:6} {100 * c['pairs stated'] / c['pairs']:5.1f}%, "
                        f"{100 * c['pairs hidden'] / c['pairs']:.0f}% inside a shown episode's range"
                    )


_gists: dict[tuple[str, str], str] = {}


def GIST(fact: PerceivedEvent, me: EntityId, view) -> str:  # noqa: ANN001, N802
    key = (fact.id, me)
    if key not in _gists:
        _gists[key] = render(fact, me, NameBook.load(view)).gist
    return _gists[key]


if __name__ == "__main__":
    main()
