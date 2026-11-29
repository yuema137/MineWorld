#!/usr/bin/env python3
"""No unresolved merge-conflict markers in any tracked text file (red-team finding HIGH-1 on #551).

A merge committed with `<<<<<<< `, `=======` or `>>>>>>> ` lines still in a file passes every other check:
`docs/decisions/ARC-147.md` carried them through two heading and id checks. This scan reads every file
`git ls-files` lists, skips the ones that are not UTF-8 text, and fails naming each marker line.

    python3 scripts/check_conflict_markers.py              scan the tracked files
    python3 scripts/check_conflict_markers.py --self-test  the scanner's own cases

Standard library only. A marker is a whole line: `<<<<<<< ` or `>>>>>>> ` followed by anything, or exactly
`=======`. A Markdown setext underline is never seven `=` alone in this repository's documents, and a line of
seven `=` that is meant must be written another way.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARKER = re.compile(r"^(<<<<<<< |=======$|>>>>>>> )")


def markers(text: str) -> list[int]:
    """The 1-based numbers of the lines of `text` that are conflict markers."""
    return [
        number for number, line in enumerate(text.splitlines(), 1) if MARKER.match(line)
    ]


def scan() -> int:
    listed = (
        subprocess.run(
            ["git", "-C", str(ROOT), "ls-files", "-z"], capture_output=True, check=True
        )
        .stdout.decode("utf-8")
        .split("\0")
    )
    found = []
    for rel in filter(None, listed):
        path = ROOT / rel
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        found.extend(f"{rel}:{number}" for number in markers(text))
    for where in found:
        print(f"[conflict-markers] FAIL {where}: an unresolved merge-conflict marker")
    print(
        f"[conflict-markers] {len(found)} marker line(s) in {len(listed) - 1} tracked file(s)"
    )
    return 1 if found else 0


def self_test() -> int:
    cases = [
        ("a clean file", "a\nb\n", []),
        (
            "all three markers",
            "x\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> main\n",
            [2, 4, 6],
        ),
        ("eight = and indented markers are text", "========\n  <<<<<<< x\n", []),
        ("a word after = is text", "======= not a marker\n", []),
    ]
    failed = 0
    for name, text, want in cases:
        got = markers(text)
        ok = got == want
        failed += not ok
        print(f"[conflict-markers self-test] {'ok  ' if ok else 'FAIL'} {name}: {got}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else scan())
