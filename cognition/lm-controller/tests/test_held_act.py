"""An act that waits for the end of my own line (`held_act`, `ARC-420`), in worlds with packs of their own.

```text
due          each way a held act ends, by one observation, with two values of `held_act_minutes`
own packs    a harbour whose packs offer `moor`, `row-out` and `ring-bell`: which of them wait for the words comes from the
             configuration, which are held from the world's `busy`, and neither from the code
```
"""

from __future__ import annotations

import json
from dataclasses import replace
from typing import Any

import pytest
from memory_fixtures import BOB
from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, JsonValue
from test_words_and_act import (
    HELLO,
    World,
    _affordance,  # pyright: ignore[reportPrivateUsage]
    _two_part,  # pyright: ignore[reportPrivateUsage]
    answer,
    ends,
)

from mineworld_cognition.controller.consult import ConsultRecord
from mineworld_cognition.controller.held_act import (
    ELSEWHERE,
    NOT_OPEN,
    SOMETHING_ELSE,
    TOO_LATE,
    HeldAct,
    HeldActs,
    Lapsed,
    due,
)
from mineworld_cognition.controller.parts import unmet_after
from mineworld_cognition.controller.situation import Offer, Situation

QUAY, SEA = "81", "82"
ENDS = 4_120
NORTH: JsonValue = {"berth": "north"}
SOUTH: JsonValue = {"berth": "south"}


def _seen(at: int, *offers: dict[str, Any], place: str | None = QUAY) -> Observation:
    where = {"place": {"entity": place, "entity_type": "place"}, "local": None, "facing": None}
    return Observation.model_validate(
        {
            "observer": "7",
            "at": at,
            "self_location": None if place is None else where,
            "entities": [],
            "relations": [],
            "events": [],
            "affordances": list(offers),
        }
    )


def _closed(offer: dict[str, Any], why: str = "busy") -> dict[str, Any]:
    shut = {key: value for key, value in offer.items() if key != "payload"}
    return shut | {"available": False, "unavailable_reason": why}


def _held(kind: str, payload: JsonValue, *, as_offered: bool, target: str | None = None) -> HeldAct:
    return HeldAct(
        request=ActionRequest.model_validate(
            {
                "actor": "7",
                "action_type": kind,
                "target": target,
                "payload": {"action_type": kind, "payload": payload},
            }
        ),
        as_offered=as_offered,
        until=ENDS,
        place=EntityId(QUAY),
        decided_at=4_112,
        wanted="What I chose to do did not happen",
    )


MOOR = _affordance("moor", None, NORTH)
ROW = _affordance("row-out")


@pytest.mark.parametrize("minutes", [3, 45])
def test_when_a_held_act_goes_and_when_it_lapses(minutes: int) -> None:
    most = minutes * 60
    rowing = _held("row-out", {"to": SEA}, as_offered=False)
    for at, open_now, place, becomes in (
        (ENDS - 1, (_closed(ROW),), QUAY, None),
        (ENDS, (ROW,), QUAY, rowing.request),
        (ENDS + most, (ROW,), QUAY, rowing.request),
        (ENDS + most + 1, (ROW,), QUAY, Lapsed(TOO_LATE)),
        (ENDS, (), QUAY, Lapsed(NOT_OPEN)),
        (ENDS, (_closed(ROW, "permission_denied"),), QUAY, Lapsed(NOT_OPEN)),
        (ENDS, (ROW,), SEA, Lapsed(ELSEWHERE)),
        (ENDS - 1, (_closed(ROW),), SEA, Lapsed(ELSEWHERE)),
        (ENDS, (ROW,), None, Lapsed(ELSEWHERE)),
    ):
        assert due(rowing, _seen(at, *open_now, place=place), most) == becomes, (at, place)
    late = _seen(ENDS + 5 * 3600, ROW)
    assert due(rowing, late, None) == rowing.request, "a run's first step after the line counts"


