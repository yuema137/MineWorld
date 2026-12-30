"""RP-a's goldens against main's (git show <ref>:path): what RP-a says must hold, checked on every summary."""

import re
import subprocess
import sys
from pathlib import Path

ref = sys.argv[1]
F = "tools/cli/tests/fixtures/"
FILES = [
    F + "decisions/social-cafe-seed-7-30-days.txt",
    F + "lakeside/doorways-only-30d-seed7.txt",
    F + "posture_life/lakeside-seed-7-3-days.txt",
    F + "posture_life/market-town-seed-7-3-days.txt",
    F + "posture_life/social-cafe-seed-7-3-days.txt",
    F + "pre-n2-market-town/run-seed-7-days-2.txt",
]


def read(text):
    counts, days = {}, 0
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        days += bool(re.match(r"day \d+ ", line))
        m = re.match(r"(consults|requests|facts|faults)\s+(.*?)\s*(\d+)$", line)
        if m:
            counts[(m[1], m[2])] = int(m[3])
    return counts, days


KIND_SHARE, KIND_NOISE = 0.10, 4.0
"""In a 30-day summary a request or fact kind moves by at most the larger of this share of its count before and
`KIND_NOISE` times the square root of the larger count (a count's own noise, were its events independent). So a kind counted 17 times
or more cannot vanish unseen. The 2- and 3-day summaries are printed, not judged."""
MEANT_TO_MOVE = {("requests", "walk-step accepted"), ("facts", "stopped-short")}
"""RP-a removes the first and lowers the second on purpose; each has its own check below."""


def stimuli(counts):
    """The lines and invitations of one summary."""
    return counts.get(("facts", "spoke"), 0) + counts.get(("facts", "invited"), 0)


SEATS = {"social-cafe": 11, "market-town": 11, "lakeside": 10}
"""How many seats each world consults: every one of them 96 times a day, on the 900 s lattice."""
ANSWERED = (0.93, 1.0)
"""Consults beyond the lattice, over lines and invitations. Each stimulus owes one reply consult, less the few that
share an instant or address nobody with a seat, so never more than 1. The six summaries read 0.956 to 0.976."""


TOWN_KINDS, TOWN_NOISE = (
    ("fell-asleep", "sold", "wage-due", "shift-started", "meal-ended"),
    2.0,
)
"""Neither 30-day summary has sleep, sales or wages, so these are judged in Market Town's 2- and 3-day ones: none
vanishes, and each stays within twice the square root of its larger count. Loose: the counts are 4 to 108."""


def town_kinds(old, new):
    """The town kinds that vanished or left their bound, and every one of them as `kind old -> new`."""
    far, seen = [], []
    for name in TOWN_KINDS:
        before, after = old.get(("facts", name), 0), new.get(("facts", name), 0)
        row = f"{name} {before} -> {after}"
        seen.append(row)
        if (
            min(before, after) == 0
            or abs(after - before) > TOWN_NOISE * max(before, after) ** 0.5
        ):
            far.append(row)
    return far, seen


def moved(old, new):
    """The kinds that moved by more than the bound above, as `kind old -> new`."""
    out = []
    for kind in sorted(set(old) | set(new)):
        before, after = old.get(kind, 0), new.get(kind, 0)
        if kind[0] not in ("requests", "facts") or kind in MEANT_TO_MOVE:
            continue
        noise = KIND_NOISE * max(before, after) ** 0.5
        if abs(after - before) > max(KIND_SHARE * before, noise):
            out.append(f"{' '.join(kind)} {before} -> {after}")
    return out


bad = 0
for path in FILES:
    old, old_days = read(
        subprocess.run(
            ["git", "show", f"{ref}:{path}"], capture_output=True, text=True, check=True
        ).stdout
    )
    new, new_days = read(Path(path).read_text(encoding="utf-8"))
    g = lambda c, *k: c.get(k, 0)
    walks = g(new, "facts", "walk-started") / g(old, "facts", "walk-started")
    saved = g(old, "requests", "walk-step accepted")
    # A line or an invitation brings its addressee one reply consult (`ARC-392`), so the consults expected after are
    # main's without the strides, plus the lines and invitations main did not have. `consult_counts.py` counts it from the saves.
    expected = g(old, "consults", "") - saved + stimuli(new) - stimuli(old)
    seats = next(n for world, n in SEATS.items() if world in path)
    beyond = (g(new, "consults", "") - seats * new_days * 96) / stimuli(new)
    checks = {
        "consults beyond the lattice are the reply consults": ANSWERED[0]
        <= beyond
        <= ANSWERED[1],
        "days equal": old_days == new_days > 0,
        "faults 0": g(new, "faults", "") == 0 and ("faults", "") in new,
        "walk-step: some before, none after": saved > 0
        and not any("walk-step" in k[1] for k in new),
        "consults fall by the walk-steps and follow the lines and invitations, within 5 %": abs(
            g(new, "consults", "") / expected - 1
        )
        < 0.05,
        "walks within 5 %": abs(walks - 1) < 0.05,
        "walks end once": g(new, "facts", "walk-started")
        - g(new, "facts", "walk-ended")
        in range(12),
        "stopped-short not above": g(new, "facts", "stopped-short")
        <= g(old, "facts", "stopped-short"),
    }
    far = moved(old, new)
    if new_days >= 30:
        checks["every kind within its bound"] = not far
    print(path.removeprefix(F))
    if "market-town" in path:
        out_of_bound, seen = town_kinds(old, new)
        checks[
            "sleep, sales, wages, shifts, meals within the town bound"
        ] = not out_of_bound
        print("  town kinds:", "; ".join(seen))
    print("  kinds beyond the bound:", far)
    print(f"  consults beyond the lattice per line or invitation: {beyond:.3f}")
    print(
        f"  consults expected {expected}, printed {g(new, 'consults', '')} ({g(new, 'consults', '') / expected - 1:+.1%})"
    )
    print(
        f"  consults {g(old, 'consults', '')} -> {g(new, 'consults', '')}; walk-step {saved} -> 0; walks x{walks:.3f}; "
        f"spoke {g(old, 'facts', 'spoke')} -> {g(new, 'facts', 'spoke')}; stopped-short {g(old, 'facts', 'stopped-short')} -> {g(new, 'facts', 'stopped-short')}"
    )
    print(
        "  gone:",
        sorted(k for k in old if k not in new),
        " new:",
        sorted(k for k in new if k not in old),
    )
    for name, held in checks.items():
        bad += not held
        print("  ", "PASS" if held else "FAIL", name)
sys.exit(bool(bad))
