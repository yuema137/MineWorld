"""The scripted, model-free seat of a brief round's A5a check (PROTOCOL.md §5.2): it plays one seat of a hosted world
through `mineworld_agent`'s public `Player`, the library the `mineworld-agent mcp` adapter serves (ARC-96), and
reports whether the world accepted one of its acts.

    MINEWORLD_GRANT=… uv run python tools/onboarding/seat.py --server ws://127.0.0.1:PORT/ws --seat SEAT \
        --state-dir DIR --log FILE

It joins, observes, and attempts the offers the view lists, available and complete, in the view's order; when nothing
is offered (alone in a place) it walks to the first exit's place. It stops at the first `accepted` act or after
`ATTEMPTS`, then leaves. It prints one JSON line: `accepted`, `attempts` (each act's kind and outcome), `seconds` to the
first accepted act, and `place` (the seat's place's reference in the first view). It decides nothing a model would.

It never imports the MCP SDK: `mcp` belongs to `clients/agent` alone and is imported by its one adapter module
(INV-S27-9, ARC-96). `Player` is what that adapter calls for every tool, so the seat exercises the same join, view,
offer and act path. Run with the workspace's interpreter (`uv run`), where `mineworld-agent` is installed.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import sys
import time
from pathlib import Path
from typing import Any

from mineworld_agent import (
    AttemptArgs,
    JoinArgs,
    LeaveArgs,
    ObserveArgs,
    Player,
    PlayerConfig,
    View,
    WalkToArgs,
)
from mineworld_agent.models import AgentModel, json_bytes, render_text
from mineworld_sdk.wire.frames import Invite

# At most this many acts are tried before the seat gives up.
ATTEMPTS = 8
# The variable the seat's grant comes in (the same one `mineworld-agent mcp` reads).
GRANT = "MINEWORLD_GRANT"


class OverCap(Exception):
    """A result the `mineworld-agent mcp` adapter would refuse for its size (`mcp_server._answer`)."""


def checked[R: AgentModel](tool: str, result: R, limit: int) -> R:
    """The adapter's own result check, applied here without the MCP SDK (red-team review of #631): a result whose
    structured JSON or text rendering exceeds the byte cap is answered `internal` over MCP, so a world that produces
    one cannot be played by an outside agent, and A5a fails naming the tool and the size."""
    structured = json_bytes(result)
    text = len(render_text(result).encode("utf-8"))
    if structured > limit or text > limit:
        raise OverCap(
            f"the {tool} result is {structured} B as JSON and {text} B as text, over the adapter's cap of {limit} B"
        )
    return result


def next_act(view: View, handle: str, tried: set[tuple[str, str | None]]) -> tuple[str, Any] | None:
    """The first offer not yet tried that can be sent as it is; else a walk to the first exit's place; else None."""
    for offer in view.offers:
        key = (str(offer.action_type), offer.target)
        if offer.available and offer.complete and key not in tried:
            tried.add(key)
            return key[0], AttemptArgs(handle=handle, view=view.view, offer=offer.n)
    for exit_line in view.here.exits:
        key = ("walk_to", exit_line.leads_to.ref)
        if key not in tried:
            tried.add(key)
            return "walk_to", WalkToArgs.model_validate({"handle": handle, "to": {"place": key[1]}})
    return None


async def play(server: str, seat: str, state: Path, limit: int | None = None) -> dict[str, Any]:
    """Plays the seat. `limit` is the result cap; by default the one `mineworld-agent mcp` applies with the same
    default configuration (`max_result_bytes`). A test passes a smaller one to show every result is checked."""
    grant = os.environ.get(GRANT)
    if not grant:
        return {"accepted": False, "error": f"no {GRANT} in the environment"}
    config = PlayerConfig(server=server, state_dir=state)
    limit = config.max_result_bytes if limit is None else limit
    started = time.monotonic()
    attempts: list[dict[str, Any]] = []
    accepted_after: float | None = None
    place: str | None = None
    try:
        async with Player(config, Invite(grant)) as player:
            joined = checked(
                "join", await player.join(JoinArgs(seat=seat, nickname="onboarding-check")), limit
            )
            handle = joined.handle
            place = joined.view.me.place.ref if joined.view.me.place is not None else None
            tried: set[tuple[str, str | None]] = set()
            while len(attempts) < ATTEMPTS and accepted_after is None:
                seen = checked("observe", await player.observe(ObserveArgs(handle=handle)), limit)
                if not isinstance(
                    seen.view, View
                ):  # `observe` without `since_view` gives a whole view
                    break
                chosen = next_act(seen.view, handle, tried)
                if chosen is None:
                    break
                kind, arguments = chosen
                result = checked(
                    kind,
                    await player.attempt(arguments)
                    if isinstance(arguments, AttemptArgs)
                    else await player.walk_to(arguments),
                    limit,
                )
                attempts.append({"action_type": kind, "outcome": result.outcome.kind})
                if result.outcome.kind == "accepted":
                    accepted_after = time.monotonic() - started
            checked("leave", await player.leave(LeaveArgs(handle=handle)), limit)
    except OverCap as error:
        return {"accepted": False, "attempts": attempts, "error": str(error), "place": place}
    return {
        "accepted": accepted_after is not None,
        "attempts": attempts,
        "seconds": None if accepted_after is None else round(accepted_after, 1),
        "place": place,
    }


def main(arguments: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Play one seat through mineworld_agent's Player.")
    parser.add_argument("--server", required=True)
    parser.add_argument("--seat", required=True)
    parser.add_argument("--state-dir", type=Path, required=True)
    parser.add_argument("--log", type=Path, required=True)
    options = parser.parse_args(arguments)
    options.state_dir.mkdir(parents=True, exist_ok=True)
    try:
        result = asyncio.run(play(options.server, options.seat, options.state_dir))
    except Exception as error:  # the check records any failure as evidence, never a crash
        result = {"accepted": False, "error": f"{type(error).__name__}: {error}"[:400]}
    options.log.write_text(json.dumps(result) + "\n", encoding="utf-8")
    print(json.dumps(result))
    return 0 if result.get("accepted") else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
