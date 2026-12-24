#!/usr/bin/env python3
"""Godot in CI: the pinned download, the 3D slice probes' parsed verdicts, and the coverage check.

`docs/DECISIONS.md` DEP-45 and ARC-83; `pr-13c-nightly.md` §3.4.

    python3 scripts/ci_godot.py fetch --dest DIR [--github-env FILE --github-path FILE]
        The official Godot build for this OS (VERSION below), downloaded with the standard library and
        refused unless its SHA-512 equals the value pinned here — never the release's own SHA512-SUMS.txt,
        which would only detect corruption, not a replaced asset. Unpacked into DIR (kept when DIR already
        holds this exact pin, the cache's case), `--version` checked, then `GODOT` and a `godot` command on
        PATH exported for the steps after it. Windows uses the archive's `_console.exe`.
    python3 scripts/ci_godot.py templates
        The official export templates of the same version (DEP-41), refused unless the archive's SHA-512
        equals TEMPLATES' pin. Only this OS's templates (and `version.txt`) are unpacked, into Godot's
        per-user templates folder, where `--export-release` looks; kept when that folder already holds this
        exact pin. Used by the release dry run (`.github/workflows/release.yml`, step-23 §5).
    python3 scripts/ci_godot.py slice [--limit SECONDS] MODE-FLAGS ...
        `./mineworld-slice MODE-FLAGS` with its output streamed and its verdict parsed. Failed checks now
        raise the probe exit status (F-RC-7), but zero alone does not prove completion. The printed
        verdict remains the semantic authority: PASS needs exactly one `all <mode> checks
        pass` line and no line beginning `FAIL`; a `<n> <MODE> CHECKS FAILED` line or a `FAIL` line is
        FAIL; neither summary (an early return, a crash, a hang killed at the limit) is INCONCLUSIVE.
        A `--sit-points` run also needs exactly one `bodies N requested, M not built` line with N > 0 and
        M = 0, or it is FAIL (`seat_bodies_failures`).
        Exits 0, 1 or 3, and writes the decisive lines to artifacts/nightly/probe-<mode>.txt.
    python3 scripts/ci_godot.py tests
        The ignored Godot tests, one at a time (`--test-threads=1`: each starts Godot and a server), with
        this OS's named skips (SKIPS below), through `ci_repeat.py` once so that a failing test is named in
        artifacts/nightly/clients-tests.txt; the skips and their reasons go to artifacts/nightly/notes.txt.
        Where a connected 3D test runs, one unjudged launch of the 3D slice first warms its caches (ARC-149).
    python3 scripts/ci_godot.py tests [--impact] --shard K/N
        The same, over shard K of N of the test targets, partitioned by GODOT_WEIGHTS (ARC-110's rule).
        `--impact` (a pull request's `impact-godot` job) leaves out IMPACT_OWN_JOB's targets, which run in
        their own job as in a full run (`client_far_field` in ci.yml's `farfield`).
    python3 scripts/ci_godot.py warm-up
        The connected 3D warm-up alone (#749), as `tests` runs it first: not a check, exits 0, and WARNs
        when the client never reached `client scene visible`.
    python3 scripts/ci_godot.py coverage
        Lists the ignored Godot tests (`cargo test … -- --ignored --list`) and fails if none is found, if
        a skip below names a test that does not exist, or if a test is skipped on every OS (QC-5).
    python3 scripts/ci_godot.py --self-test

Standard library only.
"""

from __future__ import annotations

import hashlib
import os
import platform
import re
import shutil
import stat
import subprocess
import sys
import threading
import time
import urllib.request
import zipfile
from pathlib import Path

import ci_shard
from ci_repeat import render as render_samples
from ci_repeat import repeat

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "artifacts" / "nightly"

# The one pinned Godot (DEP-45; shared with S23's export job, step-23 §16.4). Pinned 2026-10-10 from the
# release's SHA512-SUMS.txt (godotengine/godot-builds, tag 4.7.2-stable) and cross-checked once by
# downloading the macOS archive and hashing it; a Godot upgrade changes this block and nothing else.
VERSION = "4.7.2-stable"
VERSION_PREFIX = "4.7.2.stable.official"
RELEASE = f"https://github.com/godotengine/godot-builds/releases/download/{VERSION}"
ASSETS = {
    "Linux": ("Godot_v4.7.2-stable_linux.x86_64.zip",
              "9aa00f7a605200940bce3027a567b782f49bd8e940dd06ae9e987bd65aee1b14"
              "67edd56ed84fcdcbdd44354bf613bdbb4e5d2913e925850368e150c59ed54c65",
              "Godot_v4.7.2-stable_linux.x86_64"),
    "Darwin": ("Godot_v4.7.2-stable_macos.universal.zip",
               "38aa16e5bba2083941fc5b3e54be0089bd4cc35e32415f5b9fd9a8a6a7b98182"
               "55d44532ea8ef94b5aef56c4b407c2d634fa4f657e4ebe681ebbf59b7bac69ca",
               "Godot.app/Contents/MacOS/Godot"),
    "Windows": ("Godot_v4.7.2-stable_win64.exe.zip",
                "83decd58fdf67b9d657958a1ae6bf1929c20785315a81effe245874cdc57acb7"
                "09bf868e00778a96984338c1b29dafdb453c6847747694621c6ecf5da2259993",
                "Godot_v4.7.2-stable_win64_console.exe"),
}
# The export templates of the same release (DEP-41: the value in its SHA512-SUMS.txt, read 2026-10-10 and
# again 2026-10-26). The archive holds every platform's templates under `templates/`; each OS keeps only
# its own, whose names start with the prefix below.
TEMPLATES = ("Godot_v4.7.2-stable_export_templates.tpz",
             "ca4d71c4d7b81dfc15d1a98baa07534aa95b03fdda78a0075b06672e1648d2e5"
             "f40980c9adc28d23e1b92e732ee7bf3461997aa804af74ec2fcd7a93ccb84079")
TEMPLATE_PREFIX = {"Linux": "linux_", "Darwin": "macos", "Windows": "windows_"}

# The ignored Godot tests (F-13c-4) and the OSes on which one is skipped by name, each with its reason
# (QC-5: only a test that cannot show a window on that leg, and only while it passes on another leg the
# same night; the coverage check refuses a test skipped everywhere). Evidence: pr-13c-nightly.md §12.2
# F-13c-impl-2 (runs 38091440131 and 38094430653).
GODOT_TESTS = ["client_2d", "client_2d_interact", "client_2d_interact_stub", "client_settings",
               # RL-e0: the rendered far-field checks of both clients and the two validators' agreement
               "client_far_field",
               # S12 13f (ARC-346): Demo A — the 2D report is what is drawn, on two worlds
               "demo_a",
               # S35 N-e2 (AC-S35-10): the 3D slice's needs rows equal the oracle, per fixture and locale
               "needs_rows_parity",
               # S14 16f-b (ARC-52): the one span function that cuts every wall built from disclosure
               "client_3d_spans",
               # #609 (#657 review): a player's close of the 3D client always closes, headless
               "client_3d_close",
               # S30-f (AC-f-1): the 2D glance, inspect list and own sheet equal the hand-written oracle
               "client_2d_attributes",
               # S29-e (AC-e-1): the shared station fixture rules, headless
               "client_station",
               # The 2D panels name every item of every shipped world's recorded observations by its
               # item-catalogue name, never `item <id>`
               "item_names",
               # S33-d (AC-d-10, ARC-177): the 3D client's depiction reader agrees with the validator
               "client_depiction",
               # S33-f (AC-f-4, ARC-145): the 2D and 3D clients draw the same person on a contested seat
               "client_sit_rule",
               # S34-e (I-e-3, S34-B, SD-e-4): the shared sit chain, pose/depiction loader and 2D seated
               # sprite checks; and the live 2D click-walk-sit-stand lifecycle on two hosted worlds (AC-e-3/7)
               "client_sit_checks", "client_2d_sit",
               # S34-f (AC-34f-1): a 2D sitter seen by the 3D client walking, turning, sitting down and standing
               # up (Social Café, Lakeside); (AC-34f-2/3, AC-S34-8) the 3D player sits and stands by E and the
               # movement keys on two worlds, and the 2D click and 3D E on one seat send one sit's semantic core
               "client_3d_sit_observer", "client_3d_sit_player",
               # S14 16e (ARC-347): Demo B — AC-13 and AC-15 with the real 2D and 3D clients, and "one
               # world, two views" (the 3D runs take the ARC-291 low-cost flags like every slice launch)
               "ac13_clients", "ac15_clients", "shown_parity",
               # N2-C4 (ARC-374): both clients sleep until morning and the host runs the night fast. In no job until
               # 2026-12-24, so #852 broke all six tests unseen
               "client_advance"]
