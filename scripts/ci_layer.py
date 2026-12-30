#!/usr/bin/env python3
"""Run one CI layer: the only place that says which commands a layer is.

`ENGINEERING_STANDARDS.md` §16 names CI's layers and `docs/DECISIONS.md` ARC-48 gives them triggers.
The workflow (`.github/workflows/ci.yml`) names a layer and calls this script inside the toolchain
container; it never names a command (step-14 I-S13-9). Keeping the table here means the commands a
layer runs are reviewed as policy in one list, the same entry point runs on a laptop
(`python3 scripts/ci_layer.py fast`), and moving to another CI service does not move the policy.

Before the first command it prints the toolchain and how the checkout was made (shallow or not,
partial-clone filter), because a green layer is only evidence about the toolchain and history it ran
with. Every command is printed before it runs and timed after. Failed Cargo test runs are reported and
the layer continues; other failures, including test builds, stop it. The layer returns the first failing
command's exit status. Nothing is retried and no failure is ignored (ARC-48).

    python3 scripts/ci_layer.py fast | core | parity
                                                   run a layer (on Linux in the toolchain container;
                                                   parity natively on macOS and Windows runners)
    python3 scripts/ci_layer.py docs              a documentation-only change: the doc checks only, on
                                                   the bare runner (step-14 §16)
    python3 scripts/ci_layer.py platforms         S16's packages natively on macOS and Windows
                                                   (`.github/actions/native`, not the container)
    python3 scripts/ci_layer.py python            the Python workspace: static checks, the binary, pytest
    python3 scripts/ci_layer.py python-smoke      the same without the binary or the real_server tests
    python3 scripts/ci_layer.py core --shard K/N  shard K of N of `core` (ARC-110; scripts/ci_shard.py
                                                   says which tests): the shards of `test`, `test-macos`, `test-windows`
    python3 scripts/ci_layer.py core --select FILE [--shard K/N]
                                                   a pull request's impact selection (scripts/ci_impact.py,
                                                   ARC-154's note of 2026-11-27): `-p` per selected package
    python3 scripts/ci_layer.py python --areas A,B  the `python` layer over those areas only (impact)
    python3 scripts/ci_layer.py python --shard K/N  shard K of N of the full `python` layer (#611;
                                                   scripts/ci_python_shard.py says which units)
    python3 scripts/ci_layer.py <layer> <layer>...  several layers in order; the first failure stops them
                                                   (macOS's two jobs, ARC-110)
    python3 scripts/ci_layer.py --list <layer> [--shard K/N]
                                                   print a layer's commands without running them
    python3 scripts/ci_layer.py --offline-check    vendor outside the checkout, then check the CLI
                                                   offline with an empty CARGO_HOME (EC-3 (b))
    python3 scripts/ci_layer.py --prune-cache     before CI saves target/: drop the workspace's own
                                                   artifacts and the tests' scratch saves, keep the
                                                   compiled dependencies
"""

from __future__ import annotations

import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import ci_archive  # noqa: E402
import ci_python_shard  # noqa: E402  (the shards of `python`, #611)
import ci_results  # noqa: E402
import memory_gate  # noqa: E402  (the parts of `memory-scale-100`, ARC-430)
import ci_shard  # noqa: E402  (beside this script; the shards of `core`, ARC-110)

# The declared checks of `.structured-coding/standards.md`, split by layer (ARC-48). Order matters
# only for speed of the verdict: the cheapest checks first.
ACCEPTANCE: dict[str, list[str]] = {
    "needs_town": ["needs_writes_nothing_while_hunger_rises_for_a_month", "the_towns_sleep_at_night_and_eat_at_meal_times",
                   "with_full_hands_people_put_something_down_and_still_eat", "the_same_seed_is_the_same_town_after_a_kill"],
    "needs_controllers": ["with_needs_and_sleep_every_shift_is_still_present",
                          "with_motivated_seats_every_shift_is_still_present"],
    "punctuality": ["thirty_days_three_seeds_three_worlds_every_punctual_part_on_time",
                    "motivated_seats_are_on_time_at_least_nine_hundred_per_mille",
                    "at_the_boundary_the_same_people_are_late", "market_town_walks_seldom_stall"],
    "bodies_yard": ["thirty_days_of_bodies_yard_at_seeds_7_8_and_9"],
    "hosted_punctuality": ["hosted_punctuality_with_needs_and_sleep_on_two_worlds"],
    "posture_life": ["posture_life_long"],
    "station_visit": ["the_station_resumes_identically"],
    # #863's test: it passes since #845 or a later change, though its `ignore` reason still says that it fails
    "shop_hours": ["residents_meet_a_lunchtime_closure_and_neither_buy_there_nor_haunt_it"],
    "food_liquidity": ["three_hundred_days_keep_every_rule_seat_solvent_fed_and_stocked"],
    "needs_lazy": ["needs_states_only_its_genesis_facts_over_thirty_days"],
    "integrity": ["sleep_integrity_holds_over_thirty_days"],
}
"""The `acceptance` layer's tests, `{test target: its ignored tests}`: long runs that assert something. By name, because
their files also hold recorders and known failures, which ci_ignored.py lists with their reasons."""

