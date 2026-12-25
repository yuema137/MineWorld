"""`scripts/trial_bundle.py --self-test`: the trial's own guarantees (PR TB design §5, C1 cases a–g, C2 cases
a–l), on planted bundles and planted `gh`/`git` answers. No Git, Godot, Cargo, network or GitHub is used.

The planted archives are written by `package.py write_archive` and their `BUNDLE.toml` digest by `package.py
file_digest`, so the archive listing is checked against the real recipe, not a copy of it. Prints one line per
failed guarantee and exits non-zero when any failed.
"""

from __future__ import annotations

import argparse
import json
import shutil
import tarfile
import tempfile
import zipfile
from pathlib import Path

import package
import trial_bundle as tb
import trial_sources as ts

SHA = "abcdef12" * 5
MAIN_BLOB = "1" * 40


def plant_bundle(parent: Path, target: str, extra: dict[str, bytes] | None = None) -> Path:
    """A minimal bundle folder with its three entry points and a true BUNDLE.toml."""
    bundle = parent / f"MineWorld-0.0.0-{target}"
    world = bundle / "runtime" / "worlds" / "market-town"
    world.mkdir(parents=True)
    (world / "world.yaml").write_bytes(b"name: Market Town\n")
    (bundle / "PLAY.txt").write_bytes(b"play\n")
    for _label, product, file, _mode in tb.MODES:
        if target.startswith("macos"):
            (bundle / f"{product}.app" / "Contents" / "MacOS").mkdir(parents=True)
            (bundle / f"{product}.app" / "Contents" / "MacOS" / "launch").write_bytes(b"#!\n")
        elif target.startswith("windows"):
            (bundle / f"{product}.exe").write_bytes(b"MZ")
        else:
            (bundle / file).write_bytes(b"#!\n")
    for rel, data in (extra or {}).items():
        (bundle / rel).parent.mkdir(parents=True, exist_ok=True)
        (bundle / rel).write_bytes(data)
    # A Windows runner writes BUNDLE.toml with CRLF (found in the real run 49156265967), as text mode does there.
    newline = "\r\n" if target.startswith("windows") else "\n"
    (bundle / "runtime" / "BUNDLE.toml").write_bytes(
        f'version = "0.0.0"\ntarget = "{target}"\nfiles_sha256 = "{package.file_digest(bundle)}"\n'
        .replace("\n", newline).encode("utf-8"))
    return bundle


def plant_artifact(root: Path, target: str) -> Path:
    """`MineWorld-<target>` as the release workflow uploads it: the archive and its .sha256."""
    build = root / "build" / target
    bundle = plant_bundle(build, target)
    archive = package.write_archive(bundle, "tar.gz" if target.startswith("linux") else "zip", 315532800)
    folder = root / "artifacts" / target
    folder.mkdir(parents=True)
    shutil.move(str(archive), folder / archive.name)
    digest = ts.sha256_file(folder / archive.name)
    (folder / f"{archive.name}.sha256").write_text(f"{digest}  {archive.name}\n", encoding="utf-8")
    return folder


def run_json(event: str = "workflow_dispatch", branch: str = "main", failed_job: str | None = None,
             failed_step: tuple[str, str] | None = None) -> dict:
    jobs = [{"name": "verify-tag", "conclusion": "success", "steps": []}]
    for target in ts.TARGETS:
        jobs += [{"name": n, "conclusion": "success", "steps": []} for n in ts.BUILD_JOBS[target]]
        for leg in ts.SMOKE_LEGS[target]:
            steps = [{"name": ts.STEP_2D_3D, "conclusion": "success"}, {"name": ts.STEP_BOTH, "conclusion": "success"}]
            if failed_step and failed_step[0] == leg:
                steps = [dict(s, conclusion="failure") if s["name"] == failed_step[1] else s for s in steps]
            jobs.append({"name": f"smoke ({leg})", "conclusion": "success", "steps": steps})
    for job in jobs:
        if job["name"] == failed_job:
            job["conclusion"] = "failure"
    return {"id": 7, "path": ts.WORKFLOW, "event": event, "head_branch": branch, "head_sha": SHA,
            "status": "completed", "conclusion": "success", "created_at": "2099-01-01T00:00:00Z",
            "html_url": "https://example.invalid/run/7", "jobs": jobs}


