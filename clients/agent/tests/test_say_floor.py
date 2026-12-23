"""`say` while the floor is held (CC-d, `pr-cc-d-speaking-time.md` §4.4 "Agents", ARC-393).

A line takes speaking time. While the person spoken to, or I, is speaking, conversation offers `talk` refused `busy`
and discloses `speaking { until }` on the speaker. `say` then answers at once `still_speaking { speaker, until }`, with
`until` the disclosed value, and sends nothing; a server `rejected { busy }` (the floor taken between the view and the
line) is worded the same. Once an observation no longer discloses the line and offers `talk` again, the line is sent.

A scripted seat holds a real observation (`planted.py`: the visitor `10` in Market Town's café, offered `talk` to
`11`), with conversation's records planted in the shapes c2 writes (`systems/conversation/src/system.rs`,
`discloses`: `speaking`, schema 1, payload `{ "until": T }`; the offer `refused(Busy)`). Expected values are the
literals planted here, never the adapter's own report.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from types import SimpleNamespace
from typing import Any, cast

from mineworld_sdk import offers
from mineworld_sdk.reconnect import NotConnected
from mineworld_sdk.session import Answered
from mineworld_sdk.wire.contract import (
    Accepted,
    AcceptedBody,
    ActionRequest,
    ActionResult,
    Rejected,
)
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import ActionId, ActionTypeId, EntityId
from planted import Raw, decoded, me, plant, recorded
from support import run

from mineworld_agent.handle import Handle
from mineworld_agent.models import ActResult, EventLine, SayArgs
from mineworld_agent.player import Player, PlayerConfig
from mineworld_agent.refs import RefTable
from mineworld_agent.view import Rendered, render

HANDLE = "0123456789abcdef0123456789abcdef"
TALK = ActionTypeId("talk")
LISTENER = "11"
"""The person the recorded café offers `talk` to, available."""
UNTIL = 25_230
"""The world second the planted line ends: any value; it is only carried into the wording."""
WORDS = "Lovely day, isn't it?"


def _nothing(_: ActionId) -> list[EventLine]:
    """The inbox's facts an accepted line caused: none are planted."""
    return []


@dataclass(slots=True)
class FloorHandle:
    """A seat whose newest observation the test sets, and whose sends the world answers with `answer` (or nothing
    at all, `NotConnected`, when `answer` is `None`)."""

    rendered_: Rendered
    refs: RefTable
    answer: ActionResult | None = None
    sent: list[ActionRequest] = field(default_factory=list[ActionRequest])
    lost: None = None
    pacer: None = None
    last_at: int | None = None
    last_action: tuple[int, ActionId] | None = None
    inbox: SimpleNamespace = field(default_factory=lambda: SimpleNamespace(caused_by=_nothing))
    seat: SimpleNamespace = field(
        default_factory=lambda: SimpleNamespace(
            clock=None, welcome=SimpleNamespace(world=SimpleNamespace(time_scale=1, paused=False))
        )
    )

    def touch(self) -> None:
        return None

    def rendered(self) -> Rendered:
        return self.rendered_

    async def send(self, request: ActionRequest) -> tuple[int, Answered]:
        self.sent.append(request)
        if self.answer is None:
            raise NotConnected()
        return 1, Answered(action_id=ActionId("41"), result=self.answer)

    async def delivered_through(self, events: list[Any], patience: float) -> None:
        return None

    async def reflecting(self, patience: float) -> None:
        return None


def talk_offer(value: Raw) -> Raw:
    return next(
        a for a in value["affordances"] if a["action_type"] == "talk" and a["target"] == LISTENER
    )


def floor_held(value: Raw, speaker: str, until: int = UNTIL) -> Raw:
    """The café while `speaker` is speaking: its `speaking { until }` disclosed, and `talk` to the listener offered
    refused `busy`, as conversation offers it while either party speaks."""
    plant(value, speaker, "speaking", {"until": until})
    offer = talk_offer(value)
    offer.update(available=False, unavailable_reason="busy", payload=None)
    return value


