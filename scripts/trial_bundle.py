#!/usr/bin/env python3
"""Build an operator's trial of one commit: one trial folder per platform, each with START-HERE.txt and
manifest.json (MVP-0B B-5; design `.structured-coding/plans/mvp0/pr-mvp0b-trial-bundle.md`).

A trial bundle comes from one of two sources; the trial layout is the same for both:

* **a local build** (macOS): a clean, detached checkout of one commit with its Git LFS files,
  `package.py assemble --no-archive` in it (S23 R-a, ARC-80, the one place that knows the bundle), and optionally
  `package.py smoke` on the result;
* **`--from-run RUN_ID`** (any host): every target's archive from one release-workflow dry run, refused unless the
  run is a completed dry run of main's `release.yml` whose required jobs succeeded (`scripts/trial_sources.py`),
  each archive checked against its `.sha256` and its `BUNDLE.toml` digest without extracting it, and optionally
  `package.py smoke` of the host's own target.

The trial never writes into a bundle (I-TB-1): every mode is pointed at Market Town by the per-user profile
`trial-data/cognition/profile.toml` (`tools/launch/LAUNCHER.md` §10.1; no cognition keys, so conversation stays
off), in the one save folder every START-HERE line passes as `--user-dir`. So the bundle played is byte for byte
the bundle that was built, checksummed and smoke-tested, and `package.py smoke` of it still passes.

    python3 scripts/trial_bundle.py --root DIR [--rev REV] [--godot BIN] [--godot-notices DIR]
                                    [--smoke] [--first-view] [--keep-source] [--manifest-only]
    python3 scripts/trial_bundle.py --root DIR --from-run RUN_ID [--rev REV] [--targets T,...] [--smoke]
                                    [--keep-download]
    python3 scripts/trial_bundle.py --measure TRIAL      time the 3D first view of a local trial already built

Everything goes to `DIR/<YYYYMMDD>-<sha8>/`:

    manifest.json  logs/                 the whole trial (schema trial-bundle/2)
    source/                              the local build's checkout (removed unless --keep-source)
    download/<target>/                   a run's artifacts (removed unless --keep-download)
    <target>/                            START-HERE.txt, manifest.json, trial-data/cognition/profile.toml, and
                                         either bundle/<name>/ (local build) or the archive and its .sha256
    MineWorld-trial-<sha8>-<target>.zip  a run target's folder, stored, to carry it to that machine as one file

Cargo's output goes to `source/target/` unless `CARGO_TARGET_DIR` is set. Standard library and `gh` only. Exits
non-zero naming what failed.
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
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import trial_sources  # noqa: E402  (beside this script; not a package)

ROOT = Path(__file__).resolve().parent.parent
LOCAL_TARGET = "macos-universal"
SCHEMA = "trial-bundle/2"
# (label, product name as the macOS .app and the Windows .exe, Linux file name, launcher mode)
MODES = (("3D", "MineWorld 3D", "MineWorld-3D", "3d"), ("2D", "MineWorld 2D", "MineWorld-2D", "2d"),
         ("2D + 3D", "MineWorld 2D + 3D", "MineWorld-2D+3D", "both"))
PLAYED_WORLD = "market-town"
PROFILE = Path("trial-data") / "cognition" / "profile.toml"

# Every mode plays Market Town in the trial, so a world played in 2D continues in 3D. Since #561 the 3D and
# 2D + 3D launchers default to Social Café until the packaged 3D Market Town passes the Q-LS7 timing gate
# (LAUNCHER.md §2). The per-user profile replaces runtime/launch.toml for every mode (§10.1); without the four
# cognition keys a section only chooses the world, and conversation is off.
PROFILE_TOML = """# Written by scripts/trial_bundle.py for an operator trial:
# every mode plays Market Town, without conversation.
# To talk with Alice (macOS), add the four cognition keys to a section (LAUNCHER.md §10.1); this file is kept.
[2d]
world = "market-town"

[3d]
world = "market-town"

