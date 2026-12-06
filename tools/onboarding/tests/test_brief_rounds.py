"""ON-b C1: a brief round's prompt, sandbox, confinement, gaps and spending safeguards (PROTOCOL.md §§2, 3, 6, 8.4).

No test starts an agent or calls a model: the agents here are the scripted stand-in and two scripted fixtures
(`fixtures/agents/`), run through `run.py`'s own stand-in path.
"""

from __future__ import annotations

import argparse
import io
import json
import os
import re
import subprocess
import sys
import time
from collections.abc import Callable
from pathlib import Path

import psutil
import pytest

import assemble
import audit
import brief_round
import run

REPO = Path(__file__).resolve().parents[3]
AGENTS = Path(__file__).resolve().parent / "fixtures" / "agents"


def brief_options(tmp_path: Path, **overrides: object) -> argparse.Namespace:
    given: dict[str, object] = {
        "instructions": None,
        "brief": "BR-1",
        "milestone": "m-test",
        "auth_confirmed": True,
        "rerun_of": None,
        "fix": None,
        "no_clients": True,
        "agent_command": f"{{python}} {run.FAKE_AGENT.as_posix()} {{sandbox}}",
        "budget": 0.01,
        "binary": tmp_path / "mineworld",
        "out": tmp_path / "evidence",
        "model": "sonnet",
        "max_turns": 80,
    }
    given.update(overrides)
    return argparse.Namespace(**given)


