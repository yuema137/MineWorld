"""LDL's hand mutants (pr-lm-daily-life §10, r4): each replaces one exact source text, runs the named tests, and must
turn them red. Run from a scratch worktree of the head under test, never the implementation worktree:

    python3 mutants.py WORKTREE OUT.tsv

Each mutant is restored with `git checkout -- <file>` before the next. A mutant whose text is not found is reported
INVALID (the mutant no longer applies), never as caught.
"""

import os
import subprocess
import sys
from pathlib import Path

BINARY = "/Users/yuema137/mineworld-worktrees/impl-ldl/target/debug/mineworld"
"""The head's debug build, used by the real-binary mutant (M7); the scratch worktree has no target/."""
PKG = "cognition/lm-controller"
SRC = f"{PKG}/src/mineworld_cognition"
UNIT = ["tests/test_daily_triggers.py", "tests/test_daily_seat.py", "tests/test_daily_render.py"]
MUTANTS = [
    ("M1", f"{SRC}/controller/situation.py",
     'labels[home] = MY_HOME if named is None else f"{named} ({MY_HOME})"',
     "labels[home] = names.place(home)", ["tests/test_daily_render.py"]),
    ("M2", f"{SRC}/controller/situation.py",
     "a.action_type == SLEEP and a.available for a in observation.affordances",
     "False for a in observation.affordances", ["tests/test_daily_render.py"]),
    ("M4", f"{SRC}/controller/daily.py",
     "return period_s > 0 and last_consult_at is not None and now - last_consult_at >= period_s",
     "return period_s > 0 and last_consult_at is not None", ["tests/test_daily_triggers.py"]),
    ("M5", f"{SRC}/controller/daily.py",
     "if awake and rhythm_due(", "if rhythm_due(", ["tests/test_daily_triggers.py"]),
    ("M6", f"{SRC}/controller/daily.py",
     'return current.model_copy(update={"last_consult_at": at})', "return current", UNIT),
    ("M7", f"{SRC}/controller/lockstep.py",
     "        self._daily = state.daily\n", "",
     ["tests/test_lockstep_run.py::test_two_days_then_one_equals_three_with_the_home_resumed"]),
    ("M8", f"{SRC}/controller/lockstep.py",
     'if trigger.kind == "arrived" and asleep:', 'if trigger.kind == "arrived" and False:',
     ["tests/test_daily_seat.py"]),
    ("M8b", f"{SRC}/controller/lockstep.py",
     "            self._asleep_dropped += self._greetings.drop_waiting()\n", "            pass\n",
     ["tests/test_daily_seat.py"]),
    ("M9", f"{SRC}/controller/lockstep.py",
     "                self._daily = daily.armed(self._daily, request)\n            return answer",
     "            self._daily = daily.armed(self._daily, request)\n            return answer",
     ["tests/test_daily_seat.py"]),
    ("M10", f"{SRC}/config.py", "    think_every_minutes: Annotated[int, Field(ge=0, le=240)] = Field(\n        default=60,",
     "    think_every_minutes: Annotated[int, Field(ge=0, le=240)] = Field(\n        default=45,",
     ["tests/test_daily_triggers.py", "tests/test_reference.py"]),
    ("M11", f"{SRC}/controller/daily.py",
     "last_consult_at=situation.at - phase_s(seat, period),",
     "last_consult_at=situation.at,", ["tests/test_daily_triggers.py"]),
    ("M12", f"{SRC}/controller/triggers.py",
     'if kept.kind == "spoken_to" and (', 'if False and kept.kind == "spoken_to" and (',
     ["tests/test_daily_triggers.py"]),
    ("M13", f"{SRC}/controller/triggers.py",
     'if kept.kind in ("upcoming", "feeling") and trigger.kind in DAILY_KINDS:',
     'if kept.kind in ("feeling",) and trigger.kind in DAILY_KINDS:', ["tests/test_daily_triggers.py"]),
    ("M15", f"{SRC}/controller/triggers.py",
     'if kept.kind in ("upcoming", "feeling") and trigger.kind in DAILY_KINDS:',
     'if kept.kind in ("upcoming",) and trigger.kind in DAILY_KINDS:', ["tests/test_daily_triggers.py"]),
    ("M14", f"{PKG}/tests/test_lockstep_daily_life.py",
     'and line["record"]["outcome"] == "acted"\n        and acted(line)',
     'and acted(line)', ["tests/test_lockstep_daily_life.py::test_a_sleep_rule_decided_after_a_fallback_is_never_an_lm_sleep"]),
    # r5 (operator 2026-12-13): my own agenda part beginning, and the interim rhythm that can be off.
    ("M16", f"{SRC}/controller/daily.py", "        if awake:\n            where =", "        if False:\n            where =",
     ["tests/test_daily_triggers.py"]),
    ("M17", f"{SRC}/controller/daily.py", "        if awake:\n            where =", "        if True:\n            where =",
     ["tests/test_daily_triggers.py"]),
    ("M18", f"{SRC}/controller/daily.py", "return period_s > 0 and last_consult_at", "return last_consult_at",
     ["tests/test_daily_triggers.py"]),
    ("M19", f"{SRC}/controller/daily.py", "            part_since=None if part is None else part.since,\n", "",
     ["tests/test_daily_triggers.py"]),
]


def main(worktree: Path, out: Path) -> None:
    rows = ["mutant\tfile\tresult\ttests\tsummary"]
    for name, rel, old, new, tests in MUTANTS:
        path = worktree / rel
        text = path.read_text(encoding="utf-8")
        if text.count(old) != 1:
            rows.append(f"{name}\t{rel}\tINVALID\t{' '.join(tests)}\ttext found {text.count(old)} times")
            continue
        path.write_text(text.replace(old, new), encoding="utf-8")
        try:
            done = subprocess.run(
                ["uv", "run", "--locked", "pytest", *tests, "-q", "-p", "no:cacheprovider", "-x"],
                cwd=worktree / PKG, capture_output=True, text=True, timeout=1800,
                env={**os.environ, "MINEWORLD_BIN": BINARY},
            )
            last = (done.stdout.strip().splitlines() or ["?"])[-1]
            result = "CAUGHT" if done.returncode != 0 else "SURVIVED"
        finally:
            subprocess.run(["git", "checkout", "--", rel], cwd=worktree, check=True)
        rows.append(f"{name}\t{rel}\t{result}\t{' '.join(tests)}\t{last}")
        print(rows[-1], flush=True)
    out.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
