"""ON-b C4 and C5: a scripted BR-1 round end to end, then what only the operator records, then its ledger row
(PROTOCOL.md §§8.4, 10.2; AC-ONb-1). No agent, no model: the stand-in builds the BR-1 fixture.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
from pathlib import Path

import pytest

import brief_round
import record
import run

COLUMNS = 29  # PROTOCOL.md §10.2's ledger columns


@pytest.fixture
def dry_round(tmp_path_factory: pytest.TempPathFactory, binary: Path) -> Path:
    """One scripted BR-1 round's evidence directory, with the round log in the test's own folder."""
    folder = tmp_path_factory.mktemp("dry")
    patch = pytest.MonkeyPatch()
    patch.setattr(brief_round, "ROUND_LOG", folder / "rounds.log")
    patch.delenv("CI", raising=False)
    try:
        options = argparse.Namespace(
            instructions=None,
            brief="BR-1",
            milestone="m-dry",
            auth_confirmed=True,
            rerun_of=None,
            fix=None,
            no_clients=True,
            agent_command=f"{{python}} {run.FAKE_AGENT.as_posix()} {{sandbox}}",
            budget=0.01,
            binary=binary,
            out=folder / "br1-dry",
            model="sonnet",
            max_turns=80,
        )
        run.run_round(options)
    finally:
        patch.undo()
    return folder / "br1-dry"


@pytest.mark.real_binary
def test_a_scripted_brief_round_records_every_a_column_and_a_ledger_row(dry_round: Path) -> None:
    summary = json.loads((dry_round / "summary.json").read_text(encoding="utf-8"))
    assert (
        summary["schema"] == 2 and summary["kind"] == "brief" and summary["verdict"] == "COMPLETE"
    )
    assert list(summary["a"]) == list(record.A_ROWS)
    assert all(summary["a"][name]["verdict"] for name in record.A_ROWS if name != "A8")
    assert summary["a"]["A8"]["verdict"] is None and summary["interventions"] is None
    assert summary["void"] == [] and summary["stuck"] == [], (summary["void"], summary["stuck"])
    assert summary["model_resolved"] == "scripted-stand-in" and summary["seed"] == 1
    assert {"agent_s", "started_at", "ended_at", "total_s", "checks"} <= set(summary["times"])
    assert (dry_round / "checked" / "worlds" / "baia-serena" / "brief.md").is_file()
    report = (dry_round / "report.md").read_text(encoding="utf-8")
    assert "Reviewer checklist" in report and "doors that teleport" in report

    with pytest.raises(record.Refused, match="interventions are not recorded"):
        record.ledger_row(dry_round)
    with pytest.raises(record.Refused, match="need 2 --note"):
        record.record(dry_round, 2, ["typed one message"], "agree")
    with pytest.raises(record.Refused, match="'agree' or 'disagree:<why>'"):
        record.record(dry_round, 0, [], "disagree:")
    record.record(dry_round, 0, [], "agree")
    with pytest.raises(record.Refused, match="reviewer"):
        record.ledger_row(_without_reviewer(dry_round))

    row = record.ledger_row(dry_round)
    cells = [cell.strip() for cell in row.split("|")[1:-1]]
    assert len(cells) == COLUMNS and row.startswith("| ") and row.endswith(" |"), row
    transcript = hashlib.sha256((dry_round / "transcript.jsonl").read_bytes()).hexdigest()
    assert cells[-2] == transcript and cells[-1] == summary["evidence_sha256"]
    assert cells[0] == "br1-dry (DRY: scripted stand-in)", cells[0]
    assert (cells[2], cells[3]) == ("m-dry", "BR-1")
    assert (cells[15], cells[16]) == ("NOT RUN", "NOT RUN"), "A5b/A5c did not run: never PASS"
    assert (cells[19], cells[21]) == ("0", "agree")


def _without_reviewer(evidence: Path) -> Path:
    """A copy of the evidence whose reviewer verdict was never recorded."""
    copy = evidence.parent / "no-reviewer"
    if not copy.exists():
        shutil.copytree(evidence, copy)
        summary = json.loads((copy / "summary.json").read_text(encoding="utf-8"))
        summary["reviewer_gaps"] = None
        (copy / "summary.json").write_text(json.dumps(summary), encoding="utf-8")
    return copy


@pytest.mark.real_binary
def test_the_ledger_refuses_evidence_that_changed_after_the_round(dry_round: Path) -> None:
    record.record(
        dry_round, 1, ["restarted the agent once"], "disagree: the door to the pier teleports"
    )
    assert record.ledger_row(dry_round)
    with (dry_round / "report.md").open("a", encoding="utf-8") as report:
        report.write("edited afterwards\n")
    with pytest.raises(record.Refused, match="evidence directory no longer hashes"):
        record.ledger_row(dry_round)
    (dry_round / "transcript.jsonl").write_text("{}\n", encoding="utf-8")
    with pytest.raises(record.Refused, match=r"transcript\.jsonl no longer hashes"):
        record.ledger_row(dry_round)
