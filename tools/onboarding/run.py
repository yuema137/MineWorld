"""Run one onboarding round: assemble a sandbox, start a fresh agent in it, then score and audit what it made.

    python3 tools/onboarding/run.py --instructions ON-1 --agent-command claude-allowlist --budget 5 \
        --binary target/debug/mineworld --out EVIDENCE_DIR [--model sonnet] [--max-turns 80]

`tools/onboarding/PROTOCOL.md` §§3, 7 and 8 are the authority. It never runs under CI (INV-S25-6), refuses to start
without a budget and an agent command, runs only the allowlisted agent or the scripted stand-in, and never reads,
prints or copies a key: the agent's environment holds only the variables `AGENT_ENVIRONMENT` names, so no key or token
reaches it and it can only use the operator's own login. Standard library only itself, but a brief round's A5a check
starts `seat.py`, which needs the workspace member's environment (`mcp`, `mineworld-agent`): run it with
`uv run python tools/onboarding/run.py …`, never the system `python3`.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

import assemble
import audit
import brief_round
import checks
import record
import score

HERE = Path(__file__).resolve().parent
INSTRUCTIONS = HERE / "instructions"
# The per-run ceiling the operator ruled (QS25-3): at most USD 5 and 80 turns.
MAX_BUDGET_USD = 5.0
MAX_TURNS = 80
# Wall-clock ceiling for one agent run.
WALL_SECONDS = 3600
# The tools the agent may use: no web, no subagents (PROTOCOL.md §3).
TOOLS = "Bash,Read,Write,Edit,Glob,Grep"
# The scripted stand-in, the only agent command other than `claude-allowlist` (PROTOCOL.md §8.3).
FAKE_AGENT = HERE / "fake_agent.py"
# Words no agent command may hold: each would turn the allowlist off (operator ruling 2026-10-17, PROTOCOL.md §3.2).
BYPASS_WORDS = ("dangerously", "skip-permissions", "bypasspermissions", "bypass-permissions")
# The only variables the agent inherits (PROTOCOL.md §3.2): what a shell, a login and a temporary folder need, on
# macOS, Linux and Windows. Anything else, a key, a token or a cloud credential, never reaches it.
AGENT_ENVIRONMENT = frozenset(
    {
        "HOME",
        "USER",
        "LOGNAME",
        "SHELL",
        "TERM",
        "LANG",
        "LC_ALL",
        "LC_CTYPE",
        "TZ",
        "TMPDIR",
        "TMP",
        "TEMP",
        "SYSTEMROOT",
        "SYSTEMDRIVE",
        "WINDIR",
        "COMSPEC",
        "PATHEXT",
        "USERPROFILE",
        "HOMEDRIVE",
        "HOMEPATH",
        "APPDATA",
        "LOCALAPPDATA",
    }
)


class Refused(Exception):
    """The round cannot start as asked."""


# Windows' flag for a new process group (0 elsewhere): the agent's tree is then killed with `taskkill /T`.
NEW_GROUP: int = getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0)


def rule_path(path: Path) -> str:
    """`path` as a permission rule spells it: POSIX form, so Windows' `C:\\Users\\a` is `/c/Users/a` (the
    agent CLI normalises Windows paths that way before it matches a rule; PROTOCOL.md §3.2)."""
    posix = path.as_posix()
    if path.drive:
        posix = "/" + path.drive[0].lower() + posix[len(path.drive) :]
    return posix


def spellings(sandbox: Path) -> list[str]:
    """The sandbox's path as the agent may write it: as made, and with links resolved (macOS's /var is
    /private/var). A permission rule names each, so neither spelling escapes the allowlist."""
    return sorted({rule_path(sandbox), rule_path(sandbox.resolve())})


def allow_rules(sandbox: Path) -> list[str]:
    """The `allow` rules of the allowlist: `mineworld` in the shell, reads in the sandbox, writes in `work/`."""
    allow = ["Bash(mineworld)", "Bash(mineworld *)"]
    for root in spellings(sandbox):
        allow += [f"Read(/{root}/**)", f"Write(/{root}/work/**)", f"Edit(/{root}/work/**)"]
    return allow


def permissions(sandbox: Path) -> dict[str, object]:
    """The allowlist (PROTOCOL.md §3.2): in `dontAsk` mode every tool call no `allow` rule matches is denied
    before it runs, without a prompt. The shell may run only `mineworld` (the guard of §3.3); files may be read
    only in the sandbox and written only in its `work/`. A `//` prefix is an absolute path in a rule."""
    return {
        "permissions": {
            "defaultMode": "dontAsk",
            "allow": allow_rules(sandbox),
            "deny": ["WebFetch", "WebSearch", "Agent", "Task", "NotebookEdit"],
        }
    }


def claude_allowlist(model: str, budget: float, turns: int, settings: Path) -> list[str]:
    """The agent command (PROTOCOL.md §3.2): Claude Code in print mode, every customisation off, no MCP server,
    no saved session, the allowlist of `settings` in `dontAsk` mode, a turn limit and a dollar ceiling. Verified
    2026-10-17 against Claude Code 2.1.302 by the planted escape test (§3.4)."""
    executable = shutil.which("claude")
    if executable is None:
        raise Refused("claude is not on PATH")
    return [
        executable,
        "-p",
        "--model",
        model,
        "--safe-mode",
        "--strict-mcp-config",
        "--setting-sources",
        "",
        "--settings",
        str(settings),
        "--permission-mode",
        "dontAsk",
        "--tools",
        TOOLS,
        "--disallowedTools",
        "WebFetch,WebSearch,Agent,Task",
        "--no-session-persistence",
        "--output-format",
        "stream-json",
        "--verbose",
        "--max-turns",
        str(turns),
        "--max-budget-usd",
        f"{budget:g}",
    ]


def agent_environment(sandbox: Path) -> dict[str, str]:
    """The agent's environment: only the operator's variables that `AGENT_ENVIRONMENT` names (an allowlist, so no
    API key, auth token or cloud credential, and nothing of a surrounding agent session), with `mineworld` first on
    a minimal PATH."""
    keep = {name: value for name, value in os.environ.items() if name.upper() in AGENT_ENVIRONMENT}
    system: list[str] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"] if os.name != "nt" else []
    keep["PATH"] = os.pathsep.join([str(sandbox / "bin"), *system])
    return keep


def load_average() -> tuple[float, float, float]:
    """The host's 1, 5 and 15 minute load averages for the ledger; Windows has none, so zeros."""
    if sys.platform == "win32":
        return (0.0, 0.0, 0.0)
    return os.getloadavg()


