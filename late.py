"""Whether a commit between two that move a town's first 30 days moves days 31 to 300 (scratch, never merged)."""
import subprocess, sys, importlib.util
from pathlib import Path
root = Path(sys.argv[1]); tool = sys.argv[2]
spec = importlib.util.spec_from_file_location("ci_parity", tool); cp = importlib.util.module_from_spec(spec); sys.modules["ci_parity"] = cp; spec.loader.exec_module(cp)
TOWNS = ["bodies-yard", "lakeside", "market-town", "social-cafe"]
def git(*a): return subprocess.run(["git", "-C", str(root), *a], check=True, capture_output=True, text=True).stdout
PAIRS = [("0adda02f8", "3c9a5d535"), ("ed429d7a5", "92ea967a3"), ("bf0ec80c5", "cc136fb04"), ("e2a54383c", "4824a74ab"), ("5b9cbc329", "b26b0adce"), ("d9ff80ae6", "83d5da726")]
def at(c):
    git("checkout", "-q", "--force", c)
    subprocess.run(["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"], cwd=root, check=True, capture_output=True)
    run = cp.Native(str(root / "target/release/mineworld"), root)
    return {t: cp.run_days(run, t, 300, "s", "l", [])["s"] for t in TOWNS}
for a, b in PAIRS:
    x, y = at(a), at(b)
    moved = [t for t in TOWNS if x[t] != y[t]]
    print(f"STRETCH {a}..{b}: " + (f"300 days differ in {', '.join(moved)}" if moved else "300 days equal in all four"), flush=True)