def smoke_log_text(failed: tuple[str, ...] = ()) -> str:
    """A leg's `release-smoke-<leg>.log` as package.py smoke prints it; modes in `failed` print FAIL."""
    lines = []
    for mode, step in (("2d", "4"), ("3d", "5"), ("both", "4+5")):
        verdict = "FAIL" if mode in failed else "PASS"
        lines += [f"[smoke] step {step} {verdict}: '{ts.PRODUCTS[mode]}' --smoke={mode}, headless, through the launcher",
                  f"[smoke] step 6 PASS: clean exit after '{ts.PRODUCTS[mode]}'"]
    return "\n".join(lines) + "\n"


def planted_runner(root: Path, facts: dict, ancestor: bool = True, blob_at_head: str = MAIN_BLOB,
                   logs: dict[str, str | None] | None = None):
    """Planted `gh` and `git`. `logs` maps a leg to its smoke log text (None: the artifact is missing); a leg not
    named gets an all-PASS log."""
    def run(argv: list[str]) -> tuple[int, str]:
        if argv[:2] == ["gh", "api"]:
            return 0, json.dumps({k: v for k, v in facts.items() if k != "jobs"})
        if argv[:3] == ["gh", "run", "view"]:
            return 0, json.dumps({"jobs": facts["jobs"]})
        if argv[:3] == ["gh", "run", "download"] and argv[argv.index("--name") + 1].startswith("release-ac8-"):
            leg = argv[argv.index("--name") + 1][len("release-ac8-"):]
            text = (logs or {}).get(leg, smoke_log_text())
            if text is None:
                return 1, "no artifact matches"
            (Path(argv[argv.index("--dir") + 1]) / f"release-smoke-{leg}.log").write_text(text, encoding="utf-8")
            return 0, ""
        if argv[:3] == ["gh", "run", "download"]:
            target = argv[argv.index("--name") + 1][len("MineWorld-"):]
            for file in (root / "artifacts" / target).iterdir():
                shutil.copy2(file, Path(argv[argv.index("--dir") + 1]) / file.name)
            return 0, ""
        if argv[:3] == ["gh", "release", "view"]:
            return 1, "release not found"
        if argv[:3] == ["git", "cat-file", "-e"]:
            return 0, ""
        if argv[:2] == ["git", "merge-base"]:
            return (0 if ancestor else 1), ""
        if argv[:2] == ["git", "rev-parse"]:
            return 0, (blob_at_head if argv[-1].startswith(SHA) else MAIN_BLOB) + "\n"
        if argv[:2] == ["git", "log"]:
            return 0, "a subject\n"
        return 127, f"unplanted command {argv}"
    return run


def args_for(**given) -> argparse.Namespace:
    base = {"from_run": "7", "targets": None, "keep_download": False, "smoke": False}
    base.update(given)
    return argparse.Namespace(**base)


def refused(call) -> str | None:
    try:
        call()
    except (ts.Refused, tb.Failure) as error:
        return str(error)
    return None


