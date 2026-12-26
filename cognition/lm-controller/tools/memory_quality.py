"""How well people remember, measured on saves and with no model (`person-memory.md` §7; `ARC-405`).

    town   a copy of a World Pack whose people remember, with a ballot on its first day
    gate   M-1: of what people did, how much stands on the page they would be asked with
    agree  the rows of the `recollection` pack against rows made here from what each person perceived
    cost   one world run with the pack and without it: time per fact, save growth, snapshot size

    uv run --locked python cognition/lm-controller/tools/memory_quality.py town worlds/market-town --out /somewhere/market-town
    mineworld run /somewhere/market-town --headless --seed 101 --days 40 --save /somewhere/s101
    uv run --locked python … gate /somewhere/market-town --mineworld target/release/mineworld --save /somewhere/s101 …
    uv run --locked python … agree /somewhere/market-town --mineworld target/release/mineworld --save /somewhere/s101 …

`gate` needs saves of 30 days and `agree` of 40, from three different seeds or more: with fewer they are INCONCLUSIVE,
and an instant after a save's end is refused. `cost` (T-11) is asked of a town of 100, which no shipped world is:

    uv run --locked python tools/worldgen/town.py --spec worlds/_specs/larkfield.yaml --residents 100 \\
        --occupancy ibc --binary target/release/mineworld --out /somewhere/larkfield-100
    uv run --locked python … cost /somewhere/larkfield-100 --mineworld target/release/mineworld --out /somewhere/cost

`gate` builds the section "What I did and know" exactly as a language-model seat would get it, for every person of a
world that needs no such seat, so it starts from an empty memory home: a line another section would have shown already
still counts here, in this section. `agree` shares no code with the pack: it reads `mineworld perceived` and applies the
rules as `ARC-405` states them, with the shipped 30 and 180 days. It covers purchases, meals and votes, and is
INCONCLUSIVE when nothing was forgotten by the last day compared (T-10). The thresholds stood before the first run and are not
moved afterwards; `held_days` is never tuned on them.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import sqlite3
import subprocess
import sys
import time
from collections.abc import Callable, Iterable, Sequence
from dataclasses import dataclass, field
from pathlib import Path

import yaml
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EntityKey, JsonValue, WorldInstanceId

from mineworld_cognition.controller.recollection import here, with_recollection
from mineworld_cognition.controller.situation import item_names, learn_from
from mineworld_cognition.memory.home import MemoryHome
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import StoreIdentity
from mineworld_cognition.memory.retrieve import MemorySection

DAY = 86_400
HOUR = 3_600
PROVISION = "remembered-rule"
GOVERNANCE = f"""\
provisions:
  {PROVISION}:
    title: A rule to remember
    quorum: 3
    pass_permille: 501
    voting_minutes: 720
ballots:
  - {{ provision: {PROVISION}, change: enact, day: 0, at: "09:00" }}
