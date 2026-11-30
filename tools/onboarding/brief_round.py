"""What only a brief round has (PROTOCOL.md §§3.1, 8.4): the brief without its note, the round log and its caps, the
login check, and rate-limit detection. Standard library only; `run.py` calls it.

ON-b (`.structured-coding/plans/onboarding/pr-01b-brief-harness.md` §§3.1, 3.7) is the design. Nothing here starts an
agent; the caps and the login check refuse before one starts.
"""

from __future__ import annotations

import datetime
import json
import re
import subprocess
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import TextIO

import audit

REPO = Path(__file__).resolve().parents[2]
ONBOARDING = REPO / "docs" / "onboarding"
# The briefs a brief round may be given, by id (PROTOCOL.md §4.2).
BRIEFS = {
    "BR-1": "seaside-resort.md",
    "BR-2": "metropolis.md",
    "BR-3": "mountain-village.md",
}
# The heading the agent's text stops before: the note under it is the expected outcome, never part of the brief.
NOTE_HEADING = "## Expected outcome on this build"
# The append-only log every brief round is counted in, before its agent starts (PROTOCOL.md §8.4; ON-b B-3).
ROUND_LOG = Path.home() / "mineworld-worktrees" / "_evidence" / "onboarding" / "rounds.log"
# At most this many first rounds per agent CLI per milestone (QON-7), and one rerun per brief.
FIRST_ROUNDS = 3
RERUNS_PER_BRIEF = 1
# The agent CLI's read-only login status command (verified on Claude Code 2.1.332: `claude auth status --json`).
CLAUDE_STATUS = ("auth", "status", "--json")
# The fields of that status the summary keeps: never the account's e-mail, name or organization.
STATUS_FIELDS = ("loggedIn", "authMethod", "apiProvider", "subscriptionType")
# What the scripted stand-in reports: a subscription-shaped status, so its rounds take the same path.
STAND_IN_STATUS = '{"loggedIn": true, "authMethod": "claude.ai", "subscriptionType": "scripted"}'
SUBSCRIPTION, NOT_SUBSCRIPTION, UNKNOWN = "subscription", "not a subscription", "unknown"


class Refused(Exception):
    """The brief round cannot start as asked."""


def brief_file(brief: str) -> Path:
    return ONBOARDING / "briefs" / BRIEFS[brief]


def brief_text(path: Path) -> str:
    """The brief as the agent gets it: its text above the "Expected outcome" heading, without the rule before it.
    A brief without the heading is refused: its note could otherwise reach the agent."""
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    cut = next((i for i, line in enumerate(lines) if line.startswith(NOTE_HEADING)), None)
    if cut is None:
        raise Refused(f"{path.name} has no '{NOTE_HEADING}' heading; its note cannot be stripped")
    kept = lines[:cut]
    while kept and kept[-1].strip() in ("", "---"):
        kept.pop()
    return "\n".join(kept).strip() + "\n"


# ── Round log and caps ────────────────────────────────────────────────────────────────────────────


@dataclass(frozen=True)
class Round:
    """One line of the round log."""

    utc: str
    milestone: str
    cli: str
    brief: str
    round: str
    model: str
    rerun_of: str | None
    fix: str | None


