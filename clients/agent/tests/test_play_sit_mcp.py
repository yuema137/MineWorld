"""A recorded agent sits and stands through the MCP adapter, in every posture world (pr-s34d S34-d2, SD-d-7,
AC-d-7, AC-d-8; step-34 AC-S34-7).

Each test starts the real `mineworld server … --town` (so residents act) and plays two player seats through the
MCP adapter over stdio: the agent, and a second seat that watches it and takes a sit point first. No model is
attached and the script holds no world, place, person or sit-point key: worlds are found by their `systems:`,
sit points by `here.sit_points`, places by exploring exits, people by the names the view shows. Every oracle is a
server answer: an act's outcome, a view, or what a resident perceived (`mineworld perceived`, after the server
stops).

Worlds: every World Pack under `worlds/` whose `systems:` names `posture`, and the renamed-sit-points variant of
the first of them (`sit_points_variant.py`), whose sit points carry other keys and groups.
"""

from __future__ import annotations

import subprocess
from collections.abc import Callable, Coroutine
from pathlib import Path
from typing import Any, cast

import pytest
from mcp import ClientSession
from mcp_relay import Relay
from mineworld_sdk.wire.contract import (
    ActionRecord,
    ActionRequest,
    PerceivedEntity,
    PerceivedEvent,
    PlaceId,
    Rejected,
)
from mineworld_sdk.wire.ids import ActionTypeId
from realserver import REPOSITORY, Server, binary, lakeside, seated
from sit_points_variant import manifest_list, posture_worlds, renamed_sit_points
from support import run_default
from test_play_mcp import Transcript, adapter, call, until, walk

pytestmark = pytest.mark.real_server

type Start = Callable[..., Server]
type Json = dict[str, Any]
SEARCH_LIMIT = 12
"""The most places one search may visit before it fails by name (as the station scenario searches)."""
RESIDENT_PATIENCE = 240.0
"""How long, in wall seconds, the agent waits for a resident to be in its place before sitting (R-d-4)."""
NEIGHBOUR_MM = 750
"""How near a second sit point must be to the agent's for the second seat to take it: posture's default `reach`,
so that the agent, standing at its own point, is within reach of the taken one and hears the server's
`target_unavailable` for it (the test's own choice, adversary (b))."""
CHOICES = 5
"""How many sit points one sit may try before it fails by name."""
SIT_POINT_SPACING_MM = 510
"""Posture's `SIT_POINT_SPACING` (`systems/posture/src/point.rs`). A person standing closer than this to a sit point
makes sitting on it `target_unavailable` (`sit_verdict` rule 6, `systems/posture/src/system.rs`), although nobody
sits on it (#753)."""
TIME_SCALE = "10"
WORLDS = posture_worlds(REPOSITORY / "worlds")
JUDGED_BESIDE_TAKEN: dict[str, bool] = {}
"""Per scenario run (by world path), whether `server_refuses` judged the third seat on the taken point itself: it
is asserted only beside the occupant, so the suite asserts that this happened in at least one world."""


# ── Reading a view ────────────────────────────────────────────────────────────────────────────────


def sit_offers(view: Json) -> dict[str, Json]:
    """The view's `sit` offers by the sit point each names."""
    return {offer["sit_point"]: offer for offer in view["offers"] if offer["action_type"] == "sit"}


def reachable(offer: Json | None) -> bool:
    """The dated rule of 2026-10-27 (pr-s34d, Q-S34c3-3): a sit point may be chosen when its `sit` offer is
    available, refused only `too_far_away`, or absent (disclosed, out of offer range); one refused for any other
    reason (taken, crowded, forbidden) is never chosen."""
    if offer is None or offer["available"]:
        return True
    return cast(str, offer["unavailable"]["reason"]) == "too_far_away"


def choose(view: Json, among: Callable[[Json], bool] = lambda _: True) -> Json:
    """SD-d-7 step 2: the first of `here.sit_points`, in the order shown, that `reachable` allows (and `among`)."""
    offers = sit_offers(view)
    for point in view["here"].get("sit_points", []):
        if among(point) and reachable(offers.get(point["point"])):
            return cast(Json, point)
    pytest.fail("no sit point here may be chosen", pytrace=False)


