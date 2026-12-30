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
    python3 scripts/ci_cast_lfs.py checkout --cache-hit true|false [--from cache|artifact] [--bodies ID,ID]
    python3 scripts/ci_cast_lfs.py --self-test

`checkout` (the seat gate, S34-f X-34f-2; operator ruling 2026-12-06; `.github/actions/cast-lfs`): every cast
`.bin` and `.png` from the restored `.git/lfs/objects` (`git lfs checkout`, no network), pulling only what the
objects lacked; it prints the bytes downloaded (the job summary carries them) and exits 1 if any file is still a
pointer, or if any file's SHA-256 is not the one its pointer names (`git lfs ls-files --long`; #765 review N1: `git
lfs checkout` does not re-hash, so a truncated or corrupt cache entry or artifact would otherwise feed a wrong body
to the seat gate). `--from` names where the objects came from, for the summary line. `--bodies` checks out those
bodies alone, and so pulls no other on a miss (a job whose checks need one real body; #720).
"""

from __future__ import annotations

import argparse
import hashlib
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


def cast_files(root: Path, bodies: list[str] | None = None) -> list[str]:
    """Every cast `.bin` and `.png`, or those of `bodies`: the LFS files a built body needs (#720's A/B: a body with
    `.png` pointers is not built)."""
    return sorted(p.relative_to(root).as_posix() for body in (bodies or ["*"]) for kind in ("bin", "png")
                  for p in (root / CLIENT_CAST).glob(f"{body}/*.{kind}"))


def objects_bytes(root: Path) -> int:
    objects = root / ".git" / "lfs" / "objects"
    return sum(p.stat().st_size for p in objects.rglob("*") if p.is_file()) if objects.is_dir() else 0


LS_LONG = re.compile(r"^([0-9a-f]{64}) [*-] (.+)$")


def pointer_oids(listing: str) -> dict[str, str]:
    """`path -> sha256` from `git lfs ls-files --long` (lines `<oid> <*|-> <path>`)."""
    return {m.group(2): m.group(1) for m in map(LS_LONG.match, listing.splitlines()) if m}


def mismatched(root: Path, paths: list[str], oids: dict[str, str]) -> list[str]:
    """The cast files whose bytes do not hash to their pointer's oid, or that no pointer names (fail closed)."""
    bad = []
    for name in paths:
        digest = hashlib.sha256((root / name).read_bytes()).hexdigest()
        if oids.get(name) != digest:
            bad.append(name)
    return bad


def checkout(cache_hit: bool, root: Path = ROOT, git: list[str] | None = None,
             source: str = "cache", bodies: list[str] | None = None) -> tuple[int, str]:
    """The seat gate's cast (operator ruling 2026-12-06): the cast's files from the restored objects, pulling only
    what they did not hold; the bytes downloaded, for the job summary; exit 1 if any file is still a pointer.
    `source`: where the objects came from, `cache` or `artifact` (the run's `cast-lfs-objects`, ARC-154).
    `bodies`: those alone; a name with no files is a failure, never an empty success."""
    git = git or ["git"]
    paths = cast_files(root, bodies)
    absent = [body for body in bodies or [] if not cast_files(root, [body])]
    if absent or not paths:
        return 1, f"cast LFS: FAIL: no cast files for {', '.join(absent) or 'any body'}"
    before = objects_bytes(root)
    if cache_hit:
        wanted = [f"{CLIENT_CAST}/{body}" for body in bodies] if bodies else [CLIENT_CAST]
        subprocess.run([*git, "lfs", "checkout", *wanted], cwd=root, check=True)
    missing = still_pointers(root, paths)
    if missing:
        print(f"ci_cast_lfs: {f'{source} miss' if not cache_hit else f'the {source} objects lacked some'}: pulling "
              f"{len(missing)} cast files through Git LFS", flush=True)
        subprocess.run([*git, "lfs", "pull", "--include", ",".join(missing)], cwd=root, check=True)
    downloaded = objects_bytes(root) - before
    still = still_pointers(root, paths)
    listing = subprocess.run([*git, "lfs", "ls-files", "--long", "--include", CLIENT_CAST], cwd=root,
                             capture_output=True, text=True, check=True).stdout
    corrupt = [] if still else mismatched(root, paths, pointer_oids(listing))
    line = (f"cast LFS: {source} {'hit' if cache_hit else 'miss'}; {len(paths)} files; downloaded "
            f"{downloaded / 1048576:.1f} MB" + (f"; FAIL: still pointers: {', '.join(still)}" if still else "")
            + (f"; FAIL: not the bytes their pointer names: {', '.join(corrupt)}" if corrupt else ""))
    return (1 if still or corrupt else 0), line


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
        # checkout: a git that does nothing (no network): real files pass with 0 MB downloaded; a file still a
        # pointer afterwards fails, by name.
        # The stub git does nothing, except answer `lfs ls-files --long` from `listing.txt` (the pointers' oids).
        stub = root / "gitstub.py"
        stub.write_text("import sys, pathlib\n"
                        "if 'ls-files' in sys.argv:\n"
                        "    print(pathlib.Path('listing.txt').read_text(), end='')\n", encoding="utf-8")
        noop = [sys.executable, str(stub)]
        cast = root / CLIENT_CAST / "alba-ferreira"
        cast.mkdir(parents=True)
        (cast / "alba-ferreira.bin").write_bytes(b"\x00real")
        (cast / "alba-ferreira_base_color.png").write_bytes(b"\x89PNGreal")
        rel = [f"{CLIENT_CAST}/alba-ferreira/alba-ferreira.bin", f"{CLIENT_CAST}/alba-ferreira/alba-ferreira_base_color.png"]
        listing = "".join(f"{hashlib.sha256((root / name).read_bytes()).hexdigest()} * {name}\n" for name in rel)
        (root / "listing.txt").write_text(listing, encoding="utf-8")
        code, line = checkout(True, root, noop)
        if code != 0 or "cache hit; 2 files; downloaded 0.0 MB" not in line:
            print(f"self-test: checkout of real files: {code} {line}")
            return 1
        code, line = checkout(True, root, noop, source="artifact")
        if code != 0 or "cast LFS: artifact hit; 2 files; downloaded 0.0 MB" not in line:
            print(f"self-test: checkout from the run's artifact: {code} {line}")
            return 1
        # #720: one body alone, whatever state the others are in; a body with no files fails.
        other = root / CLIENT_CAST / "wes-calloway"
        other.mkdir()
        (other / "wes-calloway.bin").write_bytes(POINTER + b"v1\n")
        code, line = checkout(True, root, noop, bodies=["alba-ferreira"])
        if code != 0 or "cache hit; 2 files" not in line:
            print(f"self-test: checkout of one body: {code} {line}")
            return 1
        code, line = checkout(True, root, noop, bodies=["alba-ferreira", "nobody"])
        if code != 1 or "no cast files for nobody" not in line:
            print(f"self-test: a body with no files passed: {code} {line}")
            return 1
        (other / "wes-calloway.bin").unlink()
        if main(["checkout", "--cache-hit", "true", "--from", "elsewhere"]) != 2:
            print("self-test: an unknown --from was accepted")
            return 1
        # #765 review N1: a truncated object (bytes that do not hash to the pointer's oid) fails by name, and so does
        # a file no pointer names.
        (cast / "alba-ferreira.bin").write_bytes(b"\x00re")
        code, line = checkout(True, root, noop, source="artifact")
        if code != 1 or "FAIL: not the bytes their pointer names" not in line or "alba-ferreira.bin" not in line:
            print(f"self-test: a truncated object passed: {code} {line}")
            return 1
        (cast / "alba-ferreira.bin").write_bytes(b"\x00real")
        (root / "listing.txt").write_text(listing.splitlines(keepends=True)[1], encoding="utf-8")
        code, line = checkout(True, root, noop)
        if code != 1 or "alba-ferreira.bin" not in line:
            print(f"self-test: a file no pointer names passed: {code} {line}")
            return 1
        (root / "listing.txt").write_text(listing, encoding="utf-8")
        (cast / "alba-ferreira_base_color.png").write_bytes(POINTER + b"v1\n")
        code, line = checkout(False, root, noop)
        if code != 1 or "cache miss" not in line or "FAIL: still pointers" not in line or "base_color.png" not in line:
            print(f"self-test: checkout leaving a pointer: {code} {line}")
            return 1
    if bad:
        return 1
    print(f"self-test: {len(cases) + 1} cases, all as expected")
    return 0


def main(argv: list[str]) -> int:
    if argv[:1] == ["checkout"]:
        parser = argparse.ArgumentParser(prog="ci_cast_lfs.py checkout")
        parser.add_argument("--cache-hit", required=True, choices=("true", "false", ""))
        parser.add_argument("--from", dest="source", default="cache", choices=("cache", "artifact"))
        parser.add_argument("--bodies", default="", help="comma-separated; empty: every body")
        try:
            args = parser.parse_args(argv[1:])
        except SystemExit:
            return 2
        code, line = checkout(args.cache_hit == "true", source=args.source,
                              bodies=[body for body in args.bodies.split(",") if body] or None)
        print(line, flush=True)
        if os.environ.get("GITHUB_STEP_SUMMARY"):
            with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as summary:
                summary.write(f"- {line}\n")
        return code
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
