"""A supervised cognition process against the real server, stopped by the end of its standard input while its one model
request is in flight (design `pr-playable-dialogue-memory.md` §§4.10-4.12, C3; `docs/cognition-supervised.md`).

The process is started exactly as the launcher starts it (`python -I -m mineworld_cognition --supervised …`, the invite
in `MINEWORLD_INVITE`, standard input and output pipes held by the test). Its model is a loopback HTTP stub that lists
one model and holds every chat request until the test ends: the "model thinking" a player waits on. Owned here, from
artefacts: `ready` is sent only once Alice's seat is held and its home opened; while her one request is held, the town's
other residents keep acting (their requests in the save's journal); closing standard input stops the process inside the
bound, with `stopped`/`stopping` as its last status line, Alice's seat left (a fresh join is `hosted`), exactly one
request sent and charged once, nothing submitted for her afterwards; the planted invite is in no status line, log or
store file. The launcher's half (argv, environment, kill after the bound, launcher death) is
`tools/launch/tests/launcher/cognition.rs`.
"""

from __future__ import annotations

import asyncio
import json
import os
import sqlite3
import subprocess
import sys
import threading
import time
from collections.abc import Iterator
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import cast

import pytest
from mineworld_sdk.resuming import ResumingSeat
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import EntityKey
from realserver import DECISIONS, INVITE, REPOSITORY, Server, binary
from support import run
from test_controller_server import (
    TALK,
    _alice_id,  # pyright: ignore[reportPrivateUsage]
    _connector,  # pyright: ignore[reportPrivateUsage]
    _say,  # pyright: ignore[reportPrivateUsage]
    _speak_until,  # pyright: ignore[reportPrivateUsage]
    _talk_available,  # pyright: ignore[reportPrivateUsage]
    _visitor,  # pyright: ignore[reportPrivateUsage]
    _wait_for,  # pyright: ignore[reportPrivateUsage]
    _walk_into_reach,  # pyright: ignore[reportPrivateUsage]
)

pytestmark = pytest.mark.real_binary

MODEL = "stub-model"
STOP_BOUND_S = 15.0
"""`shutdown.FORCE_AFTER_S`: the process is gone by then, however its stop goes."""
HELD_S = 12.0
"""How long the other residents are given to act, inside the consult's 20 s deadline: her request is held throughout."""
CONFIG = """\
nickname = "cognition"

[recording]
mode = "live"

[tiers]
social    = "local"
summarize = "none"

[backends.local]
base_url          = "{base_url}"
model             = "{model}"
structured_output = "none"

[controller]
consult_deadline_s = 20
"""


def _preempted_consults(store: Path) -> int:
    """`preempted_consults` from Alice's counters line in her decision log: consults abandoned for a person's newer
    words. Here, the greeting consult the visitor's arrival raises, when it reached the model before the visitor
    spoke (seen in CI as 2 requests, 2026-12-01; earlier as 2 charged against 1 before §11.17 (3))."""
    total = 0
    for log in store.rglob("alice.decisions.jsonl"):
        for line in log.read_text(encoding="utf-8").splitlines():
            entry = json.loads(line)
            if entry.get("kind") == "counters":
                total += int(entry.get("preempted_consults", 0))
    return total


class _HeldModel:
    """A loopback OpenAI-compatible stub: `GET /models` lists one model; every chat request is counted and held."""

    def __init__(self) -> None:
        self.asked = 0
        self.heard: list[str] = []
        """What each request's last message reported as just happened, in arrival order."""
        self.release = threading.Event()
        owner = self

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                self._send({"object": "list", "data": [{"id": MODEL, "object": "model"}]})

            def do_POST(self) -> None:
                body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", "0"))))
                text = str(body["messages"][-1]["content"])
                owner.heard.append(text.split("WHAT JUST HAPPENED", 1)[-1].strip())
                owner.asked += 1
                owner.release.wait(120)
                self._send({"choices": []})

            def _send(self, payload: object) -> None:
                body = json.dumps(payload).encode()
                try:
                    self.send_response(200)
                    self.send_header("Content-Type", "application/json")
                    self.send_header("Content-Length", str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)
                except OSError:
                    pass

            def log_message(self, format: str, *args: object) -> None:
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    @property
    def base_url(self) -> str:
        return f"http://127.0.0.1:{self.server.server_address[1]}/v1"

    def close(self) -> None:
        self.release.set()
        self.server.shutdown()
        self.server.server_close()


