#!/usr/bin/env python3
"""No production build carries the server's test hooks (pr-ca13 §17.6; red team N1 on #742).

`mineworld-server`'s `test-hooks` feature (`server/src/test_hooks.rs`) is enabled only by that crate's own
dev-dependency on itself. With the workspace's `resolver = "2"`, a feature turned on through a dev-dependency
reaches only that package's test builds, never a dependent's normal build. This check holds `mineworld-cli` —
the binary every player and launcher runs — to it: its normal-edge feature tree must include `mineworld-server`
and must not include `test-hooks`. A guard in the code (`compile_error!` on `not(debug_assertions)`) would break
`cargo test --release`, so the guard is here instead.

    python3 scripts/check_test_hooks.py              # the workspace's feature tree
    python3 scripts/check_test_hooks.py --self-test  # the cases below

Standard library only; run in `fast` (scripts/ci_layer.py).
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TREE = [
    "cargo", "tree", "--locked", "--charset", "ascii", "-p", "mineworld-cli", "-e", "features,normal",
    "-i", "mineworld-server",
]
FEATURE = 'feature "test-hooks"'


def verdict(tree: str) -> str | None:
    """Why `tree` (the inverted feature tree of `mineworld-server` from `mineworld-cli`) fails, or `None`."""
    if "mineworld-server" not in tree:
        return "the tree does not name mineworld-server: the check would be vacuous"
    if FEATURE in tree:
        return "mineworld-cli's normal build enables mineworld-server's test-hooks feature"
    return None


def check() -> int:
    run = subprocess.run(TREE, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=False)
    if run.returncode != 0:
        print(f"[test-hooks] `{' '.join(TREE)}` failed:\n{run.stderr}")
        return 1
    failure = verdict(run.stdout)
    if failure is not None:
        print(f"[test-hooks] {failure}:\n{run.stdout}")
        return 1
    print("[test-hooks] mineworld-cli's normal build has no test-hooks")
    return 0


CASES: list[tuple[str, bool]] = [
    ("mineworld-server v0.1.0 (/w/server)\n└── mineworld-cli v0.1.0 (/w/tools/cli)\n", True),
    (
        (
            'mineworld-server v0.1.0 (/w/server)\n├── mineworld-server feature "default"\n'
            "│   └── mineworld-cli v0.1.0 (/w/tools/cli)\n"
        ),
        True,
    ),
    ('mineworld-server v0.1.0 (/w/server)\n└── mineworld-server feature "test-hooks"\n', False),
    ("", False),
]


def self_test() -> int:
    failed = 0
    for tree, passes in CASES:
        if (verdict(tree) is None) != passes:
            failed += 1
            print(f"[self-test] {tree!r}: expected {'a pass' if passes else 'a failure'}")
    if failed:
        return 1
    print(f"[self-test] test hooks passed: {len(CASES)} case(s)")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else check())
