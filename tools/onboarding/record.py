"""What only the operator knows about a brief round, and the round's ledger row (PROTOCOL.md §10.2).

    python3 tools/onboarding/record.py EVIDENCE --interventions N [--note "…" ...] \
        --reviewer-gaps agree|disagree:<why>
    python3 tools/onboarding/run.py ledger EVIDENCE

`record.py` writes `interventions.json` and fills `summary.json`'s `interventions` and `reviewer_gaps`. A non-zero
count needs one note per intervention. `ledger` prints the row for `.structured-coding/plans/onboarding/rounds.md`;
it refuses while either is `null`, and when the transcript or the evidence no longer hashes to what `summary.json`
says. Nothing defaults to PASS. Standard library only.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from collections.abc import Mapping
from pathlib import Path
from typing import Any

import audit
import checks

# Files the evidence hash leaves out: the two `record.py` writes after the round.
UNHASHED = ("interventions.json", "summary.json")
A_ROWS = ("A1", "A2", "A3", "A4", "A5a", "A5b", "A5c", "A6", "A7", "A8", "A9")


class Refused(Exception):
    """The record or the row cannot be made as asked."""


def evidence_sha256(evidence: Path) -> str:
    """One SHA-256 over every file of the evidence directory but `UNHASHED`, in path order: each file's relative
    path, a NUL, its own SHA-256, a newline."""
    digest = hashlib.sha256()
    for path in sorted(p for p in evidence.rglob("*") if p.is_file()):
        relative = path.relative_to(evidence).as_posix()
        if relative in UNHASHED:
            continue
        digest.update(
            relative.encode()
            + b"\0"
            + hashlib.sha256(path.read_bytes()).hexdigest().encode()
            + b"\n"
        )
    return digest.hexdigest()


def load(evidence: Path) -> dict[str, Any]:
    path = evidence / "summary.json"
    if not path.is_file():
        raise Refused(f"{path} does not exist")
    summary: dict[str, Any] = json.loads(path.read_text(encoding="utf-8"))
    if summary.get("schema") != 2 or summary.get("kind") != "brief":
        raise Refused(f"{path} is not a brief round's summary (schema 2)")
    return summary


def record(
    evidence: Path, interventions: int, notes: list[str], reviewer_gaps: str
) -> dict[str, Any]:
    """Fills A8 and the A9 reviewer verdict (PROTOCOL.md §10.2), after checking the evidence is the round's."""
    summary = load(evidence)
    if evidence_sha256(evidence) != summary.get("evidence_sha256"):
        raise Refused("the evidence directory no longer hashes to what the round recorded")
    if interventions < 0:
        raise Refused("--interventions is a count, 0 or more")
    if len(notes) != interventions:
        raise Refused(
            f"{interventions} intervention(s) need {interventions} --note, one each; got {len(notes)}"
        )
    if reviewer_gaps != "agree" and not (
        reviewer_gaps.startswith("disagree:") and reviewer_gaps.removeprefix("disagree:").strip()
    ):
        raise Refused("--reviewer-gaps is 'agree' or 'disagree:<why>'")
    written = {"interventions": interventions, "notes": notes, "reviewer_gaps": reviewer_gaps}
    (evidence / "interventions.json").write_text(
        json.dumps(written, indent=2) + "\n", encoding="utf-8"
    )
    summary["interventions"] = interventions
    summary["reviewer_gaps"] = reviewer_gaps
    summary["a"]["A8"] = {"verdict": str(interventions), "evidence": notes or ["none"]}
    (evidence / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    return summary


def cell(text: object) -> str:
    return str(text).replace("|", "\\|").replace("\n", " ")


def ledger_row(evidence: Path) -> str:
    """The round's row of the brief-round ledger (PROTOCOL.md §10.2), checked against the files."""
    summary = load(evidence)
    if summary.get("interventions") is None:
        raise Refused(
            "interventions are not recorded: run record.py first (a row never defaults to zero)"
        )
    if summary.get("reviewer_gaps") is None:
        raise Refused(
            "the reviewer's gap verdict is not recorded: run record.py --reviewer-gaps first"
        )
    transcript = hashlib.sha256((evidence / "transcript.jsonl").read_bytes()).hexdigest()
    if transcript != summary.get("transcript_sha256"):
        raise Refused("transcript.jsonl no longer hashes to summary.json's transcript_sha256")
    hashed = evidence_sha256(evidence)
    if hashed != summary.get("evidence_sha256"):
        raise Refused("the evidence directory no longer hashes to summary.json's evidence_sha256")
    a: dict[str, Any] = summary["a"]

    def verdict(name: str) -> str:
        column: dict[str, Any] = a.get(name) or {}
        shown = column.get("verdict")
        return "NOT RUN" if shown is None else str(shown)

    a7: dict[str, Any] = a.get("A7") or {}
    a7_cell = f"{a7.get('seconds')} s" if a7.get("verdict") == "PASS" else verdict("A7")
    stuck = len(summary.get("stuck", []))
    load_cell = f"{summary.get('load_before', ['?'])[0]}→{summary.get('load_after', ['?'])[0]}"
    dry = " (DRY: scripted stand-in)" if summary.get("agent_cli") == "stand-in" else ""
    cells = [
        summary["round"] + dry,
        summary["times"]["started_at"][:10],
        summary["milestone"],
        summary["brief"],
        summary.get("rerun_of") or "-",
        summary.get("commit", "?"),
        f"{summary['agent_cli']} {summary.get('cli_version', '')}".strip(),
        summary.get("model_resolved") or summary.get("model"),
        summary["auth"]["mode"],
        summary["rubric_sha256"],
        *(verdict(name) for name in ("A1", "A2", "A3", "A4", "A5a", "A5b", "A5c", "A6")),
        a7_cell,
        str(summary["interventions"]),
        verdict("A9"),
        summary["reviewer_gaps"],
        "VOID" if summary.get("void") else "no",
        str(stuck),
        summary.get("turns"),
        summary.get("cost_usd"),
        load_cell,
        summary["transcript_sha256"],
        hashed,
    ]
    return "| " + " | ".join(cell(c) for c in cells) + " |"


def a_columns(rows: Mapping[str, checks.Row], agent_s: float) -> dict[str, dict[str, Any]]:
    """The A1-A9 verdicts of `summary.json` (PROTOCOL.md §5.2). A7 adds the agent's wall time to A5a's own; A8 is
    `null` until `record.py` (§10.2)."""
    columns: dict[str, dict[str, Any]] = {}
    for name in A_ROWS:
        row = rows.get(name)
        if name == "A8":
            columns[name] = {"verdict": None, "evidence": ["recorded by the operator: record.py"]}
        elif row is None:
            columns[name] = {"verdict": checks.NOT_RUN, "evidence": ["no check ran"]}
        else:
            columns[name] = {
                "verdict": row.verdict,
                "evidence": row.evidence,
                "seconds": row.seconds,
            }
    if columns["A7"]["verdict"] == checks.PASS:
        own = rows["A7"].seconds
        columns["A7"]["seconds"] = round(agent_s + own, 1)
        columns["A7"]["evidence"] = [
            f"agent {agent_s:.1f} s + A5a {own} s = {columns['A7']['seconds']} s"
        ]
    return columns


REVIEWER_CHECKLIST = (
    "doors that teleport (a passage standing in for travel the world cannot do)",
    "a rule placed in a client",
    "an action named as something it is not",
    "a person file posing as a machine",
    "a gap claimed but present (the rubric shows it honoured)",
)


def report_md(summary: dict[str, Any], findings: audit.Audit) -> str:
    """`report.md`: the A-verdicts, the audit, and the reviewer's checklist (PROTOCOL.md §§8.4, 10.2)."""
    lines = [
        f"# Brief round {summary['round']} ({summary['brief']}, milestone {summary['milestone']})",
        "",
        f"Verdict: **{summary['verdict']}**. Agent {summary['agent_cli']} ({summary['cli_version']}), "
        f"model {summary['model_resolved'] or summary['model']}, auth {summary['auth']['mode']}.",
        "",
        "| Check | Verdict | Evidence |",
        "| --- | --- | --- |",
    ]
    for name, column in summary["a"].items():
        evidence = "; ".join(str(e) for e in column["evidence"])
        lines.append(f"| {name} | {column['verdict'] or 'PENDING'} | {cell(evidence)} |")
    lines += ["", "```text", findings.render(), "```", ""]
    lines += ["## Reviewer checklist (record.py --reviewer-gaps)", ""]
    lines += [f"- [ ] no {item}" for item in REVIEWER_CHECKLIST]
    return "\n".join(lines) + "\n"


def main(arguments: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description="Record a brief round's interventions (PROTOCOL.md §10.2)."
    )
    parser.add_argument("evidence", type=Path)
    parser.add_argument("--interventions", type=int, required=True)
    parser.add_argument("--note", action="append", default=[])
    parser.add_argument("--reviewer-gaps", required=True)
    options = parser.parse_args(arguments)
    try:
        record(options.evidence, options.interventions, options.note, options.reviewer_gaps)
    except Refused as error:
        print(f"[record] refused: {error}", file=sys.stderr)
        return 2
    print(
        f"[record] {options.evidence}: interventions {options.interventions}, reviewer {options.reviewer_gaps}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
