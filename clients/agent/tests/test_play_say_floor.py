"""`say` while my own line holds the floor, against the real server (CC-d §4.4 "Agents", ARC-393).

`mineworld server worlds/market-town --time-scale 1`, without `--town`: no controller acts, so nobody else speaks
and Alice stays where genesis put her. The visitor walks up to Alice and says a long line; the world accepts it and
the line takes speaking time. Saying again at once answers `still_speaking` with my own person as the speaker and
the `until` the server disclosed, and sends nothing. `wait` for `talk` to be offered again wakes no earlier than
that `until` (the server's verdict, read from its observation), and the same line is then accepted.
"""

from __future__ import annotations

from pathlib import Path

import pytest
from conftest import Start
from mineworld_sdk.wire.frames import Invite
from realserver import INVITE, Transcript
from support import run

from mineworld_agent import (
    JoinArgs,
    ObserveArgs,
    Player,
    PlayerConfig,
    SayArgs,
    View,
    WaitArgs,
    WalkToArgs,
)
from mineworld_agent.models import OfferAvailable, StillSpeaking, ToPerson, WalkEnded

pytestmark = pytest.mark.real_server

LINE = (
    "Good morning Alice, I walked over from the street because I wanted to ask you about the bread "
    "and the coffee here, and whether the café is always this quiet early in the day."
)
"""Thirty-odd words: several world seconds of speaking at the default rates, far longer than one call."""


async def whole(player: Player, handle: str, transcript: Transcript) -> View:
    seen = transcript(await player.observe(ObserveArgs(handle=handle))).view
    assert isinstance(seen, View)
    return seen


def test_my_own_line_holds_the_floor_until_it_ends(mineworld: Start, tmp_path: Path) -> None:
    server = mineworld("market-town", "--time-scale", "1")
    transcript = Transcript()

    async def play() -> None:
        config = PlayerConfig(server=server.url, state_dir=tmp_path / "state")
        async with Player(config, Invite(INVITE)) as player:
            joined = transcript(await player.join(JoinArgs(seat="visitor", nickname="agent")))
            h = joined.handle
            view = await whole(player, h, transcript)
            alice = next(
                p.ref
                for p in view.here.people
                if p.name is not None and p.name.text.startswith("Alice")
            )
            near = transcript(await player.walk_to(WalkToArgs(handle=h, to=ToPerson(person=alice))))
            assert near.outcome.kind == "accepted", near.outcome
            for _ in range(3):
                waited = await player.wait(WaitArgs(handle=h, until=WalkEnded(), timeout_s=25))
                if waited.woke == "walk_ended":
                    break
            else:
                pytest.fail("the walk never ended")

            said = transcript(await player.say(SayArgs(handle=h, to=alice, words=LINE)))
            assert said.outcome.kind == "accepted", said.outcome
            again = transcript(await player.say(SayArgs(handle=h, to=alice, words=LINE)))
            still = again.outcome
            assert isinstance(still, StillSpeaking), still
            assert still.speaker == view.me.ref, "my own line holds the floor"
            assert still.until > said.at, "the line takes speaking time"

            offered = transcript(
                await player.wait(
                    WaitArgs(
                        handle=h,
                        until=OfferAvailable(action_type="talk", target=alice),
                        timeout_s=25,
                    )
                )
            )
            assert offered.woke == "offer_available", offered
            assert offered.at >= still.until, "talk is offered again only once the line has ended"
            last = transcript(await player.say(SayArgs(handle=h, to=alice, words="See you.")))
            assert last.outcome.kind == "accepted", last.outcome

    run(play(), timeout_s=120)