def logged(log: Path) -> list[Round]:
    """Every round the log holds. A line that is not a round is refused: the log is the cap's only evidence."""
    if not log.is_file():
        return []
    rounds: list[Round] = []
    for number, line in enumerate(log.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip():
            continue
        try:
            entry = audit.fields(json.loads(line))
            rounds.append(
                Round(
                    utc=str(entry["utc"]),
                    milestone=str(entry["milestone"]),
                    cli=str(entry["cli"]),
                    brief=str(entry["brief"]),
                    round=str(entry["round"]),
                    model=str(entry.get("model", "")),
                    rerun_of=None if entry.get("rerun_of") is None else str(entry["rerun_of"]),
                    fix=None if entry.get("fix") is None else str(entry["fix"]),
                )
            )
        except (json.JSONDecodeError, KeyError) as error:
            raise Refused(
                f"{log} line {number} is not a round ({error}); repair the log by hand"
            ) from error
    return rounds


def check_caps(rounds: Sequence[Round], wanted: Round) -> None:
    """Refuses a round the caps forbid (PROTOCOL.md §8.4). Counted per agent CLI per milestone, whatever the model."""
    if any(r.round == wanted.round for r in rounds):
        raise Refused(f"round id {wanted.round!r} is already in the round log; use a fresh --out")
    mine = [r for r in rounds if r.cli == wanted.cli and r.milestone == wanted.milestone]
    firsts = [r for r in mine if r.rerun_of is None]
    same_brief = [r for r in firsts if r.brief == wanted.brief]
    if wanted.rerun_of is None:
        if wanted.fix is not None:
            raise Refused("--fix names the commit a rerun tests; it needs --rerun-of")
        if len(firsts) >= FIRST_ROUNDS:
            raise Refused(
                f"{len(firsts)} rounds already ran for {wanted.cli} in milestone {wanted.milestone}; "
                f"the cap is {FIRST_ROUNDS} (QON-7), whatever the model or CLI version"
            )
        if same_brief:
            raise Refused(
                f"{wanted.brief} already ran for {wanted.cli} in milestone {wanted.milestone} "
                f"(round {same_brief[0].round}); a second run is a rerun: --rerun-of ROUND --fix COMMIT"
            )
        return
    if wanted.fix is None:
        raise Refused(
            "a rerun needs --fix COMMIT: the commit that fixes what the first round found"
        )
    if not any(r.round == wanted.rerun_of and r.brief == wanted.brief for r in firsts):
        raise Refused(
            f"--rerun-of {wanted.rerun_of!r} is not a logged first round of {wanted.brief} for {wanted.cli} "
            f"in milestone {wanted.milestone}"
        )
    reruns = [r for r in mine if r.rerun_of is not None and r.brief == wanted.brief]
    if len(reruns) >= RERUNS_PER_BRIEF:
        raise Refused(
            f"{wanted.brief} was already rerun for {wanted.cli} in milestone {wanted.milestone} "
            f"(round {reruns[0].round}); at most {RERUNS_PER_BRIEF} rerun per brief"
        )


def append(log: Path, entry: Round) -> None:
    """Appends the round to the log, before its agent starts: a round that crashes still counts."""
    log.parent.mkdir(parents=True, exist_ok=True)
    with log.open("a", encoding="utf-8") as handle:
        handle.write(json.dumps(entry.__dict__, sort_keys=True) + "\n")


def now_utc() -> str:
    return datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")


# ── Login status ──────────────────────────────────────────────────────────────────────────────────


@dataclass(frozen=True)
class Auth:
    """The agent CLI's login, as its own status command printed it, and the operator's confirmation."""

    status: str
    fields: dict[str, object]
    confirmed: bool

    @property
    def mode(self) -> str:
        if self.status == SUBSCRIPTION:
            return "subscription, confirmed"
        return "attested by the operator (status unknown)"


def read_status(executable: str, environment: Mapping[str, str]) -> str:
    """The CLI's own read-only login status, under the agent's environment. It reads no credential file."""
    done = subprocess.run(
        [executable, *CLAUDE_STATUS],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        env=dict(environment),
        timeout=60,
        check=False,
    )
    return done.stdout


def classify(output: str) -> tuple[str, dict[str, object]]:
    """Subscription, not a subscription, or unknown, and the kept fields (PROTOCOL.md §8.4)."""
    try:
        raw = audit.fields(json.loads(output))
    except json.JSONDecodeError:
        return UNKNOWN, {}
    kept = {name: raw[name] for name in STATUS_FIELDS if name in raw}
    method = str(raw.get("authMethod", "")).lower()
    if raw.get("loggedIn") is True and method == "claude.ai" and raw.get("subscriptionType"):
        return SUBSCRIPTION, kept
    if re.search(r"api[_ -]?key|console", method):
        return NOT_SUBSCRIPTION, kept
    return UNKNOWN, kept


def check_auth(output: str, confirmed: bool) -> Auth:
    """Refuses a round on anything but a confirmed subscription login, or an attested unknown one (ON-b B-9)."""
    status, kept = classify(output)
    if status == NOT_SUBSCRIPTION:
        raise Refused(
            f"the agent CLI's login is not a subscription ({kept}); a brief round never bills an API key"
        )
    if not confirmed:
        raise Refused(
            f"--auth-confirmed is required: the operator confirms the subscription login (status: {status}, {kept})"
        )
    return Auth(status=status, fields=kept, confirmed=True)


# ── The operator at the keyboard (red-team review of #624, M-1) ──────────────────────────────────

# Variables an agent CLI sets in the shells it runs, seen on 2026-11-29: Claude Code 2.1.332 sets `CLAUDECODE`,
# `CLAUDE_CODE_ENTRYPOINT` and `CLAUDE_CODE_SESSION_ID`; Codex sets `CODEX_SANDBOX` and
# `CODEX_SANDBOX_NETWORK_DISABLED` inside its sandbox, and `CODEX_THREAD_ID`; `AI_AGENT` is a generic marker
# some agent hosts set. Any one of them refuses a real round.
AGENT_SESSION_MARKERS = (
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SESSION_ID",
    "CODEX_SANDBOX",
    "CODEX_SANDBOX_NETWORK_DISABLED",
    "CODEX_THREAD_ID",
    "AI_AGENT",
)


def confirmation_phrase(brief: str, milestone: str) -> str:
    return f"I attend {brief} for {milestone}"


def operator_gate(
    brief: str,
    milestone: str,
    environ: Mapping[str, str],
    stdin: TextIO,
    ask: Callable[[str], str],
) -> None:
    """A real round starts only for a person at a terminal (PROTOCOL.md §8.4): refused inside an agent session
    (its markers), without an interactive standard input, or unless the round's phrase is typed back. A gate
    against a session starting a billed round by accident, not against someone who sets out to forge a terminal."""
    found = [name for name in AGENT_SESSION_MARKERS if environ.get(name)]
    if found:
        raise Refused(
            f"run from inside an agent session ({', '.join(found)} set); a real round is started by the operator "
            "in their own terminal"
        )
    if not stdin.isatty():
        raise Refused(
            "standard input is not a terminal; a real round is started by the operator, typing"
        )
    phrase = confirmation_phrase(brief, milestone)
    typed = ask(
        f"[onboarding] a real {brief} round on your subscription login. Type '{phrase}' to start: "
    )
    if typed.strip() != phrase:
        raise Refused("the confirmation phrase was not typed; nothing was started")


# ── Rate limits ───────────────────────────────────────────────────────────────────────────────────


def rate_limited(transcript: Path) -> str | None:
    """The line that shows a rate limit stopped the round, or None (Claude Code 2.1.332's stream-json: a
    `rate_limit_event` whose `rate_limit_info.status` is `rejected`, or a `result` with `api_error_status` 429)."""
    for number, line in enumerate(
        transcript.read_text(encoding="utf-8", errors="replace").splitlines(), 1
    ):
        try:
            event = audit.fields(json.loads(line))
        except json.JSONDecodeError:
            continue
        info = audit.fields(event.get("rate_limit_info"))
        if event.get("type") == "rate_limit_event" and info.get("status") == "rejected":
            return f"line {number}: rate_limit_event rejected ({info.get('rateLimitType', '?')})"
        if event.get("type") == "result" and str(event.get("api_error_status")) == "429":
            return f"line {number}: result api_error_status 429"
    return None