LAYERS: dict[str, list[list[str]]] = {
    "core-archive": [["python3", "scripts/ci_archive.py", "build"]],
    "fast": [
        ["cargo", "fmt", "--all", "--check"],
        ["python3", "scripts/check_doc_headings.py", "--self-test"],
        ["python3", "scripts/check_doc_headings.py"],
        ["python3", "scripts/check_decision_ids.py", "--self-test"],
        ["python3", "scripts/check_decision_ids.py"],
        ["python3", "scripts/check_ci_pins.py"],
        ["python3", "scripts/check_scratch.py", "scan"],
        # No unresolved merge-conflict marker in a tracked text file (red-team HIGH-1 on #551).
        ["python3", "scripts/check_conflict_markers.py", "--self-test"],
        ["python3", "scripts/check_conflict_markers.py"],
        # AC-S26-9 (step-26 §5.5): no committed key, no secrets path in a runtime directory (S26-b1).
        ["python3", "scripts/check_secrets.py", "--self-test"],
        ["python3", "scripts/check_secrets.py", "scan"],
        ["python3", "scripts/ci_parity.py", "--self-test"],
        # The cast binding's structure (`ARC-92`): the committed file, then the checker's own cases.
        ["python3", "scripts/check_cast.py"],
        ["python3", "scripts/check_cast.py", "--self-test"],
        # Which cast bodies the LFS re-read of CC-13b pulls (the step itself runs in ci.yml's `fast` job).
        ["python3", "scripts/ci_cast_lfs.py", "--self-test"],
        # #609: every quit of the 3D client drains pipeline compilation first (SliceQuit); none quits directly.
        ["python3", "scripts/check_quit_paths.py"],
        ["python3", "scripts/check_quit_paths.py", "--self-test"],
        # The server's test hooks never reach a production build (pr-ca13 §17.6, red team N1 on #742).
        ["python3", "scripts/check_test_hooks.py", "--self-test"],
        ["python3", "scripts/check_test_hooks.py"],
        # Every pack's place art within its 10 MB budget (operator ruling on F-d1-5, S14 16f-d2).
        ["python3", "scripts/check_pack_size.py"],
        ["python3", "scripts/check_pack_size.py", "--self-test"],
        # Every tracked 2D Presentation Pack's two files: every file named exists, every renderer role is bound
        # (S33-h #601 review: a typo in a dressing role made the lime tree vanish with no finding), and the
        # checker's own planted cases.
        ["python3", "scripts/check_client_rules.py", "--self-test"],
        ["python3", "scripts/check_client_rules.py", "--check-packs"],
        # The plain scan of the client scripts, here too: a change to the checker alone runs only `fast` (#1103).
        ["python3", "scripts/check_client_rules.py"],
        # Optional packs stay optional (X-S30-18, S30-h1 §5.10): no tracked file outside an optional pack
        # and its declared paths names it; the checker's planted cases. Its declared binary checks run in
        # `python` (the `entities` area); the copy without every optional pack, in the nightly.
        ["python3", "scripts/check_optional_packs.py", "scan"],
        ["python3", "scripts/check_optional_packs.py", "--self-test"],
        ["python3", "scripts/ci_changes.py", "--self-test"],
        # The packaging script's A-R3 exclusions, A-R4 budget and archive determinism (S23 R-a).
        ["python3", "scripts/package.py", "--self-test"],
        # The local trial-bundle recipe around it: every mode in Market Town, relative start lines, the manifest.
        ["python3", "scripts/trial_bundle.py", "--self-test"],
        # The release path: R-b's tag, checksum and notes rules and R-d's publishing gates share one
        # self-test (S23); then R-d's real citation, secret, switch and attestation-subject guards.
        ["python3", "scripts/ci_release.py", "--self-test"],
        ["python3", "scripts/ci_release.py", "citation"],
        ["python3", "scripts/ci_release.py", "check-secrets"],
        ["python3", "scripts/ci_release.py", "check-switch"],
        ["python3", "scripts/check_publish_attestations.py"],
        # The nightly's classifiers (ARC-83), each under a second: a verdict rule that fails open would
        # otherwise be found only by a red night that never comes.
        ["python3", "scripts/ci_nightly.py", "--self-test"],
        ["python3", "scripts/memory_gate.py", "--self-test"],
        ["python3", "scripts/ci_godot.py", "--self-test"],
        # The seat gate's own verdicts (#765 review): its judge, the fps verdict, the variant rule, the limits.
        ["python3", "scripts/ci_seat3d.py", "--self-test"],
        ["python3", "scripts/ci_gdparse.py", "--self-test"],
        ["python3", "scripts/ci_repeat.py", "--self-test"],
        ["python3", "scripts/ci_stability.py", "--self-test"],
        # The onboarding cold-start check's commands and its workflow's rules (ARC-362): no cache or setup action
        # in the clean jobs, no pull_request trigger, no input expanded in a script (pr-25g §9 AD-8).
        ["python3", "scripts/ci_cold_start.py", "--self-test"],
        # The partition of `core` into the test jobs' shards (ARC-110): complete and deterministic.
        ["python3", "scripts/ci_shard.py", "--self-test"],
        ["python3", "scripts/test_ci_execution.py"],
        ["cargo", "check", "--workspace", "--all-targets"],
        ["cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings"],
        # The code graph's licences, sources and bans (DEP-22, deny.toml); never advisories (ARC-48).
        ["cargo", "deny", "check", "licenses", "sources", "bans"],
    ],
    # Building first and running second runs the same tests; it only makes the log say how long the
    # build took and how long the tests did, which is what CI's budget is judged by. After a passing
    # suite, nothing may be left behind (ENGINEERING_STANDARDS.md §22, "Test scratch"; QTH-4).
    # Its test commands are scripts/ci_shard.py's (DEP-163): regular targets run from the per-OS archive
    # in CI, or build locally, with `cargo nextest run --profile ci`; custom harnesses and doctests use
    # Cargo. Unsharded, `core` is shard 1/1 of the same partition, so both paths run one command list.
    "core": [
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # A documentation-only change (step-14 §16, ARC-48's note of 2026-10-09 for 13x): the only CI
    # commands that read the audited docs set, plus the classifier's own self-test. Pure Python and the
    # standard library, run on the bare runner in `fast`'s place; no toolchain, no container.
    "docs": [
        ["python3", "scripts/check_doc_headings.py", "--self-test"],
        ["python3", "scripts/check_doc_headings.py"],
        ["python3", "scripts/check_decision_ids.py", "--self-test"],
        ["python3", "scripts/check_decision_ids.py"],
        ["python3", "scripts/ci_changes.py", "--self-test"],
    ],
    # AC-8's record on a native runner (macOS, Windows): the release binary, then every world recorded
    # (docs/DECISIONS.md ARC-49). The Linux legs record from the runtime image instead. On Windows the
    # script finds target/release/mineworld.exe.
    "parity": [
        ["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"],
        ["python3", "scripts/ci_parity.py", "record", "--binary", "target/release/mineworld"],
    ],
    # S16's packages on every platform (step-16 §16.12 PD-p1, §17.12 PD-q4): run natively on macOS and
    # Windows by the `platforms` job, outside the container. The subset of the suite that S16's crates and
    # commands own and that is portable today; the whole workspace on Windows is S13's (RE-p1). Each PR
    # of S16 that lands a portable CLI target adds it here (E-c: `third_party`, and PD-p3's offline check).
    "platforms": [
        # E-c: everything the lock names, first (EC-3 (a)'s fetch). The lock guard's `cargo metadata
        # --offline` reads every workspace crate's dependencies, dev-dependencies of crates this layer
        # never builds included (`trybuild`'s `glob`), so nothing after this may depend on what a build
        # happened to download.
        ["cargo", "fetch", "--locked"],
        ["cargo", "build", "--locked", "-p", "mineworld-cli"],
        # --no-fail-fast: on a platform, one red test binary must not hide another's result.
        [
            "cargo", "test", "--locked", "--no-fail-fast",
            "-p", "mineworld-packages", "-p", "mineworld-worldpack", "-p", "mineworld-installed-systems",
        ],
        [
            "cargo", "test", "--locked", "--no-fail-fast", "-p", "mineworld-cli",
            "--test", "packs", "--test", "requirements", "--test", "entity_packs",
            "--test", "third_party",
        ],
        # E-c: the lock guard and the graph check over this platform's checkout (EC-13), then the build
        # offline from a vendor directory with an empty CARGO_HOME (PD-p3).
        [
            "cargo", "test", "--locked", "--no-fail-fast",
            "-p", "mineworld-acceptance", "--test", "package_sources",
        ],
        ["python3", "scripts/ci_layer.py", "--offline-check"],
    ],
    # macOS's share of `platforms` (ARC-110): what that layer checks and `core` on the same runner does not.
    # The lock first, before any cargo command that could rewrite Cargo.lock; then EC-3 (b)'s offline
    # vendor check. Its test commands are a subset of `core`, which macOS runs in the same job pair.
    "platforms-lock": [
        ["cargo", "fetch", "--locked"],
        ["python3", "scripts/ci_layer.py", "--offline-check"],
    ],
}

# Layer 4, nightly (docs/DECISIONS.md ARC-83; .github/workflows/nightly.yml). None of these runs on a
# pull request or in `core`; each writes its result to artifacts/nightly/ for the night's verdict.
NIGHTLY_OUT = "artifacts/nightly"
# The stability layer's two halves (#746): the release binary's restarts and the 300-day saves replayed byte for
# byte (with CA-13), and the cognition package's `slow` cases, which no PR runs (pr-s28a D-a-15; primary ruling
# 2026-10-16): the busy-store retention tests, the transparency harness's frames of 1 and 4 096, and the full
# 50-kill test. None of the `slow` cases needs the binary. `-m slow` replaces the member's `addopts` expression.
STABILITY_REPLAY = [
    ["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"],
    ["uv", "run", "--locked", "python", "scripts/ci_stability.py", "restarts", "--binary", "target/release/mineworld"],
    ["python3", "scripts/ci_stability.py", "replay", "--binary", "target/release/mineworld"],
]
STABILITY_SLOW = [["uv", "run", "--locked", "pytest", "cognition/lm-controller", "-m", "slow"]]
SCRATCH_LEFT = ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"]
MEMORY_SCALE = "cognition/lm-controller/tests/test_memory_scale.py"
MEMORY_SCALE_PROBE = "cognition/lm-controller/tests/test_memory_scale_probe.py"
MEMORY_SCALE_PARTS = "cognition/lm-controller/tests/test_scale_parts.py"
PROBE_AREA = "memory-scale-probe"
# This system's parts of the 100-person gate; the first system's where the plan has none, so that the file imports.
GATE_PARTS = next((one for one in memory_gate.PLAN.systems if one.platform == sys.platform), memory_gate.PLAN.systems[0])


def gate_test(shard: str) -> list[str]:
    """The test of one job of the 100-person gate. `-s`: a job that is cut off has said how far it came."""
    part = memory_gate.shard_part(GATE_PARTS, shard)
    test = f"test_a_part_of_the_hundred[{part}-of-{len(GATE_PARTS.parts)}]" if part else "test_the_world_of_the_hundred"
    return ["uv", "run", "--locked", "pytest", f"{MEMORY_SCALE}::{test}", "-m", "scale", "-s"]


LAYERS.update({
    # AC-8 at the long horizon on a native runner (macOS, Windows); the Linux legs record from the
    # runtime image instead (ARC-49's legs, the long profile).
    "parity-long": [
        ["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"],
        ["python3", "scripts/ci_parity.py", "record", "--binary", "target/release/mineworld", "--profile", "long",
         "--timings", f"{NIGHTLY_OUT}/timings-parity-long.json"],
    ],
    # The server killed and restarted under a seated SDK client, every world's 300-day save replayed, and
    # CA-13 on market-town's save (ENGINEERING_STANDARDS.md §16 layer 4). The SDK runs through the lock.
    "stability": [*STABILITY_REPLAY, *STABILITY_SLOW, SCRATCH_LEFT],
    # #746: on Windows the two halves are separate nightly jobs (stability-windows, stability-windows-slow): together
    # they outran 90 min (nightly 47687140210: build 10.8, restarts 0.9, replay 39.5 min, then `-m slow` cancelled
    # after 38 min; Linux 24.3 and macOS 30.8 min for it).
    "stability-replay": [*STABILITY_REPLAY, SCRATCH_LEFT],
    "stability-slow": [*STABILITY_SLOW, SCRATCH_LEFT],
    # The memory scale gates (pr-s28g §5.5): 12 people and the tiled 100-person café, each for 300 days, through
    # the release binary (the gates set MINEWORLD_BIN to it) and the shipped memory code. `-m scale` replaces the
    # member's `addopts` expression; the timings land in artifacts/nightly/timings-memory-scale.json. One layer
    # per gate, each its own job (ARC-83 notes of 2026-11-30): together, the 100-person gate outran the job
    # after the 12-person gate failed, and pytest never printed why. `memory-scale-12` runs nightly;
    # `memory-scale-100` runs weekly and before every release (.github/workflows/weekly.yml, operator ruling
    # 2026-11-30).
    "memory-scale-12": [
        # Every `scale` test is named by exactly one of these layers: a new one is never skipped unseen.
        ["python3", "scripts/check_scale_named.py"],
        ["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"],
        ["uv", "run", "--locked", "pytest", f"{MEMORY_SCALE}::test_twelve_people_for_three_hundred_days", "-m", "scale"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    "memory-scale-100": [
        ["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"],
        # The world, then each part in turn; as a shard, one of them (memory_gate.py says which parts there are).
        *(gate_test(shard) for shard in memory_gate.shards(GATE_PARTS)),
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # Optional packs (S30-h1 §5.10, Q-S30h-8, Q-S30h-9): each pack's slow or networked checks (an upstream
    # file re-fetched at its pinned commit and its conversion re-checked), then the copy of HEAD
    # without every optional pack and its dependents formats, lints and passes the workspace's tests (X-S30-19).
    "optional": [
        ["python3", "scripts/check_optional_packs.py", "nightly"],
        ["python3", "scripts/check_optional_packs.py", "without"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # The 30-day and longer runs that `core` has no time for (#913; until 2026-12-24 a person had to remember them).
    # The release build, as their files say. Nextest: every test runs whatever failed before it, its own time is
    # printed as it ends, and the one that keeps a wall-clock budget runs alone (.config/nextest.toml).
    "acceptance": [
        ["cargo", "nextest", "run", "--profile", "ci", "--cargo-profile", "release", "--locked", "--run-ignored", "only",
         "-p", "mineworld-cli", "-p", "mineworld-consumption", "-p", "mineworld-sleep",
         *[part for target in ACCEPTANCE for part in ("--test", target)],
         "--", "--exact", *[name for names in ACCEPTANCE.values() for name in names]],
        # Tests that fail on main, each with its issue: named in the night's report, and not counted while each fails as
        # its issue says.
        ["python3", "scripts/ci_ignored.py", "known-failing"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # The unchanged default suite sampled twice more on this commit (flakes); every sample runs.
    "core-repeat": [
        ["cargo", "test", "--workspace", "--no-run"],
        ["python3", "scripts/ci_repeat.py", "--times", "2", "--summary", f"{NIGHTLY_OUT}/repeat.txt", "--",
         "cargo", "test", "--workspace", "--no-fail-fast"],
    ],
    # The 25 #[ignore]d Godot tests, one at a time (each starts Godot and a server), on every OS (DEP-45):
    # `cargo test -p mineworld-cli` over client_2d, client_2d_interact, client_2d_interact_stub and
    # client_settings with `--ignored --test-threads=1`, minus this OS's named skips (QC-5), which
    # ci_godot.py holds with their reasons; it records the failing tests' names for the night's verdict.
    "clients": [
        # #750: the warm-up's kill test runs on each OS (on Windows it is the taskkill tree kill); `fast` is
        # Linux only.
        ["python3", "scripts/ci_godot.py", "--self-test"],
        ["cargo", "build", "-p", "mineworld-cli"],
        ["python3", "scripts/ci_godot.py", "tests"],
        ["python3", "scripts/ci_godot.py", "coverage"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # A pull request's `impact-godot` shards (ci.yml): `clients` without the targets an impact run gives
    # their own job (ci_godot.py IMPACT_OWN_JOB: `client_far_field`, in `farfield`), as a full run does (#668).
    "clients-impact": [
        ["cargo", "build", "-p", "mineworld-cli"],
        ["python3", "scripts/ci_godot.py", "tests", "--impact"],
        ["python3", "scripts/ci_godot.py", "coverage"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # PR 16g1 (AC-3DS-1 … -4, -6): typed speech in both Godot clients, and Alice on her `lm` seat with
    # Milestone D's scripted model recalling a line told in the other view. It needs Godot and the Python
    # workspace at once, so it is its own nightly job (`speech-linux`), never part of `clients`.
    "speech": [
        ["uv", "sync", "--locked"],
        ["cargo", "build", "-p", "mineworld-cli"],
        ["cargo", "test", "-p", "mineworld-cli", "--test", "speech_both_ways", "--", "--ignored",
         "--test-threads=1"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # RL-e0 (Q-FF-5, operator 2026-10-15): the far-field checks per PR on Linux, when ci_changes.py says
    # a client, a Presentation Pack or a launcher changed (the `farfield` job of ci.yml) -- the hosted Linux
    # run of the 3D check; the nightly `farfield-3d` layer runs the 3D check on Windows, and the `clients`
    # layer the 2D check and the validators on all three OSes (ci_godot.py SKIPS and DEDICATED, R-FF-1).
    # S34-f X-34f-2: the binary the seat gate's slices and its variant servers run (ci.yml `seat3d`, which then runs
    # scripts/ci_seat3d.py per world and frame rate)
    # The seat shards' server (ci_seat3d.py SERVER): built here, then copied out of target/, because the native
    # action prunes target/ after the layer (`--prune-cache`) and a variant shard hosts its copy with this binary
    # after that (#765: run 49013976724's four variant shards found target/debug/mineworld gone). Linux only.
    "seat3d-build": [
        ["cargo", "build", "-p", "mineworld-cli"],
        ["mkdir", "-p", "artifacts/seat3d-bin"],
        ["cp", "target/debug/mineworld", "artifacts/seat3d-bin/mineworld"],
    ],
    "farfield": [
        ["cargo", "build", "-p", "mineworld-cli"],
        # S33-d: Lakeside's 3D check runs nightly on Windows (farfield-3d), not in this 50-min job
        ["cargo", "test", "-p", "mineworld-cli", "--test", "client_far_field", "--", "--ignored",
         "--skip", "three_d_lakeside_far_field_closes_every_open_sector", "--test-threads=1"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # RL-e0 R-FF-1 on Windows (F-FF-CI-3, 2026-10-18): the 3D rendered far-field check alone, in the nightly
    # `farfield-windows` job (120 min), which `clients-windows` skips by name (ci_godot.py DEDICATED).
    # #746: the whole `client_far_field` target on Windows, its two 3D sector checks (R-FF-1, S33-d AC-d-1) among
    # them: since #657 its other tests finish instead of hanging and take an hour or more, which outran
    # clients-windows (cancelled 70 min into the target, nightly 47687140210). The nightly clients jobs on Linux and
    # Windows leave the target out (ci_godot.py OWN_JOB_SYSTEMS); Linux runs it in `farfield` (nightly farfield-linux).
    "farfield-3d": [
        ["cargo", "build", "-p", "mineworld-cli"],
        ["cargo", "test", "-p", "mineworld-cli", "--test", "client_far_field", "--", "--ignored", "--test-threads=1"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # The bash launchers' probes, Linux and macOS (W-9): the 3D slice's verdicts parsed (they exit 0 on
    # failure), the protocol module's live checks, and AC-13's evidence judged by its owning test.
    "clients-probes": [
        ["cargo", "build", "-p", "mineworld-cli"],
        ["python3", "scripts/ci_godot.py", "slice", "--drive"],
        ["python3", "scripts/ci_godot.py", "slice", "--world", "--link"],
        ["python3", "scripts/ci_godot.py", "slice", "--world", "--target"],
        # S33-c (ARC-144): Lakeside on the same server path, drawn from its depiction file (S33-d); its
        # scene walls against the server's along the whole probe route, now that S33-e draws the pier and
        # S33-f the bakery's and the boat shed's rooms (S33-d sec.15, C11; D-S33d-16)
        ["python3", "scripts/ci_godot.py", "slice", "--world=lakeside", "--link"],
        ["python3", "scripts/ci_godot.py", "slice", "--world=lakeside", "--geometry"],
        # The three worlds' `--sit-points` probes (S33-f AC-f-2, S34-f SD-34f-7 items 1-5) are not here: ci.yml's
        # seat3d gate runs them per pull request, with the cast's real bodies, on every full run and every change
        # that can move a seat (scripts/ci_seat3d.py, ARC-154). Here, with real bodies, Lakeside's outran ci_godot's
        # 900 s (nightly 49079289981; the gate measured 1565-3980 s). Operator ruling 2026-12-12, option (b).
        # SJ C3: the world-agnostic join check (seated, a place disclosed, then leave; nothing submitted),
        # self-hosted so CI needs no external server
        ["python3", "scripts/ci_godot.py", "slice", "--world=market-town", "--join-check"],
        # and its refusal path: a wrong invite exits 3 with a JOIN_REFUSED line and no invite in the output
        ["python3", "scripts/ci_join_refusal.py"],
        # S33-i's agent + 3D observer pair is its own layer, `agent-observer`, so that Windows runs it too.
        ["python3", "scripts/ci_godot.py", "slice", "--world", "--geometry"],
        # S14 16f-b (ARC-52): a world with no depiction, drawn plainly from the server's walls and walked
        # through its doorways; the art held to the disclosure with the greybox pack too
        ["python3", "scripts/ci_godot.py", "slice", "--world=bodies-yard", "--link"],
        ["python3", "scripts/ci_godot.py", "slice", "--world", "--geometry",
         "--presentation=presentation/mineworld-greybox/3D", "--expect-plain"],
        ["bash", "clients/protocol/run.sh", "evidence"],
        ["bash", "clients/protocol/run.sh", "affordances"],
        ["bash", "clients/protocol/run.sh", "reconnect"],
        ["bash", "clients/protocol/run.sh", "perceived"],
        ["bash", "clients/protocol/run.sh", "deltas"],
        ["bash", "clients/protocol/run.sh", "admin"],
        ["cargo", "test", "-p", "mineworld-cli", "--test", "ac13_semantic_parity"],
        # S36-P4: runtime foot grounding (pr-s36-p4-foot-grounding.md §4 commit 4). Its own checks gate: the per-side
        # lift, flat on = off, the step straddle, the cost. Every body the client draws over the seed-1 course and
        # across the slice street's kerb is measured and recorded, not yet judged: the course's residual frames stay
        # record-only (Q-S36-P4-3); on the street, since S36-P4b's drawn-step colliders (Q-S36-P4-4) every body's
        # straddles pass and only the walker's touchdown frames remain (pr-s36-p4b-colliders-jog.md §7).
        ["python3", "tools/character_pipeline/cast.py", "feet", "--self-test", "artifacts/nightly/feet-selftest"],
        ["python3", "tools/character_pipeline/cast.py", "feet", "--run", "artifacts/nightly/feet-seed1",
         "--seed", "1", "--record-only"],
        ["python3", "tools/character_pipeline/cast.py", "feet", "--run", "artifacts/nightly/feet-street",
         "--scene", "street", "--record-only"],
        # S36-P5: every drawn prop of both towns' café, street and store, dumped by the slice, then judged
        # against the disclosed solids and its drawn support (`cast.py contact-scene`, PIPELINE.md §18).
        # Late, so a scene failure hides none of the probes above; the dumps are uploaded with the night.
        ["python3", "scripts/ci_godot.py", "slice", "--world", "--props",
         "--props-dump=artifacts/nightly/props/social-cafe"],
        ["python3", "scripts/ci_godot.py", "slice", "--world=market-town", "--props",
         "--props-dump=artifacts/nightly/props/market-town"],
        ["uv", "run", "--locked", "python", "tools/character_pipeline/cast.py", "contact-scene",
         "artifacts/nightly/props"],
        # S15 12e: bodies in the 3D client (step-11 §22.4; the QE-9 requirement on 13c's clients job).
        ["python3", "scripts/ci_godot.py", "slice", "--world", "--bodies"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
    # S33-i (AC-i-4, ARC-175): the scripted MCP agent walks Lakeside while a real 3D client watches from the
    # street. It needs Godot and the Python workspace and no bash launcher, so unlike `clients-probes` it runs
    # in all three `clients-<os>` jobs, after their `clients` layer, each of which sets up uv.
    "agent-observer": [
        ["uv", "sync", "--locked"],
        ["cargo", "build", "-p", "mineworld-cli"],
        ["cargo", "test", "-p", "mineworld-cli", "--test", "agent_with_3d_observer", "--", "--ignored",
         "--test-threads=1"],
        ["python3", "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ],
})
# The nightly's layers record how they ended (artifacts/nightly/layer-<layer>.txt): `started`, then
# `passed` or `failed at: <command>`. The night's verdict reads it, so that a layer that never started is
# INCONCLUSIVE and one that ran and failed is FAIL (I-13c-3). Per-PR layers write nothing.
# `farfield` is also the per-PR `farfield` job's layer (ci.yml), so that job writes a nightly status file too. That
# is harmless: only nightly.yml's jobs upload artifacts/nightly/, and the per-PR job is judged by its exit status
# through `test` (#763 review N1).
NIGHTLY_LAYERS = {
    "parity-long", "stability", "stability-replay", "stability-slow", "farfield", "core-repeat", "clients", "clients-probes", "agent-observer", "farfield-3d",
    "memory-scale-12", "memory-scale-100", "speech", "optional", "acceptance",
}

# The Python workspace (sdk/python; DECISIONS.md DEP-26, ARC-48's note of 2026-10-08). Its tests never
# join `core`, whose job is a required check that must not get slower (pr-s10-p3 QP3-3). Every
# command runs through the lock (`uv run --locked`). A repository script is run by `sys.executable`
# rather than the literal `python3`, which Windows does not have; these layers also run outside the
# container, on Windows and macOS.
# The workspace's members (root pyproject.toml): the SDK (S10 P3), the cognition package (S10 P5a) and the
# agent player library (S27-c).
PYTHON_MEMBERS = ["sdk/python", "cognition/lm-controller", "clients/agent"]
# The onboarding harness (S25 PR 25f, tools/onboarding/PROTOCOL.md §9): scripts run by path, and since ON-b
# (Q-OB-10) a workspace member that is not a package, whose only dependencies are the scripted seat's (mineworld-agent's
# Player and mineworld-sdk; never `mcp`, INV-S27-9); held to the same static checks; its tests run with the workspace's pytest. Its own tests
# never start an agent or call a model (INV-S25-6); its real_binary tests start the real server and the real adapter.
# The world tiler (pr-s28g §5.2) joins them: one script over PyYAML (the root dev group) and its tests.
PYTHON_TOOLS = ["tools/onboarding", "tools/worldgen"]
PYTHON_STATIC: list[list[str]] = [
    ["uv", "sync", "--locked"],
    ["uv", "run", "--locked", "ruff", "check", *PYTHON_MEMBERS, *PYTHON_TOOLS],
    ["uv", "run", "--locked", "ruff", "format", "--check", *PYTHON_MEMBERS, *PYTHON_TOOLS],
    ["uv", "run", "--locked", "pyright", *PYTHON_MEMBERS, *PYTHON_TOOLS],
]
# The character pipeline (tools/character_pipeline, S26-b1) is not a workspace member, so it is checked by path with
# the same tools; its contact checks' libraries (S36-P1) come from the root dev group. Its pyright configuration is in pyproject.toml
# (`executionEnvironments`), so that `import mwcast` resolves in the tests.
PIPELINE = "tools/character_pipeline"
PYTHON_STATIC += [
    ["uv", "run", "--locked", "ruff", "check", PIPELINE],
    ["uv", "run", "--locked", "ruff", "format", "--check", PIPELINE],
    ["uv", "run", "--locked", "pyright", f"{PIPELINE}/mwcast", f"{PIPELINE}/tests", f"{PIPELINE}/cast.py"],
]
# The asset-generation tooling (tools/asset_generation) is linted by path with its own ruff.toml; its offline
# provenance test needs `yaml`, from the root's dev group (S26 cast director).
ASSET_GENERATION = "tools/asset_generation"
PYTHON_STATIC += [
    ["uv", "run", "--locked", "ruff", "check", ASSET_GENERATION],
    ["uv", "run", "--locked", "ruff", "format", "--check", ASSET_GENERATION],
]
# The casting director's 64 generated files are pinned: --check re-derives them, refuses a stray or missing
# brief directory, and holds the cast to the operator's picks (step-26 §§7.1-7.4a).
CAST_DIRECTOR_CHECK = [
    sys.executable, f"{PIPELINE}/casting/cast_director.py",
    "--config", "presentation/mineworld-default/3D/characters/casting.yaml", "--check",
]
# pytest runs once per member, never over both at once: given two paths, pytest takes its rootdir and
# ini file from their common ancestor, the repository root, whose pyproject.toml has no pytest section,
# and both members' `addopts` (the network guard among them) would be dropped silently
# (pr-s10-p5-backends.md D-P5-11). The cognition member's `addopts` also deselect `live_model`; no CI
# command selects that marker (D-P5-12).
# The static checks are also part of `fast`: they add about 6 s to it, measured on PR #98's first run
# (uv sync 3.0 s, ruff 0.1 s, pyright 2.5 s), well under the 60 s the ruling allows (QP3-3), so a Python
# lint or type error blocks a merge like a Rust one. The `python` layers keep them too, so that they are
# also judged on Windows and macOS, where `fast` does not run (D-P3-11, AP-12).
LAYERS["fast"] += PYTHON_STATIC
# INV-S27-9 (ARC-96): `mcp` is clients/agent's alone. Its confinement test is a static scan of every
# pyproject.toml and .py file in the repository (a few seconds, no binary, no network), so it runs in `fast`
# on every pull request: a manifest or an import anywhere that brings `mcp` in is caught whatever the impact
# selection chose (#631, ON-b).
LAYERS["fast"].append(["uv", "run", "--locked", "pytest", "clients/agent/tests/test_mcp_confined.py"])
# The `python` layer's test commands, each with the area (a path, scripts/ci_impact.py PYTHON_AREAS) it
# tests. A pull request's impact selection runs only its areas' commands (`python --areas A,B`); a full run
# runs them all, in this order.
PYTHON_AREA_COMMANDS: list[tuple[str, list[str]]] = [
    ("sdk/python", ["uv", "run", "--locked", "pytest", "sdk/python"]),
    ("cognition/lm-controller", ["uv", "run", "--locked", "pytest", "cognition/lm-controller"]),
    ("clients/agent", ["uv", "run", "--locked", "pytest", "clients/agent"]),
    ("tools/onboarding", ["uv", "run", "--locked", "pytest", "tools/onboarding"]),
    ("tools/worldgen", ["uv", "run", "--locked", "pytest", "tools/worldgen"]),
    # Each optional pack's declared binary checks (S30-h1 §5.10 step 3, D-h1-3): here, where the debug binary is
    # built on all three platforms; seconds. `core` runs its tests from an archive and has no binary to hand.
    # The area is every Entity Pack (this script names no pack): a change to any of them re-runs the checks.
    ("entities",
     [sys.executable, "scripts/check_optional_packs.py", "run", "--binary", "target/debug/mineworld"]),
    (PIPELINE, ["uv", "run", "--locked", "pytest", f"{PIPELINE}/tests"]),
    (PIPELINE, [sys.executable, f"{PIPELINE}/cast.py", "check-characters"]),
    # S36-P1: C-3 and C-4 over every prop of the model library (needs numpy and the mesh libraries, so it runs
    # from the uv environment); a prop without a mount entry fails.
    (PIPELINE, ["uv", "run", "--locked", "python", f"{PIPELINE}/cast.py", "contact-items"]),
    (PIPELINE, CAST_DIRECTOR_CHECK),
    (ASSET_GENERATION, ["uv", "run", "--locked", "pytest", f"{ASSET_GENERATION}/tests"]),
    # Milestone D (S10 P7, D-P7-4): the real server and the real cognition process, started with the
    # workspace's interpreter, so it runs here, where both toolchains are, and is ignored in `core`. Its
    # unplugged half is an ordinary test and runs in `core`.
    ("cognition/lm-controller", [
        "cargo", "test", "-p", "mineworld-cli", "--test", "milestone_d", "--",
        "--ignored", "--exact", "she_remembers_across_the_two_views",
    ]),
    # Dialogue+memory C4 (pr-playable-dialogue-memory.md §5): the corrected-memory scenario through the real server,
    # the real cognition process (scripted model) and the MCP agent; ignored in `core` for the same reason. Its
    # operator-run live gate (`the_bounded_live_gate`) never runs in CI.
    ("cognition/lm-controller", [
        "cargo", "test", "-p", "mineworld-cli", "--test", "correction_memory", "--",
        "--ignored", "--exact", "she_answers_with_the_corrected_place_after_a_restart",
    ]),
    # B2 (pr-dialogue-b2-fact-recalls.md §8.3): the three dry cases of the fact-recall checks, the same scenario under
    # the gate's configuration with scripted models (`correction_b2_cognition.py`).
    ("cognition/lm-controller", [
        "cargo", "test", "-p", "mineworld-cli", "--test", "correction_memory", "--",
        "--ignored", "b2_dry_case_", "--test-threads=1",
    ]),
    # S31-d AC-d-11: the price clerk on a scripted LM (the real cognition process) and on `price-reporter`
    # post the same kind of notice, in two worlds; ignored in `core` for the same reason as Milestone D.
    ("cognition/lm-controller", ["cargo", "test", "-p", "mineworld-cli", "--test", "price_reporter_lm", "--",
                                 "--ignored"]),
    # MA-3b (ARC-383): `run --cognition` with a scripted stub child, run by the workspace's interpreter; ignored in
    # `core` for the same reason. Its refusals start no child and run in `core`.
    ("cognition/lm-controller", ["cargo", "test", "-p", "mineworld-cli", "--test", "lockstep_run", "--",
                                 "--ignored"]),
    # FR-1 (ARC-396, I-FR-3): one save read by lockstep, `perceived`, a joined client and a resumed lockstep run gives
    # one Observation, wordings included; ignored in `core` for the same reason.
    ("cognition/lm-controller", ["cargo", "test", "-p", "mineworld-cli", "--test", "worded_parity", "--",
                                 "--ignored"]),
    # The memory scale probe (step-28 §15.1.6, AS28-12' approved 2026-12-06): the café for 70 days through the debug
    # binary, about 4 min. A pseudo-area, not a path: scripts/ci_impact.py PROBE_PATHS selects it. `-m scale_probe`
    # replaces the member's `addopts` expression, which deselects the marker everywhere else.
    (PROBE_AREA, ["uv", "run", "--locked", "pytest", MEMORY_SCALE_PROBE, "-m", "scale_probe"]),
    # The 100-person gate's parts on two small worlds (`ARC-430`): a chain gives the memory of one pass.
    (PROBE_AREA, ["uv", "run", "--locked", "pytest", MEMORY_SCALE_PARTS, "-m", "scale_probe"]),
]
# The areas none of whose commands needs the `mineworld` binary.
PYTHON_NO_BINARY = {PIPELINE, ASSET_GENERATION}


def python_commands(areas: set[str] | None) -> list[list[str]]:
    """The `python` layer: the static checks, the binary when an area needs it, the areas' commands (all
    of them when `areas` is None), and the scratch check."""
    chosen = [command for area, command in PYTHON_AREA_COMMANDS if areas is None or area in areas]
    needs_binary = areas is None or bool(areas - PYTHON_NO_BINARY)
    return [
        *PYTHON_STATIC,
        # The real_server tests start the real binary; they fail, never skip, without it (D-P3-10).
        *([["cargo", "build", "-p", "mineworld-cli"]] if needs_binary else []),
        *chosen,
        [sys.executable, "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ]


def python_shard_commands(shard: str, areas: set[str] | None = None) -> list[list[str]]:
    """Shard K of N of the full `python` layer (#611; scripts/ci_python_shard.py places the units), or of the
    layer over `areas` alone (a native impact leg, #713): shard 1 runs the static checks (the others only
    `uv sync --locked`, their first), every shard builds the binary when a command it holds needs it, runs its
    units, and closes with the scratch check."""
    indices, count = ci_shard.parse_shard(shard)
    chosen = [(area, command) for area, command in PYTHON_AREA_COMMANDS if areas is None or area in areas]
    lm, others = ci_python_shard.shard_commands(chosen, ROOT, indices, count)
    no_binary = {tuple(command) for area, command in PYTHON_AREA_COMMANDS if area in PYTHON_NO_BINARY}
    needs_binary = bool(lm) or any(tuple(command) not in no_binary for command in others)
    return [
        *(PYTHON_STATIC if 1 in indices else [PYTHON_STATIC[0]]),
        *([["cargo", "build", "-p", "mineworld-cli"]] if needs_binary else []),
        *lm,
        *others,
        [sys.executable, "scripts/check_scratch.py", "left", "--target-dir", "target"],
    ]


LAYERS["python"] = python_commands(None)
# IC-7 (S10 P7): a copy of the checkout without `cognition/lm-controller/` and its workspace line still
# syncs, builds and passes — the SDK, the agent library, and the whole Rust workspace, Milestone D's
# unplugged run among it (`scripts/ci_removability.py`, `pr-s10-p7-milestone-d.md` D-P7-3). And ARC-347
# (16e D-e-3): a copy without the 3D client formats, lints and passes every Rust test. The 3D check runs
# first, so its verdict is in the log whatever IC-7's is; without Godot in the container, its 2D drive is
# left out by name (`--no-godot`).
LAYERS["removability"] = [
    [sys.executable, "scripts/ci_removability.py", "--target", "3d", "--no-godot"],
    [sys.executable, "scripts/ci_removability.py"],
]
# Each target on its own, so CI runs them as separate sharded jobs (#610: both serially outran 75 minutes);
# `--shard K/N` is passed through to ci_removability.py.
LAYERS["removability-3d"] = [LAYERS["removability"][0]]
LAYERS["removability-lm"] = [LAYERS["removability"][1]]
# #698: the nightly's `cache-warm` builds what each target's checks compile, and nothing is checked, under that
# target's Cargo cache key (the layer action's `cache: removability-3d|lm`), so pull requests restore main's entry.
LAYERS["removability-3d-warm"] = [[*LAYERS["removability-3d"][0], "--build-only"]]
LAYERS["removability-lm-warm"] = [[*LAYERS["removability-lm"][0], "--build-only"]]
# No Rust build: the tests that need the binary — the SDK's real_server tests and the cognition
# package's real_binary AC-10 scenario (pr-s10-p4 §5.10) — are deselected by name, visibly, here and
# nowhere else. A `-m` on the command line replaces the member's `addopts` `-m "not live_model"` rather
# than adding to it, so the cognition expression restates that deselection.
LAYERS["python-smoke"] = [
    *PYTHON_STATIC,
    ["uv", "run", "--locked", "pytest", "sdk/python", "-m", "not real_server"],
    [
        "uv", "run", "--locked", "pytest", "cognition/lm-controller",
        "-m", "not live_model and not real_binary and not slow and not scale and not scale_probe",
    ],
    ["uv", "run", "--locked", "pytest", "clients/agent", "-m", "not real_server"],
    ["uv", "run", "--locked", "pytest", "tools/onboarding", "-m", "not real_binary"],
    ["uv", "run", "--locked", "pytest", "tools/worldgen", "-m", "not real_binary"],
    ["uv", "run", "--locked", "pytest", f"{PIPELINE}/tests"],
    [sys.executable, f"{PIPELINE}/cast.py", "check-characters"],
    CAST_DIRECTOR_CHECK,
    ["uv", "run", "--locked", "pytest", f"{ASSET_GENERATION}/tests"],
]

# The pyright wrapper otherwise prefers whatever `node` is on PATH over the locked Node wheel, and asks
# PyPI for its newest version on every run (DEP-26).
COMMAND_ENVIRONMENT = {"PYRIGHT_PYTHON_GLOBAL_NODE": "0", "PYRIGHT_PYTHON_IGNORE_WARNINGS": "1"}

# Layers whose disk use is worth recording (step-14 A13-3: free disk and the size of target/).
MEASURES_DISK = {"core", "parity-long", "stability", "core-repeat", "memory-scale-12", "memory-scale-100"}

ENVIRONMENT: list[list[str]] = [
    ["rustc", "-V"],
    ["cargo", "-V"],
    ["cargo", "fmt", "--version"],
    ["cargo", "clippy", "--version"],
    ["cargo", "deny", "--version"],
    ["cargo", "nextest", "--version"],
    ["git", "--version"],
    ["uv", "--version"],
    ["git", "rev-parse", "HEAD"],
    ["git", "rev-parse", "--is-shallow-repository"],
    ["git", "config", "--get", "remote.origin.partialclonefilter"],
]
# The `docs` layer runs on the bare runner: probing `cargo` or `rustc` there would make rustup install
# the toolchain `rust-toolchain.toml` pins, which is the minute the layer exists to save.
ENVIRONMENT_OF: dict[str, list[list[str]]] = {
    "docs": [
        ["python3", "--version"],
        ["git", "--version"],
        ["git", "rev-parse", "HEAD"],
        ["git", "rev-parse", "--is-shallow-repository"],
    ],
}


def report(command: list[str]) -> None:
    """Prints a command's output for the record; its failure is information, not a verdict."""
    try:
        result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    except FileNotFoundError:
        print(f"[ci] {shlex.join(command)}: (not found on PATH)", flush=True)
        return
    output = (result.stdout or result.stderr).strip() or f"(none; exit {result.returncode})"
    print(f"[ci] {shlex.join(command)}: {output}", flush=True)


def size(path: Path) -> int:
    """Bytes under a directory, without following links (`du`, which Windows lacks)."""
    total = 0
    for directory, _, files in os.walk(path):
        for name in files:
            try:
                total += os.lstat(os.path.join(directory, name)).st_size
            except OSError:
                pass  # a file removed while walking: it no longer takes space
    return total


def gigabytes(count: int) -> str:
    return f"{count / 1024**3:.1f} G"


def disk(moment: str) -> None:
    """Prints free disk and target/'s size for the record, with no `df` or `du`, which Windows lacks;
    the record is information, never a verdict."""
    usage = shutil.disk_usage(ROOT)
    print(f"[ci] disk {moment}: {gigabytes(usage.free)} free of {gigabytes(usage.total)}", flush=True)
    for path in ("target", "target/tmp"):
        if (ROOT / path).exists():
            print(f"[ci]   {path}: {gigabytes(size(ROOT / path))}", flush=True)


def resolved(command: list[str]) -> list[str]:
    """`python3` is this interpreter: Windows runners have no `python3` on PATH. The listed command
    (`--list`) stays as written."""
    return [sys.executable, *command[1:]] if command[0] == "python3" else command


def offline_check() -> int:
    """EC-3 (b) on this runner (step-16 §16.12 PD-p3): vendor every dependency to a directory outside
    the checkout, then check the CLI with `--offline --frozen` against it and an empty CARGO_HOME, so
    nothing can come from the network or from a cache.

    The vendor directory and the empty home are siblings of the checkout and are removed afterwards.
    The configuration `cargo vendor` prints is written to a file with its directory as a `/` path, so
    it needs no escaping in TOML on Windows."""
    outside = ROOT.parent
    vendor = outside / "mineworld-vendor"
    home = outside / "mineworld-empty-cargo-home"
    config = outside / "mineworld-vendor.toml"
    for path in (vendor, home):
        shutil.rmtree(path, ignore_errors=True)
    home.mkdir()
    try:
        vendored = subprocess.run(
            ["cargo", "vendor", "--locked", "--versioned-dirs", str(vendor)],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if vendored.returncode != 0:
            print(vendored.stderr, file=sys.stderr, flush=True)
            return vendored.returncode
        lines = [
            f'directory = "{vendor.as_posix()}"' if line.startswith("directory = ") else line
            for line in vendored.stdout.splitlines()
        ]
        config.write_text("\n".join(lines) + "\n", encoding="utf-8")
        crates = sum(1 for entry in vendor.iterdir() if entry.is_dir())
        print(f"[ci] vendored {crates} crates to {vendor}; CARGO_HOME={home} (empty)", flush=True)
        environment = {**os.environ, "CARGO_HOME": str(home)}
        command = [
            "cargo", "check", "--offline", "--frozen", "--config", str(config), "-p", "mineworld-cli",
        ]
        print(f"[ci] $ {shlex.join(command)}", flush=True)
        return subprocess.run(command, cwd=ROOT, env=environment).returncode
    finally:
        for path in (vendor, home):
            shutil.rmtree(path, ignore_errors=True)
        config.unlink(missing_ok=True)


def result(layer: str, line: str) -> None:
    """Appends to a nightly layer's result file; per-PR layers have none."""
    if layer in NIGHTLY_LAYERS:
        path = ROOT / NIGHTLY_OUT / f"layer-{layer}.txt"
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, "a", encoding="utf-8", newline="\n") as out:
            out.write(line + "\n")


# Layers that may run as shards (ARC-110): `core`'s cargo commands become shard K's, and the scratch check
# still closes the layer, so each shard leaves nothing behind. `core-repeat` shards the same partition
# (ARC-149): shard K builds its targets, then samples its tests twice through ci_repeat.py.
# `clients` shards its Godot test targets by ci_godot.py's GODOT_WEIGHTS (the nightly's Linux and Windows jobs, which
# outran 75 and 100 minutes unsharded); its build, coverage and scratch checks run in every shard.
# `removability-3d` and `removability-lm` pass the shard to ci_removability.py, which runs `core`'s partition of
# the workspace's tests in its copy (#610). `python` shards its area commands and lm-controller's test files by
# ci_python_shard.py's weights (#611: one Windows job outran 75 minutes).
SHARDABLE = {"core", "core-repeat", "clients", "clients-impact", "removability-3d", "removability-lm", "python",
             memory_gate.LAYER}
GODOT_TESTS_COMMAND = ["python3", "scripts/ci_godot.py", "tests"]


def repeat_commands(cargo: list[list[str]]) -> list[list[str]]:
    """A shard's cargo commands as `core-repeat` runs them: the build as it is, and each test command
    sampled twice (`--no-fail-fast`, as the unsharded layer). The doctests, when the shard holds them,
    write their own summary beside repeat.txt; the report merges a job's summaries by sample."""
    out = []
    for command in cargo:
        if "--no-run" in command:
            out.append(command)
            continue
        summary = f"{NIGHTLY_OUT}/repeat{'-doc' if '--doc' in command else ''}.txt"
        flags = [] if "--no-fail-fast" in command else ["--no-fail-fast"]
        out.append(["python3", "scripts/ci_repeat.py", "--times", "2", "--summary", summary, "--",
                    *command[:2], *flags, *command[2:]])
    return out


def commands_of(layer: str, shard: str | None, archive: Path | None = None, selection: dict | None = None,
                areas: set[str] | None = None) -> list[list[str]]:
    """A layer's commands, or shard K/N's of it: ci_shard.py's cargo commands, then the layer's
    non-cargo-test commands in their order. `selection` (core) and `areas` (python) narrow a layer to a
    pull request's impact selection (scripts/ci_impact.py)."""
    if layer == "python" and areas is not None:
        return python_shard_commands(shard, areas) if shard is not None else python_commands(areas)
    if shard is None and layer == "core":
        shard = "1/1"
    if shard is None:
        return LAYERS[layer]
    if layer == "python":
        return python_shard_commands(shard)
    if layer in ("clients", "clients-impact"):
        return [[*command, "--shard", shard] if command[:3] == GODOT_TESTS_COMMAND else command
                for command in LAYERS[layer]]
    if layer in ("removability-3d", "removability-lm"):
        return [[*command, "--shard", shard] for command in LAYERS[layer]]
    if layer == memory_gate.LAYER:
        others = [gate_test(other) for other in memory_gate.shards(GATE_PARTS) if other != shard]
        return [command for command in LAYERS[layer] if command not in others]
    runner = "cargo" if layer == "core-repeat" else "nextest"
    source = archive if layer == "core" else None
    units = ci_archive.verify(source)["units"] if source is not None else None
    if layer == "core" and selection is not None:
        units = selection["units"]
        print(f"[ci] impact selection: {len(units)} unit(s): {' '.join(units)}", flush=True)
    cargo, account = ci_shard.shard_commands(shard, runner, source, units, selection if layer == "core" else None)
    print(f"[ci] shard {shard} of {layer}; {account}", flush=True)
    if layer == "core-repeat":
        return repeat_commands(cargo)
    return [*cargo, *(command for command in LAYERS[layer] if not ci_shard.is_test_run(command))]


FAILED_TESTS = ROOT / "target" / "ci-failed-tests.md"
TEST_FAILED = re.compile(r"^test (.+) \.\.\. FAILED$")
CARGO_RUNNING = re.compile(r"^\s*(?:Running|Doc-tests)\s+(.*)$")
# nextest's status line for a failed test: `FAIL [   0.010s] (1/9) mineworld-cli::far_field name` (the
# counter appears in newer versions); TIMEOUT and SIGSEGV-style aborts are failures too (DEP-163).
NEXTEST_FAILED = re.compile(r"^\s*(?:FAIL|TIMEOUT|SIGSEGV|SIGABRT|ABORT)\s+\[[^\]]*\]\s+(?:\([^)]*\)\s+)?(\S+)\s+(.+?)\s*$")
# A test that could not reach its judgement says so: its panic message begins `INCONCLUSIVE:` (the Godot checks
# killed at their slice limit, client_far_field.rs). libtest prints `thread '<name>' (<id>) panicked at <file>:` and
# the message on the next line; its summary `test result: FAILED. N passed; M failed; …` counts the failures.
PANICKED = re.compile(r"^thread '([^']+)'(?: \(\d+\))? panicked at ")
TEST_RESULT = re.compile(r"^test result: FAILED\. \d+ passed; (\d+) failed;")


def is_test(command: list[str]) -> bool:
    """A test run (not a build of its targets): its failure is reported, and the layer goes on."""
    return ci_shard.is_test_run(command)


def stream(command: list[str]) -> tuple[int, list[str]]:
    """Echo output as it arrives; retain only failure/status lines for diagnostics.

    The output is read as bytes and echoed unchanged, and decoded as UTF-8 (undecodable bytes replaced)
    only to match the lines kept: a text pipe would decode with the locale's code page, cp1252 on the
    Windows runners, and a test printing Chinese stopped the whole layer with UnicodeDecodeError
    (nightly 46296821527, clients-windows). `ci_repeat.py` reads its command the same way."""
    process = subprocess.Popen(
        resolved(command), cwd=ROOT, env={**os.environ, **COMMAND_ENVIRONMENT},
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    lines: list[str] = []
    after_panic = False
    assert process.stdout is not None
    for raw in process.stdout:
        sys.stdout.flush()
        sys.stdout.buffer.write(raw)
        sys.stdout.buffer.flush()
        line = raw.decode("utf-8", errors="replace")
        clean = re.sub(r"\x1b\[[0-?]*[ -/]*[@-~]", "", line).rstrip("\r\n")
        if (after_panic or CARGO_RUNNING.match(clean) or TEST_FAILED.match(clean) or NEXTEST_FAILED.match(clean)
                or PANICKED.match(clean) or TEST_RESULT.match(clean)):
            lines.append(clean)
        after_panic = bool(PANICKED.match(clean))
    return process.wait(), lines


def inconclusive_in(lines: list[str]) -> list[str]:
    """`test: first line of its message` for each test whose panic message begins `INCONCLUSIVE:`, when every
    test that failed was one (the `test result:` counts match the panics); otherwise [] and the command failed.
    A command with no panic and no count proves nothing either way, so it is a failure too."""
    panics: list[tuple[str, str]] = []
    failed = 0
    for index, line in enumerate(lines):
        panicked = PANICKED.match(line)
        if panicked:
            message = lines[index + 1] if index + 1 < len(lines) else ""
            panics.append((panicked.group(1), message))
        counted = TEST_RESULT.match(line)
        if counted:
            failed += int(counted.group(1))
    if not panics or failed != len(panics) or not all(m.startswith("INCONCLUSIVE:") for _, m in panics):
        return []
    return [f"{name}: {message}" for name, message in panics]


def failures_in(lines: list[str]) -> list[str]:
    """`binary: test` for every test cargo reports FAILED, in the order it ran them; `binary` is the
    `Running` line that preceded it."""
    binary, found = "(no binary named)", []
    for line in lines:
        running = CARGO_RUNNING.match(line)
        if running:
            binary = running.group(1)
        failed = TEST_FAILED.match(line)
        if failed:
            found.append(f"`{binary}`: `{failed.group(1)}`")
        failed = NEXTEST_FAILED.match(line)
        if failed:
            entry = f"`{failed.group(1)}`: `{failed.group(2)}`"
            # profile `ci` prints a failure at once and again in the final summary: list it once.
            if entry not in found:
                found.append(entry)
    return found


def write_failure_summary(
    layer: str, shard: str | None, failed: list[tuple[list[str], int]], failures: list[str]
) -> None:
    """The failing commands and tests of a failed layer, as Markdown for the job summary. The workflow's
    composite action appends it to the job's summary when it exists."""
    title = f"layer `{layer}`{f' shard {shard}' if shard else ''}"
    body = [f"### Failing tests: {title}", "", "Commands that failed:"]
    body += [f"- `{shlex.join(command)}` (exit {status})" for command, status in failed]
    body += ["", "Tests reported FAILED:"]
    body += [f"- {failure}" for failure in failures] or ["- (none parsed; see the log)"]
    FAILED_TESTS.parent.mkdir(parents=True, exist_ok=True)
    FAILED_TESTS.write_text("\n".join(body) + "\n", encoding="utf-8")


def run(layer: str, shard: str | None = None, archive: Path | None = None, selection: dict | None = None,
        areas: set[str] | None = None) -> int:
    print(f"[ci] layer {layer}{f' shard {shard}' if shard else ''} in {ROOT}", flush=True)
    FAILED_TESTS.unlink(missing_ok=True)
    if layer == "core":
        (ROOT / "target/nextest/ci/junit.xml").unlink(missing_ok=True)
    for command in ENVIRONMENT_OF.get(layer, ENVIRONMENT):
        report(resolved(command))
    measured = layer in MEASURES_DISK
    if measured:
        disk("before")
    result(layer, "started")
    started = time.monotonic()
    commands = commands_of(layer, shard, archive, selection, areas)
    failed: list[tuple[list[str], int]] = []
    failures: list[str] = []
    inconclusive: dict[int, list[str]] = {}  # index into `failed`: a test command whose every failure was one
    for command in commands:
        print(f"[ci] $ {shlex.join(command)}", flush=True)
        began = time.monotonic()
        try:
            status, lines = stream(command)
        except FileNotFoundError:
            print(f"[ci] {command[0]}: not found on PATH", flush=True)
            status, lines = 127, []
        print(f"[ci] exit {status} after {time.monotonic() - began:.1f} s: {shlex.join(command)}", flush=True)
        if command[:3] == ["cargo", "nextest", "run"]:
            try:
                failures += ci_results.failures(ROOT / "target/nextest/ci/junit.xml")
            except (OSError, ValueError, KeyError, ci_results.ElementTree.ParseError) as error:
                print(f"[ci] invalid/missing nextest result: {error}", flush=True)
                status = status or 2
        if status != 0:
            unreached = inconclusive_in(lines) if is_test(command) and command[:2] == ["cargo", "test"] else []
            if unreached:
                inconclusive[len(failed)] = unreached
            failed.append((command, status))
            failures += failures_in(lines) or [f"`{test}`" for test in unreached]
            # A failing `cargo test` does not stop the layer: every later test binary still runs and
            # reports (F-1), and the layer fails at the end. Any other failure stops it, as before.
            if not is_test(command):
                break
    if failed:
        if measured:
            disk("after (failed)")
        for index, (command, status) in enumerate(failed):
            if index in inconclusive:
                # The night reads `inconclusive at:` as INCONCLUSIVE, never as a pass (ci_nightly.judge_job); the
                # job still fails, so a per-PR gate never reads it as green either.
                tests = "; ".join(inconclusive[index])
                print(f"[ci] layer {layer} INCONCLUSIVE at: {shlex.join(command)}: {tests}", flush=True)
                result(layer, f"inconclusive at: {shlex.join(command)} (exit {status}): {tests}")
                continue
            print(f"[ci] layer {layer} FAILED at: {shlex.join(command)}", flush=True)
            result(layer, f"failed at: {shlex.join(command)} (exit {status})")
        write_failure_summary(layer, shard, failed, failures)
        return failed[0][1]
    if measured:
        disk("after")
    print(f"[ci] layer {layer} passed: {len(commands)} command(s) in {time.monotonic() - started:.1f} s")
    result(layer, f"passed in {time.monotonic() - started:.0f} s")
    return 0


def prune_cache() -> int:
    """Leaves target/ holding compiled dependencies only, so the cache CI saves stays small."""
    metadata = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if metadata.returncode != 0:
        print(metadata.stderr, file=sys.stderr)
        return metadata.returncode
    packages = sorted(package["name"] for package in json.loads(metadata.stdout)["packages"])
    shutil.rmtree(ROOT / "target" / "tmp", ignore_errors=True)
    # nextest's store (JUnit, run records; DEP-163): uploaded already, never cached.
    shutil.rmtree(ROOT / "target" / "nextest", ignore_errors=True)
    command = ["cargo", "clean"] + [argument for name in packages for argument in ("-p", name)]
    print(f"[ci] $ cargo clean -p <{len(packages)} workspace packages>", flush=True)
    status = subprocess.run(command, cwd=ROOT).returncode
    disk("after pruning")
    return status


def main(arguments: list[str]) -> int:
    known = ", ".join(LAYERS)
    if arguments == ["--prune-cache"]:
        return prune_cache()
    if arguments == ["--offline-check"]:
        return offline_check()
    selection = None
    if "--select" in arguments:
        position = arguments.index("--select")
        if position + 1 >= len(arguments) or "core" not in arguments:
            print("ci_layer.py: --select FILE requires core", file=sys.stderr)
            return 2
        try:
            selection = json.loads(Path(arguments[position + 1]).read_text(encoding="utf-8"))
            if selection.get("schema") != 1 or not selection.get("units"):
                raise ValueError("not an impact selection with units (scripts/ci_impact.py)")
        except (OSError, ValueError) as error:
            print(f"ci_layer.py: --select: {error}", file=sys.stderr)
            return 2
        arguments = arguments[:position] + arguments[position + 2:]
    areas = None
    if "--areas" in arguments:
        position = arguments.index("--areas")
        if position + 1 >= len(arguments) or "python" not in arguments:
            print("ci_layer.py: --areas A,B requires python", file=sys.stderr)
            return 2
        areas = {area for area in arguments[position + 1].split(",") if area}
        unknown = areas - {area for area, _ in PYTHON_AREA_COMMANDS}
        if not areas or unknown:
            print(f"ci_layer.py: --areas: unknown or empty {sorted(unknown)}", file=sys.stderr)
            return 2
        arguments = arguments[:position] + arguments[position + 2:]
    archive = None
    if "--archive" in arguments:
        position = arguments.index("--archive")
        if position + 1 >= len(arguments) or "core" not in arguments:
            print("ci_layer.py: --archive DIRECTORY requires core", file=sys.stderr)
            return 2
        archive = Path(arguments[position + 1]).resolve()
        arguments = arguments[:position] + arguments[position + 2:]
    shard = None
    if len(arguments) >= 2 and arguments[-2] == "--shard":
        shard, arguments = arguments[-1], arguments[:-2]
        if not any(argument in SHARDABLE for argument in arguments):
            print(f"ci_layer.py: only {', '.join(sorted(SHARDABLE))} runs as shards", file=sys.stderr)
            return 2
        try:
            if memory_gate.LAYER in arguments:
                memory_gate.shard_part(GATE_PARTS, shard)
            else:
                ci_shard.parse_shard(shard)
        except (ValueError, memory_gate.Refused) as error:
            print(f"ci_layer.py: {error}", file=sys.stderr)
            return 2
    if len(arguments) == 2 and arguments[0] == "--list" and arguments[1] in LAYERS:
        for command in commands_of(arguments[1], shard, archive, selection, areas):
            print(shlex.join(command))
        return 0
    # Several layers run in order and the first failure stops the rest: macOS packs its checks into two
    # jobs, because its runners are the scarce ones (ARC-110). A shard applies to the shardable layers.
    if arguments and all(argument in LAYERS for argument in arguments):
        for layer in arguments:
            status = run(layer, shard if layer in SHARDABLE else None, archive, selection, areas)
            if status != 0:
                return status
        return 0
    print(
        f"usage: ci_layer.py <layer>... [--shard K/N|K,L/N] | --list <layer> [--shard K/N] | --prune-cache"
        f"   (layers: {known})",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
