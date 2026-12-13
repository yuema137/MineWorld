"""Checks of gate.require (loop-share block). Run: python3 -I test_gate.py  (exit 0 = every check passed).

Builds a scratch degeneracy file and record in a temporary folder, then checks that the gate refuses an empty label
list, a missing label, a loosened bound and a swapped hash, and returns the degenerate labels otherwise.
"""
import hashlib
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gate  # noqa: E402

HEADER = ("label\tscope\tlines\tnorm_repeats\tnorm_share\texact_share\tdistinct_ratio\ttop_pair_share\t"
          "longest_run\tack_share\tbound\tdegenerate")


def write(folder, rows, recorded=None):
    data = (HEADER + "\n" + "".join(r + "\n" for r in rows)).encode("utf-8")
    (folder / "d.tsv").write_bytes(data)
    sha = recorded or hashlib.sha256(data).hexdigest()
    (folder / "d.tsv.sha256").write_text(f"{sha}  d.tsv\n", encoding="utf-8")
    return folder / "d.tsv.sha256"


def refuses(record, labels, why):
    try:
        gate.require(record, labels)
    except SystemExit as stop:
        assert why in str(stop), (why, str(stop))
        return
    raise AssertionError(f"accepted, expected a refusal containing {why!r}")


def main():
    ok = "s1\tlm\t10\t0\t0.000\t0.000\t1.000\t0.500\t0\t0.000\t0.10\tno"
    bad = "s2\tlm\t10\t5\t0.500\t0.500\t0.500\t0.500\t4\t0.000\t0.10\tyes"
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        record = write(folder, [ok, bad])
        refuses(record, [], "no session labels")
        refuses(record, ["s1", "s3"], "no degeneracy row for s3")
        assert gate.require(record, ["s1", "s2"]) == {"s2"}
        loose = write(folder, [ok.replace("\t0.10\t", "\t0.50\t")])
        refuses(loose, ["s1"], "bound")
        swapped = write(folder, [ok], recorded="0" * 64)
        refuses(swapped, ["s1"], "not the recorded")
    print("test_gate: every check passed")


if __name__ == "__main__":
    main()