def seated(value: Raw, answer: ActionResult | None = None) -> tuple[Player, FloorHandle]:
    refs = RefTable()
    handle = FloorHandle(rendered_=render(decoded(value), refs, 1, True), refs=refs, answer=answer)
    player = Player(PlayerConfig(server="ws://127.0.0.1:1/ws"), Invite("mwagent-scripted"))
    player._handles[HANDLE] = cast(Handle, handle)  # pyright: ignore[reportPrivateUsage]
    return player, handle


def say(player: Player, handle: FloorHandle) -> ActResult:
    to = handle.refs.ref(EntityId(LISTENER))
    return run(player.say(SayArgs(handle=HANDLE, to=to, words=WORDS)), timeout_s=30)


def test_saying_to_a_person_who_is_speaking_answers_still_speaking_until_and_sends_nothing() -> (
    None
):
    player, handle = seated(floor_held(recorded(), LISTENER))
    answer = say(player, handle)
    assert answer.outcome.model_dump(mode="json") == {
        "kind": "still_speaking",
        "speaker": handle.refs.ref(EntityId(LISTENER)),
        "until": UNTIL,
    }
    assert handle.sent == [], "the tool does not wait and the world is not asked"


def test_saying_while_i_am_speaking_names_me_as_the_speaker() -> None:
    value = recorded()
    player, handle = seated(floor_held(value, me(value)))
    answer = say(player, handle)
    assert answer.outcome.model_dump(mode="json") == {
        "kind": "still_speaking",
        "speaker": handle.refs.ref(EntityId(me(value))),
        "until": UNTIL,
    }
    assert handle.sent == []


def test_a_server_busy_is_worded_from_the_disclosure() -> None:
    # The offer was available when the line left; the world answered `busy` (someone took the floor in between),
    # and the newest observation discloses the speaker.
    value = recorded()
    plant(value, LISTENER, "speaking", {"until": UNTIL})
    player, handle = seated(value, answer=Rejected(rejected="busy"))
    answer = say(player, handle)
    assert len(handle.sent) == 1
    assert answer.outcome.model_dump(mode="json") == {
        "kind": "still_speaking",
        "speaker": handle.refs.ref(EntityId(LISTENER)),
        "until": UNTIL,
    }


def test_a_busy_with_no_speaker_disclosed_stays_the_worlds_answer() -> None:
    # `busy` alone does not say anyone is speaking; without a disclosure the answer is the world's, unchanged.
    player, handle = seated(recorded(), answer=Rejected(rejected="busy"))
    answer = say(player, handle)
    assert answer.outcome.model_dump(mode="json") == {
        "kind": "rejected",
        "reason": "busy",
        "system_code": None,
    }


def test_a_speaking_record_does_not_turn_another_refusal_into_still_speaking() -> None:
    # The listener is disclosed speaking but `talk` is refused for distance: the verdict is the world's.
    value = recorded()
    plant(value, LISTENER, "speaking", {"until": UNTIL})
    talk_offer(value).update(available=False, unavailable_reason="too_far_away", payload=None)
    player, handle = seated(value)
    answer = say(player, handle)
    assert answer.outcome.model_dump(mode="json") == {"kind": "refused", "code": "not_offered"}


def test_after_the_line_ends_the_same_say_is_sent_and_accepted() -> None:
    held = floor_held(recorded(), LISTENER)
    player, handle = seated(held, answer=Accepted(accepted=AcceptedBody(events=[])))
    assert say(player, handle).outcome.kind == "still_speaking"
    # The first observation at or after `until`: no `speaking` record, `talk` offered again.
    ended = recorded()
    ended["at"] = UNTIL
    observation = decoded(ended)
    handle.rendered_ = render(observation, handle.refs, 2, True)
    answer = say(player, handle)
    assert answer.outcome.model_dump(mode="json") == {"kind": "accepted", "events": []}
    target = EntityId(LISTENER)
    assert handle.sent == [
        offers.request(observation, TALK, target=target, payload={"utterance": WORDS})
    ]
