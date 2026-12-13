"""T3 per-run measures (prereg-t3-vote.md §5). Standard library only.

Usage: python3.12 t3_analyse.py RUNS ARM [ARM ...]
Per run: ballot outcome; votes cast; yes share of cast votes excluding Grace (the advocate in the advocate arm,
excluded in every arm for comparability); late minutes per worker-shift (all shifts, and shifts starting at or
after day 0 10:00, the H3.4 window); shifts; deductions. Writes RUNS/ARM/t3.tsv and prints a per-arm summary
(mean and 95 % percentile bootstrap interval over seeds; 10 000 resamples, seed 20261206).
"""

import gzip
import os
import random
import sys

GRACE_KEY = "grace"
WINDOW_START = 25_200 + 3 * 3_600  # day 0 07:00 genesis + 3 h = 10:00, after the response ballot closes


def ids_of(run_dir):
    names = {}
    with open(os.path.join(run_dir, "people.tsv"), encoding="utf-8") as handle:
        for line in handle:
            pid, name = line.rstrip("\n").split("\t")
            names[pid] = name
    return names


def electorate_size(run_dir):
    """Non-Grace persons carrying the `resident` tag in the run's world (the persuasion ballot's electorate)."""
    with open(os.path.join(run_dir, "manifest.tsv"), encoding="utf-8") as handle:
        world = handle.readline().split("\t")[2]
    if not os.path.isabs(world):
        world = os.path.join("/Users/yuema137/mineworld-worktrees/exp-social-2", world)
    people = os.path.join(world, "people")
    count = 0
    for name in os.listdir(people):
        if name == f"{GRACE_KEY}.yaml":
            continue
        with open(os.path.join(people, name), encoding="utf-8") as handle:
            if "\n  - resident\n" in handle.read():
                count += 1
    return count


def run(run_dir):
    names = ids_of(run_dir)
    enacted = 0
    grace = next((pid for pid, name in names.items() if name.lower().startswith(GRACE_KEY)), None)
    outcome, yes, no, late_all, late_win, shifts, shifts_win, deductions = "none", 0, 0, 0, 0, 0, 0, 0
    with gzip.open(os.path.join(run_dir, "facts.tsv.gz"), "rt", encoding="utf-8") as handle:
        for line in handle:
            fid, at, kind, place, pairs = line.rstrip("\n").split("\t", 4)
            p = dict(item.partition("=")[::2] for item in pairs.split("|")) if pairs else {}
            if kind == "ballot-closed":
                outcome = p.get("outcome", "?")
            elif kind == "provision-enacted":
                enacted += 1
            elif kind == "voted" and p.get("voter") != grace:
                if p.get("choice") == "yes":
                    yes += 1
                else:
                    no += 1
            elif kind == "shift-started":
                shifts += 1
                if int(at) >= WINDOW_START:
                    shifts_win += 1
            elif kind == "late-for-shift":
                minutes = int(p.get("late_by", 0)) / 60
                late_all += minutes
                if int(p.get("shift", at)) >= WINDOW_START:
                    late_win += minutes
            elif kind == "wage-deduction-due":
                deductions += 1
    cast = yes + no
    electorate = electorate_size(run_dir)
    return {
        "outcome": outcome, "enacted": enacted, "votes": cast,
        "yes_share": yes / cast if cast else float("nan"),
        "turnout": cast / electorate if electorate else float("nan"),
        "yes_share_electorate": yes / electorate if electorate else float("nan"),
        "late_per_shift": late_all / shifts if shifts else float("nan"),
        "late_per_shift_window": late_win / shifts_win if shifts_win else float("nan"),
        "shifts": shifts, "deductions": deductions,
    }


def boot(values):
    values = [v for v in values if v == v]
    if not values:
        return float("nan"), float("nan"), float("nan")
    rng = random.Random(20261206)
    n = len(values)
    means = sorted(sum(rng.choice(values) for _ in range(n)) / n for _ in range(10_000))
    return sum(values) / n, means[250], means[9_749]


def main():
    runs = sys.argv[1]
    print("arm\truns\tP(passed)\tyes share (cast, non-Grace)\tturnout\tlate min/shift (window)\tdeductions\tenacted runs")
    for arm in sys.argv[2:]:
        rows = []
        arm_dir = os.path.join(runs, arm)
        for name in sorted(os.listdir(arm_dir)):
            path = os.path.join(arm_dir, name)
            if os.path.exists(os.path.join(path, "facts.tsv.gz")):
                rows.append((name, run(path)))
        with open(os.path.join(arm_dir, "t3.tsv"), "w", encoding="utf-8") as handle:
            keys = list(rows[0][1])
            handle.write("run\t" + "\t".join(keys) + "\n")
            for name, row in rows:
                handle.write(name + "\t" + "\t".join(str(row[k]) for k in keys) + "\n")
        passed = boot([1.0 if r["outcome"] == "passed" else 0.0 for _, r in rows])
        share = boot([r["yes_share"] for _, r in rows])
        late = boot([r["late_per_shift_window"] for _, r in rows])
        ded = boot([float(r["deductions"]) for _, r in rows])
        turnout = boot([r["turnout"] for _, r in rows])
        enacted_runs = sum(1 for _, r in rows if r["enacted"])
        fmt = lambda t: f"{t[0]:.3f} [{t[1]:.3f}, {t[2]:.3f}]"
        print(f"{arm}\t{len(rows)}\t{fmt(passed)}\t{fmt(share)}\t{fmt(turnout)}\t{fmt(late)}\t{fmt(ded)}\t{enacted_runs}/{len(rows)}")


if __name__ == "__main__":
    main()
