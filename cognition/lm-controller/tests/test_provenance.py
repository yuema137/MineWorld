"""What my own words rested on survives a restart, within one world (§11.20; red team 565-attrA): the decision log
records the world instance and the events the world accepted for an acted `say` beside its recalls; a seat rebuilds
the index from its log (and the rotated `.1`) for its own instance only, and annotates its own lines with them,
which is what a trace follows."""

from __future__ import annotations

from pathlib import Path

from mineworld_sdk.wire.ids import EventId, WorldInstanceId

from mineworld_cognition.controller.log import DecisionLog, DecisionRecord, read_decisions
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.validate import Say
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine

FIXTURES = Path(__file__).parent / "fixtures"
FIRST_WORLD = WorldInstanceId("0000000018ecb8dfef2c703045690000")
FRESH_WORLD = WorldInstanceId("00000000aaaabbbbccccdddd11112222")


def _acted_say() -> DecisionRecord:
    for record in read_decisions(FIXTURES / "milestone_d.decisions.jsonl"):
        if (
            record.record.outcome == "acted"
            and isinstance(record.record.proposal, Say)
            and record.record.proposal.recalls
        ):
            return record
    raise AssertionError("the Milestone D log holds an acted say with recalls")


def _mine(event: str) -> SectionLine:
    return SectionLine(
        level="with", text="I said to Vera: «x y»", citation=Citation.of(EventId(event)), mine=True
    )


def test_the_index_is_rebuilt_from_the_log_across_rotation_and_annotates_my_own_lines(
    tmp_path: Path,
) -> None:
    acted = _acted_say()
    old = acted.model_copy(update={"said": (EventId("700"),), "world_instance": FIRST_WORLD})
    new = acted.model_copy(update={"said": (EventId("800"),), "world_instance": FIRST_WORLD})
    log_path = tmp_path / "alice.decisions.jsonl"
    log = DecisionLog(log_path, rotate_bytes=len(old.model_dump_json()) + 10)
    log.append(old)
    log.append(new)
    assert Path(f"{log_path}.1").exists(), "the first record was rotated out"
    reread = read_decisions(log_path)[0]
    assert (reread.said, reread.world_instance) == ((EventId("800"),), FIRST_WORLD)

    index = SaidFrom.from_logs(log_path, FIRST_WORLD)
    assert isinstance(acted.record.proposal, Say)
    recalls = acted.record.proposal.recalls
    hers = SectionLine(
        level="with", text="Vera said to me: «x y»", citation=Citation.of(EventId("800"))
    )
    annotated = index.annotate(MemorySection(lines=(_mine("700"), hers)))
    assert annotated.lines[0].cites == recalls, (
        "my line carries the recalls its consult cited, from the rotated file"
    )
    assert annotated.lines[1].cites == (), "another person's line carries none"
    assert "cites" not in hers.model_dump(mode="json"), (
        "older logs and lines without cites are written as before"
    )


def test_a_fresh_world_in_the_same_store_does_not_inherit_the_old_worlds_citations(
    tmp_path: Path,
) -> None:
    """Red team 565-attrA (MEDIUM): a store dir reused for a fresh world sees event ids restart. The old world's
    line #700 rested on its recalls; the fresh world's own line #700 is a different line and must carry nothing."""
    acted = _acted_say()
    log_path = tmp_path / "alice.decisions.jsonl"
    log = DecisionLog(log_path)
    log.append(acted.model_copy(update={"said": (EventId("700"),), "world_instance": FIRST_WORLD}))
    fresh = SaidFrom.from_logs(log_path, FRESH_WORLD)
    assert fresh.annotate(MemorySection(lines=(_mine("700"),))).lines[0].cites == ()
    first = SaidFrom.from_logs(log_path, FIRST_WORLD)
    assert first.annotate(MemorySection(lines=(_mine("700"),))).lines[0].cites != ()


def test_a_decision_of_no_instance_said_nothing_or_cited_nothing_adds_nothing() -> None:
    # A decision logged before `said` and `world_instance` existed: the Milestone D fixture was, until B2 re-recorded it
    # (`pr-dialogue-b2-fact-recalls.md` §7); the older shape is made from it here.
    acted = _acted_say().model_copy(update={"said": (), "world_instance": None})
    index = SaidFrom(FIRST_WORLD)
    index.add(acted.model_copy(update={"said": (EventId("1"),)}))
    index.add(acted.model_copy(update={"world_instance": FIRST_WORLD}))
    assert index.annotate(MemorySection(lines=(_mine("1"),))).lines[0].cites == ()
    unbound = SaidFrom()
    unbound.add(acted.model_copy(update={"said": (EventId("1"),), "world_instance": FIRST_WORLD}))
    unbound.add(acted.model_copy(update={"said": (EventId("1"),)}))
    assert unbound.annotate(MemorySection(lines=(_mine("1"),))).lines[0].cites == (), (
        "before the welcome names the instance, nothing is kept"
    )