def test_an_offered_act_is_sent_as_the_world_offers_it_now() -> None:
    """The world made the payload. The same one while it is there; another only when there is no choice in it."""
    mooring = _held("moor", NORTH, as_offered=True)
    south = _affordance("moor", None, SOUTH)
    east = _affordance("moor", None, {"berth": "east"})
    for offers, sent in (((MOOR, south), NORTH), ((south,), SOUTH), ((south, east), None)):
        becomes = due(mooring, _seen(ENDS, *offers), 600)
        if sent is None:
            assert becomes == Lapsed(NOT_OPEN)
        else:
            assert isinstance(becomes, ActionRequest) and becomes.payload.payload == sent
    at_bob = _held("ring-bell", None, as_offered=False, target=BOB)
    assert due(at_bob, _seen(ENDS, _affordance("ring-bell", "6")), 600) == Lapsed(NOT_OPEN)
    assert due(at_bob, _seen(ENDS, _affordance("ring-bell", BOB)), 600) == at_bob.request


def test_an_offered_act_keeps_its_target_when_two_are_offered() -> None:
    """Two bells can be rung, each with a payload of its own. The bell I chose is rung, wherever it is in the list."""
    near = _affordance("ring-bell", BOB, {"strokes": 2})
    far = _affordance("ring-bell", "6", {"strokes": 9})
    chosen = _held("ring-bell", {"strokes": 2}, as_offered=True, target=BOB)
    for offers in ((near, far), (far, near)):
        assert due(chosen, _seen(ENDS, *offers), 600) == chosen.request
    louder = _affordance("ring-bell", BOB, {"strokes": 3})
    becomes = due(chosen, _seen(ENDS, far, louder), 600)
    assert isinstance(becomes, ActionRequest)
    assert (becomes.target, becomes.payload.payload) == (BOB, {"strokes": 3})
    assert due(chosen, _seen(ENDS, far), 600) == Lapsed(NOT_OPEN)


def test_what_i_do_meanwhile_ends_it_and_a_lapse_is_told_once() -> None:
    ended: list[tuple[str, str | None]] = []
    acts = HeldActs(lambda _act, _at, became, reason: ended.append((became, reason)))
    mooring, rowing = (
        _held("moor", NORTH, as_offered=True),
        _held("row-out", {"to": SEA}, as_offered=False),
    )
    acts.hold(mooring, 4_112)
    acts.acted(rowing.request, 4_115)
    assert acts.held is None and ended == [("lapsed", SOMETHING_ELSE)]
    assert acts.told() == (f"Day 1 01:08: What I chose to do did not happen: {SOMETHING_ELSE}.",)
    assert acts.told() == ()

    acts.hold(mooring, 4_112)
    acts.acted(mooring.request, 4_115)
    assert acts.held is None and acts.told() == (), "I did just that"


# ── A pack of its own ─────────────────────────────────────────────────────────────────────────────

MOORING, BELL = {"act": "attempt", "offer": 1}, {"act": "attempt", "offer": 2}


def _harbour() -> tuple[Situation, Observation]:
    """On the quay with Bob: my boat may be moored, and his bell rung. No pack of any bundled world is here but talk."""
    bell = _affordance("ring-bell", BOB, {"strokes": 2})
    seen = _seen(4_112, _affordance("talk", BOB), MOOR, bell)
    offers = tuple(
        Offer(number=n, action_type=ActionTypeId(kind), target_label=None, position=n)
        for n, kind in ((1, "moor"), (2, "ring-bell"))
    )
    given = _two_part().situation
    return given.model_copy(update={"offers": offers, "places": (), "sleep_offered": False}), seen


