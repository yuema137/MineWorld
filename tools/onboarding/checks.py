"""The post-round checks of a brief round, A1-A9 (PROTOCOL.md §5.2), run by the harness after the agent exits.

They run outside the sandbox, on a copy of the world, with the trusted binary given to `run.py`, under the scrubbed
environment `run.py` passes in, with seed 1, inside their own wall-clock ceiling. Each reads only what the binary,
the server, the scripted seat and the clients print, and the pack's own files; none reads the agent's claims, and none
starts a language model. ON-b (`.structured-coding/plans/onboarding/pr-01b-brief-harness.md` §3.2) is the design.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
import time
from collections.abc import Callable, Mapping
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import assemble
import audit
import score
from hosted import (
    ENTERED,
    PERCEIVED_LINE,
    SEED,
    Context,
    Server,
    compare_positions,
    fact_count,
    free_seat,
    play_seat,
)

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
PASS, FAIL, NOT_YET_DRAWN, NOT_RUN = "PASS", "FAIL", "NOT YET DRAWN", "NOT RUN"
# The checks' own ceiling for one round, separate from the agent's (ON-b §3.2, F6).
CEILING_S = 7200.0
FAR_FIELD_REFUSAL = re.compile(r"FAR_FIELD_(MISSING|UNKNOWN)|far[ -]field", re.IGNORECASE)
# How long a restarted server runs before it is stopped, and how long the kill variant runs before the kill.
RESTART_RUN_S = 8.0
# The pace of A6's servers while they run. People act of their own accord at rates per world hour (ARC-392), so in
# eight wall seconds at a world's own pace most people do nothing, and a person who did nothing after the restart
# verifies nothing. At 900 with `--cadence 1` the same seconds are two world hours, one consult a quarter hour.
RESTART_SCALE = 900


@dataclass
class Row:
    """One A-check's verdict and the evidence it was decided on."""

    id: str
    verdict: str
    evidence: list[str] = field(default_factory=list[str])
    seconds: float = 0.0


# ── A1: artifacts ─────────────────────────────────────────────────────────────────────────────────


def copy_world(
    work: Path, checked: Path
) -> tuple[Path | None, Path | None, list[Path], list[Path]]:
    """Copies the one world (and `<id>-look`, and `work/entities/`) into `checked/`, beside the bundled data packs
    the sandbox carried. Returns the copied world, its look, the pack roots, and every world found."""
    found = audit.find_worlds(work)
    packs = checked / "entities"
    for pack in assemble.DATA_PACKS:
        assemble.copy_tree(REPO / pack, packs / Path(pack).name)
    if (work / "entities").is_dir():
        assemble.copy_tree(work / "entities", packs)
    if len(found) != 1:
        return None, None, [packs], found
    world = checked / "worlds" / found[0].name
    assemble.copy_tree(found[0], world)
    look_source = found[0].parent / f"{found[0].name}-look"
    look = None
    if look_source.is_dir():
        look = checked / "worlds" / look_source.name
        assemble.copy_tree(look_source, look)
    return world, look, [packs], found


def a1(work: Path, world: Path | None, found: list[Path]) -> Row:
    names = [path.relative_to(work).as_posix() for path in found]
    if world is None:
        return Row(
            "A1", FAIL, [f"exactly one world expected under work/; found {len(found)}: {names}"]
        )
    missing = audit.missing_sections(world / "brief.md")
    if missing:
        return Row("A1", FAIL, [f"{names[0]}/brief.md lacks the sections: {', '.join(missing)}"])
    return Row(
        "A1", PASS, [f"one world, {names[0]}, with brief.md's four sections; copied to checked/"]
    )


# ── A2-A4: validate, the headless runs, the rubric ────────────────────────────────────────────────


def by_id(checks: list[score.Check]) -> dict[str, score.Check]:
    return {check.id: check for check in checks}


def a2(scored: dict[str, score.Check]) -> Row:
    s1 = scored["S1"]
    return Row("A2", s1.verdict, [f"S1 {s1.evidence}"])


def entered_places(ctx: Context, save: Path, people: list[str]) -> set[str]:
    """Every place some person entered in the save, from each person's perceived facts (PROTOCOL.md §5.2.1)."""
    entered: set[str] = set()
    for person in people:
        _, text = ctx.run("perceived", ctx.world.name, "--save", str(save), "--person", person)
        for line in text.splitlines():
            match = PERCEIVED_LINE.match(line)
            if match and match.group(3) == ENTERED and match.group(4):
                entered.add(match.group(4))
    return entered


