"""What the world itself settles, read from its facts, and whether a line agrees with it (`pr-spoken-claims.md` §4.3).

Only four things: when a shop opens and closes (economy's `shop-opened`), what an item costs there (`listed`,
`price-set`, `prices-adjusted`), when somebody's shift starts and ends (employment's `hired`; schedule's own `work` part)
and what a late minute costs (employment's `wage-deduction-due` and its posted rule). A clause that puts a value beside
one of them is compared with it; the answer names what the world says.

The comparison leans towards silence. A clause that names no shop is compared with every shop, so it `differs` only when
no shop fits. A question claims nothing. Anything else is `not_comparable`, which is no verdict on the line.
"""

from __future__ import annotations

import re
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass, field
from types import MappingProxyType
from typing import ClassVar, Literal

from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import JsonValue

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.inspect.claims.values import Kind, Value, values_of

Topic = Literal["opens", "closes", "price", "shift_start", "shift_end", "fine"]
Verdict = Literal["agrees", "differs", "not_comparable"]

_TAG = re.compile(r", \w+n't \w+\?$")
"""A tag question ("…, aren't we?") claims what stands before it."""
_PART = re.compile(r"[^,]+?(?=,|\b(?:and|so|once|but|while|when)\b|$)", re.ASCII)
"""What is said of a shift stands in one part of the clause: "I'm here until six, and my shift began at one"."""
_CLAUSE = re.compile(r"[^.!?;\n]+(?:\.\d+[^.!?;\n]*)*[.!?;]?")
_OPENS = re.compile(r"\b(?:opens?|opening|opened)\b")
_CLOSES = re.compile(r"\b(?:closes?|closing|closed|shuts?)\b")
_SHOP = re.compile(r"\b(?:shops?|stores?|marts?|cafés?|cafes?|kiosk|news ?stand|doors?|counter)\b")
_PRESENT = re.compile(r"\b(?:it|we|you|they)(?:'ll| will)? (?:opens?|closes?|shuts?)\b")
_VOTE = re.compile(r"\b(?:ballots?|votes?|voting|polls?)\b")
_SHIFT = re.compile(
    r"\bshifts?\b|\b(?:start|starts|started|starting|finish|finishes|finished|ends?) (?:my |your |his |her |their )?work\b"
    r"|\bwork(?:ing)? (?:starts?|ends?|finishes|from|at|until|till)\b|\bon duty\b"
)
_EDGE = re.compile(
    r"\b(?:(?P<start>start(?:s|ed|ing)?|beg[ai]ns?|from)|(?P<end>ends?|finish(?:es|ed)?|until|till|off at|over at))\b"
)
"""Whether a time is a shift's start or its end: the nearest of these words before it says."""
_FINE = re.compile(
    r"\bfine(?= (?:of|is|was|you|us|me|him|her|them|people)\b)|\b(?:the fine|fines|fined|dock(?:s|ed)?|deduct(?:s|ed|ion)?|penalt(?:y|ies))\b"
)


class Compared(CognitionModel):
    """One value of a line set beside what the world settles."""

    topic: Topic
    said: str
    value: str
    """The value as every row of the report writes it (`Value.key`)."""
    verdict: Verdict
    world: tuple[str, ...] = ()
    """What the world says, readable: every candidate the value was compared with."""


@dataclass(frozen=True)
class _Shop:
    place: str
    operator: str
    opens: tuple[int, ...]
    closes: tuple[int, ...]