def apart(a: Json, b: Json) -> int:
    """The squared distance between two sit points' positions, in mm²: the test's own geometry."""
    ax, ay = a["position"]["x_mm"], a["position"]["y_mm"]
    bx, by = b["position"]["x_mm"], b["position"]["y_mm"]
    return int((ax - bx) ** 2 + (ay - by) ** 2)


def neighbours(view: Json, of: Json) -> list[Json]:
    """The other sit points of my place within `NEIGHBOUR_MM` of `of`."""
    return [
        cast(Json, point)
        for point in view["here"].get("sit_points", [])
        if point["point"] != of["point"] and apart(point, of) <= NEIGHBOUR_MM**2
    ]


def near_spot(position: Json | None, spot: tuple[int, int]) -> bool:
    """Whether a person stands within 300 mm of `spot` (a give-way nudge may have moved the agent a little)."""
    if position is None:
        return False
    dx, dy = position["x_mm"] - spot[0], position["y_mm"] - spot[1]
    return bool(dx * dx + dy * dy <= 300**2)


def field(line: Json, key: str, inner: str) -> Any:  # noqa: ANN401 (a view's JSON)
    """`line[key][inner]`, or `None` when `line` has no `key`."""
    outer = cast(Json | None, line.get(key))
    return None if outer is None else outer.get(inner)


async def observe(session: ClientSession, transcript: Transcript, handle: str) -> Json:
    return cast(Json, (await call(session, transcript, "observe", {"handle": handle}))["view"])


async def full(session: ClientSession, transcript: Transcript, handle: str) -> Json:
    """The newest view with every page of its offers, sit points and people joined in: a view shows the first window
    of each list and names where it continues (`more`). Offer numbers are the view's own, so `attempt` takes them."""
    view = await observe(session, transcript, handle)
    offers, points = list(view["offers"]), list(view["here"].get("sit_points", []))
    people = list(view["here"]["people"])
    pages = [p for p in view["more"] if p["list"] in {"offers", "sit_points", "people"}]
    while pages:
        page = pages.pop(0)
        shown = cast(
            Json,
            (await call(session, transcript, "observe", {"handle": handle, "page": page}))["view"],
        )
        offers += shown["offers"] if page["list"] == "offers" else []
        points += shown["here"].get("sit_points", []) if page["list"] == "sit_points" else []
        people += shown["here"]["people"] if page["list"] == "people" else []
        pages += [p for p in shown["more"] if p["list"] == page["list"]]
    return {
        **view,
        "offers": offers,
        "here": {**view["here"], "sit_points": points, "people": people},
    }


async def act(session: ClientSession, transcript: Transcript, handle: str, the_act: Json) -> Json:
    return await call(session, transcript, "act", {"handle": handle, "act": the_act})


async def attempt(
    session: ClientSession, transcript: Transcript, handle: str, view: Json, offer: Json
) -> Json:
    return await act(
        session, transcript, handle, {"kind": "attempt", "view": view["view"], "offer": offer["n"]}
    )


# ── Moving through the world ──────────────────────────────────────────────────────────────────────


async def search(
    session: ClientSession,
    transcript: Transcript,
    handle: str,
    found: Callable[[Json], Coroutine[Any, Any, bool]],
    what: str,
) -> Json:
    """Walks breadth-first through exits, each place once, until a view satisfies `found`; returns that view."""
    seen: set[str] = set()
    frontier: list[str] = []
    visited: list[tuple[list[Any], list[Any]]] = []
    for _ in range(SEARCH_LIMIT):
        view = await full(session, transcript, handle)
        if await found(view):
            return view
        seen.add(view["me"]["place"]["ref"])
        visited.append(
            (
                [label["text"] for label in view["me"]["place"].get("labels", [])],
                [
                    (
                        field(line, "name", "text"),
                        field(line, "position", "x_mm"),
                        field(line, "position", "y_mm"),
                    )
                    for line in view["here"]["people"]
                ],
            )
        )
        for line in view["here"]["exits"]:
            ref = line["leads_to"]["ref"]
            if ref not in seen and ref not in frontier:
                frontier.append(ref)
        if not frontier:
            break
        await walk(session, transcript, handle, {"place": frontier.pop(0)})
    pytest.fail(f"no place {what} within {SEARCH_LIMIT} places; visited {visited}", pytrace=False)


