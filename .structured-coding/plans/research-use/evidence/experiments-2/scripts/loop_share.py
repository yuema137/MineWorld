"""Loop share of a session's talk: the degeneracy check of every LM session (prereg block "Loop share", r2 after
red-team review 2026-12-09, `_reviews/prereg-loopshare-20261209.md` F1-F4).

Input: facts.tsv or facts.tsv.gz written by extract.py with --keep-text (columns: id, world seconds, event type,
visibility, payload `k=v|...|text=...`, text last). A file whose `spoke` facts carry no text is refused.

Definitions (per session; only `spoke` facts):
  scope           with --lm-speakers ID,ID,...: only lines whose speaker is one of those Person ids (the LM
                  seats); without it: every speaker, and the row is marked `reference` and never gates (F2).
  key             (speaker, listener). A line with no listener field is keyed (speaker, "-"), so place-audience
                  lines are judged among themselves.
  normal form     NFC, casefold, whitespace collapsed, punctuation removed (Unicode category P*), each digit
                  mapped to "#" (F1).
  repeat          a line whose normal form equals any of the speaker's last 3 lines to the same key (window 3,
                  so alternation A, B, A, B counts from the third line on) (F1). The exact-text variant uses the
                  raw text with the same window.
  norm_share      repeats (normal form) / lines in scope.  THE GATE.
  exact_share     repeats (exact text) / lines in scope.   Reported beside it.
  distinct_ratio  distinct normal forms / lines in scope.  A model-free third signal (F1).
  top_pair_share  lines of the busiest unordered pair / lines in scope.
  longest_run     the longest run of consecutive repeats (normal form) on one key; a non-repeat on that key
                  ends the run.
  ack_share       report only (red-team N5): the share of the normal-form repeats whose normal form has 1-2
                  words ("yes", "ok", "thanks alice"). It never enters the gate.
  degenerate      gate rows only: norm_share > BOUND (default 0.10, pre-registered; F3).

Usage:
  loop_share.py [--lm-speakers ID,ID,...] [--bound 0.10] [--out DEGENERACY.tsv] LABEL=FACTS [LABEL=FACTS ...]
With --out, the rows are also written to DEGENERACY.tsv and its SHA-256 is printed; that file is committed and
its hash recorded in a committed record file (`shasum -a 256 FILE > FILE.sha256`) before any outcome is computed (F4,
N3); outcome scripts call gate.require(record, labels) on it. --lm-speakers comes from lm_speakers.py (N4).
"""
import gzip
import hashlib
import string
import sys
import unicodedata
from collections import Counter, deque

WINDOW = 3
HEADER = ("label\tscope\tlines\tnorm_repeats\tnorm_share\texact_share\tdistinct_ratio\ttop_pair_share\t"
          "longest_run\tack_share\tbound\tdegenerate")


def normal(text):
    text = unicodedata.normalize("NFC", text).casefold()
    text = "".join(" " if unicodedata.category(ch).startswith("P") else ch for ch in text)
    text = "".join("#" if ch in string.digits or unicodedata.category(ch) == "Nd" else ch for ch in text)
    return " ".join(text.split())


def spoke_payloads(path):
    opener = gzip.open if path.endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 5 and parts[2] == "spoke":
                yield parts[4]


def fields(payload, path):
    head, sep, text = payload.partition("|text=")
    if not sep:
        if not payload.startswith("text="):
            raise SystemExit(f"{path}: spoke facts carry no text; re-extract with --keep-text")
        head, text = "", payload[len("text="):]
    out = dict(item.split("=", 1) for item in head.split("|") if "=" in item)
    return out.get("speaker", "-"), out.get("listener") or "-", text


def measure(path, speakers):
    recent_n, recent_x = {}, {}
    run = Counter()
    lines = rep_n = rep_x = longest = acks = 0
    forms = set()
    pairs = Counter()
    for payload in spoke_payloads(path):
        speaker, listener, text = fields(payload, path)
        if speakers is not None and speaker not in speakers:
            continue
        key = (speaker, listener)
        form = normal(text)
        lines += 1
        forms.add(form)
        pairs[tuple(sorted(key))] += 1
        window_n = recent_n.setdefault(key, deque(maxlen=WINDOW))
        window_x = recent_x.setdefault(key, deque(maxlen=WINDOW))
        if form in window_n:
            rep_n += 1
            acks += len(form.split()) <= 2
            run[key] += 1
            longest = max(longest, run[key])
        else:
            run[key] = 0
        if text in window_x:
            rep_x += 1
        window_n.append(form)
        window_x.append(text)
    share = (lambda k: k / lines if lines else 0.0)
    top = max(pairs.values()) / lines if lines else 0.0
    ack = acks / rep_n if rep_n else 0.0
    return lines, rep_n, share(rep_n), share(rep_x), share(len(forms)), top, longest, ack


def main(argv):
    speakers, bound, out, items = None, 0.10, None, []
    args = iter(argv)
    for arg in args:
        if arg == "--lm-speakers":
            speakers = set(next(args).split(","))
        elif arg == "--bound":
            bound = float(next(args))
        elif arg == "--out":
            out = next(args)
        elif "=" in arg:
            items.append(arg.split("=", 1))
        else:
            raise SystemExit(__doc__)
    if not items:
        raise SystemExit(__doc__)
    scope = "lm" if speakers is not None else "reference"
    rows = [HEADER]
    for label, path in items:
        lines, rep, norm_share, exact_share, distinct, top, longest, ack = measure(path, speakers)
        degenerate = ("yes" if norm_share > bound else "no") if scope == "lm" else "n/a"
        rows.append(f"{label}\t{scope}\t{lines}\t{rep}\t{norm_share:.3f}\t{exact_share:.3f}\t{distinct:.3f}\t"
                    f"{top:.3f}\t{longest}\t{ack:.3f}\t{bound:.2f}\t{degenerate}")
    text = "\n".join(rows) + "\n"
    sys.stdout.write(text)
    if out:
        with open(out, "w", encoding="utf-8") as handle:
            handle.write(text)
        print(f"sha256 {hashlib.sha256(text.encode('utf-8')).hexdigest()}  {out}")


if __name__ == "__main__":
    main(sys.argv[1:])