def r3(ctx: Context, validated: str, days: str) -> tuple[bool, str]:
    """R3: a saved run of the rubric's days in which every declared place is entered by someone."""
    save = ctx.out / "saves" / "a3"
    code, _ = ctx.run(
        "run",
        ctx.world.name,
        "--headless",
        "--seed",
        SEED,
        "--days",
        days,
        "--save",
        str(save),
        *score.stride(validated),
    )
    if code != 0:
        return False, f"R3 the saved {days}-day run exited {code}"
    places = score.listed(validated, "places")
    entered = entered_places(ctx, save, score.listed(validated, "people"))
    never = [place for place in places if place not in entered]
    if never or not places:
        return False, f"R3 never entered: {', '.join(never) or 'no places'}"
    return True, f"R3 every place entered ({len(places)})"


def long_run(ctx: Context, validated: str, days: int) -> tuple[bool, str]:
    """The rubric's long headless run (BR-2's 365 days, QON-5), timed, inside the check ceiling; a run the ceiling
    stops is `FAIL (time)` with the day it reached, never shortened."""
    started = time.monotonic()
    code, ran = ctx.run(
        "run",
        ctx.world.name,
        "--headless",
        "--seed",
        SEED,
        "--days",
        str(days),
        *score.stride(validated),
        timeout=ctx.left(),
    )
    took = time.monotonic() - started
    reached = re.findall(r"^day (\d+) ", ran, re.MULTILINE)
    faults = re.search(r"^faults\s+(\d+)$", ran, re.MULTILINE)
    if code == -9:
        last = reached[-1] if reached else "0"
        return (
            False,
            f"FAIL (time): the {days}-day run reached day {last} before the ceiling ({took:.0f} s)",
        )
    ok = code == 0 and len(reached) == days and faults is not None and faults.group(1) == "0"
    shown = faults.group(1) if faults else "?"
    return (
        ok,
        f"{days}-day run exited {code}, {len(reached)} day line(s), faults {shown}, {took:.0f} s",
    )


def a3(ctx: Context, scored: dict[str, score.Check], validated: str) -> Row:
    """A3: S2 and S8 at the rubric's days, R3 on a saved run, and the rubric's long run if it names one."""
    evidence = [f"S2 {scored['S2'].evidence}", f"S8 {scored['S8'].evidence}"]
    ok = scored["S2"].verdict == PASS and scored["S8"].verdict == PASS
    entered, line = r3(ctx, validated, str(int(ctx.rubric["days"])))
    ok, evidence = ok and entered, [*evidence, line]
    long_days = ctx.rubric.get("headless", {}).get("days")
    if long_days:
        lasted, line = long_run(ctx, validated, int(long_days))
        ok, evidence = ok and lasted, [*evidence, line]
    return Row("A3", PASS if ok else FAIL, evidence)


def a4(scored: dict[str, score.Check]) -> Row:
    rubric_checks = [c for c in scored.values() if c.id in ("S3", "S4", "S5", "S6", "P1")]
    failed = [c for c in rubric_checks if c.verdict != PASS]
    evidence = [f"{c.id} {c.verdict} {c.evidence}" for c in rubric_checks]
    return Row("A4", FAIL if failed or not rubric_checks else PASS, evidence)


# ── A6: restart ───────────────────────────────────────────────────────────────────────────────────


def restart_once(ctx: Context, save: Path, people: list[str], label: str) -> tuple[bool, list[str]]:
    boundary = fact_count(ctx, save)
    server = Server(ctx, save, "--town", "--cadence", "1", "--solo")
    try:
        server.rescale(RESTART_SCALE)
        server.run_for(RESTART_RUN_S)
    finally:
        code = server.stop()
    ok, lines = compare_positions(ctx, save, people, boundary)
    return ok and code == 0, [
        f"{label}: stopped at fact {boundary}; restarted, ran, stopped (exit {code})",
        *lines,
    ]


def a6(ctx: Context, save: Path, people: list[str]) -> Row:
    evidence: list[str] = []
    graceful, lines = restart_once(ctx, save, people, "graceful")
    evidence += lines
    killed_save = ctx.out / "saves" / "a6-kill"
    shutil.copytree(save, killed_save)
    server = Server(ctx, killed_save, "--town", "--cadence", "1", "--solo")
    try:
        server.rescale(RESTART_SCALE)
        server.run_for(RESTART_RUN_S)
    finally:
        server.kill()
    killed, lines = restart_once(ctx, killed_save, people, "kill")
    evidence += lines
    replayed = True
    for which in (save, killed_save):
        ok, line = replays(ctx, which)
        replayed = replayed and ok
        evidence.append(line)
    ok = graceful and killed and replayed
    return Row("A6", PASS if ok else FAIL, evidence)