# Test files with an ignored test that needs Godot and that no job runs, each with its reason. Any other such file
# must be in GODOT_TESTS or named by a layer of ci_layer.py, and a workflow must run that layer (`unrun_failures`, in
# the self-test), so a new one cannot be left out silently as client_advance was. The list may only shrink: giving a
# file a job removes it here.
_NO_JOB = "no job has run it (#913)"
GODOT_NOT_RUN: dict[str, str] = {
    **dict.fromkeys(["client_2d_bodies", "client_2d_many", "client_2d_occupancy", "client_2d_station",
                     "client_3d_market", "client_3d_undrawn", "client_trade", "drawn_speed_3d", "label_declutter",
                     "label_declutter_2d", "layout_coverage"], _NO_JOB),
    "request_rate_2d": "an operator's machine only, as its tests say",
}
# Such a file declares a shared Godot test module and ignores a test in any form, or its ignore reason names Godot.
GODOT_MODULE = re.compile(r"^\s*mod godot[23]d;", re.MULTILINE)
ANY_IGNORE = re.compile(r"#\[\s*(?:ignore\b|cfg_attr\([^\]]*\bignore\b)")
GODOT_IGNORE = re.compile(r'\bignore\s*=\s*"[^"]*\bGodot\b')
# A layer that a workflow runs: an action's `layer:` input, a matrix's `layers:`, or `ci_layer.py <layer>` in a step.
WORKFLOW_LAYERS = re.compile(r"""(?:\blayers?:\s*["']?|\bci_layer\.py\s+)([a-z0-9][a-z0-9 -]*)""")
# Godot test targets that a pull request's impact run gives their own job, never an `impact-godot` shard
# (`tests --impact`), as a full run does: `client_far_field`'s 3D renders take about 63 min on lavapipe
# (#657's proof run 46555274059: 3 756 s), so in a 60-minute impact shard they ran out the clock
# (#668, run 47596392479, job 145914412559), while ci.yml's `farfield` job (90 min) runs them.
IMPACT_OWN_JOB: dict[str, str] = {"client_far_field": "farfield"}
# #746: the nightly `clients` jobs on these OSes leave IMPACT_OWN_JOB's targets out too, as an impact run does: since
# #657 `client_far_field`'s other tests finish and take an hour or more on lavapipe and WARP, which outran
# clients-linux-2 (75 min) and clients-windows (100 min) in nightly 47687140210. The nightly runs the target in
# farfield-linux (layer `farfield`) and farfield-windows (layer `farfield-3d`). macOS keeps it in clients-mac (69 min
# in all that night), with its two 3D sector checks skipped by name as before.
OWN_JOB_SYSTEMS = frozenset({"Linux", "Windows"})
# Seconds per Godot test target, for `tests --shard K/N` (ARC-110's rule, ci_shard.partition): the wall time
# between cargo's `Running` lines on macos-26 in nightly 40412844680 (2026-10-26). Linux matched macOS within
# 3 % per target on the night both ran whole (39676698282, 2026-10-21), so one table serves both. ac13_clients
# failed in 0.5 s that night; its 300 s is ac15_clients' per-test cost (~45 s for each of the two clients)
# times its three tests, an estimate until a green night measures it. demo_a's 420 s is a local time, since its story
# walks at real time again (#902). A target missing here weighs
# ci_shard.DEFAULT_WEIGHT and still lands in exactly one shard. Linux runs the Godot tests as two shards
# because, unsharded beside the probes, the job outran its 75 minutes (nightly 40412844680), and
# Windows since 2026-12-24, because whole they took 83 of its job's 100 minutes. A Windows runner is about twice as
# slow, evenly enough for one table: its two shards measured 2 536 s and 2 116 s in nightly 51632827041.
GODOT_WEIGHTS: dict[str, int] = {
    "client_settings": 1139, "client_far_field": 411, "ac13_clients": 300, "client_2d": 291, "demo_a": 420,
    "shown_parity": 170, "ac15_clients": 128, "client_2d_interact": 89, "client_2d_interact_stub": 31,
    "client_sit_rule": 13, "client_2d_sit": 40, "client_sit_checks": 135, "client_station": 9, "client_2d_attributes": 8, "item_names": 5,
    "client_depiction": 4, "needs_rows_parity": 2,
    # S34-f: local wall times on an M-series Mac (2026-11-30, pr-s34f ledger session 9) until a night measures
    # them; client_sit_checks grew from 15 s with S34-f's seat_measure_check (the reference body measured on
    # five seats in four surroundings)
    "client_3d_sit_player": 199, "client_3d_sit_observer": 103,
    # its first run, on an M-series Mac (2026-12-24)
    "client_advance": 136,
}
# SET-b's connected 3D settings tests. They hung on llvmpipe and on WARP (nightly 38919486641: fewer than 12
# frames in 240 s; ARC-149) and were skipped there. Since ARC-291 every harness launch of the slice passes
# `--aniso=off --render-cost=low` (half render scale, GI none, no shadows, SSAO or glow), so they run on all
# three OSes again. A connected 3D test about to run triggers the 3D warm-up below.
_SOFTWARE_3D_TESTS = ("three_d_switches_language_live_and_settings_never_reach_the_server",
                      "three_d_settings_never_reach_the_server",
                      "three_d_controls_apply_live_and_persist")
# RL-e0 R-FF-1 (ruled 2026-10-15, operator in the primary session: (b), then (a)): the 3D rendered far-field
# check runs where its job can finish it -- alone on Windows in the nightly `farfield-windows` job (DEDICATED
# below; 2026-10-18, after it outran clients-windows' 75 min) and in ci.yml's per-PR `farfield` job on Linux
# (42 min alone, job 50 min) -- and is skipped by name in every nightly `clients` job
# (pr-rl-e0-far-field-mandatory.md E-FF-CI-2, F-FF-CI-3). It is not one of the connected tests above, so it
# does not trigger the 3D warm-up (ARC-149).
_FAR_FIELD_3D = "three_d_far_field_closes_every_open_sector"
# S33-d AC-d-1: the same check on Lakeside drawn from its depiction file; the same legs as R-FF-1's, except
# that the per-PR Linux `farfield` job, already 42 of its 50 min with the café's, leaves it to the nightly
# Windows job (ci_layer.py farfield, farfield-3d).
_FAR_FIELD_3D_LAKESIDE = "three_d_lakeside_far_field_closes_every_open_sector"
SKIPS: dict[str, dict[str, str]] = {
    "Linux": {_FAR_FIELD_3D: "(R-FF-1) 42 min on lavapipe does not fit beside the other Godot tests in 75 min; "
                             "it runs in ci.yml's per-PR `farfield` job on Linux instead",
              _FAR_FIELD_3D_LAKESIDE: "(S33-d, R-FF-1) as the café's check; it runs alone on Windows nightly"},
    "Darwin": {_FAR_FIELD_3D: "(R-FF-1) the hosted runner's first import of the 3D project takes about 45 min, "
                              "so the check cannot finish in the job; it runs on Windows here, on Linux per PR, "
                              "and locally on a Mac (18 s)",
               _FAR_FIELD_3D_LAKESIDE: "(S33-d, R-FF-1) as the café's check; it runs alone on Windows nightly"},
    "Windows": {_FAR_FIELD_3D: "(R-FF-1) runs alone in the nightly `farfield-windows` job (120 min): on D3D12 "
                               "WARP it outran clients-windows' 75 min (nightly 39099056342)",
                _FAR_FIELD_3D_LAKESIDE: "(S33-d) runs in the nightly `farfield-windows` job after the café's"},
}
# A test skipped in an OS's nightly `clients` job but run alone, on that OS, by its own job: the coverage
# check counts it as run there (the far-field 3D checks on Windows, R-FF-1; job farfield-windows, layer
# farfield-3d of ci_layer.py).
DEDICATED: dict[str, dict[str, str]] = {"Windows": {_FAR_FIELD_3D: "farfield-windows",
                                                    _FAR_FIELD_3D_LAKESIDE: "farfield-windows"}}
# QC-5b (primary ruling, 2026-10-10): windowed tests that fail on EVERY hosted leg for a recorded display
# reason are not run on hosted runners; they are the operator's milestone-F hand checks
# (docs/MVP_STATUS.md "Carried to milestone F"). The coverage check accepts exactly this list: any other
# test skipped everywhere is red. Evidence: pr-13c-nightly.md §12.2 F-13c-impl-2. "The slice hung" on all
# three runners still needs a root cause (F-13c-impl-5, owner: the 3D lane).
HOSTED_UNRUNNABLE: dict[str, str] = {
    "two_d_display_settings_take_effect":
        "software rendering on hosted Linux and Windows stays under the 30 fps cap uncapped (18.7, 14.1 fps); "
        "the macOS runner's screen gives a 1280x645 window, not 1280x720",
    "the_language_chosen_in_2d_is_in_the_3d_clients_first_frame":
        "'the slice hung' on all three hosted runners (llvmpipe, Apple Paravirtual, D3D12 WARP)",
}
# The names QC-5b ruled, and only those (primary ruling 2026-10-10, pr-13c-nightly.md §14.1; review
# F-13c-R1). HOSTED_UNRUNNABLE must equal this set: widening the list is a new ruling, recorded there
# first, never an edit here alone.
QC5B_RULED = frozenset({"two_d_display_settings_take_effect",
                        "the_language_chosen_in_2d_is_in_the_3d_clients_first_frame"})
OSES = ("Linux", "Darwin", "Windows")


def ignores_godot_tests(text: str) -> bool:
    """Whether a test file has an ignored test that needs Godot."""
    return bool(GODOT_IGNORE.search(text) or (GODOT_MODULE.search(text) and ANY_IGNORE.search(text)))


