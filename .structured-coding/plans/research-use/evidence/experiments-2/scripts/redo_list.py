"""Phase-1 runs to redo, written as a sweep list (lines of list-phase1.txt), after moving their run dirs aside.

Usage: python3.12 redo_list.py RUNS LIST OUT_LIST QUARANTINE_DIR
A run is redone when:
  - its manifest was written between 15:07:00 and 15:13:30 PST on 2026-12-07, when a duplicate sweep ran the same
    list (both processes may have written the same run directory and save); or
  - it is a T3 run whose extract predates the governance facts being added to extract.py's keep list (15:09:22),
    i.e. facts.tsv.gz lacks every governance fact type while counts.tsv shows some.
Affected run dirs are moved (not deleted) into QUARANTINE_DIR so they can be inspected.
"""

import gzip
import os
import shutil
import sys
import time

WINDOW = (time.mktime((2026, 12, 7, 15, 7, 0, 0, 0, -1)), time.mktime((2026, 12, 7, 15, 13, 30, 0, 0, -1)))
GOV = ("voted", "ballot-closed", "provision-enacted", "provision-applied")


def stale_governance(run_dir):
    counts = {}
    with open(os.path.join(run_dir, "counts.tsv"), encoding="utf-8") as handle:
        for line in handle:
            kind, n = line.rstrip("\n").split("\t")
            counts[kind] = int(n)
    if not any(counts.get(k) for k in GOV):
        return False
    with gzip.open(os.path.join(run_dir, "facts.tsv.gz"), "rt", encoding="utf-8") as handle:
        for line in handle:
            if line.split("\t", 3)[2] in GOV:
                return False
    return True


def main():
    runs, listing, out, quarantine = sys.argv[1:5]
    os.makedirs(quarantine, exist_ok=True)
    wanted = {}
    with open(listing, encoding="utf-8") as handle:
        for line in handle:
            arm, seed, days = line.split()[:3]
            wanted[(arm, f"s{seed}-d{days}")] = line
    redo = []
    for (arm, run), line in wanted.items():
        run_dir = os.path.join(runs, arm, run)
        manifest = os.path.join(run_dir, "manifest.tsv")
        if not os.path.exists(manifest):
            if os.path.exists(run_dir):
                shutil.move(run_dir, os.path.join(quarantine, f"{arm}__{run}__incomplete"))
            redo.append(line)
            continue
        mtime = os.path.getmtime(manifest)
        reason = None
        if WINDOW[0] <= mtime <= WINDOW[1]:
            reason = "duplicate-window"
        elif not os.path.exists(os.path.join(run_dir, "counts.tsv")) or not os.path.exists(os.path.join(run_dir, "facts.tsv.gz")):
            reason = "extract-failed"
        elif arm.startswith("t3-") and stale_governance(run_dir):
            reason = "no-governance-facts"
        if reason:
            shutil.move(run_dir, os.path.join(quarantine, f"{arm}__{run}__{reason}"))
            redo.append(line)
    with open(out, "w", encoding="utf-8") as handle:
        handle.writelines(redo)
    print(f"{len(redo)} runs to redo")


if __name__ == "__main__":
    main()
