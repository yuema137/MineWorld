#!/usr/bin/env python3
"""One shard of the 3D seat gate in CI (S34-f X-34f-2, AC-34f-4): `--sit-points` items 1-5, item 4 over the played
clips (`--slice-seat-clips=groups`), at a fixed frame rate, on one world or one seeded variant of Market Town; or the
frame-rate invariance check. ci.yml's `seat3d` jobs run it; the required `test` gate judges them.

    python3 scripts/ci_seat3d.py run --shard social-cafe|market-town|lakeside|variant-1|variant-2 --fps 60|240
    python3 scripts/ci_seat3d.py fps-invariance
    python3 scripts/ci_seat3d.py --self-test

The binary is built first (`cargo build -p mineworld-cli`, ci.yml), and Godot with the clients imported
(`./.github/actions/godot`). A variant shard writes the seeded copy (`tools/presentation/sit_point_variant.py`), hosts
it with the built server on a free port, runs the gate against it, and stops only the server it started; a shard
hosts one server at a time (shards run in their own jobs).

A gate that measured no cast body proves nothing: the cast's bodies are Git LFS, and a checkout without them seats
only the town figure (#720). Since #608's R6 the probe prints `FAIL: <name> has no body: …` for each and one
`bodies N requested, M not built` line; a shard passes only with exactly one such line, N > 0, M = 0, no `FAIL` line,
no filtered run and the one passing verdict (as ci_godot.py's `seat_bodies_failures`), and says why in the summary.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable, Sequence
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORLDS = ("social-cafe", "market-town", "lakeside")
VARIANT_WORLD = "market-town"
VARIANT_SEEDS = (1, 2)
SHARDS = (*WORLDS, *(f"variant-{seed}" for seed in VARIANT_SEEDS))
RATES = (60, 240)
LIMIT_S = 4500
"""The slice's own limit, under the job's 90 minutes: Lakeside at 240 frames/s took 1928 s on a local M5 (#608 §15
session 14); a hosted runner is slower, and the first dispatch's times reset this (ARC-154)."""
PACK = "presentation/mineworld-default/3D"
SERVER_WAIT_S = 30.0
BODIES = re.compile(r"^bodies\s+(\d+) requested, (\d+) not built\b")
VERDICT = re.compile(r"all seat checks pass|\d+ SEAT CHECKS FAILED")
INVITE = re.compile(r"^\[mineworld\] invite (\S+) .* join with: (\S+)")


def slice_command(world: str, fps: int, extra: Sequence[str] = ()) -> list[str]:
    """The gate on one world through the launcher, headless, at a fixed frame rate."""
    return [sys.executable, "scripts/ci_godot.py", "slice", "--limit", str(LIMIT_S), f"--world={world}",
            "--sit-points", "--slice-seat-clips=groups", f"--fixed-fps={fps}", *extra]


def variant_commands(seed: int, out: Path) -> tuple[list[str], list[str]]:
    """The seeded copy's generator, and the server that hosts its world on a free port."""
    generate = [sys.executable, "-I", "tools/presentation/sit_point_variant.py", VARIANT_WORLD, str(seed), str(out)]
    world = out / "worlds" / VARIANT_WORLD
    server = [str(ROOT / "target" / "debug" / "mineworld"), "server", str(world), "--listen", "127.0.0.1:0"]
    if (world / "people" / "alice.yaml").is_file():
        server += ["--agent", "alice"]
    return generate, server