"""
GATE_DAYS = (8, 30)
"""World days counted from 1, as people read them."""
GATE_HOURS = (12, 18)
AGREE_DAYS = (2, 8, 30, 40)
SEEDS = 3
"""Fewer different runs than this are no verdict."""
GROWTH_MIB_PER_DAY = 0.5
"""`AC-SAVE-1`, as `scripts/ci_stability.py` holds the shipped worlds to it."""
OWN_FACTS = "recollection-"
"""How the kinds of fact begin that only the arm with the pack states."""

type Fact = dict[str, JsonValue]


class Unmeasured(Exception):
    """A step could not be done; the message says which. Never a verdict."""


@dataclass(frozen=True)
class Act:
    """One thing a person did: what kind, about what, when, and the fact."""

    kind: str
    subject: str
    at: int
    event: int


@dataclass
class Share:
    """How many of the asked are shown."""

    asked: int = 0
    shown: int = 0
    missing: list[str] = field(default_factory=list[str])

    def add(self, shown: bool, what: str) -> None:
        self.asked += 1
        self.shown += shown
        if not shown:
            self.missing.append(what)

    @property
    def percent(self) -> float:
        return 100 * self.shown / self.asked if self.asked else 0.0


@dataclass(frozen=True)
class Threshold:
    key: str
    says: str
    least: int


THRESHOLDS = (
    Threshold("week", "acts 7 days old or younger", 80),
    Threshold("vote", "votes of day 1, asked on day 30", 95),
    Threshold("month", "other acts of 7 to 30 days", 50),
    Threshold("shop", "in a shop, a row about something on offer there", 95),
)


def _dict(value: JsonValue) -> dict[str, JsonValue]:
    if not isinstance(value, dict):
        raise Unmeasured(f"an object was expected, not {value!r}")
    return value


def _list(value: JsonValue) -> list[JsonValue]:
    if not isinstance(value, list):
        raise Unmeasured(f"a list was expected, not {value!r}")
    return value


def _int(value: JsonValue) -> int:
    if isinstance(value, bool) or not isinstance(value, int | str):
        raise Unmeasured(f"a number was expected, not {value!r}")
    return int(value)


def _payload(fact: Fact) -> dict[str, JsonValue]:
    return _dict(_dict(fact["payload"])["payload"])


def _entity(value: JsonValue) -> str:
    """The id of a typed (`{entity, entity_type}`) or a bare entity."""
    return str(_dict(value)["entity"]) if isinstance(value, dict) else str(value)


# --- What a person did, from what they perceived -----------------------------------------------------------------


def acts_of(facts: Iterable[Fact], me: str, food: frozenset[str], until: int) -> list[Act]:
    """The newest act per kind and subject; of what I ate, only the last meal. Votes, purchases and meals: what the
    packs teach of one's own today."""
    newest: dict[tuple[str, str], Act] = {}
    for fact in facts:
        at, event, kind = _int(fact["at"]), _int(fact["id"]), fact["event_type"]
        if at > until:
            continue
        payload = _payload(fact)
        act: Act | None = None
        if kind == "sold" and str(payload["buyer"]) == me:
            act = Act("bought", _entity(payload["item"]), at, event)
        elif kind == "voted" and _entity(payload["voter"]) == me:
            act = Act("voted", str(payload["ballot"]), at, event)
        elif kind == "meal-ended" and _entity(payload["person"]) == me:
            if any(_entity(item) in food for item in _list(payload["items"])):
                act = Act("ate", "", at, event)
        if act is not None:
            newest[act.kind, act.subject] = act
    return sorted(newest.values(), key=lambda act: act.event)


# --- M-1 ---------------------------------------------------------------------------------------------------------


@dataclass(frozen=True)
class Page:
    """What the section states of one person at one instant."""

    cited: frozenset[int]
    offered: frozenset[str]
    """Of what I may buy here, the ids of what I hold a row about."""
    offered_shown: bool
    bytes: int


def page_of(observation: Observation, rows: Iterable[JsonValue], names: NameBook) -> Page:
    """The section as the seat of this observation would get it, beside an empty memory home. `rows` are what the
    person holds, as the pack has them: a row that reached the seat without a sentence is still asked about."""
    learn_from(observation, names)
    section = with_recollection(MemorySection(lines=()), observation, names, "")
    cited = frozenset(
        int(ranged.first) for line in section.lines for ranged in line.citation.ranges
    )
    buys = [offer for offer in observation.affordances if offer.action_type == "buy"]
    held: set[str] = set()
    shown = False
    if buys:
        shop = observation.model_copy(update={"entities": [], "affordances": buys})
        now = here(shop, names, item_names(observation), "")
        for value in rows:
            row = _dict(value)
            if now.holds(row["subject"]):
                held.add(str(_dict(row["subject"])["entity"]))
                shown = shown or _int(_list(row["cites"])[1]) in cited
    return Page(cited, frozenset(held), shown, len(section.render().encode("utf-8")))


def judge(shares: dict[str, Share], acts: Sequence[Act], page: Page, who: str, at: int) -> None:
    """Counts one person at one instant into the shares of M-1."""
    for act in acts:
        what = f"{who} day {at // DAY + 1} {at % DAY // HOUR}:00: {act.kind} {act.subject} #{act.event}"
        stated = act.event in page.cited
        if at - act.at <= 7 * DAY:
            shares["week"].add(stated, what)
        elif act.kind != "voted":
            shares["month"].add(stated, what)
        elif act.at < DAY and at // DAY + 1 == GATE_DAYS[-1]:
            shares["vote"].add(stated, what)
    if page.offered:
        shares["shop"].add(page.offered_shown, f"{who} at {at}: {sorted(page.offered)}")


