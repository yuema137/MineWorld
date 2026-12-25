"""Which commits since the last re-recording move each town's 30-day save (scratch, never merged)."""
import subprocess, sys, tempfile, importlib.util
from pathlib import Path
root = Path(sys.argv[1]); tool = sys.argv[2]
spec = importlib.util.spec_from_file_location("ci_parity", tool); cp = importlib.util.module_from_spec(spec); sys.modules["ci_parity"] = cp; spec.loader.exec_module(cp)
TOWNS = ["bodies-yard", "lakeside", "market-town", "social-cafe"]
BASE = "0adda02f8"
def git(*a): return subprocess.run(["git", "-C", str(root), *a], check=True, capture_output=True, text=True).stdout
paths = "systems kernel contracts worlds persistence worldpack entities tools/cli authoring presentation Cargo.lock Cargo.toml rust-toolchain.toml".split()
END = sys.argv[3]
chain = [BASE] + git("log", "--first-parent", "--reverse", "--format=%h", f"{BASE}..{END}", "--", *paths).split()
print("chain", len(chain), flush=True)
before = {}
for c in chain:
    git("checkout", "-q", "--force", c)
    title = git("log", "-1", "--format=%s").strip()[:100]
    b = subprocess.run(["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"], cwd=root, capture_output=True, text=True)
    if b.returncode: print(f"STEP {c} BUILD FAILED {title}", b.stderr[-400:], flush=True); continue
    run = cp.Native(str(root / "target/release/mineworld"), root)
    if c == BASE:
        for t in TOWNS:
            got = cp.run_days(run, t, 300, "summary-300", "l", [])["summary-300"]
            text = (root / "scripts/baselines.txt").read_text()
            print(f"BASE {t} summary-300 {'equals' if got in text else 'DIFFERS FROM'} the committed one", flush=True)
    said = []
    for t in TOWNS:
        try:
            with tempfile.TemporaryDirectory() as d:
                e = cp.saved_run(run, t, 30, "summary", "line.", Path(d), "table", "manifest", [])
        except Exception as x:
            said.append(f"{t}: FAILED {str(x)[-200:]}"); continue
        old = before.get(t); before[t] = e
        if old is None: continue
        moved = []
        if old["summary"] != e["summary"]:
            keys = sorted(k for k in set(old) | set(e) if k.startswith("line.") and old.get(k) != e.get(k))
            moved.append(f"summary ({len(keys)} lines, first '{old.get(keys[0])}' -> '{e.get(keys[0])}')")
        for table in ("facts", "journal", "sealed"):
            f = lambda r: {k: v for k, v in r.items() if k.startswith("table." + table) or k == table}
            if f(old) != f(e): moved.append(table)
        if moved: said.append(f"{t}: " + ", ".join(moved))
    print(f"STEP {c} {title}\n   " + ("\n   ".join(said) or "nothing moved"), flush=True)
