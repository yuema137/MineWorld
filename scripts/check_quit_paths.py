#!/usr/bin/env python3
"""Every quit of the 3D client goes through `SliceQuit` (#609).

Godot's exit can hang forever when background pipeline compilation is still queued at quit (Godot's
`WorkerThreadPool::exit_languages_threads`; godotengine/godot#117064). `clients/3d-spike/scripts/slice/slice_quit.gd`
drains it first: `SliceQuit.when_drained` for check, probe and tool runs (strict, fails loudly) and
`SliceQuit.when_drained_closing` for a player's close (short cap, always closes). A script that calls `quit(` itself,
as `get_tree().quit(...)`, `probe.get_tree().quit(...)` or a SceneTree script's bare `quit(...)`, bypasses the drain,
and the next one is easy to miss by eye; this check finds it.

    python3 scripts/check_quit_paths.py              # the 3D client's tracked .gd files
    python3 scripts/check_quit_paths.py --self-test  # the cases below

Standard library only; run in `fast` (scripts/ci_layer.py).
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLIENT = "clients/3d-spike"
HELPER = f"{CLIENT}/scripts/slice/slice_quit.gd"
# A call of `quit(`, bare or as a method, never a longer name (`_quit(`, `request_quit(`) nor a declaration.
QUIT_CALL = re.compile(r"(?<![A-Za-z0-9_])quit\s*\(")
DECLARATION = re.compile(r"^\s*(static\s+)?func\s+quit\s*\(")


def code_of(line: str) -> str:
    """The line without its comment and string literals (a `quit(` named in a message or a comment is no call)."""
    out: list[str] = []
    quote = ""
    for ch in line:
        if quote:
            if ch == quote:
                quote = ""
            continue
        if ch in "\"'":
            quote = ch
            continue
        if ch == "#":
            break
        out.append(ch)
    return "".join(out)


def direct_quits(text: str) -> list[tuple[int, str]]:
    """(line number, line) of every direct `quit(` call in a script's text."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        code = code_of(line)
        if QUIT_CALL.search(code) and not DECLARATION.match(code):
            found.append((number, line.strip()))
    return found


def scripts() -> list[str]:
    listed = subprocess.run(["git", "ls-files", "--", f"{CLIENT}/*.gd"], cwd=ROOT, capture_output=True, text=True,
                            check=True).stdout.split()
    return [path for path in listed if path != HELPER]


def check() -> int:
    bad = [(path, number, line) for path in scripts()
           for number, line in direct_quits((ROOT / path).read_text(encoding="utf-8"))]
    for path, number, line in bad:
        print(f"{path}:{number}: quits directly ({line}); use SliceQuit.when_drained or when_drained_closing (#609)")
    if bad:
        return 1
    print(f"quit paths: every quit of {len(scripts())} {CLIENT} scripts goes through SliceQuit")
    return 0


CASES = [
    ("get_tree().quit(0)", True),
    ("\tprobe.get_tree().quit(3)", True),
    ("\t\tquit(0 if ok else 1)", True),
    ("\tquit()", True),
    ("\tawait SliceQuit.when_drained(get_tree(), 0)", False),
    ("\tawait SliceQuit.when_drained_closing(get_tree(), 10)", False),
    ("\t_quit(0)", False),
    ("\trequest_quit(1)", False),
    ("\t# get_tree().quit(0) used to be here", False),
    ('\tprint("never quit() here")', False),
    ("func quit(code: int) -> void:", False),
]


def self_test() -> int:
    failures = [(line, want) for line, want in CASES if bool(direct_quits(line)) != want]
    for line, want in failures:
        print(f"[self-test] {line!r}: expected {'a direct quit' if want else 'none'}")
    if failures:
        return 1
    print(f"[self-test] quit paths passed: {len(CASES)} case(s)")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else check())
