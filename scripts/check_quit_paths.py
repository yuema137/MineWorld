#!/usr/bin/env python3
"""Every quit of the 3D client goes through `SliceQuit` (#609).

Godot's exit can hang forever when background pipeline compilation is still queued at quit (Godot's
`WorkerThreadPool::exit_languages_threads`; godotengine/godot#117064). `clients/3d-spike/scripts/slice/slice_quit.gd`
drains it first: `SliceQuit.when_drained` for check, probe and tool runs (strict, fails loudly) and
`SliceQuit.when_drained_closing` / `SliceQuit.now` for a player's close (short cap, always closes). A script that
quits itself bypasses the drain, and the next one is easy to miss by eye; this check finds every form:

- a call: `get_tree().quit(...)`, `probe.get_tree().quit(...)`, a SceneTree script's bare `quit(...)`;
- by name: `"quit"` (or `&"quit"`) as the method of `call`, `callv`, `call_deferred` or `Callable(...)`;
- by reference: `quit.call(...)`, `quit.bind(...)` and the rest, and a reference stored or passed
  (`var f := get_tree().quit`, `connect(get_tree().quit)`): any use of the word `quit` as code.

The headless checks and tools are held to it too. Without a RenderingDevice the helper quits at once, so for
them the rule costs nothing and keeps one quit path everywhere. `clients/protocol` is outside the scan: its checks
are headless (no RenderingDevice, no pipeline compilation) and safe to quit directly.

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
# A call of `quit(`, bare or as a method, never a longer name (`_quit(`, `request_quit(`) nor a declaration;
# read with string literals removed.
QUIT_CALL = re.compile(r"(?<![A-Za-z0-9_])quit\s*\(")
DECLARATION = re.compile(r"^\s*(static\s+)?func\s+quit\s*\(")
# `quit` as a Callable: any other use of the word `quit` as code, which in GDScript names the method itself:
# `quit.call(`, `.bind(`, a reference stored (`var f := get_tree().quit`) or passed (`connect(get_tree().quit)`,
# `timeout.connect(quit)`) (#657 review, LOW). Read with string literals removed; a longer name (`quit_requested`,
# `auto_accept_quit`) is not the word.
QUIT_REFERENCE = re.compile(r"(?<![A-Za-z0-9_])quit(?![A-Za-z0-9_])(?!\s*\()")
# "quit" named as the method of a dynamic call or a Callable; read with the string literals kept.
QUIT_BY_NAME = re.compile(
    r"(?<![A-Za-z0-9_])(call|callv|call_deferred)\s*\(\s*&?[\"']quit[\"']"
    r"|(?<![A-Za-z0-9_])Callable\s*\((?:[^()]|\([^()]*\))*?,\s*&?[\"']quit[\"']"
)


def split(line: str) -> tuple[str, str]:
    """(the code without its comment and strings, the code without its comment): a `quit(` written in a message or
    a comment is no call, but a "quit" passed to `call` is."""
    code: list[str] = []
    kept: list[str] = []
    quote = ""
    escaped = False
    for ch in line:
        if quote:
            kept.append(ch)
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == quote:
                quote = ""
            continue
        if ch in "\"'":
            quote = ch
            kept.append(ch)
            continue
        if ch == "#":
            break
        code.append(ch)
        kept.append(ch)
    return "".join(code), "".join(kept)


def direct_quits(text: str) -> list[tuple[int, str]]:
    """(line number, line) of every quit in a script's text that is not through `SliceQuit`."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        code, kept = split(line)
        called = QUIT_CALL.search(code) and not DECLARATION.match(code)
        if called or QUIT_REFERENCE.search(code) or QUIT_BY_NAME.search(kept):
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
    # By name (#657 review): every dynamic call form, with either quote and a StringName.
    ('\tget_tree().call_deferred("quit", 0)', True),
    ("\tget_tree().call('quit', 1)", True),
    ('\tget_tree().callv("quit", [0])', True),
    ('\ttree.call_deferred(&"quit")', True),
    ('\tvar q := Callable(get_tree(), "quit")', True),
    ('\tCallable(self, &"quit").call(0)', True),
    ('\tget_tree().call_deferred("quit_game")', False),
    ('\tcall_deferred("_show_closing")', False),
    ('\tprint("call(\\"quit\\") is not a call")', False),
    # By reference: `quit` as a Callable.
    ("\tget_tree().quit.call(0)", True),
    ("\tvar q := get_tree().quit.bind(0)", True),
    ("\tquit.call_deferred(1)", True),
    ("\tcall_deferred_quit.call(0)", False),
    # A reference stored or passed (#657 review, LOW).
    ("\tvar f := get_tree().quit", True),
    ("\ttimer.timeout.connect(get_tree().quit)", True),
    ("\ttimer.timeout.connect(quit)", True),
    ("\tvar q: Callable = probe.get_tree().quit  # later q.call(0)", True),
    ("\tmenu.quit_requested.connect(close_game)", False),
    ("\tget_tree().auto_accept_quit = false", False),
    ("\tvar quitting := true", False),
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
