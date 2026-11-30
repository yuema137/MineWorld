"""The scripted, model-free MCP seat of a brief round's A5a check (PROTOCOL.md §5.2): it plays one seat of a hosted
world through the public `mineworld-agent mcp` adapter, over stdio, with the official MCP client, exactly as an
outside agent would, and reports whether the world accepted one of its acts.

    MINEWORLD_GRANT=… python tools/onboarding/seat.py --server ws://127.0.0.1:PORT/ws --seat SEAT \
        --state-dir DIR --log FILE

It joins, observes, and attempts the offers the view lists, available and complete, in the view's order, until one
is `accepted` or `ATTEMPTS` have been tried; then it leaves. It prints one JSON line: `accepted`, `attempts`
(each offer's action type and outcome), `seconds` to the first accepted act, and `place` (the seat's place's
reference in the first view). It decides nothing a model would: the first offer that can be sent is sent.
Run with the workspace's interpreter (`uv run`), where `mcp` and `mineworld-agent` are installed (Q-OB-10).
"""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import sys
import time
from pathlib import Path
from typing import Any, cast

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from mcp.types import CallToolResult, TextContent

# At most this many offers are attempted before the seat gives up.
ATTEMPTS = 8
# The variable the adapter reads its seat grant from (clients/agent's `__main__.GRANT_VARIABLE`).
GRANT = "MINEWORLD_GRANT"


def text_of(answer: CallToolResult) -> str:
    first = answer.content[0] if answer.content else None
    return first.text if isinstance(first, TextContent) else ""


async def call(session: ClientSession, tool: str, arguments: dict[str, Any]) -> dict[str, Any]:
    """One tool call's structured answer; a refused call raises with the adapter's own text."""
    answer = await session.call_tool(tool, arguments)
    if answer.is_error:
        raise RuntimeError(f"{tool} refused: {text_of(answer)[:300]}")
    return cast(dict[str, Any], answer.structured_content or {})


async def play(server: str, seat: str, state: Path, log: Path) -> dict[str, Any]:
    environment = {
        name: value for name, value in os.environ.items() if not name.startswith("MINEWORLD_")
    }
    grant = os.environ.get(GRANT)
    if grant is None:
        return {"accepted": False, "error": f"no {GRANT} in the environment"}
    environment[GRANT] = grant
    parameters = StdioServerParameters(
        command=sys.executable,
        args=["-m", "mineworld_agent", "mcp", "--server", server, "--state-dir", str(state)],
        env=environment,
    )
    started = time.monotonic()
    attempts: list[dict[str, Any]] = []
    with log.open("w", encoding="utf-8") as errlog:
        async with stdio_client(parameters, errlog=errlog) as (read, write):
            async with ClientSession(read, write) as session:
                await session.initialize()
                joined = await call(session, "join", {"seat": seat, "nickname": "onboarding-check"})
                handle = str(joined["handle"])
                place: str | None = None
                tried: set[tuple[str, str | None]] = set()
                accepted_after: float | None = None
                while len(attempts) < ATTEMPTS and accepted_after is None:
                    view = cast(
                        dict[str, Any], (await call(session, "observe", {"handle": handle}))["view"]
                    )
                    me = cast(dict[str, Any], view.get("me", {}))
                    if place is None and me.get("place"):
                        place = str(cast(dict[str, Any], me["place"]).get("ref"))
                    offers = [
                        cast(dict[str, Any], offer)
                        for offer in cast(list[object], view.get("offers", []))
                        if isinstance(offer, dict)
                    ]
                    fresh = [
                        offer
                        for offer in offers
                        if offer.get("available")
                        and offer.get("complete")
                        and (str(offer.get("action_type")), offer.get("target")) not in tried
                    ]
                    if fresh:
                        offer = fresh[0]
                        tried.add((str(offer.get("action_type")), offer.get("target")))
                        kind = str(offer.get("action_type"))
                        act: dict[str, Any] = {
                            "kind": "attempt",
                            "view": int(view["view"]),
                            "offer": int(offer["n"]),
                        }
                    else:
                        # Nothing is offered here (alone in a place: nobody to talk to). Walking to the first
                        # exit's place is an act the world accepts or refuses like any other.
                        exits = cast(dict[str, Any], view.get("here", {})).get("exits", [])
                        place_to = next(
                            (
                                str(
                                    cast(
                                        dict[str, Any], cast(dict[str, Any], e).get("leads_to")
                                    ).get("ref")
                                )
                                for e in cast(list[object], exits)
                                if isinstance(e, dict)
                            ),
                            None,
                        )
                        if place_to is None or ("walk_to", place_to) in tried:
                            break
                        tried.add(("walk_to", place_to))
                        kind = "walk_to"
                        act = {"kind": "walk_to", "to": {"place": place_to}}
                    answered = await call(session, "act", {"handle": handle, "act": act})
                    outcome = cast(dict[str, Any], answered.get("outcome", {}))
                    attempts.append({"action_type": kind, "outcome": outcome.get("kind")})
                    if outcome.get("kind") == "accepted":
                        accepted_after = time.monotonic() - started
                await call(session, "leave", {"handle": handle})
    return {
        "accepted": accepted_after is not None,
        "attempts": attempts,
        "seconds": None if accepted_after is None else round(accepted_after, 1),
        "place": place,
    }


def main(arguments: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description="Play one seat through mineworld-agent mcp (PROTOCOL.md §5.2)."
    )
    parser.add_argument("--server", required=True)
    parser.add_argument("--seat", required=True)
    parser.add_argument("--state-dir", type=Path, required=True)
    parser.add_argument("--log", type=Path, required=True)
    options = parser.parse_args(arguments)
    options.state_dir.mkdir(parents=True, exist_ok=True)
    try:
        result = asyncio.run(play(options.server, options.seat, options.state_dir, options.log))
    except Exception as error:  # the check records any failure as evidence, never a crash
        result = {"accepted": False, "error": f"{type(error).__name__}: {error}"[:400]}
    print(json.dumps(result))
    return 0 if result.get("accepted") else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