def within_reach(view: Json, point: Json, reach_mm: int = NEIGHBOUR_MM) -> bool:
    """Whether `point` lies within `reach_mm` (by default `NEIGHBOUR_MM`, posture's default reach) of where I stand
    in `view`, live."""
    position = view["me"].get("position")
    if position is None:
        return False
    return apart({"position": position}, point) <= reach_mm**2


def reach_of(offer: Json | None) -> int:
    """The reach a `sit` offer discloses (`requirement.within_mm`, the world's configured value), or posture's
    default when the offer is absent or discloses none (#653 review)."""
    within = field(offer, "requirement", "within_mm") if offer is not None else None
    return NEIGHBOUR_MM if within is None else int(cast(int, within))


def own_seat(view: Json, chosen: Json) -> tuple[Json | None, Json]:
    """Step 4's judgement of a fresh view: `(offer, chosen)` when `chosen`'s `sit` offer is available; `(None,
    another)` when somebody now sits on `chosen` (re-picked by the dated rule); `(None, chosen)` when the agent stands
    out of its reach (it walks back). Any other unavailable offer contradicts the state shown, and fails with both."""
    offer = sit_offers(view).get(chosen["point"])
    if offer is not None and offer["available"]:
        return offer, chosen
    seated_on = [
        line for line in view["here"]["people"] if field(line, "seated", "point") == chosen["point"]
    ]
    reason = None if offer is None else offer["unavailable"]["reason"]
    if (seated_on or crowding(view, chosen)) and reason == "target_unavailable":
        offers = sit_offers(view)
        others = [
            point
            for point in view["here"].get("sit_points", [])
            if point["point"] != chosen["point"] and reachable(offers.get(point["point"]))
        ]
        if not others:
            raise AssertionError(
                f"somebody sits on the agent's sit point {chosen['point']} and no other free sit point is here"
            )
        return None, choose(view, lambda point: point["point"] != chosen["point"])
    if not within_reach(view, chosen, reach_of(offer)) and reason in {None, "too_far_away"}:
        return None, chosen
    raise AssertionError(
        f"the agent's sit point {chosen['point']} is offered {offer} while the view shows it free"
        f" ({[field(line, 'seated', 'point') for line in view['here']['people']]}), nobody standing within"
        f" {SIT_POINT_SPACING_MM} mm of it ({standing(view, chosen)}), and within reach of"
        f" {view['me'].get('position')}"
    )


def standing_apart(view: Json, point: Json) -> list[tuple[object, int | None]]:
    """Each standing person in `point`'s place, with their squared distance in mm² from it; `None` when the view
    gives no position. Seated people are left out: posture's rule 6 counts only people with no posture."""
    found: list[tuple[object, int | None]] = []
    for line in view["here"]["people"]:
        if line.get("seated") is not None:
            continue
        position = line.get("position")
        if position is None:
            found.append((line.get("ref"), None))
            continue
        if position.get("place") != point["position"].get("place", position.get("place")):
            continue  # in another place
        found.append((line.get("ref"), apart({"position": position}, point)))
    return found


def standing(view: Json, point: Json) -> list[tuple[object, int | None]]:
    """`standing_apart` in whole millimetres, for a failure message."""
    return [
        (ref, None if squared is None else round(squared**0.5))
        for ref, squared in standing_apart(view, point)
    ]


def crowding(view: Json, point: Json) -> bool:
    """Whether a standing person here is closer than `SIT_POINT_SPACING_MM` to `point`, judged as posture judges it:
    squared distance against the squared spacing (`sit_verdict` rule 6)."""
    return any(
        squared is not None and squared < SIT_POINT_SPACING_MM**2
        for _, squared in standing_apart(view, point)
    )


async def near(
    session: ClientSession,
    transcript: Transcript,
    handle: str,
    point: Json,
    toward: list[Json],
) -> Json:
    """The newest view, once `point` is within reach of where I stand: while it is not, I walk to the next of
    `toward` (the last repeated), at most `CHOICES` walks. Residents nudge a standing person (`gave-way`), so the
    position is read live, never assumed from an earlier arrival."""
    view = await full(session, transcript, handle)
    for walked in range(CHOICES):
        if within_reach(view, point):
            break
        goal = toward[min(walked, len(toward) - 1)]
        await walk(session, transcript, handle, cast(dict[str, str], {"point": goal["position"]}))
        view = await full(session, transcript, handle)
    return view