def godot_test_files() -> set[str]:
    """The CLI's test files with an ignored test that needs Godot; no other crate has one (2026-12-24)."""
    return {path.stem for path in (ROOT / "tools/cli/tests").glob("*.rs")
            if ignores_godot_tests(path.read_text(encoding="utf-8"))}


def workflow_layers(texts: list[str]) -> set[str]:
    """The words that the workflows give as layers, comments left out."""
    lines = [line for text in texts for line in text.splitlines() if not line.lstrip().startswith("#")]
    return {word for line in lines for found in WORKFLOW_LAYERS.findall(line) for word in found.split()}


def job_test_targets(layers: dict[str, list[list[str]]], used: set[str]) -> set[str]:
    """The test targets that the used layers run with `--ignored`: named in a command, or GODOT_TESTS by `tests`."""
    commands = [command for name, commands in layers.items() if name in used for command in commands]
    named = {command[command.index("--test") + 1] for command in commands
             if "--test" in command and "--ignored" in command}
    return named | (set(GODOT_TESTS) if ["python3", "scripts/ci_godot.py", "tests"] in commands else set())


def godot_job_targets() -> set[str]:
    """[`job_test_targets`] of this repository's layers and workflows."""
    import ci_layer  # here: ci_layer's own programs start this one
    texts = [path.read_text(encoding="utf-8") for path in sorted((ROOT / ".github/workflows").glob("*.yml"))]
    return job_test_targets(ci_layer.LAYERS, workflow_layers(texts))


def unrun_failures(files: set[str], run: set[str], not_run: dict[str, str]) -> list[str]:
    """Every ignored Godot test file is run by a job or listed as not run; never both, and no stale entry."""
    return ([f"{name}: ignored Godot tests that no job runs; add it to GODOT_TESTS or to a layer that a workflow runs"
             for name in sorted(files - run - set(not_run))]
            + [f"{name}: in GODOT_NOT_RUN, but a job runs it" for name in sorted(run & set(not_run))]
            + [f"{name}: in GODOT_NOT_RUN, but it has no ignored Godot test" for name in sorted(set(not_run) - files)])


def ruled_list_failures(unrunnable: dict[str, str]) -> list[str]:
    """The not-run list must be exactly the QC-5b ruling's names."""
    extra, missing = sorted(set(unrunnable) - QC5B_RULED), sorted(QC5B_RULED - set(unrunnable))
    return ([f"HOSTED_UNRUNNABLE names {', '.join(extra)}, which QC-5b did not rule "
             "(pr-13c-nightly.md §14.1): a wider list needs a new ruling first"] if extra else []) + \
           ([f"HOSTED_UNRUNNABLE lacks {', '.join(missing)}, which QC-5b ruled"] if missing else [])

SLICE_LIMIT = 900.0
# Every CI launch of the 3D slice (ARC-291): trilinear filtering, since the hosted macOS GPU binds samplers by
# slot and cannot bind the anisotropic repeat ones (16 and 17, past Metal's 0-15), and the low render cost a
# software rasteriser draws in time. The Rust harness passes the same pair (godot2d::SLICE_3D_CI).
SLICE_CI_FLAGS = ("--aniso=off", "--render-cost=low")
MODES = ("drive", "link", "target", "character", "scale", "settings")


class Unmet(Exception):
    """An expectation did not hold; the message names it."""


# ---------------------------------------------------------------------------------------------- fetch


def sha512(path: Path) -> str:
    digest = hashlib.sha512()
    with open(path, "rb") as file:
        for block in iter(lambda: file.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def unpack(archive: Path, into: Path) -> None:
    """zipfile, keeping each member's Unix mode (the executables) and its symbolic links."""
    with zipfile.ZipFile(archive) as bundle:
        for member in bundle.infolist():
            target = into / member.filename
            mode = (member.external_attr >> 16) & 0o177777
            if stat.S_ISLNK(mode):
                target.parent.mkdir(parents=True, exist_ok=True)
                os.symlink(bundle.read(member).decode("utf-8"), target)
                continue
            bundle.extract(member, into)
            if mode & 0o111:
                target.chmod(target.stat().st_mode | 0o111)


def fetch(dest: Path, system: str, env_file: str | None, path_file: str | None) -> int:
    if system not in ASSETS:
        raise Unmet(f"no Godot build is pinned for {system}")
    asset, pinned, executable = ASSETS[system]
    home = dest / VERSION
    marker = home / "PINNED-SHA512"
    if marker.is_file() and marker.read_text(encoding="utf-8").strip() == pinned and (home / executable).is_file():
        print(f"[godot] {asset}: already unpacked with the pinned SHA-512 (cache)", flush=True)
    else:
        shutil.rmtree(home, ignore_errors=True)
        home.mkdir(parents=True)
        archive = dest / asset
        began = time.monotonic()
        print(f"[godot] downloading {RELEASE}/{asset}", flush=True)
        try:
            with urllib.request.urlopen(f"{RELEASE}/{asset}", timeout=120) as answer, open(archive, "wb") as out:
                shutil.copyfileobj(answer, out, 1 << 20)
        except OSError as error:
            shutil.rmtree(home, ignore_errors=True)
            raise Unmet(f"download of {asset} failed: {error}") from error
        found = sha512(archive)
        if found != pinned:
            archive.unlink(missing_ok=True)
            shutil.rmtree(home, ignore_errors=True)
            raise Unmet(f"SHA-512 mismatch for {asset}: pinned {pinned}, downloaded {found}; nothing unpacked")
        unpack(archive, home)
        archive.unlink()
        marker.write_text(pinned + "\n", encoding="utf-8")
        print(f"[godot] {asset}: SHA-512 matches the pin; unpacked in {time.monotonic() - began:.1f} s", flush=True)
    binary = home / executable
    version = subprocess.run([str(binary), "--version"], capture_output=True, text=True, timeout=120)
    reported = (version.stdout or version.stderr).strip().splitlines()
    if version.returncode != 0 or not reported or not reported[-1].startswith(VERSION_PREFIX):
        raise Unmet(f"{binary} --version: exit {version.returncode}, {reported!r}; expected {VERSION_PREFIX}…")
    print(f"[godot] {binary}: {reported[-1]}", flush=True)
    # A `godot` command for the bash launchers (mineworld-slice, clients/protocol/run.sh).
    commands = home / "bin"
    commands.mkdir(exist_ok=True)
    command = commands / ("godot.exe" if system == "Windows" else "godot")
    if not command.exists():
        if system == "Windows":
            shutil.copy2(binary, command)
        else:
            command.symlink_to(binary)
    if env_file:
        with open(env_file, "a", encoding="utf-8") as out:
            out.write(f"GODOT={binary}\n")
    if path_file:
        with open(path_file, "a", encoding="utf-8") as out:
            out.write(f"{commands}\n")
    return 0


def templates_dir(system: str) -> Path:
    """Godot's per-user export templates folder for VERSION (Godot docs, "Exporting projects")."""
    if system == "Darwin":
        base = Path.home() / "Library" / "Application Support" / "Godot"
    elif system == "Windows":
        base = Path(os.environ["APPDATA"]) / "Godot"
    else:
        base = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local" / "share") / "godot"
    return base / "export_templates" / VERSION.replace("-", ".")


def templates(system: str) -> int:
    if system not in TEMPLATE_PREFIX:
        raise Unmet(f"no export templates are pinned for {system}")
    asset, pinned = TEMPLATES
    into = templates_dir(system)
    marker = into / "PINNED-SHA512"
    if marker.is_file() and marker.read_text(encoding="utf-8").strip() == pinned:
        print(f"[godot] {asset}: already unpacked into {into} with the pinned SHA-512 (cache)", flush=True)
        return 0
    shutil.rmtree(into, ignore_errors=True)
    into.mkdir(parents=True)
    archive = Path(os.environ.get("RUNNER_TEMP") or into.parent) / asset
    began = time.monotonic()
    print(f"[godot] downloading {RELEASE}/{asset}", flush=True)
    try:
        with urllib.request.urlopen(f"{RELEASE}/{asset}", timeout=120) as answer, open(archive, "wb") as out:
            shutil.copyfileobj(answer, out, 1 << 20)
        found = sha512(archive)
        if found != pinned:
            raise Unmet(f"SHA-512 mismatch for {asset}: pinned {pinned}, downloaded {found}; nothing unpacked")
        kept = 0
        with zipfile.ZipFile(archive) as bundle:
            for member in bundle.infolist():
                name = member.filename.removeprefix("templates/")
                if member.is_dir() or not (name == "version.txt" or name.startswith(TEMPLATE_PREFIX[system])):
                    continue
                (into / name).write_bytes(bundle.read(member))
                kept += 1
    except OSError as error:
        shutil.rmtree(into, ignore_errors=True)
        raise Unmet(f"download or unpack of {asset} failed: {error}") from error
    finally:
        archive.unlink(missing_ok=True)
    version = (into / "version.txt").read_text(encoding="utf-8").strip() if (into / "version.txt").is_file() else ""
    if version != VERSION.replace("-", "."):
        shutil.rmtree(into, ignore_errors=True)
        raise Unmet(f"{asset}: version.txt says {version!r}, expected {VERSION.replace('-', '.')!r}")
    marker.write_text(pinned + "\n", encoding="utf-8")
    print(f"[godot] {asset}: SHA-512 matches the pin; {kept} files for {system} in {into} "
          f"in {time.monotonic() - began:.1f} s", flush=True)
    return 0


# ---------------------------------------------------------------------------------------------- slice


SEAT_BODIES = re.compile(r"bodies +(\d+) requested, (\d+) not built\b.*")


def seat_bodies_failures(lines: list[str]) -> list[str]:
    """The seat gate's (`--sit-points`) body count, parsed and asserted: exactly one `bodies N requested, M not built`
    line, with N > 0 and M = 0 (PR S34-f, red team R6: a body it could not build is never a pass, whatever the
    summary line says)."""
    counts = [m for line in lines if (m := SEAT_BODIES.fullmatch(line.strip()))]
    if len(counts) != 1:
        return [f"FAIL the seat gate printed {len(counts)} `bodies N requested, M not built` lines, expected one"]
    requested, unbuilt = int(counts[0].group(1)), int(counts[0].group(2))
    if requested == 0 or unbuilt != 0:
        return [f"FAIL the seat gate built {requested - unbuilt} of {requested} requested bodies: {counts[0].group(0)}"]
    return []


def judge_probe(lines: list[str], seat: bool = False) -> tuple[str, list[str]]:
    """The probe's verdict from what it printed. The exit status never decides PASS. `seat`: a `--sit-points` run,
    whose body count is asserted too (`seat_bodies_failures`)."""
    passes = [line.strip() for line in lines if re.fullmatch(r"all [a-z]+ checks pass", line.strip())]
    failed = [line.strip() for line in lines if re.fullmatch(r"\d+ [A-Z]+ CHECKS FAILED", line.strip())]
    bare = [line.strip() for line in lines if line.strip().startswith("FAIL")]
    if seat:
        bare += seat_bodies_failures(lines)
    if failed or bare:
        return "FAIL", failed + bare[:20]
    if len(passes) == 1:
        return "PASS", passes
    if len(passes) > 1:
        return "INCONCLUSIVE", [f"{len(passes)} summary lines, expected one: {passes}"]
    return "INCONCLUSIVE", ["no summary line (an early return, a crash, or killed at the limit)"]


def slice_probe(flags: list[str], limit: float) -> int:
    modes = [flag[2:] for flag in flags if flag[2:] in MODES]
    name = "-".join(modes) or "probe"
    command = ["bash", str(ROOT / "mineworld-slice"), *flags, *SLICE_CI_FLAGS]
    print(f"[godot] $ {' '.join(command)} (limit {limit:.0f} s)", flush=True)
    lines: list[str] = []
    began = time.monotonic()
    process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                               start_new_session=os.name != "nt")

    def read() -> None:
        assert process.stdout is not None
        for raw in process.stdout:
            text = raw.decode("utf-8", errors="replace").rstrip("\r\n")
            lines.append(text)
            print(text, flush=True)

    reader = threading.Thread(target=read, daemon=True)
    reader.start()
    try:
        status: int | None = process.wait(timeout=limit)
    except subprocess.TimeoutExpired:
        status = None
        kill_group(process)
    reader.join(timeout=10)
    verdict, decisive = judge_probe(lines, seat="--sit-points" in flags)
    if status is None:
        decisive.append(f"killed at the {limit:.0f} s limit")
        verdict = "INCONCLUSIVE" if verdict == "PASS" else verdict
    detail = [f"probe {name}: {verdict} (exit {status}, {time.monotonic() - began:.0f} s)", *decisive]
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"probe-{name}.txt").write_text("\n".join([f"verdict {verdict}", *detail]) + "\n", encoding="utf-8")
    for line in detail:
        print(f"[godot] {line}", flush=True)
    return {"PASS": 0, "FAIL": 1}.get(verdict, 3)


