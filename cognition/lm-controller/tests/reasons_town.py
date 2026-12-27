"""A small town for the tests of `keep_reasons`: Alice, Bob, bread for sale and a street to walk to, on both sides of the
wire. `Town` is the run of a lockstep seat; `Hosted` is the server of a hosted one. Every id and time is a literal."""

from __future__ import annotations

import asyncio
import json
from collections.abc import Callable
from pathlib import Path
from typing import Any

from scripted_seat import OBSERVER, PLACE, FakeClock, Link, ScriptedServer, perceived, spoke, until
from support import completion
from test_lockstep_seat import FakeRun, hello
from test_speaking_hold import (
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest

BOB, BREAD, SHOP, STREET = "5", "19", "30", "40"
ONE_ACT, TWO_PARTS = "one act", "two parts"
ON: dict[str, object] = {"keep_reasons": True, "think_every_minutes": 0}
FORMS: dict[str, dict[str, object]] = {ONE_ACT: ON, TWO_PARTS: ON | {"words_with_act": True}}
TO_EAT = "to get something to eat"
ROUNDS = 100
"""How often a hosted seat gets the loop after each thing that happens."""
FELT: dict[str, int] = {"famished": 3}
"""Hunger at its last value: the pack's word and its band."""


def answer(
    form: str, act: str = "nothing", why: object = None, *, asked: bool = True, **fields: object
) -> str:
    """One answer of `form`; `act` is `walk`, `buy`, `say` or `nothing`. `asked`: the form asks for a reason."""
    offers = {"walk": 2, "buy": 1}
    body: dict[str, object] = {"act": "attempt" if act in offers else act, "offer": offers.get(act)}
    speaks = act == "say"
    if form == TWO_PARTS:
        body["act"] = "nothing" if speaks else body["act"]
        body["talk"] = "say" if speaks else "none"
    body |= {"to": "Bob" if speaks else None, "words": "Good morning." if speaks else ""}
    body |= {"why": why} if asked else {}
    return json.dumps(body | fields | {"recalls": fields.get("recalls", [])})


def fact(event: str, kind: str, payload: dict[str, Any], at: int) -> dict[str, Any]:
    body = {"event_type": kind, "schema_version": 1, "payload": payload}
    base = spoke(event, speaker=OBSERVER, listener=OBSERVER, at=at)
    return base | {"event_type": kind, "payload": body}


def person(entity: str) -> dict[str, str]:
    return {"entity": entity, "entity_type": "person"}


def _to(place: str) -> dict[str, Any]:
    where = {"entity": place, "entity_type": "place"}
    return {"place": {"place": where, "local": None, "facing": None}}


def walk_started(event: str, at: int, who: str = OBSERVER) -> dict[str, Any]:
    """As movement states it (`systems/movement/src/event.rs`): a typed person and where they go."""
    payload = {"person": person(who), "destination": _to(STREET)}
    return fact(event, "walk-started", payload, at)


def walk_replaced(event: str, at: int) -> dict[str, Any]:
    payload = {"person": person(OBSERVER), "destination": _to(STREET), "outcome": "replaced"}
    return fact(event, "walk-ended", payload, at)


def sold(event: str, at: int) -> dict[str, Any]:
    item = {"entity": BREAD, "entity_type": "item"}
    payload = {"seller": SHOP, "buyer": OBSERVER, "item": item, "count": 1, "price": 200}
    return fact(event, "sold", payload, at)


def handed(event: str, at: int, giver: str = SHOP, to: str = OBSERVER) -> dict[str, Any]:
    """As inventory states it (`systems/inventory/src/event.rs`): the two holders are bare ids."""
    item = {"entity": BREAD, "entity_type": "item"}
    payload = {"from": giver, "to": to, "item": item, "count": 1}
    return fact(event, "items-transferred", payload, at)


def bob_says(event: str, at: int) -> dict[str, Any]:
    return spoke(event, speaker=BOB, utterance=f"Morning, Alice. It is {at}.", at=at)


def _record(entity: str, kind: str, payload: object) -> dict[str, Any]:
    return {"entity": entity, "component_type": kind, "schema_version": 1, "payload": payload}


def seen(
    at: int,
    *,
    place: str = PLACE,
    walking: bool = False,
    bob_until: int | None = None,
    asleep: bool = False,
    bread: int = 0,
    felt: dict[str, int] | None = None,
    to: str = STREET,
    known: list[dict[str, Any]] | None = None,
) -> dict[str, Any]:
    """What Alice sees at `at`. `felt`: her words for hunger, each with its band; `to`: the place she can walk to;
    `bob_until`: when the line Bob is saying ends; `known`: the rows of her `recollection` (`ARC-405`)."""
    here = {"place": {"entity": place, "entity_type": "place"}, "local": None, "facing": None}

    def entity(which: str, kind: str, *records: dict[str, Any]) -> dict[str, Any]:
        return {
            "id": which,
            "entity_type": kind,
            "location": here,
            "tags": [],
            "components": list(records),
        }

    item = {"entity": BREAD, "entity_type": "item"}
    held = {"held": [{"item": item, "count": bread}] if bread else []}
    mine = [
        _record(OBSERVER, "holdings", held),
        _record(OBSERVER, "display-name", {"name": "Alice"}),
    ]
    if felt is not None:
        entries = [
            {"state": "hunger", "word": word, "band": band, "bands": 4}
            for word, band in felt.items()
        ]
        mine.append(_record(OBSERVER, "needs", {"felt": entries}))
    if known is not None:
        mine.append(_record(OBSERVER, "recollection", {"rows": known}))
    if walking:
        mine.append(_record(OBSERVER, "walking", {"destination": _to(to), "next": []}))
    if asleep:
        mine.append(_record(OBSERVER, "asleep", {"asleep": True, "since": 0}))
    bob = [_record(BOB, "display-name", {"name": "Bob"})]
    if bob_until is not None:
        bob.append(_record(BOB, "speaking", {"until": bob_until}))
    name = {PLACE: "Bakery", STREET: "High Street"}[place]
    kinds = {"kinds": [{"item": item, "name": "Bread"}]}

    def offer(kind: str, target: str | None, payload: object) -> dict[str, Any]:
        requirement = {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": True,
        }
        return {
            "action_type": kind,
            "target": target,
            "available": True,
            "unavailable_reason": None,
            "requirement": requirement,
            "payload": payload,
        }

    return {
        "observer": OBSERVER,
        "at": at,
        "self_location": here,
        "entities": [
            entity(OBSERVER, "person", *mine),
            entity(BOB, "person", *bob),
            entity(
                place,
                "place",
                _record(place, "display-name", {"name": name}),
                _record(place, "item-catalogue", kinds),
            ),
        ],
        "relations": [],
        "events": [],
        "affordances": [
            offer("talk", BOB, None),
            offer("purchase", None, {"item": item}),
            offer("walk-to", None, {"to": _to(to)}),
        ],
    }


def bought_row(event: str, at: int) -> dict[str, Any]:
    """What economy teaches me of my own purchase, as `recollection` discloses it (`systems/economy/src/lesson.rs`)."""
    words = {"text": "I bought {0} for 200.", "refs": [{"kind": BREAD}]}
    own = {"source": "mine", "lasting": False, "newest_only": False, "value": 200, "days": 1}
    when = {"first_at": at, "last_at": at, "cites": [event, event]}
    return own | when | {"subject": {"entity": BREAD}, "slot": "economy.i-bought", "wording": words}


def heard_row(number: int) -> dict[str, Any]:
    """Something I learned from others, long ago, about what is not here."""
    subject = {"named": {"kind": "thing", "id": f"far-{number}"}}
    words: dict[str, Any] = {"text": f"I heard of far thing {number}.", "refs": []}
    row = bought_row(str(9_000 + number), 0) | {"source": "witnessed", "slot": "teller.seen"}
    return row | {"subject": subject, "wording": words}


def notice(event: str, at: int, words: str) -> dict[str, Any]:
    """A notice Alice may read, in the words of the pack that states it."""
    worded: dict[str, Any] = {"text": f"The mart posted: «{words}»", "refs": [], "rule": None}
    return fact(event, "notice-published", {}, at) | {"wording": worded}


def step(at: int, *facts: dict[str, Any], **what: Any) -> dict[str, Any]:  # noqa: ANN401
    return {
        "t": "step",
        "seat": "alice",
        "at": at,
        "observation": seen(at, **what),
        "perceived": list(facts),
        "through": facts[-1]["id"] if facts else None,
    }


def is_walking(observation: dict[str, Any]) -> bool:
    mine = observation["entities"][0]["components"]
    return any(record["component_type"] == "walking" for record in mine)


def caused(kind: str, at: int, number: int, *, walking: bool = False) -> list[dict[str, Any]]:
    """What the world makes of the `number`-th request: the facts it causes, all perceived by Alice. Somebody `walking`
    who sets out again first ends the walk they are on."""
    first = 100 * number
    if kind == "walk-to" and walking:
        return [walk_replaced(str(first), at), walk_started(str(first + 1), at)]
    if kind == "walk-to":
        return [walk_started(str(first), at)]
    if kind == "purchase":
        return [sold(str(first), at), handed(str(first + 1), at)]
    return [spoke(str(first), speaker=OBSERVER, listener=BOB, utterance="Good morning.", at=at)]


class Town(FakeRun):
    """Accepts every request, and lets Alice perceive its facts with the answer. `first`: the number of its first
    request, so that a resumed run goes on counting. `refuses`: the kind of request it refuses."""

    refuses: str | None = None
    first = 1

    def __init__(self, frames: list[dict[str, Any]], **given: Any) -> None:  # noqa: ANN401
        super().__init__(frames, **given)
        self._at = 0
        self._walking = False
        self._number = self.first - 1

    async def read(self) -> str | None:
        line = await super().read()
        if line is not None and json.loads(line).get("t") == "step":
            self._at = json.loads(line)["at"]
            self._walking = is_walking(json.loads(line)["observation"])
        return line

    def write(self, line: str) -> None:
        super().write(line)
        frame = json.loads(line)
        if frame["t"] != "submit":
            return
        kind = frame["request"]["action_type"]
        reply = json.loads(self._to_send.popleft())
        if kind == self.refuses:
            reply["result"]["result"] = {"rejected": "busy"}
        else:
            self._number += 1
            facts = caused(kind, self._at, self._number, walking=self._walking)
            events = [each["id"] for each in facts]
            reply["result"]["result"] = {"accepted": {"events": events}}
            reply |= {"perceived": facts, "through": events[-1]}
        self._to_send.appendleft(json.dumps(reply))


class Model:
    """Each answer in turn, then nothing at all to do. `None` stands for a model that is down."""

    def __init__(self, form: str, *texts: str | None, asked: bool = True) -> None:
        self._texts = list(texts)
        self._nothing = answer(form, asked=asked)
        self.requests: list[CompletionRequest] = []

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self.requests.append(request)
        text = self._texts.pop(0) if self._texts else self._nothing
        return BackendFailure(reason="unauthorized") if text is None else completion(text)

    async def aclose(self) -> None:
        return None

    @property
    def prompts(self) -> list[str]:
        return [request.messages[1].text for request in self.requests]

    @property
    def happened(self) -> list[str]:
        """What each prompt says has just happened."""
        return [prompt.rsplit("WHAT JUST HAPPENED\n", 1)[1] for prompt in self.prompts]


class Hosted:
    """One life of a hosted seat. `link` carries what the test says; `accept` answers the next request."""

    def __init__(
        self, tmp_path: Path, model: Model, first: dict[str, Any], *, number: int = 1
    ) -> None:
        self.model = model
        self.link = Link(_welcome_at_scale(12), self._frame(1, first, None))
        self._seq = 1
        self._walking = is_walking(first)
        self._number = number - 1
        self._answered = 0
        self._acted: str | None = None
        self._tmp_path = tmp_path
        self.at_stop: Callable[[], None] = lambda: None
        """Runs while the seat is stopping."""

    @staticmethod
    def _frame(seq: int, observation: dict[str, Any], acted: str | None) -> str:
        head = {"t": "observation", "seq": seq, "revision": 1, "acted_through": acted}
        return json.dumps(head | {"observation": observation})

    async def sees(self, observation: dict[str, Any], *, reflects: bool = True) -> None:
        """`reflects`: the frame was made after the world considered my last request."""
        self._seq += 1
        self._walking = is_walking(observation)
        acted = self._acted if reflects else None
        self.link.say(self._frame(self._seq, observation, acted))
        await _settle(ROUNDS)

    async def hears(self, *facts: dict[str, Any]) -> None:
        self.link.say(perceived(facts[-1]["id"], *facts))
        await _settle(ROUNDS)

    def requested(self) -> list[dict[str, Any]]:
        return [frame for frame in self.link.sent if frame["t"] == "submit"]

    async def accept(
        self,
        at: int,
        *,
        facts_first: bool = False,
        number: int | None = None,
        causes: list[dict[str, Any]] | None = None,
    ) -> None:
        """`causes`: the facts it led to, when they are others than `caused` says."""
        submit = self.requested()[self._answered]
        self._answered += 1
        self._number = self._number + 1 if number is None else number
        kind = submit["request"]["action_type"]
        facts = causes or caused(kind, at, self._number, walking=self._walking)
        result = {"accepted": {"events": [each["id"] for each in facts]}}
        self._acted = str(self._number)
        answer = {"t": "result", "token": submit["token"], "result": result}
        if facts_first:
            await self.hears(*facts)
        self.link.say(json.dumps(answer | {"action_id": self._acted}))
        await _settle(ROUNDS)
        if not facts_first:
            await self.hears(*facts)

    async def lives(self, then: Callable[[], Any], **controller: Any) -> None:  # noqa: ANN401
        server = ScriptedServer(self.link)
        self.runner = _runner(self._tmp_path, server, self.model, FakeClock(), **controller)
        task = self.task = asyncio.create_task(self.runner.run())
        await until(lambda: "join" in self.link.kinds(), "the join")
        await _settle(ROUNDS)
        await then()
        await self._stops(task)

    async def _stops(self, task: asyncio.Task[None]) -> None:
        stopping = asyncio.create_task(_stop(task))
        await _settle(ROUNDS)
        self.at_stop()
        await stopping


def resumed(since: str) -> dict[str, Any]:
    return hello() | {"since": {"alice": since}}
