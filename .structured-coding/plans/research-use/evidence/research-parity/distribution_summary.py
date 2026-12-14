"""Red team A-2: per-kind counts at 900 s, seeds 1-5, base (independent draws) against A (the joint roll).

Pass: |mean_A − mean_base| ≤ 3·SE of the difference, SE from the seed-to-seed spread.
Usage: python3 distribution_summary.py LINES_FILE   (lines of `distribution.sh`: "base|a 900 seed kind=n …")
"""

import math
import statistics
import sys
from collections import defaultdict


def main(path: str) -> int:
    counts: dict[tuple[str, str], list[int]] = defaultdict(list)
    for line in open(path, encoding="utf-8"):
        fields = line.split()
        if len(fields) < 4 or fields[0] not in ("base", "a"):
            continue
        for pair in fields[3:]:
            kind, value = pair.split("=")
            counts[(fields[0], kind)].append(int(value))
    failed = 0
    for kind in sorted({kind for _, kind in counts}):
        base, joint = counts[("base", kind)], counts[("a", kind)]
        mb, ma = statistics.fmean(base), statistics.fmean(joint)
        se = math.hypot(statistics.stdev(base), statistics.stdev(joint)) / math.sqrt(len(base))
        ok = abs(ma - mb) <= 3 * se
        failed += 0 if ok else 1
        print(f"{kind:24} base {mb:8.1f}  A {ma:8.1f}  diff {ma - mb:+7.1f}  3SE {3 * se:6.1f}  {'PASS' if ok else 'FAIL'}")
    print(f"failed: {failed}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