def windows_godot_tree() -> list[str]:
    """Windows only: `ProcessId ParentProcessId Name` of every process whose name contains `godot`, from
    Win32_Process, so a log shows whether the real Godot is a child of the `_console.exe` being killed
    (#750 review R1). A listing that cannot run says so."""
    script = ("Get-CimInstance Win32_Process -Filter \"Name like '%godot%'\" | "
              "ForEach-Object { '{0} parent {1} {2}' -f $_.ProcessId, $_.ParentProcessId, $_.Name }")
    try:
        listed = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True,
                                timeout=60)
    except (OSError, subprocess.SubprocessError) as error:
        return [f"(no process tree: {error})"]
    return [line.strip() for line in listed.stdout.splitlines() if line.strip()] or \
        [f"(no Godot process listed; exit {listed.returncode} {listed.stderr.strip()[:200]!r})"]


def taskkill_report(pid: int, status: int, stdout: str, stderr: str, tree: list[str], fallback: bool) -> list[str]:
    """What kill_group prints about one `taskkill /T /F`: nothing when it succeeded (the mechanism was
    established on #750: run 47872447095, job 146815338594, lines 693-699); otherwise its exit, output and
    stderr, the Godot tree as it was at the kill, and whether the `process.kill()` fallback is used."""
    if status == 0:
        return []
    lines = [f"[godot] taskkill /T /F /PID {pid} failed: exit {status}; stdout {stdout.strip()!r}; "
             f"stderr {stderr.strip()!r}"]
    lines += [f"[godot] at the kill of {pid}: {line}" for line in tree]
    lines.append(f"[godot] falling back to process.kill() for {pid}, which ends the launched process only"
                 if fallback else f"[godot] {pid} had exited already; no fallback")
    return lines


def ps_state_alive(stdout: str, stderr: str) -> bool:
    """`ps -o stat= -p PID`'s answer: a zombie (Z) has exited; no line and no error means no such process
    (gone); no line with an error means ps could not tell, so it is counted alive (#750 review N7)."""
    state = stdout.strip()
    if state == "":
        return stderr.strip() != ""
    return not state.startswith("Z")


def open_failure_alive(error: int) -> bool:
    """Windows: OpenProcess failed. Only ERROR_INVALID_PARAMETER (87) means no such process; any other error
    (access denied, say) leaves it running as far as we know (#750 review N9)."""
    return error != 87


def exit_code_alive(read: bool, code: int) -> bool:
    """Windows: GetExitCodeProcess's answer. STILL_ACTIVE (259) is running; a call that failed tells nothing,
    so the process counts as alive (fail closed, #776 review); any other code is an exit."""
    return not read or code == 259


def kill_group(process: subprocess.Popen[bytes]) -> None:
    """The launcher and everything it started (Godot, a server), killed together, and reaped. On POSIX it is
    one process group (each launch starts its own session). On Windows there are no groups, and Godot's
    `_console.exe` (what CI runs) is a wrapper whose child is the real Godot, so `process.kill()` alone left
    that child running (#750 review R1): the tree is ended with `taskkill /T /F`, the same tool #712's
    Job Object falls back to; a taskkill that fails is printed with its exit and message, and the
    `process.kill()` fallback (the launched process only) is named. Never raises (#750 N4): a process that
    outlives the 60 s wait is reported, and the caller goes on."""
    try:
        if os.name != "nt":
            os.killpg(process.pid, 9)
        else:
            tree = windows_godot_tree()  # taken before the kill, printed only if the kill fails
            done = subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True,
                                  text=True, timeout=60)
            fallback = done.returncode != 0 and process.poll() is None
            for line in taskkill_report(process.pid, done.returncode, done.stdout, done.stderr, tree, fallback):
                print(line, flush=True)
            if fallback:
                process.kill()
    except (OSError, subprocess.SubprocessError) as error:
        print(f"[godot] could not kill process {process.pid}'s tree ({error}); falling back to process.kill(), "
              "which ends the launched process only", flush=True)
        try:
            process.kill()
        except OSError:
            pass
    try:
        process.wait(timeout=60)
    except subprocess.TimeoutExpired:
        print(f"[godot] WARN process {process.pid} did not exit 60 s after it was killed", flush=True)


def pid_alive(pid: int) -> bool:
    """Whether a process with this id is still running (the self-test's oracle for a killed tree)."""
    if os.name == "nt":
        import ctypes
        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)  # type: ignore[attr-defined]
        handle = kernel32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        if not handle:
            return open_failure_alive(ctypes.get_last_error())  # type: ignore[attr-defined]
        code = ctypes.c_ulong()
        try:
            return exit_code_alive(bool(kernel32.GetExitCodeProcess(handle, ctypes.byref(code))), code.value)
        finally:
            kernel32.CloseHandle(handle)
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    # A zombie has exited and waits only to be reaped. An orphan becomes one wherever PID 1 does not reap: in
    # ci.yml's `fast` container (`docker run` without --init, PID 1 is ci_layer.py), PR 750's self-test saw the
    # killed grandchild still "alive" (job 146816059570) though nightly Linux runs found it gone.
    try:
        with open(f"/proc/{pid}/stat", encoding="utf-8", errors="replace") as stat:  # #750 review N8
            return stat.read().rpartition(")")[2].split()[:1] != ["Z"]
    except OSError:
        pass
    try:
        answer = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.SubprocessError):
        return True
    return ps_state_alive(answer.stdout, answer.stderr)


# ------------------------------------------------------------------------------------------- coverage


def godot_tests_command(*libtest: str, targets: list[str] | None = None) -> list[str]:
    # --no-fail-fast: a failing client_2d must not hide client_settings' results (run 38094677692).
    command = ["cargo", "test", "--no-fail-fast", "-p", "mineworld-cli"]
    for test in GODOT_TESTS if targets is None else targets:
        command += ["--test", test]
    return [*command, "--", "--ignored", *libtest]