[both]
world = "market-town"
"""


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

    def capture(self, command: list[str]) -> tuple[int, str]:
        """A `trial_sources.Runner`: a read-only command's exit and standard output, recorded."""
        start = time.monotonic()
        done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
        self.steps.append({"name": command[0] + " " + command[1], "command": command,
                           "seconds": round(time.monotonic() - start, 1), "exit": done.returncode})
        return done.returncode, done.stdout + (done.stderr if done.returncode else "")


def output(command: list[str], cwd: Path = ROOT) -> str:
    return subprocess.run(command, cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def tool_versions(godot: str | None) -> dict[str, str]:
    def version(command: list[str]) -> str:
        try:
            return output(command)
        except (OSError, subprocess.CalledProcessError) as error:
            return f"unavailable: {error}"
    tools = {"rustc": version(["rustc", "--version"]), "cargo": version(["cargo", "--version"]),
             "git-lfs": version(["git", "lfs", "version"]), "gh": version(["gh", "--version"]).splitlines()[0],
             "python": platform.python_version(), "os": f"{platform.system()} {platform.release()}",
             "machine": platform.machine()}
    if godot:
        tools["godot"] = version([godot, "--version"])
    return tools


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
        listed.append({"path": path.relative_to(bundle).as_posix(), "bytes": path.stat().st_size,
                       "sha256": trial_sources.sha256_file(path)})
    return listed


# ------------------------------------------------------------------------------------- the trial overlay

def profile_worlds(text: str) -> dict[str, str]:
    """Each section's `world` in a profile or launch.toml, read by LAUNCHER.md §6's grammar (whole-line comments,
    quoted values); a cognition key is reported as `cognition`, so a caller sees conversation is on."""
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
        elif key.startswith("cognition-"):
            worlds[f"{section}:cognition"] = "on"
    return worlds


def write_overlay(folder: Path) -> dict[str, object]:
    """`trial-data/cognition/profile.toml`, written unless one is there (an operator's own profile is kept byte
    for byte, C1 §6); the parsed worlds are recorded either way (N7)."""
    path = folder / PROFILE
    state = "kept existing" if path.is_file() else "written"
    if state == "written":
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(PROFILE_TOML, encoding="utf-8")
    text = path.read_text(encoding="utf-8")
    try:
        worlds: dict[str, str] = profile_worlds(text)
    except ValueError as error:
        worlds = {"error": str(error)}
    return {"path": PROFILE.as_posix(), "sha256": hashlib.sha256(text.encode("utf-8")).hexdigest(),
            "state": state, "worlds": worlds}


def overlay_problems(overlay: dict[str, object]) -> list[str]:
    worlds = overlay["worlds"]
    wrong = {mode: worlds.get(mode) for _l, _a, _f, mode in MODES  # type: ignore[union-attr]
             if worlds.get(mode) != PLAYED_WORLD}  # type: ignore[union-attr]
    return [f"{overlay['path']} ({overlay['state']}) does not put every mode in {PLAYED_WORLD}: {wrong}"] \
        if wrong else []


# ------------------------------------------------------------------------------------------ START-HERE

def family(target: str) -> str:
    return "macos" if target.startswith("macos") else "windows" if target.startswith("windows") else "linux"


def start_line(target: str, bundle_name: str, product: str, file: str) -> str:
    kind = family(target)
    if kind == "macos":
        return f"open -n 'bundle/{bundle_name}/{product}.app' --args --user-dir=\"$PWD/trial-data\""
    if kind == "windows":
        return f"& '.\\bundle\\{bundle_name}\\{product}.exe' \"--user-dir=$PWD\\trial-data\""
    return f"./bundle/{bundle_name}/{file} --user-dir=\"$PWD/trial-data\""


UNPACK = {"macos": "ditto -x -k '{archive}' bundle",
          "linux": "mkdir -p bundle && tar -xzf '{archive}' -C bundle",
          "windows": "New-Item -ItemType Directory -Force bundle; tar -xf '.\\{archive}' -C bundle"}
FIRST_OPEN = {
    "macos": ["第一次打开（试玩包没有签名）：如果这个文件夹是用 AirDrop 或浏览器传过来的，macOS 会给它加上隔离标记。",
              "在这个文件夹里运行  xattr -dr com.apple.quarantine .  ，或者在 系统设置 > 隐私与安全性 里点“仍要打开”。"],
    "windows": ["第一次打开（试玩包没有签名）：如果出现“Windows 已保护你的电脑”，点“更多信息”，再点“仍要运行”。"],
    "linux": ["第一次打开：tar 解压会保留可执行权限。需要能用 Vulkan 或 OpenGL 的显卡驱动。"]}
ENTER = {"macos": "cd '<这个文件夹>'", "linux": "cd '<这个文件夹>'", "windows": "Set-Location '<这个文件夹>'"}
TERMINAL = {"macos": "终端（Terminal）", "linux": "终端", "windows": "PowerShell"}


def start_here(target: str, bundle_name: str, sha: str, subject: str, archive: str | None,
               smoke: dict[str, str], overlay_state: str) -> str:
    """The operator's start page for one target, in Chinese (the operator's language; CLAUDE.md §2.1 governs
    Markdown, and this is a plain-text note beside a local bundle, never a specification). Every path is
    relative to the target folder, so the folder can be moved (I-TB-5). Windows pages end lines with CRLF."""
    kind = family(target)
    lines = [f"MineWorld 本地试玩包（{target}）— {sha[:8]} {subject}", "",
             f"1. 打开{TERMINAL[kind]}，先进入这个文件夹（START-HERE.txt 所在的文件夹）：", "",
             f"   {ENTER[kind]}", "",
             "   下面每一行都必须在这个文件夹里运行：在别的地方运行，会打开一个空的用户文件夹，玩到的是默认世界。"]
    if kind == "linux":
        lines += ["   如果它是一个 MineWorld-trial-*.zip，先解压：unzip <zip>；没有 unzip 时用",
                  "   python3 -m zipfile -e <zip> .  ，再进入解压出来的文件夹。"]
    else:
        lines += ["   如果它是一个 MineWorld-trial-*.zip，先解压（双击，或“全部解压缩”），再进入解压出来的文件夹。"]
    lines.append("")
    if archive:
        lines += ["2. 第一次：把游戏解压到 bundle 文件夹：", "", f"   {UNPACK[kind].format(archive=archive)}", ""]
    lines += ["3. 选一种模式，把那一行粘贴进去启动。三种模式都玩 Market Town，共用一个试玩存档（trial-data），",
              "   和你平时的 MineWorld 存档分开，所以 2D 里做过的事，换到 3D 还在。", ""]
    for label, product, file, mode in MODES:
        verified = smoke.get(mode) in ("local", "ci")
        heading = f"{label}：" if verified else \
            f"{label}（未经验证：这一版的自动检查没有通过这个模式，结果是 {smoke.get(mode)}）："
        lines += [heading, f"   {start_line(target, bundle_name, product, file)}", ""]
    lines += ["2D + 3D 里，2D 窗口是你（visitor），3D 窗口是 Wes Calloway（wanderer），他是镇上有自己日程的人。",
              "单独的 2D 和 3D 都是 visitor。", "",
              "注意：3D 的 Market Town 还没有通过启动时间检查（Q-LS7），所以正式版的 3D 默认还是 Social Café。",
              "这个试玩包用 trial-data/cognition/profile.toml 让三种模式都打开 Market Town，游戏本身一个字节也没改。",
              "请顺便记下 3D 从启动到看到画面用了多少秒。", "",
              "关掉这个模式的所有窗口，本地服务器会保存并停止。再运行任意一行，就接着上次的存档玩。",
              "换模式前先关掉当前模式。要从头开始，在那一行最后加上 --fresh（不要删 trial-data，里面有试玩设置）。", ""]
    if overlay_state != "written":
        lines += ["trial-data/cognition/profile.toml 是你自己原来的文件，试玩脚本没有改它。", ""]
    lines += FIRST_OPEN[kind] + ["",
              "3D：WASD 移动，鼠标看方向，Shift 慢跑，Space 跳，V 切换视角，Esc 打开菜单（退出也在这里）。",
              "2D：点地面走过去，点人物打开菜单，点座位走过去坐下；点自己可以站起来。", "",
              "人物由简单规则控制，不需要模型，也不需要网络或付费接口。",
              "这是本地试玩包，不是正式发布。精确版本、每一步命令和文件校验见 manifest.json。", ""]
    return ("\r\n" if kind == "windows" else "\n").join(lines)


# ------------------------------------------------------------------------------------------ smoke results



def local_smoke(text: str, modes: tuple[str, ...]) -> dict[str, str]:
    """Each mode's verdict from `package.py smoke` output: `local` only when its entry-point step and the clean
    exit after it both passed (I-TB-4)."""
    seen = trial_sources.smoke_pairs(text)
    return {mode: "not-run" if mode not in modes or seen[mode] is None else
            "local" if seen[mode] == "pass" else "local-failed" for mode in ("2d", "3d", "both")}


# -------------------------------------------------------------------------------------------- 3D timing

def first_view(bundle: Path, user: Path, wait: float = 180.0) -> dict[str, object]:
    """Opens the 3D launcher once, as the operator's START-HERE line does, on its own user folder with the trial
    profile; after `wait` seconds asks the 3D client to quit as a player would (an Apple Event `quit`, so the
    client leaves and the launcher saves and stops the server), then reads the logs. The exported client buffers
    its standard output and writes it when it exits, so its `[startup]` lines (`clients/shared/loading/
    loading.gd`) are read afterwards. The window opens on this machine's screen while it runs."""
    profile = user / "cognition" / "profile.toml"
    if not profile.exists():
        profile.parent.mkdir(parents=True, exist_ok=True)
        profile.write_text(PROFILE_TOML, encoding="utf-8")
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
            "server_world": lines("*-server.log", PLAYED_WORLD)[:1],
            "saves": sorted(p.name for p in (user / "saves").iterdir()) if (user / "saves").is_dir() else [],
            "launcher_log": lines("*-launch.log", ""), "quit_cleanly": quit_cleanly}


