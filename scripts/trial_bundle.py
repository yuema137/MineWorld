#!/usr/bin/env python3
"""Build a local macOS trial bundle of one commit, for an operator's hands-on trial.

This is a thin recipe around `scripts/package.py` (S23 R-a, ARC-80), which stays the one place that knows the
bundle's layout, contents and budget. It adds only what a local trial needs and the release path does not:

1. a clean, detached checkout of exactly one commit (default `origin/main`), with its Git LFS files;
2. `package.py assemble --no-archive` in that checkout (server, launchers, shared runtime, 2D and 3D packs);
3. optionally `package.py smoke` on the result (the launcher's 2D, 3D and 2D + 3D entry points, headless);
4. `runtime/launch.toml` (tools/launch/LAUNCHER.md §6) choosing Market Town for every mode, and `START-HERE.txt`:
   the operator's start commands, relative to the trial folder, every mode on one trial save folder (so a
   world played in 2D continues in 3D), kept apart from the player's normal saves;
5. `manifest.json`: the source commit, the tool versions, every command with its duration and exit code, and
   the size and SHA-256 of every bundle file.

    python3 scripts/trial_bundle.py --root DIR [--rev REV] [--godot BIN] [--godot-notices DIR]
                                    [--smoke] [--first-view] [--keep-source] [--manifest-only]
    python3 scripts/trial_bundle.py --measure TRIAL      time the 3D first view of a trial already built

Everything goes to `DIR/<YYYYMMDD>-<sha8>/`:

    source/          the detached checkout (removed at the end unless --keep-source)
    bundle/          MineWorld-<version>-macos-universal/ with its three .app launchers
    trial-data/      the one save folder START-HERE.txt points every mode at (made on first start)
    START-HERE.txt   manifest.json   logs/

`--manifest-only` removes the bundle after the manifest is written (a dry run that records time and size).
Cargo's output goes to `source/target/` unless `CARGO_TARGET_DIR` is set. macOS only: the bundle is
`macos-universal`, and its launchers are `.app` folders. Standard library only. Exits non-zero naming what failed.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
import platform
import plistlib
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "macos-universal"
MODES = (("3D", "MineWorld 3D", "3d"), ("2D", "MineWorld 2D", "2d"), ("2D + 3D", "MineWorld 2D + 3D", "both"))


class Failure(Exception):
    """A step that cannot continue; the message names what failed."""


class Recorder:
    """Runs commands, logs each one's output to `logs/`, and records what ran for the manifest."""

    def __init__(self, logs: Path) -> None:
        self.logs = logs
        self.steps: list[dict[str, object]] = []

    def run(self, name: str, command: list[str], cwd: Path, env: dict[str, str] | None = None,
            check: bool = True) -> int:
        self.logs.mkdir(parents=True, exist_ok=True)
        log = self.logs / f"{len(self.steps):02d}-{name}.log"
        print(f"[trial] {name}: {' '.join(command)}", flush=True)
        start = time.monotonic()
        with log.open("w", encoding="utf-8") as out:
            code = subprocess.run(command, cwd=cwd, env=env, stdout=out, stderr=subprocess.STDOUT,
                                  check=False).returncode
        seconds = round(time.monotonic() - start, 1)
        self.steps.append({"name": name, "command": command, "seconds": seconds, "exit": code,
                           "log": str(log)})
        print(f"[trial] {name}: exit {code} after {seconds} s (log {log})", flush=True)
        if check and code != 0:
            raise Failure(f"{name} exited with {code}; see {log}")
        return code