def layout_cases(root: Path, problems: list[str]) -> None:
    """C1 (a)–(g)."""
    recorder = tb.Recorder(root / "logs")
    recorder.run("stub-pass", [tb.sys.executable, "-c", "pass"], cwd=root)
    try:
        recorder.run("stub-fail", [tb.sys.executable, "-c", "raise SystemExit(3)"], cwd=root)
        problems.append("a failing step did not stop the build")
    except tb.Failure:
        pass

    # (a) the bundle is not touched; (d) totals; (e) no absolute path.
    folder = root / "macos-universal"
    bundle = plant_bundle(folder / "bundle", "macos-universal")
    before = {p.relative_to(bundle).as_posix(): ts.sha256_file(p) for p in bundle.rglob("*") if p.is_file()}
    files = tb.files_of(bundle)
    entry = {"files": files, "bundle_files": len(files), "bundle_bytes": sum(int(f["bytes"]) for f in files),
             "smoke": {"2d": "local", "3d": "local", "both": "local"}}
    found = tb.finish_target(folder, "macos-universal", bundle.name, SHA, "a subject", entry, None)
    after = {p.relative_to(bundle).as_posix(): ts.sha256_file(p) for p in bundle.rglob("*") if p.is_file()}
    if before != after:
        problems.append(f"(a) finishing a target changed its bundle: {sorted(set(after) ^ set(before)) or 'content'}")
    if package.file_digest(bundle) != package.read_bundle_toml(bundle / "runtime")["files_sha256"]:
        problems.append("(a) the bundle's BUNDLE.toml no longer matches after the trial overlay")
    if found:
        problems.append(f"(a) a clean local target reported problems: {found}")
    written = json.loads((folder / "manifest.json").read_text(encoding="utf-8"))
    if written["bundle_files"] != len(written["files"]) or \
            written["bundle_bytes"] != sum(int(f["bytes"]) for f in written["files"]):
        problems.append("(d) the target manifest's totals disagree with its file list")
    for name in ("START-HERE.txt", "manifest.json"):
        if str(root) in (folder / name).read_text(encoding="utf-8"):
            problems.append(f"(e) {name} names an absolute path")

    # (b) the profile.
    worlds = tb.profile_worlds((folder / tb.PROFILE).read_text(encoding="utf-8"))
    if worlds != {mode: "market-town" for *_x, mode in tb.MODES}:
        problems.append(f"(b) the profile does not put every mode, and only that, in Market Town: {worlds}")

    # (c) the start lines of every target, relative, after the cd step; CRLF exactly on Windows.
    smoke = {"2d": "ci", "3d": "ci", "both": "ci"}
    for target in ts.TARGETS:
        name = f"MineWorld-0.0.0-{target}"
        raw = tb.start_here(target, name, SHA, "s", f"{name}.zip", smoke, "written")
        crlf = "\r\n" in raw
        if crlf != target.startswith("windows") or (crlf and "\n" in raw.replace("\r\n", "")):
            problems.append(f"(c) {target}: line ends are {'CRLF' if crlf else 'LF'}")
        text = raw.replace("\r\n", "\n").splitlines()
        expected = {
            "macos-universal": [f"open -n 'bundle/{name}/{p}.app' --args --user-dir=\"$PWD/trial-data\""
                                for _l, p, _f, _m in tb.MODES],
            "windows-x86_64": [f"& '.\\bundle\\{name}\\{p}.exe' \"--user-dir=$PWD\\trial-data\""
                               for _l, p, _f, _m in tb.MODES],
        }.get(target, [f"./bundle/{name}/{f} --user-dir=\"$PWD/trial-data\"" for _l, _p, f, _m in tb.MODES])
        starts = [line.strip() for line in text if "--user-dir=" in line]
        if starts != expected:
            problems.append(f"(c) {target}: start lines are not the three relative trial-data lines: {starts}")
        enter = next((i for i, line in enumerate(text) if line.strip() == tb.ENTER[tb.family(target)]), None)
        first = next((i for i, line in enumerate(text) if "--user-dir=" in line), None)
        if enter is None or first is None or enter > first:
            problems.append(f"(c) {target}: no cd/Set-Location step before the start lines")

    # (f) an existing profile is kept, its worlds recorded; one on another world fails the trial.
    kept = root / "kept"
    (kept / tb.PROFILE).parent.mkdir(parents=True)
    mine = '[3d]\nworld = "social-cafe"\n'
    (kept / tb.PROFILE).write_text(mine, encoding="utf-8")
    entry = {"smoke": {"2d": "ci", "3d": "ci", "both": "ci"}}
    found = tb.finish_target(kept, "linux-x86_64", "MineWorld-0.0.0-linux-x86_64", SHA, "s", entry, "x.tar.gz")
    if (kept / tb.PROFILE).read_text(encoding="utf-8") != mine:
        problems.append("(f) an existing profile.toml was overwritten")
    if entry["overlay"]["state"] != "kept existing" or entry["overlay"]["worlds"].get("3d") != "social-cafe":
        problems.append(f"(f) the kept profile's worlds are not recorded: {entry['overlay']}")
    if not found:
        problems.append("(f) a kept profile on social-cafe did not fail the trial")

    # (g) the 2D + 3D line is marked unverified exactly when its smoke is not local or ci.
    for both, marked in (("ci-failed", True), ("not-run", True), ("ci", False), ("local", False)):
        text = tb.start_here("windows-x86_64", "B", SHA, "s", "B.zip", {"2d": "ci", "3d": "ci", "both": both},
                             "written")
        heading = next(line for line in text.splitlines() if line.startswith("2D + 3D"))
        if ("未经验证" in heading) != marked:
            problems.append(f"(g) both={both}: the 2D + 3D heading is {heading!r}")