def agent_command(
    spec: str, sandbox: Path, model: str, budget: float, turns: int, settings: Path
) -> list[str]:
    """The command a round starts: the allowlisted Claude Code, or the scripted stand-in. Anything else is refused,
    so no agent can run with its permissions turned off (operator ruling 2026-10-17, PROTOCOL.md §§3.2, 8.3)."""
    if spec == "claude-allowlist":
        settings.write_text(json.dumps(permissions(sandbox), indent=2) + "\n", encoding="utf-8")
        return claude_allowlist(model, budget, turns, settings)
    if spec == "codex-allowlist":
        raise Refused(
            "codex-allowlist does not exist: codex exec 0.171.0 cannot confine reads to the sandbox, limit its "
            "shell to mineworld, or bound its turns (PROTOCOL.md §3.5, ON-b C3's recorded stop); a Codex round "
            "runs in the operator-typed fallback and is reported, never gating"
        )
    words = [
        word.format(sandbox=sandbox, budget=f"{budget:g}", max_turns=turns, python=sys.executable)
        for word in shlex.split(spec)
    ]
    refuse_bypass(" ".join(words))
    stand_in = (
        len(words) == 3
        and Path(words[0]).name.lower().startswith("python")
        and Path(words[1]).resolve() == FAKE_AGENT
        and Path(words[2]) == sandbox
    )
    if not stand_in:
        raise Refused(
            f"the agent command {spec!r} is neither claude-allowlist nor the scripted stand-in "
            "'{python} tools/onboarding/fake_agent.py {sandbox}'"
        )
    return words


