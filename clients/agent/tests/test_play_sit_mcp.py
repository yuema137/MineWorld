"""A recorded agent sits and stands through the MCP adapter, in every posture world (pr-s34d S34-d2, SD-d-7,
AC-d-7, AC-d-8; step-34 AC-S34-7).

Each test starts the real `mineworld server … --town` (so residents act) and plays two seats through the MCP
adapter over stdio: the agent, and a second seat that watches it and takes a seat first. No model is attached
and the script holds no world, place, person or seat key: worlds are found by their `systems:`, seats by
`here.seats`, places by exploring exits, people by the names the view shows. Every oracle is a server answer:
an act's outcome, a view, or what a resident perceived (`mineworld perceived`, after the server stops).

Worlds: every World Pack under `worlds/` whose `systems:` names `posture`, and the renamed-seats variant of the
first of them (`seats_variant.py`), whose sit points carry other keys and groups.
"""

from __future__ import annotations

import subprocess
from collections.abc import Callable, Coroutine
from pathlib import Path
from typing import Any, cast

import pytest
from mcp import ClientSession
from mcp_relay import Relay
from mineworld_sdk.wire.contract import ActionRecord, ActionRequest, PerceivedEvent, Rejected
from mineworld_sdk.wire.ids import ActionTypeId
from realserver import REPOSITORY, Server, binary, lakeside, seated
from seats_variant import posture_worlds, renamed_seats, seats_of
from support import run_default
from test_play_mcp import Transcript, adapter, call, until, walk

pytestmark = pytest.mark.real_server

type Start = Callable[..., Server]
SEARCH_LIMIT = 12
"""The most places one search may visit before it fails by name (as the station scenario searches)."""
RESIDENT_PATIENCE = 240.0
"""How long, in wall seconds, the agent waits for a resident to be in its place before sitting (R-d-4)."""
NEAR = 500
"""How far beside an occupied sit point the script tries to stand, in mm: within posture's default reach (750)."""
CHOICES = 5
"""How many seats one sit may try before it fails by name."""
TIME_SCALE = "10"
WORLDS = posture_worlds(REPOSITORY / "worlds")


# ── Reading a view ────────────────────────────────────────────────────────────────────────────────


