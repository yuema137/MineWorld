"""What people talk about with acquaintances versus strangers (codebook-talk.md §4).

Usage: content_by_tie.py UNITS_JSONL CODES_TSV [--speakers NAME,...]
  UNITS_JSONL from code_prepare.py units (carries the script-assigned tie class); CODES_TSV from coder A.
  --speakers: only lines of these speakers (display names), e.g. the LM people.
Prints, per tie class: the number of units, then the share of units whose primary code is each code, and the share
in which each code is present (primary or secondary). Cells with fewer than 20 units are marked "(n<20)".
"""
import json
import sys
from collections import Counter, defaultdict


def main(units_path, codes_path, speakers=None):
    tie, speaker = {}, {}
    with open(units_path, encoding="utf-8") as handle:
        for line in handle:
            u = json.loads(line)
            tie[u["unit"]], speaker[u["unit"]] = u["tie"], u["speaker"]
    primary, present = defaultdict(Counter), defaultdict(Counter)
    n = Counter()
    codes = set()
    with open(codes_path, encoding="utf-8") as handle:
        handle.readline()
        for line in handle:
            cols = line.rstrip("\n").split("\t")
            unit = int(cols[0])
            if unit not in tie or (speakers and speaker[unit] not in speakers):
                continue
            cls, p = tie[unit], cols[1]
            secondary = {c for c in (cols[2].split(",") if len(cols) > 2 else []) if c}
            n[cls] += 1
            primary[cls][p] += 1
            for c in secondary | {p}:
                present[cls][c] += 1
            codes |= secondary | {p}
    classes = sorted(n, key=lambda c: (c != "stranger", c))
    print("measure\tcode\t" + "\t".join(f"{c} (n={n[c]}{'<20' if n[c] < 20 else ''})" for c in classes))
    for code in sorted(codes):
        print("primary\t" + code + "\t" + "\t".join(f"{primary[c][code] / n[c]:.2f}" for c in classes))
    for code in sorted(codes):
        print("present\t" + code + "\t" + "\t".join(f"{present[c][code] / n[c]:.2f}" for c in classes))


if __name__ == "__main__":
    args = sys.argv[1:]
    speakers = None
    if "--speakers" in args:
        i = args.index("--speakers")
        speakers = set(args[i + 1].split(","))
        args = args[:i] + args[i + 2:]
    if len(args) != 2:
        raise SystemExit(__doc__)
    main(args[0], args[1], speakers)
