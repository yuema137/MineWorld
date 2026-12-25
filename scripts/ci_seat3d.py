#!/usr/bin/env python3
"""One shard of the 3D seat gate in CI (S34-f X-34f-2, AC-34f-4): `--sit-points` items 1-5, item 4 over the played
clips (`--slice-seat-clips=groups`), at a fixed frame rate, on one world or one seeded variant of Market Town; or the
frame-rate invariance check. ci.yml's `seat3d` jobs run it; the required `test` gate judges them.

    python3 scripts/ci_seat3d.py run --shard social-cafe|market-town|lakeside|variant-1|variant-2 --fps 60|240
    python3 scripts/ci_seat3d.py fps-invariance
    python3 scripts/ci_seat3d.py --self-test

The binary is built first (`cargo build -p mineworld-cli`, ci.yml), and Godot with the clients imported
(`./.github/actions/godot`). A variant shard writes the seeded copy (`tools/presentation/sit_point_variant.py`) outside
the repository (`variant_copy`; accepted per `variant_made`), hosts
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
import shutil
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
LIMIT_S = 5200
"""The slice's own limit, about 1.3x the slowest probe measured on a hosted runner (run 47927895223, 2026-12-08):
Lakeside at 240 frames/s 3980 s, Market Town at 240 2794 s, Social Café at 240 1663 s; at 60: 1565, 1027, 993 s. The
job's 105 minutes add the setup measured there (about 11 min: checkout, cast LFS, Godot, the cold build) and a
margin (ARC-154)."""
SLOWEST_PROBE_S = 3980
"""Lakeside at 240 on run 47927895223's hosted runner, the slowest probe measured; a slower one re-sets LIMIT_S."""
SETUP_S = 660
"""That job's setup before the probe (checkout, the cast's LFS on a miss, Godot, the cold build): 10.6 min."""
PACK = "presentation/mineworld-default/3D"
SERVER_WAIT_S = 30.0
BODIES = re.compile(r"^bodies\s+(\d+) requested, (\d+) not built\b")
VERDICT = re.compile(r"all seat checks pass|\d+ SEAT CHECKS FAILED")
NO_SEAT = re.compile(r"^NO SEAT \S+ \S+ (\S+): ")
FPS_RATES = (30, 60, 144, 240)
"""The rates the invariance check compares (mwcast/fps_invariance.py RATES); a verdict over fewer is not the check."""
FPS_VERDICT = re.compile(r"^fps-invariance: (?P<status>PASS|FAIL); (?P<body>\S+), rates \[(?P<rates>\d+(?:, \d+)*)\], "
                         r"\d+(?:\.\d+)? s; (?P<findings>\d+) findings$")
INVITE = re.compile(r"^\[mineworld\] invite (\S+) .* join with: (\S+)")


def slice_command(world: str, fps: int, extra: Sequence[str] = ()) -> list[str]:
    """The gate on one world through the launcher, headless, at a fixed frame rate."""
    return [sys.executable, "scripts/ci_godot.py", "slice", "--limit", str(LIMIT_S), f"--world={world}",
            "--sit-points", "--slice-seat-clips=groups", f"--fixed-fps={fps}", *extra]


SERVER = ROOT / "artifacts" / "seat3d-bin" / "mineworld"
"""The variant shards' server: ci_layer.py's `seat3d-build` copies the built binary here, out of target/, which the
native action prunes after the layer (#765, run 49013976724)."""


def server_binary() -> Path:
    """SERVER when the CI layer made it; a local run's own `target/debug/mineworld` otherwise."""
    return SERVER if SERVER.is_file() else ROOT / "target" / "debug" / "mineworld"


def variant_commands(seed: int, out: Path) -> tuple[list[str], list[str]]:
    """The seeded copy's generator, and the server that hosts its world on a free port."""
    generate = [sys.executable, "-I", "tools/presentation/sit_point_variant.py", VARIANT_WORLD, str(seed), str(out)]
    world = out / "worlds" / VARIANT_WORLD
    server = [str(server_binary()), "server", str(world), "--listen", "127.0.0.1:0"]
    if (world / "people" / "alice.yaml").is_file():
        server += ["--agent", "alice"]
    return generate, server


