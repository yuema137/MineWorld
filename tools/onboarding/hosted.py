"""What the post-round checks run and read (PROTOCOL.md §5.2): the trusted binary in a context with its scrubbed
environment and ceiling, a loopback server on a scratch save, the scripted seat, and a save read back through
public CLI output only (§5.2.1). `checks.py` turns what these return into verdicts.
"""

from __future__ import annotations

import json
import os
import queue
import re
import secrets
import signal
import subprocess
import sys
import threading
import time
import urllib.request
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import audit

HERE = Path(__file__).resolve().parent
SEAT = HERE / "seat.py"
SEED = "1"
# The fact that says a person arrived in a place (the presence System Pack's).
ENTERED = "person-entered-place"
# A step of a walk ending somewhere (the movement System Pack's): a walk through a passage arrives in the new place
# just before the person is recorded as entering it.
ARRIVED = "arrived"
# The facts whose place is where the person is (PROTOCOL.md §5.2.1). Another fact's place can be somewhere the person has
# left: `conversation-ended` names the place of the conversation, also for someone who walked away from it (#954).
WHEREABOUTS = (ENTERED, ARRIVED, "walk-started", "walk-ended")
# A perceived line, as `mineworld perceived` prints it: `ID AT TYPE [place=KEY] caused_by=…`.
PERCEIVED_LINE = re.compile(r"^(\d+) (-?\d+) (\S+)(?: place=(\S+))?")
LISTENING = re.compile(r"listening on (?P<http>http://\S+) \((?P<url>ws://[^)\s]+)\)")
GRANT = re.compile(r"^\[mineworld\] grant (?P<seats>\S+)(?: take-over)? (?P<token>\S+) — ")
STARTUP_S = 60.0


@dataclass
class Context:
    """What every check of one round reads."""

    binary: Path
    world: Path
    look: Path | None
    packs: list[Path]
    out: Path
    env: dict[str, str]
    rubric: dict[str, Any]
    deadline: float

    def left(self) -> float:
        return self.deadline - time.monotonic()

    def run(self, *arguments: str, packs: bool = True, timeout: float = 900.0) -> tuple[int, str]:
        """The trusted binary, with the world's parent as working directory, under the scrubbed environment and
        inside the ceiling. A timeout returns exit -9 and what was printed so far."""
        command = [str(self.binary), *arguments]
        if packs:
            for folder in self.packs:
                command += ["--packs", str(folder)]
        try:
            done = subprocess.run(
                command,
                cwd=self.world.parent,
                env=self.env,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=max(1.0, min(timeout, self.left())),
                check=False,
            )
        except subprocess.TimeoutExpired as expired:
            printed: object = expired.stdout
            if isinstance(printed, bytes):
                return -9, printed.decode("utf-8", "replace")
            return -9, str(printed or "")
        return done.returncode, done.stdout + done.stderr


# ── A5a: a server and a scripted seat ─────────────────────────────────────────────────────────────