def verdict(shares: dict[str, Share], runs: int) -> tuple[int, list[str]]:
    """The exit code of `gate` (0 PASS, 1 FAIL, 2 INCONCLUSIVE) and a line for each threshold. One missed is a failure
    whatever else is missing; nothing asked, or fewer than `SEEDS` different runs, is never a pass."""
    lines: list[str] = []
    said: set[str] = set()
    for threshold in THRESHOLDS:
        share = shares[threshold.key]
        if share.asked == 0:
            says = "INCONCLUSIVE (nothing to ask)"
        elif share.percent >= threshold.least:
            says = "PASS"
        else:
            says = "FAIL"
        said.add(says)
        lines.append(
            f"{says}  {threshold.says}: {share.shown} of {share.asked} ({share.percent:.0f} %, "
            f"at least {threshold.least} %)"
        )
        if says == "FAIL":
            lines += [f"        not shown: {what}" for what in share.missing[:10]]
    if runs < SEEDS:
        lines.append(_too_few(runs))
    if "FAIL" in said:
        return 1, lines
    return (0 if said == {"PASS"} and runs >= SEEDS else 2), lines


def _too_few(runs: int) -> str:
    return f"INCONCLUSIVE  {runs} different run(s); {SEEDS} different seeds are needed"


def history(streams: dict[str, list[Fact]], until: int) -> str:
    """What tells one run from another: a digest of all that its people perceived before `until`. A save does not keep
    its seed; two saves with one history are one run, however often it was made. `until` itself is left out: a run that
    ends there stops before the decisions due at that instant, and a longer run of the same seed makes them."""
    told = hashlib.sha256()
    for person, facts in sorted(streams.items()):
        told.update(person.encode())
        for fact in facts:
            if _int(fact["at"]) < until:
                told.update(json.dumps(fact, sort_keys=True).encode())
    return told.hexdigest()


# --- The pack's rows against an oracle ---------------------------------------------------------------------------

TAUGHT = frozenset(
    {
        "sold",
        "price-set",
        "money-transferred",
        "meal-ended",
        "voted",
        "ballot-closed",
        "provision-enacted",
        "provision-repealed",
    }
)
"""The kinds the packs teach from: on the first of these a person perceives on a new world day, what is over leaves."""
OWN = {"economy.i-bought": 30, "consumption.i-ate": 30, "governance.my-vote": 180}
"""The slots checked, and the shipped days each is held."""

type Held = dict[tuple[str, str], "Kept"]


@dataclass(frozen=True)
class Kept:
    """What the oracle and the pack are compared on."""

    value: str
    last_at: int
    days: int
    first: int
    newest: int


def _over(slot: str, kept: Kept, today: int) -> bool:
    held = min(365, OWN[slot] * min(kept.days, 8))
    return today - kept.last_at // DAY > held


