#!/usr/bin/env python3
"""CC-13b with the real bytes in CI: fetch, through Git LFS, the cast `.bin` files a change can reach and run
`scripts/check_cast.py` on them (PIPELINE.md §15.3).

`fast` checks out without Git LFS, so there CC-13b trusts each neck block's recorded tilt only when the `.bin`
pointer names the SHA-256 the record was measured on. This step closes the other half: for every body whose files
the change touches (every body, when the neck check, its reference or the neck measurement changes), it pulls the
real `.bin`, refuses to go on if any is still a pointer, and runs check_cast, which then re-reads each tilt from
the inverse bind matrices.

Only the reachable bodies are pulled, because LFS bandwidth is metered: a change that touches no cast body and no
neck check pulls nothing and says so by name.

Usage:

    python3 scripts/ci_cast_lfs.py --base SHA --head SHA
    python3 scripts/ci_cast_lfs.py --self-test
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLIENT_CAST = "clients/3d-spike/assets/characters/cast"
PACK_CAST = "presentation/mineworld-default/3D/characters/cast"
BODY = re.compile(
    rf"^(?:{re.escape(CLIENT_CAST)}|{re.escape(PACK_CAST)})/([a-z0-9-]+)/"
)
# A change to any of these can move every body's CC-13b verdict on real bytes: the tilt rule and its reference,
# this step, the CharMorph template, and the LFS filter itself. (check_cast.py's other rules and the pipeline's
# measurement do not: a re-measured body's record changes its own character.yaml, which reaches that body.)
EVERY_BODY = (
    "scripts/cast_neck_check.py",
    "scripts/ci_cast_lfs.py",
    "tools/character_pipeline/neck_reference.json",
    "clients/3d-spike/assets/characters/vitruvian/vitruvian.glb",
    ".gitattributes",
)
POINTER = b"version https://git-lfs.github.com/spec/"


def all_bodies(root: Path) -> list[str]:
    return sorted(p.parent.name for p in (root / CLIENT_CAST).glob("*/*.bin"))


def reachable(changed: list[str], bodies: list[str]) -> list[str]:
    """The bodies whose `.bin` the change can reach."""
    if any(path in EVERY_BODY for path in changed):
        return list(bodies)
    hit = {m.group(1) for path in changed if (m := BODY.match(path))}
    return sorted(hit & set(bodies))


def changed_files(base: str, head: str) -> list[str]:
    out = subprocess.run(
        ["git", "diff", "--name-only", f"{base}...{head}"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    return [line for line in out.stdout.splitlines() if line]


def bin_path(body: str) -> str:
    return f"{CLIENT_CAST}/{body}/{body}.bin"


def still_pointers(root: Path, paths: list[str]) -> list[str]:
    """The paths that are still Git LFS pointers (a pull that matched nothing, or a missing object)."""
    return [p for p in paths if (root / p).read_bytes()[: len(POINTER)] == POINTER]


def run(base: str, head: str) -> int:
    chosen = reachable(changed_files(base, head), all_bodies(ROOT))
    if not chosen:
        print(
            "ci_cast_lfs: no cast body and no neck check in this change; nothing pulled, CC-13b ran on pointers in fast"
        )
        return 0
    paths = [bin_path(b) for b in chosen]
    print(
        f"ci_cast_lfs: pulling {len(paths)} .bin through Git LFS: {', '.join(chosen)}"
    )
    subprocess.run(
        ["git", "lfs", "pull", "--include", ",".join(paths)], cwd=ROOT, check=True
    )
    still = still_pointers(ROOT, paths)
    if still:
        print(
            f"ci_cast_lfs: FAIL: still Git LFS pointers after the pull: {', '.join(still)}"
        )
        return 1
    env = {**os.environ, "MINEWORLD_CC13_REAL_BYTES": ",".join(chosen)}
    result = subprocess.run(
        [sys.executable, "scripts/check_cast.py"], cwd=ROOT, check=False, env=env
    )
    print(
        f"ci_cast_lfs: check_cast on the real bytes of {len(chosen)} bodies: exit {result.returncode}"
    )
    return result.returncode


def self_test() -> int:
    bodies = ["alba-ferreira", "wes-calloway"]
    cases = [
        (["docs/README.md"], []),
        ([f"{CLIENT_CAST}/wes-calloway/wes-calloway.gltf"], ["wes-calloway"]),
        ([f"{PACK_CAST}/alba-ferreira/character.yaml"], ["alba-ferreira"]),
        ([f"{PACK_CAST}/nobody/character.yaml"], []),
        (["tools/character_pipeline/neck_reference.json"], bodies),
        (["scripts/cast_neck_check.py", "docs/README.md"], bodies),
        (["scripts/check_cast.py"], []),
        (["tools/character_pipeline/mwcast/neck.py"], []),
        ([".gitattributes"], bodies),
    ]
    bad = [
        (c, want, reachable(c, bodies))
        for c, want in cases
        if reachable(c, bodies) != want
    ]
    for changed, want, got in bad:
        print(f"self-test: {changed}: reached {got}, expected {want}")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "real.bin").write_bytes(b"\x00\x01real bytes")
        (root / "left.bin").write_bytes(
            POINTER + b"v1\noid sha256:" + b"ab" * 32 + b"\nsize 9\n"
        )
        got = still_pointers(root, ["real.bin", "left.bin"])
        if got != ["left.bin"]:
            print(f"self-test: the post-pull guard found {got}, expected ['left.bin']")
            return 1
    if bad:
        return 1
    print(f"self-test: {len(cases) + 1} cases, all as expected")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--base")
    parser.add_argument("--head")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.base or not args.head:
        parser.error("--base and --head are required")
    return run(args.base, args.head)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