@dataclass
class World:
    """The settled things as of the last fact read, so a line is compared with the world it was said in."""

    people: dict[str, str] = field(default_factory=dict[str, str])
    places: Mapping[str, str] = field(default_factory=dict[str, str])
    """Labels of places, from the speakers' decision logs: no fact names a place."""
    items: dict[str, str] = field(default_factory=dict[str, str])
    shops: dict[str, _Shop] = field(default_factory=dict[str, _Shop])
    prices: dict[tuple[str, str], int] = field(default_factory=dict[tuple[str, str], int])
    """(seller, item) → cents."""
    adjusted: dict[str, int] = field(default_factory=dict[str, int])
    """place → per mille while an event changes its prices."""
    shifts: dict[str, tuple[str, str]] = field(default_factory=dict[str, tuple[str, str]])
    work: dict[str, tuple[str, ...]] = field(default_factory=dict[str, tuple[str, ...]])
    """When the person's own `work` part begins, for somebody no organization employs."""
    fines: dict[str, set[int]] = field(default_factory=dict[str, set[int]])
    """Amounts of each posted rule, and of the deductions made."""
    notices: list[str] = field(default_factory=list[str])
    """The wording of every notice posted so far."""

    def take(self, fact: PerceivedEvent) -> None:
        """Folds one fact, in id order."""
        body = fact.payload.payload
        if not isinstance(body, dict):
            return
        if (reads := self.TAKES.get(str(fact.event_type))) is not None:
            reads(self, body)

    def _named(self, body: Mapping[str, JsonValue]) -> None:
        self.people[entity_of(body.get("person"))] = str(body.get("name"))

    def _item_kind(self, body: Mapping[str, JsonValue]) -> None:
        self.items[entity_of(body.get("item"))] = str(body.get("name"))

    def _listed(self, body: Mapping[str, JsonValue]) -> None:
        self._price(body, body.get("price"))

    def _price_set(self, body: Mapping[str, JsonValue]) -> None:
        """A change of price says the old one (`from`) and the new one (`to`)."""
        self._price(body, body.get("to"))

    def _price(self, body: Mapping[str, JsonValue], price: JsonValue) -> None:
        if isinstance(price, int):
            self.prices[str(body.get("seller")), entity_of(body.get("item"))] = price

    def _withdrawn(self, body: Mapping[str, JsonValue]) -> None:
        self.prices.pop((str(body.get("seller")), entity_of(body.get("item"))), None)

    def _adjusted(self, body: Mapping[str, JsonValue]) -> None:
        permille = body.get("permille")
        if isinstance(permille, int):
            self.adjusted[entity_of(body.get("place"))] = permille

    def _restored(self, body: Mapping[str, JsonValue]) -> None:
        self.adjusted.pop(entity_of(body.get("place")), None)

    def _hired(self, body: Mapping[str, JsonValue]) -> None:
        job = body.get("job")
        if isinstance(job, dict):
            self.shifts[entity_of(body.get("employee"))] = (
                str(job.get("from")),
                str(job.get("until")),
            )

    def _deduction(self, body: Mapping[str, JsonValue]) -> None:
        self.fines.setdefault("deductions", set()).update(_whole(body.get("amount")))

    def _posted(self, body: Mapping[str, JsonValue]) -> None:
        self._notice(body.get("notice"), posted=True)

    def _taken_down(self, body: Mapping[str, JsonValue]) -> None:
        self._notice(body.get("notice"), posted=False)

    def _shop(self, body: Mapping[str, JsonValue]) -> None:
        hours = body.get("hours")
        spans = (
            [span for span in hours if isinstance(span, dict)] if isinstance(hours, list) else []
        )
        place = entity_of(body.get("place"))
        self.shops[place] = _Shop(
            place=place,
            operator=entity_of(body.get("operator")),
            opens=tuple(_minutes(str(span.get("from"))) for span in spans),
            closes=tuple(_minutes(str(span.get("until"))) for span in spans),
        )

    def _routine(self, body: Mapping[str, JsonValue]) -> None:
        segments = body.get("segments")
        if isinstance(segments, list):
            self.work[entity_of(body.get("person"))] = tuple(
                str(part.get("from"))
                for part in segments
                if isinstance(part, dict) and part.get("label") == "work"
            )

    def _notice(self, notice: JsonValue, *, posted: bool) -> None:
        """A posted rule that names a late minute's cost: its money amounts."""
        if not isinstance(notice, dict) or not isinstance(body := notice.get("body"), dict):
            return
        worded = body.get("worded")
        if posted:
            self.notices.append(str(worded.get("text") if isinstance(worded, dict) else body))
        if not isinstance(worded, dict) or not re.search(r"\blate|\bfine", str(worded.get("text"))):
            return
        key = f"notice {notice.get('id')}"
        if not posted:
            self.fines.pop(key, None)
            return
        refs = worded.get("refs")
        for ref in refs if isinstance(refs, list) else []:
            amount = ref.get("amount") if isinstance(ref, dict) else None
            if isinstance(amount, dict) and amount.get("unit") == "money":
                self.fines.setdefault(key, set()).update(_whole(amount.get("value")))

    TAKES: ClassVar[Mapping[str, Callable[[World, Mapping[str, JsonValue]], None]]] = (
        MappingProxyType(
            {
                "named": _named,
                "item-kind-declared": _item_kind,
                "shop-opened": _shop,
                "listed": _listed,
                "price-set": _price_set,
                "withdrawn": _withdrawn,
                "prices-adjusted": _adjusted,
                "prices-restored": _restored,
                "hired": _hired,
                "routine-assigned": _routine,
                "wage-deduction-due": _deduction,
                "notice-published": _posted,
                "notice-withdrawn": _taken_down,
            }
        )
    )
    """Fact kind → how the world takes it. `test_recorded_facts.py` reads a recorded fact of each. Employment has no fact
    that ends a job, so a shift stands until the person is hired again."""

    def names_text(self) -> str:
        """Every name the world itself uses: its people, places, items, and the wording of its posted notices."""
        return "\n".join(
            (*self.people.values(), *self.places.values(), *self.items.values(), *self.notices)
        )

    # ── A line ────────────────────────────────────────────────────────────────────────────────────

    def compare(self, utterance: str, *, speaker: str, listener: str) -> tuple[Compared, ...]:
        """Every value of the line that stands beside something the world settles."""
        found: list[Compared] = []
        whole = utterance.lower().replace("\u2019", "'")
        for match in _CLAUSE.finditer(whole):
            clause = match[0]
            if clause.endswith("?") and not _TAG.search(clause):
                continue
            values = values_of(clause)
            found.extend(self._hours(clause, whole, values))
            for part in _PART.findall(clause):
                found.extend(self._shift(part, values_of(part), speaker, listener))
            found.extend(self._money(clause, whole, values))
        return tuple(found)

    def _hours(self, clause: str, whole: str, values: tuple[Value, ...]) -> Iterable[Compared]:
        words = [("opens", m) for m in _OPENS.finditer(clause)]
        words += [("closes", m) for m in _CLOSES.finditer(clause)]
        named = self._named_shops(clause) or self._named_shops(whole)
        if _VOTE.search(whole) or not (named or _SHOP.search(clause) or _PRESENT.search(clause)):
            return
        shops = named or [shop for shop in self.shops.values() if shop.opens]
        for value in _of(values, "time"):
            near = [
                (match, topic)
                for topic, match in words
                if 0 <= value.start - match.end() <= 40
                and "," not in clause[match.end() : value.start]
            ]
            if not near:
                continue
            match, topic = max(near, key=lambda pair: pair[0].start())
            between = clause[match.end() : value.start + len(value.words)]
            if topic == "opens" and re.search(r"\b(?:until|till|to)\b", between):
                topic = "closes"
            times = [t for shop in shops for t in (shop.opens if topic == "opens" else shop.closes)]
            yield _judged(
                "opens" if topic == "opens" else "closes",
                value,
                {t % 720 for t in times},
                sorted({_clock(t) for t in times}),
            )

    def _named_shops(self, text: str) -> list[_Shop]:
        return [
            shop
            for place, shop in self.shops.items()
            if (label := self.places.get(place)) and _mentions(text, label)
        ]

    def _shift(
        self, clause: str, values: tuple[Value, ...], speaker: str, listener: str
    ) -> Iterable[Compared]:
        said = _SHIFT.search(clause)
        if said is None:
            return
        who = self._whose(clause, speaker, listener)
        shift = self.shifts.get(who)
        for value in _of(values, "time"):
            edges = [*_EDGE.finditer(clause[: value.start + len(value.words)])]
            ends = bool(edges) and edges[-1]["end"] is not None
            if shift is not None:
                times = [shift[1] if ends else shift[0]]
            else:
                times = [] if ends else [*self.work.get(who, ())]
            yield _judged(
                "shift_end" if ends else "shift_start",
                value,
                {_minutes(t) % 720 for t in times},
                times,
            )

    def _whose(self, clause: str, speaker: str, listener: str) -> str:
        for person, name in self.people.items():
            if person not in (speaker, listener) and _mentions(clause, name.split()[0]):
                return person
        if re.search(r"\b(?:i|i'm|i'll|i've|my|me)\b", clause):
            return speaker
        return listener if re.search(r"\b(?:you|you're|you'll|your)\b", clause) else ""

    def _money(self, clause: str, whole: str, values: tuple[Value, ...]) -> Iterable[Compared]:
        money = _of(values, "money")
        if not money:
            return
        if _FINE.search(clause):
            amounts = {amount for posted in self.fines.values() for amount in posted}
            for value in money:
                yield _judged("fine", value, amounts, [_dollars(a) for a in sorted(amounts)])
            return
        items = self.items_named(clause) or self.items_named(whole)
        several = {value.amount for value in values if value.kind == "number"} | {1}
        prices = {
            count * price for item in items for price in self._prices(item) for count in several
        }
        for value in money:
            yield _judged("price", value, prices, [_dollars(price) for price in sorted(prices)])

    def items_named(self, text: str) -> list[str]:
        """The items a text in small letters names, by id."""
        return [item for item, name in self.items.items() if _mentions(text, _plain(name))]

    def _prices(self, item: str) -> Iterable[int]:
        """What it costs at each shop, and while an event changes prices there, both."""
        for (seller, listed), price in self.prices.items():
            if listed != item:
                continue
            yield price
            for place, permille in self.adjusted.items():
                if (shop := self.shops.get(place)) is not None and shop.operator == seller:
                    yield price * permille // 1000


