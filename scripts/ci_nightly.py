#!/usr/bin/env python3
"""The nightly workflow's gate, its per-job verdicts and its report (`docs/DECISIONS.md` ARC-83).

`.github/workflows/nightly.yml` names these subcommands; what each group runs is `scripts/ci_layer.py`'s.

    python3 scripts/ci_nightly.py gate --github-output FILE
        Whether tonight runs, and which groups. A scheduled night runs iff `main`'s head differs from the
        `head_sha` of the last nightly run on `main` that concluded success or failure (none → run); a
        dispatch on `main` with force=false decides the same way; force=true, a dispatch elsewhere and a
        scratch push always run; any `gh api` error runs the night, with the error as the reason. Groups
        come from the dispatch input or, on `scratch/<name>[-<group>][-issue]-nightly`, from the branch
        name; an unknown group is an error (exit 1), never "none". A skipped night inherits the verdict of
        the last real night on the same commit (`inherited` red or green, its date in the reason), so an
        unmoved main after a red night stays red.
        Environment: EVENT, REF, SHA, REPO, RUN_ID, FORCE, GROUPS, GH_TOKEN.
    python3 scripts/ci_nightly.py verdict --job NAME --outcome STATUS [--layer L ...] [--step NAME=OUTCOME ...]
        One job's verdict, PASS only on positive evidence (I-13c-3), written to
        artifacts/nightly/verdict-<job>.txt: a layer that never started, a layer that started and never
        finished, a step that was skipped or cancelled, a cancelled job and a probe without its summary
        are INCONCLUSIVE; a layer that failed at a command, a failed step and a failed probe are FAIL.
    python3 scripts/ci_nightly.py report --artifacts DIR
        The night: one row per expected job, `main`'s push run for the commit, flake candidates, baseline
        drift, a benchmark; then the issue (label `nightly` on main, `nightly-scratch` on a scratch
        `-issue-nightly` branch). Exits 1 iff the night is red, a skipped night included when it inherits red
        ("Nightly skipped, last real night red").
        Environment: NEEDS (toJSON(needs)), GATE_RUN, GATE_GROUPS, GATE_REASON, GATE_ISSUE, GATE_INHERITED, SHA, REF, REPO,
        RUN_ID, SERVER_URL, GH_TOKEN, GITHUB_STEP_SUMMARY.
    python3 scripts/ci_nightly.py report --artifacts DIR --suite weekly
        The weekly memory-scale gate (`weekly.yml`, ARC-83 note of 2026-11-30) through the same verdicts,
        rows and issue code: one row per WEEKLY_JOBS job, then the issue (label `weekly` on main, titled
        WEEKLY_ISSUE_TITLE; none on a scratch branch). Exits 1 iff the week is red.
        Environment: NEEDS, SHA, REF, REPO, RUN_ID, SERVER_URL, GH_TOKEN, RELEASE, GITHUB_STEP_SUMMARY.
    python3 scripts/ci_nightly.py --self-test
        The gate's decisions on recorded `gh api` answers (MN-6) and the verdict and report classifications.

Every value from a branch name, an input or a job output arrives through the environment, never through
an expression interpolated into a script. Standard library only, plus `gh`, which every hosted runner has.
"""

from __future__ import annotations

import contextlib
import datetime
import io
import json
import os
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field, replace
from pathlib import Path

import memory_gate
from ci_repeat import Sample, Transcript, classify
from ci_repeat import parse as parse_repeat

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "artifacts" / "nightly"
MAIN = "refs/heads/main"
WORKFLOW = "nightly.yml"
GROUPS = ("parity-long", "stability", "clients", "repeat", "memory-scale", "optional", "acceptance")
# The flake samples of one OS: the nightly's repeat shards, which together run the whole suite (ARC-149 item 7;
# every OS since ARC-110's note of 2026-11-30), and `main`'s push run's job of the same suite.
REPEAT_SHARDS = (("linux", 3, "test"), ("mac", 3, "test-macos"), ("windows", 5, "test-windows"))
REPEAT_OS = tuple((f"repeat-{os_name}", tuple(f"repeat-{os_name}-{k}" for k in range(1, count + 1)), main_job)
                  for os_name, count, main_job in REPEAT_SHARDS)
# Every job between the gate and the report, with its group: a job missing from `needs` is a red row,
# never an absent one.
JOBS = (
    ("parity-long-linux", "parity-long"), ("parity-long-arm", "parity-long"), ("parity-long-mac", "parity-long"),
    ("parity-long-windows", "parity-long"), ("parity-long", "parity-long"),
    ("stability-linux", "stability"), ("stability-mac", "stability"), ("stability-windows", "stability"),
    ("stability-windows-slow", "stability"),
    ("clients-linux", "clients"), ("clients-linux-2", "clients"), ("clients-linux-3", "clients"),
    ("clients-mac", "clients"),
    ("clients-windows", "clients"), ("clients-windows-2", "clients"),
    ("farfield-linux", "clients"), ("farfield-windows", "clients"), ("speech-linux", "clients"),
    *((job, "repeat") for _, shards, _ in REPEAT_OS for job in shards),
    # pr-s28g: the 12-person memory scale gate for 300 days, one job per OS (ARC-83 notes of 2026-11-30). The
    # 100-person gate runs weekly and before every release, in WEEKLY_WORKFLOW (operator ruling 2026-11-30).
    *((f"memory-scale-12-{os_name}", "memory-scale") for os_name in ("linux", "mac", "windows")),
    # S30-h1: optional packs' nightly checks and the workspace without them (X-S30-19).
    ("optional-linux", "optional"),
    # #913: the long acceptance runs that `core` has no time for (ci_layer.py ACCEPTANCE).
    ("acceptance-linux", "acceptance"),
)
WEEKLY_WORKFLOW = "weekly.yml"
WEEKLY_JOBS = memory_gate.jobs()  # the world and the parts of each system (ARC-430)
WEEKLY_ISSUE_TITLE = "Weekly memory scale is red on main"
# The run-name of a weekly run dispatched with `release: true` (weekly.yml); ci_release.py's verify-tag looks
# for a green run of this name on the tagged commit.
WEEKLY_RELEASE_RUN_NAME = "Weekly memory scale (release gate)"
# Reds whose cause is measured and recorded, waiting for a ruling. Each row still counts red (the night is RED
# while one is); the summary names the explanation first and lists them under "Known reds". Remove an entry
# when its ruling lands.
# The 100-person gate's entry was removed when the operator ruled it weekly (2026-11-30).
KNOWN_REDS: dict[str, str] = {}
# The same for one test: `{target::test: its issue and what is known}`. Its job stays FAIL, and every other failure of
# that job is named beside it. Only the test's name is compared, not the cause of its failure. Remove an entry with the
# pull request that repairs it; the report says when its issue is closed (closed_known_reds).
KNOWN_RED_TESTS: dict[str, str] = {}
TREND_NIGHTS = 14
ISSUE_TITLE = "Nightly CI is red on main"


@dataclass(frozen=True)
class Suite:
    """A workflow whose jobs the report judges: its jobs with their groups, the artifact prefix its jobs upload
    under, and its one issue. The nightly and the weekly share every verdict, row and issue rule."""
    name: str
    jobs: tuple[tuple[str, str], ...]
    prefix: str
    issue_title: str
    label: str


NIGHTLY = Suite("Nightly", JOBS, "nightly-", ISSUE_TITLE, "nightly")
WEEKLY = Suite("Weekly memory scale", tuple((job, "memory-scale") for job in WEEKLY_JOBS), "weekly-",
               WEEKLY_ISSUE_TITLE, "weekly")
VERDICTS = ("PASS", "FAIL", "INCONCLUSIVE")


class Unmet(Exception):
    """A step could not be done; the message names it."""