async def come_to(
    session: ClientSession,
    transcript: Transcript,
    handle: str,
    pick: Callable[[Json], Json | None],
) -> tuple[Json, Json, Json] | None:
    """Walks to the sit point `pick` chooses from the newest view, and returns it, the view on arrival and its
    `sit` offer there when that offer is available. Residents move while the walker walks: when the point it
    reached is refused for a reason other than distance (somebody took it), it picks again, at most `CHOICES`
    times; `None` when nothing could be reached."""
    for _ in range(CHOICES):
        point = pick(await full(session, transcript, handle))
        if point is None:
            return None
        await walk(session, transcript, handle, cast(dict[str, str], {"point": point["position"]}))
        view = await full(session, transcript, handle)
        offer = sit_offers(view).get(point["point"])
        if offer is not None and offer["available"]:
            return point, view, offer
    return None


# ── The scenario ──────────────────────────────────────────────────────────────────────────────────


def server_for(start: Start, world: Path, agent: str, second: str, save: Path) -> Server:
    third = manifest_list(world, "seats")[2]
    flags = [
        "--town",
        "--grant",
        agent,
        "--grant",
        second,
        "--grant",
        third,
        "--time-scale",
        TIME_SCALE,
    ]
    return start(str(world), *packs_for(world, *flags, "--save", str(save)))


