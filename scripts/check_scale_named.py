#!/usr/bin/env python3
"""Every `scale`-marked test is run by exactly one nightly memory-scale layer (ARC-83 note of 2026-11-30).

The nightly runs each memory scale gate as its own layer, by node id (`memory-scale-12`, `memory-scale-100`),
not as `-m scale` over the member. Without this check a new `scale` test would be collected by no layer and
skipped without a word. This script collects the member's `scale` tests (`pytest -m scale --collect-only`),
reads the node ids the `memory-scale-*` layers of `scripts/ci_layer.py` name, and fails when either side
names a test the other does not, or a layer names one twice.

    python3 scripts/check_scale_named.py
"""

from __future__ import annotations

import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import ci_layer  # noqa: E402

MEMBER = "cognition/lm-controller"
PREFIX = "memory-scale-"


def key(node_id: str) -> str:
    """`file.py::test` whatever directory the id is relative to (the repository or the member)."""
    path, _, test = node_id.partition("::")
    return Path(path.replace("\\", "/")).name + "::" + test


def named_by_layers() -> list[str]:
    return [key(argument) for layer, commands in ci_layer.LAYERS.items() if layer.startswith(PREFIX)
            for command in commands if "pytest" in command for argument in command if "::" in argument]


def named_by_probe() -> list[str]:
    """The node ids the `memory-scale-probe` Python area's command names (step-28 §15.1.6)."""
    return [key(argument) for area, command in ci_layer.PYTHON_AREA_COMMANDS if area == ci_layer.PROBE_AREA
            for argument in command if argument.endswith(".py")]


def collected(marker: str = "scale") -> list[str]:
    command = ["uv", "run", "--locked", "pytest", MEMBER, "-m", marker, "--collect-only", "-qq", "-p", "no:cacheprovider"]
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if result.returncode not in (0, 5):  # 5: nothing collected, which the comparison below judges
        print(result.stdout + result.stderr, file=sys.stderr)
        raise SystemExit(f"check_scale_named: collection failed (exit {result.returncode})")
    return [key(line.strip()) for line in result.stdout.splitlines() if "::" in line and " " not in line.strip()]


def main() -> int:
    named, found = named_by_layers(), collected()
    twice = sorted(test for test, count in Counter(named).items() if count > 1)
    unnamed = sorted(set(found) - set(named))
    stale = sorted(set(named) - set(found))
    for test in unnamed:
        print(f"check_scale_named: `scale` test {test} is run by no {PREFIX}* layer of scripts/ci_layer.py")
    for test in stale:
        print(f"check_scale_named: a {PREFIX}* layer names {test}, which is not a collected `scale` test")
    for test in twice:
        print(f"check_scale_named: {test} is named by more than one {PREFIX}* layer")
    # The per-PR probe: every `scale_probe` test's file is the one the probe area's command runs, and that command
    # collects it with its own `-m scale_probe` (the last `-m` wins over the member's `addopts`).
    probes = collected("scale_probe")
    probe_files = sorted({test.partition("::")[0] for test in probes})
    named_files = sorted({name.partition("::")[0] for name in named_by_probe()})
    if not probes or probe_files != named_files:
        print(f"check_scale_named: `scale_probe` tests in {probe_files}, the probe area runs {named_files}")
        return 1
    if unnamed or stale or twice or not found:
        if not found:
            print("check_scale_named: no `scale` test was collected")
        return 1
    print(f"check_scale_named: {len(found)} `scale` test(s), each run by one {PREFIX}* layer; "
          f"{len(probes)} `scale_probe` test(s), run by the {ci_layer.PROBE_AREA} area")
    return 0


if __name__ == "__main__":
    sys.exit(main())
