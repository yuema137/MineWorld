"""Where a trial bundle comes from when it is not built here: one release-workflow dry run (PR TB, design
`.structured-coding/plans/mvp0/pr-mvp0b-trial-bundle.md` §3.2).

`scripts/trial_bundle.py --from-run RUN_ID` uses this module to
1. read the run through `gh` and refuse it unless it is a completed dry run of main's `release.yml` whose required
   jobs all succeeded (and whose head is `--rev`, or an ancestor of `origin/main`);
2. record each target's smoke per mode from the jobs' own steps, because on a dry run the 2D + 3D step is
   `continue-on-error` and its job can succeed after it failed (red team C1);
3. download each target's artifact (`MineWorld-<target>`), check the archive against its `.sha256`, and list its
   members without extracting any, recomputing `BUNDLE.toml`'s `files_sha256` as `package.py file_digest` would.

Links in an archive (N1 of the #842 review) are digested as `file_digest` sees them when they end at a regular
file of the archive. A link to a **folder** (such as a framework's `Versions/Current -> A`) is refused, which
fails closed: `file_digest`'s `rglob` would follow it, and this listing does not reproduce that walk. The
release recipe (`package.py write_archive`) writes regular files only, so a real archive holds no link. The
manifest records each target's link count.

Every external command goes through a `Runner` (a function from argv to (exit code, standard output)), so the
self-test plants `gh` and `git` answers. Standard library only (macOS's python3 is 3.9).
"""

from __future__ import annotations

import hashlib
import json
import re
import tarfile
import zipfile
from pathlib import Path, PurePosixPath
from typing import Callable, Dict, List, Optional, Tuple

WORKFLOW = ".github/workflows/release.yml"
DRY_EVENTS = ("workflow_dispatch", "push")  # push only to release-dry-run/**; a tag push is a release
RETENTION_DAYS = 7  # release.yml: `retention` is 7 on a dry run
TARGETS = ("macos-universal", "linux-x86_64", "linux-arm64", "windows-x86_64")
# The jobs that built and smoke-tested each target (release.yml job names).
BUILD_JOBS = {"macos-universal": ("bundle (macos-universal)",),
              "linux-x86_64": ("bundle (linux-x86_64)",),
              "linux-arm64": ("server (linux-arm64)", "bundle (linux-arm64)"),
              "windows-x86_64": ("bundle (windows-x86_64)",)}
SMOKE_LEGS = {"macos-universal": ("macos-26", "macos-15"), "linux-x86_64": ("ubuntu-24.04",),
              "linux-arm64": ("ubuntu-24.04-arm",), "windows-x86_64": ("windows-2025",)}
STEP_2D_3D = "Steps 2, 4-6: the launcher with the 2D and the 3D client"
STEP_BOTH = "Steps 4+5, 6: the launcher with both clients"

Runner = Callable[[List[str]], Tuple[int, str]]


class Refused(Exception):
    """A run, an artifact or an archive this trial must not use; the message names the failed condition."""


# ----------------------------------------------------------------------------------------------- the run

def run_facts(run_id: str, run: Runner) -> dict:
    """The run's REST record (path, event, head, branch, status) and its jobs with their steps."""
    code, text = run(["gh", "api", f"repos/{{owner}}/{{repo}}/actions/runs/{run_id}"])
    if code != 0:
        raise Refused(f"gh api could not read run {run_id} (is `gh auth status` logged in?): {text.strip()[:200]}")
    record = json.loads(text)
    code, text = run(["gh", "run", "view", run_id, "--json", "jobs"])
    if code != 0:
        raise Refused(f"gh run view {run_id} --json jobs failed: {text.strip()[:200]}")
    record["jobs"] = json.loads(text)["jobs"]
    return record


def is_ancestor(sha: str, of: str, run: Runner) -> bool:
    return run(["git", "merge-base", "--is-ancestor", sha, of])[0] == 0


def blob(commit: str, run: Runner) -> Optional[str]:
    code, text = run(["git", "rev-parse", "--verify", "--quiet", f"{commit}:{WORKFLOW}"])
    return text.strip() if code == 0 and text.strip() else None