def _judged(topic: Topic, value: Value, right: set[int], world: list[str]) -> Compared:
    verdict: Verdict = (
        "not_comparable" if not right else "agrees" if value.amount in right else "differs"
    )
    return Compared(
        topic=topic, said=value.words, value=value.key, verdict=verdict, world=tuple(world)
    )


def _of(values: tuple[Value, ...], kind: Kind) -> list[Value]:
    return [value for value in values if value.kind == kind]


def entity_of(value: JsonValue) -> str:
    """An id, whether the payload writes it bare or as a reference."""
    return str(value.get("entity")) if isinstance(value, dict) else str(value)


def _whole(value: JsonValue) -> set[int]:
    return {value} if isinstance(value, int) else set()


def _minutes(clock: str) -> int:
    hour, _, minute = clock.partition(":")
    return int(hour) * 60 + int(minute[:2] or 0)


def _clock(minutes: int) -> str:
    return f"{minutes // 60:02}:{minutes % 60:02}"


def _dollars(cents: int) -> str:
    return f"${cents // 100}.{cents % 100:02}"


def _plain(name: str) -> str:
    return re.sub(r"\s*\(.*?\)", "", name)


def _mentions(text: str, name: str) -> bool:
    return re.search(rf"\b{re.escape(name.lower())}(?:s|es)?\b", text) is not None