def shard_targets(text: str, impact: bool = False) -> tuple[list[str], str]:
    """The Godot test targets of shard K/N (or K,L/N), partitioned by GODOT_WEIGHTS with ci_shard's
    longest-processing-time rule, and a one-line account of the whole partition for the log. `impact`
    leaves out IMPACT_OWN_JOB's targets, which an impact run gives their own job."""
    indices, count = ci_shard.parse_shard(text)
    listed = [t for t in GODOT_TESTS if not (impact and t in IMPACT_OWN_JOB)]
    shards = ci_shard.partition(listed, count, GODOT_WEIGHTS)
    loads = [sum(GODOT_WEIGHTS.get(t, ci_shard.DEFAULT_WEIGHT) for t in shard) for shard in shards]
    account = ", ".join(f"{n}/{count}: {len(shard)} targets ~{load} s"
                        for n, (shard, load) in enumerate(zip(shards, loads), 1))
    return sorted(t for index in indices for t in shards[index - 1]), account


def skips_on(system: str) -> dict[str, str]:
    """This OS's skips: its QC-5 names and every QC-5b name, each with its reason and ruling."""
    found = {name: f"(QC-5) {reason}" for name, reason in SKIPS.get(system, {}).items()}
    found.update({name: f"(QC-5b, not run on hosted runners; milestone-F hand check) {reason}"
                  for name, reason in HOSTED_UNRUNNABLE.items()})
    return found


# The 3D client's first windowed launch on a runner compiles every render pipeline in the first frame
# through the player's camera, one blocking frame that prints nothing (clients/shared/LOADING.md, "First
# camera frame"): about 117 s on a cold Metal cache, longer on the hosted macOS runner, where the first
# connected 3D test hit the harness's 180 s idle limit every night from 2026-11-28 (#749). So, where a
# connected 3D test is about to run, one launch draws what those tests draw before them: the connected slice
# (`--slice-controls`, as client_settings' first launch) against a hosted social-cafe with alice's agent seat
# and its seated figures, run until `client scene visible` (WARM_LIMIT) and then to its own exit
# (WARM_SETTLE), which writes Godot's pipeline cache. The macOS runner exits 22 s after the scene; llvmpipe and
# WARP run the probe's look sweep for 130-180 s more (run 47765584902: Linux 279-381 s, Windows 311 s in all),
# so past WARM_SETTLE the launch is killed: their in-job caches are written as they compile, and nothing
# of theirs is kept between nights. Until #749 it was the standalone `--slice-measure`
# (ARC-149): no server, no café depiction, no figures, so it never compiled the connected scene's pipelines,
# and it exited 1 on every night unnoticed.
#
# It is not a check (#749): the tests' verdicts decide the night, and a warm-up that fails only moves the
# cold compile into the first test, which then passes or fails on its own evidence. But it is never silent:
# a launch that does not reach the line prints a WARN line (and a GitHub warning annotation) and writes the
# same line to notes.txt, which the night's report shows.
WARM_LIMIT = 600.0
WARM_SETTLE = 60.0
WARM_SCENE = "client scene visible"
WARM_WORLD = "social-cafe"
JOIN_LINE = "[mineworld] join with: "


class Launch:
    """How one watched launch ended: whether it printed WARM_SCENE, how it ended, its time, its last lines."""

    def __init__(self, reached: bool, ended: str, seconds: float, tail: list[str],
                 process: subprocess.Popen[bytes] | None = None) -> None:
        self.reached, self.ended, self.seconds, self.tail = reached, ended, seconds, tail
        self.process = process  # the launched process, so a check can see that it is gone


def watch_launch(command: list[str], scene_limit: float, settle_limit: float,
                 env: dict[str, str] | None = None) -> Launch:
    """Runs `command`, echoing its `[startup]` lines, until it prints WARM_SCENE (at most `scene_limit` s)
    and then until it exits by itself (at most `settle_limit` s more); killed at either limit."""
    began = time.monotonic()
    try:
        process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env,
                                   start_new_session=os.name != "nt")
    except OSError as error:
        return Launch(False, f"not started: {error}", 0.0, [])
    lines: list[str] = []
    scene = threading.Event()

    def read() -> None:
        assert process.stdout is not None
        for raw in process.stdout:
            text = raw.decode("utf-8", errors="replace").rstrip("\r\n")
            lines.append(text)
            if "[startup]" in text:
                print(f"[godot] warm-up: {text}", flush=True)
            if text.endswith(f"ms: {WARM_SCENE}"):
                scene.set()

    reader = threading.Thread(target=read, daemon=True)
    reader.start()
    ended = ""
    while not scene.is_set() and process.poll() is None and time.monotonic() - began < scene_limit:
        scene.wait(0.2)
    if not scene.is_set() and process.poll() is None:
        ended = f"killed at the {scene_limit:.0f} s limit"
        kill_group(process)
    elif process.poll() is None:
        try:
            process.wait(timeout=settle_limit)
        except subprocess.TimeoutExpired:
            ended = f"killed {settle_limit:.0f} s after the scene, still running"
            kill_group(process)
    reader.join(timeout=10)
    return Launch(scene.is_set(), ended or f"exit {process.returncode}", time.monotonic() - began, lines[-20:],
                  process)


def warm_note(system: str, launch: Launch) -> tuple[str, str | None]:
    """The notes line for a warm-up, and the WARN line when it did not reach WARM_SCENE (#749)."""
    what = f"the connected 3D client's first launch (--slice-controls on {WARM_WORLD})"
    if launch.reached:
        return (f"warm-up on {system}: {what} reached \"{WARM_SCENE}\"; {launch.ended}, {launch.seconds:.0f} s "
                "(#749; not a check)"), None
    warn = (f"WARN warm-up on {system}: {what} never reached \"{WARM_SCENE}\" ({launch.ended}, "
            f"{launch.seconds:.0f} s), so the first connected 3D test compiles the pipelines itself and may hit "
            "its 180 s idle limit (#749; not a check: the tests decide the night)")
    return warn, warn


def host_world(world: str, invite: str) -> tuple[subprocess.Popen[bytes] | None, str]:
    """`mineworld server worlds/<world> --agent alice` on a port the OS chooses, as client_settings' tests
    host it; returns the process and its join address, or None and the reason."""
    binary = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "debug" / \
        ("mineworld.exe" if os.name == "nt" else "mineworld")
    env = {k: v for k, v in os.environ.items() if k not in ("MINEWORLD_INVITE", "MINEWORLD_ADMIN_TOKEN")}
    command = [str(binary), "server", str(ROOT / "worlds" / world), "--agent", "alice",
               "--listen", "127.0.0.1:0", "--invite", invite]
    try:
        server = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env,
                                  start_new_session=os.name != "nt")
    except OSError as error:
        return None, f"the server did not start: {error}"
    joined: list[str] = []
    seen = threading.Event()

    def read() -> None:
        assert server.stdout is not None
        for raw in server.stdout:  # every line read, so the server never blocks on a full pipe
            text = raw.decode("utf-8", errors="replace").rstrip("\r\n")
            if text.startswith(JOIN_LINE) and not seen.is_set():
                joined.append(text[len(JOIN_LINE):].split(" ")[0])
                seen.set()

    threading.Thread(target=read, daemon=True).start()
    if not seen.wait(60) or not joined[0]:
        kill_group(server)
        return None, f"the server printed no join line in 60 s (exit {server.returncode})"
    return server, joined[0]


# How long a killed Godot tree may take to leave the process list. The observed mechanism on Windows (run
# 47872447095, job 146815338594, lines 693-699): the real Godot_v4.7.2-stable_win64.exe is a child of the
# _console.exe wrapper that was launched (9668 parent 6236), `taskkill /T /F` of the wrapper ends both, and
# the tree leaves the list within a second. Run 47847789510 had listed it at once, with no wait: its D3D12
# teardown was still under way, not a tree that escaped the kill.
GODOT_GONE_WAIT = 30.0


def godot_processes() -> list[str] | None:
    """The running processes whose name contains `godot` (any case), one line each: after the warm-up there
    must be none, or the first test shares the GPU and the user directory with a leftover (#750 review R1).
    It assumes one job per machine, as on GitHub-hosted runners: on a shared machine it also lists other
    users' Godot, which is why only a CI run ever ends what it lists (`end_leftovers`)."""
    command = ["tasklist", "/FO", "CSV", "/NH"] if os.name == "nt" else ["ps", "-A", "-o", "pid=,comm="]
    try:
        listed = subprocess.run(command, capture_output=True, text=True, timeout=30).stdout
    except (OSError, subprocess.SubprocessError) as error:
        print(f"[godot] the process listing failed: {error}", flush=True)
        return None  # unknown, never "Godot still running" (#750 review N6)
    return [line.strip() for line in listed.splitlines() if "godot" in line.lower()]


def listed_pids(lines: list[str], windows: bool) -> list[int]:
    """The process ids in godot_processes' lines: tasklist's CSV second field, or ps's first column."""
    fields = [line.split('","')[1] if windows and '","' in line else (line.split() or [""])[0] for line in lines]
    return [int(field) for field in fields if field.isdigit()]


