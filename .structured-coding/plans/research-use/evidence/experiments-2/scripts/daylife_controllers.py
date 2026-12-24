#!/usr/bin/env python3
"""The normal-life check with who decided beside it (MC-0, `pr-mc0-fallback-tagging.md` §9, 2026-12-22 correction).

`daylife.py` is the pre-registered check and is frozen by its SHA-256 (`pr-lm-daily-life.md`), so it is not edited:
this script runs it unchanged and appends one column to what it writes. Every number, flag and verdict is the frozen
check's own.

Usage: daylife_controllers.py <daylife.py's arguments, as they are>
  stdout        each summary row gains `controllers`, the session's consults by controller
  --rows FILE   each row gains `controller`, the person-day's (`lm=N;fallback:budget=M;...`), so a person-day the
                fallback drove is visible beside its flags

The counts are drivers.py's over every decision log, rotated files included, of the session directory FACTS lies in. A
person with no decision record (not an LM seat) shows `-`.
"""
import contextlib
import io
import sys
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import daylife
from drivers import UNKNOWN, Drivers, consult_at, controller_of_record


def consults_by_day(session):
    """{(person id, day): Counter of consult controllers} over the session's decision logs (drivers.py)."""
    drivers = Drivers(session)
    out = defaultdict(Counter)
    for row in drivers.records:
        at, person = consult_at(row), drivers.person_of_seat.get(row["seat"])
        if at is not None and person is not None:
            out[(person, (at - daylife.BEGIN) // daylife.DAY)][controller_of_record(row)] += 1
    # A person-day up to the first record its rotated logs kept is (partly) unknown: marked, never counted as lm.
    for person, at in drivers.covered_from.items():
        for day in range((at - daylife.BEGIN) // daylife.DAY + 1):
            out[(person, day)][UNKNOWN] = 1
    return out


def listed(counts):
    return ";".join(f"{k}={v}" for k, v in sorted(counts.items())) if counts else "-"


def frozen(argv):
    """(summary lines, row lines) of the frozen check for `argv`, which names no `--rows`."""
    with tempfile.TemporaryDirectory() as folder:
        rows, said = Path(folder) / "rows.tsv", io.StringIO()
        with contextlib.redirect_stdout(said):
            daylife.main([*argv, "--rows", str(rows)])
        return said.getvalue().splitlines(), rows.read_text(encoding="utf-8").splitlines()


def main(argv):
    argv, rows_out = list(argv), None
    if "--rows" in argv:
        at = argv.index("--rows")
        if at + 1 == len(argv):
            raise SystemExit(__doc__)
        rows_out = argv[at + 1]
        del argv[at:at + 2]
    items = [arg.split("=", 1) for arg in argv if "=" in arg]
    if len({label for label, _ in items}) != len(items):
        raise SystemExit("two sessions have one label: their rows could not be told apart")
    summary, rows = frozen(argv)
    by_day = {label: consults_by_day(Path(path).parent) for label, path in items}
    print(summary[0] + "\tcontrollers")
    for line, (label, _) in zip(summary[1:], items):
        print(f"{line}\t{listed(sum(by_day[label].values(), Counter()))}")
    if rows_out:
        detail = [rows[0] + "\tcontroller"]
        for line in rows[1:]:
            label, person, day = line.split("\t", 3)[:3]
            detail.append(f"{line}\t{listed(by_day[label].get((person, int(day))))}")
        Path(rows_out).write_text("\n".join(detail) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1:])
