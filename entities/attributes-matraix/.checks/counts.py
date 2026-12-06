"""One line per person of `<binary> attributes resolve <world> --packs entities --json`: the number of resolved
values by namespace, and how many of them were sampled (AC-h1-2, AC-h1-3; the S30-h design §8).

    python3 -I entities/attributes-matraix/.checks/counts.py <binary> <world>

A declared check of the pack's `.optional.yaml`; `check_optional_packs.py run` replaces `mineworld` by the
binary and compares this output with an expected file, byte for byte (LF on every platform).
"""

from __future__ import annotations

import json
import subprocess
import sys


def main(arguments: list[str]) -> int:
    if len(arguments) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    binary, world = arguments
    done = subprocess.run(
        [binary, "attributes", "resolve", world, "--packs", "entities", "--json"],
        capture_output=True,
        check=False,
    )
    if done.returncode != 0:
        sys.stderr.write(
            done.stdout.decode(errors="replace") + done.stderr.decode(errors="replace")
        )
        return 1
    lines = []
    for person, record in sorted(json.loads(done.stdout)["people"].items()):
        by_namespace: dict[str, int] = {}
        sampled = 0
        for attribute, value in record["values"].items():
            namespace = attribute.split(".", 1)[0]
            by_namespace[namespace] = by_namespace.get(namespace, 0) + 1
            sampled += (
                isinstance(value["origin"], dict) and "sampled" in value["origin"]
            )
        counts = " ".join(
            f"{namespace} {count}" for namespace, count in sorted(by_namespace.items())
        )
        lines.append(f"{person}: {counts}; sampled {sampled}\n")
    sys.stdout.buffer.write("".join(lines).encode())
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
