"""RP-b1 §7.2: the invariance relation over `invariance.sh`'s lines.

For each model and kind: the mean count per run (3 days) at each pace with its standard error from the
seed-to-seed spread, and the pass condition |mean_p − mean_900| ≤ max(tolerance × mean_60, 2·SE) for p = 60 and
300, where SE is the standard error of the difference. The tolerance is 25 % for rule (operator ruling 2026-12-13:
the stateless residual masking bias is accepted and reported) and §7.2's 10 % for motivated. Usage: python3 invariance_summary.py LINES_FILE
"""

import math
import statistics
import sys
from collections import defaultdict


def main(path: str) -> int:
    counts: dict[tuple[str, str, int], list[int]] = defaultdict(list)
    for line in open(path, encoding="utf-8"):
        fields = line.split()
        if len(fields) < 4 or fields[0] not in ("rule", "motivated"):
            continue
        model, pace = fields[0], int(fields[1])
        for pair in fields[3:]:
            kind, value = pair.split("=")
            counts[(model, kind, pace)].append(int(value))
    failed = 0
    kinds = sorted({(model, kind) for model, kind, _ in counts})
    print(f"{'model':10} {'kind':24} {'60':>14} {'300':>14} {'900':>14}  relation")
    for model, kind in kinds:
        stats = {}
        for pace in (60, 300, 900):
            values = counts.get((model, kind, pace), [])
            if not values:
                continue
            mean = statistics.fmean(values)
            se = statistics.stdev(values) / math.sqrt(len(values)) if len(values) > 1 else 0.0
            stats[pace] = (mean, se)
        if not all(pace in stats for pace in (60, 300, 900)):
            continue
        verdicts = []
        for pace in (60, 300):
            mean, se = stats[pace]
            base, base_se = stats[900]
            tolerance = 0.25 if model == "rule" else 0.10
            bound = max(tolerance * stats[60][0], 2 * math.hypot(se, base_se))
            ok = abs(mean - base) <= bound
            failed += 0 if ok else 1
            verdicts.append(f"{pace}:{'PASS' if ok else 'FAIL'}")
        cells = " ".join(f"{stats[p][0]:8.1f}±{stats[p][1]:4.1f}" for p in (60, 300, 900))
        print(f"{model:10} {kind:24} {cells}  {' '.join(verdicts)}")
    print(f"failed relations: {failed}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