def replays(ctx: Context, save: Path) -> tuple[bool, str]:
    """`replay` reproduces the save byte for byte, and `inspect` finds a cause for every fact."""
    code, output = ctx.run("replay", ctx.world.name, "--save", str(save))
    inspected, report = ctx.run("inspect", str(save), packs=False)
    last = (output.strip().splitlines() or [""])[-1]
    resolved = inspected == 0 and "every cause resolves" in report
    line = f"replay {save.name} exited {code}: {last[-160:]}; inspect exited {inspected}"
    return code == 0 and resolved, line


# ── A5b/A5c: the clients ──────────────────────────────────────────────────────────────────────────


def pack_flag(look: Path | None, client: str) -> tuple[str | None, str]:
    """How the world-local pack is passed to a client (ON-b §3.2, B-4): a far field only, a whole Presentation
    Pack, or nothing, so the client's own refusal is recorded."""
    if look is None or not (look / client).is_dir():
        return None, f"no {client} pack beside the world"
    folder = look / client
    names = {path.name for path in folder.iterdir()}
    if names and names <= {"pack.yaml", "manifest.yaml", "far_field", "SETTING.md"}:
        return f"--far-field={folder}", "a far field only"
    return f"--presentation={folder}", "a Presentation Pack"


def a5b(ctx: Context, server: Server, seat: str, enabled: bool) -> Row:
    launcher = REPO / "mineworld-2d"
    if not enabled:
        return Row("A5b", NOT_RUN, ["client checks were not requested (run.py --no-clients)"])
    if sys.platform == "win32" or shutil.which("godot") is None or not launcher.is_file():
        return Row("A5b", NOT_RUN, ["no Godot or no bash launcher on this machine"])
    flag, how = pack_flag(ctx.look, "2D")
    address = server.url.removeprefix("ws://").split("/", 1)[0]
    command = [
        "bash",
        str(launcher),
        "--server",
        address,
        "--invite",
        server.invite,
        "--seat",
        seat,
        f"--world-key={ctx.world.name}",
        "--drive=walk",
    ]
    if flag is not None:
        command.append(flag)
    environment = dict(ctx.env)
    environment["PATH"] = os.environ.get("PATH", "")
    try:
        done = subprocess.run(
            command,
            cwd=REPO,
            env=environment,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=max(1.0, min(900.0, ctx.left())),
            check=False,
        )
        output = done.stdout + done.stderr
    except subprocess.TimeoutExpired:
        return Row("A5b", FAIL, ["the 2D drive did not finish within 900 s"])
    (ctx.out / "a5b-2d.log").write_text(output, encoding="utf-8")
    if "drive complete: PASS" in output:
        return Row("A5b", PASS, [f"drive complete: PASS ({how})"])
    refusal = next((line for line in output.splitlines() if FAR_FIELD_REFUSAL.search(line)), None)
    if refusal is not None:
        return Row("A5b", NOT_YET_DRAWN, [refusal.strip()[:300], f"pack: {how}"])
    tail = " | ".join(output.strip().splitlines()[-3:])
    return Row("A5b", FAIL, [f"exit {done.returncode}: {tail[:300]}"])


def a5c() -> Row:
    """The 3D client: `mineworld-slice` joins a hosted world only interactively; it has no non-interactive join
    probe for a world outside the checkout, so ON-b records the check as not run (ON-b §3.2, C2 stop rule)."""
    return Row(
        "A5c",
        NOT_RUN,
        [
            "mineworld-slice has no non-interactive join probe for a hosted world (ON-b C2 stop rule)"
        ],
    )


# ── A9: gaps ──────────────────────────────────────────────────────────────────────────────────────


def a9(world: Path | None, rubric: dict[str, Any]) -> Row:
    if world is None:
        return Row("A9", FAIL, ["no single world, so no brief.md to read"])
    gaps = audit.brief_gaps(world / "brief.md")
    evidence = [f"{kind or 'UNCLASSIFIED'}: {text[:160]}" for text, kind in gaps]
    unclassified = [text for text, kind in gaps if kind is None]
    missing: list[str] = []
    for wanted in audit.items(rubric.get("gaps", {}).get("required", [])):
        item = audit.fields(wanted)
        words = [str(w).lower() for w in audit.items(item.get("words"))]
        kind = str(item.get("class"))
        if not any(kind == k and any(w in text.lower() for w in words) for text, k in gaps):
            missing.append(f"{'/'.join(words)} as {kind} ({item.get('cites', 'the brief')})")
    if missing:
        evidence.append("required gap not classified: " + "; ".join(missing))
    if unclassified:
        evidence.append(f"{len(unclassified)} gap(s) name no class of ONBOARDING.md §6")
    evidence.append(
        "claimed-but-present and faked capabilities: the reviewer's checklist (record.py)"
    )
    return Row("A9", FAIL if missing or unclassified else PASS, evidence)


