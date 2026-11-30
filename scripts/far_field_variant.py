#!/usr/bin/env python3
"""Write a generated variant of a far-field file: every bearing rotated by a fixed angle.

The rendered far-field check (`clients/3d-spike/scripts/slice/slice_far_field_check.gd`) must take
every expected value from whichever far-field file the slice loads, never from one world's numbers
(RL-e0b I-4). A rotated copy of a shipped file is the cheapest second world that proves it: the same
terrain, water and massing at different bearings, so a check that hard-codes a bearing fails on it.

    python3 scripts/far_field_variant.py <file> <degrees> <out-dir>
    ./mineworld-slice --farfield --far-field-file=<out-dir>/<stem>.yaml

The output keeps the input's file name (a far-field file's scope must equal its stem).

    python3 scripts/far_field_variant.py <file> 0 <pack>/far_field --world=<key>

writes the same far field for another world drawn on the same street, as `<key>.yaml` with its scope
that world and its `datum_source` naming the file it was copied from (Market Town on Social Café's
street, S14 16f-d2): data, so the client keeps no list of which world borrows whose far field.

    python3 scripts/far_field_variant.py <file> 0 presentation/settings/<setting> --setting=<setting>

writes a *setting* (`docs/decisions/ARC-375.md`, MODULE_SPEC §6.1.1 "Settings"): the reviewed far field of a
world, reusable by any world that chooses it, as `2d.yaml` or `3d.yaml` (by the file's sections). It differs
from its source in exactly three ways, which `tools/cli/tests/far_field_settings.rs` holds: the scope is the
placeholder `{world}`; every slot is `unplaced` (a source's filled slots name its own places, refused in a world
that is not a town, and would keep a hole in another world's massing ring); every citation (`source`,
`datum_source`, `visibility_source`) ends `; setting <setting>`. No bearing turns: the degrees must be 0.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path


def _turn(value: float, degrees: float) -> float:
    turned = (value + degrees) % 360.0
    return int(turned) if float(turned).is_integer() else turned


def _sector(sector: dict, degrees: float) -> None:
    sector["from_deg"] = _turn(sector["from_deg"], degrees)
    sector["to_deg"] = _turn(sector["to_deg"], degrees)


def rotate(data: dict, degrees: float) -> dict:
    for body in data.get("water", []):
        _sector(body["sector"], degrees)
    for band in data.get("terrain_silhouettes", []) or []:
        _sector(band["sector"], degrees)
        for point in band["profile"]:
            point["bearing_deg"] = _turn(point["bearing_deg"], degrees)
    skyline = data.get("skyline") or {}
    for sector in skyline.get("sectors", []):
        _sector(sector["sector"], degrees)
    for slot in (skyline.get("slots") or {}).values():
        if "bearing_deg" in slot:
            slot["bearing_deg"] = _turn(slot["bearing_deg"], degrees)
    return data


def rescope(data: dict, world: str, source_name: str) -> dict:
    """The same far field presented for another world: its scope is that world, and its datum says
    whose far field it was copied from (presentation data, S14 16f-d2, finding F-d1-8)."""
    data["scope"] = {"world": world}
    note = f"copied from {source_name}'s far field, the street {world} is drawn on (S14 16f-d2)"
    data["datum_source"] = f"{note}; {data.get('datum_source', '')}".rstrip("; ")
    return data


#: The placeholder scope of a setting; `mineworld far-field` replaces it with the world's id.
SETTING_SCOPE = "{world}"

#: The keys whose strings are citations (MODULE_SPEC §6.1.1).
CITATIONS = ("source", "datum_source", "visibility_source")


def _cite(node: object, note: str) -> None:
    if isinstance(node, dict):
        for key, value in node.items():
            if key in CITATIONS and isinstance(value, str):
                node[key] = f"{value}{note}"
            else:
                _cite(value, note)
    elif isinstance(node, list):
        for item in node:
            _cite(item, note)


def as_setting(data: dict, setting: str) -> dict:
    """A world's reviewed far field as the setting `setting` (ARC-375): placeholder scope, every slot
    unplaced, every citation noted."""
    data["scope"] = {"world": SETTING_SCOPE}
    skyline = data.get("skyline")
    if skyline is not None:
        skyline["slots"] = {name: {"state": "unplaced"} for name in skyline["slots"]}
    _cite(data, f"; setting {setting}")
    return data


def main(argv: list[str]) -> int:
    flags = ("--world=", "--setting=")
    args = [a for a in argv[1:] if not a.startswith(flags)]
    worlds = [a.removeprefix("--world=") for a in argv[1:] if a.startswith("--world=")]
    settings = [a.removeprefix("--setting=") for a in argv[1:] if a.startswith("--setting=")]
    if len(args) != 3 or len(worlds) + len(settings) > 1:
        print(__doc__.strip().splitlines()[0], file=sys.stderr)
        print(
            "usage: far_field_variant.py <file> <degrees> <out-dir> [--world=<key> | --setting=<setting>]",
            file=sys.stderr,
        )
        return 2
    source = Path(args[0])
    degrees = float(args[1])
    out_dir = Path(args[2])
    if settings and degrees != 0:
        print("a setting is its source unturned: the degrees must be 0", file=sys.stderr)
        return 2
    data = rotate(json.loads(source.read_text(encoding="utf-8")), degrees)
    name = source.name
    if worlds:
        data = rescope(data, worlds[0], source.stem)
        name = f"{worlds[0]}.yaml"
    if settings:
        data = as_setting(data, settings[0])
        name = "2d.yaml" if "surround" in data else "3d.yaml"
    out_dir.mkdir(parents=True, exist_ok=True)
    out = out_dir / name
    out.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if settings:
        print(f"{out}: the setting {settings[0]} from {source}")
    else:
        print(f"{out}: every bearing of {source} turned by {degrees:g} degrees")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
