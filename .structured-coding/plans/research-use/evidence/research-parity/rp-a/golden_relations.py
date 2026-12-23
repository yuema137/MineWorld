"""RP-a's goldens against main's (git show <ref>:path): what RP-a says must hold, checked on every summary."""

import re
import subprocess
import sys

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
    counts, days, faults = {}, 0, None
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        days += bool(re.match(r"day \d+ ", line))
        m = re.match(r"(consults|requests|facts|faults)\s+(.*?)\s*(\d+)$", line)
        if m:
            counts[(m[1], m[2])] = int(m[3])
    return counts, days


bad = 0
for path in FILES:
    old, old_days = read(
        subprocess.run(
            ["git", "show", f"{ref}:{path}"], capture_output=True, text=True, check=True
        ).stdout
    )
    new, new_days = read(open(path, encoding="utf-8").read())
    g = lambda c, *k: c.get(k, 0)
    walks = g(new, "facts", "walk-started") / g(old, "facts", "walk-started")
    saved = g(old, "requests", "walk-step accepted")
    checks = {
        "days equal": old_days == new_days > 0,
        "faults 0": g(new, "faults", "") == 0 and ("faults", "") in new,
        "walk-step: some before, none after": saved > 0
        and not any("walk-step" in k[1] for k in new),
        "consults fall by the walk-steps, within 5 %": abs(
            (g(old, "consults", "") - saved) / g(new, "consults", "") - 1
        )
        < 0.05,
        "walks within 5 %": abs(walks - 1) < 0.05,
        "walks end once": g(new, "facts", "walk-started")
        - g(new, "facts", "walk-ended")
        in range(0, 12),
        "stopped-short not above": g(new, "facts", "stopped-short")
        <= g(old, "facts", "stopped-short"),
    }
    print(path.removeprefix(F))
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
