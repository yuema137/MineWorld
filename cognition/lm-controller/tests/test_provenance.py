"""What my own words rested on survives a restart (§11.20): the decision log records the events the world accepted
for an acted `say` beside its recalls; a seat rebuilds the index from its log (and the rotated `.1`) and annotates
its own lines with them, which is what a trace follows."""

from __future__ import annotations

from pathlib import Path

from mineworld_sdk.wire.ids import EventId

from mineworld_cognition.controller.log import DecisionLog, DecisionRecord, read_decisions
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.validate import Say
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine

FIXTURES = Path(__file__).parent / "fixtures"


def _acted_say() -> DecisionRecord:
    for record in read_decisions(FIXTURES / "milestone_d.decisions.jsonl"):
        if (
            record.record.outcome == "acted"
            and isinstance(record.record.proposal, Say)
            and record.record.proposal.recalls
        ):
            return record
    raise AssertionError("the Milestone D log holds an acted say with recalls")


def test_the_index_is_rebuilt_from_the_log_across_rotation_and_annotates_my_own_lines(
    tmp_path: Path,
) -> None:
    acted = _acted_say()
    old = acted.model_copy(update={"said": (EventId("700"),)})
    new = acted.model_copy(update={"said": (EventId("800"),)})
    log_path = tmp_path / "alice.decisions.jsonl"
    log = DecisionLog(log_path, rotate_bytes=len(old.model_dump_json()) + 10)
    log.append(old)
    log.append(new)
    assert Path(f"{log_path}.1").exists(), "the first record was rotated out"
    reread = read_decisions(log_path)[0]
    assert reread.said == (EventId("800"),), "the accepted events are logged"

    index = SaidFrom.from_logs(log_path)
    assert isinstance(acted.record.proposal, Say)
    recalls = acted.record.proposal.recalls
    mine = SectionLine(
        level="with", text="I said to Vera: «x y»", citation=Citation.of(EventId("700")), mine=True
    )
    hers = SectionLine(
        level="with", text="Vera said to me: «x y»", citation=Citation.of(EventId("800"))
    )
    annotated = index.annotate(MemorySection(lines=(mine, hers)))
    assert annotated.lines[0].cites == recalls, (
        "my line carries the recalls its consult cited, from the rotated file"
    )
    assert annotated.lines[1].cites == (), "another person's line carries none"
    assert "cites" not in hers.model_dump(mode="json"), (
        "older logs and lines without cites are written as before"
    )


def test_a_decision_that_said_nothing_or_cited_nothing_adds_nothing(tmp_path: Path) -> None:
    acted = _acted_say()
    index = SaidFrom()
    index.add(acted)
    assert acted.said == (), "the Milestone D fixture predates `said`"
    mine = SectionLine(
        level="with", text="I said: «x y»", citation=Citation.of(EventId("1")), mine=True
    )
    assert index.annotate(MemorySection(lines=(mine,))).lines[0].cites == ()
