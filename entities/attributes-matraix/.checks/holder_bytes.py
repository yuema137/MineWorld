"""The holder's own attribute block per person, at its largest: every value `resolve` draws is stated in a scratch
copy of the world, then `show --json`'s holder entries are serialised compactly as the disclosed payload. Exit 1
when any block exceeds the bound (the operator's ruling on F-h1-2: 16 KiB, English-only rendering; R-S30-3's
per-seat cap owns the per-locale case).

    python3 -I entities/attributes-matraix/.checks/holder_bytes.py <binary> <world>

A declared check of the pack's `.optional.yaml`; its output, the bytes and entries per person, is compared with
an expected file so any growth shows up in review.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

BOUND = 16 * 1024
# The payload envelope's schema is the renderer's own constant, read from its source so a schema bump cannot leave
# this check measuring a stale envelope (`show --json` lists the entries without the envelope).
RENDER = (
    Path(__file__).resolve().parents[3]
    / "authoring"
    / "attributes"
    / "src"
    / "render.rs"
)


def schema() -> int:
    found = re.findall(
        r"^pub const SCHEMA: u32 = (\d+);$",
        RENDER.read_text(encoding="utf-8"),
        re.MULTILINE,
    )
    if len(found) != 1:
        raise SystemExit(f"holder_bytes: no single `pub const SCHEMA` in {RENDER}")
    return int(found[0])


def run(binary: str, *arguments: str) -> bytes:
    done = subprocess.run([binary, *arguments], capture_output=True, check=False)
    if done.returncode != 0:
        sys.stderr.write(
            done.stdout.decode(errors="replace") + done.stderr.decode(errors="replace")
        )
        raise SystemExit(1)
    return done.stdout


def literal(value: dict) -> str:
    """A resolved value as a person-file scalar."""
    kind, item = next((key, item) for key, item in value.items() if key != "rank")
    if kind == "set":
        return "[" + ", ".join(item) + "]"
    if kind == "instant":
        return str(item)
    return json.dumps(item)


def without_attributes(text: str) -> list[str]:
    """The person file's lines minus its top-level `attributes:` block (that key's line and the indented lines
    under it); every other section, nested or not, is kept as written. A flow-style `attributes: {...}` is
    refused rather than guessed at."""
    kept, inside = [], False
    for line in text.splitlines():
        if inside and (line.startswith((" ", "\t")) or not line.strip()):
            continue
        inside = False
        if line.startswith("attributes:"):
            if line.split(":", 1)[1].strip():
                raise SystemExit(
                    f"holder_bytes: a flow-style attributes line is not handled: {line!r}"
                )
            inside = True
            continue
        kept.append(line)
    return kept


def state_everything(world: Path, resolved: dict) -> None:
    for person, record in resolved["people"].items():
        path = world / "people" / f"{person}.yaml"
        lines = [*without_attributes(path.read_text(encoding="utf-8")), "attributes:"]
        lines += [
            f"  {attribute}: {literal(value['value'])}"
            for attribute, value in sorted(record["values"].items())
        ]
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main(arguments: list[str]) -> int:
    if len(arguments) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    binary, source = arguments
    with tempfile.TemporaryDirectory(prefix="mineworld-holder-bytes-") as scratch:
        world = Path(scratch) / Path(source).name
        shutil.copytree(source, world)
        resolved = json.loads(
            run(
                binary,
                "attributes",
                "resolve",
                str(world),
                "--packs",
                "entities",
                "--json",
            )
        )
        state_everything(world, resolved)
        shown = json.loads(
            run(
                binary,
                "attributes",
                "show",
                str(world),
                "--packs",
                "entities",
                "--json",
            )
        )
    lines, over, envelope = [], 0, schema()
    for person in sorted(shown["people"], key=lambda person: person["person"]):
        payload = json.dumps(
            {"schema": envelope, "entries": person["holder"]},
            separators=(",", ":"),
            ensure_ascii=False,
        )
        size = len(payload.encode())
        over += size > BOUND
        lines.append(
            f"{person['person']}: holder {len(person['holder'])} entries, {size} bytes (bound {BOUND})\n"
        )
    sys.stdout.buffer.write("".join(lines).encode())
    return 1 if over else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