async def play(start: Start, world: Path, tmp_path: Path) -> None:
    agent_seat, second_seat = manifest_list(world, "seats")[:2]
    save = tmp_path / "save"
    server = server_for(start, world, agent_seat, second_seat, save)
    relay = Relay(server.url, server.http)
    relay_url = await relay.start()
    logs = tmp_path / "logs"
    logs.mkdir()
    grants = server.grants()
    transcript = Transcript()
    try:
        async with (
            adapter(relay_url, tmp_path / "a-state", grants[agent_seat], logs / "a.log") as a,
            adapter(relay_url, tmp_path / "b-state", grants[second_seat], logs / "b.log") as b,
        ):
            joined = await call(a, transcript, "join", {"seat": agent_seat, "nickname": "Ada"})
            ha = str(joined["handle"])
            joined = await call(b, transcript, "join", {"seat": second_seat, "nickname": "Bo"})
            hb = str(joined["handle"])

            # Step 1: the agent finds a place that lists sit points; the second seat finds the agent there.
            # A place with two sit points within reach of each other, so adversary (b) below can take one beside
            # the agent's (a café's tables may be farther apart; a bench row is not).
            async def paired(view: Json) -> bool:
                return any(neighbours(view, point) for point in view["here"].get("sit_points", []))

            mine = await search(
                a, transcript, ha, paired, "with two sit points within reach of each other"
            )
            # The second seat finds the agent without its name (a world may name strangers only once they are
            # acquainted): the place with the agent's place's labels where a person stands at the agent's position,
            # which both seats read in that place's own frame. The position is the agent's newest, read when the
            # second seat looks: residents passing may have nudged the agent since it arrived (`gave-way`).
            where = [label["text"] for label in mine["me"]["place"].get("labels", [])]

            def with_agent(
                session: ClientSession, handle: str
            ) -> Callable[[Json], Coroutine[Any, Any, bool]]:
                """Whether `session`'s view (`handle`) is the agent's place with a person at its newest position."""

                async def found(view: Json) -> bool:
                    labels = [label["text"] for label in view["me"]["place"].get("labels", [])]
                    if labels != where:
                        return False
                    for _ in range(3):  # a nudge may fall between the two reads: read both again
                        me = (await observe(a, transcript, ha))["me"]
                        spot = (me["position"]["x_mm"], me["position"]["y_mm"])
                        if any(
                            near_spot(cast(Json | None, line.get("position")), spot)
                            for line in view["here"]["people"]
                        ):
                            return True
                        view = await full(session, transcript, handle)
                    return False

                return found

            try:
                await search(b, transcript, hb, with_agent(b, hb), f"with the agent ({where})")
            except pytest.fail.Exception as failed:
                now = await full(a, transcript, ha)
                pytest.fail(
                    f"{failed}; the agent now: {now['me']}; it sees {now['here']['people']}",
                    pytrace=False,
                )

            # Step 6's precondition: a resident is here to see the agent sit (a bounded wait, R-d-4).
            async def resident_here() -> bool:
                view = await full(a, transcript, ha)
                # The second seat is one of the people here; a resident makes two.
                return len(view["here"]["people"]) >= 2

            await until(
                resident_here, patience=RESIDENT_PATIENCE, what="a resident came to the place"
            )

            # Steps 2-3: the agent picks a sit point by the dated rule, among those with a free neighbour within
            # reach (so the second seat can take the neighbour next to it), and walks to it: its offer is available.
            def with_neighbour(view: Json) -> Json | None:
                offers = sit_offers(view)
                return choose(
                    view,
                    lambda point: any(
                        reachable(offers.get(n["point"])) for n in neighbours(view, point)
                    ),
                )

            # Adversary (b): the second seat takes a neighbour of the agent's sit point. The agent, within reach of
            # it, is told by the server that it is taken; attempting it is refused, and the agent is not moved.
            # Which neighbour is read from the live state: residents walk to seats round the agent and may have
            # nudged it (`gave-way`) since it arrived, so the neighbour is one within reach of where the agent
            # stands now, nearest first, not only of its sit point. Residents also sit (the rest band, S34-d1):
            # one may take the agent's only free neighbour while the second seat sets off (macOS CI, lakeside's
            # long table, scratch run 46449623778). The agent then walks to another sit point with a free
            # neighbour, at most `CHOICES` times; each pair is the same scenario, so nothing is relaxed.
            pair: tuple[Json, Json, tuple[Json, Json, Json]] | None = None
            for _ in range(CHOICES):
                reached = await come_to(a, transcript, ha, with_neighbour)
                assert reached is not None, "the agent reached no sit point with a free neighbour"
                chosen = reached[0]
                here = {"position": (await observe(a, transcript, ha))["me"]["position"]}

                def a_neighbour(
                    view: Json, chosen: Json = chosen, here: Json = here
                ) -> Json | None:
                    near_me = sorted(
                        (
                            p
                            for p in neighbours(view, chosen)
                            if apart(here, p) <= NEIGHBOUR_MM**2
                            and reachable(sit_offers(view).get(p["point"]))
                        ),
                        key=lambda p: apart(here, p),
                    )
                    return near_me[0] if near_me else None

                taken = await come_to(b, transcript, hb, a_neighbour)
                if taken is not None:
                    pair = (chosen, here, taken)
                    break
            assert pair is not None, (
                f"in {CHOICES} sit points, the second seat could take no neighbour of the agent's within reach"
            )
            chosen, here, taken = pair
            done = await attempt(b, transcript, hb, taken[1], taken[2])
            assert done["outcome"]["kind"] == "accepted", done["outcome"]
            # Read live again: a nudge while the second seat walked may have moved the agent out of reach. Then,
            # standing, it walks back to where it stood (at most `CHOICES` walks; never toward the seated second
            # seat, which a walk could shove), so the server judges the taken seat from within reach.
            before = await near(a, transcript, ha, taken[0], [here])
            offer = sit_offers(before)[taken[0]["point"]]
            assert not offer["available"], offer
            assert offer["unavailable"]["reason"] == "target_unavailable", (
                offer,
                before["me"].get("position"),
                taken[0]["position"],
            )
            refused = await attempt(a, transcript, ha, before, offer)
            assert refused["outcome"] == {"kind": "refused", "code": "not_offered"}, refused[
                "outcome"
            ]
            after = await observe(a, transcript, ha)
            assert after["me"]["position"] == before["me"]["position"]
            assert after["me"].get("seated") is None
            # The adapter's check is a convenience: the server itself refuses a sit it did not offer. A third
            # seat is first walked into the agent's place by its own adapter (found as the second seat found the
            # agent), so that the plain client's `sit` names the taken point itself, not a same-key point of
            # another place (red-team #639).
            third_seat = manifest_list(world, "seats")[2]
            async with adapter(
                relay_url, tmp_path / "c-state", grants[third_seat], logs / "c.log"
            ) as c:
                joined = await call(c, transcript, "join", {"seat": third_seat, "nickname": "Cy"})
                hc = str(joined["handle"])
                await search(c, transcript, hc, with_agent(c, hc), f"with the agent ({where})")
                JUDGED_BESIDE_TAKEN[str(world)] = await server_refuses(
                    server, third_seat, taken[0]["point"]
                )

            # Step 4: the agent sits on its own sit point, from the newest view, standing within its reach (it may
            # have stepped toward the taken one above, or been nudged since).
            # Residents sit too (the rest band, S34-d1): one may have taken the agent's sit point meanwhile (macOS CI,
            # lakeside, #540 run 46513284829). `own_seat` judges each fresh view: sit, or re-pick only when the
            # view shows the point taken or the agent out of its reach; any other refusal fails (#649's model).
            for _ in range(CHOICES):
                offered_from = await near(a, transcript, ha, chosen, [chosen])
                offer, chosen = own_seat(offered_from, chosen)
                if offer is not None:
                    break
            else:
                pytest.fail(
                    f"in {CHOICES} views the agent found no sit point of its own to sit on",
                    pytrace=False,
                )
            done = await attempt(a, transcript, ha, offered_from, offer)
            assert done["outcome"]["kind"] == "accepted", done["outcome"]
            sitting = await observe(a, transcript, ha)
            assert sitting["me"]["seated"]["point"] == chosen["point"]
            assert sitting["me"]["seated"]["words"] == chosen["words"]

            # Step 5: the second seat sees the agent seated on that sit point.
            async def watched() -> bool:
                people = (await full(b, transcript, hb))["here"]["people"]
                return any(field(line, "seated", "point") == chosen["point"] for line in people)

            await until(watched, patience=30.0, what="the second seat saw the agent seated")

            # Adversary (a): the `sit` offer of a view before sitting is stale now.
            stale = await attempt(a, transcript, ha, offered_from, offer)
            assert stale["outcome"] == {"kind": "refused", "code": "stale_offer"}, stale["outcome"]

            # Step 7: stand; the sit point is gone from my line, and I am where I sat.
            sitting = await full(a, transcript, ha)
            (stand,) = [o for o in sitting["offers"] if o["action_type"] == "stand"]
            stood = await attempt(a, transcript, ha, sitting, stand)
            assert stood["outcome"]["kind"] == "accepted", stood["outcome"]
            standing = await observe(a, transcript, ha)
            assert standing["me"].get("seated") is None
            assert standing["me"]["position"] == sitting["me"]["position"]
    finally:
        await relay.close()
        server.stop()
    # Step 6: a resident perceived the agent sitting down — the same fact the agent itself perceived.
    own = [e.id for e in perceived(world, save, agent_seat) if e.event_type == "sat-down"]
    assert own, "the agent perceived no sat-down of its own"
    residents = [
        p for p in manifest_list(world, "population") if p not in {agent_seat, second_seat}
    ]
    assert any(e.id in own for p in residents for e in perceived(world, save, p)), (
        "no resident perceived the agent sitting down"
    )


