"""Re-check the recorded B answers offline (no model call) with the value rule as specified: a fact's code or number
(every token with a digit) must appear verbatim in the one line its quote resolves to (direct, or traced through a
line of mine); a fact without a digit needs only its quote to resolve. The first run's checker also demanded every
4+-letter word, which rejected luna's correct first answers on a pronoun ("your" vs "my"); that rule is not the spec.

    python -I recheck_b.py <alice.decisions.jsonl> <probe_ab.jsonl>
"""

import json
import sys
from pathlib import Path

from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.memory.retrieve import MemorySection, normal_words


def resolve(memory: MemorySection, quote: str) -> tuple[str, ...]:
    found = memory.quoted(quote)
    if found:
        return found
    own = memory.own_lines_holding(quote)
    return memory.trace(own[0])[0] if len(own) == 1 else ()


def check(answer: str, memory: MemorySection) -> tuple[list[str], list[str]]:
    sources: list[str] = []
    reasons: list[str] = []
    for recall in json.loads(answer).get("recalls", []):
        fact, quote = str(recall["fact"]), str(recall["quote"])
        tokens = resolve(memory, quote)
        if len(tokens) != 1:
            reasons.append(f"{fact!r}: quote names {len(tokens)} lines")
            continue
        line = next(line.text for line in memory.lines if line.citation.token() == tokens[0])
        values = [w for w in normal_words(fact).split() if any(c.isdigit() for c in w)]
        have = f" {normal_words(line)} "
        if not all(f" {v} " in have for v in values):
            reasons.append(f"{fact!r}: {values} not in {tokens[0]}")
            continue
        sources.append(tokens[0])
    return sources, reasons


def main(log: str, probes: str) -> None:
    memory = read_decisions(Path(log))[-1].input.memory
    for line in Path(probes).read_text(encoding="utf-8").splitlines():
        entry = json.loads(line)
        if entry["variant"] != "B":
            continue
        sources, reasons = check(entry["answer"], memory)
        both = "[#284]" in sources and "[#340]" in sources
        print(f"{entry['model']} B run {entry['run']} attempt {entry['attempt']}: sources {sources} both={both} {reasons}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
