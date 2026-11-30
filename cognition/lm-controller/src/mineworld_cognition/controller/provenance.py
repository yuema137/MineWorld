"""What my own words rested on: for each line I said, the recalls of the consult that said it (operator ruling
2026-11-30 "全都同意", `pr-playable-dialogue-memory.md` §11.20).

When a model quotes a line of my own as its source, the resolver follows that line's recorded citations back,
recursively, to another person's lines (`MemorySection.trace`). The record kept here is the decision log's: each
acted `say` decision records the events the world accepted (`DecisionRecord.said`) beside the recalls it cited, so
the index is rebuilt from the seat's log when the seat opens and grows with each acted consult. It is bounded by the
log's own rotation (two files) and by `KEPT` entries in memory; a line older than that has no recorded citations,
and a quote of it is refused (`own_line`), never guessed.
"""

from __future__ import annotations

from collections import OrderedDict
from collections.abc import Iterable
from pathlib import Path

from mineworld_cognition.controller.log import DecisionRecord, read_decisions
from mineworld_cognition.controller.validate import Say
from mineworld_cognition.memory.retrieve import MemorySection

KEPT = 4096
"""The most utterances whose citations are held in memory (the oldest go first)."""


class SaidFrom:
    """Event id of a line I said → the recall tokens of the consult that said it."""

    def __init__(self) -> None:
        self._cites: OrderedDict[str, tuple[str, ...]] = OrderedDict()

    @classmethod
    def from_logs(cls, log: Path) -> SaidFrom:
        """Rebuilt from `log` and its rotated `<log>.1`, oldest first. A missing or unreadable file adds nothing."""
        index = cls()
        for path in (Path(f"{log}.1"), log):
            try:
                records = read_decisions(path) if path.exists() else []
            except (OSError, ValueError):
                records = []
            index.add_all(records)
        return index

    def add_all(self, records: Iterable[DecisionRecord]) -> None:
        for record in records:
            self.add(record)

    def add(self, record: DecisionRecord) -> None:
        """Keeps the recalls of an acted `say` for each event the world accepted for it."""
        proposal = record.record.proposal
        if (
            record.record.outcome != "acted"
            or not isinstance(proposal, Say)
            or not proposal.recalls
        ):
            return
        for event in record.said:
            self._cites[str(event)] = proposal.recalls
            self._cites.move_to_end(str(event))
        while len(self._cites) > KEPT:
            self._cites.popitem(last=False)

    def annotate(self, memory: MemorySection) -> MemorySection:
        """The section with each line of mine that has recorded citations carrying them (`SectionLine.cites`)."""
        lines = tuple(
            line.model_copy(update={"cites": self._cites[first]})
            if line.mine and (first := str(line.citation.ranges[0].first)) in self._cites
            else line
            for line in memory.lines
        )
        return memory.model_copy(update={"lines": lines})