def occupant(entity: PerceivedEntity) -> tuple[PlaceId, str] | None:
    """The place and sit point a perceived person sits on (posture's `posture-state`,
    `{ seated: { place, point, since } }`), or `None` standing."""
    for record in entity.components:
        if record.component_type != "posture-state":
            continue
        payload = cast(Json, record.payload) if isinstance(record.payload, dict) else {}
        row = payload.get("seated")
        if isinstance(row, dict):
            seated_row = cast(Json, row)
            return PlaceId.model_validate(seated_row["place"]), str(seated_row["point"])
    return None


async def server_refuses(server: Server, seat: str, taken: str) -> bool:
    """A plain client takes over `seat` (walked into the taken point's place by its adapter) and sends `sit`
    straight to the server, past every offer check: on the taken sit point and on a key no place discloses. The
    server rejects both by its own verdict; on the taken point any rejection (too far, or taken), the occupancy
    verdict itself being the agent's, asserted above.

    A sit point's key is its place's own (a renamed world repeats `point-NN` in every place), so in another place
    the same key names that place's own point, which the server may rightly let the seat take. Where the seat
    stands is therefore read live: it is judged on the taken point only when it perceives that point's occupant
    in its own place (`posture-state`'s `seated { place, point }`). Returns whether it was, which the suite
    asserts happened (`test_the_third_seat_was_judged_on_the_taken_point_in_some_world`)."""
    third = await seated(server, seat, take_over=True)
    try:
        frame = third.newest or await third.changed()
        here = frame.observation.self_location
        beside_taken = here is not None and any(
            occupant(entity) == (here.place, taken) for entity in frame.observation.entities
        )
        results: list[object] = []
        for point in (taken, "no-such-sit-point"):
            request = ActionRequest(
                actor=third.observer,
                action_type=ActionTypeId("sit"),
                target=None,
                payload=ActionRecord(action_type=ActionTypeId("sit"), payload={"point": point}),
            )
            results.append(getattr(await third.submit(request), "result", None))
        if beside_taken:
            assert isinstance(results[0], Rejected), results[0]
        assert isinstance(results[1], Rejected), results[1]
        assert results[1].rejected == "no_supported_interaction", results[1]
        await third.leave()
        return beside_taken
    finally:
        await third.close()