def refuse_bypass(spec: str) -> None:
    """Refuses an agent command that names a way to turn permissions off, before anything is assembled."""
    if any(bypass in spec.lower() for bypass in BYPASS_WORDS):
        raise Refused(f"the agent command {spec!r} turns permissions off; a round never runs one")


def prompt(instructions: str, sandbox: Path) -> str:
    preamble = (
        (INSTRUCTIONS / "preamble.txt").read_text(encoding="utf-8").strip().format(sandbox=sandbox)
    )
    instruction = (INSTRUCTIONS / f"{instructions}.txt").read_text(encoding="utf-8").strip()
    return f"{preamble}\n\n{instruction}\n"


def brief_prompt(text: str, sandbox: Path) -> str:
    """A brief round's prompt (PROTOCOL.md §3.1): the brief preamble, then the brief without its note."""
    preamble = (
        (INSTRUCTIONS / "preamble-brief.txt")
        .read_text(encoding="utf-8")
        .strip()
        .format(sandbox=sandbox)
    )
    return f"{preamble}\n\n{text.strip()}\n"


def worlds_in(work: Path) -> list[Path]:
    """Every World Pack under `work/`, in the guide's layout (`work/<id>`) or ONBOARDING.md's (`work/worlds/<id>`)."""
    return audit.find_worlds(work)


