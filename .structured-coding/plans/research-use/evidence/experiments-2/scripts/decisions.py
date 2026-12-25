"""The cost-control and handback table of a session's LM seats (`ENGINEERING_RULES.md` §23.2 (d); MC-0,
`pr-mc0-fallback-tagging.md` §2 item 3): per seat and world day, the consults and how each ended, from every decision
log, rotated files included (`*.decisions.jsonl*`; diagnosis-mixed-loops.md §5.1 found a report that missed them).

Columns: seat, day (from the world's 07:00 start, as facts_lib), consults, lm (the model's own decisions, `chose`
included), then the handbacks by fallback class: budget, content, disconnected, stale. A `total` row per session gives
consults, budget refusals and their share.

Usage: decisions.py LABEL=SESSION ...
"""
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from drivers import consult_at, controller_of_record, decisions
from facts_lib import day_of

CLASSES = ("budget", "content", "disconnected", "stale")


def table(session):
    """{(seat, day): Counter of controllers}, over every decision record of the session."""
    out = defaultdict(Counter)
    for row in decisions(session):
        at = consult_at(row)
        out[(row["seat"], day_of(at) if at is not None else -1)][controller_of_record(row)] += 1
    return out


def main(argv):
    items = [arg.split("=", 1) for arg in argv if "=" in arg]
    if not items or len(items) != len(argv):
        raise SystemExit(__doc__)
    print("label\tseat\tday\tconsults\tlm\t" + "\t".join(CLASSES))
    totals = []
    for label, session in items:
        rows = table(session)
        whole = Counter()
        for (seat, day), counts in sorted(rows.items()):
            whole.update(counts)
            n = sum(counts.values())
            print(f"{label}\t{seat}\t{day}\t{n}\t{counts['lm']}\t"
                  + "\t".join(str(counts[f"fallback:{c}"]) for c in CLASSES))
        totals.append((label, whole))
    print("label\ttotal\tconsults\tbudget\tbudget_share\thandbacks")
    for label, whole in totals:
        n = sum(whole.values())
        budget = whole["fallback:budget"]
        handbacks = sum(whole[f"fallback:{c}"] for c in CLASSES)
        print(f"{label}\ttotal\t{n}\t{budget}\t{budget / n if n else 0:.3f}\t{handbacks}")


if __name__ == "__main__":
    main(sys.argv[1:])