def godot_left_after(wait: float) -> tuple[list[str] | None, float]:
    """godot_processes, polled once a second until it is empty or `wait` s have passed (None: the listing
    failed); and the time taken."""
    began, shown = time.monotonic(), None
    while True:
        left = godot_processes()
        if left is None:
            return None, time.monotonic() - began
        if left != shown:  # the timeline: each change of what is listed, with its time
            print(f"[godot] {time.monotonic() - began:.1f} s after the kill: {' | '.join(left) or 'no Godot listed'}",
                  flush=True)
            shown = left
        if not left or time.monotonic() - began >= wait:
            return left, time.monotonic() - began
        time.sleep(1.0)


def end_leftovers(left: list[str]) -> str:
    """Last resort, after a WARN: in a CI run only (one job per machine), ends every Godot still listed
    GODOT_GONE_WAIT s after the warm-up's kill, and says what remains. It never makes the night green by
    itself: the WARN with the listing stays in the note, so a real tree-kill defect stays visible."""
    if os.environ.get("GITHUB_ACTIONS") != "true" or os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        return "not ended (not a GitHub-hosted run, so they may not be the warm-up's)"  # #750 review N5
    for pid in listed_pids(left, os.name == "nt"):
        try:
            if os.name == "nt":
                subprocess.run(["taskkill", "/T", "/F", "/PID", str(pid)], capture_output=True, timeout=60)
            else:
                os.kill(pid, 9)
        except (OSError, subprocess.SubprocessError):
            pass
    remaining, _ = godot_left_after(GODOT_GONE_WAIT)
    if remaining is None:
        return "ended them; the process listing failed after that"
    return f"ended them; still listed after that: {' | '.join(remaining) or 'none'}"


def warm_3d_client(system: str, skips: dict[str, str]) -> None:
    """One unjudged launch of the connected 3D slice, where a connected 3D test is about to run, with the
    flags the tests pass (SLICE_CI_FLAGS), so it compiles the pipelines their first frame uses (#749)."""
    if all(name in skips for name in _SOFTWARE_3D_TESTS):
        return
    invite = hashlib.sha256(os.urandom(16)).hexdigest()[:24]
    server, address = host_world(WARM_WORLD, invite)
    if server is None:
        launch = Launch(False, f"not started: {address}", 0.0, [])
    else:
        command = [os.environ.get("GODOT", "godot"), "--always-on-top", "--path",
                   str(ROOT / "clients" / "3d-spike"), "res://scenes/slice.tscn", "--", "--slice-controls",
                   f"--server={address}", f"--world-key={WARM_WORLD}", f"--invite={invite}", *SLICE_CI_FLAGS,
                   "--settings=none"]
        print(f"[godot] warm-up (not a check): $ {' '.join(command)} (until \"{WARM_SCENE}\", limit "
              f"{WARM_LIMIT:.0f} s, then its own exit, limit {WARM_SETTLE:.0f} s)", flush=True)
        try:
            launch = watch_launch(command, WARM_LIMIT, WARM_SETTLE)
        finally:
            kill_group(server)
    note, warn = warm_note(system, launch)
    left, waited = godot_left_after(GODOT_GONE_WAIT) if server is not None else ([], 0.0)
    if left is None:
        note += "; WARN the process listing failed, so whether a Godot outlived the warm-up is unknown"
        warn = note
    elif left:
        note += (f"; WARN Godot still running {waited:.0f} s after it: {' | '.join(left)}; "
                 f"{end_leftovers(left)}")
        warn = note
    elif server is not None:
        print(f"[godot] warm-up left no Godot process running ({waited:.0f} s after the kill)", flush=True)
    print(f"[godot] {note}", flush=True)
    if warn is not None:
        for line in launch.tail:
            print(f"[godot] warm-up's last lines: {line}", flush=True)
        if os.environ.get("GITHUB_ACTIONS") == "true":
            print(f"::warning title=3D warm-up::{warn}", flush=True)
    OUT.mkdir(parents=True, exist_ok=True)
    with open(OUT / "notes.txt", "a", encoding="utf-8", newline="\n") as out:
        out.write(note + "\n")


def tests_targets(system: str, shard: str | None, impact: bool) -> tuple[list[str] | None, bool]:
    """The targets this `tests` run takes (None: every target) and whether IMPACT_OWN_JOB's are left out: on an
    impact run, and in the nightly clients jobs of OWN_JOB_SYSTEMS (#746)."""
    own = impact or system in OWN_JOB_SYSTEMS
    if shard is not None:
        return shard_targets(shard, own)[0], own
    return ([t for t in GODOT_TESTS if t not in IMPACT_OWN_JOB] if own else None), own


def run_tests(system: str, shard: str | None = None, impact: bool = False) -> int:
    skips = skips_on(system)
    targets, own_left_out = tests_targets(system, shard, impact)
    own = (f"; in their own job: {', '.join(f'{t} ({j})' for t, j in IMPACT_OWN_JOB.items())}"
           if own_left_out else "")
    if shard is not None:
        _, account = shard_targets(shard, own_left_out)
        print(f"[godot] shard {shard} of the Godot tests: {' '.join(targets or [])} (partition: {account}){own}",
              flush=True)
    elif own:
        print(f"[godot] the Godot tests but {', '.join(IMPACT_OWN_JOB)}{own}", flush=True)
    warm_3d_client(system, skips)
    command = godot_tests_command("--test-threads=1", "--exact",
                                  *[part for name in sorted(skips) for part in ("--skip", name)],
                                  targets=targets)
    samples = repeat(1, command)
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "clients-tests.txt").write_text(render_samples(samples, command), encoding="utf-8", newline="\n")
    if skips:
        with open(OUT / "notes.txt", "a", encoding="utf-8", newline="\n") as out:
            out.writelines(f"skipped on {system} {name} {reason}\n" for name, reason in sorted(skips.items()))
    failed = [sample for sample in samples if sample.status != 0 or sample.scratch != "clean"]
    print(f"[godot] {len(skips)} test(s) skipped on {system} by name (QC-5, QC-5b); "
          f"{'FAILED' if failed else 'passed'}", flush=True)
    return 1 if failed else 0


def listed_tests() -> list[str]:
    command = godot_tests_command("--list")
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        raise Unmet(f"{' '.join(command)} exited {result.returncode}:\n{result.stderr[-2000:]}")
    return sorted(line[: -len(": test")] for line in result.stdout.splitlines() if line.endswith(": test"))


def judge_coverage(tests: list[str], skips: dict[str, dict[str, str]],
                   unrunnable: dict[str, str] | None = None,
                   dedicated: dict[str, dict[str, str]] | None = None) -> list[str]:
    """Every listed test runs on some leg -- in a `clients` job or in its own job (DEDICATED) -- except
    exactly the QC-5b names, which must exist."""
    unrunnable, dedicated = unrunnable or {}, dedicated or {}
    failures = [] if tests else ["no ignored Godot test was listed"]
    for os_name, skipped in skips.items():
        failures += [f"{os_name} skips {name}, which is not an ignored Godot test" for name in skipped if name not in tests]
    for os_name, own in dedicated.items():
        failures += [f"{os_name}'s job {job} runs {name}, which is not an ignored Godot test"
                     for name, job in own.items() if name not in tests]
        failures += [f"{os_name}'s job {job} runs {name}, which its clients job does not skip (it would run twice)"
                     for name, job in own.items() if name in tests and name not in skips.get(os_name, {})]
    failures += [f"QC-5b lists {name}, which is not an ignored Godot test" for name in unrunnable if name not in tests]
    failures += [f"{name} is skipped on every OS, so it runs on no leg (only the QC-5b list may be)"
                 for name in tests if name not in unrunnable
                 and all(name in skips.get(os_name, {}) and name not in dedicated.get(os_name, {})
                         for os_name in OSES)]
    return failures


def coverage() -> int:
    tests = listed_tests()
    failures = ruled_list_failures(HOSTED_UNRUNNABLE) + judge_coverage(tests, SKIPS, HOSTED_UNRUNNABLE, DEDICATED)
    skipped = {os_name: sorted(names) for os_name, names in SKIPS.items() if names}
    print(f"[godot] coverage: {len(tests)} ignored Godot tests ({', '.join(GODOT_TESTS)}); "
          f"{len(tests) - len(HOSTED_UNRUNNABLE)} run on a hosted leg; skips {skipped or 'none'}; "
          f"run in their own job {DEDICATED or 'none'}; "
          f"not run on hosted runners (QC-5b): {', '.join(sorted(HOSTED_UNRUNNABLE)) or 'none'}")
    for failure in failures:
        print(f"[godot] FAIL {failure}", file=sys.stderr)
    return 0 if not failures else 1


# ------------------------------------------------------------------------------------------ self-test


def shader_cache_keys(workflow: str) -> tuple[str, str]:
    """The `key` and `restore-keys` of the step with `id: shader-cache` in a workflow's text."""
    step = workflow.split("- id: shader-cache\n", 1)[1].split("\n      - ", 1)[0]
    found = dict(re.findall(r"^\s+(key|restore-keys): (.+)$", step, re.MULTILINE))
    return found.get("key", ""), found.get("restore-keys", "")


def grandchild_of(launch: Launch) -> int | None:
    """The id the self-test's stand-in printed for the grandchild it started (`grandchild <pid>`)."""
    found = [line.split()[1] for line in launch.tail if line.startswith("grandchild ")]
    return int(found[0]) if found and found[0].isdigit() else None