class Harbour(World):
    """The world of `test_words_and_act` with the harbour's packs, and my line's end known."""

    def settles(
        self, after_words: tuple[str, ...], until: int | None = ENDS
    ) -> tuple[ConsultRecord, list[HeldAct]]:
        situation, self.observation = _harbour()
        kept: list[HeldAct] = []
        given = replace(
            _two_part(),
            situation=situation,
            acts_after_words=frozenset(map(ActionTypeId, after_words)),
        )

        async def line_ends(events: tuple[object, ...]) -> int | None:
            assert events, "asked by the facts of the words"
            return until

        deps = replace(
            super().deps(),
            line_ends=line_ends,
            hold_act=kept.append,
        )
        self.deps = lambda: deps
        return self.decide(given), kept


@pytest.mark.parametrize("named", [("moor",), ("ring-bell", "moor"), ()], ids=str)
@pytest.mark.parametrize(
    ("act", "kind", "target"),
    [(MOORING, "moor", None), (BELL, "ring-bell", BOB)],
    ids=["moor", "ring-bell"],
)
def test_an_act_refused_while_i_speak_is_held_whatever_it_is(
    named: tuple[str, ...], act: dict[str, Any], kind: str, target: str | None
) -> None:
    world = Harbour([answer(HELLO, act)], {kind: ["busy"]})
    record, kept = world.settles(named)
    assert world.log == ["ask", "talk", kind], "refused once, and nobody is asked again"
    assert ends(record) == {"words": ("accepted", 1), "act": ("held", 1)}
    assert record.outcome == "acted" and unmet_after((), record) == ()
    (held,) = kept
    assert (held.request, held.until, held.as_offered) == (world.sent[-1], ENDS, True)
    assert held.request.target == target and held.place == QUAY
    assert held.wanted.startswith("What I chose to do")


@pytest.mark.parametrize(("named", "waits"), [(("moor",), True), (("walk-to",), False)])
def test_the_configuration_says_which_acts_wait_for_the_words(
    named: tuple[str, ...], waits: bool
) -> None:
    world = Harbour([answer(HELLO, MOORING)], speaking=True)
    record, kept = world.settles(named)
    order = ["wait", "talk", "moor"] if waits else ["moor", "wait", "talk"]
    assert world.log == ["ask", *order]
    assert ends(record)["act"] == ("accepted", 1) and kept == []


@pytest.mark.parametrize(
    ("refusal", "until", "words"),
    [
        pytest.param("permission_denied", ENDS, HELLO, id="refused for another reason"),
        pytest.param("busy", None, HELLO, id="no end is known"),
        pytest.param("busy", 4_112, HELLO, id="the line is over"),
        pytest.param(
            "busy", ENDS, {"talk": "none", "to": None, "words": ""}, id="nothing was said"
        ),
    ],
)
def test_only_an_act_that_my_line_stands_in_the_way_of_is_held(
    refusal: str, until: int | None, words: dict[str, Any]
) -> None:
    nothing = json.dumps({"act": "nothing", "offer": None})
    world = Harbour([answer(words, MOORING), nothing], {"moor": [refusal]})
    record, kept = world.settles(("moor",), until)
    assert kept == [] and world.log[-1] == "ask", "asked again, as before"
    assert ends(record)["act"][0] == "none"


@pytest.mark.parametrize("why", ["busy", "permission_denied"])
def test_an_offer_already_marked_busy_after_my_words_is_held_unsent(why: str) -> None:
    """A hosted seat may see the offers of the moment after its words. They say what the world would answer. Closed for
    another reason than my line, the act is asked about again."""
    nothing = json.dumps({"act": "nothing", "offer": None})
    world = Harbour([answer(HELLO, MOORING), nothing])
    settle = world.settle

    async def then_shut(request: ActionRequest) -> Any:  # noqa: ANN401
        said = await settle(request)
        world.observation = _seen(4_113, _affordance("talk", BOB), _closed(MOOR, why))
        return said

    world.settle = then_shut  # type: ignore[method-assign]
    record, kept = world.settles(())
    if why != "busy":
        assert (kept, world.log) == ([], ["ask", "talk", "ask"])
        return
    assert world.log == ["ask", "talk"]
    assert ends(record)["act"] == ("held", 1) and [act.request.action_type for act in kept] == [
        "moor"
    ]