def source_cases(root: Path, problems: list[str]) -> None:
    """C2 (a)–(l)."""
    for target in ts.TARGETS:
        plant_artifact(root, target)

    def trial(name: str, facts: dict, **runner) -> tuple[Path, dict, object]:
        out = root / name
        out.mkdir()
        manifest: dict = {}
        result = None
        try:
            result = tb.from_run(args_for(), runner.pop("rev", None), out, tb.Recorder(out / "logs"), manifest,
                                 planted_runner(root, facts, **runner))
        except (ts.Refused, tb.Failure) as error:
            result = error
        return out, manifest, result

    # (a) four targets pass; (h) the carry zip holds exactly the target folder.
    out, manifest, result = trial("pass", run_json())
    if not isinstance(result, tuple) or result[1]:
        problems.append(f"(a) a good run did not pass: {result}")
    else:
        for target in ts.TARGETS:
            entry = manifest["targets"][target]
            if not entry["bundle"]["digest_ok"] or entry["smoke"] != {"2d": "ci", "3d": "ci", "both": "ci"}:
                problems.append(f"(a) {target}: {entry['bundle']}, smoke {entry['smoke']}")
            with zipfile.ZipFile(out / entry["carry"]["name"]) as z:
                inside = sorted(n.split("/", 1)[1] for n in z.namelist())
                stored = all(i.compress_type == zipfile.ZIP_STORED for i in z.infolist())
            here = sorted(p.relative_to(out / target).as_posix() for p in (out / target).rglob("*") if p.is_file())
            if inside != here or not stored:
                problems.append(f"(h) {target}: the carry zip is not the stored target folder")
        if manifest["run"]["draft_release"] != "none" or "artifacts_expire" not in manifest["run"]:
            problems.append(f"(a) the run record lacks the draft check or the expiry: {manifest['run']}")

    # (b) a changed archive byte.
    folder = root / "artifacts" / "windows-x86_64"
    archive = next(folder.glob("*.zip"))
    data = bytearray(archive.read_bytes())
    data[len(data) // 2] ^= 1
    changed = root / "changed"
    changed.mkdir()
    (changed / archive.name).write_bytes(bytes(data))
    shutil.copy2(folder / f"{archive.name}.sha256", changed)
    if not refused(lambda: ts.archive_in(changed, "windows-x86_64")):
        problems.append("(b) an archive that does not match its .sha256 was accepted")

    # (c) a member changed after BUNDLE.toml was written; (d) a member leaving the archive.
    bundle = plant_bundle(root / "late", "linux-x86_64")
    (bundle / "PLAY.txt").write_bytes(b"changed after the digest\n")
    late = package.write_archive(bundle, "tar.gz", 315532800)
    if ts.listing(late, windows=False)["digest_ok"]:
        problems.append("(c) a member changed after BUNDLE.toml was written passed the digest")
    escape = root / "escape.zip"
    shutil.copy2(next((root / "artifacts" / "windows-x86_64").glob("*.zip")), escape)
    with zipfile.ZipFile(escape, "a") as z:
        z.writestr("MineWorld-0.0.0-windows-x86_64/../x", b"x")
    why = refused(lambda: ts.listing(escape, windows=True)) or ""
    if "leaves the archive" not in why:
        problems.append(f"(d) a member '../x' in a whole bundle was not refused for leaving the archive: {why!r}")

    # (c) through from_run: a target whose digest fails is refused, not delivered.
    late_root = root / "late-run"
    for target in ts.TARGETS:
        plant_artifact(late_root, target)
    bad = late_root / "artifacts" / "linux-arm64"
    for file in bad.iterdir():
        file.unlink()
    arm = plant_bundle(root / "late-arm", "linux-arm64")
    (arm / "PLAY.txt").write_bytes(b"changed after the digest\n")
    moved = bad / package.write_archive(arm, "tar.gz", 315532800).name
    shutil.move(str(arm.parent / moved.name), moved)
    (bad / f"{moved.name}.sha256").write_text(f"{ts.sha256_file(moved)}  {moved.name}\n", encoding="utf-8")
    out = root / "late-trial"
    out.mkdir()
    why = refused(lambda: tb.from_run(args_for(), None, out, tb.Recorder(out / "logs"), {},
                                      planted_runner(late_root, run_json())))
    if not why or "digest" not in why:
        problems.append(f"(c) from_run delivered a target whose files do not match BUNDLE.toml: {why!r}")

    # (e) a failed smoke job; (f) a tag run; (g) --rev not the head; (i) provenance.
    cases = {
        "(e) a failed smoke (windows-2025) job": (run_json(failed_job="smoke (windows-2025)"), {}),
        "(f) a tag-push run": (run_json(event="push", branch="v0.1.0"), {}),
        "(g) --rev other than the head": (run_json(), {"rev": "f" * 40}),
        "(i) a head that is not an ancestor of main": (run_json(), {"ancestor": False}),
        "(i) a head whose release.yml differs from main's": (run_json(), {"blob_at_head": "2" * 40}),
    }
    for index, (what, (facts, runner)) in enumerate(cases.items()):
        _out, _m, result = trial(f"refuse-{index}", facts, **runner)
        if not isinstance(result, Exception):
            problems.append(f"{what} was not refused")

    # (j) a both-clients step that failed under continue-on-error, and a failed 2D/3D step.
    _out, manifest, result = trial("both-failed", run_json(failed_step=("windows-2025", ts.STEP_BOTH)))
    entry = manifest.get("targets", {}).get("windows-x86_64", {})
    if not isinstance(result, tuple) or result[1] or entry.get("smoke", {}).get("both") != "ci-failed":
        problems.append(f"(j) a failed both step: result {result}, smoke {entry.get('smoke')}")
    elif "未经验证" not in (root / "both-failed" / "windows-x86_64" / "START-HERE.txt").read_text(encoding="utf-8"):
        problems.append("(j) the 2D + 3D line of a failed both step is not marked unverified")
    _out, manifest, result = trial("pair-failed", run_json(failed_step=("ubuntu-24.04", ts.STEP_2D_3D)))
    if not isinstance(result, tuple) or not any("linux-x86_64" in p for p in result[1]):
        problems.append(f"(j) a failed 2D/3D step did not fail its target: {result}")

    # (m) the log must agree with the step (#842 C1, option b): a step the API calls `success` whose log says FAIL
    # is `ci-failed`; a leg whose log artifact is missing is `not-run`, never `ci`.
    _out, manifest, result = trial("log-says-fail", run_json(), logs={"macos-15": smoke_log_text(("both",))})
    mac = manifest.get("targets", {}).get("macos-universal", {}).get("smoke", {})
    if mac != {"2d": "ci", "3d": "ci", "both": "ci-failed"}:
        problems.append(f"(m) a success step whose log says FAIL read as {mac} (result {result})")
    _out, manifest, result = trial("log-missing", run_json(), logs={"windows-2025": None})
    win = manifest.get("targets", {}).get("windows-x86_64", {}).get("smoke", {})
    if win.get("both") != "not-run" or not isinstance(result, tuple) or \
            not any("windows-x86_64" in p for p in result[1]):
        problems.append(f"(m) a missing smoke log read as {win}, result {result}")

    # (k) links: inside the bundle digested by their target's content, as file_digest follows them; escaping fails.
    linked = plant_bundle(root / "linked", "linux-x86_64", {"runtime/data/real.txt": b"real\n"})
    (linked / "runtime" / "data" / "alias.txt").symlink_to("real.txt")
    (linked / "runtime" / "BUNDLE.toml").write_text(
        f'version = "0.0.0"\ntarget = "linux-x86_64"\nfiles_sha256 = "{package.file_digest(linked)}"\n',
        encoding="utf-8")
    tar_path = root / "linked.tar.gz"
    with tarfile.open(tar_path, "w:gz") as tar:
        tar.add(linked, arcname=linked.name)
    found = ts.listing(tar_path, windows=False)
    alias = [f for f in found["files"] if f["path"] == "runtime/data/alias.txt"]
    if not found["digest_ok"] or not alias or alias[0].get("link_to") != "runtime/data/real.txt":
        problems.append(f"(k) a link inside the bundle: digest_ok {found['digest_ok']}, entry {alias}")
    out_link = root / "outlink.tar.gz"
    with tarfile.open(out_link, "w:gz") as tar:
        tar.add(linked / "PLAY.txt", arcname="MineWorld-0.0.0-x/PLAY.txt")
        info = tarfile.TarInfo("MineWorld-0.0.0-x/evil")
        info.type, info.linkname = tarfile.SYMTYPE, "../../etc/passwd"
        tar.addfile(info)
    try:
        why = refused(lambda: ts.listing(out_link, windows=False)) or ""
    except Exception as error:  # noqa: BLE001 — a crash is this case's failure, reported by the case (N3)
        why = f"crashed: {type(error).__name__}: {error}"
    if "leaves the archive" not in why:
        problems.append(f"(k) escape not refused: a link leaving the bundle gave {why!r}")

    # (l) a smoke this script did not run is never `local`.
    if tb.local_smoke("", ("2d", "3d", "both")) != {"2d": "not-run", "3d": "not-run", "both": "not-run"}:
        problems.append("(l) an empty smoke output was not `not-run`")
    passing = ("[smoke] step 4 PASS: 'MineWorld 2D' --smoke=2d, headless, through the launcher\n"
               "[smoke] step 6 PASS: clean exit after 'MineWorld 2D'\n")
    if tb.local_smoke(passing, ("2d",)) != {"2d": "local", "3d": "not-run", "both": "not-run"}:
        problems.append(f"(l) modes not smoked read as {tb.local_smoke(passing, ('2d',))}")
    if tb.local_smoke(smoke_log_text(), ("2d",)) != {"2d": "local", "3d": "not-run", "both": "not-run"}:
        problems.append("(l) a mode this run did not ask for was recorded from stray log lines")
    log = ("[smoke] step 4 PASS: 'MineWorld 2D' --smoke=2d, headless, through the launcher\n"
           "[smoke] step 6 PASS: clean exit after 'MineWorld 2D'\n"
           "[smoke] step 5 FAIL: 'MineWorld 3D' --smoke=3d, headless, through the launcher (x)\n"
           "[smoke] step 6 PASS: clean exit after 'MineWorld 3D'\n")
    if tb.local_smoke(log, ("2d", "3d", "both")) != {"2d": "local", "3d": "local-failed", "both": "not-run"}:
        problems.append(f"(l) smoke lines read as {tb.local_smoke(log, ('2d', '3d', 'both'))}")


def main() -> int:
    problems: list[str] = []
    with tempfile.TemporaryDirectory(prefix="trial-bundle-self-test-") as temp:
        root = Path(temp).resolve()
        (root / "c1").mkdir()
        (root / "c2").mkdir()
        layout_cases(root / "c1", problems)
        source_cases(root / "c2", problems)
    for problem in problems:
        print(f"trial_bundle.py --self-test: FAIL: {problem}")
    if not problems:
        print("trial_bundle.py --self-test: PASS")
    return 1 if problems else 0