def expected(
    facts: Iterable[Fact], me: str, food: frozenset[str], people: frozenset[str], until: int
) -> tuple[Held, int]:
    """The rows `ARC-405` gives a person who perceived `facts`, and how many rows time took from them."""
    held: Held = {}
    forgotten = 0
    cleared: int | None = None
    for fact in facts:
        at, event = _int(fact["at"]), _int(fact["id"])
        if at > until or fact["event_type"] not in TAUGHT:
            continue
        today = at // DAY
        if cleared != today:
            over = [place for place, kept in held.items() if _over(place[0], kept, today)]
            for place in over:
                del held[place]
            forgotten += len(over)
            cleared = today
        for slot, subject, value in _taught(fact, me, food, people):
            old = held.get((slot, subject))
            if old is None or old.value != value:
                held[slot, subject] = Kept(value, at, 1, event, event)
            else:
                days = old.days + (old.last_at // DAY != today)
                held[slot, subject] = Kept(value, at, days, old.first, event)
    return held, forgotten


def _taught(
    fact: Fact, me: str, food: frozenset[str], people: frozenset[str]
) -> list[tuple[str, str, str]]:
    payload, kind = _payload(fact), fact["event_type"]
    if kind == "sold" and str(payload["buyer"]) == me:
        seller = str(payload["seller"])
        whose = seller if seller in people else _entity(payload["place"])
        value = json.dumps([_int(payload["price"]), whose])
        return [("economy.i-bought", _entity(payload["item"]), value)]
    if kind == "voted" and _entity(payload["voter"]) == me:
        return [("governance.my-vote", str(payload["ballot"]), json.dumps(payload["choice"]))]
    if kind == "meal-ended" and _entity(payload["person"]) == me:
        eaten = sorted({_entity(item) for item in _list(payload["items"])} & food)
        return [("consumption.i-ate", item, "true") for item in eaten]
    return []


def disclosed(rows: Iterable[JsonValue]) -> Held:
    """The pack's rows of the checked slots, in the oracle's shape."""
    held: Held = {}
    for value in rows:
        row = _dict(value)
        slot = str(row["slot"])
        if slot not in OWN:
            continue
        subject = _dict(row["subject"])
        named = subject.get("named")
        about = str(_dict(named)["id"]) if named is not None else str(subject["entity"])
        said = row["value"]
        if slot == "economy.i-bought":
            price, seller = _list(said)
            said = [_int(price), str(seller)]
        first, newest = (_int(cite) for cite in _list(row["cites"]))
        held[slot, about] = Kept(
            json.dumps(said), _int(row["last_at"]), _int(row["days"]), first, newest
        )
    return held


def differences(who: str, ours: Held, theirs: Held) -> list[str]:
    return [
        f"{who} {place}: expected {ours.get(place)}, the pack holds {theirs.get(place)}"
        for place in sorted(ours.keys() | theirs.keys())
        if ours.get(place) != theirs.get(place)
    ]


# --- Worlds and saves --------------------------------------------------------------------------------------------


@dataclass(frozen=True)
class Binary:
    path: Path

    def ask(self, *arguments: str) -> str:
        done = subprocess.run(
            [str(self.path), *arguments], capture_output=True, text=True, check=False
        )
        if done.returncode != 0:
            raise Unmeasured(
                f"mineworld {' '.join(arguments[:2])} exited {done.returncode}: {done.stderr[-600:]}"
            )
        return done.stdout


def _read(path: Path) -> dict[str, JsonValue]:
    return _dict(yaml.safe_load(path.read_text(encoding="utf-8")))


def population(world: Path) -> list[str]:
    return [str(person) for person in _list(_read(world / "world.yaml")["population"])]


def pack_id(world: Path) -> str:
    """What the pack is called, which its directory must be called too."""
    return str(_dict(_read(world / "world.yaml")["world"])["id"])


def food_names(world: Path) -> frozenset[str]:
    """The display names of what is eaten and not drunk, as the items' files give them."""
    found: set[str] = set()
    for path in sorted((world / "items").glob("*.yaml")):
        item = _read(path).get("item")
        if isinstance(item, dict) and item.get("category") == "food":
            found.add(str(item["name"]))
    if not found:
        raise Unmeasured(f"{world} has no food")
    return frozenset(found)


def town(source: Path, into: Path, *, remembering: bool = True) -> None:
    """A copy of `source` with a ballot on its first day that every seat has a stance on, and with `recollection`
    unless it is the arm without. Comments of `world.yaml` and `decisions.yaml` are not kept."""
    if into.exists():
        raise Unmeasured(f"{into} exists already")
    world = _read(source / "world.yaml")
    if into.name != pack_id(source):
        raise Unmeasured(f"the copy's directory must be called '{pack_id(source)}', as its pack is")
    shutil.copytree(source, into)
    systems, configured = _list(world["systems"]), _list(world.setdefault("configure", []))
    for system in ("governance", "recollection"):
        if system in systems:
            raise Unmeasured(f"{source} already has '{system}': its people are not comparable")
    systems.append("governance")
    configured.append("governance")
    if remembering:
        systems.append("recollection")
    decisions_file = into / str(world.setdefault("decisions", "decisions.yaml"))
    decisions = _read(decisions_file) if decisions_file.exists() else {}
    rule = _dict(_dict(decisions.setdefault("models", {})).setdefault("rule", {}))
    parameters = _dict(rule.setdefault("parameters", {}))
    parameters["governance"] = {"stances": [{"provision": PROVISION, "base": 600}]}
    for path, value in ((into / "world.yaml", world), (decisions_file, decisions)):
        path.write_text(yaml.safe_dump(value, sort_keys=False, allow_unicode=True), "utf-8")
    (into / "configure").mkdir(exist_ok=True)
    (into / "configure" / "governance.yaml").write_text(GOVERNANCE, encoding="utf-8")


@dataclass(frozen=True)
class Asked:
    """`mineworld recollection --json` for one person."""

    who: str
    me: str
    rows: list[JsonValue]
    observation: Observation


def asked(binary: Binary, world: Path, save: Path, people: Sequence[str], at: int) -> list[Asked]:
    named = [part for person in people for part in ("--person", person)]
    printed = binary.ask(
        "recollection", str(world), "--save", str(save), "--at", str(at), "--json", *named
    )
    found: list[Asked] = []
    for line in printed.splitlines():
        answer = _dict(json.loads(line))
        observation = Observation.model_validate(answer["observation"])
        rows = _list(answer["rows"])
        found.append(Asked(str(answer["person"]), str(observation.observer), rows, observation))
    if len(found) != len(people):
        raise Unmeasured(f"{len(people)} people asked, {len(found)} answered")
    return found


def perceived(binary: Binary, world: Path, save: Path, person: str) -> list[Fact]:
    printed = binary.ask("perceived", str(world), "--save", str(save), "--person", person, "--json")
    return [_dict(json.loads(line)) for line in printed.splitlines() if line.strip()]


def _food(answers: Iterable[Asked], names: frozenset[str]) -> frozenset[str]:
    found: set[str] = set()
    for answer in answers:
        found |= {str(i) for i, name in item_names(answer.observation).items() if name in names}
    if not found:
        raise Unmeasured("nobody was shown an item catalogue")
    return frozenset(found)


def _with_names[T](answer: Asked, use: Callable[[NameBook], T]) -> T:
    """A fresh home for one page, so nothing learned at another instant or by another person is on it."""
    instance = WorldInstanceId("0" * 32)
    with MemoryHome.open(":memory:", instance) as home:
        identity = StoreIdentity(
            world_instance=instance, seat=EntityKey(answer.who), self_entity=EntityId(answer.me)
        )
        return use(NameBook.load(home.seat(identity)))


# --- Commands ----------------------------------------------------------------------------------------------------


def gate(binary: Binary, world: Path, saves: Sequence[Path]) -> int:
    shares = {threshold.key: Share() for threshold in THRESHOLDS}
    runs: set[str] = set()
    largest = 0
    people, food_called = population(world), food_names(world)
    for save in saves:
        streams = {person: perceived(binary, world, save, person) for person in people}
        runs.add(history(streams, GATE_DAYS[-1] * DAY))
        for day in GATE_DAYS:
            for hour in GATE_HOURS:
                at = (day - 1) * DAY + hour * HOUR
                answers = asked(binary, world, save, people, at)
                food = _food(answers, food_called)
                for answer in answers:
                    page = _with_names(
                        answer,
                        lambda names, seen=answer: page_of(seen.observation, seen.rows, names),
                    )
                    largest = max(largest, page.bytes)
                    acts = acts_of(streams[answer.who], answer.me, food, at)
                    judge(shares, acts, page, f"{save.name} {answer.who}", at)
    code, lines = verdict(shares, len(runs))
    print(
        f"M-1 over {len(saves)} save(s), {len(people)} people, days {GATE_DAYS}, hours {GATE_HOURS}"
    )
    print("\n".join(lines))
    print(f"the largest section: {largest} bytes")
    return code


def agreement(
    rows: int, wrong: Sequence[str], forgotten: int, last: int, runs: int
) -> tuple[int, list[str]]:
    """The exit code of `agree` (0 PASS, 1 FAIL, 2 INCONCLUSIVE) and what it says. A difference is a failure whatever
    else is missing."""
    lines = [
        f"{rows} rows expected, {len(wrong)} difference(s); {forgotten} row(s) forgotten by day {last}",
        *wrong[:20],
    ]
    if wrong:
        return 1, ["FAIL", *lines]
    if rows == 0 or forgotten == 0:
        return 2, ["INCONCLUSIVE (nothing was done, or nothing forgotten)", *lines]
    if runs < SEEDS:
        return 2, [_too_few(runs), *lines]
    return 0, ["PASS", *lines]


def agree(binary: Binary, world: Path, saves: Sequence[Path], days: Sequence[int]) -> int:
    people, food_called = population(world), food_names(world)
    wrong: list[str] = []
    rows, forgotten = 0, 0
    runs: set[str] = set()
    for save in saves:
        streams = {person: perceived(binary, world, save, person) for person in people}
        runs.add(history(streams, max(days) * DAY))
        for day in days:
            at = (day - 1) * DAY + 12 * HOUR
            answers = asked(binary, world, save, people, at)
            food = _food(answers, food_called)
            everybody = frozenset(answer.me for answer in answers)
            for answer in answers:
                ours, gone = expected(streams[answer.who], answer.me, food, everybody, at)
                rows += len(ours)
                forgotten += gone if day == max(days) else 0
                wrong += differences(
                    f"{save.name} day {day} {answer.who}", ours, disclosed(answer.rows)
                )
    code, lines = agreement(rows, wrong, forgotten, max(days), len(runs))
    print(f"T-10 over {len(saves)} save(s), {len(people)} people, days {sorted(days)}")
    print("\n".join(lines))
    return code


@dataclass(frozen=True)
class Run:
    seconds: float
    kinds: dict[str, int]
    """How many facts of each kind the save holds."""
    bytes: int
    snapshot: int

    @property
    def facts(self) -> int:
        return sum(self.kinds.values())


def _size(save: Path) -> int:
    return sum(path.stat().st_size for path in save.rglob("*") if path.is_file())


def timed(binary: Binary, world: Path, save: Path, days: int, seed: int) -> Run:
    """Runs `world` for `days` into a new save. Time is wall time: compare arms run one after another on a quiet
    machine, and never two machines."""
    if save.exists():
        raise Unmeasured(f"{save} exists already")
    started = time.monotonic()
    binary.ask(
        *("run", str(world), "--headless", "--seed", str(seed), "--days", str(days)),
        *("--save", str(save)),
    )
    seconds = time.monotonic() - started
    connection = sqlite3.connect(f"file:{save / 'world.sqlite'}?mode=ro", uri=True)
    try:
        snapshot = newest_snapshot(connection)
    finally:
        connection.close()
    kinds = kinds_of(binary.ask("inspect", str(save), "--last", "0"))
    return Run(seconds, kinds, _size(save), snapshot)


def newest_snapshot(connection: sqlite3.Connection) -> int:
    """The stored bytes of the save's newest snapshot."""
    found = connection.execute(
        "SELECT LENGTH(snapshot) FROM snapshots ORDER BY revision DESC LIMIT 1"
    ).fetchone()
    return int(found[0]) if found else 0


def kinds_of(inspected: str) -> dict[str, int]:
    """The facts of each kind, from what `mineworld inspect` prints: `facts <n>`, then an indented line a kind."""
    kinds: dict[str, int] = {}
    total: int | None = None
    for line in inspected.splitlines():
        words = line.split()
        if total is None:
            total = int(words[1]) if words[:1] == ["facts"] else None
        elif line.startswith(" ") and len(words) == 2:
            kinds[words[0]] = int(words[1])
        else:
            break
    if total is None or total != sum(kinds.values()):
        raise Unmeasured(f"the facts of a save could not be read: {total} and {kinds}")
    return kinds


def compared(with_pack: Run, without: Run, days: int) -> tuple[int, list[str]]:
    """The exit code of `cost` and the two arms side by side. 1: the save with the pack grows by more than `AC-SAVE-1`
    allows, whatever else. 2: the arms are not one world, for they differ in more than the facts the pack itself states."""

    def each(run: Run) -> tuple[float, float]:
        return 1e6 * run.seconds / max(run.facts, 1), run.bytes / days / 1024**2

    (slow, grown), (quick, plain) = each(with_pack), each(without)
    shared = {k: n for k, n in with_pack.kinds.items() if not k.startswith(OWN_FACTS)}
    apart = sorted(
        kind
        for kind in shared.keys() | without.kinds.keys()
        if shared.get(kind) != without.kinds.get(kind)
    )
    over = grown > GROWTH_MIB_PER_DAY
    code, says = (1, "FAIL") if over else (2, "INCONCLUSIVE") if apart else (0, "PASS")
    differ = [f"the arms are not one world: they differ in {', '.join(apart)}"] if apart else []
    return code, [
        *differ,
        f"{says}  AC-SAVE-1: {grown:.4f} MiB a day with the pack, at most {GROWTH_MIB_PER_DAY}",
        f"facts                {with_pack.facts} with, {without.facts} without",
        f"wall time per fact   {slow:.1f} µs with, {quick:.1f} µs without ({slow - quick:+.1f})",
        f"save growth per day  {grown:.4f} MiB with, {plain:.4f} MiB without ({grown - plain:+.4f})",
        f"newest snapshot      {with_pack.snapshot} bytes with, {without.snapshot} without "
        f"({with_pack.snapshot - without.snapshot:+d})",
    ]


def arms(out: Path, name: str) -> dict[bool, Path]:
    """Where the world without the pack and the one with it go: each directory carries the pack's id."""
    return {False: out / "without" / name, True: out / "with" / name}


def cost(binary: Binary, source: Path, out: Path, days: int, seed: int) -> int:
    """Both arms from one source pack, the arm without first; then twice more, so the spread is seen."""
    runs: dict[bool, list[Run]] = {False: [], True: []}
    worlds = arms(out, pack_id(source))
    for remembering, world in worlds.items():
        town(source, world, remembering=remembering)
    for turn in range(3):
        for remembering, world in worlds.items():
            save = world.parent / f"save-{turn}"
            runs[remembering].append(timed(binary, world, save, days, seed))
    quickest = {arm: min(done, key=lambda run: run.seconds) for arm, done in runs.items()}
    print(f"{len(population(source))} people, {days} days, seed {seed}; the quickest of three runs")
    code, lines = compared(quickest[True], quickest[False], days)
    print("\n".join(lines))
    for arm, done in runs.items():
        print(f"seconds {'with' if arm else 'without'}: {[round(run.seconds, 1) for run in done]}")
    return code


def arguments() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="How well people remember, measured on saves.")
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("town", help="a copy of a world whose people remember")
    make.add_argument("source", type=Path)
    make.add_argument("--out", type=Path, required=True)
    make.add_argument("--without", action="store_true", help="the arm without the pack")
    for name, says in (("gate", "gate M-1"), ("agree", "the pack's rows against the oracle's")):
        command = commands.add_parser(name, help=says)
        command.add_argument("world", type=Path)
        command.add_argument("--save", type=Path, action="append", required=True)
        command.add_argument("--mineworld", type=Path, required=True)
        if name == "agree":
            command.add_argument(
                "--day", type=int, action="append", help="1, 2, …; 2, 8, 30 and 40"
            )
    spend = commands.add_parser("cost", help="one world with the pack and without it")
    spend.add_argument("source", type=Path)
    spend.add_argument("--out", type=Path, required=True)
    spend.add_argument("--mineworld", type=Path, required=True)
    spend.add_argument("--days", type=int, default=30)
    spend.add_argument("--seed", type=int, default=101)
    return parser


def main(given: Sequence[str] | None = None) -> int:
    """0: done, or PASS. 1: a threshold missed, a row that differs or a save that grows too fast. 2: not measured, or
    INCONCLUSIVE."""
    args = arguments().parse_args(given)
    try:
        if args.command == "town":
            town(args.source, args.out, remembering=not args.without)
            return 0
        binary = Binary(args.mineworld.resolve())
        if args.command == "gate":
            return gate(binary, args.world, args.save)
        if args.command == "agree":
            return agree(binary, args.world, args.save, args.day or AGREE_DAYS)
        return cost(binary, args.source, args.out, args.days, args.seed)
    except (Unmeasured, OSError, ValueError, KeyError) as why:
        # What was not measured is no verdict, whatever stopped it: Python's own exit code, 1, would say FAIL.
        print(f"INCONCLUSIVE: {why}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
