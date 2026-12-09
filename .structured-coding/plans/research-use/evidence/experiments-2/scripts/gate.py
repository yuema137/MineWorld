"""The degeneracy gate every LM outcome script calls before it computes anything (prereg block "Loop share",
red-team F4, 2026-12-09).

require(degeneracy_tsv, recorded_sha256) refuses (SystemExit) unless the degeneracy file written by
`loop_share.py --out` exists and its SHA-256 equals the hash recorded in the committed record. It returns the set
of labels marked degenerate, which the outcome script excludes (with their paired seeds) and reports.

From the command line: gate.py DEGENERACY.tsv SHA256  -> prints the degenerate labels, or refuses.
"""
import hashlib
import sys


def require(path, recorded):
    try:
        with open(path, "rb") as handle:
            data = handle.read()
    except OSError as error:
        raise SystemExit(f"gate: no degeneracy file {path} ({error}); run loop_share.py --out first") from None
    actual = hashlib.sha256(data).hexdigest()
    if actual != recorded.strip().lower():
        raise SystemExit(f"gate: {path} has sha256 {actual}, not the recorded {recorded}; refused")
    lines = data.decode("utf-8").splitlines()
    if not lines or not lines[0].startswith("label\tscope\t"):
        raise SystemExit(f"gate: {path} is not a loop_share.py degeneracy file")
    degenerate = set()
    for row in lines[1:]:
        cols = row.split("\t")
        if cols[1] != "lm":
            raise SystemExit(f"gate: {path} row {cols[0]} is a reference row; the gate needs LM-scoped rows")
        if cols[-1] == "yes":
            degenerate.add(cols[0])
    return degenerate


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    for label in sorted(require(sys.argv[1], sys.argv[2])):
        print(label)