def check_run(facts: dict, targets: List[str], rev_sha: Optional[str], run: Runner,
              main: str = "origin/main") -> dict:
    """Refuses a run this trial must not use (I-TB-3); returns what the manifest records of it."""
    if facts.get("path") != WORKFLOW:
        raise Refused(f"run {facts.get('id')} is of {facts.get('path')!r}, not {WORKFLOW}")
    event, branch = facts.get("event"), facts.get("head_branch") or ""
    if event not in DRY_EVENTS or (event == "push" and not branch.startswith("release-dry-run/")):
        raise Refused(f"run {facts.get('id')} is a {event} of {branch!r}: only a dispatch dry run or a push to "
                      "release-dry-run/** is a trial source; a tag run is a release")
    if facts.get("status") != "completed":
        raise Refused(f"run {facts.get('id')} is {facts.get('status')}, not completed")
    head = facts.get("head_sha", "")
    if run(["git", "cat-file", "-e", f"{head}^{{commit}}"])[0] != 0:
        raise Refused(f"the run's head {head} is not in this checkout; run `git fetch origin` first")
    if rev_sha is not None:
        if head != rev_sha:
            raise Refused(f"the run's head {head} is not --rev {rev_sha}")
        reference = rev_sha
    else:
        if not is_ancestor(head, main, run):
            raise Refused(f"the run's head {head} is not an ancestor of {main} (give --rev to name it)")
        reference = main
    ran, expected = blob(head, run), blob(reference, run)
    if ran is None or ran != expected:
        raise Refused(f"{WORKFLOW} at the run's head ({ran}) is not the one at {reference} ({expected}); "
                      "an older run is refused once main changes the workflow: give --rev <its head> to use it")
    jobs = {j["name"]: j for j in facts.get("jobs", [])}
    required = ["verify-tag"] + [n for t in targets for n in BUILD_JOBS[t]] + \
               [f"smoke ({leg})" for t in targets for leg in SMOKE_LEGS[t]]
    failed = [f"{n}: {jobs[n].get('conclusion') if n in jobs else 'absent'}" for n in required
              if n not in jobs or jobs[n].get("conclusion") != "success"]
    if failed:
        raise Refused("required jobs did not succeed: " + "; ".join(failed))
    return {"id": facts.get("id"), "url": facts.get("html_url"), "event": event, "head_branch": branch,
            "head_sha": head, "conclusion": facts.get("conclusion"), "created": facts.get("created_at"),
            "jobs": [{"name": j["name"], "conclusion": j.get("conclusion")} for j in facts.get("jobs", [])],
            "release_yml_blob": ran, "provenance": {"reference": reference, "workflow_matches": True,
                                                    "ancestor_of": None if rev_sha else main}}


PRODUCTS = {"2d": "MineWorld 2D", "3d": "MineWorld 3D", "both": "MineWorld 2D + 3D"}
SMOKE_LINE = re.compile(r"^\[smoke\] step (\S+) (PASS|FAIL|NOT RUN): (.*?)\r?$", re.M)


def smoke_pairs(text: str) -> Dict[str, Optional[str]]:
    """Each mode's result in `package.py smoke` output: `pass` only when its entry-point step and the clean exit
    after it both passed, `fail` when either line is there but not both PASS, None when neither is."""
    found: Dict[str, Optional[str]] = {}
    for mode, product in PRODUCTS.items():
        ran = [verdict for _n, verdict, what in SMOKE_LINE.findall(text)
               if f"--smoke={mode}," in what or what.startswith(f"clean exit after {product!r}")]
        found[mode] = None if not ran else "pass" if len(ran) == 2 and all(v == "PASS" for v in ran) else "fail"
    return found


def smoke_log(run_id: str, leg: str, into: Path, run: Runner) -> Optional[str]:
    """`release-smoke-<leg>.log` from the leg's `release-ac8-<leg>` artifact (uploaded `if: always()`), or None
    when it cannot be had."""
    folder = into / leg
    folder.mkdir(parents=True, exist_ok=True)
    code, _text = run(["gh", "run", "download", run_id, "--name", f"release-ac8-{leg}", "--dir", str(folder)])
    log = folder / f"release-smoke-{leg}.log"
    return log.read_text(encoding="utf-8", errors="replace") if code == 0 and log.is_file() else None


