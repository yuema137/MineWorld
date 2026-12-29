"""Runs exactly the named tests, and fails when a name matches nothing, or a test of it did not run and pass.  named.py [--collect]
named.py --must-miss NAME   passes only when NAME, and nothing else, is reported as matching nothing."""
import subprocess, sys, tempfile, xml.etree.ElementTree as X
from pathlib import Path
NAMES = [
    "tests/test_assignment.py::test_the_real_binary_decisions_output_is_read_as_the_assignment",
    "tests/test_controller_resilience.py::test_a_the_world_stays_valid_under_thirty_percent_garbage_and_five_percent_failure",
    "tests/test_controller_resilience.py::test_b_a_late_answer_after_the_visitor_walks_out_is_dropped_locally",
    "tests/test_recorded_facts.py::test_the_packs_still_write_the_shapes_that_are_recorded",
    "tests/test_scope_selection.py::test_a_stack_round_trips_through_the_real_reader_with_its_positions",
    "tests/test_supervised_process.py::test_closing_stdin_stops_a_supervised_process_mid_request_and_the_town_keeps_acting",
]
args = sys.argv[1:]; miss = args[1] if args[:1] == ["--must-miss"] else None; only = bool(miss) or "--collect" in args; names = NAMES + ([miss] if miss else []); home = Path(__file__).resolve().parent / "cognition" / "lm-controller"
run = lambda *a: subprocess.run([sys.executable, "-m", "pytest", *a], cwd=home, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace")
bad = []
for n in names:   # one at a time, so that a missing name cannot hide behind the others
    r = run("--collect-only", "-qq", n); hits = [l for l in r.stdout.splitlines() if l.replace("\\", "/").split("[")[0] == n]
    print(f"{len(hits)} test(s): {n}"); bad += [] if r.returncode == 0 and hits else [f"matches nothing: {n}"]
if not bad and not only:
    out = Path(tempfile.mkdtemp()) / "junit.xml"; r = run("-v", "-rA", "--junitxml", str(out), *names); print(r.stdout[-20000:])
    cases = list(X.parse(out).iter("testcase"))
    if r.returncode: bad.append(f"pytest ended with {r.returncode}")
    for n in names:
        file, test = n.split("::"); mine = [c for c in cases if c.get("name").split("[")[0] == test and Path(file).stem in c.get("classname")]
        ok = bool(mine) and not any(c.find(k) is not None for c in mine for k in ("failure", "error", "skipped")); print("PASS" if ok else "NOT PASSED", len(mine), n)
        if not ok: bad.append(f"did not run and pass: {n}")
if miss: print("the check reports", bad); sys.exit(bad != [f"matches nothing: {miss}"])
print("NAMED TESTS:", "FAIL" if bad else "PASS", *bad, sep="\n  "); sys.exit(bool(bad))