def tree_gone(launch: Launch) -> bool:
    """Whether a killed launch left nothing running: the child itself (Popen.poll, waitpid) and the grandchild
    it started, as Godot's `_console.exe` wrapper starts the real Godot (#750 review R1). A survivor is then
    killed, so a failing case leaves no orphan behind."""
    child_gone = launch.process is not None and launch.process.poll() is not None
    if launch.process is not None and not child_gone:
        kill_group(launch.process)
    grandchild = grandchild_of(launch)
    deadline = time.monotonic() + 5  # a killed grandchild is reaped by init (or Windows) a moment later
    while grandchild is not None and pid_alive(grandchild) and time.monotonic() < deadline:
        time.sleep(0.1)
    grandchild_gone = grandchild is not None and not pid_alive(grandchild)
    if grandchild is not None and not grandchild_gone:
        try:
            os.kill(grandchild, 9)
        except OSError:
            pass
    if not (child_gone and grandchild_gone):
        print(f"[self-test] not gone: child {'gone' if child_gone else 'running'}, grandchild "
              f"{grandchild if grandchild is not None else 'never printed'} "
              f"{'gone' if grandchild_gone else 'running'}; {launch.ended}; lines {launch.tail}", flush=True)
    return child_gone and grandchild_gone


def warm_up_cases() -> list[tuple[str, bool]]:
    """#749: the warm-up is never silent when it misses the scene, a killed launch leaves no process behind,
    and the macOS shader cache restores across script changes. Real child processes stand in for Godot; the
    ones that are killed each start a grandchild first, as Godot's console wrapper does (a few seconds)."""
    child = [sys.executable, "-u", "-c"]
    people = "print('[startup] 32000 ms: Wes Calloway is here')"
    spawn = ("import subprocess, sys, time; g = subprocess.Popen([sys.executable, '-c', 'import time; "
             "time.sleep(60)'], stdout=subprocess.DEVNULL); print('grandchild', g.pid)")
    hung = watch_launch([*child, f"{spawn}; {people}; time.sleep(30)"], 2.0, 1.0)
    undrawn = watch_launch([*child, f"{people}; print('[startup] 32100 ms: client scene ready (window not "
                                    "drawing)')"], 5.0, 1.0)
    seen = watch_launch([*child, f"{people}; print('[startup] 32100 ms: {WARM_SCENE}')"], 5.0, 5.0)
    lingers = watch_launch([*child, f"{spawn}; {people}; print('[startup] 32100 ms: {WARM_SCENE}'); "
                                    "time.sleep(30)"], 5.0, 1.0)
    gone = {"hung": tree_gone(hung), "lingers": tree_gone(lingers)}
    exited = subprocess.Popen([*child, "pass"])  # never waited on until checked: a zombie on POSIX
    time.sleep(2.0)
    zombie_gone = not pid_alive(exited.pid)
    exited.wait()
    hung_note, hung_warn = warm_note("Darwin", hung)
    key, restore = shader_cache_keys((ROOT / ".github/workflows/nightly.yml").read_text(encoding="utf-8"))
    return [
        ("a warm-up that never prints the scene line is killed at its limit (child and grandchild gone) and WARNs, in the note too",
         not hung.reached and hung.ended == "killed at the 2 s limit" and hung.seconds < 15 and gone["hung"]
         and hung_warn is not None and hung_note == hung_warn and hung_warn.startswith("WARN warm-up on Darwin")
         and WARM_SCENE in hung_warn),
        ("a warm-up whose window never drew (scene ready, not visible) WARNs",
         not undrawn.reached and undrawn.ended == "exit 0" and warm_note("Linux", undrawn)[1] is not None),
        ("a warm-up that reaches the scene line and exits is noted without a WARN",
         seen.reached and seen.ended == "exit 0" and warm_note("Darwin", seen)[1] is None
         and "reached" in warm_note("Darwin", seen)[0]),
        ("a warm-up still running WARM_SETTLE after the scene is killed (child and grandchild gone), noted without a WARN",
         lingers.reached and lingers.ended == "killed 1 s after the scene, still running" and lingers.seconds < 15
         and gone["lingers"]
         and warm_note("Linux", lingers)[1] is None),
        ("a process that has exited but is not yet reaped (a zombie) counts as gone", zombie_gone),
        ("a taskkill that succeeds prints nothing; one that fails prints its exit, stderr, the tree and the "
         "fallback", taskkill_report(7, 0, "SUCCESS", "", ["7 parent 1 Godot_console.exe"], False) == []
         and taskkill_report(7, 128, "", "ERROR: not found", ["7 parent 1 Godot_console.exe"], True)
         == ["[godot] taskkill /T /F /PID 7 failed: exit 128; stdout ''; stderr 'ERROR: not found'",
             "[godot] at the kill of 7: 7 parent 1 Godot_console.exe",
             "[godot] falling back to process.kill() for 7, which ends the launched process only"]
         and taskkill_report(7, 128, "", "x", [], False)[-1] == "[godot] 7 had exited already; no fallback"),
        ("ps: no line and no error is gone; no line with an error is not known gone; Z is gone (N7)",
         not ps_state_alive("", "") and ps_state_alive("", "ps: permission denied")
         and not ps_state_alive("Z+\n", "") and ps_state_alive("S\n", "")),
        ("Windows: only OpenProcess's ERROR_INVALID_PARAMETER (87) means gone (N9)",
         not open_failure_alive(87) and open_failure_alive(5)),
        ("Windows: a failed GetExitCodeProcess counts as alive; STILL_ACTIVE is alive; another code is an exit",
         exit_code_alive(False, 0) and exit_code_alive(True, 259) and not exit_code_alive(True, 0)),
        ("a Godot listing's process ids are read from tasklist's CSV and from ps",
         listed_pids(['"Godot_v4.7.2-stable_win64.exe","8024","Console","2","1,867,732 K"'], True) == [8024]
         and listed_pids(['4321 /Users/runner/.mineworld-godot/Godot.app/Contents/MacOS/Godot'], False) == [4321]),
        ("a warm-up that cannot start WARNs", warm_note("Windows", Launch(False, "not started: x", 0.0, []))[1]
         is not None),
        ("the macOS shader cache's key and restore prefix name no file hash, only the image and the Godot build (#749)",
         "hashFiles" not in key + restore and "steps.godot-pin.outputs.version" in restore
         and "steps.godot-pin.outputs.image" in restore
         and restore.endswith("-") and key.startswith(restore)),
    ]