def judge(output: str, status: int) -> tuple[bool, list[str]]:
    """The shard's verdict and its summary lines, as ci_godot.py's `seat_bodies_failures` judges `--sit-points`
    (#608 R6): exactly one `bodies N requested, M not built` line with N > 0 and M = 0; no line starting `FAIL`
    (a body not built prints `FAIL: <name> has no body: …`); not a filtered run (`FILTERED bodies to …`: a partial
    run, never the gate); exactly one verdict, `all seat checks pass`; exit 0."""
    plain = [re.sub(r"^\[godot\] ", "", line) for line in output.splitlines()]
    bodies = [m for line in plain if (m := BODIES.match(line))]
    fails = [line for line in plain if line.startswith("FAIL")]
    filtered = [line for line in plain if line.startswith("FILTERED bodies to")]
    verdict = [line for line in plain if VERDICT.fullmatch(line)]
    lines = [f"probe verdict: {verdict[-1] if verdict else 'none printed'} (exit {status})"]
    good = status == 0 and len(verdict) == 1 and verdict[0] == "all seat checks pass"
    if len(bodies) != 1:
        good = False
        lines.append(f"FAIL: {len(bodies)} `bodies … requested, … not built` lines, expected exactly one")
    else:
        requested, not_built = int(bodies[0].group(1)), int(bodies[0].group(2))
        if requested == 0 or not_built != 0:
            good = False
            lines.append(f"FAIL: bodies {requested} requested, {not_built} not built (the cast's Git LFS files?)")
        else:
            lines.append(f"bodies {requested} requested, every one built and judged")
    if fails:
        good = False
        lines.append(f"FAIL: {len(fails)} FAIL line(s), the first: {fails[0][:160]}")
    if filtered:
        good = False
        lines.append("FAIL: a filtered run (FILTERED bodies to …) is not the gate")
    return good, lines


def host(server: list[str], log: Path, clock: Callable[[], float] = time.monotonic) -> tuple[subprocess.Popen, str, str]:
    """Start the server, wait for its invite line; return it with the invite and the address."""
    environment = {key: value for key, value in os.environ.items() if key != "MINEWORLD_ADMIN_TOKEN"}
    handle = log.open("w", encoding="utf-8")
    process = subprocess.Popen(server, stdout=handle, stderr=subprocess.STDOUT, env=environment)
    deadline = clock() + SERVER_WAIT_S
    while clock() < deadline:
        for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
            if match := INVITE.match(line):
                return process, match.group(1), match.group(2)
        if process.poll() is not None:
            break
        time.sleep(0.2)
    process.kill()
    raise RuntimeError(f"the variant's server gave no invite line in {SERVER_WAIT_S:.0f} s; see {log}")


def run_shard(shard: str, fps: int, out: Path) -> tuple[bool, list[str]]:
    out.mkdir(parents=True, exist_ok=True)
    if shard in WORLDS:
        done = subprocess.run(slice_command(shard, fps), cwd=ROOT, capture_output=True, text=True)
        (out / "seat.log").write_text(done.stdout + done.stderr, encoding="utf-8")
        print(done.stdout + done.stderr)
        return judge(done.stdout + done.stderr, done.returncode)
    seed = int(shard.removeprefix("variant-"))
    copy = Path(tempfile.mkdtemp(prefix=f"seat3d-variant-{seed}-", dir=ROOT / "target"))
    generate, server = variant_commands(seed, copy)
    made = subprocess.run(generate, cwd=ROOT, capture_output=True, text=True)
    print(made.stdout + made.stderr)
    if made.returncode != 0:
        return False, [f"FAIL: the variant generator exited {made.returncode}"]
    process, invite, address = host(server, out / "server.log")
    try:
        extra = [f"--server={address}", f"--invite={invite}", f"--world-key={VARIANT_WORLD}",
                 f"--presentation={copy / PACK}"]
        command = [c for c in slice_command(VARIANT_WORLD, fps, extra) if c != f"--world={VARIANT_WORLD}"]
        done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    finally:
        process.terminate()
        process.wait(timeout=30)
    (out / "seat.log").write_text(done.stdout + done.stderr, encoding="utf-8")
    print(done.stdout + done.stderr)
    return judge(done.stdout + done.stderr, done.returncode)


def summarize(title: str, good: bool, lines: list[str]) -> None:
    text = "\n".join([f"### seat3d {title}: {'PASS' if good else 'FAIL'}", *(f"- {line}" for line in lines)]) + "\n"
    print(text)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as handle:
            handle.write(text)