def _stopped_account(process: subprocess.Popen[str]) -> str:
    """Stops `process` as its supervisor does (standard input closed) and returns what it wrote to standard error:
    the stop line and each seat's counters. A process that does not stop within the bound is killed. Reading
    standard error to its end assumes no child of the process inherited the pipe (none does: the backend is HTTP)."""
    if process.stdin is not None and not process.stdin.closed:
        process.stdin.close()
    try:
        process.wait(timeout=STOP_BOUND_S + 5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()
    return process.stderr.read() if process.stderr is not None else ""


def _statuses(process: subprocess.Popen[str]) -> Iterator[dict[str, object]]:
    assert process.stdout is not None
    for line in process.stdout:
        yield json.loads(line)


def _requests_by(save: Path) -> list[tuple[int, str]]:
    """(journal sequence, actor) of every request in the save, read the way `mineworld inspect` reads it."""
    with sqlite3.connect(f"file:{save / 'world.sqlite'}?mode=ro", uri=True) as connection:
        rows = connection.execute("SELECT rowid, entry FROM journal ORDER BY rowid").fetchall()
    found: list[tuple[int, str]] = []
    for rowid, entry in cast(list[tuple[int, bytes]], rows):
        loaded = cast(dict[str, dict[str, dict[str, dict[str, object]]]], json.loads(entry))
        actor = loaded.get("input", {}).get("dispatch", {}).get("intent", {}).get("actor")
        if actor is not None:
            found.append((rowid, str(actor)))
    return found


def test_closing_stdin_stops_a_supervised_process_mid_request_and_the_town_keeps_acting(
    tmp_path: Path,
) -> None:
    model = _HeldModel()
    server = Server(tmp_path / "save")
    store = tmp_path / "cognition" / "social-cafe"
    assignment = store / "run" / "assignment.json"
    assignment.parent.mkdir(parents=True)
    with assignment.open("w", encoding="utf-8") as out:
        subprocess.run(
            [
                str(binary()),
                "decisions",
                str(REPOSITORY / "worlds" / "social-cafe"),
                "--decisions",
                str(DECISIONS),
                "--json",
            ],
            stdout=out,
            check=True,
            timeout=60,
        )
    config = tmp_path / "cognition.toml"
    config.write_text(CONFIG.format(base_url=model.base_url, model=MODEL), encoding="utf-8")
    environment = {**os.environ, "MINEWORLD_INVITE": INVITE}
    process = subprocess.Popen(
        [
            sys.executable,
            "-I",
            "-m",
            "mineworld_cognition",
            "--config",
            str(config),
            "--supervised",
            f"--server-url={server.url}",
            "--store-dir",
            str(store),
            "--assignment",
            str(assignment),
        ],
        env=environment,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    lines = _statuses(process)
    try:
        assert next(lines) == {"status": 1, "state": "starting", "seat": None, "reason": None}
        assert next(lines) == {"status": 1, "state": "starting", "seat": "alice", "reason": None}
        assert next(lines) == {"status": 1, "state": "ready", "seat": "alice", "reason": None}
        instance = (store / "instance").read_text(encoding="utf-8").strip()
        assert (store / instance / "memory.sqlite").is_file(), "ready means the home is open"

        def acted_since(count: int, outside: set[str]) -> set[str]:
            """Who made a request after the save's first `count`, but those in `outside`."""
            return {actor for _, actor in _requests_by(server.save)[count:]} - outside

        async def ask_and_wait() -> tuple[set[str], int]:
            visitor = await _visitor(server.url)
            async with visitor:
                await _walk_into_reach(visitor)
                alice = _alice_id((await visitor.changed()).observation)
                await _talk_available(visitor, alice)
                await _say(visitor, alice, "Good morning, is the oven on?")
                await _wait_for(
                    lambda: any("is the oven on?" in heard for heard in model.heard),
                    "Alice's request on the visitor's words reached the model",
                )
                held_at = len(_requests_by(server.save))
                # The model is still thinking: the town is not. The visitor speaks to somebody else, who answers.
                frame = (await visitor.changed()).observation
                other = next(
                    a.target
                    for a in frame.affordances
                    if a.action_type == TALK and a.target not in (None, alice)
                )
                assert other is not None
                outside = {str(alice), str(frame.observer)}
                await _speak_until(
                    visitor, other, lambda: bool(acted_since(held_at, outside)), HELD_S
                )
                return acted_since(held_at, outside), model.asked

        try:
            others, asked = run(ask_and_wait(), timeout_s=120)
        except (
            Exception,
            pytest.fail.Exception,
        ) as failed:  # never a KeyboardInterrupt or SystemExit
            # Issue #703: the words did not reach the model once in CI, and the killed process took its own
            # account with it. Stop it the supervised way first (stdin closed), so its counters line —
            # superseded, stale, preempted, dropped triggers and fallbacks — says where the request went.
            raise AssertionError(
                f"{failed}; the model heard {model.heard} ({model.asked} requests); "
                f"the process said: {_stopped_account(process)}"
            ) from failed
        assert others, "a resident other than Alice acted while her request was held"

        stopping = time.monotonic()
        assert process.stdin is not None
        process.stdin.close()
        rest = list(lines)
        code = process.wait(timeout=STOP_BOUND_S + 5)
        took = time.monotonic() - stopping
        assert rest == [{"status": 1, "state": "stopped", "seat": "alice", "reason": "stopping"}], (
            rest
        )
        assert code == 0 and took <= STOP_BOUND_S, (code, took)
        assert model.asked == asked, "nothing was sent after the stop"

        async def join_after() -> str:
            fresh = await ResumingSeat.open(
                _connector(server.url),
                seat=EntityKey("alice"),
                invite=Invite(INVITE),
                nickname="after-stop",
                cursor=None,
                take_over=False,
                sleep=asyncio.sleep,
                clock=time.monotonic,
            )
            took_over = fresh.welcome.took_over
            await fresh.leave()
            return took_over

        assert run(join_after(), timeout_s=60) == "hosted", "the stopped process left Alice's seat"
        with sqlite3.connect(store / "budget.sqlite") as ledger:
            charged = ledger.execute(
                "SELECT COALESCE(SUM(calls), 0) FROM budget_ledger"
            ).fetchone()[0]
        # The visitor's walk into reach is a real arrival, and its greeting consult races the visitor's words:
        # the words preempt it either before its request is sent (one request; seen locally) or after (two; seen
        # in CI). So the requests are the visitor's plus at most one per preempted consult, the visitor's is the
        # one held at the stop, and each request sent is charged once, the last cancelled in flight by the stop
        # (ARC-57 note of 2026-11-27; §11.17 (3): only requests sent are charged).
        preempted = _preempted_consults(store)
        assert 1 <= asked <= 1 + preempted, (
            "the visitor's request, and one at most per preempted consult",
            asked,
            preempted,
            model.heard,
        )
        assert "is the oven on?" in model.heard[-1], (
            "the request held at the stop is the visitor's",
            model.heard,
        )
        assert charged == asked, ("each request sent is charged once", charged, asked)

        stderr = process.stderr.read() if process.stderr is not None else ""
        assert INVITE not in stderr
        for path in store.rglob("*"):
            if path.is_file():
                assert INVITE.encode() not in path.read_bytes(), path
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        model.close()
        server.stop()