def variant_copy(seed: int) -> Path:
    """A fresh directory for the seeded copy, outside the repository: sit_point_variant.py refuses one inside it (a
    variant is a scratch copy, never a tracked world; run 47927895223 put it under target/ and both variant shards
    failed before the probe). The runner's temporary directory on CI, the system's elsewhere."""
    return Path(tempfile.mkdtemp(prefix=f"seat3d-variant-{seed}-", dir=os.environ.get("RUNNER_TEMP") or None))


def source_check() -> list[str]:
    """The depiction tool on the unmodified world, read-only (no `--write`): which points it cannot depict there."""
    return [sys.executable, "-I", "tools/presentation/sit_point_depictions.py", VARIANT_WORLD]


def variant_made(output: str, status: int, source: str, source_status: int) -> tuple[bool, list[str]]:
    """Whether the seeded copy was made. The generator ends with the depiction tool (`--write`), which exits 1 when
    any sit point has no drawn seat behind it, and Market Town's park benches have none yet (places/park.yaml: "The
    park has no drawn bench yet"), so the unmodified world exits 1 too. Exit 1 is accepted only when every
    `NO SEAT` point of the copy is one the unmodified world cannot depict either, and there is at least one (an
    exit 1 with nothing named is unexplained); exit 0 passes; anything else fails. A point the move left without a
    seat is a new `NO SEAT` and fails."""
    copy, original = undepicted(output), undepicted(source)
    if status == 0:
        return True, ["variant made"]
    if status != 1 or source_status not in (0, 1):
        return False, [f"FAIL: the variant generator exited {status} (the source world's check {source_status})"]
    if not copy:
        return False, ["FAIL: the variant generator exited 1 and named no undepicted point"]
    new = sorted(copy - original)
    if new:
        return False, [f"FAIL: the variant left {len(new)} sit point(s) with no drawn seat: {', '.join(new)}"]
    return True, [f"variant made; {len(copy)} point(s) undepicted as in the source world ({', '.join(sorted(copy))})"]


def undepicted(output: str) -> set[str]:
    """The sit points sit_point_depictions.py printed `NO SEAT <world> <place> <point>: …` for."""
    return {m.group(1) for m in map(NO_SEAT.match, output.splitlines()) if m}


def judge(output: str, status: int) -> tuple[bool, list[str]]:
    """The shard's verdict and its summary lines, as ci_godot.py's `seat_bodies_failures` judges `--sit-points`
    (#608 R6): exactly one `bodies N requested, M not built` line with N > 0 and M = 0; no line starting `FAIL`
    (a body not built prints `FAIL: <name> has no body: …`); not a filtered run (`FILTERED bodies to …`: a partial
    run, never the gate); exactly one verdict, `all seat checks pass`; exit 0.

    Only the probe's own lines are judged. ci_godot.py's lines start `[godot] ` and repeat the probe's decisive
    lines after its own verdict (`[godot] probe probe: PASS …`, `[godot] all seat checks pass`); counting those
    would see two verdicts on every passing run (run 47927895223). ci_godot.py's verdict is its exit status: 0 only
    on its PASS."""
    plain = [line for line in output.splitlines() if not line.startswith("[godot] ")]
    bodies = [m for line in plain if (m := BODIES.match(line))]
    fails = [line for line in plain if line.startswith("FAIL")]
    filtered = [line for line in plain if line.startswith("FILTERED bodies to")]
    verdict = [line for line in plain if VERDICT.fullmatch(line)]
    lines = [f"probe verdict: {verdict[-1] if verdict else 'none printed'} (exit {status})"]
    good = status == 0 and len(verdict) == 1 and verdict[0] == "all seat checks pass"
    if len(verdict) != 1:
        lines.append(f"FAIL: {len(verdict)} probe verdict lines, expected exactly one")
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