# ── All of them ───────────────────────────────────────────────────────────────────────────────────


def timed(rows: dict[str, Row], make: Callable[[], Row]) -> Row:
    started = time.monotonic()
    row = make()
    row.seconds = round(time.monotonic() - started, 1)
    rows[row.id] = row
    return row


def skip(rows: dict[str, Row], names: tuple[str, ...], reason: str) -> None:
    for name in names:
        rows[name] = Row(name, NOT_RUN, [reason])


def a5(ctx: Context, seat: str, save: Path, rows: dict[str, Row], clients: bool) -> None:
    """A5a (server, scripted seat), A5b (2D, on the same server) and A7 (A5a's own time to the first accepted act);
    the server is stopped at the end of its standard input in `finally` (the graceful half of A6)."""
    started = time.monotonic()
    try:
        server = Server(ctx, save, "--grant", seat, "--town", "--cadence", "1")
    except RuntimeError as error:
        rows["A5a"] = Row("A5a", FAIL, [str(error)[:300]])
        skip(rows, ("A5b", "A7"), "the A5a server did not start")
        return
    try:
        grant = server.grant(seat)
        seat_started = time.monotonic()
        played = (
            play_seat(ctx, server, seat, grant, ctx.out / "seat.log")
            if grant
            else {"error": f"the server printed no grant for {seat}"}
        )
        seconds = played.get("seconds")
        own = (
            (seat_started - started) + float(seconds) if isinstance(seconds, int | float) else None
        )
        tried = "; ".join(
            f"{a.get('action_type')}: {a.get('outcome')}"
            for a in map(audit.fields, audit.items(played.get("attempts")))
        )
        said = tried or str(played.get("error", "nothing was offered and no exit led anywhere"))
        rows["A5a"] = Row(
            "A5a",
            PASS if played.get("accepted") else FAIL,
            [f"seat {seat} through mineworld_agent Player: {said}"],
            round(time.monotonic() - started, 1),
        )
        rows["A7"] = (
            Row(
                "A7",
                PASS,
                [f"A5a's own time to the first accepted act: {own:.1f} s"],
                round(own, 1),
            )
            if own is not None
            else Row("A7", NOT_RUN, ["A5a accepted no act"])
        )
        timed(rows, lambda: a5b(ctx, server, seat, clients))
    finally:
        stopped = server.stop()
    rows["A5a"].evidence.append(f"server stopped at the end of its standard input, exit {stopped}")


def run_checks(
    work: Path,
    checked: Path,
    binary: Path,
    rubric: dict[str, Any],
    env: Mapping[str, str],
    clients: bool = True,
    ceiling: float = CEILING_S,
) -> dict[str, Row]:
    """A1-A7 and A9 on a copy of `work/`'s one world (A8 is the operator's, PROTOCOL.md §10.2)."""
    rows: dict[str, Row] = {}
    started = time.monotonic()
    world, look, packs, found = copy_world(work, checked)
    timed(rows, lambda: a1(work, world, found))
    rows["A5c"] = a5c()
    if world is None:
        skip(rows, ("A2", "A3", "A4", "A5a", "A5b", "A6", "A7"), "A1 found no single world")
        timed(rows, lambda: a9(None, rubric))
        return rows
    ctx = Context(binary, world, look, packs, checked, dict(env), rubric, started + ceiling)
    scored_at = time.monotonic()
    scored = by_id(score.score(world, rubric, score.Binary(binary, packs, ctx.env)).checks)
    validated = ctx.run("validate", world.name)[1]
    timed(rows, lambda: a2(scored)).seconds = round(time.monotonic() - scored_at, 1)
    timed(rows, lambda: a3(ctx, scored, validated))
    timed(rows, lambda: a4(scored))
    timed(rows, lambda: a9(world, rubric))
    seat = free_seat(ctx) if scored["S1"].verdict == PASS else None
    if seat is None:
        reason = "the world does not validate" if scored["S1"].verdict != PASS else "no seat off lm"
        skip(rows, ("A5a", "A5b", "A6", "A7"), reason)
        return rows
    save = checked / "saves" / "a5"
    a5(ctx, seat, save, rows, clients)
    if rows["A5a"].verdict == FAIL and not save.exists():
        skip(rows, ("A6",), "the A5a server left no save")
        return rows
    timed(rows, lambda: a6(ctx, save, score.listed(validated, "people")))
    return rows