def kill_tree(process: subprocess.Popen[bytes]) -> None:
    """Kills the agent and every process it started (PROTOCOL.md §8.1, ON-b B-6): its process group on POSIX, where
    it was started in a session of its own, and its tree on Windows."""
    if sys.platform == "win32":
        subprocess.run(
            ["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True, check=False
        )
    else:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            pass
    process.kill()


def start_agent(
    command: list[str], prompt_text: bytes, out: Path, cwd: Path, env: dict[str, str]
) -> int:
    """Runs the agent with its prompt on standard input, transcript to `transcript.jsonl`; at `WALL_SECONDS` the
    whole tree is killed and the exit is -1. Whatever the agent left running when it exited is killed too."""
    with (
        (out / "transcript.jsonl").open("wb") as stdout,
        (out / "agent.stderr.txt").open("wb") as stderr,
    ):
        process = subprocess.Popen(
            command,
            stdin=subprocess.PIPE,
            stdout=stdout,
            stderr=stderr,
            cwd=cwd,
            env=env,
            start_new_session=sys.platform != "win32",
            creationflags=NEW_GROUP,
        )
        try:
            process.communicate(input=prompt_text, timeout=WALL_SECONDS)
            code = process.returncode
        except subprocess.TimeoutExpired:
            kill_tree(process)
            process.wait()
            return -1
        # The group outlives its leader on POSIX; on Windows a dead parent's tree cannot be found again, and its
        # pid may already be reused, so nothing is killed there after a normal exit.
        if sys.platform != "win32":
            kill_tree(process)
        return code


def resolved_model(transcript: Path) -> str | None:
    """The model id the agent CLI resolved, from its `system` `init` event (Q-OB-12)."""
    for line in transcript.read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            event = audit.fields(json.loads(line))
        except json.JSONDecodeError:
            continue
        if event.get("type") == "system" and event.get("subtype") == "init" and event.get("model"):
            return str(event["model"])
    return None


def result_event(transcript: Path) -> dict[str, object]:
    """The agent CLI's last `result` event: turns, cost, and how the run ended."""
    last: dict[str, object] = {}
    for line in transcript.read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            event = audit.fields(json.loads(line))
        except json.JSONDecodeError:
            continue
        if event.get("type") == "result":
            last = event
    return last


def run_round(options: argparse.Namespace) -> dict[str, Any]:
    if os.environ.get("CI"):
        raise Refused("CI is set: the onboarding harness never runs in CI (INV-S25-6)")
    if options.budget is None or options.budget <= 0:
        raise Refused("--budget is required: a positive dollar ceiling for the run")
    if options.budget > MAX_BUDGET_USD:
        raise Refused(
            f"--budget {options.budget:g} is above the ruled ceiling of USD {MAX_BUDGET_USD:g} (QS25-3)"
        )
    if not options.agent_command:
        raise Refused("--agent-command is required")
    refuse_bypass(options.agent_command)
    if not 0 < options.max_turns <= MAX_TURNS:
        raise Refused(f"--max-turns must be 1 … {MAX_TURNS} (QS25-3)")
    out: Path = options.out
    if out.exists():
        raise Refused(f"{out} exists; each round writes fresh evidence")
    if getattr(options, "brief", None) is not None:
        return run_brief_round(options)
    rubric = score.load_rubric(options.instructions)
    sandbox = Path(tempfile.mkdtemp(prefix="mw-onboard-")).resolve() / "sandbox"
    assemble.assemble(sandbox, options.binary.resolve())
    if assemble.leaks(sandbox):
        raise Refused("the sandbox names the repository's path")
    out.mkdir(parents=True)
    # The settings file lies in the evidence directory, outside the sandbox, so the agent cannot change it.
    command = agent_command(
        options.agent_command,
        sandbox,
        options.model,
        options.budget,
        options.max_turns,
        out / "settings.json",
    )
    (out / "prompt.txt").write_text(prompt(options.instructions, sandbox), encoding="utf-8")
    load_before = load_average()
    started = time.monotonic()
    transcript = out / "transcript.jsonl"
    code = start_agent(
        command,
        (out / "prompt.txt").read_bytes(),
        out,
        sandbox / "work",
        agent_environment(sandbox),
    )
    wall = time.monotonic() - started
    load_after = load_average()
    shutil.copytree(sandbox / "work", out / "work")
    binary = score.Binary(
        (sandbox / "bin" / "real" / options.binary.name).resolve(), [sandbox / "entities"]
    )
    scores = [score.score(world, rubric, binary) for world in worlds_in(sandbox / "work")]
    findings = audit.audit(transcript, sandbox)
    end = result_event(transcript)
    summary: dict[str, Any] = {
        "instructions": options.instructions,
        "agent": options.agent_command,
        "model": options.model,
        "command": [word for word in command if word != str(sandbox)],
        "sandbox": str(sandbox),
        "exit": code,
        "wall_s": round(wall, 1),
        "load_before": [round(x, 2) for x in load_before],
        "load_after": [round(x, 2) for x in load_after],
        "turns": end.get("num_turns"),
        "cost_usd": end.get("total_cost_usd"),
        "terminal": end.get("subtype"),
        # Tool calls the allowlist denied before they ran (PROTOCOL.md §3.2), as the CLI records them.
        "denied": [
            audit.fields(d).get("tool_input") for d in audit.items(end.get("permission_denials"))
        ],
        "transcript_sha256": hashlib.sha256(transcript.read_bytes()).hexdigest(),
        "worlds": [{"world": s.world, "checks": [c.__dict__ for c in s.checks]} for s in scores],
        "void": [i.__dict__ for i in findings.void],
        "stuck": [i.__dict__ for i in findings.stuck],
        "blocked": [i.__dict__ for i in findings.blocked],
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    report = [s.render() for s in scores] or ["score: no world.yaml under work/"]
    report.append(findings.render())
    (out / "report.txt").write_text("\n".join(report) + "\n", encoding="utf-8")
    return summary


def agent_cli(spec: str) -> str:
    """The agent CLI a round is counted against (PROTOCOL.md §8.4)."""
    return "claude" if spec == "claude-allowlist" else "stand-in"


def cli_version(spec: str) -> str:
    """The agent CLI's version, for the ledger; the stand-in has none."""
    executable = shutil.which("claude")
    if spec != "claude-allowlist" or executable is None:
        return "stand-in (no CLI)"
    done = subprocess.run([executable, "--version"], capture_output=True, text=True, check=False)
    return done.stdout.strip()


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def utc(seconds: float) -> str:
    return datetime.datetime.fromtimestamp(seconds, datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")


def run_brief_round(options: argparse.Namespace) -> dict[str, Any]:
    """A brief round (PROTOCOL.md §8.4): every refusal before anything is made, the round logged before the agent
    starts, the manifest diff around it, then the post-round checks on a copy."""
    if not options.milestone:
        raise Refused(
            "--milestone is required for a brief round: the round caps are counted per milestone"
        )
    text = brief_round.brief_text(brief_round.brief_file(options.brief))
    cli = agent_cli(options.agent_command)
    out: Path = options.out
    wanted = brief_round.Round(
        utc=brief_round.now_utc(),
        milestone=options.milestone,
        cli=cli,
        brief=options.brief,
        round=out.name,
        model=options.model,
        rerun_of=options.rerun_of,
        fix=options.fix,
    )
    brief_round.check_caps(brief_round.logged(brief_round.ROUND_LOG), wanted)
    if cli == "claude":
        # A real agent: only for the operator at a terminal (PROTOCOL.md §8.4), before anything is made.
        brief_round.operator_gate(options.brief, options.milestone, os.environ, sys.stdin, input)
    sandbox = Path(tempfile.mkdtemp(prefix="mw-onboard-")).resolve() / "sandbox"
    environment = agent_environment(sandbox)
    if cli == "claude":
        executable = shutil.which("claude")
        if executable is None:
            raise Refused("claude is not on PATH")
        status = brief_round.read_status(executable, environment)
    else:
        status = brief_round.STAND_IN_STATUS
    auth = brief_round.check_auth(status, options.auth_confirmed)
    rubric_path = score.RUBRICS / f"{options.brief}.toml"
    assemble.assemble(sandbox, options.binary.resolve(), onboarding=True)
    if assemble.leaks(sandbox):
        raise Refused("the sandbox names the repository's path")
    out.mkdir(parents=True)
    command = agent_command(
        options.agent_command,
        sandbox,
        options.model,
        options.budget,
        options.max_turns,
        out / "settings.json",
    )
    (out / "prompt.txt").write_text(brief_prompt(text, sandbox), encoding="utf-8")
    before = audit.manifest(sandbox)
    brief_round.append(brief_round.ROUND_LOG, wanted)
    load_before = load_average()
    started_at, started = time.time(), time.monotonic()
    code = start_agent(
        command, (out / "prompt.txt").read_bytes(), out, sandbox / "work", environment
    )
    agent_s = time.monotonic() - started
    load_after = load_average()
    transcript = out / "transcript.jsonl"
    after = audit.manifest(sandbox)
    shutil.copytree(sandbox / "work", out / "work")
    findings = audit.audit(transcript, sandbox, brief=True)
    confined = audit.confinement(before, after, transcript, sandbox)
    findings.void += confined.void
    findings.stuck += confined.stuck
    limited = brief_round.rate_limited(transcript)
    end = result_event(transcript)
    rows = checks.run_checks(
        sandbox / "work",
        out / "checked",
        options.binary.resolve(),
        score.load_rubric(options.brief),
        check_environment(),
        clients=not options.no_clients,
    )
    summary: dict[str, Any] = {
        "schema": 2,
        "kind": "brief",
        "brief": options.brief,
        "milestone": options.milestone,
        "round": out.name,
        "rerun_of": options.rerun_of,
        "fix": options.fix,
        "commit": commit(),
        "agent": options.agent_command,
        "agent_cli": cli,
        "cli_version": cli_version(options.agent_command),
        "model": options.model,
        "model_resolved": resolved_model(transcript),
        "auth": {"status": auth.status, "mode": auth.mode, "fields": auth.fields},
        "command": [word for word in command if word != str(sandbox)],
        "sandbox": str(sandbox),
        "exit": code,
        "rate_limit": limited,
        "verdict": "VOID" if findings.void else ("INCONCLUSIVE" if limited else "COMPLETE"),
        "wall_s": round(agent_s, 1),
        "times": {"agent_s": round(agent_s, 1), "started_at": utc(started_at), "checks": {}},
        "load_before": [round(x, 2) for x in load_before],
        "load_after": [round(x, 2) for x in load_after],
        "turns": end.get("num_turns"),
        "cost_usd": end.get("total_cost_usd"),
        "terminal": end.get("subtype"),
        "denied": [
            audit.fields(d).get("tool_input") for d in audit.items(end.get("permission_denials"))
        ],
        "transcript_sha256": sha256(transcript),
        "rubric_sha256": sha256(rubric_path),
        "seed": 1,
        "a": record.a_columns(rows, agent_s),
        "void": [i.__dict__ for i in findings.void],
        "stuck": [i.__dict__ for i in findings.stuck],
        "blocked": [i.__dict__ for i in findings.blocked],
        "gaps": [i.__dict__ for i in findings.gaps],
        "interventions": None,
        "reviewer_gaps": None,
    }
    summary["times"]["checks"] = {name: row.seconds for name, row in rows.items()}
    summary["times"]["ended_at"] = utc(time.time())
    summary["times"]["total_s"] = round(time.time() - started_at, 1)
    (out / "report.md").write_text(record.report_md(summary, findings), encoding="utf-8")
    # Over every file but summary.json and interventions.json: record.py and `ledger` check it again.
    summary["evidence_sha256"] = record.evidence_sha256(out)
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    return summary


def check_environment() -> dict[str, str]:
    """The checks' environment (PROTOCOL.md §5.2): the agent's allowlist, and a PATH of system folders only, so no
    key or token reaches a server, a seat or a client, and the sandbox's guard is never on it."""
    keep = {name: value for name, value in os.environ.items() if name.upper() in AGENT_ENVIRONMENT}
    keep["PATH"] = os.pathsep.join(
        ["/usr/bin", "/bin", "/usr/sbin", "/sbin"] if os.name != "nt" else []
    )
    return keep


def commit() -> str:
    """The commit under test, for the ledger: the checkout's HEAD, with `+dirty` when the tree differs."""
    head = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=HERE, capture_output=True, text=True, check=False
    ).stdout.strip()
    dirty = subprocess.run(
        ["git", "status", "--porcelain"], cwd=HERE, capture_output=True, text=True, check=False
    ).stdout.strip()
    return (head or "unknown") + ("+dirty" if dirty else "")


def ledger(arguments: list[str]) -> int:
    """`run.py ledger EVIDENCE`: the brief round's ledger row (PROTOCOL.md §10.2)."""
    if len(arguments) != 1:
        print("usage: run.py ledger EVIDENCE", file=sys.stderr)
        return 2
    try:
        print(record.ledger_row(Path(arguments[0])))
    except record.Refused as error:
        print(f"[onboarding] refused: {error}", file=sys.stderr)
        return 2
    return 0


def main(arguments: list[str]) -> int:
    if arguments[:1] == ["ledger"]:
        return ledger(arguments[1:])
    parser = argparse.ArgumentParser(description="Run one onboarding round (PROTOCOL.md §8).")
    which = parser.add_mutually_exclusive_group(required=True)
    which.add_argument("--instructions", choices=["ON-1", "ON-2", "ON-3"])
    which.add_argument("--brief", choices=sorted(brief_round.BRIEFS))
    parser.add_argument("--milestone", help="brief rounds: the milestone the round counts toward")
    parser.add_argument(
        "--auth-confirmed",
        action="store_true",
        help="brief rounds: the operator confirms the agent CLI is on a subscription login",
    )
    parser.add_argument("--rerun-of", help="brief rounds: the logged round this one reruns")
    parser.add_argument("--fix", help="brief rounds: the commit a rerun tests")
    parser.add_argument(
        "--no-clients", action="store_true", help="brief rounds: record A5b as not run (no Godot)"
    )
    parser.add_argument("--agent-command")
    parser.add_argument("--budget", type=float)
    parser.add_argument("--binary", type=Path, default=score.default_binary())
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--model", default="sonnet")
    parser.add_argument("--max-turns", type=int, default=MAX_TURNS)
    options = parser.parse_args(arguments)
    try:
        summary = run_round(options)
    except (Refused, assemble.Refused, brief_round.Refused) as error:
        print(f"[onboarding] refused: {error}", file=sys.stderr)
        return 2
    report = "report.md" if options.brief is not None else "report.txt"
    print((options.out / report).read_text(encoding="utf-8"), end="")
    print(
        f"[onboarding] turns {summary['turns']}, cost {summary['cost_usd']}, wall {summary['wall_s']} s, "
        f"load {summary['load_before']} -> {summary['load_after']}, evidence {options.out}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