def gh(*arguments: str) -> str:
    result = subprocess.run(["gh", *arguments], cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        raise Unmet(f"gh {' '.join(arguments[:3])}: exit {result.returncode}: {result.stderr.strip()[-400:]}")
    return result.stdout


# ------------------------------------------------------------------------------------------------ gate


@dataclass
class Gate:
    run: bool
    groups: list[str]
    reason: str
    issue: str = ""
    last: str = ""
    inherited: str = ""     # on a skipped night: "red" or "green", the last real night's verdict


def groups_of(event: str, ref: str, requested: str) -> tuple[list[str], bool]:
    """(groups, issue mode). A dispatch names groups; a scratch branch may name one before `-nightly`."""
    if event == "workflow_dispatch":
        names = [name.strip() for name in (requested or "all").split(",") if name.strip()]
        if names == ["all"]:
            return list(GROUPS), False
        unknown = [name for name in names if name not in GROUPS]
        if unknown or not names:
            raise Unmet(f"unknown group(s) {', '.join(unknown) or '(none)'}; groups are all, {', '.join(GROUPS)}")
        return [name for name in GROUPS if name in names], False
    branch = ref.removeprefix("refs/heads/")
    stem = branch.removesuffix("-nightly") if branch.startswith("scratch/") and branch.endswith("-nightly") else ""
    issue = stem.endswith("-issue")
    stem = stem.removesuffix("-issue")
    named = [name for name in GROUPS if stem.endswith(f"-{name}")]
    return (named[-1:] if named else list(GROUPS)), issue


def decide(event: str, ref: str, sha: str, run_id: str, force: str, requested: str,
           runs: list[dict[str, object]] | Unmet) -> Gate:
    """The gate's decision from the event and the earlier nightly runs on main (or the error reading them)."""
    groups, issue = groups_of(event, ref, requested)
    label = "nightly" if ref == MAIN else ("nightly-scratch" if issue else "")
    keyed = event == "schedule" or (event == "workflow_dispatch" and ref == MAIN and force == "false")
    if not keyed:
        why = {"workflow_dispatch": f"dispatched on {ref}" + (" with force" if force == "true" else ""),
               "push": f"pushed to {ref}"}.get(event, f"event {event}")
        return Gate(True, groups, why, label)
    if isinstance(runs, Unmet):
        return Gate(True, groups, f"run: the earlier nightly runs could not be read ({runs})", label)
    earlier = [run for run in runs if str(run.get("id")) != run_id and run.get("conclusion") in ("success", "failure")]
    if not earlier:
        return Gate(True, groups, "run: no earlier nightly run on main concluded", label)
    last = earlier[0]
    previous = f"run {last.get('id')} on {str(last.get('head_sha'))[:12]}"
    if last.get("head_sha") == sha:
        # The last real night is the oldest of the run of nights on this same commit: the one that ran (a skipped
        # night inherits its verdict, so the run of nights keeps it). A skipped night never reads green after a red
        # one (#668's audit: three skipped nights on 61712a3e concluded success after the real night was red).
        # The real night is the first one on this commit, whatever its conclusion: a cancelled or startup-failed
        # night is a real night that proved nothing. Green only on `success` (#697 review, item 4).
        on_commit = [run for run in runs if str(run.get("id")) != run_id and run.get("head_sha") == sha]
        real = min(on_commit, key=lambda run: int(run.get("id", 0)))
        # The night's own recorded verdict (`report`'s "Verdict of the night" step, read by gate() into
        # `night_verdict`), never the run's conclusion: a reporting failure fails the run but not the night (#721
        # review R1). A night with no readable verdict is inconclusive, never green.
        verdict = str(real.get("night_verdict") or "inconclusive")
        if verdict not in ("green", "red"):
            verdict = "inconclusive"
        when = str(real.get("created_at", ""))[:10] or "unknown date"
        return Gate(False, groups, f"skipped: main unmoved since {previous}; last real night {when} "
                    f"(run {real.get('id')}) {verdict}", label, previous, verdict)
    return Gate(True, groups, f"run: main moved since {previous} to {sha[:12]}", label, previous)


def nightly_runs(repo: str) -> list[dict[str, object]] | Unmet:
    """The completed nightly runs on main, newest first (GitHub's order)."""
    try:
        answer = gh("api", f"repos/{repo}/actions/workflows/{WORKFLOW}/runs?branch=main&status=completed&per_page=30")
        return list(json.loads(answer)["workflow_runs"])
    except (Unmet, ValueError, KeyError) as error:
        return error if isinstance(error, Unmet) else Unmet(f"unreadable answer: {error}")


VERDICT_STEP = "Verdict of the night"
"""The `report` job's first step: its conclusion is the night's own verdict (success: green, failure: red), apart
from any failure to report it (#721 review R1)."""


def recorded_verdict(jobs: list[dict[str, object]]) -> str:
    """A run's night verdict from its jobs: the `report` job's VERDICT_STEP concluded success (green) or failure
    (red); anything else (no such job or step, skipped, cancelled, a run from before the step existed) is
    inconclusive."""
    for job in jobs:
        if job.get("name") != "report":
            continue
        for step in job.get("steps") or []:
            if isinstance(step, dict) and step.get("name") == VERDICT_STEP:
                return {"success": "green", "failure": "red"}.get(str(step.get("conclusion")), "inconclusive")
    return "inconclusive"


def with_night_verdicts(repo: str, sha: str, runs: list[dict[str, object]]) -> list[dict[str, object]]:
    """The runs, those on `sha` carrying `night_verdict` read from their jobs; a failed read leaves it inconclusive."""
    out = []
    for run in runs:
        if run.get("head_sha") == sha:
            try:
                # Every page (#721 review nit): one JSON job per line, so a nightly past 100 jobs still finds `report`.
                answer = gh("api", "--paginate", f"repos/{repo}/actions/runs/{run.get('id')}/jobs?per_page=100",
                            "--jq", ".jobs[] | {name, steps}")
                verdict = recorded_verdict([json.loads(line) for line in answer.splitlines() if line.strip()])
            except (Unmet, ValueError, KeyError) as error:
                print(f"[gate] run {run.get('id')}: its verdict could not be read ({error}); inconclusive")
                verdict = "inconclusive"
            run = {**run, "night_verdict": verdict}
        out.append(run)
    return out


def gate(output: str) -> int:
    env = os.environ
    event, ref = env.get("EVENT", ""), env.get("REF", "")
    keyed = event == "schedule" or (event == "workflow_dispatch" and ref == MAIN and env.get("FORCE") == "false")
    runs = nightly_runs(env.get("REPO", "")) if keyed else []
    if not isinstance(runs, Unmet):
        runs = with_night_verdicts(env.get("REPO", ""), env.get("SHA", ""), runs)
    decided = decide(event, ref, env.get("SHA", ""), env.get("RUN_ID", ""), env.get("FORCE", ""),
                     env.get("GROUPS", ""), runs)
    print(f"[gate] {decided.reason}; groups {', '.join(decided.groups)}; issue label {decided.issue or 'none'}")
    with open(output, "a", encoding="utf-8") as out:
        out.write(f"run={'true' if decided.run else 'false'}\n")
        out.write(f"groups=,{','.join(decided.groups)},\n")
        out.write(f"reason={decided.reason}\n")
        out.write(f"issue={decided.issue}\n")
        out.write(f"last={decided.last}\n")
        out.write(f"inherited={decided.inherited}\n")
    return 0


# --------------------------------------------------------------------------------------------- verdict


def judge_job(outcome: str, layers: dict[str, list[str] | None], steps: dict[str, str],
              probes: list[list[str]], failed_tests: list[str]) -> tuple[str, list[str]]:
    """One job's verdict from what its layers, steps and probes left behind. PASS needs positive evidence."""
    fails: list[str] = []
    unknown: list[str] = []
    for layer, lines in layers.items():
        if lines is None:
            unknown.append(f"layer {layer} never started (a setup step failed before it)")
        elif any(line.startswith("failed at: ") for line in lines):
            fails += [f"layer {layer} {line}" for line in lines if line.startswith("failed at: ")]
            unknown += [f"layer {layer} {line}" for line in lines if line.startswith("inconclusive at: ")]
        elif any(line.startswith("inconclusive at: ") for line in lines):
            # Every failure of that command was a test that could not reach its judgement (ci_layer.inconclusive_in):
            # the night says which, as INCONCLUSIVE, never as a pass.
            unknown += [f"layer {layer} {line}" for line in lines if line.startswith("inconclusive at: ")]
        elif not any(line.startswith("passed") for line in lines):
            unknown.append(f"layer {layer} started and never finished")
    for step, result in steps.items():
        if result == "failure":
            fails.append(f"step {step} failed")
        elif result != "success":
            unknown.append(f"step {step} did not run ({result or 'no outcome'})")
    for probe in probes:
        found = probe[0].removeprefix("verdict ") if probe else "INCONCLUSIVE"
        if found == "FAIL":
            fails += probe[1:]
        elif found != "PASS":
            unknown += probe[1:] or ["a probe file without a verdict"]
    fails += [f"failed test {test}" for test in failed_tests]
    if outcome == "cancelled":
        unknown.append("the job was cancelled or timed out")
    if not layers and not steps:
        unknown.append("no layer or step was named, so nothing was evidenced")
    if fails:
        return "FAIL", fails + unknown
    if unknown or outcome != "success":
        return "INCONCLUSIVE", unknown or [f"the job's status is {outcome} outside its layers"]
    return "PASS", []


def verdict(arguments: list[str]) -> int:
    pairs = list(zip(arguments[::2], arguments[1::2]))
    job = next((value for key, value in pairs if key == "--job"), "")
    outcome = next((value for key, value in pairs if key == "--outcome"), "")
    if len(arguments) % 2 or not job or any(key not in ("--job", "--outcome", "--layer", "--step") for key, _ in pairs):
        print("usage: ci_nightly.py verdict --job NAME --outcome STATUS [--layer L ...] [--step NAME=OUTCOME ...]",
              file=sys.stderr)
        return 2
    layers = {}
    for layer in (value for key, value in pairs if key == "--layer"):
        path = OUT / f"layer-{layer}.txt"
        layers[layer] = path.read_text(encoding="utf-8").splitlines() if path.is_file() else None
    steps = dict(value.partition("=")[::2] for key, value in pairs if key == "--step")
    probes = [path.read_text(encoding="utf-8").splitlines() for path in sorted(OUT.glob("probe-*.txt"))]
    failed = sorted({f"{sample.name}: {test}" for path in sorted(OUT.glob("*.txt"))
                     if (path.name.startswith("repeat") and path.name.endswith(".txt"))
                     or path.name.endswith("-tests.txt")
                     for sample in parse_repeat(path.read_text(encoding="utf-8")) for test in sample.failed})
    decided, detail = judge_job(outcome, layers, steps, probes, failed)
    # Notes inform and never decide: a test skipped on this leg by name (QC-5), with its reason.
    notes = OUT / "notes.txt"
    detail += [f"note: {line}" for line in notes.read_text(encoding="utf-8").splitlines()] if notes.is_file() else []
    OUT.mkdir(parents=True, exist_ok=True)
    lines = [f"job {job}", f"commit {os.environ.get('GITHUB_SHA', '?')}", f"verdict {decided}",
             *[f"detail {line}" for line in detail]]
    (OUT / f"verdict-{job}.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(f"[verdict] {line}" for line in lines), flush=True)
    return 0


# ---------------------------------------------------------------------------------------------- report


@dataclass
class Row:
    job: str
    group: str
    verdict: str            # PASS | FAIL | INCONCLUSIVE | skipped
    detail: list[str] = field(default_factory=list)
    wall: str = ""


def artifact_dir(artifacts: Path, name: str, prefix: str = "nightly-") -> Path:
    """Where the report job's download put artifact `name`. `download-artifact` with a pattern extracts each
    match into `<path>/<name>/`, except when exactly one artifact matches: then it extracts that one straight
    into `<path>/` (a single-group scratch night, run 46444219556). The flat layout is taken as `name`'s only when
    its own verdict file (`verdict-<job>.txt`, which every nightly job uploads) lies there, so another job's
    files are never read as this one's."""
    folder = artifacts / name
    job = name.removeprefix(prefix)
    if not folder.is_dir() and (artifacts / f"verdict-{job}.txt").is_file():
        return artifacts
    return folder


def artifact_folders(artifacts: Path, prefix: str) -> list[tuple[str, Path]]:
    """Every downloaded artifact whose name begins with `prefix`, with its folder, in either layout (see
    `artifact_dir`): its own `<path>/<name>/`, or `<path>/` for the single artifact whose verdict lies there."""
    found = [(path.name, path) for path in sorted(artifacts.glob(f"{prefix}*")) if path.is_dir()]
    for verdict_file in sorted(artifacts.glob("verdict-*.txt")):
        name = "nightly-" + verdict_file.name.removeprefix("verdict-").removesuffix(".txt")
        if name.startswith(prefix) and not (artifacts / name).is_dir():
            found.append((name, artifacts))
    return found


def read_verdict(path: Path) -> tuple[str, list[str]] | None:
    if not path.is_file():
        return None
    lines = path.read_text(encoding="utf-8").splitlines()
    found = next((line.removeprefix("verdict ") for line in lines if line.startswith("verdict ")), "")
    detail = [line.removeprefix("detail ") for line in lines if line.startswith("detail ")]
    return (found if found in VERDICTS else "INCONCLUSIVE"), detail


def known_tests(row: Row) -> list[str]:
    """The KNOWN_RED_TESTS that failed in this job."""
    failed = {line.rpartition(" ")[2] for line in row.detail if line.startswith("failed test ")}
    return [test for test in KNOWN_RED_TESTS if test in failed]


def known_red(row: Row) -> Row:
    """A row of KNOWN_REDS that is not green carries its explanation first. It stays red: an explained red is
    still not a pass, and only the ruling it waits for removes it from KNOWN_REDS."""
    if row.job in KNOWN_REDS and row.verdict not in ("PASS", "skipped"):
        row.detail = [f"known red: {KNOWN_REDS[row.job]}", *row.detail]
    for test in known_tests(row):
        issue = KNOWN_RED_TESTS[test].partition(",")[0]
        row.detail = [f"{line} (known: {issue})" if line.startswith("failed test ") and line.endswith(f" {test}")
                      else line for line in row.detail]
    return row


def closed_known_reds(repo: str) -> list[str]:
    """What the report says about KNOWN_RED_TESTS whose issue is no longer open, or could not be read."""
    lines = []
    for test, why in KNOWN_RED_TESTS.items():
        issue = why.partition(",")[0]
        try:
            state = json.loads(gh("issue", "view", issue.lstrip("#"), "-R", repo, "--json", "state"))["state"]
        except (Unmet, ValueError, KeyError) as error:
            lines.append(f"- `{test}`: the state of {issue} could not be read ({error})")
            continue
        if state != "OPEN":
            lines.append(f"- `{test}`: {issue} is closed. Remove the entry from KNOWN_RED_TESTS; if the test still "
                         "fails, it is a new failure")
    return ["", "### Known reds to look at", *lines, ""] if lines else []


def classify_jobs(needs: dict[str, dict[str, object]], groups: list[str], artifacts: Path,
                  suite: Suite = NIGHTLY) -> list[Row]:
    return [known_red(row) for row in _classify_jobs(needs, groups, artifacts, suite)]


def _classify_jobs(needs: dict[str, dict[str, object]], groups: list[str], artifacts: Path,
                   suite: Suite) -> list[Row]:
    rows = []
    for job, group in suite.jobs:
        if group not in groups:
            rows.append(Row(job, group, "skipped", ["not in tonight's groups"]))
            continue
        result = str(needs.get(job, {}).get("result", "absent from needs"))
        found = read_verdict(artifact_dir(artifacts, f"{suite.prefix}{job}", suite.prefix) / f"verdict-{job}.txt")
        if found is None:
            rows.append(Row(job, group, "INCONCLUSIVE", [f"no verdict artifact (job result: {result})"]))
        elif result == "cancelled":
            rows.append(Row(job, group, "INCONCLUSIVE", ["the job was cancelled", *found[1]]))
        else:
            rows.append(Row(job, group, found[0], found[1]))
    return rows


def red(rows: list[Row], gate_result: str) -> bool:
    return gate_result != "success" or any(row.verdict not in ("PASS", "skipped") for row in rows)


def decide_issue(is_red: bool, open_issue: str | None) -> str:
    """What the report does to the one issue: create, comment, close (with a comment) or nothing."""
    if is_red:
        return "comment" if open_issue else "create"
    return "close" if open_issue else "none"


def merged_samples(parts: list[list[Sample]]) -> list[Sample]:
    """One OS's samples from several summaries (its shards' and its doctests'), joined by sample name: a
    sample ran if any part of it ran, failed if any part failed, and is clean only if every part is."""
    merged: dict[str, Sample] = {}
    for part in parts:
        for sample in part:
            if sample.name not in merged:
                merged[sample.name] = Sample(sample.name, sample.status, sample.ran, set(sample.failed),
                                             set(sample.targets), sample.seconds, sample.scratch)
                continue
            into = merged[sample.name]
            into.status = into.status or sample.status
            into.ran = into.ran or sample.ran
            into.failed |= sample.failed
            into.targets |= sample.targets
            into.seconds += sample.seconds
            into.scratch = into.scratch if sample.scratch == "clean" else (
                sample.scratch if into.scratch == "clean" else f"{into.scratch}; {sample.scratch}")
    return list(merged.values())


def flake_section(artifacts: Path, main_samples: dict[str, Sample | None]) -> list[str]:
    lines = []
    for job, shards, main_job in REPEAT_OS:
        paths = [
            path
            for shard in shards
            for path in sorted(artifact_dir(artifacts, f"nightly-{shard}").glob("repeat*.txt"))
        ]
        if not paths:
            continue
        samples = merged_samples([parse_repeat(path.read_text(encoding="utf-8")) for path in paths])
        if main_samples.get(main_job) is not None:
            samples.append(main_samples[main_job])  # type: ignore[arg-type]
        judged = classify(samples)
        names = ", ".join(sample.name for sample in samples)
        lines += [f"- **{job}**: flake candidate `{test}`, {notes[0]}" for test, notes in judged.flakes.items()]
        lines += [f"- **{job}**: failure `{test}` (failed in every sample: {', '.join(where)})"
                  for test, where in judged.failures.items()]
        lines += [f"- **{job}**: sample {name} failed before any test ran (infrastructure, not evidence)"
                  for name in judged.inconclusive]
        if not (judged.flakes or judged.failures or judged.inconclusive):
            lines.append(f"- **{job}**: none ({len(samples)} samples: {names})")
    return lines or ["- none (no repeat group tonight)"]


def main_push_run(repo: str, sha: str) -> tuple[str, dict[str, Sample | None]]:
    """`ci.yml`'s push run for this commit (F-13c-2) and, per suite job, its sample for flake detection."""
    try:
        runs = json.loads(gh("api", f"repos/{repo}/actions/workflows/ci.yml/runs?head_sha={sha}&event=push&per_page=5"))
        completed = [run for run in runs["workflow_runs"] if run.get("status") == "completed"]
        if not completed:
            return "no completed push run of ci.yml for this commit", {}
        run = completed[0]
        jobs = json.loads(gh("api", f"repos/{repo}/actions/runs/{run['id']}/jobs?per_page=100"))["jobs"]
    except (Unmet, ValueError, KeyError) as error:
        return f"could not read ci.yml's push run: {error}", {}
    samples: dict[str, Sample | None] = {}
    for _, _, name in REPEAT_OS:
        job = next((job for job in jobs if job.get("name") == name), None)
        samples[name] = sample_of_job(repo, job) if job else None
    return f"ci.yml push run [{run['id']}]({run.get('html_url', '')}): {run.get('conclusion')}", samples


def sample_of_job(repo: str, job: dict[str, object]) -> Sample | None:
    if job.get("conclusion") == "success":
        return Sample("main-push", 0, True)
    if job.get("conclusion") != "failure":
        return None
    try:
        transcript = Transcript()
        for line in gh("api", f"repos/{repo}/actions/jobs/{job['id']}/logs").splitlines():
            # Each log line starts with a timestamp: `2026-10-10T10:17:00.0000000Z <line>`.
            transcript.read(line.split(" ", 1)[1] if line[:4].isdigit() and " " in line else line)
        return Sample("main-push", 1, transcript.ran, transcript.failed, transcript.targets)
    except Unmet:
        return None


def benchmark_section(artifacts: Path) -> list[str]:
    lines = ["| leg | world | run | days | seconds | ms / world-day | save |", "| --- | --- | --- | --- | --- | --- | --- |"]
    for name, folder in artifact_folders(artifacts, "nightly-parity-long-"):
        path = folder / "timings-parity-long.json"
        if not path.is_file():
            continue
        timings = json.loads(path.read_text(encoding="utf-8"))
        leg = name.removeprefix("nightly-")
        for world, runs in sorted(timings.get("worlds", {}).items()):
            for run in runs:
                size = f"{run['save_bytes'] / 1024**3:.2f} GiB" if run.get("save_bytes") else ""
                lines.append(f"| {leg} | {world} | {run['run']} | {run['days']} | {run['seconds']} | "
                             f"{1000 * run['seconds'] / run['days']:.0f} | {size} |")
    for name, folder in artifact_folders(artifacts, "nightly-stability-"):
        path = folder / "timings-stability-replay.json"
        if not path.is_file():
            continue
        leg = name.removeprefix("nightly-")
        for world, run in sorted(json.loads(path.read_text(encoding="utf-8")).get("worlds", {}).items()):
            lines.append(f"| {leg} | {world} | save + replay | {run['days']} | {run['run_seconds']} + "
                         f"{run['replay_seconds']} | {1000 * run['run_seconds'] / run['days']:.0f} | "
                         f"{run['save_bytes'] / 1024**3:.2f} GiB |")
    return lines if len(lines) > 2 else ["(no timings tonight)"]


def trend_section(repo: str, ref: str, run_id: str) -> list[str]:
    """The Linux x86_64 long record's wall time over the last nights, from their timing artifacts (D-7)."""
    branch = "&branch=main" if ref == MAIN else ""
    try:
        runs = json.loads(gh("api", f"repos/{repo}/actions/workflows/{WORKFLOW}/runs?status=completed{branch}&per_page=40"))
    except (Unmet, ValueError) as error:
        return [f"(trend unavailable: {error})"]
    lines = ["| run | commit | started | Linux x86_64 long record, s |", "| --- | --- | --- | --- |"]
    for run in [run for run in runs.get("workflow_runs", []) if str(run.get("id")) != run_id][:TREND_NIGHTS]:
        with tempfile.TemporaryDirectory(prefix="mineworld-nightly-trend-") as scratch:
            try:
                gh("run", "download", str(run["id"]), "-R", repo, "-n", "nightly-parity-long-linux", "-D", scratch)
                seconds = json.loads((Path(scratch) / "timings-parity-long.json").read_text(encoding="utf-8"))["seconds"]
            except (Unmet, OSError, ValueError, KeyError):
                continue
        lines.append(f"| {run['id']} | {str(run.get('head_sha'))[:12]} | {run.get('run_started_at', '')} | {seconds} |")
    return lines if len(lines) > 2 else ["(no earlier night with a Linux x86_64 long record)"]


def last_green_parity(repo: str, ref: str, sha: str, run_id: str) -> dict[str, object] | None:
    """The newest earlier night (on main, for main) of another commit whose `parity-long` job passed —
    the compare and the baselines both held there — so its Linux record is a reference to diff against."""
    branch = "&branch=main" if ref == MAIN else ""
    runs = json.loads(gh("api", f"repos/{repo}/actions/workflows/{WORKFLOW}/runs?status=completed{branch}&per_page=20"))
    for run in runs.get("workflow_runs", []):
        if str(run.get("id")) == run_id or run.get("head_sha") == sha:
            continue
        jobs = json.loads(gh("api", f"repos/{repo}/actions/runs/{run['id']}/jobs?per_page=100")).get("jobs", [])
        if any(job.get("name") == "parity-long" and job.get("conclusion") == "success" for job in jobs):
            return run
    return None


def drift_section(repo: str, ref: str, sha: str, run_id: str, artifacts: Path) -> list[str]:
    """When the baselines failed: the commits since the last night whose parity held, and the first line
    and chunk that changed since then."""
    baseline = artifacts / "nightly-parity-long" / "baseline.txt"
    if not baseline.is_file() or "baselines FAIL" not in baseline.read_text(encoding="utf-8"):
        return ["- none" if baseline.is_file() else "- not checked tonight"]
    lines = ["```text", *baseline.read_text(encoding="utf-8").splitlines()[-30:], "```"]
    try:
        green = last_green_parity(repo, ref, sha, run_id)
    except (Unmet, ValueError, KeyError) as error:
        return lines + [f"(the earlier nights could not be read: {error})"]
    if green is None:
        return lines + ["(no earlier night of another commit whose parity-long passed, to locate the drift)"]
    new = artifacts / "nightly-parity-long-linux" / "parity-long-linux-x86_64.txt"
    with tempfile.TemporaryDirectory(prefix="mineworld-nightly-drift-") as scratch:
        try:
            gh("run", "download", str(green["id"]), "-R", repo, "-n", "nightly-parity-long-linux", "-D", scratch)
        except Unmet as error:
            return lines + [f"(night {green['id']} has no Linux record: {error})"]
        located = subprocess.run([sys.executable, "scripts/ci_parity.py", "diff",
                                  str(Path(scratch) / "parity-long-linux-x86_64.txt"), str(new)],
                                 cwd=ROOT, capture_output=True, text=True)
    commits = subprocess.run(["git", "log", "--oneline", f"{green['head_sha']}..{sha}"], cwd=ROOT,
                             capture_output=True, text=True)
    return lines + [f"Since the last night whose parity-long passed, run {green['id']} on {str(green['head_sha'])[:12]}:",
                    "```text", *(commits.stdout.splitlines()[:40] or [commits.stderr.strip()]), "```",
                    "```text", *located.stdout.splitlines()[:60], "```"]


def render_rows(suite: Suite, rows: list[Row], env: dict[str, str], is_red: bool, run_line: str) -> list[str]:
    """The heading, the run line and one table row per job; the known reds after it. Every suite's report."""
    run_url = f"{env.get('SERVER_URL', '')}/{env.get('REPO', '')}/actions/runs/{env.get('RUN_ID', '')}"
    out = [f"## {suite.name} {'RED' if is_red else 'green'} on {env.get('SHA', '')[:12]} ({env.get('REF', '')})", "",
           f"Run: {run_url}. {run_line}", "", "| job | verdict | wall | detail |", "| --- | --- | --- | --- |"]
    for row in rows:
        detail = "; ".join(row.detail)[:500].replace("|", "\\|")
        out.append(f"| {row.job} | {row.verdict} | {row.wall} | {detail} |")
    known = [f"- **{row.job}** ({row.verdict}): {KNOWN_REDS[row.job]}" for row in rows
             if row.job in KNOWN_REDS and row.verdict not in ("PASS", "skipped")]
    known += [f"- `{test}`: {why}" for test, why in KNOWN_RED_TESTS.items()
              if any(f" {test} (known: " in line for row in rows for line in row.detail)]
    if known:
        out += ["", "### Known reds (explained, awaiting a ruling; still red)", *known]
    return out


def render_report(rows: list[Row], env: dict[str, str], main_line: str, flakes: list[str], drift: list[str],
                  bench: list[str], trend: list[str], is_red: bool) -> str:
    out = render_rows(NIGHTLY, rows, env, is_red, f"Gate: {env.get('GATE_REASON', '')}.")
    out += ["", f"**ci.yml's own push run for this commit:** {main_line}", "", "### Flake candidates", *flakes,
            "", "### Baseline drift", *drift, "", "### Benchmark", *bench, "", f"### Trend (last {TREND_NIGHTS} nights)",
            *trend, ""]
    return "\n".join(out)


def walls(repo: str, run_id: str) -> dict[str, str]:
    from datetime import datetime

    try:
        jobs = json.loads(gh("api", f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100"))["jobs"]
    except (Unmet, ValueError, KeyError):
        return {}
    found = {}
    for job in jobs:
        if job.get("started_at") and job.get("completed_at"):
            began = datetime.fromisoformat(str(job["started_at"]).replace("Z", "+00:00"))
            ended = datetime.fromisoformat(str(job["completed_at"]).replace("Z", "+00:00"))
            found[str(job["name"])] = f"{(ended - began).total_seconds() / 60:.1f} min"
    return found


def issue_title(suite: Suite, label: str) -> str:
    """The suite's own title on main; on a scratch label, marked as scratch evidence."""
    return suite.issue_title if label == suite.label else f"{suite.issue_title} (scratch evidence, {label})"


def handle_issue(repo: str, label: str, is_red: bool, body: str, sha: str, run_id: str,
                 suite: Suite = NIGHTLY) -> None:
    gh("label", "create", label, "-R", repo, "--force", "--color", "B60205",
       "--description", f"The {suite.name} workflow (ARC-83) is red")
    listed = json.loads(gh("issue", "list", "-R", repo, "--label", label, "--state", "open", "--json", "number"))
    open_issue = str(listed[0]["number"]) if listed else None
    action = decide_issue(is_red, open_issue)
    title = issue_title(suite, label)
    if action == "create":
        gh("issue", "create", "-R", repo, "--label", label, "--title", title, "--body", body[:60000])
    elif action == "comment":
        gh("issue", "comment", str(open_issue), "-R", repo, "--body", body[:60000])
    elif action == "close":
        gh("issue", "comment", str(open_issue), "-R", repo, "--body", f"Green on {sha}, run {run_id}.")
        gh("issue", "close", str(open_issue), "-R", repo)
    print(f"[report] issue ({label}): {action}" + (f" #{open_issue}" if open_issue else ""), flush=True)


def skipped_night(reason: str, inherited: str) -> tuple[str, int]:
    """A skipped night's summary and exit code: it keeps the last real night's verdict, so an unmoved main after a
    red night stays red ("skipped, last real night <date> red"), never green for having run nothing."""
    if inherited == "red":
        return f"## Nightly skipped, last real night red\n\n{reason}\n", 1
    if inherited == "green":
        return f"## Nightly skipped\n\n{reason}\n", 0
    # No readable verdict for the last real night (#721 review R1): unknown is never green, and says so.
    return (f"## Nightly skipped, last real night inconclusive\n\n{reason}\n\nThe last real night recorded no "
            f"readable verdict, so nothing is known about this commit.\n"), 1


WEEKLY_STALE_DAYS = memory_gate.PLAN.overdue_after
"""A weekly that has not completed in this many days is overdue: its cron is weekly, and GitHub's scheduler drops
runs (weekly.yml's first Sunday, 2026-12-06 03:41Z, started nothing)."""


def weekly_overdue(runs: list[dict[str, object]], now: datetime.datetime) -> tuple[str, str, int] | None:
    """Why the weekly is overdue, a key that changes only when that fact does, and the run to look at (0: none); or None.
    A scheduled or dispatched run on main that finished within WEEKLY_STALE_DAYS makes it on time, and so does a newer one
    that is still going and younger than the plan allows: a run lasts up to about 13 hours, so on the night after a
    Sunday a sound one may not have ended. A run that was cut off or cancelled is named, because its schedule did
    start; but only while it is younger than WEEKLY_STALE_DAYS. After that no later one has started, which is another
    fact with a key of its own. A push run (a scratch branch) and a skipped one do not count."""
    counted = sorted((run for run in runs if run.get("event") in ("schedule", "workflow_dispatch")
                      and run.get("conclusion") != "skipped"), key=_started, reverse=True)
    done = [run for run in counted if run.get("status") == "completed" and run.get("conclusion") != "cancelled"]
    if done and (now - _started(done[0])).days < WEEKLY_STALE_DAYS:
        return None
    newest = counted[0] if counted else None
    if newest is not None and (not done or newest is not done[0]):
        number, date = int(str(newest.get("id", 0))), str(newest.get("created_at"))[:10]
        if (now - _started(newest)).days >= WEEKLY_STALE_DAYS:
            return f"no weekly run has started since run {number} of {date}, which did not finish", f"no-start-since-{number}", 0
        if newest.get("status") != "completed":
            if (now - _started(newest)).total_seconds() < memory_gate.PLAN.running_at_most * 86_400:
                print(f"[report] weekly check: run {number} is still running", flush=True)
                return None
            return f"run {number} of {date} has not ended", f"running-{number}", number
        return f"run {number} of {date} was cut off or cancelled", f"cut-off-{number}", number
    if not done:
        return (f"no scheduled or dispatched weekly run on main has completed (in the last {len(runs)} runs read)",
                "none", 0)
    age = (now - _started(done[0])).days
    return (f"the last completed weekly run ({done[0].get('id')}, {str(done[0].get('created_at'))[:10]}) is "
            f"{age} days old", str(done[0].get("id")), 0)


def _started(run: dict[str, object]) -> datetime.datetime:
    return datetime.datetime.fromisoformat(str(run.get("created_at", "")).replace("Z", "+00:00"))


def cut_off_jobs(jobs: list[dict[str, object]]) -> str:
    """The jobs of a run that did not end by themselves: GitHub says `cancelled` for a time-out as well."""
    return ", ".join(str(job.get("name")) for job in jobs if job.get("conclusion") == "cancelled") or "no job is marked"


def overdue_marker(key: str) -> str:
    """The line an overdue comment carries, so the next night comments only when the fact changed (#721 review)."""
    return f"<!-- weekly-overdue: {key} -->"


def already_said(repo: str, marker: str) -> bool:
    """Whether the open weekly issue's last comment (or its body, when it has none) carries `marker`."""
    listed = json.loads(gh("issue", "list", "-R", repo, "--label", WEEKLY.label, "--state", "open", "--json",
                           "number"))
    if not listed:
        return False
    seen = json.loads(gh("issue", "view", str(listed[0]["number"]), "-R", repo, "--json", "body,comments"))
    comments = seen.get("comments") or []
    last = str(comments[-1].get("body", "")) if comments else str(seen.get("body", ""))
    return marker in last


def check_weekly(repo: str) -> None:
    """The nightly watches the weekly (#720's audit): an overdue weekly opens or updates the weekly's own issue, so a
    scheduler that dropped it is seen; once per fact, not once a night (the last completed run's id, in a marker).
    A failure raises: `report` runs this after the nightly's own issue and turns a failure into a red job."""
    answer = gh("api", f"repos/{repo}/actions/workflows/{WEEKLY_WORKFLOW}/runs?branch=main&per_page=20")
    runs = list(json.loads(answer)["workflow_runs"])
    overdue = weekly_overdue(runs, datetime.datetime.now(datetime.timezone.utc))
    print(f"[report] weekly check: {overdue[0] if overdue else 'on time'}", flush=True)
    if overdue is None:
        return
    why, key, run = overdue
    marker = overdue_marker(key)
    if already_said(repo, marker):
        print("[report] weekly check: already said on the weekly issue; no new comment", flush=True)
        return
    if run:
        jobs = json.loads(gh("api", f"repos/{repo}/actions/runs/{run}/jobs?per_page=100"))["jobs"]
        if key.startswith("cut-off-"):
            why += f": {cut_off_jobs(jobs)}"
        body = (f"## {WEEKLY.issue_title}: overdue\n\n{why}. The schedule works; see the run: "
                f"{os.environ.get('SERVER_URL', '')}/{repo}/actions/runs/{run}\n\n{marker}\n")
    else:
        body = (f"## {WEEKLY.issue_title}: overdue\n\n{why}; the weekly gate has no recent result. Dispatch it "
                f"(`gh workflow run {WEEKLY_WORKFLOW}`) or find why its schedule did not start.\n\n{marker}\n")
    handle_issue(repo, WEEKLY.label, True, body, "", "", WEEKLY)


def weekly_after(env: dict[str, str], code: int) -> int:
    """The weekly check, after the nightly's own issue has been written (#721 review S1): it cannot keep the night's
    comment from #298. Its failure is printed and makes the job red, never silent."""
    if env.get("GATE_ISSUE") != NIGHTLY.label:
        return code
    try:
        check_weekly(env.get("REPO", ""))
    except (Unmet, ValueError, KeyError, OSError) as error:
        print(f"[report] weekly check FAILED: {error}; the night's own verdict and issue stand", flush=True)
        return 1
    return code


VERDICT_FILE = "night-verdict.json"
"""What the verdict step hands the report step: {"verdict": "green"|"red", "skipped": bool, "body": str}."""


NOTED_JOBS = ("cache-warm", "cast-lfs")
"""Jobs the report needs but does not judge (#722 review): their result is a line in the night's text, never a verdict
row and never a reporting failure. `cache-warm` writes main's removability Cargo caches; a failure means slower pull
requests, not a red night. `cast-lfs` fetches the cast's bodies for the client jobs; when it fails they do not run, and
their missing verdicts make the night red: the line says why (#720)."""


def cache_warm_note(needs: dict[str, dict[str, object]]) -> str:
    """One line when `cache-warm` neither succeeded nor was skipped, so a cold cache does not go unnoticed."""
    result = str(needs.get("cache-warm", {}).get("result", "skipped"))
    if result in ("success", "skipped"):
        return ""
    return (f"\n**cache-warm: {result}.** Pull requests restore an older removability Cargo cache, or none, until it "
            f"succeeds; this does not change the night's verdict (#698).\n")


def cast_lfs_note(needs: dict[str, dict[str, object]]) -> str:
    """One line when `cast-lfs` neither succeeded nor was skipped: why the client jobs that need it did not run."""
    result = str(needs.get("cast-lfs", {}).get("result", "skipped"))
    if result in ("success", "skipped"):
        return ""
    return (f"\n**cast-lfs: {result}.** The cast's bodies were not fetched (Git LFS), so the client jobs that measure "
            f"them did not run and have no verdict (#720).\n")


def night_verdict(artifacts: Path) -> int:
    """`report`'s first step, VERDICT_STEP: the night's own verdict, written to VERDICT_FILE and the job summary
    before anything is reported. It exits 1 iff the night is not green, so its conclusion is the verdict the next
    skipped night inherits (gate(), with_night_verdicts); reporting failures happen in the next step and never
    change it (#721 review R1)."""
    env = dict(os.environ)
    needs = json.loads(env.get("NEEDS", "{}") or "{}")
    gate_result = str(needs.get("gate", {}).get("result", "absent"))
    if gate_result == "success" and env.get("GATE_RUN") != "true":
        body, code = skipped_night(env.get("GATE_REASON", ""), env.get("GATE_INHERITED", ""))
        skipped = True
    else:
        body, code = night_body(env, needs, gate_result, artifacts)
        skipped = False
    body += cache_warm_note(needs) + cast_lfs_note(needs)
    print(body, flush=True)
    if env.get("GITHUB_STEP_SUMMARY"):
        Path(env["GITHUB_STEP_SUMMARY"]).write_text(body, encoding="utf-8")
    artifacts.mkdir(parents=True, exist_ok=True)
    (artifacts / VERDICT_FILE).write_text(json.dumps({"verdict": "red" if code else "green", "skipped": skipped,
                                                      "body": body}), encoding="utf-8")
    return code


def report(artifacts: Path) -> int:
    """`report`'s second step: the issues. It reads the verdict step's file; it exits 1 only when reporting failed
    (printed), never for the night's verdict, which is the first step's."""
    env = dict(os.environ)
    try:
        recorded = json.loads((artifacts / VERDICT_FILE).read_text(encoding="utf-8"))
        is_red, skipped, body = recorded["verdict"] == "red", bool(recorded["skipped"]), str(recorded["body"])
    except (OSError, ValueError, KeyError) as error:
        is_red, skipped = True, False
        body = (f"## Nightly verdict unknown\n\nThe verdict step wrote nothing readable ({error}); the night is "
                f"inconclusive.\n")
    code = 0
    # A skipped night posts only when it is not green (#720's audit: three skipped nights after the red 2026-12-02
    # posted nothing); a green one changes nothing, the real night already closed the issue. A real night always
    # reports: red comments, green closes.
    if env.get("GATE_ISSUE") and (is_red or not skipped):
        code = post_nightly(env, is_red, body, code)
    return weekly_after(env, code)


def night_body(env: dict[str, str], needs: dict[str, dict[str, object]], gate_result: str,
               artifacts: Path) -> tuple[str, int]:
    """A real night's report body and verdict code (1: red)."""
    groups = [name for name in env.get("GATE_GROUPS", "").split(",") if name]
    rows = classify_jobs(needs, groups, artifacts)
    repo, sha, run_id, ref = env.get("REPO", ""), env.get("SHA", ""), env.get("RUN_ID", ""), env.get("REF", "")
    measured = walls(repo, run_id)
    for row in rows:
        row.wall = measured.get(row.job, "") if row.verdict != "skipped" else ""
    is_red = red(rows, gate_result)
    main_line, main_samples = main_push_run(repo, sha)
    body = render_report(rows, env, main_line, flake_section(artifacts, main_samples),
                         drift_section(repo, ref, sha, run_id, artifacts), benchmark_section(artifacts),
                         trend_section(repo, ref, run_id), is_red)
    body += "\n".join(closed_known_reds(repo))
    if gate_result != "success":
        body = f"**The gate did not succeed ({gate_result}); nothing is known about tonight.**\n\n" + body
    return body, 1 if is_red else 0


def post_nightly(env: dict[str, str], is_red: bool, body: str, code: int) -> int:
    """The night's own issue (#298): written first. A failure to write it is printed and makes the report step red,
    never a silent success; the weekly check still runs after it (#721 review S1). The night's verdict is the
    verdict step's and does not change (R1)."""
    try:
        handle_issue(env.get("REPO", ""), env["GATE_ISSUE"], is_red, body, env.get("SHA", ""), env.get("RUN_ID", ""))
    except (Unmet, ValueError, KeyError, OSError) as error:
        print(f"[report] nightly issue FAILED: {error}; the night's verdict was not posted", flush=True)
        return 1
    return code


def weekly_label(ref: str) -> str:
    """The weekly's issue label: `weekly` on main; none on a scratch branch (its evidence is the run itself)."""
    return WEEKLY.label if ref == MAIN else ""


CHAIN = "every part together"


def chain_row(artifacts: Path, sha: str) -> tuple[Row, str]:
    """What the parts handed the report, judged together (memory_gate.chain_faults), and what the week covered. A
    contradiction is a FAIL; a missing record is INCONCLUSIVE. So a wrong division or a broken chain never passes, even
    when every job's own verdict is PASS."""
    worlds, parts = memory_gate.read_week(artifacts, prefix=WEEKLY.prefix)
    wrong, unknown = memory_gate.chain_faults(memory_gate.PLAN, sha, worlds, parts)
    verdict_of = "FAIL" if wrong else "INCONCLUSIVE" if unknown else "PASS"
    return Row(CHAIN, "memory-scale", verdict_of, wrong + unknown), memory_gate.week_line(worlds, parts)


def weekly_report(artifacts: Path) -> int:
    """The week (weekly.yml): WEEKLY's rows through the nightly's verdict files and rules, and the same issue
    handling under its own label. Every weekly job always runs, so there is no gate and every row is judged. One more
    row judges the parts together."""
    env = dict(os.environ)
    needs = json.loads(env.get("NEEDS", "{}") or "{}")
    rows = classify_jobs(needs, ["memory-scale"], artifacts, WEEKLY)
    repo, sha, run_id, ref = env.get("REPO", ""), env.get("SHA", ""), env.get("RUN_ID", ""), env.get("REF", "")
    chain, covered = chain_row(artifacts, sha)
    rows.append(chain)
    measured = walls(repo, run_id)
    for row in rows:
        row.wall = measured.get(row.job, "")
    is_red = red(rows, "success")
    gate_line = ("Pre-release gate (`release: true`)." if env.get("RELEASE") == "true"
                 else "Weekly schedule or a plain dispatch.")
    body = "\n".join([*render_rows(WEEKLY, rows, env, is_red, gate_line), "", covered, ""])
    print(body, flush=True)
    if env.get("GITHUB_STEP_SUMMARY"):
        Path(env["GITHUB_STEP_SUMMARY"]).write_text(body, encoding="utf-8")
    if label := weekly_label(ref):
        handle_issue(repo, label, is_red, body, sha, run_id, WEEKLY)
    return 1 if is_red else 0


# ------------------------------------------------------------------------------------------- self-test


NOW = datetime.datetime(2026, 12, 6, 12, 0, tzinfo=datetime.timezone.utc)


def _weekly_run(event: str, conclusion: str, days_ago: int) -> dict[str, object]:
    started = NOW - datetime.timedelta(days=days_ago)
    return {"id": 100 + days_ago, "event": event, "status": "completed", "conclusion": conclusion,
            "created_at": started.strftime("%Y-%m-%dT%H:%M:%SZ")}


def skipped_report_calls(inherited: str, label: str = "nightly", fail: str = "") -> tuple[list[str], int, int]:
    """What the `report` job's two steps do on a skipped night that inherits `inherited`: the issue labels written
    (in order) with `weekly-check` when the weekly was checked, the verdict step's exit code and the report step's.
    No network: the issue and the weekly check are stubbed; `fail` names the one that raises (`nightly` or
    `weekly`)."""
    calls: list[str] = []
    saved = (handle_issue, check_weekly, dict(os.environ))

    def issue(repo: str, label: str, is_red: bool, *rest: object, **kw: object) -> None:
        if fail == "nightly":
            raise Unmet("gh issue comment: HTTP 502")
        calls.append(label if is_red else f"{label} (green: close)")

    def weekly(repo: str) -> None:
        calls.append("weekly-check")
        if fail == "weekly":
            raise Unmet("gh issue list: HTTP 502")

    globals()["handle_issue"], globals()["check_weekly"] = issue, weekly
    os.environ.update({"NEEDS": json.dumps({"gate": {"result": "success"}}), "GATE_RUN": "false",
                       "GATE_REASON": "skipped: main unmoved", "GATE_INHERITED": inherited, "GATE_ISSUE": label})
    os.environ.pop("GITHUB_STEP_SUMMARY", None)
    try:
        with tempfile.TemporaryDirectory() as scratch, contextlib.redirect_stdout(io.StringIO()):
            verdict = night_verdict(Path(scratch))
            reported = report(Path(scratch))
    finally:
        globals()["handle_issue"], globals()["check_weekly"] = saved[0], saved[1]
        os.environ.clear()
        os.environ.update(saved[2])
    return calls, verdict, reported


def no_verdict_file_report() -> tuple[list[tuple[str, bool]], int]:
    """The report step when the verdict step wrote nothing: what it posts (label, red) and its exit code."""
    posted: list[tuple[str, bool]] = []
    saved = (handle_issue, check_weekly, dict(os.environ))
    globals()["handle_issue"] = lambda repo, label, is_red, *rest, **kw: posted.append((label, is_red))
    globals()["check_weekly"] = lambda repo: None
    os.environ.update({"GATE_ISSUE": "nightly"})
    try:
        with tempfile.TemporaryDirectory() as scratch, contextlib.redirect_stdout(io.StringIO()):
            code = report(Path(scratch))
    finally:
        globals()["handle_issue"], globals()["check_weekly"] = saved[0], saved[1]
        os.environ.clear()
        os.environ.update(saved[2])
    return posted, code


def noted_job_verdict(job: str, result: str) -> tuple[int, bool]:
    """The verdict step on a green skipped night whose `job` (one of NOTED_JOBS) ended `result`: its exit
    code, and whether the night's text notes it (no network)."""
    saved = dict(os.environ)
    os.environ.update({"NEEDS": json.dumps({"gate": {"result": "success"}, job: {"result": result}}),
                       "GATE_RUN": "false", "GATE_REASON": "skipped: main unmoved", "GATE_INHERITED": "green"})
    os.environ.pop("GITHUB_STEP_SUMMARY", None)
    try:
        with tempfile.TemporaryDirectory() as scratch, contextlib.redirect_stdout(io.StringIO()):
            code = night_verdict(Path(scratch))
            body = json.loads((Path(scratch) / VERDICT_FILE).read_text(encoding="utf-8"))["body"]
    finally:
        os.environ.clear()
        os.environ.update(saved)
    return code, f"{job}: " in body


def real_green_night_with_cache_warm(result: str) -> tuple[int, bool]:
    """The verdict step on a night that ran (GATE_RUN=true), every JOBS row PASS, whose cache-warm ended `result`
    (#722 review: cache-warm runs only when the gate ran): its exit code, and whether the text notes it. The jobs'
    rows and the network sections are stubbed; the verdict and the note are the code under test."""
    names = ("classify_jobs", "walls", "main_push_run", "drift_section", "trend_section", "flake_section",
             "benchmark_section", "closed_known_reds")
    saved = ({name: globals()[name] for name in names}, dict(os.environ))
    globals().update({
        "classify_jobs": lambda needs, groups, artifacts, *rest: [Row(job, group, "PASS") for job, group in JOBS],
        "walls": lambda repo, run_id: {},
        "main_push_run": lambda repo, sha: ("main push run: stub", {}),
        "drift_section": lambda *arguments: [],
        "trend_section": lambda *arguments: [],
        "closed_known_reds": lambda repo: [],
        "flake_section": lambda *arguments: [],
        "benchmark_section": lambda *arguments: [],
    })
    needs = {"gate": {"result": "success"}, "cache-warm": {"result": result},
             **{job: {"result": "success"} for job, _ in JOBS}}
    os.environ.update({"NEEDS": json.dumps(needs), "GATE_RUN": "true", "GATE_GROUPS": "," + ",".join(GROUPS) + ","})
    os.environ.pop("GITHUB_STEP_SUMMARY", None)
    try:
        with tempfile.TemporaryDirectory() as scratch, contextlib.redirect_stdout(io.StringIO()):
            code = night_verdict(Path(scratch))
            body = json.loads((Path(scratch) / VERDICT_FILE).read_text(encoding="utf-8"))["body"]
    finally:
        globals().update(saved[0])
        os.environ.clear()
        os.environ.update(saved[1])
    return code, "cache-warm: " in body


def green_close_fails() -> int:
    """post_nightly on a green night whose closing of #298 fails: its exit code (no network)."""
    saved = globals()["handle_issue"]

    def failing(*arguments: object, **kw: object) -> None:
        raise Unmet("gh issue close: HTTP 502")

    globals()["handle_issue"] = failing
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            return post_nightly({"GATE_ISSUE": "nightly"}, False, "green", 0)
    finally:
        globals()["handle_issue"] = saved


def said_on_weekly(comments: list[str], body: str, marker: str) -> bool:
    """already_said over a stubbed `gh`: an open weekly issue with `body` and `comments`."""
    saved = globals()["gh"]
    answers = {"list": json.dumps([{"number": 7}]),
               "view": json.dumps({"body": body, "comments": [{"body": c} for c in comments]})}
    globals()["gh"] = lambda *arguments: answers[arguments[1]]
    try:
        return already_said("o/r", marker)
    finally:
        globals()["gh"] = saved


def known_red_state(answer: str | None) -> str:
    """closed_known_reds with one entry over a stubbed `gh` that answers `answer`, or fails."""
    saved, entries = globals()["gh"], dict(KNOWN_RED_TESTS)

    def answering(*arguments: str) -> str:
        if answer is None:
            raise Unmet("gh issue view: HTTP 502")
        return json.dumps({"state": answer})

    globals()["gh"] = answering
    KNOWN_RED_TESTS.clear()
    KNOWN_RED_TESTS["t::a"] = "#7, a self-test explanation"
    try:
        return "\n".join(closed_known_reds("o/r"))
    finally:
        globals()["gh"] = saved
        KNOWN_RED_TESTS.clear()
        KNOWN_RED_TESTS.update(entries)


def known_red_test_cases() -> list[tuple[str, bool]]:
    """KNOWN_RED_TESTS turns no row green. One entry of its own, so the cases hold when the list is empty."""
    entries, test, other = dict(KNOWN_RED_TESTS), "t::a", "failed test nightly-1: client_2d::walks"
    KNOWN_RED_TESTS.clear()
    KNOWN_RED_TESTS[test] = "#7, a self-test explanation"
    try:
        row = known_red(Row("clients-mac", "clients", "FAIL", [f"failed test nightly-1: {test}", other]))
        alone = known_red(Row("clients-mac", "clients", "FAIL", [f"failed test nightly-1: {test}"]))
        text = "\n".join(render_rows(NIGHTLY, [row], {}, True, ""))
        passed = "\n".join(render_rows(NIGHTLY, [Row("a", "b", "PASS", [])], {}, False, ""))
    finally:
        KNOWN_RED_TESTS.clear()
        KNOWN_RED_TESTS.update(entries)
    return [
        ("a known red test is marked, stays red, and hides no other failure",
         row.detail == [f"failed test nightly-1: {test} (known: #7)", other]
         and row.verdict == "FAIL" and red([row], "success")),
        ("a job whose only failure is a known red test stays FAIL and the night red",
         alone.detail == [f"failed test nightly-1: {test} (known: #7)"]
         and alone.verdict == "FAIL" and red([alone], "success")),
        ("the summary lists the known red test", f"- `{test}`: #7" in text),
        ("a known red test that passes is not listed", "### Known reds" not in passed),
        ("the report says when a known red's issue is closed", "#7 is closed" in known_red_state("CLOSED")),
        ("an open issue needs no word", known_red_state("OPEN") == ""),
        ("an issue that cannot be read is said, and stops nothing", "could not be read" in known_red_state(None)),
    ]


def self_test() -> int:
    sha, other = "a" * 40, "b" * 40
    runs = [{"id": 9, "head_sha": other, "conclusion": "cancelled"},
            {"id": 8, "head_sha": sha, "conclusion": "success", "night_verdict": "green"},
            {"id": 7, "head_sha": other, "conclusion": "failure"}]
    moved = [{"id": 8, "head_sha": other, "conclusion": "failure"}]
    unmoved = decide("schedule", MAIN, sha, "10", "", "", runs)
    cases: list[tuple[str, bool]] = [
        ("MN-6 an unmoved main on schedule is skipped, naming the previous run",
         not unmoved.run and "run 8 on aaaaaaaaaaaa" in unmoved.reason and unmoved.issue == "nightly"),
        ("MN-6 a cancelled run is not 'the last night'", decide("schedule", MAIN, other, "10", "", "", runs).run),
        ("MN-6 a moved main runs", decide("schedule", MAIN, sha, "10", "", "", moved).run),
        ("MN-6 force=true runs on an unmoved main", decide("workflow_dispatch", MAIN, sha, "10", "true", "all", runs).run),
        ("MN-6 force=false on main decides like the schedule",
         not decide("workflow_dispatch", MAIN, sha, "10", "false", "all", runs).run),
        ("MN-6 an api error runs, with the error as the reason",
         (lambda g: g.run and "boom" in g.reason)(decide("schedule", MAIN, sha, "10", "", "", Unmet("boom")))),
        ("no earlier night runs", decide("schedule", MAIN, sha, "10", "", "", []).run),
        # #668's audit: a red night, then unmoved nights, stay red, naming the real night's date.
        ("a red night followed by an unmoved night inherits red, with the real night's date",
         (lambda g: not g.run and g.inherited == "red" and "last real night 2026-12-02 (run 8) red" in g.reason)(
             decide("schedule", MAIN, sha, "10", "", "",
                    [{"id": 8, "head_sha": sha, "conclusion": "failure", "created_at": "2026-12-02T08:01:36Z",
                      "night_verdict": "red"},
                     {"id": 7, "head_sha": other, "conclusion": "success", "created_at": "2026-12-01T08:00:00Z"}]))),
        ("a chain of skipped nights keeps the oldest real night on the commit",
         (lambda g: g.inherited == "red" and "2026-12-02 (run 8)" in g.reason)(
             decide("schedule", MAIN, sha, "11", "", "",
                    [{"id": 10, "head_sha": sha, "conclusion": "failure", "created_at": "2026-12-04T08:00:00Z"},
                     {"id": 9, "head_sha": sha, "conclusion": "failure", "created_at": "2026-12-03T08:00:00Z"},
                     {"id": 8, "head_sha": sha, "conclusion": "failure", "created_at": "2026-12-02T08:01:36Z",
                      "night_verdict": "red"},
                     {"id": 7, "head_sha": other, "conclusion": "success", "created_at": "2026-12-01T08:00:00Z"}]))),
        ("an unmoved night after a green one stays green", unmoved.inherited == "green"),
        # #721 review R1: the night's own recorded verdict, never the run's conclusion.
        ("a green night whose run failed (its reporting failed) is inherited green",
         decide("schedule", MAIN, sha, "10", "", "",
                [{"id": 8, "head_sha": sha, "conclusion": "failure", "night_verdict": "green"}]).inherited == "green"),
        ("a red night whose run failed is inherited red",
         decide("schedule", MAIN, sha, "10", "", "",
                [{"id": 8, "head_sha": sha, "conclusion": "failure", "night_verdict": "red"}]).inherited == "red"),
        ("a successful run with no recorded verdict is inconclusive, never green",
         decide("schedule", MAIN, sha, "10", "", "",
                [{"id": 8, "head_sha": sha, "conclusion": "success"}]).inherited == "inconclusive"),
        ("the verdict step decides, the report step does not: green with a failed report",
         recorded_verdict([{"name": "report", "steps": [{"name": VERDICT_STEP, "conclusion": "success"},
                                                         {"name": "Report the night", "conclusion": "failure"}]}])
         == "green"),
        ("the verdict step decides: red with a failed report",
         recorded_verdict([{"name": "report", "steps": [{"name": VERDICT_STEP, "conclusion": "failure"},
                                                         {"name": "Report the night", "conclusion": "failure"}]}])
         == "red"),
        *[(f"a verdict step {how} is inconclusive",
           recorded_verdict([{"name": "report", "steps": [{"name": VERDICT_STEP, "conclusion": how}]}])
           == "inconclusive") for how in ("skipped", "cancelled", None)],
        ("a run without the verdict step (before #721) is inconclusive",
         recorded_verdict([{"name": "report", "steps": [{"name": "Report the night", "conclusion": "success"}]}])
         == "inconclusive"),
        ("another job's step of that name does not count",
         recorded_verdict([{"name": "gate", "steps": [{"name": VERDICT_STEP, "conclusion": "success"}]}])
         == "inconclusive"),
        ("a skipped night inheriting inconclusive exits 1 and says so",
         (lambda t: t[1] == 1 and "inconclusive" in t[0])(skipped_night("skipped: …", "inconclusive"))),
        # #697 review, item 4: only a successful real night is green.
        *[(f"a real night that ended {how} with no recorded verdict is inconclusive, never green",
           (lambda g: not g.run and g.inherited == "inconclusive" and "(run 8) inconclusive" in g.reason)(
               decide("schedule", MAIN, sha, "10", "", "",
                      [{"id": 9, "head_sha": sha, "conclusion": "success", "created_at": "2026-12-03T08:00:00Z"},
                       {"id": 8, "head_sha": sha, "conclusion": how, "created_at": "2026-12-02T08:00:00Z"},
                       {"id": 7, "head_sha": other, "conclusion": "success", "created_at": "2026-12-01T08:00:00Z"}])))
          for how in ("cancelled", "startup_failure")],
        ("a skipped night that inherits red exits 1 and says so",
         (lambda t: t[1] == 1 and "last real night red" in t[0])(skipped_night("skipped: …", "red"))),
        ("a skipped night that inherits green exits 0", skipped_night("skipped: …", "green")[1] == 0),
        # #720's audit: the skipped nights after a red one posted nothing; they now say so on the one issue.
        ("a skipped night that inherits red comments on the nightly issue first, then checks the weekly; red",
         skipped_report_calls("red") == (["nightly", "weekly-check"], 1, 0)),
        ("a skipped night that inherits green touches no issue, and still checks the weekly; green",
         skipped_report_calls("green") == (["weekly-check"], 0, 0)),
        ("a skipped night that inherits inconclusive comments on the nightly issue; not green",
         skipped_report_calls("inconclusive") == (["nightly", "weekly-check"], 1, 0)),
        ("a scratch night does not check the weekly",
         skipped_report_calls("green", "nightly-scratch") == ([], 0, 0)),
        # #721 review S1: the weekly check cannot keep a red night off #298, and neither failure is silent. R1: a
        # reporting failure fails the report step, never the verdict step the next skipped night inherits.
        ("a failing weekly check leaves the nightly comment written; verdict red, report step red",
         skipped_report_calls("red", fail="weekly") == (["nightly", "weekly-check"], 1, 1)),
        ("a failing weekly check on a green night: verdict green, report step red (loud, not inherited)",
         skipped_report_calls("green", fail="weekly") == (["weekly-check"], 0, 1)),
        ("a green night whose closing of #298 fails is a red report step, not a silent success",
         green_close_fails() == 1),
        ("a failure to post to #298: verdict red, report step red, the weekly still checked",
         skipped_report_calls("red", fail="nightly") == (["weekly-check"], 1, 1)),
        ("a report step with no verdict file posts the night as red (the verdict step already failed loudly)",
         no_verdict_file_report() == ([("nightly", True)], 0)),
        # The weekly alarm comments once per fact, not once a night (#721 review nit).
        ("weekly: a run that was cut off is named, with its own marker",
         weekly_overdue([_weekly_run("schedule", "success", 9), _weekly_run("schedule", "cancelled", 2)], NOW)
         == ("run 102 of 2026-12-04 was cut off or cancelled", "cut-off-102", 102)),
        ("weekly: once a cut-off run is as old as an overdue one, the schedule is what is wrong, with another marker",
         weekly_overdue([_weekly_run("schedule", "success", 30), _weekly_run("schedule", "cancelled", 23)], NOW)
         == ("no weekly run has started since run 123 of 2026-11-13, which did not finish", "no-start-since-123", 0)),
        ("weekly: the same where no run ever finished",
         (weekly_overdue([_weekly_run("schedule", "cancelled", 8)], NOW) or ("", "", 1))[1:] == ("no-start-since-108", 0)),
        ("weekly: a cut-off run a day younger than that is still named",
         (weekly_overdue([_weekly_run("schedule", "cancelled", 7)], NOW) or ("", "", 0))[1:] == ("cut-off-107", 107)),
        ("weekly: the jobs that were cut off are named",
         cut_off_jobs([{"name": "a", "conclusion": "cancelled"}, {"name": "b", "conclusion": "success"}]) == "a"),
        ("weekly: a run that has not ended in two days is named",
         weekly_overdue([{**_weekly_run("schedule", "", 2), "status": "in_progress"}], NOW)
         == ("run 102 of 2026-12-04 has not ended", "running-102", 102)),
        ("weekly: a later finished run answers an older one that was cut off",
         weekly_overdue([_weekly_run("schedule", "cancelled", 5), _weekly_run("schedule", "success", 3)], NOW) is None),
        ("weekly: a cancelled run after a recent finished one is no alarm",
         weekly_overdue([_weekly_run("schedule", "success", 3), _weekly_run("schedule", "cancelled", 1)], NOW) is None),
        ("weekly: the same last run keeps the same marker",
         weekly_overdue([_weekly_run("schedule", "success", 9)], NOW)[1]
         == weekly_overdue([_weekly_run("schedule", "success", 9)], NOW + datetime.timedelta(days=1))[1]),
        ("weekly: an overdue fact already in the last comment is not said again",
         said_on_weekly(["older", "x " + overdue_marker("109")], "", overdue_marker("109"))),
        ("weekly: a new fact is said",
         not said_on_weekly(["x " + overdue_marker("none")], "", overdue_marker("109"))),
        ("weekly: an issue whose only text is its body is read",
         said_on_weekly([], "y " + overdue_marker("none"), overdue_marker("none"))),
        # The weekly's cron did not fire on its first Sunday (2026-12-06): an overdue weekly opens its issue.
        *[(f"weekly: {name}", (weekly_overdue(runs_, NOW) is None) == on_time) for name, runs_, on_time in (
            ("no run at all is overdue", [], False),
            ("a scheduled run 3 days ago is on time", [_weekly_run("schedule", "success", 3)], True),
            ("a dispatched red run 3 days ago is on time (red is its own issue)", [_weekly_run("workflow_dispatch",
                                                                                              "failure", 3)], True),
            ("the last scheduled run 9 days ago is overdue", [_weekly_run("schedule", "success", 9)], False),
            ("a scratch push does not count", [_weekly_run("push", "success", 1)], False),
            ("a cancelled run does not count", [_weekly_run("schedule", "cancelled", 1)], False),
            ("a run still going is no alarm", [{**_weekly_run("schedule", "", 1), "status": "in_progress"}], True),
            ("a run still going after an old one is no alarm", [_weekly_run("schedule", "success", 9),
             {**_weekly_run("schedule", "", 1), "status": "in_progress"}], True),
        )],
        ("this run itself is never the last night", decide("schedule", MAIN, sha, "8", "", "", runs[1:2]).run),
        ("a scratch push runs its named group",
         decide("push", "refs/heads/scratch/13c-mn4-clients-nightly", sha, "1", "", "", []).groups == ["clients"]),
        ("a hyphenated group is read from the branch",
         groups_of("push", "refs/heads/scratch/13c-mn1-parity-long-nightly", "") == (["parity-long"], False)),
        ("an -issue scratch branch uses the scratch label",
         decide("push", "refs/heads/scratch/13c-mn9-stability-issue-nightly", sha, "1", "", "", []).issue == "nightly-scratch"
         and groups_of("push", "refs/heads/scratch/13c-mn9-stability-issue-nightly", "")[0] == ["stability"]),
        ("a plain scratch branch runs every group and touches no issue",
         (lambda g: g.groups == list(GROUPS) and g.issue == "")(decide("push", "refs/heads/scratch/13c-full-nightly", sha, "1", "", "", []))),
        ("dispatched groups are read", groups_of("workflow_dispatch", MAIN, "repeat, clients")[0] == ["clients", "repeat"]),
    ]
    try:
        groups_of("workflow_dispatch", MAIN, "clients,nonsense")
        cases.append(("MN-6 an unknown group is an error", False))
    except Unmet as unmet:
        cases.append(("MN-6 an unknown group is an error", "nonsense" in str(unmet)))
    cases += self_test_verdicts()
    cases += self_test_weekly_report()
    cases += self_test_workflow()
    cases += self_test_layout()
    failed = 0
    for name, good in cases:
        failed += not good
        print(f"[self-test] {'ok  ' if good else 'FAIL'} {name}")
    print(f"[self-test] {'passed' if not failed else f'FAILED: {failed} case(s)'}")
    return 0 if not failed else 1


def self_test_layout() -> list[tuple[str, bool]]:
    """Both layouts `download-artifact` leaves: one folder per artifact, or a single artifact flat in the root
    (run 46444219556, where a one-group night read INCONCLUSIVE although its verdict was PASS)."""
    timings = {"worlds": {"w": {"days": 10, "run_seconds": 5, "replay_seconds": 2, "save_bytes": 1}}}
    with tempfile.TemporaryDirectory(prefix="mineworld-nightly-layout-") as scratch:
        flat = Path(scratch) / "flat"
        flat.mkdir()
        (flat / "verdict-stability-mac.txt").write_text("verdict PASS\n", encoding="utf-8")
        (flat / "timings-stability-replay.json").write_text(json.dumps(timings), encoding="utf-8")
        rows = {row.job: row for row in classify_jobs({"stability-mac": {"result": "success"}}, ["stability"], flat)}
        nested = Path(scratch) / "nested"
        (nested / "nightly-stability-mac").mkdir(parents=True)
        (nested / "nightly-stability-mac" / "verdict-stability-mac.txt").write_text("verdict PASS\n", encoding="utf-8")
        nested_rows = {row.job: row for row in classify_jobs({}, ["stability"], nested)}
        flat_bench = benchmark_section(flat)
        # A flat repeat sample (not named after its job) is read for its own shard only: the root holds
        # repeat-linux-1's verdict, so the other OSes' shards find nothing (#647 review).
        repeat = Path(scratch) / "repeat"
        repeat.mkdir()
        (repeat / "verdict-repeat-linux-1.txt").write_text("verdict PASS\n", encoding="utf-8")
        (repeat / "repeat.txt").write_text(
            "run nightly-1 status 0 seconds 1.0 ran yes scratch clean\n", encoding="utf-8"
        )
        flakes = flake_section(repeat, {})
        return [
            ("a flat artifact of one kind is listed under no other prefix",
             artifact_folders(flat, "nightly-repeat") == [] and artifact_folders(flat, "nightly-parity-long-") == []
             and artifact_folders(flat, "nightly-stability-") == [("nightly-stability-mac", flat)]),
            ("a flat stability artifact yields no repeat row", flake_section(flat, {}) == ["- none (no repeat group tonight)"]),
            ("a flat repeat sample is read for its own OS",
             any(line.startswith("- **repeat-linux**: none (1 samples") for line in flakes)),
            ("a flat repeat sample is not read for another OS",
             not any(line.startswith(("- **repeat-mac**", "- **repeat-windows**")) for line in flakes)),
            ("a single artifact extracted flat is read: its verdict is PASS", rows["stability-mac"].verdict == "PASS"),
            ("the flat artifact is not read as another job's",
             rows["stability-linux"].verdict == "INCONCLUSIVE"
             and "no verdict artifact" in rows["stability-linux"].detail[0]),
            ("one folder per artifact is still read", nested_rows["stability-mac"].verdict == "PASS"),
            ("a flat artifact's timings are named by its own leg",
             any(line.startswith("| stability-mac | w | save + replay |") for line in flat_bench)),
        ]


def self_test_workflow() -> list[tuple[str, bool]]:
    """The workflow and JOBS name the same jobs: a job the report does not need is a red row, and a job JOBS
    does not list is never judged. Read as text (the job keys and the report's `needs` list), without YAML."""
    text = (ROOT / ".github" / "workflows" / WORKFLOW).read_text(encoding="utf-8")
    keys = set(re.findall(r"^  ([a-z0-9-]+):\n    name: \1$", text, re.MULTILINE))
    report = text[text.index("\n  report:\n"):]
    needs_block = report[report.index("    needs:\n") + len("    needs:\n"):]
    needs = re.findall(r"^      - ([a-z0-9-]+)$", needs_block[:needs_block.index("\n    if:")], re.MULTILINE)
    jobs = {job for job, _ in JOBS}
    # Every layer a nightly job runs (`layer:`) and every layer its verdict reads (`--layer`) records its result:
    # one missing from ci_layer.py's NIGHTLY_LAYERS writes no layer-<layer>.txt, so a green job reads "layer never
    # started" (S30-h1, run 46414521743). NIGHTLY_LAYERS is read as text, like the workflow: ci_layer.py needs a
    # newer Python than this script does.
    layer_source = (ROOT / "scripts" / "ci_layer.py").read_text(encoding="utf-8")
    recorded_block = re.search(r"^NIGHTLY_LAYERS = \{\n(.*?)^\}", layer_source, re.MULTILINE | re.DOTALL)
    recorded = set(re.findall(r'"([a-z0-9-]+)"', recorded_block.group(1))) if recorded_block else set()
    # Any indentation, and a value that is not a plain layer name is kept (and then fails the subset check)
    # rather than silently dropped (#665 review).
    run = set(re.findall(r"^\s+layer:\s*(\S+)\s*$", text, re.MULTILINE))
    judged = set(re.findall(r"--layer ([a-z0-9-]+)", text))
    return [
        ("every layer a nightly job runs or judges records its result (NIGHTLY_LAYERS)",
         bool(recorded) and bool(run) and (run | judged) <= recorded),
        ("every job of JOBS is a job of the workflow", jobs <= keys),
        ("the report needs the gate, exactly JOBS and the noted jobs",
         needs[:1] == ["gate"] and set(needs[1:]) == jobs | set(NOTED_JOBS)
         and len(needs) == len(jobs) + len(NOTED_JOBS) + 1 and not set(NOTED_JOBS) & jobs),
        # #722 review: a failed cache-warm is a line, never a verdict row or a reporting failure.
        ("a failed cache-warm adds one line", "cache-warm: failure" in cache_warm_note({"cache-warm": {"result":
                                                                                                        "failure"}})),
        ("a successful or skipped cache-warm adds nothing",
         cache_warm_note({"cache-warm": {"result": "success"}}) == cache_warm_note({}) == ""),
        ("a failed cache-warm leaves a green night green",
         noted_job_verdict("cache-warm", "failure") == (0, True)),
        ("a night that ran, every row green, cache-warm failed: green, and noted",
         real_green_night_with_cache_warm("failure") == (0, True)),
        ("a night that ran, every row green, cache-warm green: green, no note",
         real_green_night_with_cache_warm("success") == (0, False)),
        # A cancelled (timed-out) cache-warm leaves the cache as cold as a failed one: noted, by its result.
        ("a night that ran, every row green, cache-warm cancelled: green, and noted",
         real_green_night_with_cache_warm("cancelled") == (0, True)),
        *[(f"the note names the result: {result}", f"cache-warm: {result}." in cache_warm_note(
            {"cache-warm": {"result": result}})) for result in ("failure", "cancelled")],
        # #720: a failed or cancelled fetch of the cast's bodies is named; a good or unselected one is not.
        ("a cast-lfs that did not finish is named, any other is not",
         [bool(cast_lfs_note({"cast-lfs": {"result": r}})) for r in ("failure", "cancelled", "success", "skipped")]
         == [True, True, False, False] and "cast-lfs: failure." in cast_lfs_note({"cast-lfs": {"result": "failure"}})),
        ("a cast-lfs that did not finish is in the night's own text, a good one is not",
         [noted_job_verdict("cast-lfs", r) for r in ("failure", "cancelled", "success")]
         == [(0, True), (0, True), (0, False)]),
        ("every repeat shard of an OS is in JOBS",
         all(job in jobs for _, shards, _ in REPEAT_OS for job in shards)),
        # #721 review R1: the gate reads the verdict step by name; it runs first, always, before the report step.
        ("the report job's first step after setup is the verdict, named as the gate reads it, then the report",
         re.search(rf"- name: {re.escape(VERDICT_STEP)}\n        if: always\(\)\n(?:.*\n)*?        run: python3 "
                   r"scripts/ci_nightly\.py night-verdict --artifacts reports\n", report) is not None
         and report.index(f"- name: {VERDICT_STEP}") < report.index("- name: Report the night")
         and "run: python3 scripts/ci_nightly.py report --artifacts reports\n" in report),
        *self_test_weekly(keys, jobs),
    ]


def workflow_faults(text: str, plan: memory_gate.GatePlan = memory_gate.PLAN) -> list[tuple[str, str]]:
    """(job, what of it differs from the plan) for every job of the plan, "" for nothing: its shard, its time limit,
    what it waits for and takes over, what it hands on, and that its own record reaches the report. Text, not YAML."""
    bodies = dict(zip(*[iter(re.split(r"^  ([a-z0-9-]+):\n", text[text.index("\njobs:\n") + 7:], flags=re.MULTILINE)[1:])] * 2))
    out = []
    for system in plan.systems:
        chained = system.homes == memory_gate.ONE
        for part, shard in enumerate(memory_gate.shards(system)):
            job = memory_gate.part_job(system, part) if part else memory_gate.world_job(system)
            save, before = f"handover-save-{system.system}", f"handover-memory-{system.system}-{part - 1}"
            waits = [memory_gate.world_job(system)] if part else []
            takes = [(save, "artifacts/handover/save")] if part else []
            if chained and part > 1:
                waits.append(memory_gate.part_job(system, part - 1))
                takes.append((before, f"artifacts/handover/memory-{part - 1}"))
            hands = [] if part else [(save, "artifacts/handover/save/")]
            if chained and 0 < part < len(system.parts):
                hands = [(f"handover-memory-{system.system}-{part}", f"artifacts/handover/memory-{part}/")]
            body = bodies.get(job, "")
            head, _, steps = body.partition("    steps:\n")
            uploads = [step for step in re.split(r"^      - ", steps, flags=re.MULTILINE) if "actions/upload-artifact@" in step]
            handed = [step for step in uploads if "name: handover-" in step]
            keeps = "if: ${{ !cancelled() }}", "if-no-files-found: error\n", "overwrite: true\n", f"retention-days: {plan.keep_days}\n"
            wanted = {
                "is a job of its own": bool(body),
                "runner": f"    runs-on: {system.runner}\n" in head,
                "layer and shard": re.findall(r"^          (?:layer|shard): (\S+)$", steps, re.MULTILINE) == [memory_gate.LAYER, shard],
                "time limit": f"    timeout-minutes: {plan.limit_minutes}\n" in head,
                "waits for": re.findall(r"^      - (\S+)$", head, re.MULTILINE) == waits,
                "runs after a failed job, not after a cancel": ("    if: ${{ !cancelled() }}\n" in head) == bool(part),
                "takes over": re.findall(r"download-artifact@.*\n        with:\n          name: (\S+)\n          path: (\S+)\n", steps) == takes,
                "a hand-over that did not come does not end the job": steps.count("continue-on-error: true") == len(takes),
                "looks at what came": (f"memory_gate.py ready --system {system.system} --shard {shard}\n" in steps) == bool(part),
                "hands on": re.findall(r"name: (handover-\S+)\n          path: (\S+)\n", "".join(handed)) == hands
                and all(keep in step for step in handed for keep in keeps),
                "the report gets its record": any(f"name: {WEEKLY.prefix}{job}\n          path: artifacts/nightly/\n" in step
                                                  for step in uploads),
            }
            out.append((job, ", ".join(what for what, holds in wanted.items() if not holds)))
    return out


def planted_workflow_faults(text: str) -> list[tuple[str, bool]]:
    """A workflow that differs from the plan in one place is seen, and so is a plan that differs from the workflow."""
    def found(changed: str, plan: memory_gate.GatePlan = memory_gate.PLAN) -> str:
        return "; ".join(f"{job}: {fault}" for job, fault in workflow_faults(changed, plan) if fault)

    plan = memory_gate.PLAN
    chained = next(system for system in plan.systems if system.homes == memory_gate.ONE)
    last, name = len(chained.parts), chained.system
    plants = (
        ("another shard", f"          shard: {last}/{last}\n", f"          shard: 1/{last}\n", "layer and shard"),
        ("another runner", f"    runs-on: {chained.runner}\n", "    runs-on: another\n", "runner"),
        ("another time limit", f"    timeout-minutes: {plan.limit_minutes}\n", "    timeout-minutes: 1\n", "time limit"),
        ("a part that does not wait for the one before", f"      - {memory_gate.part_job(chained, last - 1)}\n    if", "    if", "waits for"),
        ("a part that takes over another file", f"          name: handover-memory-{name}-{last - 1}\n          path: artifacts/handover/memory-{last - 1}\n",
         f"          name: handover-memory-{name}-1\n          path: artifacts/handover/memory-1\n", "takes over"),
        ("a hand-over that may be empty", "          if-no-files-found: error\n", "          if-no-files-found: warn\n", "hands on"),
        ("a hand-over that cannot be replaced", "error\n          overwrite: true\n", "error\n", "hands on"),
        ("a hand-over kept for another time", f"          retention-days: {plan.keep_days}\n", "          retention-days: 90\n", "hands on"),
        ("a part that runs after a cancel", "    if: ${{ !cancelled() }}\n    runs-on", "    if: always()\n    runs-on", "runs after"),
        ("a part that does not look at what came", " ready --system ", " ready --sys ", "looks at what came"),
        ("a record that the report does not get", f"          name: weekly-{memory_gate.part_job(chained, last)}\n", "          name: weekly-x\n",
         "the report gets its record"),
    )
    cases = [(f"weekly.yml: {what} is seen", old in text and why in found(text.replace(old, new, 1))) for what, old, new, why in plants]
    more = replace(plan, systems=tuple(replace(one, parts=(*one.parts, 1)) for one in plan.systems))
    return [*cases, ("weekly.yml: a part of the plan without a job is seen", "is a job of its own" in found(text, more))]


def self_test_weekly(nightly_keys: set[str], jobs: set[str]) -> list[tuple[str, bool]]:
    """The 100-person memory scale gate runs weekly and before every release, never nightly (operator ruling
    2026-11-30; ARC-83 note of that date): its jobs are in WEEKLY_WORKFLOW, whose only schedule is one day a
    week and which takes a `release` input, and in neither nightly.yml nor JOBS."""
    text = (ROOT / ".github" / "workflows" / WEEKLY_WORKFLOW).read_text(encoding="utf-8")
    keys = set(re.findall(r"^  ([a-z0-9-]+):\n    name: \1$", text, re.MULTILINE))
    crons = re.findall(r'^    - cron: "([^"]+)"$', text, re.MULTILINE)
    fields = [cron.split() for cron in crons]
    weekly = len(fields) == 1 and len(fields[0]) == 5 and fields[0][2] == "*" and fields[0][3] == "*" and \
        fields[0][4].isdigit() and fields[0][0].isdigit() and fields[0][1].isdigit()
    report = text[text.index("\n  report:\n"):] if "\n  report:\n" in text else ""
    needs = re.findall(r"^      - ([a-z0-9-]+)$", report.split("    if:", 1)[0], re.MULTILINE)
    return [
        ("the 100-person jobs and the report are the weekly workflow's jobs", keys == {*WEEKLY_JOBS, "report"}),
        ("the weekly report needs every weekly job, always runs, may write the issue, and runs the weekly suite",
         needs == list(WEEKLY_JOBS) and "    if: always()\n" in report and "      issues: write\n" in report
         and "run: python3 scripts/ci_nightly.py report --artifacts reports --suite weekly\n" in report
         and "          pattern: weekly-*\n" in report),
        ("the weekly workflow is scheduled once a week, on one day", weekly),
        ("the weekly workflow takes a `release` dispatch input",
         re.search(r"^  workflow_dispatch:\n    inputs:\n      release:\n", text, re.MULTILINE) is not None),
        *[(f"weekly.yml: {job} is as the plan has it", fault == "") for job, fault in workflow_faults(text)],
        *planted_workflow_faults(text),
        ("no 100-person job is nightly", not (set(WEEKLY_JOBS) & (nightly_keys | jobs))),
    ]


def self_test_weekly_report() -> list[tuple[str, bool]]:
    """The weekly report judges WEEKLY_JOBS by the nightly's own rules and raises the weekly issue on main."""
    with tempfile.TemporaryDirectory(prefix="mineworld-weekly-selftest-") as tmp:
        artifacts = Path(tmp)
        first, second, third = WEEKLY_JOBS[:3]
        for job, verdict_line in ((first, "verdict PASS"), (second, "verdict FAIL")):
            (artifacts / f"weekly-{job}").mkdir()
            (artifacts / f"weekly-{job}" / f"verdict-{job}.txt").write_text(verdict_line + "\n", encoding="utf-8")
        needs = {job: {"result": "success"} for job in WEEKLY_JOBS}
        rows = {row.job: row for row in classify_jobs(needs, ["memory-scale"], artifacts, WEEKLY)}
        green = {job: {"result": "success"} for job in WEEKLY_JOBS}
        for job in WEEKLY_JOBS:
            (artifacts / f"weekly-{job}").mkdir(exist_ok=True)
            (artifacts / f"weekly-{job}" / f"verdict-{job}.txt").write_text("verdict PASS\n", encoding="utf-8")
        all_green = classify_jobs(green, ["memory-scale"], artifacts, WEEKLY)
        (artifacts / f"weekly-{third}" / f"verdict-{third}.txt").unlink()
        missing = classify_jobs({**green, third: {"result": "skipped"}}, ["memory-scale"], artifacts, WEEKLY)
        cut_off = classify_jobs({**green, second: {"result": "cancelled"}}, ["memory-scale"], artifacts, WEEKLY)
        no_records, _ = chain_row(artifacts, "a" * 40)
        world, *_ = memory_gate.PLAN.systems
        memory_gate.write_record(
            memory_gate.WorldRecord("b" * 40, world.system, "w", "i", memory_gate.PLAN.seed, memory_gate.PLAN.days, "s", 1, ("ann",)),
            artifacts / f"weekly-{memory_gate.world_job(world)}" / memory_gate.world_record_name())
        other_commit, _ = chain_row(artifacts, "a" * 40)
    body = "\n".join(render_rows(WEEKLY, list(rows.values()), {"SHA": "a" * 40}, True, "x"))
    return [
        ("the weekly rows are exactly WEEKLY_JOBS", list(rows) == list(WEEKLY_JOBS)),
        ("a weekly verdict file is read under its weekly- artifact",
         rows[first].verdict == "PASS" and rows[second].verdict == "FAIL"),
        ("a weekly job without a verdict is INCONCLUSIVE", rows[third].verdict == "INCONCLUSIVE"),
        ("a red or inconclusive week is red, and an all-green week is not",
         red(list(rows.values()), "success") and not red(all_green, "success")),
        ("a week with a skipped, a cancelled or a missing part is red",
         red(missing, "success") and red(cut_off, "success")),
        ("green verdicts without the parts' records are inconclusive", no_records.verdict == "INCONCLUSIVE"),
        ("a record of another commit is a FAIL", other_commit.verdict == "FAIL" and "commit bbbbbbbbbbbb" in other_commit.detail[0]),
        ("a red week on main opens the weekly issue under its own title",
         weekly_label(MAIN) == "weekly" and decide_issue(True, None) == "create"
         and issue_title(WEEKLY, weekly_label(MAIN)) == WEEKLY_ISSUE_TITLE),
        ("a scratch week touches no issue", weekly_label("refs/heads/scratch/ms100-weekly") == ""),
        ("the weekly summary is headed as the weekly's", body.startswith("## Weekly memory scale RED on aaaaaaaaaaaa")),
        ("the nightly keeps its own issue title", issue_title(NIGHTLY, "nightly") == ISSUE_TITLE),
    ]


def self_test_verdicts() -> list[tuple[str, bool]]:
    passed, failed_at = ["started", "passed in 9 s"], ["started", "failed at: cargo test (exit 101)"]
    unreached = ["started", "inconclusive at: cargo test -p mineworld-cli --test client_far_field (exit 101): "
                 "the_plain_shot_set: INCONCLUSIVE: the shots did not finish in 3600s; reached: "
                 "[farfield] warm-up: 29 pipeline compilations at 2954 s"]
    probe_fail = ["verdict FAIL", "probe drive: FAIL (exit 0, 40 s)", "1 DRIVE CHECKS FAILED"]
    probe_none = ["verdict INCONCLUSIVE", "probe drive: INCONCLUSIVE (exit 0, 3 s)", "no summary line"]
    cases = [
        ("a layer that passed in a successful job is PASS", judge_job("success", {"l": passed}, {}, [], [])[0] == "PASS"),
        ("a layer that failed at a command is FAIL, naming it",
         judge_job("failure", {"l": failed_at}, {}, [], []) == ("FAIL", ["layer l failed at: cargo test (exit 101)"])),
        ("a layer that never started is INCONCLUSIVE (MN-8)", judge_job("failure", {"l": None}, {}, [], [])[0] == "INCONCLUSIVE"),
        ("#777: a layer whose only failure was a test killed at its limit is INCONCLUSIVE and names it",
         judge_job("failure", {"l": unreached}, {}, [], [])
         == ("INCONCLUSIVE", [f"layer l {unreached[1]}"])),
        ("#777: an INCONCLUSIVE command beside a failed one is FAIL, and says both",
         judge_job("failure", {"l": [*failed_at, unreached[1]]}, {}, [], [])
         == ("FAIL", ["layer l failed at: cargo test (exit 101)", f"layer l {unreached[1]}"])),
        ("#777: an INCONCLUSIVE layer is never PASS, even in a successful job",
         judge_job("success", {"l": unreached}, {}, [], [])[0] == "INCONCLUSIVE"),
        ("a layer that started and never finished is INCONCLUSIVE",
         judge_job("cancelled", {"l": ["started"]}, {}, [], [])[0] == "INCONCLUSIVE"),
        ("a cancelled job is never PASS", judge_job("cancelled", {"l": passed}, {}, [], [])[0] == "INCONCLUSIVE"),
        ("a failed step is FAIL", judge_job("failure", {}, {"compare": "failure", "baseline": "success"}, [], [])[0] == "FAIL"),
        ("a skipped step is INCONCLUSIVE", judge_job("failure", {}, {"record": "skipped"}, [], [])[0] == "INCONCLUSIVE"),
        ("a failed probe is FAIL with its summary line (MN-4)",
         (lambda v: v[0] == "FAIL" and "1 DRIVE CHECKS FAILED" in v[1])(judge_job("failure", {"l": failed_at}, {}, [probe_fail], []))),
        ("a probe without its summary is INCONCLUSIVE, never PASS",
         judge_job("success", {"l": passed}, {}, [probe_none], [])[0] == "INCONCLUSIVE"),
        ("failed tests are named (MN-5)",
         "failed test nightly-1: client_2d::walks" in judge_job("failure", {"l": failed_at}, {}, [], ["nightly-1: client_2d::walks"])[1]),
        ("nothing named is INCONCLUSIVE", judge_job("success", {}, {}, [], [])[0] == "INCONCLUSIVE"),
        ("a successful layer in a failed job is INCONCLUSIVE", judge_job("failure", {"l": passed}, {}, [], [])[0] == "INCONCLUSIVE"),
    ]
    with tempfile.TemporaryDirectory(prefix="mineworld-nightly-selftest-") as scratch:
        artifacts = Path(scratch)
        (artifacts / "nightly-stability-mac").mkdir()
        (artifacts / "nightly-stability-mac" / "verdict-stability-mac.txt").write_text("verdict PASS\n", encoding="utf-8")
        (artifacts / "nightly-stability-linux").mkdir()
        (artifacts / "nightly-stability-linux" / "verdict-stability-linux.txt").write_text("verdict PASS\n", encoding="utf-8")
        needs = {"gate": {"result": "success"}, "stability-linux": {"result": "cancelled"},
                 "stability-mac": {"result": "success"}, "stability-windows": {"result": "failure"}}
        rows = {row.job: row for row in classify_jobs(needs, ["stability"], artifacts)}
        cases.append(("every known red is a job of JOBS", set(KNOWN_REDS) <= {job for job, _ in JOBS}))
        cases.append(("every known red test exists and names its issue", all(
            re.match(r"#\d+, ", why) and f"fn {test.partition('::')[2]}(" in (
                ROOT / "tools" / "cli" / "tests" / f"{test.partition('::')[0]}.rs").read_text(encoding="utf-8")
            for test, why in KNOWN_RED_TESTS.items())))
        cases += known_red_test_cases()
        saved = dict(KNOWN_REDS)
        KNOWN_REDS.clear()
        KNOWN_REDS["memory-scale-12-linux"] = "a self-test explanation"
        try:
            scale = {row.job: row for row in classify_jobs({"memory-scale-12-linux": {"result": "cancelled"}},
                                                            ["memory-scale"], artifacts)}
            known_row, plain_row = scale["memory-scale-12-linux"], scale["memory-scale-12-mac"]
            green = known_red(Row("memory-scale-12-linux", "memory-scale", "PASS", []))
            text = render_report(list(scale.values()), {}, "", [], [], [], [], True)
        finally:
            KNOWN_REDS.clear()
            KNOWN_REDS.update(saved)
        cases += [
            ("a known red that is not green names its explanation first",
             known_row.verdict == "INCONCLUSIVE" and known_row.detail[0].startswith("known red: ")),
            ("a known red still makes the night red", red([known_row], "success")),
            ("a known red that passes carries no note", green.detail == []),
            ("a job that is not a known red carries no note",
             not any(line.startswith("known red") for line in plain_row.detail)),
            ("the summary lists the known reds",
             "### Known reds" in text and "- **memory-scale-12-linux** (INCONCLUSIVE):" in text),
        ]
        cases += [
            ("a job outside tonight's groups is skipped, not red",
             rows["clients-linux"].verdict == "skipped" and not red([rows["clients-linux"], rows["stability-mac"]], "success")),
            ("a missing verdict artifact is INCONCLUSIVE (I-13c-3)", rows["stability-windows"].verdict == "INCONCLUSIVE"),
            ("a cancelled job's PASS verdict does not stand", rows["stability-linux"].verdict == "INCONCLUSIVE"),
            ("a verdict file is read", rows["stability-mac"].verdict == "PASS"),
            ("every expected job has a row", len(rows) == len(JOBS)),
            ("any INCONCLUSIVE row makes the night red", red(list(rows.values()), "success")),
            ("a failed gate makes the night red", red([], "failure")),
        ]
        for shard, text in (("repeat-windows-1", "run nightly-1 status 0 seconds 1.0 ran yes scratch clean\n"
                                                 "run nightly-2 status 101 seconds 1.0 ran yes scratch clean\n"
                                                 "failed nightly-2 a::flaky\n"),
                            ("repeat-windows-2", "run nightly-1 status 0 seconds 2.0 ran yes scratch clean\n"
                                                 "run nightly-2 status 0 seconds 2.0 ran yes scratch clean\n")):
            (artifacts / f"nightly-{shard}").mkdir()
            (artifacts / f"nightly-{shard}" / "repeat.txt").write_text(text, encoding="utf-8")
        section = flake_section(artifacts, {})
        cases += [
            ("a sharded OS's samples are joined by name: one flake, two samples",
             section == ["- **repeat-windows**: flake candidate `a::flaky`, failed in 1 of 2 samples (nightly-2)"]),
        ]
    cases += [
        ("red with no open issue creates one", decide_issue(True, None) == "create"),
        ("red with an open issue comments on it (one issue)", decide_issue(True, "12") == "comment"),
        ("green with an open issue closes it", decide_issue(False, "12") == "close"),
        ("green with no issue does nothing", decide_issue(False, None) == "none"),
    ]
    return cases


def main(arguments: list[str]) -> int:
    try:
        if arguments == ["--self-test"]:
            return self_test()
        if arguments[:1] == ["gate"] and len(arguments) == 3 and arguments[1] == "--github-output":
            return gate(arguments[2])
        if arguments[:1] == ["verdict"]:
            return verdict(arguments[1:])
        if arguments[:1] == ["night-verdict"] and len(arguments) == 3 and arguments[1] == "--artifacts":
            return night_verdict(Path(arguments[2]))
        if arguments[:1] == ["report"] and len(arguments) == 3 and arguments[1] == "--artifacts":
            return report(Path(arguments[2]))
        if arguments[:1] == ["report"] and arguments[1::2] == ["--artifacts", "--suite"] and arguments[4:] == ["weekly"]:
            return weekly_report(Path(arguments[2]))
    except Unmet as unmet:
        print(f"[nightly] FAIL {unmet}", file=sys.stderr)
        return 1
    print("usage: ci_nightly.py gate --github-output FILE | verdict … | report --artifacts DIR [--suite weekly]"
          " | --self-test",
          file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
