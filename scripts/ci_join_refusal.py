#!/usr/bin/env python3
"""The 3D join check's refusal path in CI (SJ, `.structured-coding/plans/mvp0/pr-slice-join-hosted.md` §7.2).

    python3 scripts/ci_join_refusal.py [--limit SECONDS]

Hosts worlds/market-town on a port the OS chooses, as `./mineworld-slice --world` does (the server generates
its invite and prints it on its join line), then runs

    ./mineworld-slice --server ADDR --invite WRONG --world-key=market-town --join-check

with a different invite. PASS needs all three: exit 3 (a refusal by name), a line beginning
`[mineworld-slice] JOIN_REFUSED: unauthorized`, and neither invite anywhere in the client's output (I-4).
Anything else is FAIL (exit 1); a hang killed at the limit is FAIL too. Needs target/debug/mineworld (the
clients-probes layer builds it first) and Godot on PATH. Only the invite-free lines are echoed.

Standard library only.
"""

from __future__ import annotations

import os
import re
import secrets
import subprocess
import sys
import time
from pathlib import Path

from ci_godot import SLICE_CI_FLAGS, kill_group

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "artifacts" / "nightly"
JOIN_LINE = re.compile(r"^\[mineworld\] invite (\S+) .* join with: (\S+) ")
REFUSED = "[mineworld-slice] JOIN_REFUSED: unauthorized"


def host() -> tuple[subprocess.Popen[bytes], str, str, Path]:
    """The server, its real invite and its address, read from the join line it prints."""
    OUT.mkdir(parents=True, exist_ok=True)
    log = OUT / "join-refusal-server.log"
    env = {k: v for k, v in os.environ.items() if k not in ("MINEWORLD_INVITE", "MINEWORLD_ADMIN_TOKEN")}
    binary = ROOT / "target" / "debug" / ("mineworld.exe" if os.name == "nt" else "mineworld")
    with open(log, "wb") as sink:
        server = subprocess.Popen([str(binary), "server", str(ROOT / "worlds" / "market-town"),
                                   "--listen", "127.0.0.1:0"], cwd=ROOT, env=env, stdout=sink,
                                  stderr=subprocess.STDOUT)
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline:
        for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
            found = JOIN_LINE.match(line)
            if found:
                return server, found.group(1), found.group(2), log
        if server.poll() is not None:
            break
        time.sleep(0.2)
    server.kill()
    raise SystemExit(f"[join-refusal] FAIL: the server printed no join line (log: {log})")


def run(limit: float) -> int:
    server, invite, address, log = host()
    wrong = secrets.token_hex(16)
    while wrong == invite:
        wrong = secrets.token_hex(16)
    command = ["bash", str(ROOT / "mineworld-slice"), "--server", address, "--invite", wrong,
               "--world-key=market-town", "--join-check", *SLICE_CI_FLAGS]
    print(f"[join-refusal] $ mineworld-slice --server {address} --invite <wrong> --world-key=market-town "
          f"--join-check {' '.join(SLICE_CI_FLAGS)} (limit {limit:.0f} s)", flush=True)
    client = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              start_new_session=os.name != "nt")
    try:
        raw, _ = client.communicate(timeout=limit)
        status: int | None = client.returncode
    except subprocess.TimeoutExpired:
        kill_group(client)
        raw, status = b"", None
    finally:
        server.terminate()
        try:
            server.wait(timeout=20)
        except subprocess.TimeoutExpired:
            server.kill()
    text = raw.decode("utf-8", errors="replace")
    leaked = invite in text or wrong in text
    for line in text.splitlines():
        if invite not in line and wrong not in line:
            print(line, flush=True)
    refused = any(line.startswith(REFUSED) for line in text.splitlines())
    problems = []
    if status != 3:
        problems.append(f"exit {status}, expected 3 (a refusal by name)")
    if not refused:
        problems.append(f"no line beginning {REFUSED!r}")
    if leaked:
        problems.append("an invite appears in the client's output")
    verdict = "FAIL" if problems else "PASS"
    detail = [f"join refusal: {verdict} (exit {status})", *problems]
    (OUT / "probe-join-refusal.txt").write_text("\n".join([f"verdict {verdict}", *detail]) + "\n",
                                               encoding="utf-8")
    for line in detail:
        print(f"[join-refusal] {line}", flush=True)
    log.write_text("\n".join(l for l in log.read_text(encoding="utf-8", errors="replace").splitlines()
                             if invite not in l) + "\n", encoding="utf-8")
    return 0 if verdict == "PASS" else 1


def main(arguments: list[str]) -> int:
    limit = 300.0
    if arguments[:1] == ["--limit"] and len(arguments) == 2:
        limit = float(arguments[1])
    elif arguments:
        print(__doc__, file=sys.stderr)
        return 2
    return run(limit)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