def self_test() -> int:
    passing = ["[slice] drive: walking in", "  ok  the door opens", "", "all drive checks pass"]
    failing = ["  FAIL the door opens (expected Cafe.Door)", "", "1 DRIVE CHECKS FAILED"]
    aborted = ["FAIL: the world never connected"]
    truncated = ["[slice] drive: walking in", "  ok  the door opens"]
    seated = ["rows     345", "all seat checks pass"]
    tests = ["client_2d::a", "client_2d::b"]
    unrun = unrun_failures(godot_test_files(), godot_job_targets(), GODOT_NOT_RUN)
    planted = {"used": [["cargo", "test", "--test", "a", "--", "--ignored"]],
               "idle": [["cargo", "test", "--test", "b", "--", "--ignored"]],
               "clients": [["python3", "scripts/ci_godot.py", "tests"]]}
    for failure in unrun:
        print(f"[self-test] {failure}")
    cases = [
        ("every ignored Godot test file is run by a job or listed as not run", unrun == []),
        ("a Godot test file in no job and on no list is named", len(unrun_failures({"a", "b"}, {"a"}, {})) == 1),
        ("a Godot test file is known by its module with a bare or a conditional ignore, or by the reason alone",
         [ignores_godot_tests(text) for text in (
             "mod godot2d;\n#[ignore]\nfn a() {}", 'mod godot3d;\n#[cfg_attr(\n  not(x),\n  ignore = "slow"\n)]\nfn a() {}',
             '#[ignore = "starts Godot"]\nfn a() {}', "mod godot2d;\n#[test]\nfn a() {}", "#[ignore]\nfn a() {}")]
         == [True, True, True, False, False]),
        ("a workflow's layers are read from inputs, matrices and steps, not from comments",
         workflow_layers(["  layer: one\n  # layer: two\n  - { layers: \"three four\", shard: \"1/4\" }\n"
                          "  layer: ${{ matrix.layers }}\n  run: python3 scripts/ci_layer.py five\n"
                          "  run: x verdict --layer six"]) == {"one", "three", "four", "five"}),
        ("a layer that no workflow runs does not count, for GODOT_TESTS too",
         job_test_targets(planted, {"used"}) == {"a"}
         and job_test_targets(planted, {"used", "clients"}) == {"a", *GODOT_TESTS}),
        ("a file listed as not run that a job runs is named", len(unrun_failures({"a"}, {"a"}, {"a": "r"})) == 1),
        ("a listed file without such a test is named", len(unrun_failures(set(), set(), {"a": "r"})) == 1),
        ("a summary pass and no FAIL line is PASS", judge_probe(passing)[0] == "PASS"),
        ("a CHECKS FAILED summary is FAIL, with the line", judge_probe(failing) == ("FAIL", ["1 DRIVE CHECKS FAILED",
                                                                                         "FAIL the door opens (expected Cafe.Door)"])),
        ("a bare FAIL with no summary (an early return) is FAIL", judge_probe(aborted)[0] == "FAIL"),
        ("no summary line is INCONCLUSIVE, whatever the exit status", judge_probe(truncated)[0] == "INCONCLUSIVE"),
        ("an empty transcript is INCONCLUSIVE", judge_probe([])[0] == "INCONCLUSIVE"),
        ("a pass line beside a FAIL line is FAIL", judge_probe(passing + ["FAIL late"])[0] == "FAIL"),
        ("two summaries are INCONCLUSIVE", judge_probe(passing + passing)[0] == "INCONCLUSIVE"),
        ("a seat gate with every body built is PASS",
         judge_probe(seated + ["bodies   23 requested, 0 not built (never counted as passes)"], seat=True)[0] == "PASS"),
        ("a seat gate with an unbuilt body is FAIL, though its summary says pass",
         judge_probe(seated + ["bodies   23 requested, 1 not built (never counted as passes)"], seat=True)[0] == "FAIL"),
        ("a seat gate that requested no body is FAIL",
         judge_probe(seated + ["bodies   0 requested, 0 not built (never counted as passes)"], seat=True)[0] == "FAIL"),
        ("a seat gate with no body count is FAIL", judge_probe(seated, seat=True)[0] == "FAIL"),
        ("coverage with no skips passes", judge_coverage(tests, {}) == []),
        ("a test skipped on every OS fails coverage",
         judge_coverage(tests, {o: {"client_2d::a": "no window"} for o in OSES})
         == ["client_2d::a is skipped on every OS, so it runs on no leg (only the QC-5b list may be)"]),
        ("a skip of an unknown test fails coverage", bool(judge_coverage(tests, {"Linux": {"client_2d::z": "r"}}))),
        ("no listed test fails coverage", judge_coverage([], {}) == ["no ignored Godot test was listed"]),
        ("a QC-5b name skipped everywhere passes coverage",
         judge_coverage(tests, {o: {"client_2d::a": "r"} for o in OSES}, {"client_2d::a": "display"}) == []),
        ("a third name skipped everywhere, not on the QC-5b list, fails coverage",
         judge_coverage(tests, {o: {"client_2d::a": "r", "client_2d::b": "r"} for o in OSES},
                        {"client_2d::a": "display"}) == ["client_2d::b is skipped on every OS, so it runs on no leg "
                                                         "(only the QC-5b list may be)"]),
        ("a QC-5b name that is no test fails coverage", bool(judge_coverage(tests, {}, {"client_2d::z": "d"}))),
        ("a test skipped everywhere but run in its own job on one OS passes coverage",
         judge_coverage(tests, {o: {"client_2d::a": "r"} for o in OSES}, {},
                        {"Windows": {"client_2d::a": "own-job"}}) == []),
        ("a dedicated job's test that its clients job does not skip fails coverage (it would run twice)",
         bool(judge_coverage(tests, {}, {}, {"Windows": {"client_2d::a": "own-job"}}))),
        ("a dedicated job naming no test fails coverage",
         bool(judge_coverage(tests, {"Windows": {"client_2d::z": "r"}}, {}, {"Windows": {"client_2d::z": "j"}}))),
        ("the far-field 3D check is skipped in every clients job and run alone on Windows (R-FF-1)",
         all(_FAR_FIELD_3D in SKIPS[o] and _FAR_FIELD_3D_LAKESIDE in SKIPS[o] for o in OSES)
         and DEDICATED == {"Windows": {_FAR_FIELD_3D: "farfield-windows",
                                       _FAR_FIELD_3D_LAKESIDE: "farfield-windows"}}),
        ("every OS skips every QC-5b name", all(set(HOSTED_UNRUNNABLE) <= set(skips_on(o)) for o in OSES)),
        ("the not-run list is exactly the two names QC-5b ruled (F-13c-R1)",
         ruled_list_failures(HOSTED_UNRUNNABLE) == []),
        ("an unruled third name on the not-run list is refused",
         bool(ruled_list_failures({**HOSTED_UNRUNNABLE, "three_d_x": "r"}))),
        ("every OS has a pinned build", set(ASSETS) == set(OSES) and all(len(pin) == 128 for _, pin, _ in ASSETS.values())),
        ("every weighed Godot target is a Godot test target", set(GODOT_WEIGHTS) <= set(GODOT_TESTS)),
        ("the two Linux shards hold every Godot target exactly once",
         sorted(shard_targets("1/2")[0] + shard_targets("2/2")[0]) == sorted(GODOT_TESTS)),
        ("shards 1,2/2 together are the whole list", shard_targets("1,2/2")[0] == sorted(GODOT_TESTS)),
        # #668: an impact run gives client_far_field its own job, as a full run does; every other target is in
        # exactly one impact shard, and only impact runs leave it out.
        ("impact shards are the whole list but the targets with their own job",
         sorted(t for k in (1, 2, 3) for t in shard_targets(f"{k}/3", impact=True)[0])
         == sorted(t for t in GODOT_TESTS if t not in IMPACT_OWN_JOB)),
        ("client_far_field is in no impact shard and in a full partition",
         all("client_far_field" not in shard_targets(f"{k}/3", impact=True)[0] for k in (1, 2, 3))
         and any("client_far_field" in shard_targets(f"{k}/3")[0] for k in (1, 2, 3))),
        ("every target with its own job is a Godot test target named for a ci.yml job",
         set(IMPACT_OWN_JOB) <= set(GODOT_TESTS)
         and all(f"\n  {job}:\n" in (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
                 for job in IMPACT_OWN_JOB.values())),
        ("the heaviest target, client_settings, opens shard 1 and client_far_field shard 2",
         "client_settings" in shard_targets("1/2")[0] and "client_far_field" in shard_targets("2/2")[0]),
        # #746: the nightly clients jobs on Linux and Windows leave client_far_field out, sharded or not; macOS
        # keeps it; and each of those OSes runs it in a nightly job of its own.
        *[(f"the nightly clients job on {system} leaves client_far_field out ({how})",
           (lambda t: t[1] and t[0] is not None and "client_far_field" not in t[0])(tests_targets(system, shard, False)))
          for system in ("Linux", "Windows") for how, shard in (("unsharded", None), ("shard 2/2", "2/2"))],
        ("the Linux shards without client_far_field still hold every other target exactly once",
         sorted(tests_targets("Linux", "1/2", False)[0] + tests_targets("Linux", "2/2", False)[0])
         == sorted(t for t in GODOT_TESTS if t not in IMPACT_OWN_JOB)),
        ("the nightly clients job on macOS keeps every target", tests_targets("Darwin", None, False) == (None, False)),
        ("each OS that leaves client_far_field out runs it in a nightly job of its own",
         all(f"\n  {job}:\n" in (ROOT / ".github/workflows/nightly.yml").read_text(encoding="utf-8")
             for job in ("farfield-linux", "farfield-windows"))
         and OWN_JOB_SYSTEMS == {"Linux", "Windows"}),
    ]
    cases += warm_up_cases()
    failed = 0
    for name, good in cases:
        failed += not good
        print(f"[self-test] {'ok  ' if good else 'FAIL'} {name}")
    print(f"[self-test] {'passed' if not failed else f'FAILED: {failed} case(s)'}")
    return 0 if not failed else 1


USAGE = ("usage: ci_godot.py fetch --dest DIR [--github-env FILE] [--github-path FILE]\n"
         "       ci_godot.py templates\n"
         "       ci_godot.py slice [--limit SECONDS] FLAGS ...\n"
         "       ci_godot.py tests [--shard K/N] | coverage | --self-test\n"
         "       ci_godot.py warm-up")


def main(arguments: list[str]) -> int:
    try:
        if arguments == ["--self-test"]:
            return self_test()
        if arguments == ["coverage"]:
            return coverage()
        if arguments == ["warm-up"]:
            warm_3d_client(platform.system(), {})
            return 0
        if arguments == ["templates"]:
            return templates(platform.system())
        if arguments == ["tests"]:
            return run_tests(platform.system())
        impact = arguments[1:2] == ["--impact"]
        rest = [arguments[0], *arguments[2:]] if impact else arguments
        if len(rest) == 3 and rest[:2] == ["tests", "--shard"]:
            try:
                ci_shard.parse_shard(rest[2])
            except ValueError as error:
                print(f"ci_godot.py: {error}", file=sys.stderr)
                return 2
            return run_tests(platform.system(), rest[2], impact)
        if arguments[:1] == ["slice"] and len(arguments) > 1:
            flags, limit = arguments[1:], SLICE_LIMIT
            if flags[0] == "--limit" and len(flags) > 2:
                limit, flags = float(flags[1]), flags[2:]
            return slice_probe(flags, limit)
        if arguments[:1] == ["fetch"]:
            options = dict(zip(arguments[1::2], arguments[2::2]))
            if len(arguments) % 2 == 1 and "--dest" in options and set(options) <= {"--dest", "--github-env", "--github-path"}:
                return fetch(Path(options["--dest"]), platform.system(), options.get("--github-env"),
                             options.get("--github-path"))
    except Unmet as unmet:
        print(f"[godot] FAIL {unmet}", file=sys.stderr)
        return 1
    print(USAGE, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
