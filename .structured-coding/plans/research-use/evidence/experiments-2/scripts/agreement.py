"""Inter-coder agreement for the talk codebook (codebook-talk.md §3).

Usage: agreement.py CODES_X.tsv CODES_Y.tsv [LABEL_X LABEL_Y]
Codes files: TSV with a header; columns unit, primary, secondary (comma-separated), stance (a human sample file
from code_prepare.py sample, once filled in, has those columns at its end and is read by name).
Prints Cohen's kappa on the primary code over the units both files code, then per-code kappa on presence
(primary or secondary), flagged against the thresholds fixed in the codebook: primary >= 0.60 required;
per-code presence < 0.40 is unreliable.
"""
import sys
from collections import Counter


def read(path):
    out = {}
    with open(path, encoding="utf-8") as handle:
        header = handle.readline().rstrip("\n").split("\t")
        at = {name: i for i, name in enumerate(header)}
        for line in handle:
            cols = line.rstrip("\n").split("\t")
            primary = cols[at["primary"]].strip()
            if not primary:
                continue
            secondary = {c.strip() for c in cols[at["secondary"]].split(",") if c.strip()} if "secondary" in at else set()
            out[int(cols[at["unit"]])] = (primary, secondary | {primary})
    return out


def kappa(pairs):
    n = len(pairs)
    if n == 0:
        return float("nan")
    observed = sum(a == b for a, b in pairs) / n
    ca, cb = Counter(a for a, _ in pairs), Counter(b for _, b in pairs)
    expected = sum(ca[k] * cb[k] for k in set(ca) | set(cb)) / (n * n)
    return 1.0 if expected == 1 else (observed - expected) / (1 - expected)


def main(x_path, y_path, lx="X", ly="Y"):
    x, y = read(x_path), read(y_path)
    units = sorted(set(x) & set(y))
    k = kappa([(x[u][0], y[u][0]) for u in units])
    print(f"units both coded\t{len(units)}")
    print(f"primary kappa {lx} vs {ly}\t{k:.3f}\t{'ok' if k >= 0.60 else 'BELOW 0.60: distributions not reported'}")
    codes = sorted({c for u in units for c in x[u][1] | y[u][1]})
    print("code\tpresent_x\tpresent_y\tkappa\tstatus")
    for code in codes:
        pairs = [(code in x[u][1], code in y[u][1]) for u in units]
        kc = kappa(pairs)
        status = "unreliable" if kc != kc or kc < 0.40 else "ok"
        print(f"{code}\t{sum(a for a, _ in pairs)}\t{sum(b for _, b in pairs)}\t{kc:.3f}\t{status}")


if __name__ == "__main__":
    if len(sys.argv) not in (3, 5):
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