def sit_offers(view: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """The view's `sit` offers by the seat each names."""
    return {offer["sit_point"]: offer for offer in view["offers"] if offer["action_type"] == "sit"}


def reachable(offer: dict[str, Any] | None) -> bool:
    """The dated rule of 2026-10-27 (pr-s34d, Q-S34c3-3): a seat may be chosen when its `sit` offer is available,
    refused only `too_far_away`, or absent (disclosed, out of offer range); a seat refused for any other reason
    (taken, crowded, forbidden) is never chosen."""
    if offer is None or offer["available"]:
        return True
    return cast(str, offer["unavailable"]["reason"]) == "too_far_away"


def choose(view: dict[str, Any]) -> dict[str, Any]:
    """SD-d-7 step 2: the first of `here.seats`, in the order shown, that `reachable` allows."""
    offers = sit_offers(view)
    for seat in view["here"].get("sit_points", []):
        if reachable(offers.get(seat["point"])):
            return cast(dict[str, Any], seat)
    pytest.fail("no seat here may be chosen", pytrace=False)


def field(line: dict[str, Any], key: str, inner: str) -> Any:  # noqa: ANN401 (a view's JSON)
    """`line[key][inner]`, or `None` when `line` has no `key`."""
    outer = cast(dict[str, Any] | None, line.get(key))
    return None if outer is None else outer.get(inner)


def person_named(view: dict[str, Any], name: str) -> dict[str, Any] | None:
    for line in view["here"]["people"]:
        if field(line, "name", "text") == name:
            return cast(dict[str, Any], line)
    return None


def name_of(view: dict[str, Any]) -> str:
    return cast(str, view["me"]["name"]["text"])


async def observe(session: ClientSession, transcript: Transcript, handle: str) -> dict[str, Any]:
    return cast(
        dict[str, Any], (await call(session, transcript, "observe", {"handle": handle}))["view"]
    )


async def full(session: ClientSession, transcript: Transcript, handle: str) -> dict[str, Any]:
    """The newest view with every page of its offers and its seats joined in: a view shows the first window of
    each list and names where it continues (`more`). Offer numbers are the view's own, so `attempt` takes them."""
    view = await observe(session, transcript, handle)
    offers, seats = list(view["offers"]), list(view["here"].get("sit_points", []))
    pages = [p for p in view["more"] if p["list"] in {"offers", "sit_points"}]
    while pages:
        page = pages.pop(0)
        shown = cast(
            dict[str, Any],
            (await call(session, transcript, "observe", {"handle": handle, "page": page}))["view"],
        )
        offers += shown["offers"] if page["list"] == "offers" else []
        seats += shown["here"].get("sit_points", []) if page["list"] == "sit_points" else []
        pages += [p for p in shown["more"] if p["list"] == page["list"]]
    return {**view, "offers": offers, "here": {**view["here"], "sit_points": seats}}


async def act(
    session: ClientSession, transcript: Transcript, handle: str, the_act: dict[str, Any]
) -> dict[str, Any]:
    return await call(session, transcript, "act", {"handle": handle, "act": the_act})


async def attempt(
    session: ClientSession,
    transcript: Transcript,
    handle: str,
    view: dict[str, Any],
    offer: dict[str, Any],
) -> dict[str, Any]:
    return await act(
        session, transcript, handle, {"kind": "attempt", "view": view["view"], "offer": offer["n"]}
    )


# ── Moving through the world ──────────────────────────────────────────────────────────────────────


async def search(
    session: ClientSession,
    transcript: Transcript,
    handle: str,
    found: Callable[[dict[str, Any]], bool],
    what: str,
) -> dict[str, Any]:
    """Walks breadth-first through exits, each place once, until a view satisfies `found`; returns that view."""
    seen: set[str] = set()
    frontier: list[str] = []
    for _ in range(SEARCH_LIMIT):
        view = await observe(session, transcript, handle)
        if found(view):
            return view
        seen.add(view["me"]["place"]["ref"])
        for line in view["here"]["exits"]:
            ref = line["leads_to"]["ref"]
            if ref not in seen and ref not in frontier:
                frontier.append(ref)
        if not frontier:
            break
        await walk(session, transcript, handle, {"place": frontier.pop(0)})
    pytest.fail(f"no place {what} within {SEARCH_LIMIT} places", pytrace=False)


async def beside(
    session: ClientSession, transcript: Transcript, handle: str, taken: dict[str, Any]
) -> tuple[dict[str, Any], dict[str, Any]]:
    """Comes within reach of a sit point somebody sits on and returns the view and that point's offer, refused
    `target_unavailable` when a spot within reach can be stood on. The point itself is occupied, so a walk onto it may be refused (bodies: nobody stands in a
    seated person); the script then tries spots `NEAR` mm from it, the test's own choice of where to stand."""
    point = taken["position"]
    for dx, dy in ((0, 0), (0, NEAR), (0, -NEAR), (NEAR, 0), (-NEAR, 0)):
        spot = {**point, "x_mm": point["x_mm"] + dx, "y_mm": point["y_mm"] + dy}
        started = await act(session, transcript, handle, {"kind": "walk_to", "to": {"point": spot}})
        if started["outcome"]["kind"] != "accepted":
            continue

        async def stopped() -> bool:
            await call(
                session,
                transcript,
                "wait",
                {"handle": handle, "until": {"kind": "walk_ended"}, "timeout_s": 20},
            )
            return (await observe(session, transcript, handle))["me"].get("walking") is None

        await until(stopped, patience=90.0, what="the walk ended")
        view = await full(session, transcript, handle)
        offer = sit_offers(view)[taken["point"]]
        if not offer["available"] and offer["unavailable"]["reason"] == "target_unavailable":
            return view, offer
    # Furniture can leave no spot within reach (a chair behind a table): the offer is then refused for distance,
    # still not available, and the attempt is refused all the same.
    view = await full(session, transcript, handle)
    return view, sit_offers(view)[taken["point"]]


async def sit_down(
    session: ClientSession, transcript: Transcript, handle: str
) -> tuple[dict[str, Any], dict[str, Any], dict[str, Any]]:
    """SD-d-7 steps 2-4: choose a seat, walk to its position, attempt its `sit` offer. Returns the seat, the view
    the offer was attempted from and the act's answer. Residents move while the agent walks: when the seat it
    reached is refused for a reason other than distance (somebody took it), it chooses again by the same rule,
    which now skips that seat, at most `CHOICES` times."""
    refused: list[tuple[str, Any]] = []
    for _ in range(CHOICES):
        seat = choose(await full(session, transcript, handle))
        await walk(session, transcript, handle, cast(dict[str, str], {"point": seat["position"]}))
        view = await full(session, transcript, handle)
        offer = sit_offers(view).get(seat["point"])
        if offer is not None and offer["available"]:
            return seat, view, await attempt(session, transcript, handle, view, offer)
        refused.append((seat["point"], offer and offer["unavailable"]))
    pytest.fail(f"no seat could be sat on in {CHOICES} choices: {refused}", pytrace=False)


# ── The scenario ──────────────────────────────────────────────────────────────────────────────────


def server_for(start: Start, world: Path, agent: str, second: str, save: Path) -> Server:
    flags = ["--town", "--grant", agent, "--grant", second, "--time-scale", TIME_SCALE]
    return start(str(world), *packs_for(world, *flags, "--save", str(save)))


async def play(start: Start, world: Path, tmp_path: Path) -> None:
    agent_seat, second_seat = seats_of(world)[:2]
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
            ha = str(
                (await call(a, transcript, "join", {"seat": agent_seat, "nickname": "Ada"}))[
                    "handle"
                ]
            )
            hb = str(
                (await call(b, transcript, "join", {"seat": second_seat, "nickname": "Bo"}))[
                    "handle"
                ]
            )
            # Step 1: the agent finds a place that lists seats; the second seat finds the agent there.
            mine = await search(
                a, transcript, ha, lambda v: bool(v["here"].get("sit_points")), "with seats"
            )
            agent_name, second_name = name_of(mine), name_of(await observe(b, transcript, hb))
            await search(
                b,
                transcript,
                hb,
                lambda v: person_named(v, agent_name) is not None,
                "with the agent",
            )

            # Adversary (b): the second seat takes a seat first. The agent walks to it; within reach, its view
            # shows the server's verdict on the taken seat, attempting it is refused, and the agent is not moved.
            taken, _, done = await sit_down(b, transcript, hb)
            assert done["outcome"]["kind"] == "accepted", done["outcome"]
            before, offer = await beside(a, transcript, ha, taken)
            assert not offer["available"], offer
            refused = await attempt(a, transcript, ha, before, offer)
            assert refused["outcome"] == {"kind": "refused", "code": "not_offered"}, refused[
                "outcome"
            ]
            after = await observe(a, transcript, ha)
            assert after["me"]["position"] == before["me"]["position"]
            assert after["me"].get("seated") is None
            # The adapter's check is a convenience: the server itself refuses a sit it did not offer.
            await server_refuses(server, world, taken["point"])

            # Step 6's precondition: a resident is here to see the agent sit (a bounded wait, R-d-4).
            async def resident_here() -> bool:
                view = await observe(a, transcript, ha)
                return any(
                    field(line, "name", "text") not in {second_name, None}
                    for line in view["here"]["people"]
                )

            await until(
                resident_here, patience=RESIDENT_PATIENCE, what="a resident came to the place"
            )

            # Steps 2-4: a free seat, by the server's verdicts; walked to by its position; sat on.
            seat, offered_from, done = await sit_down(a, transcript, ha)
            assert seat["point"] != taken["point"]
            assert done["outcome"]["kind"] == "accepted", done["outcome"]
            seated = await observe(a, transcript, ha)
            assert seated["me"]["seated"]["point"] == seat["point"]
            assert seated["me"]["seated"]["words"] == seat["words"]

            # Step 5: the second seat sees the agent seated on that seat.
            async def watched() -> bool:
                line = person_named(await observe(b, transcript, hb), agent_name)
                return line is not None and field(line, "seated", "point") == seat["point"]

            await until(watched, patience=30.0, what="the second seat saw the agent seated")

            # Adversary (a): the `sit` offer of a view before sitting is stale now.
            stale = await attempt(
                a, transcript, ha, offered_from, sit_offers(offered_from)[seat["point"]]
            )
            assert stale["outcome"] == {"kind": "refused", "code": "stale_offer"}, stale["outcome"]

            # Step 7: stand; the seat is gone from my line, and I am where I sat.
            seated = await full(a, transcript, ha)
            (stand,) = [o for o in seated["offers"] if o["action_type"] == "stand"]
            stood = await attempt(a, transcript, ha, seated, stand)
            assert stood["outcome"]["kind"] == "accepted", stood["outcome"]
            standing = await observe(a, transcript, ha)
            assert standing["me"].get("seated") is None
            assert standing["me"]["position"] == seated["me"]["position"]
    finally:
        await relay.close()
        server.stop()
    # Step 6: a resident perceived the agent sitting down — the same fact the agent itself perceived.
    own = [e.id for e in perceived(world, save, agent_seat) if e.event_type == "sat-down"]
    assert own, "the agent perceived no sat-down of its own"
    residents = [p for p in population_of(world) if p not in {agent_seat, second_seat}]
    assert any(e.id in own for p in residents for e in perceived(world, save, p)), (
        "no resident perceived the agent sitting down"
    )


async def server_refuses(server: Server, world: Path, taken: str) -> None:
    """A plain client on a third seat sends `sit` straight to the server, past every offer check: on the taken
    sit point (not offered to it as available) and on a key the place does not disclose. The server rejects
    both, by its own verdict, and the person is not seated."""
    third = await seated(server, seats_of(world)[2])
    try:
        answers: list[object] = []
        for point in (taken, "no-such-sit-point"):
            request = ActionRequest(
                actor=third.observer,
                action_type=ActionTypeId("sit"),
                target=None,
                payload=ActionRecord(action_type=ActionTypeId("sit"), payload={"point": point}),
            )
            answers.append(await third.submit(request))
        results = [getattr(answer, "result", None) for answer in answers]
        # Its verdict depends on where the third seat stands: another place (no such sit point there), too far, or
        # the point taken. Every one is a rejection by the server.
        assert isinstance(results[0], Rejected) and results[0].rejected in {
            "no_supported_interaction",
            "busy",
            "too_far_away",
            "target_unavailable",
        }, results[0]
        assert isinstance(results[1], Rejected), results[1]
        assert results[1].rejected == "no_supported_interaction", results[1]
        assert all(
            record.component_type != "posture-state"
            for entity in (third.newest.observation.entities if third.newest else [])
            if entity.id == third.observer
            for record in entity.components
        ), "the third seat is not seated"
        await third.leave()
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


def population_of(world: Path) -> list[str]:
    """The persons a manifest lists (`population:`), in its order."""
    persons: list[str] = []
    inside = False
    for line in (world / "world.yaml").read_text(encoding="utf-8").splitlines():
        if line.startswith("population:"):
            inside = True
            continue
        if inside:
            if line.startswith("  - "):
                persons.append(line[4:].split("#")[0].strip())
            elif line.strip() and not line.startswith(" "):
                break
    return persons


def run(test: Coroutine[Any, Any, None]) -> None:
    run_default(test, timeout_s=900)


def test_posture_worlds_are_found() -> None:
    # The scenario runs wherever posture is installed; at least the two reference towns are.
    assert len(WORLDS) >= 2, WORLDS


@pytest.mark.parametrize("world", WORLDS, ids=[w.name for w in WORLDS])
def test_an_agent_sits_and_stands(mineworld: Start, world: Path, tmp_path: Path) -> None:
    run(play(mineworld, world, tmp_path))


def test_an_agent_sits_and_stands_on_renamed_seats(mineworld: Start, tmp_path: Path) -> None:
    world = renamed_seats(WORLDS[0], tmp_path / "worlds" / WORLDS[0].name)
    run(play(mineworld, world, tmp_path))


def test_a_seat_with_no_offer_may_be_chosen() -> None:
    # The dated rule's "not offered" row (Q-S34c3-3): a disclosed seat with no `sit` offer is out of offer range,
    # so the script walks to it; a seat refused for any other reason is skipped.
    view: dict[str, Any] = {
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