def self_test() -> int:
    failed = 0
    # The probe's own lines (#608 R6, slice_probe_seat.gd `_bodies`).
    bodies_ok = "[godot] bodies   23 requested, 0 not built (never counted as passes)\n"
    good_log = bodies_ok + "[godot] rows     345\n[godot] all seat checks pass\n"
    no_body = ("[godot] FAIL: alba-ferreira has no body: a Git LFS pointer; it was not judged (fetch the cast's files "
               "with `git lfs pull`)\n[godot] bodies   23 requested, 21 not built (never counted as passes)\n"
               "rows     12\n1 SEAT CHECKS FAILED\n")
    cases = [
        ("every body built and judged, the probe passes", good_log, 0, True),
        ("bodies not built (no LFS)", no_body, 1, False),
        ("not built bodies but a pass line and exit 0 (a probe that miscounts)",
         no_body.replace("1 SEAT CHECKS FAILED", "all seat checks pass"), 0, False),
        ("no bodies line", "[godot] rows     345\n[godot] all seat checks pass\n", 0, False),
        ("two bodies lines", bodies_ok + good_log, 0, False),
        ("zero requested", good_log.replace("23 requested", "0 requested"), 0, False),
        ("a FAIL line beside a pass verdict", good_log + "FAIL: points in no place the route reached: x\n", 0, False),
        ("a filtered run is not the gate", "FILTERED bodies to hana-sato (a partial run, not the gate)\n" + good_log,
         0, False),
        ("the probe failed", bodies_ok + "rows     3\n2 SEAT CHECKS FAILED\n", 1, False),
        ("no verdict printed (killed)", bodies_ok + "rows     3\n", 0, False),
        ("a pass line but a non-zero exit", good_log, 1, False),
    ]
    for name, log, status, want in cases:
        got, lines = judge(log, status)
        bad = got != want
        failed += bad
        print(f"[self-test] {'FAIL' if bad else 'ok  '} {name}: {got} {lines}")
    command = slice_command("lakeside", 240)
    want = ["scripts/ci_godot.py", "slice", "--limit", str(LIMIT_S), "--world=lakeside", "--sit-points",
            "--slice-seat-clips=groups", "--fixed-fps=240"]
    bad = command[1:] != want
    failed += bad
    print(f"[self-test] {'FAIL' if bad else 'ok  '} the world command: {command[1:]}")
    generate, server = variant_commands(2, Path("/tmp/x"))
    bad = generate[3:] != ["market-town", "2", "/tmp/x"] or server[1:5] != ["server", "/tmp/x/worlds/market-town",
                                                                             "--listen", "127.0.0.1:0"]
    failed += bad
    print(f"[self-test] {'FAIL' if bad else 'ok  '} the variant commands: {generate[3:]} {server[1:5]}")
    # The server's own line (tools/cli/src/invite.rs)
    match = INVITE.match("[mineworld] invite abc123 — join with: 127.0.0.1:40123 seat=alice invite=abc123")
    bad = match is None or match.groups() != ("abc123", "127.0.0.1:40123")
    failed += bad
    print(f"[self-test] {'FAIL' if bad else 'ok  '} the server's invite line is read")
    print(f"[self-test] {'passed' if not failed else f'FAILED: {failed}'}")
    return 1 if failed else 0


def main(arguments: list[str]) -> int:
    if arguments == ["--self-test"]:
        return self_test()
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    run = sub.add_parser("run")
    run.add_argument("--shard", choices=SHARDS, required=True)
    run.add_argument("--fps", type=int, choices=RATES, required=True)
    run.add_argument("--out", type=Path, default=ROOT / "target" / "seat3d")
    fps = sub.add_parser("fps-invariance")
    fps.add_argument("--out", type=Path, default=ROOT / "target" / "seat3d" / "fps-invariance")
    options = parser.parse_args(arguments)
    if options.command == "run":
        good, lines = run_shard(options.shard, options.fps, options.out / f"{options.shard}-{options.fps}")
        summarize(f"{options.shard} @{options.fps}", good, lines)
        return 0 if good else 1
    done = subprocess.run([sys.executable, "tools/character_pipeline/cast.py", "fps-invariance", "--out",
                           str(options.out)], cwd=ROOT, capture_output=True, text=True)
    print(done.stdout + done.stderr)
    verdict = [line for line in done.stdout.splitlines() if line.startswith("fps-invariance:")]
    good = done.returncode == 0 and bool(verdict) and "PASS" in verdict[-1]
    summarize("fps-invariance", good, [verdict[-1] if verdict else f"no verdict (exit {done.returncode})"])
    return 0 if good else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