def judge_fps(stdout: str, status: int, written: str | None) -> tuple[bool, list[str]]:
    """The frame-rate invariance check's verdict (#765 review nit): cast.py's one structured line
    (`fps-invariance: PASS|FAIL; <body>, rates [..], <s> s; <n> findings`, mwcast/cli.py `_fps_invariance`) as the
    last line of both its output and `verdict.txt`, PASS with 0 findings over every rate, and exit 0. Anything
    else (no line, two lines, a word that merely contains PASS, findings, a missing file) fails, and says why."""
    found = [m for m in map(FPS_VERDICT.match, stdout.splitlines()) if m]
    last = (stdout.strip().splitlines() or [""])[-1]
    if len(found) != 1:
        return False, [f"{len(found)} fps-invariance verdict lines (want 1; exit {status})"]
    verdict = found[0]
    why = []
    if verdict.group(0) != last:
        why.append("the verdict is not the last line printed")
    if written is None or (written.strip().splitlines() or [""])[-1] != verdict.group(0):
        why.append("verdict.txt does not end with the same verdict")
    if verdict["status"] != "PASS" or int(verdict["findings"]) != 0:
        why.append(f"{verdict['status']} with {verdict['findings']} findings")
    if {int(r) for r in verdict["rates"].split(",")} != set(FPS_RATES):
        why.append(f"rates [{verdict['rates']}], not {list(FPS_RATES)}")
    if status != 0:
        why.append(f"exit {status}")
    return not why, [verdict.group(0), *why]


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
    copy = variant_copy(seed)
    try:
        generate, server = variant_commands(seed, copy)
        made = subprocess.run(generate, cwd=ROOT, capture_output=True, text=True)
        print(made.stdout + made.stderr)
        source = subprocess.run(source_check(), cwd=ROOT, capture_output=True, text=True)
        good, lines = variant_made(made.stdout + made.stderr, made.returncode, source.stdout + source.stderr,
                                   source.returncode)
        if not good:
            return False, lines
        process, invite, address = host(server, out / "server.log")
        try:
            extra = [f"--server={address}", f"--invite={invite}", f"--world-key={VARIANT_WORLD}",
                     f"--presentation={copy / PACK}"]
            command = [c for c in slice_command(VARIANT_WORLD, fps, extra) if c != f"--world={VARIANT_WORLD}"]
            done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
        finally:
            process.terminate()
            process.wait(timeout=30)
    finally:
        shutil.rmtree(copy, ignore_errors=True)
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
    # The probe's own lines (#608 R6, slice_probe_seat.gd `_bodies`), unprefixed, and ci_godot.py's `[godot] `
    # lines after them, as a hosted run prints them (run 47927895223, social-cafe @240).
    bodies_ok = "bodies   23 requested, 0 not built (never counted as passes)\n"
    echo = "[godot] probe probe: PASS (exit 0, 1663 s)\n[godot] all seat checks pass\n"
    good_log = ("[godot] $ bash mineworld-slice --world=social-cafe --sit-points (limit 5200 s)\n" + bodies_ok
                + "rows     345\nall seat checks pass\n[link] disconnected: probe done\n" + echo)
    no_body = ("FAIL: alba-ferreira has no body: a Git LFS pointer; it was not judged (fetch the cast's files "
               "with `git lfs pull`)\nbodies   23 requested, 21 not built (never counted as passes)\n"
               "rows     12\n1 SEAT CHECKS FAILED\n[godot] probe probe: FAIL (exit 1, 153 s)\n")
    cases = [
        ("every body built and judged, the probe passes", good_log, 0, True),
        ("bodies not built (no LFS)", no_body, 1, False),
        ("not built bodies but a pass line and exit 0 (a probe that miscounts)",
         no_body.replace("1 SEAT CHECKS FAILED", "all seat checks pass"), 0, False),
        ("no bodies line", "rows     345\nall seat checks pass\n" + echo, 0, False),
        ("ci_godot.py's echo alone is not the probe's verdict", bodies_ok + "rows     345\n" + echo, 0, False),
        ("ci_godot.py's echo of a body line is not the probe's", "[godot] " + bodies_ok + "all seat checks pass\n"
         + echo, 0, False),
        ("two verdicts from the probe", good_log + "all seat checks pass\n", 0, False),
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
    # cast.py's own lines (mwcast/cli.py `_fps_invariance`).
    passed = "fps-invariance: PASS; alba-ferreira, rates [30, 60, 144, 240], 6 s; 0 findings"
    table = "rate  frames  drift\n30    180     0.000\n"
    finding = "FAIL fps-invariance hip @240 vs @30 t=2.0s: drift 0.031 outside 0.020"
    fps_cases = [
        ("fps: the one PASS verdict, written and exit 0", table + passed + "\n", 0, passed + "\n", True),
        ("fps: FAIL with findings", table + finding + "\n" + passed.replace("PASS", "FAIL").replace("0 f", "1 f"),
         1, None, False),
        ("fps: a PASS line with findings", table + passed.replace("0 findings", "2 findings"), 0,
         passed.replace("0 findings", "2 findings"), False),
        ("fps: a word containing PASS is not the verdict", table + "fps-invariance: PASSED? see log\n", 0, None,
         False),
        ("fps: an error line, no verdict", "fps-invariance: no cast body 'x'\n", 2, None, False),
        ("fps: two verdicts", table + passed + "\n" + passed + "\n", 0, passed, False),
        ("fps: a verdict over fewer rates", passed.replace("[30, 60, 144, 240]", "[30, 60]"), 0,
         passed.replace("[30, 60, 144, 240]", "[30, 60]"), False),
        ("fps: verdict.txt missing", table + passed, 0, None, False),
        ("fps: output after the verdict", table + passed + "\nTraceback (most recent call last):\n", 0, passed,
         False),
        ("fps: a PASS verdict but a non-zero exit", table + passed, 1, passed, False),
    ]
    for name, out, status, written, want in fps_cases:
        got, lines = judge_fps(out, status, written)
        bad = got != want
        failed += bad
        print(f"[self-test] {'FAIL' if bad else 'ok  '} {name}: {got} {lines}")
    source = (ROOT / "tools/character_pipeline/mwcast/fps_invariance.py").read_text(encoding="utf-8")
    bad = f"\nRATES = {FPS_RATES}\n" not in source
    failed += bad
    print(f"[self-test] {'FAIL' if bad else 'ok  '} FPS_RATES is the check's own RATES {FPS_RATES}")
    # sit_point_depictions.py's own lines (`fill`), as the generator and the source check print them.
    park = "".join(f"NO SEAT market-town park park-bench-{s}.{i}: no drawn seat behind the point\n"
                   for s in ("west", "east") for i in (1, 2, 3))
    moved = "NO SEAT market-town cafe table-3.1: no drawn seat behind the point\n"
    made_cases = [
        ("variant: exit 0", "wrote 6 rows\n", 0, park, 1, True),
        ("variant: exit 1 on the park benches the source cannot depict either", park + "wrote 6 rows\n", 1, park, 1,
         True),
        ("variant: a moved seat with no drawn seat behind it", park + moved, 1, park, 1, False),
        ("variant: exit 1 naming nothing", "wrote 6 rows\n", 1, park, 1, False),
        ("variant: the generator refused (exit 2)", "x: inside the repository\n", 2, park, 1, False),
        ("variant: the source check crashed", park, 1, "Traceback\n", 2, False),
    ]
    for name, out, status, source, source_status, want in made_cases:
        got, lines = variant_made(out, status, source, source_status)
        bad = got != want
        failed += bad
        print(f"[self-test] {'FAIL' if bad else 'ok  '} {name}: {got} {lines}")
    copy = variant_copy(1)
    try:
        bad = copy.resolve().is_relative_to(ROOT) or any(copy.iterdir())
    finally:
        shutil.rmtree(copy, ignore_errors=True)
    failed += bad
    print(f"[self-test] {'FAIL' if bad else 'ok  '} a variant's copy is a fresh directory outside the repository")
    # The limits against the hosted measurement: the probe's limit leaves >= 1.25x the slowest probe measured, and the
    # job's timeout holds the measured setup plus that limit.
    workflow = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
    job = workflow[workflow.index("\n  seat3d:\n") :]
    timeout = int(re.search(r"\n    timeout-minutes: (\d+)\n", job).group(1))
    bad = not (LIMIT_S >= 1.25 * SLOWEST_PROBE_S and SETUP_S + LIMIT_S <= timeout * 60)
    failed += bad
    print(f"[self-test] {'FAIL' if bad else 'ok  '} limits: probe {LIMIT_S} s vs slowest {SLOWEST_PROBE_S} s; "
          f"job {timeout} min vs setup {SETUP_S} s + the probe's limit")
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
    written = options.out / "verdict.txt"
    good, lines = judge_fps(done.stdout, done.returncode,
                            written.read_text(encoding="utf-8") if written.is_file() else None)
    summarize("fps-invariance", good, lines)
    return 0 if good else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