def packs_for(world: Path, *flags: str) -> list[str]:
    """`flags`, with the pack roots a world that `requires:` packs resolves them from (as `lakeside` gives)."""
    if "\nrequires:" in (world / "world.yaml").read_text(encoding="utf-8"):
        return list(lakeside(*flags))
    return list(flags)


def perceived(world: Path, save: Path, person: str) -> list[PerceivedEvent]:
    """`mineworld perceived <world> --save <save> --person <person> --json`: what `person` perceived."""
    done = subprocess.run(
        [
            str(binary()),
            "perceived",
            str(world),
            "--save",
            str(save),
            "--person",
            person,
            "--json",
            *packs_for(world),
        ],
        cwd=REPOSITORY,
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=60,
        check=False,
    )
    assert done.returncode == 0, f"mineworld perceived failed ({done.returncode}): {done.stderr}"
    return [
        PerceivedEvent.model_validate_json(line)
        for line in done.stdout.splitlines()
        if line.strip()
    ]


def run(test: Coroutine[Any, Any, None]) -> None:
    run_default(test, timeout_s=900)


def test_posture_worlds_are_found() -> None:
    # The scenario runs wherever posture is installed; at least the two reference towns are.
    assert len(WORLDS) >= 2, WORLDS


@pytest.mark.parametrize("world", WORLDS, ids=[w.name for w in WORLDS])
def test_an_agent_sits_and_stands(mineworld: Start, world: Path, tmp_path: Path) -> None:
    run(play(mineworld, world, tmp_path))


def test_an_agent_sits_and_stands_on_renamed_sit_points(mineworld: Start, tmp_path: Path) -> None:
    world = renamed_sit_points(WORLDS[0], tmp_path / "worlds" / WORLDS[0].name)
    run(play(mineworld, world, tmp_path))


def test_the_third_seat_was_judged_on_the_taken_point_in_some_world() -> None:
    # Red-team #639 nit: `server_refuses` asserts the third seat's verdict on the taken point only beside its
    # occupant, so across every posture world and the renamed variant that assertion must have run at least
    # once, or the adversary is vacuous. Runs after the scenarios above (file order); needs all of them.
    if len(JUDGED_BESIDE_TAKEN) < len(WORLDS) + 1:
        pytest.skip(
            f"needs every scenario of this file in this session; ran {sorted(JUDGED_BESIDE_TAKEN)}"
        )
    assert any(JUDGED_BESIDE_TAKEN.values()), JUDGED_BESIDE_TAKEN


def test_a_sit_point_with_no_offer_may_be_chosen() -> None:
    # The dated rule's "not offered" row (Q-S34c3-3): a disclosed sit point with no `sit` offer is out of offer
    # range, so the script walks to it; one refused for any other reason is skipped.
    view: Json = {
        "here": {"sit_points": [{"point": "a"}, {"point": "b"}, {"point": "c"}]},
        "offers": [
            {
                "action_type": "sit",
                "sit_point": "a",
                "available": False,
                "unavailable": {"reason": "target_unavailable"},
            },
        ],
    }
    assert choose(view)["point"] == "b"


def _step4_view(me_x: int, seated: str | None, reason: str | None) -> Json:
    """Two sit points, `a` at x = 0 and `b` at x = 500; the agent at `me_x`; somebody seated on `seated`; `a`'s
    offer available when `reason` is None, else refused for it."""
    points = [{"point": p, "position": {"x_mm": x, "y_mm": 0}} for p, x in (("a", 0), ("b", 500))]
    offers: list[Json] = [
        {"action_type": "sit", "sit_point": "b", "available": True, "unavailable": None}
    ]
    offers.append(
        {
            "action_type": "sit",
            "sit_point": "a",
            "available": reason is None,
            "unavailable": None if reason is None else {"reason": reason},
        }
    )
    people = [{"ref": "E9", "seated": None if seated is None else {"point": seated}}]
    return {
        "me": {"position": {"x_mm": me_x, "y_mm": 0}},
        "here": {"sit_points": points, "people": people},
        "offers": offers,
    }