class Server:
    """One `mineworld server` on loopback, on a scratch save, in its own process group; stopped in `finally`."""

    def __init__(self, ctx: Context, save: Path, *flags: str) -> None:
        self.invite = secrets.token_hex(16)
        self._admin = secrets.token_hex(16)
        environment = dict(ctx.env)
        environment["MINEWORLD_INVITE"] = self.invite
        environment["MINEWORLD_ADMIN_TOKEN"] = self._admin
        command = [
            str(ctx.binary),
            "server",
            str(ctx.world),
            "--listen",
            "127.0.0.1:0",
            "--save",
            str(save),
            "--stop-on-stdin-eof",
            *flags,
        ]
        for folder in ctx.packs:
            command += ["--packs", str(folder)]
        self.lines: list[str] = []
        self._queue: queue.Queue[str | None] = queue.Queue()
        self.process = subprocess.Popen(
            command,
            cwd=ctx.world.parent,
            env=environment,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            encoding="utf-8",
            errors="replace",
            start_new_session=sys.platform != "win32",
            creationflags=getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0),
        )
        threading.Thread(target=self._drain, daemon=True).start()
        self.url, self.http = self._listening()

    def _drain(self) -> None:
        assert self.process.stdout is not None
        for line in self.process.stdout:
            self.lines.append(line.rstrip("\n"))
            self._queue.put(line)
        self._queue.put(None)

    def _listening(self) -> tuple[str, str]:
        deadline = time.monotonic() + STARTUP_S
        while (left := deadline - time.monotonic()) > 0:
            try:
                line = self._queue.get(timeout=left)
            except queue.Empty:
                break
            if line is None:
                break
            if match := LISTENING.search(line):
                return match.group("url"), match.group("http")
        self.kill()
        raise RuntimeError("the server reported no address: " + " | ".join(self.lines[-5:]))

    def grant(self, seat: str) -> str | None:
        deadline = time.monotonic() + STARTUP_S
        while time.monotonic() < deadline:
            for line in list(self.lines):
                match = GRANT.match(line)
                if match and match.group("seats") == seat:
                    return match.group("token")
            if self.process.poll() is not None:
                return None
            time.sleep(0.05)
        return None

    def revision(self) -> int:
        try:
            with urllib.request.urlopen(f"{self.http}/status", timeout=10) as answer:
                body: object = json.loads(answer.read())
        except (OSError, ValueError):
            return -1
        value = audit.fields(body).get("revision")
        return int(value) if isinstance(value, int) else -1

    def rescale(self, scale: int) -> None:
        """Sets the world's pace (`POST /admin/clock`; above 24 the server must be `--solo`). A live rescale, not
        `--time-scale`: a world whose models allow only a shorter consult period would refuse to start at it."""
        request = urllib.request.Request(
            f"{self.http}/admin/clock",
            data=json.dumps({"time_scale": scale}).encode(),
            headers={
                "Authorization": f"Bearer {self._admin}",
                "Content-Type": "application/json",
            },
        )
        with urllib.request.urlopen(request, timeout=10):
            pass

    def run_for(self, seconds: float) -> None:
        """Lets the world live for `seconds`, and at least until its revision has moved."""
        start = self.revision()
        deadline = time.monotonic() + max(seconds, 1.0) * 4
        until = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if time.monotonic() >= until and self.revision() > start:
                return
            time.sleep(0.25)

    def stop(self) -> int:
        """The graceful stop: the end of standard input (`--stop-on-stdin-eof`)."""
        if self.process.stdin is not None:
            self.process.stdin.close()
        try:
            return self.process.wait(timeout=60)
        except subprocess.TimeoutExpired:
            self.kill()
            return -9

    def kill(self) -> None:
        """SIGKILL to the process group (TerminateProcess on Windows): the crash of the kill variant."""
        if self.process.poll() is not None:
            return
        if sys.platform == "win32":
            self.process.kill()
        else:
            try:
                os.killpg(self.process.pid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                self.process.kill()
        self.process.wait()


def free_seat(ctx: Context) -> str | None:
    """The world's first seat no `lm` model holds (ON-b §3.2 A5a)."""
    code, output = ctx.run("decisions", ctx.world.name, "--json")
    if code != 0:
        return None
    try:
        seats = audit.items(audit.fields(json.loads(output)).get("seats"))
    except json.JSONDecodeError:
        return None
    for value in seats:
        seat = audit.fields(value)
        if audit.fields(seat.get("model")).get("id") != "lm" and seat.get("seat"):
            return str(seat["seat"])
    return None


def play_seat(ctx: Context, server: Server, seat: str, grant: str, log: Path) -> dict[str, Any]:
    """Runs `seat.py`, which plays through `mineworld_agent`'s `Player` (never the MCP SDK, ARC-96); its JSON answer, or an error."""
    environment = dict(ctx.env)
    environment["MINEWORLD_GRANT"] = grant
    command = [
        sys.executable,
        str(SEAT),
        "--server",
        server.url,
        "--seat",
        seat,
        "--state-dir",
        str(ctx.out / "seat-state"),
        "--log",
        str(log),
    ]
    try:
        done = subprocess.run(
            command,
            env=environment,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=max(1.0, min(300.0, ctx.left())),
            check=False,
        )
    except subprocess.TimeoutExpired:
        return {"error": "the seat did not finish within its time"}
    for line in reversed(done.stdout.splitlines()):
        try:
            return audit.fields(json.loads(line))
        except json.JSONDecodeError:
            continue
    return {"error": f"the seat printed no answer (exit {done.returncode}): {done.stderr[-400:]}"}


# ── A6: restart ───────────────────────────────────────────────────────────────────────────────────


@dataclass(frozen=True)
class Fact:
    id: int
    type: str
    place: str | None
    subjects: tuple[int, ...]
    came_from: int | None
    place_entity: int | None


def facts_of(ctx: Context, save: Path, person: str) -> list[Fact]:
    """The facts `person` perceived, from `perceived`'s two public forms joined by fact id: the readable one names
    the place by key, the JSON one names the subjects and an arrival's origin by entity."""
    _, text = ctx.run("perceived", ctx.world.name, "--save", str(save), "--person", person)
    _, raw = ctx.run("perceived", ctx.world.name, "--save", str(save), "--person", person, "--json")
    keys: dict[int, tuple[str, str | None]] = {}
    for line in text.splitlines():
        match = PERCEIVED_LINE.match(line)
        if match:
            keys[int(match.group(1))] = (match.group(3), match.group(4))
    found: list[Fact] = []
    for line in raw.splitlines():
        try:
            event = audit.fields(json.loads(line))
        except json.JSONDecodeError:
            continue
        number = int(str(event.get("id", "0")))
        kind, place = keys.get(number, (str(event.get("event_type")), None))
        inner = audit.fields(audit.fields(event.get("payload")).get("payload"))
        origin = audit.fields(inner.get("from")).get("entity")
        where = audit.fields(event.get("place")).get("entity")
        found.append(
            Fact(
                id=number,
                type=kind,
                place=place,
                subjects=tuple(int(str(s)) for s in audit.items(event.get("subjects"))),
                came_from=None if origin is None else int(str(origin)),
                place_entity=None if where is None else int(str(where)),
            )
        )
    return sorted(found, key=lambda fact: fact.id)


def entity_of(ctx: Context, save: Path, person: str) -> int | None:
    """The person's entity id, from `biography`'s header line `KEY … (entity N)`."""
    _, text = ctx.run("biography", ctx.world.name, "--save", str(save), "--person", person)
    match = re.search(r"\(entity (\d+)\)", text)
    return int(match.group(1)) if match else None


def fact_count(ctx: Context, save: Path) -> int:
    """How many facts the save holds (`inspect`'s `facts` line); fact ids run 1 … that count."""
    _, text = ctx.run("inspect", str(save), "--last", "0", packs=False)
    match = re.search(r"^facts\s+(\d+)$", text, re.MULTILINE)
    return int(match.group(1)) if match else -1


def resumed_elsewhere(
    was: str | None, after: list[Fact], names: dict[int, str | None]
) -> str | None:
    """Why a person's first WHEREABOUTS facts after a restart do not start where they were (`was`), or None when they do.

    They start where they were when the first one is in that place, or when the person was mid-walk through a
    passage: only `ARRIVED` facts in the new place come before the `ENTERED` fact whose origin is that place. A
    walk-start elsewhere first means the restart moved them."""
    first = after[0]
    if first.place == was:
        return None
    for index, fact in enumerate(after):
        if fact.type == ENTERED:
            origin = names.get(fact.came_from) if fact.came_from is not None else None
            moving = all(f.type == ARRIVED and f.place == fact.place for f in after[:index])
            if origin == was and moving:
                return None
            break
    return f"at {was} when stopped, first seen after restart at {first.place} ({first.type}, fact {first.id})"


def compare_positions(
    ctx: Context, save: Path, people: list[str], boundary: int
) -> tuple[bool, list[str]]:
    """Positions at fact `boundary` (each person's newest WHEREABOUTS fact up to it), against what the restarted world
    did first with each person: their first such fact after the boundary must start where they were. A person who
    has none after the boundary is not verified."""
    verified, unverified = 0, 0
    wrong: list[str] = []
    for person in people:
        me = entity_of(ctx, save, person)
        perceived = facts_of(ctx, save, person)
        facts = [f for f in perceived if me in f.subjects and f.type in WHEREABOUTS]
        names = {f.place_entity: f.place for f in perceived if f.place_entity is not None}
        before = [f for f in facts if f.id <= boundary]
        after = [f for f in facts if f.id > boundary]
        if not before or not after:
            unverified += 1
            continue
        was = before[-1].place
        problem = resumed_elsewhere(was, after, names)
        if problem is None:
            verified += 1
        else:
            wrong.append(f"{person}: {problem}")
    lines = [
        f"{verified} person(s) resumed where they were, {unverified} did not move after the restart"
    ]
    return not wrong and verified > 0, lines + wrong