def output(command: list[str], cwd: Path = ROOT) -> str:
    return subprocess.run(command, cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def tool_versions(godot: str) -> dict[str, str]:
    def version(command: list[str]) -> str:
        try:
            return output(command)
        except (OSError, subprocess.CalledProcessError) as error:
            return f"unavailable: {error}"
    return {"godot": version([godot, "--version"]), "rustc": version(["rustc", "--version"]),
            "cargo": version(["cargo", "--version"]), "git-lfs": version(["git", "lfs", "version"]),
            "python": platform.python_version(), "macos": platform.mac_ver()[0], "machine": platform.machine()}


def checkout(sha: str, source: Path, record: Recorder) -> None:
    """A detached worktree of `sha` with its LFS files; refuses a pointer left in place."""
    if source.exists():
        raise Failure(f"{source} already exists; choose another --root or remove it")
    # LFS files come in one batch from `git lfs pull`, not one smudge per file.
    record.run("checkout", ["git", "worktree", "add", "--detach", str(source), sha], cwd=ROOT,
               env={**os.environ, "GIT_LFS_SKIP_SMUDGE": "1"})
    record.run("lfs-pull", ["git", "lfs", "pull"], cwd=source)
    pointers = output(["git", "lfs", "ls-files", "--name-only"], cwd=source).splitlines()
    left = [p for p in pointers if (source / p).is_file()
            and (source / p).read_bytes()[:40].startswith(b"version https://git-lfs")]
    if left:
        raise Failure(f"{len(left)} LFS file(s) are still pointers, such as {left[0]}")


def files_of(bundle: Path) -> list[dict[str, object]]:
    listed = []
    for path in sorted(p for p in bundle.rglob("*") if p.is_file() and not p.is_symlink()):
        digest = hashlib.sha256()
        with path.open("rb") as handle:
            for block in iter(lambda: handle.read(1 << 20), b""):
                digest.update(block)
        listed.append({"path": path.relative_to(bundle).as_posix(), "bytes": path.stat().st_size,
                       "sha256": digest.hexdigest()})
    return listed


def first_view(bundle: Path, user: Path, wait: float = 180.0) -> dict[str, object]:
    """Opens the 3D launcher once, as the operator's START-HERE line does, on its own save folder; after `wait`
    seconds asks the 3D client to quit as a player would (an Apple Event `quit`, so the client leaves and the
    launcher saves and stops the server), then reads the logs. The exported client buffers its standard output
    and writes it when it exits, so its `[startup]` lines (`clients/shared/loading/loading.gd`) are read
    afterwards: `client scene visible`, or `client scene ready (window not drawing)` when the window was
    covered, gives the client's milliseconds from its own start to its first view. The window opens on this
    machine's screen while it runs."""
    executable = next((bundle / "MineWorld 3D.app" / "Contents" / "MacOS").iterdir())
    child = subprocess.Popen([str(executable), f"--user-dir={user}", "--no-dialog"],
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(wait)
    identifier = plistlib.loads((bundle / "runtime" / "clients" / "MineWorld.app" / "Contents" /
                                 "Info.plist").read_bytes())["CFBundleIdentifier"]
    subprocess.run(["osascript", "-e", f'tell application id "{identifier}" to quit'], capture_output=True,
                   timeout=30, check=False)
    try:
        child.wait(timeout=60)
        quit_cleanly = True
    except subprocess.TimeoutExpired:
        child.send_signal(signal.SIGINT)
        child.wait()
        quit_cleanly = False

    def lines(pattern: str, needle: str) -> list[str]:
        return [text for log in (user / "logs").glob(pattern)
                for text in log.read_text(encoding="utf-8", errors="replace").splitlines() if needle in text]
    ready = [t for t in lines("*-client-3d.log", "[startup]") if "client scene" in t]
    return {"first_view_line": ready[0] if ready else None,
            "client_world": lines("*-client-3d.log", "[slice] world"),
            "server_world": lines("*-server.log", "market-town")[:1],
            "saves": sorted(p.name for p in (user / "saves").iterdir()) if (user / "saves").is_dir() else [],
            "launcher_log": lines("*-launch.log", ""), "quit_cleanly": quit_cleanly}


def measure(trial: Path) -> int:
    """`--measure`: the first-view check on a trial folder already built, recorded in its manifest."""
    manifest = json.loads((trial / "manifest.json").read_text(encoding="utf-8"))
    bundles = sorted((trial / "bundle").glob(f"MineWorld-*-{TARGET}"))
    if len(bundles) != 1:
        print(f"trial_bundle.py: {trial} holds no single bundle", file=sys.stderr)
        return 1
    result = first_view(bundles[0], trial / f"first-view-{int(time.time())}")
    manifest.setdefault("first_view_3d_runs", []).append(result)
    (trial / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0 if result["first_view_line"] and result["client_world"] else 1


# Every mode plays Market Town in the trial, so a world played in 2D continues in 3D. Since #561 the 3D and
# 2D + 3D launchers default to Social Café until the packaged 3D Market Town passes the Q-LS7 timing gate
# (tools/launch/LAUNCHER.md §§2, 6); this override is the documented way to choose the world.
LAUNCH_TOML = """# Written by scripts/trial_bundle.py for an operator trial: every mode plays Market Town.
[2d]
world = "market-town"

[3d]
world = "market-town"

[both]
world = "market-town"
"""


def start_here(bundle_name: str, sha: str, subject: str) -> str:
    """The operator's start page, in Chinese (the operator's language; CLAUDE.md §2.1 governs Markdown, and
    this is a plain-text note beside a local bundle, never a specification). Every path is relative to the
    trial folder, so the folder can be moved."""
    lines = [f"MineWorld 本地试玩包（macOS）— {sha[:8]} {subject}", "",
             "先在终端里进入这个文件夹（START-HERE.txt 所在的文件夹），再把下面的一行粘贴进去启动。",
             "三种模式都玩 Market Town，共用一个试玩存档（trial-data），和你平时的 MineWorld 存档分开，",
             "所以 2D 里做过的事，换到 3D 还在。", ""]
    for label, app, _key in MODES:
        lines += [f"{label}：", f"open -n 'bundle/{bundle_name}/{app}.app' --args --user-dir=\"$PWD/trial-data\"", ""]
    lines += ["注意：3D 的 Market Town 还没有通过启动时间检查（Q-LS7），所以正式版的 3D 默认还是 Social Café。",
              "这个试玩包特意让 3D 也打开 Market Town（bundle 里的 runtime/launch.toml）。",
              "请顺便记下 3D 从启动到看到画面用了多少秒，这是第一次实测。", "",
              "关掉这个模式的所有窗口，本地服务器会保存并停止。再运行任意一行，就接着上次的存档玩。",
              "换模式前先关掉当前模式。要从头开始，删掉 trial-data 文件夹。", "",
              "3D：WASD 移动，鼠标看方向，Shift 慢跑，Space 跳，V 切换视角，Esc 打开菜单（退出也在这里）。",
              "2D：点地面走过去，点人物打开菜单，点座位走过去坐下；点自己可以站起来。", "",
              "人物由简单规则控制，不需要模型，也不需要网络或付费接口。",
              "这是本地试玩包，不是正式发布。精确版本、每一步命令和文件校验见 manifest.json。", ""]
    return "\n".join(lines)

def place_bundle(source: Path, out: Path) -> Path:
    """Moves the one bundle `package.py assemble` left in `source` to `out/bundle/`."""
    built = sorted((source / "target" / "package" / TARGET).glob(f"MineWorld-*-{TARGET}"))
    if len(built) != 1:
        raise Failure(f"expected one assembled bundle, found {[p.name for p in built]}")
    bundle = out / "bundle" / built[0].name
    bundle.parent.mkdir(parents=True, exist_ok=True)
    shutil.move(str(built[0]), bundle)
    return bundle


def finish(out: Path, bundle: Path, sha: str, subject: str, manifest: dict[str, object],
           measure_first_view: bool = False) -> None:
    """Everything after the build: the trial's launch.toml, the optional first view, the file listing and
    START-HERE.txt."""
    (bundle / "runtime" / "launch.toml").write_text(LAUNCH_TOML, encoding="utf-8")
    if measure_first_view:
        manifest["first_view_3d"] = first_view(bundle, out / "first-view-data")
    files = files_of(bundle)
    manifest.update(bundle=str(bundle), bundle_bytes=sum(int(f["bytes"]) for f in files),
                    bundle_files=len(files), files=files)
    (out / "START-HERE.txt").write_text(start_here(bundle.name, sha, subject), encoding="utf-8")


def launch_worlds(text: str) -> dict[str, str]:
    """Each section's `world` in a launch.toml, read by LAUNCHER.md §6's grammar (whole-line comments, quoted
    values), for the self-test."""
    worlds, section = {}, None
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("[") and line.endswith("]"):
            section = line[1:-1]
            continue
        key, _, value = (part.strip() for part in line.partition("="))
        if section is None or not value.startswith('"') or not value.endswith('"'):
            raise ValueError(f"not LAUNCHER.md §6 grammar: {raw!r}")
        if key == "world":
            worlds[section] = value[1:-1]
    return worlds


def self_test() -> int:
    """The script's own parts, with package.py's build and smoke stubbed by a planted bundle; no Git, Godot or
    Cargo is run. Exits non-zero naming the first broken guarantee."""
    import tempfile
    problems: list[str] = []
    with tempfile.TemporaryDirectory(prefix="trial-bundle-self-test-") as temp:
        root = Path(temp)
        out, source = root / "20990101-abcdef12", root / "20990101-abcdef12" / "source"
        name = f"MineWorld-0.0.0-{TARGET}"
        planted = source / "target" / "package" / TARGET / name
        (planted / "runtime" / "worlds" / "market-town").mkdir(parents=True)
        (planted / "runtime" / "worlds" / "market-town" / "world.yaml").write_bytes(b"name: Market Town\n")
        for _label, app, _key in MODES:
            (planted / f"{app}.app" / "Contents" / "MacOS").mkdir(parents=True)
        record = Recorder(out / "logs")
        record.run("stub-pass", [sys.executable, "-c", "pass"], cwd=root)
        try:
            record.run("stub-fail", [sys.executable, "-c", "raise SystemExit(3)"], cwd=root)
            problems.append("a failing step did not stop the build")
        except Failure:
            pass
        if [s["exit"] for s in record.steps] != [0, 3]:
            problems.append(f"steps record exits {[s['exit'] for s in record.steps]}, not [0, 3]")
        manifest: dict[str, object] = {}
        bundle = place_bundle(source, out)
        finish(out, bundle, "abcdef12" * 5, "a subject", manifest)

        worlds = launch_worlds((bundle / "runtime" / "launch.toml").read_text(encoding="utf-8"))
        if worlds != {key: "market-town" for _label, _app, key in MODES}:
            problems.append(f"launch.toml does not put every mode in Market Town: {worlds}")

        text = (out / "START-HERE.txt").read_text(encoding="utf-8")
        if str(root) in text or "/Users/" in text or "/home/" in text:
            problems.append("START-HERE.txt names an absolute path")
        starts = [line for line in text.splitlines() if line.startswith("open -n ")]
        expected = [f"open -n 'bundle/{name}/{app}.app' --args --user-dir=\"$PWD/trial-data\""
                    for _label, app, _key in MODES]
        if starts != expected:
            problems.append(f"START-HERE.txt start lines are not the three relative, shared-save lines: {starts}")

        listed = {f["path"]: f for f in manifest.get("files", [])}  # type: ignore[union-attr]
        world = listed.get("runtime/worlds/market-town/world.yaml")
        if not world or world["sha256"] != hashlib.sha256(b"name: Market Town\n").hexdigest() \
                or world["bytes"] != len(b"name: Market Town\n"):
            problems.append("the manifest does not list a planted file with its size and SHA-256")
        if "runtime/launch.toml" not in listed:
            problems.append("the manifest does not list launch.toml")
        if manifest.get("bundle_files") != len(listed) or \
                manifest.get("bundle_bytes") != sum(int(f["bytes"]) for f in listed.values()):
            problems.append("the manifest's totals disagree with its file list")
    for problem in problems:
        print(f"trial_bundle.py --self-test: FAIL: {problem}", file=sys.stderr)
    if not problems:
        print("trial_bundle.py --self-test: PASS")
    return 1 if problems else 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--root", help="the folder that holds every trial, one folder each")
    parser.add_argument("--self-test", action="store_true", help="check this script's own parts and exit")
    parser.add_argument("--measure", metavar="TRIAL",
                        help="only time the 3D first view of an existing trial folder's bundle, into its manifest")
    parser.add_argument("--rev", default="origin/main", help="the commit to build (default origin/main)")
    parser.add_argument("--godot", default=os.environ.get("GODOT", "godot"))
    parser.add_argument("--godot-notices", help="a folder with Godot's LICENSE.txt and COPYRIGHT.txt "
                        "(default: package.py fetches them with gh)")
    parser.add_argument("--smoke", action="store_true", help="run package.py smoke on the bundle")
    parser.add_argument("--first-view", action="store_true",
                        help="open the 3D launcher once on Market Town and time its first view (opens a window)")
    parser.add_argument("--keep-source", action="store_true", help="keep the checkout after the build")
    parser.add_argument("--manifest-only", action="store_true",
                        help="remove the bundle once the manifest is written (a timed dry run)")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if args.measure:
        return measure(Path(args.measure).resolve())
    if not args.root:
        parser.error("--root is required unless --measure is given")
    if platform.system() != "Darwin":
        print("trial_bundle.py: the trial bundle is macos-universal; run it on macOS", file=sys.stderr)
        return 1
    sha = output(["git", "rev-parse", "--verify", f"{args.rev}^{{commit}}"])
    subject = output(["git", "log", "-1", "--format=%s", sha])
    out = Path(args.root).resolve() / f"{datetime.date.today():%Y%m%d}-{sha[:8]}"
    source = out / "source"
    record = Recorder(out / "logs")
    manifest: dict[str, object] = {
        "rev": args.rev, "source_sha": sha, "subject": subject, "target": TARGET,
        "started": datetime.datetime.now().astimezone().isoformat(timespec="seconds"),
        "tools": tool_versions(args.godot), "steps": record.steps}
    started = time.monotonic()
    verdict = "FAIL"
    try:
        out.mkdir(parents=True, exist_ok=True)
        checkout(sha, source, record)
        assemble = [sys.executable, "scripts/package.py", "assemble", "--target", TARGET, "--clients", "2d,3d",
                    "--godot", args.godot, "--no-archive"]
        if args.godot_notices:
            assemble += ["--godot-notices", str(Path(args.godot_notices).resolve())]
        record.run("assemble", assemble, cwd=source)
        bundle = place_bundle(source, out)
        if args.smoke:
            record.run("smoke", [sys.executable, "scripts/package.py", "smoke", str(bundle),
                                 "--modes", "2d,3d,both"], cwd=source)
        finish(out, bundle, sha, subject, manifest, args.first_view)
        verdict = "PASS"
    except (Failure, OSError, subprocess.CalledProcessError) as error:
        manifest["failure"] = str(error)
        print(f"trial_bundle.py: {error}", file=sys.stderr)
    finally:
        manifest["verdict"] = verdict
        manifest["seconds"] = round(time.monotonic() - started, 1)
        if source.exists() and not args.keep_source:
            record.run("remove-source", ["git", "worktree", "remove", "--force", str(source)], cwd=ROOT,
                       check=False)
        if args.manifest_only and (out / "bundle").exists():
            shutil.rmtree(out / "bundle")
            manifest["bundle_removed"] = True
        out.mkdir(parents=True, exist_ok=True)
        (out / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
        print(f"[trial] {verdict} in {manifest['seconds']} s; manifest {out / 'manifest.json'}")
    return 0 if verdict == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