def test_step4_sits_re_picks_a_taken_point_walks_back_and_fails_otherwise() -> None:
    # #540 run 46513284829 (lakeside): the agent's own sit point was unavailable at step 4. `own_seat` re-picks only
    # when the fresh view shows why: somebody sits there, or the agent stands out of reach.
    a: Json = {"point": "a", "position": {"x_mm": 0, "y_mm": 0}}
    offer, point = own_seat(_step4_view(100, None, None), a)
    assert offer is not None and offer["sit_point"] == "a" and point is a
    assert own_seat(_step4_view(100, "a", "target_unavailable"), a) == (
        None,
        _step4_view(0, None, None)["here"]["sit_points"][1],
    )
    assert own_seat(_step4_view(5000, None, "too_far_away"), a) == (None, a)
    # Refused although the view shows the point free and the agent within reach: offer and state disagree.
    with pytest.raises(AssertionError, match=r"target_unavailable.*shows it free.*within reach"):
        own_seat(_step4_view(100, None, "target_unavailable"), a)
    with pytest.raises(AssertionError, match=r"too_far_away.*shows it free.*within reach"):
        own_seat(_step4_view(100, None, "too_far_away"), a)


def test_step4_re_picks_a_point_a_standing_person_crowds_and_fails_otherwise() -> None:
    # #753 (windows-2025, run 47832116088): `point-02` was refused `target_unavailable` while nobody sat on it.
    # Posture also refuses a point a standing person is closer to than `SIT_POINT_SPACING` (`sit_verdict` rule 6),
    # and the view shows where people stand: within the spacing `own_seat` re-picks; at it or beyond, or with no
    # position shown, the refusal is unexplained and fails with the distances.
    a: Json = {"point": "a", "position": {"x_mm": 0, "y_mm": 0}}

    def crowded(at: int | None) -> Json:
        view = _step4_view(100, None, "target_unavailable")
        view["here"]["people"][0]["position"] = None if at is None else {"x_mm": 0, "y_mm": at}
        return view

    assert own_seat(crowded(SIT_POINT_SPACING_MM - 1), a) == (
        None,
        _step4_view(0, None, None)["here"]["sit_points"][1],
    )
    with pytest.raises(
        AssertionError, match=r"nobody standing within 510 mm of it \(\[\(\x27E9\x27, 510\)\]\)"
    ):
        own_seat(crowded(SIT_POINT_SPACING_MM), a)
    with pytest.raises(AssertionError, match=r"\(\[\(\x27E9\x27, None\)\]\)"):
        own_seat(crowded(None), a)
    # #773 review R1: a person SEATED on another point within the spacing does not crowd `a` (rule 6 counts standing
    # people only), so a refusal with only such a neighbour stays unexplained.
    seated_near = _step4_view(100, "b", "target_unavailable")
    seated_near["here"]["people"][0]["position"] = {"x_mm": 0, "y_mm": SIT_POINT_SPACING_MM - 1}
    with pytest.raises(AssertionError, match=r"nobody standing within 510 mm of it \(\[\]\)"):
        own_seat(seated_near, a)


def test_step4_reads_the_reach_the_offer_discloses_and_names_a_place_with_no_free_point() -> None:
    # #653 review: the walk-back judgement uses the world's configured reach (`requirement.within_mm`), and a taken
    # point with no other free one fails by name.
    a: Json = {"point": "a", "position": {"x_mm": 0, "y_mm": 0}}
    far = _step4_view(900, None, "too_far_away")
    assert own_seat(far, a) == (None, a)  # 900 mm is beyond posture's default 750 mm: walk back
    far["offers"][1]["requirement"] = {"within_mm": 1000}
    with pytest.raises(AssertionError, match=r"too_far_away.*within reach"):
        own_seat(far, a)  # within the disclosed 1 000 mm, so the refusal contradicts the view
    full = _step4_view(100, "a", "target_unavailable")
    full["offers"][0] = {
        "action_type": "sit",
        "sit_point": "b",
        "available": False,
        "unavailable": {"reason": "target_unavailable"},
    }
    with pytest.raises(AssertionError, match=r"no other free sit point is here"):
        own_seat(full, a)