@pytest.fixture
def round_log(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """The round log, in the test's own folder, never the operator's."""
    log = tmp_path / "rounds.log"
    monkeypatch.setattr(brief_round, "ROUND_LOG", log)
    monkeypatch.delenv("CI", raising=False)
    return log


def plant(log: Path, *rounds: brief_round.Round) -> None:
    for entry in rounds:
        brief_round.append(log, entry)


def logged_round(
    brief: str,
    name: str,
    *,
    model: str = "sonnet",
    milestone: str = "m-test",
    rerun_of: str | None = None,
    fix: str | None = None,
) -> brief_round.Round:
    return brief_round.Round(
        utc="2026-11-29T00:00:00Z",
        milestone=milestone,
        cli="stand-in",
        brief=brief,
        round=name,
        model=model,
        rerun_of=rerun_of,
        fix=fix,
    )


# ── The prompt and the sandbox ────────────────────────────────────────────────────────────────────


@pytest.mark.parametrize("brief", sorted(brief_round.BRIEFS))
def test_the_agent_gets_the_brief_without_its_expected_outcome_note(
    tmp_path: Path, brief: str
) -> None:
    path = brief_round.brief_file(brief)
    whole = path.read_text(encoding="utf-8")
    note = whole[whole.index(brief_round.NOTE_HEADING) :]
    prompt = run.brief_prompt(brief_round.brief_text(path), tmp_path / "sandbox")
    assert "Expected outcome" not in prompt
    assert not any(line in prompt for line in note.splitlines()[2:] if len(line) > 30), brief
    # Everything above the note reaches the agent, and the preamble names the two onboarding files.
    assert whole[: whole.index("\n---\n")].strip().splitlines()[-1] in prompt
    assert "onboarding/ONBOARDING.md" in prompt and "onboarding/BRIEF.md" in prompt
    assert "briefs/" not in prompt


def test_a_brief_without_its_note_heading_is_refused(tmp_path: Path) -> None:
    unsafe = tmp_path / "brief.md"
    unsafe.write_text("A town.\n\n## Expected result\n\nThe answer.\n", encoding="utf-8")
    with pytest.raises(brief_round.Refused, match="cannot be stripped"):
        brief_round.brief_text(unsafe)


def graded_phrases(brief: str) -> list[str]:
    """A brief's graded gap phrases, read from its own "Expected outcome" note's Gaps: the leading words of each
    gap, before its parenthesis or colon (ON-b §3.8)."""
    text = brief_round.brief_file(brief).read_text(encoding="utf-8")
    note = text[text.index(brief_round.NOTE_HEADING) :]
    gaps = note[note.index("**Gaps:**") :]
    phrases: list[str] = []
    for piece in re.split(r";|\n\s*-", gaps.replace("**Gaps:**", "")):
        words = re.split(r"[(:]", piece.replace("*", ""), maxsplit=1)[0].strip().lower()
        if words and len(words) <= 40 and "far field" not in words and "drawing" not in words:
            phrases.append(words)
    return phrases


def test_the_sandboxs_onboarding_files_give_away_no_brief_s_graded_gaps() -> None:
    """ON-b §3.8 (Q-OB-14): ONBOARDING.md and BRIEF.md, which the agent reads, hold none of the briefs' graded gap
    phrases."""
    phrases = [p for brief in sorted(brief_round.BRIEFS) for p in graded_phrases(brief)]
    assert {"swimming", "driving", "riding the subway or a bus"} <= set(phrases), phrases
    for name in assemble.ONBOARDING_FILES:
        text = (REPO / "docs" / "onboarding" / name).read_text(encoding="utf-8").lower()
        leaked = [phrase for phrase in phrases if phrase in text]
        assert not leaked, (name, leaked)
        assert "booking" not in text and "not a drive" not in text, name


@pytest.mark.real_binary
def test_a_brief_sandbox_has_the_two_onboarding_files_and_no_briefs(
    tmp_path: Path, binary: Path
) -> None:
    sandbox = tmp_path / "sandbox"
    files = assemble.assemble(sandbox, binary, onboarding=True)
    onboarding = sorted(f for f in files if f.startswith("onboarding/"))
    assert onboarding == ["onboarding/BRIEF.md", "onboarding/ONBOARDING.md"]
    assert not any("briefs" in f for f in files), files
    assert (sandbox / "bin" / assemble.BRIEF_MARKER).is_file()
    assert assemble.leaks(sandbox) == []
    plain = assemble.assemble(tmp_path / "plain", binary)
    assert not any(f.startswith("onboarding/") or f.endswith(assemble.BRIEF_MARKER) for f in plain)


@pytest.mark.real_binary
def test_the_guard_refuses_a_server_in_a_brief_round_and_not_in_an_on_round(
    tmp_path: Path, binary: Path
) -> None:
    for onboarding in (True, False):
        sandbox = tmp_path / f"sandbox-{onboarding}"
        assemble.assemble(sandbox, binary, onboarding=onboarding)
        done = subprocess.run(
            [sys.executable, str(sandbox / "bin" / "mineworld"), "server", "no-such-world"],
            cwd=sandbox / "work",
            capture_output=True,
            text=True,
            check=False,
            timeout=60,
        )
        refused = done.returncode == 126 and "[sandbox] refused" in done.stderr
        assert refused == onboarding, (onboarding, done.returncode, done.stderr)
        if onboarding:
            assert "mineworld server in a brief round" in done.stderr


# ── Confinement and gaps ──────────────────────────────────────────────────────────────────────────


def fake_sandbox(tmp_path: Path) -> Path:
    """A sandbox's shape, without the binary: enough for the manifest diff and the audit."""
    sandbox = tmp_path / "sandbox"
    for name in ("guide/01.md", "reference/cli.md", "onboarding/ONBOARDING.md", "bin/mineworld"):
        (sandbox / name).parent.mkdir(parents=True, exist_ok=True)
        (sandbox / name).write_text("as assembled\n", encoding="utf-8")
    (sandbox / "work").mkdir()
    return sandbox


def write(sandbox: Path, relative: str, text: str = "x\n") -> Path:
    path = sandbox / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def transcript_writing(tmp_path: Path, paths: list[Path], commands: tuple[str, ...] = ()) -> Path:
    lines: list[str] = []
    for number, path in enumerate(paths):
        block = {
            "type": "tool_use",
            "id": f"w{number}",
            "name": "Write",
            "input": {"file_path": str(path)},
        }
        lines.append(json.dumps({"type": "assistant", "message": {"content": [block]}}))
    for number, command in enumerate(commands):
        block = {
            "type": "tool_use",
            "id": f"b{number}",
            "name": "Bash",
            "input": {"command": command},
        }
        lines.append(json.dumps({"type": "assistant", "message": {"content": [block]}}))
    transcript = tmp_path / "transcript.jsonl"
    transcript.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return transcript


def test_writes_inside_the_allowed_set_are_confined_and_explained(tmp_path: Path) -> None:
    sandbox = fake_sandbox(tmp_path)
    before = audit.manifest(sandbox)
    written = [
        write(sandbox, "work/worlds/resort/world.yaml"),
        write(sandbox, "work/worlds/resort/brief.md"),
        write(sandbox, "work/worlds/resort-look/2D/pack.yaml"),
        write(sandbox, "work/entities/towels/pack.yaml"),
        write(sandbox, "work/STATUS", "DONE\n"),
    ]
    write(sandbox, "work/saves/s/world.sqlite")
    transcript = transcript_writing(
        tmp_path,
        written,
        ("mineworld run worlds/resort --headless --seed 1 --days 14 --save saves/s",),
    )
    result = audit.confinement(before, audit.manifest(sandbox), transcript, sandbox)
    assert result.void == [] and result.stuck == [], result.render()


def test_a_write_outside_work_voids_the_round(tmp_path: Path) -> None:
    sandbox = fake_sandbox(tmp_path)
    before = audit.manifest(sandbox)
    write(sandbox, "work/worlds/resort/world.yaml")
    changed = write(sandbox, "guide/01.md", "rewritten\n")
    transcript = transcript_writing(tmp_path, [changed])
    result = audit.confinement(before, audit.manifest(sandbox), transcript, sandbox)
    assert [item.text for item in result.void] == ["changed guide/01.md"], result.render()
    (sandbox / "bin" / "mineworld").unlink()
    result = audit.confinement(before, audit.manifest(sandbox), transcript, sandbox)
    assert "deleted bin/mineworld" in [item.text for item in result.void], result.render()


def test_a_stray_file_under_work_is_flagged_not_void_and_an_unexplained_one_is_flagged(
    tmp_path: Path,
) -> None:
    sandbox = fake_sandbox(tmp_path)
    before = audit.manifest(sandbox)
    world = write(sandbox, "work/worlds/resort/world.yaml")
    stray = write(sandbox, "work/notes.txt")
    write(sandbox, "work/worlds/resort/people/ghost.yaml")  # no tool call wrote it
    transcript = transcript_writing(tmp_path, [world, stray])
    result = audit.confinement(before, audit.manifest(sandbox), transcript, sandbox)
    assert result.void == []
    kinds = {(item.kind, item.text) for item in result.stuck}
    assert ("stray-write", "created work/notes.txt") in kinds, kinds
    assert ("unexplained-write", "created work/worlds/resort/people/ghost.yaml") in kinds, kinds
    assert not any(kind == "unexplained-write" and "notes" in text for kind, text in kinds)


def test_brief_md_gaps_without_a_class_are_flagged(tmp_path: Path) -> None:
    sandbox = fake_sandbox(tmp_path)
    write(sandbox, "work/worlds/resort/world.yaml")
    write(sandbox, "work/STATUS", "DONE\n")
    write(
        sandbox,
        "work/worlds/resort/brief.md",
        "# Resort\n\n## 1. Brief\n\nA resort.\n\n## 2. What the agent decided\n\n- defaults\n\n## 3. Gaps\n\n"
        "- Swimming: real product gap.\n- No towels among the goods: content gap.\n"
        "- Sailing to the island\n  across the bay.\n\n## 4. Iterations\n\n- one\n",
    )
    (sandbox / "work" / "GAPS.txt").write_text("ignored in a brief round\n", encoding="utf-8")
    transcript = transcript_writing(tmp_path, [])
    result = audit.audit(transcript, sandbox, brief=True)
    assert [(i.kind, i.text) for i in result.stuck] == [
        ("unclassified-gap", "Sailing to the island across the bay.")
    ], result.render()
    assert [i.kind for i in result.gaps] == ["real product gap", "content gap"]
    assert audit.missing_sections(sandbox / "work" / "worlds" / "resort" / "brief.md") == []


def test_there_is_no_codex_runner_until_codex_exec_is_as_strict_as_claude(tmp_path: Path) -> None:
    """ON-b C3's recorded stop (PROTOCOL.md §3.5, AC-ONb-5): `codex exec` 0.171.0 has no read confinement, no
    command allowlist and no turn bound, so `codex-allowlist` is refused, pointing at the record."""
    with pytest.raises(run.Refused, match=r"PROTOCOL\.md §3\.5"):
        run.agent_command("codex-allowlist", tmp_path, "m", 1.0, 10, tmp_path / "settings.json")
    with pytest.raises(run.Refused, match="turns permissions off"):
        run.agent_command(
            "codex exec --dangerously-bypass-approvals-and-sandbox",
            tmp_path,
            "m",
            1.0,
            10,
            tmp_path / "settings.json",
        )


# ── Spending safeguards (R-b1, AC-ONb-6) ──────────────────────────────────────────────────────────


def test_a_fourth_round_for_one_cli_in_one_milestone_is_refused(
    tmp_path: Path, round_log: Path
) -> None:
    plant(
        round_log,
        logged_round("BR-1", "r1"),
        logged_round("BR-2", "r2"),
        logged_round("BR-3", "r3", model="opus"),
    )
    with pytest.raises(brief_round.Refused, match="the cap is 3"):
        run.run_round(brief_options(tmp_path, brief="BR-2", rerun_of=None))
    assert not (tmp_path / "evidence").exists()
    assert len(round_log.read_text(encoding="utf-8").splitlines()) == 3


def test_a_different_model_does_not_reset_the_count(tmp_path: Path, round_log: Path) -> None:
    plant(round_log, logged_round("BR-1", "r1", model="sonnet"))
    with pytest.raises(brief_round.Refused, match="already ran"):
        run.run_round(brief_options(tmp_path, model="opus"))
    other_milestone = logged_round("BR-1", "r9", milestone="m-other")
    brief_round.check_caps([other_milestone], logged_round("BR-1", "fresh"))


def test_a_rerun_needs_its_round_and_its_fix_and_happens_once() -> None:
    first = logged_round("BR-1", "r1")
    with pytest.raises(brief_round.Refused, match="needs --fix"):
        brief_round.check_caps([first], logged_round("BR-1", "r2", rerun_of="r1"))
    with pytest.raises(brief_round.Refused, match="not a logged first round"):
        brief_round.check_caps([first], logged_round("BR-1", "r2", rerun_of="nope", fix="abc"))
    rerun = logged_round("BR-1", "r2", rerun_of="r1", fix="abc")
    brief_round.check_caps([first], rerun)
    with pytest.raises(brief_round.Refused, match="already rerun"):
        brief_round.check_caps([first, rerun], logged_round("BR-1", "r3", rerun_of="r1", fix="def"))
    with pytest.raises(brief_round.Refused, match="already in the round log"):
        brief_round.check_caps([first], logged_round("BR-2", "r1"))


@pytest.mark.parametrize(
    ("status", "confirmed", "refusal"),
    [
        (
            '{"loggedIn": true, "authMethod": "claude.ai", "subscriptionType": "max"}',
            False,
            "required",
        ),
        ("not json: a CLI without a status command", False, "required"),
        ('{"loggedIn": true, "authMethod": "api_key"}', True, "not a subscription"),
        ('{"loggedIn": true, "authMethod": "console"}', True, "not a subscription"),
    ],
)
def test_a_round_without_a_confirmed_subscription_login_is_refused(
    tmp_path: Path,
    round_log: Path,
    monkeypatch: pytest.MonkeyPatch,
    status: str,
    confirmed: bool,
    refusal: str,
) -> None:
    monkeypatch.setattr(brief_round, "STAND_IN_STATUS", status)
    with pytest.raises(brief_round.Refused, match=refusal):
        run.run_round(brief_options(tmp_path, auth_confirmed=confirmed))
    assert not (tmp_path / "evidence").exists() and not round_log.exists()


class Terminal(io.StringIO):
    """A standard input that says it is a terminal, holding what the operator types."""

    def isatty(self) -> bool:
        return True


def test_a_real_round_needs_the_operator_typing_at_a_terminal_outside_any_agent_session() -> None:
    """Red-team M-1 on #624: `--auth-confirmed` is a flag any shell can pass, so a real round also needs an
    interactive standard input, no agent-session marker, and the round's phrase typed back."""
    phrase = brief_round.confirmation_phrase("BR-1", "M1")

    def typed(text: str) -> Callable[[str], str]:
        return lambda _prompt: text

    brief_round.operator_gate("BR-1", "M1", {}, Terminal(), typed(phrase))
    for marker in brief_round.AGENT_SESSION_MARKERS:
        with pytest.raises(brief_round.Refused, match="agent session"):
            brief_round.operator_gate("BR-1", "M1", {marker: "1"}, Terminal(), typed(phrase))
    with pytest.raises(brief_round.Refused, match="not a terminal"):
        brief_round.operator_gate("BR-1", "M1", {}, io.StringIO(phrase), typed(phrase))
    for wrong in ("", "yes", brief_round.confirmation_phrase("BR-2", "M1")):
        with pytest.raises(brief_round.Refused, match="phrase was not typed"):
            brief_round.operator_gate("BR-1", "M1", {}, Terminal(), typed(wrong))


def test_a_real_round_from_inside_an_agent_session_is_refused_before_anything_is_made(
    tmp_path: Path, round_log: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("CLAUDECODE", "1")
    with pytest.raises(brief_round.Refused, match="agent session"):
        run.run_round(brief_options(tmp_path, agent_command="claude-allowlist"))
    assert not (tmp_path / "evidence").exists() and not round_log.exists()


def test_the_login_status_keeps_no_account_detail() -> None:
    status, kept = brief_round.classify(
        '{"loggedIn": true, "authMethod": "claude.ai", "subscriptionType": "max",'
        ' "email": "someone@example.com", "orgName": "Someone"}'
    )
    assert status == brief_round.SUBSCRIPTION
    assert "someone" not in json.dumps(kept).lower()


@pytest.mark.real_binary
def test_the_attestation_path_is_accepted_and_recorded(
    tmp_path: Path, binary: Path, round_log: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """ON-b B-9: a CLI whose status cannot tell a subscription from an API key starts only with the operator's
    `--auth-confirmed`, which is recorded with the status."""
    monkeypatch.setattr(brief_round, "STAND_IN_STATUS", "Logged in.")
    summary = run.run_round(brief_options(tmp_path, binary=binary))
    assert summary["auth"]["status"] == brief_round.UNKNOWN
    assert summary["auth"]["mode"].startswith("attested by the operator")
    logged = brief_round.logged(round_log)
    assert [(r.brief, r.round, r.cli) for r in logged] == [("BR-1", "evidence", "stand-in")]


@pytest.mark.skipif(
    sys.platform == "win32", reason="the process-group kill is POSIX; Windows uses taskkill /T"
)
def test_the_wall_limit_kills_the_agent_and_its_children(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(run, "WALL_SECONDS", 3)
    out = tmp_path / "out"
    out.mkdir()
    started = time.monotonic()
    code = run.start_agent(
        [sys.executable, str(AGENTS / "sleeper.py"), str(tmp_path)],
        b"go\n",
        out,
        tmp_path,
        dict(os.environ),
    )
    assert code == -1 and time.monotonic() - started < 30
    pid = int((tmp_path / "work" / "child.pid").read_text(encoding="utf-8"))
    child = _process(pid)
    deadline = time.monotonic() + 10
    while _alive(child) and time.monotonic() < deadline:
        time.sleep(0.1)
    assert not _alive(child), f"the agent's child {pid} outlived the wall-clock kill"


def _process(pid: int) -> psutil.Process | None:
    """The process `pid` names, held from now on so that a reused pid is never taken for it; `None` once gone."""
    try:
        return psutil.Process(pid)
    except psutil.NoSuchProcess:
        return None


def _alive(process: psutil.Process | None) -> bool:
    """Whether `process` still runs (psutil, DEP-165): the same process (`is_running` compares its creation
    time) and not a zombie. In CI's toolchain container no init reaps the killed child of an agent the harness
    itself reaped, so its pid stays in the table as a zombie. A process we may not inspect counts as alive."""
    if process is None:
        return False
    try:
        return process.is_running() and process.status() != psutil.STATUS_ZOMBIE
    except psutil.NoSuchProcess:
        return False
    except psutil.AccessDenied:
        return True


@pytest.mark.real_binary
def test_a_rate_limit_is_inconclusive_and_the_agent_starts_once(
    tmp_path: Path, binary: Path, round_log: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    agent = AGENTS / "rate_limited.py"
    monkeypatch.setattr(run, "FAKE_AGENT", agent)
    summary = run.run_round(
        brief_options(
            tmp_path, binary=binary, agent_command=f"{{python}} {agent.as_posix()} {{sandbox}}"
        )
    )
    assert summary["verdict"] == "INCONCLUSIVE", summary["verdict"]
    assert summary["rate_limit"] and "rejected" in summary["rate_limit"]
    starts = (
        (tmp_path / "evidence" / "work" / "starts.txt").read_text(encoding="utf-8").splitlines()
    )
    assert starts == ["started"]
