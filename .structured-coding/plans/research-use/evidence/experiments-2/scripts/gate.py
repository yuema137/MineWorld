"""The degeneracy gate every LM outcome script calls before it computes anything (prereg block "Loop share",
red-team F4 and N1-N3, 2026-12-09).

require(record, labels) reads RECORD, a committed text file with one line `<sha256>  <degeneracy file path>`
(the path relative to the record's folder), as `shasum -a 256` prints it. It refuses (SystemExit) unless:
  - the degeneracy file exists and its SHA-256 equals the recorded one (N3: the hash comes from the committed
    record, never from the caller);
  - every row is LM-scoped and its bound is at most the pre-registered 0.10 (N2);
  - the label list is not empty, and every session label the outcome script is about to use has a row (N1: a missing session is refused, never
    read as "not degenerate").
It returns the set of those labels marked degenerate, which the outcome script excludes (with their paired seeds)
and reports.

From the command line: gate.py RECORD LABEL [LABEL ...]  -> prints the degenerate labels, or refuses.
"""
import hashlib
import sys
from pathlib import Path

PREREGISTERED_BOUND = 0.10


def require(record, labels):
    labels = list(labels)
    if not labels:
        raise SystemExit("gate: no session labels given; an outcome script must name the sessions it uses")
    record = Path(record)
    try:
        sha, _, rel = record.read_text(encoding="utf-8").strip().partition("  ")
    except OSError as error:
        raise SystemExit(f"gate: no record {record} ({error})") from None
    path = record.parent / rel.strip()
    try:
        data = path.read_bytes()
    except OSError as error:
        raise SystemExit(f"gate: no degeneracy file {path} ({error}); run loop_share.py --out first") from None
    actual = hashlib.sha256(data).hexdigest()
    if actual != sha.strip().lower():
        raise SystemExit(f"gate: {path} has sha256 {actual}, not the recorded {sha}; refused")
    lines = data.decode("utf-8").splitlines()
    if not lines or not lines[0].startswith("label\tscope\t"):
        raise SystemExit(f"gate: {path} is not a loop_share.py degeneracy file")
    columns = lines[0].split("\t")
    at = {name: i for i, name in enumerate(columns)}
    rows = {}
    for row in lines[1:]:
        cols = row.split("\t")
        if cols[at["scope"]] != "lm":
            raise SystemExit(f"gate: row {cols[0]} is a reference row; the gate needs LM-scoped rows")
        if float(cols[at["bound"]]) > PREREGISTERED_BOUND:
            raise SystemExit(f"gate: row {cols[0]} used bound {cols[at['bound']]} > {PREREGISTERED_BOUND}")
        rows[cols[0]] = cols[at["degenerate"]] == "yes"
    missing = [label for label in labels if label not in rows]
    if missing:
        raise SystemExit(f"gate: no degeneracy row for {', '.join(missing)}; refused")
    return {label for label in labels if rows[label]}


if __name__ == "__main__":
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    for label in sorted(require(sys.argv[1], sys.argv[2:])):
        print(label)
