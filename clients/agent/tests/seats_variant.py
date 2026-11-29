"""The renamed-seats variant (pr-s34d SD-d-6): a posture world whose sit points carry other keys and other
groups, written in reverse order. A view or a script that names a seat by its key would fail on it.

Built at test time into a scratch folder, never checked in. Only `sit-points:` entries change; the rest of
every file is copied as it is, so positions, facings and spacing stay what posture already accepts.
"""

from __future__ import annotations

import re
import shutil
from pathlib import Path

SECTION = "sit-points:"
ENTRY = re.compile(
    r"^(?P<indent>\s*- \{ )key: (?P<key>[a-z0-9.-]+)(?:, group: (?P<group>[a-z0-9.-]+))?(?P<rest>,.*)$"
)
"""One sit point as every shipped place file writes it: a one-line flow map with `key` first and `group`
second when present."""


def posture_worlds(root: Path) -> list[Path]:
    """Every World Pack under `root` whose `systems:` names `posture`, found by reading its manifest."""
    found: list[Path] = []
    for manifest in sorted(root.glob("*/world.yaml")):
        lines = manifest.read_text(encoding="utf-8").splitlines()
        if _systems(lines) and "posture" in _systems(lines):
            found.append(manifest.parent)
    return found


def _systems(lines: list[str]) -> list[str]:
    """The `systems:` list of a manifest, written as a block list (`  - name`)."""
    names: list[str] = []
    inside = False
    for line in lines:
        if line.startswith("systems:"):
            inside = True
            continue
        if inside:
            if line.startswith("  - "):
                names.append(line[4:].split("#")[0].strip())
            elif line.strip() and not line.startswith(" "):
                break
    return names


def seats_of(world: Path) -> list[str]:
    """The seats a manifest lists (`seats:`), in its order."""
    lines = (world / "world.yaml").read_text(encoding="utf-8").splitlines()
    seats: list[str] = []
    inside = False
    for line in lines:
        if line.startswith("seats:"):
            inside = True
            continue
        if inside:
            if line.startswith("  - "):
                seats.append(line[4:].split("#")[0].strip())
            elif line.strip() and not line.startswith(" "):
                break
    return seats


def renamed_seats(source: Path, target: Path) -> Path:
    """A copy of the world `source` at `target`, every place's sit points renamed and reversed."""
    shutil.copytree(source, target)
    for place in sorted((target / "places").glob("*.yaml")):
        text = place.read_text(encoding="utf-8")
        if f"\n{SECTION}" not in f"\n{text}":
            continue
        place.write_text(_renamed(text), encoding="utf-8")
    return target


def _renamed(text: str) -> str:
    lines = text.split("\n")
    start = next(i for i, line in enumerate(lines) if line.startswith(SECTION)) + 1
    end = start
    while end < len(lines) and ENTRY.match(lines[end]) is not None:
        end += 1
    entries = [ENTRY.match(line) for line in lines[start:end]]
    groups: dict[str, str] = {}
    written: list[str] = []
    for index, match in enumerate(reversed(entries)):
        assert match is not None
        group = match.group("group")
        renamed_group = None
        if group is not None:
            renamed_group = groups.setdefault(group, f"renamed-seats-{len(groups) + 1}")
        key = f"seat-{len(entries) - index:02d}"
        grouped = "" if renamed_group is None else f", group: {renamed_group}"
        written.append(f"{match.group('indent')}key: {key}{grouped}{match.group('rest')}")
    return "\n".join(lines[:start] + written + lines[end:])