def local_bundle_of(trial: Path) -> Path:
    """The unpacked macOS bundle of a local trial: `<target>/bundle/` (schema 2) or `bundle/` (schema 1)."""
    for place in (trial / LOCAL_TARGET / "bundle", trial / "bundle"):
        found = sorted(place.glob(f"MineWorld-*-{LOCAL_TARGET}"))
        if len(found) == 1:
            return found[0]
    raise Failure(f"{trial} holds no single unpacked {LOCAL_TARGET} bundle")


def measure(trial: Path) -> int:
    """`--measure`: the first-view check on a local trial already built, recorded in its manifest."""
    manifest = json.loads((trial / "manifest.json").read_text(encoding="utf-8"))
    try:
        bundle = local_bundle_of(trial)
    except Failure as error:
        print(f"trial_bundle.py: {error}", file=sys.stderr)
        return 1
    result = first_view(bundle, trial / f"first-view-{int(time.time())}")
    manifest.setdefault("first_view_3d_runs", []).append(result)
    (trial / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0 if result["first_view_line"] and result["client_world"] else 1


# ---------------------------------------------------------------------------------------- one target

def finish_target(folder: Path, target: str, bundle_name: str, sha: str, subject: str, entry: dict,
                  archive: str | None) -> list[str]:
    """Everything a target folder gets beside its bundle: the overlay, START-HERE.txt and its own manifest.
    Returns the problems that make the trial FAIL (an overlay not on Market Town, 2D or 3D not verified)."""
    overlay = write_overlay(folder)
    entry["overlay"] = overlay
    smoke = entry["smoke"]
    (folder / "START-HERE.txt").write_bytes(
        start_here(target, bundle_name, sha, subject, archive, smoke, overlay["state"]).encode("utf-8"))
    problems = overlay_problems(overlay)
    problems += [f"{target}: {mode} is {smoke[mode]}, not verified" for mode in ("2d", "3d")
                 if smoke.get(mode) not in ("local", "ci")]
    entry["problems"] = problems
    (folder / "manifest.json").write_text(json.dumps({"schema": SCHEMA, "source_sha": sha, "subject": subject,
                                                      "target": target, **entry}, indent=1) + "\n",
                                          encoding="utf-8")
    return problems


def carry_zip(folder: Path, out: Path, name: str) -> dict[str, object]:
    """The target folder as one stored zip under a top folder `name`, to move it to the machine it is for."""
    path = out / f"{name}.zip"
    with zipfile.ZipFile(path, "w", zipfile.ZIP_STORED) as z:
        for file in sorted(p for p in folder.rglob("*") if p.is_file()):
            z.write(file, f"{name}/{file.relative_to(folder).as_posix()}")
    return {"name": path.name, "bytes": path.stat().st_size, "sha256": trial_sources.sha256_file(path)}


# ---------------------------------------------------------------------------------------- local build

def place_bundle(source: Path, folder: Path) -> Path:
    """Moves the one bundle `package.py assemble` left in `source` to `<target folder>/bundle/`."""
    built = sorted((source / "target" / "package" / LOCAL_TARGET).glob(f"MineWorld-*-{LOCAL_TARGET}"))
    if len(built) != 1:
        raise Failure(f"expected one assembled bundle, found {[p.name for p in built]}")
    bundle = folder / "bundle" / built[0].name
    bundle.parent.mkdir(parents=True, exist_ok=True)
    shutil.move(str(built[0]), bundle)
    return bundle


def local_build(args, sha: str, subject: str, out: Path, record: Recorder, manifest: dict) -> list[str]:
    if platform.system() != "Darwin":
        raise Failure("a local trial build is macos-universal; run it on macOS, or use --from-run")
    source, folder = out / "source", out / LOCAL_TARGET
    checkout(sha, source, record)
    assemble = [sys.executable, "scripts/package.py", "assemble", "--target", LOCAL_TARGET, "--clients", "2d,3d",
                "--godot", args.godot, "--no-archive"]
    if args.godot_notices:
        assemble += ["--godot-notices", str(Path(args.godot_notices).resolve())]
    record.run("assemble", assemble, cwd=source)
    bundle = place_bundle(source, folder)
    smoke = {"2d": "not-run", "3d": "not-run", "both": "not-run"}
    if args.smoke:
        record.run("smoke", [sys.executable, "scripts/package.py", "smoke", str(bundle),
                             "--modes", "2d,3d,both"], cwd=source, check=False)
        smoke = local_smoke(Path(record.steps[-1]["log"]).read_text(encoding="utf-8"), ("2d", "3d", "both"))
    files = files_of(bundle)
    entry: dict[str, object] = {"source": "local build", "bundle": {"name": bundle.name}, "files": files,
                                "bundle_files": len(files), "bundle_bytes": sum(int(f["bytes"]) for f in files),
                                "smoke": smoke, "smoke_evidence": "package.py smoke log in logs/"}
    problems = finish_target(folder, LOCAL_TARGET, bundle.name, sha, subject, entry, None)
    if args.first_view:
        entry["first_view_3d"] = first_view(bundle, out / "first-view-data")
    manifest["targets"] = {LOCAL_TARGET: entry}
    return problems


# -------------------------------------------------------------------------------------------- from a run

def host_target() -> str | None:
    system, machine = platform.system(), platform.machine().lower()
    if system == "Darwin":
        return "macos-universal"
    if system == "Windows":
        return "windows-x86_64"
    if system == "Linux":
        return "linux-arm64" if machine in ("aarch64", "arm64") else "linux-x86_64"
    return None


def from_run(args, rev_sha: str | None, out: Path, record: Recorder, manifest: dict,
             run: trial_sources.Runner) -> tuple[str, list[str]]:
    """§3.2: the run checked, each target downloaded, checked and laid out. Returns the source sha and the
    problems that make the trial FAIL."""
    targets = [t.strip() for t in args.targets.split(",")] if args.targets else list(trial_sources.TARGETS)
    unknown = [t for t in targets if t not in trial_sources.TARGETS]
    if unknown:
        raise Failure(f"unknown target(s) {unknown}; known: {', '.join(trial_sources.TARGETS)}")
    facts = trial_sources.run_facts(args.from_run, run)
    described = trial_sources.check_run(facts, targets, rev_sha, run)
    described["draft_release"] = trial_sources.draft_release(args.from_run, run)
    created = facts.get("created_at")
    if created:
        expiry = datetime.datetime.fromisoformat(created.replace("Z", "+00:00")) + \
            datetime.timedelta(days=trial_sources.RETENTION_DAYS)
        described["artifacts_expire"] = expiry.isoformat()
    manifest["run"] = described
    sha = described["head_sha"]
    subject = run(["git", "log", "-1", "--format=%s", sha])[1].strip()
    manifest.update(source_sha=sha, subject=subject)
    problems: list[str] = []
    entries: dict[str, object] = {}
    manifest["targets"] = entries  # filled as each target passes, so a refusal still shows the ones done
    for target in targets:
        download = out / "download" / target
        trial_sources.download(args.from_run, target, download, run)
        archive = trial_sources.archive_in(download, target)
        listed = trial_sources.listing(archive, windows=target.startswith("windows"))
        if not listed["digest_ok"] or listed["target"] != target:
            raise Failure(f"{archive.name}: BUNDLE.toml names {listed['target']!r} with files_sha256 "
                          f"{listed['files_sha256']}, but its files digest to {listed['computed_sha256']}")
        folder = out / target
        folder.mkdir(parents=True, exist_ok=True)
        for file in (archive, archive.with_name(archive.name + ".sha256")):
            shutil.copy2(file, folder / file.name)
        logs = {leg: trial_sources.smoke_log(args.from_run, leg, out / "download" / "smoke-logs", run)
                for leg in trial_sources.SMOKE_LEGS[target]}
        smoke = trial_sources.ci_smoke(facts, target, logs)
        evidence = {"legs": [f"smoke ({leg})" for leg in trial_sources.SMOKE_LEGS[target]],
                    "api_steps": trial_sources.step_conclusions(facts, target),
                    "logs": {leg: trial_sources.smoke_pairs(text) if text is not None else "missing"
                             for leg, text in logs.items()}, "local": None}
        if args.smoke and target == host_target():
            record.run(f"smoke-{target}", [sys.executable, "scripts/package.py", "smoke", str(folder / archive.name),
                                           "--modes", "2d,3d,both", "--sums",
                                           str(folder / (archive.name + ".sha256"))], cwd=ROOT, check=False)
            local = local_smoke(Path(record.steps[-1]["log"]).read_text(encoding="utf-8"), ("2d", "3d", "both"))
            # A mode smoked here records this machine's verdict; a mode not run here keeps the CI's.
            smoke = {mode: smoke[mode] if local[mode] == "not-run" else local[mode] for mode in smoke}
            evidence["local"] = {"modes": local, "log": "logs/" + Path(str(record.steps[-1]["log"])).name}
        entry: dict[str, object] = {
            "source": f"run {args.from_run}",
            "archive": {"name": archive.name, "bytes": archive.stat().st_size,
                        "sha256": trial_sources.sha256_file(archive)},
            "bundle": {"name": listed["top"], "version": listed["version"], "files_sha256": listed["files_sha256"],
                       "digest_ok": listed["digest_ok"], "links": listed["links"]},
            "files": listed["files"], "bundle_files": len(listed["files"]),
            "bundle_bytes": sum(int(f["bytes"]) for f in listed["files"]),
            "smoke": smoke, "smoke_evidence": evidence}
        problems += finish_target(folder, target, listed["top"], sha, subject, entry, archive.name)
        entry["carry"] = carry_zip(folder, out, f"MineWorld-trial-{sha[:8]}-{target}")
        entries[target] = entry
    manifest["targets"] = entries
    if not args.keep_download:
        shutil.rmtree(out / "download", ignore_errors=True)
    return sha, problems


# ----------------------------------------------------------------------------------------------- main

def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--root", help="the folder that holds every trial, one folder each")
    parser.add_argument("--self-test", action="store_true", help="check this script's own parts and exit")
    parser.add_argument("--measure", metavar="TRIAL",
                        help="only time the 3D first view of an existing local trial's bundle, into its manifest")
    parser.add_argument("--rev", help="the commit to build (default origin/main), or that the run must be of")
    parser.add_argument("--from-run", metavar="RUN_ID", help="take every target's archive from this release-"
                        "workflow dry run instead of building here")
    parser.add_argument("--targets", help="with --from-run: a comma list (default: all four)")
    parser.add_argument("--keep-download", action="store_true", help="with --from-run: keep download/")
    parser.add_argument("--godot", default=os.environ.get("GODOT", "godot"))
    parser.add_argument("--godot-notices", help="a folder with Godot's LICENSE.txt and COPYRIGHT.txt "
                        "(default: package.py fetches them with gh)")
    parser.add_argument("--smoke", action="store_true", help="run package.py smoke (with --from-run: on the "
                        "host's own target)")
    parser.add_argument("--first-view", action="store_true",
                        help="local build: open the 3D launcher once on Market Town and time its first view")
    parser.add_argument("--keep-source", action="store_true", help="keep the checkout after the build")
    parser.add_argument("--manifest-only", action="store_true",
                        help="remove the bundles once the manifest is written (a timed dry run)")
    args = parser.parse_args(argv)
    if args.self_test:
        import trial_selftest
        return trial_selftest.main()
    if args.measure:
        return measure(Path(args.measure).resolve())
    if not args.root:
        parser.error("--root is required unless --measure is given")
    record = Recorder(Path(args.root).resolve() / "_pending" / "logs")
    rev_sha = output(["git", "rev-parse", "--verify", f"{args.rev}^{{commit}}"]) if args.rev else None
    if args.from_run:
        code, text = record.capture(["gh", "api", f"repos/{{owner}}/{{repo}}/actions/runs/{args.from_run}",
                                     "--jq", ".head_sha"])
        stamp_sha = text.strip() if code == 0 and text.strip() else "unknown0"
    else:
        rev_sha = rev_sha or output(["git", "rev-parse", "--verify", "origin/main^{commit}"])
        stamp_sha = rev_sha
    out = Path(args.root).resolve() / f"{datetime.date.today():%Y%m%d}-{stamp_sha[:8]}"
    if out.exists() and any(out.iterdir()):
        print(f"trial_bundle.py: {out} already exists; choose another --root or remove it", file=sys.stderr)
        return 1
    out.mkdir(parents=True, exist_ok=True)
    record.logs = out / "logs"
    manifest: dict[str, object] = {
        "schema": SCHEMA, "rev": args.rev, "source_sha": rev_sha, "from_run": args.from_run,
        "started": datetime.datetime.now().astimezone().isoformat(timespec="seconds"),
        "tools": tool_versions(None if args.from_run else args.godot), "steps": record.steps}
    started = time.monotonic()
    verdict, problems = "FAIL", []
    try:
        if args.from_run:
            _sha, problems = from_run(args, rev_sha, out, record, manifest, record.capture)
        else:
            subject = output(["git", "log", "-1", "--format=%s", rev_sha])
            manifest["subject"] = subject
            problems = local_build(args, rev_sha, subject, out, record, manifest)
        verdict = "FAIL" if problems else "PASS"
        if problems:
            manifest["failure"] = "; ".join(problems)
            print("trial_bundle.py: " + "; ".join(problems), file=sys.stderr)
    except (Failure, trial_sources.Refused, OSError, subprocess.CalledProcessError, ValueError) as error:
        manifest["failure"] = str(error)
        print(f"trial_bundle.py: {error}", file=sys.stderr)
    finally:
        manifest["verdict"] = verdict
        manifest["seconds"] = round(time.monotonic() - started, 1)
        source = out / "source"
        if source.exists() and not args.keep_source:
            record.run("remove-source", ["git", "worktree", "remove", "--force", str(source)], cwd=ROOT,
                       check=False)
        if args.manifest_only:
            for bundle_dir in out.glob("*/bundle"):
                shutil.rmtree(bundle_dir)
                manifest["bundle_removed"] = True
        (out / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
        shutil.rmtree(Path(args.root).resolve() / "_pending", ignore_errors=True)
        print(f"[trial] {verdict} in {manifest['seconds']} s; manifest {out / 'manifest.json'}")
    return 0 if verdict == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