def ci_smoke(facts: dict, target: str, logs: Dict[str, Optional[str]]) -> Dict[str, str]:
    """Each mode's CI verdict for `target`. A mode is `ci` only when, on every leg, its step's own conclusion is
    `success` **and** that leg's smoke log shows the mode's step and clean exit PASS (red team #842 C1: the
    verdict must not rest on how the jobs API reports a `continue-on-error` step). A failed step or a FAIL in the
    log is `ci-failed`; a missing step or a log without the mode is `not-run` (I-TB-4)."""
    jobs = {j["name"]: j for j in facts.get("jobs", [])}

    def verdict(step_name: str, mode: str) -> str:
        results = []
        for leg in SMOKE_LEGS[target]:
            steps = {s["name"]: s.get("conclusion") for s in jobs.get(f"smoke ({leg})", {}).get("steps", [])}
            in_log = smoke_pairs(logs.get(leg) or "")[mode]
            if steps.get(step_name) == "failure" or in_log == "fail":
                results.append("ci-failed")
            elif steps.get(step_name) == "success" and in_log == "pass":
                results.append("ci")
            else:
                results.append("not-run")
        for outcome in ("ci-failed", "not-run"):
            if outcome in results:
                return outcome
        return "ci"

    return {"2d": verdict(STEP_2D_3D, "2d"), "3d": verdict(STEP_2D_3D, "3d"), "both": verdict(STEP_BOTH, "both")}


def step_conclusions(facts: dict, target: str) -> Dict[str, Dict[str, Optional[str]]]:
    """What the jobs API reported for each leg's two smoke steps, recorded beside the log verdict (option a)."""
    jobs = {j["name"]: j for j in facts.get("jobs", [])}
    return {leg: {s["name"]: s.get("conclusion") for s in jobs.get(f"smoke ({leg})", {}).get("steps", [])
                  if s["name"] in (STEP_2D_3D, STEP_BOTH)} for leg in SMOKE_LEGS[target]}


def draft_release(run_id: str, run: Runner) -> str:
    """`none` when no release `test-<run id>` exists (N6 b); otherwise what gh reported."""
    code, text = run(["gh", "release", "view", f"test-{run_id}", "--json", "tagName,isDraft"])
    if code != 0 and "not found" in text.lower():
        return "none"
    return text.strip()[:200] or f"gh exit {code}"


# --------------------------------------------------------------------------------------------- artifacts

def download(run_id: str, target: str, into: Path, run: Runner) -> None:
    into.mkdir(parents=True, exist_ok=True)
    code, text = run(["gh", "run", "download", run_id, "--name", f"MineWorld-{target}", "--dir", str(into)])
    if code != 0:
        raise Refused(f"gh run download of MineWorld-{target} failed (a dry run keeps artifacts {RETENTION_DAYS} "
                      f"days; dispatch it again if they expired): {text.strip()[:200]}")


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def archive_in(folder: Path, target: str) -> Path:
    """The one `MineWorld-<version>-<target>.<zip|tar.gz>` of an artifact, checked against its `.sha256`."""
    kind = "tar.gz" if target.startswith("linux") else "zip"
    found = sorted(folder.glob(f"MineWorld-*-{target}.{kind}"))
    if len(found) != 1:
        raise Refused(f"{folder}: expected one MineWorld-*-{target}.{kind}, found {[p.name for p in found]}")
    archive, sums = found[0], found[0].with_name(found[0].name + ".sha256")
    if not sums.is_file():
        raise Refused(f"{archive.name} has no {sums.name}")
    lines = dict((name, digest.lower()) for digest, name in
                 re.findall(r"^([0-9a-fA-F]{64}) [ *](.+?)\r?$", sums.read_text(encoding="utf-8"), re.M))
    if lines.get(archive.name) != sha256_file(archive):
        raise Refused(f"{archive.name} does not match its SHA-256 in {sums.name}")
    return archive


def _member_path(name: str) -> PurePosixPath:
    path = PurePosixPath(name)
    if name.startswith("/") or re.match(r"^[A-Za-z]:", name) or ".." in path.parts or "\\" in name:
        raise Refused(f"archive member {name!r} is absolute or leaves the archive")
    return path


def _resolve(links: Dict[str, str], regular: Dict[str, object], start: str) -> str:
    """The regular member a link chain ends at, inside the top folder; refuses an escape, a miss or a cycle."""
    seen, current = set(), start
    while current in links:
        if current in seen:
            raise Refused(f"archive link {start!r} forms a cycle")
        seen.add(current)
        target, base = links[current], PurePosixPath(current).parent
        if target.startswith("hard:"):  # a tar hard link names its member from the archive's root
            joined = PurePosixPath(target[len("hard:"):])
        else:
            if target.startswith("/"):
                raise Refused(f"archive link {current!r} points at the absolute path {target!r}")
            parts: List[str] = []
            for part in (base / target).parts:
                if part == "..":
                    if not parts:
                        raise Refused(f"archive link {current!r} leaves the archive")
                    parts.pop()
                elif part != ".":
                    parts.append(part)
            joined = PurePosixPath(*parts) if parts else PurePosixPath(".")
        # Every member shares the one top folder (checked by `listing`), so a target inside the archive is
        # inside the bundle; one outside the archive was refused above.
        current = joined.as_posix()
    if current not in regular:
        raise Refused(f"archive link {start!r} ends at {current!r}, which is not a file of the archive")
    return current


def _members(archive: Path):
    """(path, kind, link target, reader) for every member; kind is file, dir, link or other."""
    if archive.name.endswith(".zip"):
        with zipfile.ZipFile(archive) as z:
            for info in z.infolist():
                mode = info.external_attr >> 16
                if info.is_dir():
                    yield info.filename.rstrip("/"), "dir", None, None
                elif (mode & 0o170000) == 0o120000:
                    yield info.filename, "link", z.read(info).decode("utf-8"), None
                else:
                    yield info.filename, "file", None, (lambda i=info: z.open(i))
        return
    with tarfile.open(archive, "r:gz") as tar:
        for info in tar:
            if info.isdir():
                yield info.name, "dir", None, None
            elif info.issym():
                yield info.name, "link", info.linkname, None
            elif info.islnk():
                yield info.name, "link", "hard:" + info.linkname, None
            elif info.isfile():
                yield info.name, "file", None, (lambda i=info: tar.extractfile(i))
            else:
                yield info.name, "other", None, None


def listing(archive: Path, windows: bool) -> dict:
    """Every file of the bundle in `archive` (top folder removed) with its size and SHA-256, read from the
    archive without extracting; and whether `BUNDLE.toml`'s `files_sha256` equals the digest `package.py
    file_digest` computes over the unpacked bundle (sorted as `Path` sorts on the OS that assembled it:
    case-folded on Windows; every file but those named BUNDLE.toml; links followed)."""
    regular: Dict[str, dict] = {}
    links: Dict[str, str] = {}
    bundle_toml = None
    tops = set()
    for name, kind, link, reader in _members(archive):
        path = _member_path(name)
        if not path.parts:
            continue
        tops.add(path.parts[0])
        if kind == "dir":
            continue
        if kind == "other":
            raise Refused(f"archive member {name!r} is neither a file, a folder nor a link")
        if kind == "link":
            links[path.as_posix()] = link
            continue
        digest, size = hashlib.sha256(), 0
        with reader() as handle:
            for block in iter(lambda: handle.read(1 << 20), b""):
                digest.update(block)
                size += len(block)
                if path.as_posix().endswith("/runtime/BUNDLE.toml") and len(path.parts) == 3:
                    bundle_toml = (bundle_toml or b"") + block
        regular[path.as_posix()] = {"bytes": size, "sha256": digest.hexdigest()}
    if len(tops) != 1:
        raise Refused(f"{archive.name}: expected one top folder, found {sorted(tops)}")
    top = tops.pop()
    files = []
    for name, facts in regular.items():
        files.append({"path": name[len(top) + 1:], **facts})
    for name in links:
        resolved = _resolve(links, regular, name)
        files.append({"path": name[len(top) + 1:], **regular[resolved], "link_to": resolved[len(top) + 1:]})

    def key(entry: dict):
        parts = PurePosixPath(entry["path"]).parts
        return tuple(p.lower() for p in parts) if windows else parts
    files.sort(key=key)
    if bundle_toml is None:
        raise Refused(f"{archive.name} holds no {top}/runtime/BUNDLE.toml")
    # package.py writes BUNDLE.toml with the OS's line ends (CRLF on Windows) and reads it back through
    # read_text's universal newlines; the same here.
    text = bundle_toml.decode("utf-8").replace("\r\n", "\n")
    info = dict(re.findall(r'^(\w+) = "(.*)"$', text, re.M))
    lines = "".join(f"{f['sha256']}  {f['path']}\n" for f in files
                    if PurePosixPath(f["path"]).name != "BUNDLE.toml")
    computed = hashlib.sha256(lines.encode()).hexdigest()
    return {"top": top, "files": files, "version": info.get("version"), "target": info.get("target"),
            "files_sha256": info.get("files_sha256"), "computed_sha256": computed,
            "digest_ok": computed == info.get("files_sha256"), "links": len(links)}
