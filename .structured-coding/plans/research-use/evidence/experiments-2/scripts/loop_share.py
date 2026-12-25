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
  conversation    the window holds lines of the current conversation only (operator ruling 2026-12-12: a
                  re-greeting in a later conversation is not a repeat). A conversation-started or
                  conversation-ended fact for the pair (CC-a, conversation v7) empties both speakers' windows and
                  ends their runs; facts are taken in id order. A file with no such facts, and any line with no
                  listener, falls back to 300 s of silence in the pair (conversation's default `gap`).
  norm_share      repeats (normal form) / lines in scope.  THE GATE.
  exact_share     repeats (exact text) / lines in scope.   Reported beside it.
  distinct_ratio  distinct normal forms / lines in scope.  A model-free third signal (F1).
  top_pair_share  lines of the busiest unordered pair / lines in scope.
  longest_run     the longest run of consecutive repeats (normal form) on one key; a non-repeat on that key
                  ends the run.
  ack_share       report only (red-team N5): the share of the normal-form repeats whose normal form has 1-2
                  words ("yes", "ok", "thanks alice"). It never enters the gate.
  degenerate      gate rows only: norm_share > BOUND (default 0.10, pre-registered; F3).
  model rows      with --controllers (MC-0; diagnosis-mixed-loops.md §5.3): beside each gate row, a row labelled
                  LABEL:model, scope `lm-model`, counting only the lines in scope whose controller is `lm`
                  (drivers.py, from the session directory FACTS lies in): lines a fallback spoke on an LM seat
                  still fill the windows but are not counted. Reported, never a gate (degenerate `n/a`).

Usage:
  loop_share.py [--lm-speakers ID,ID,...] [--controllers] [--bound 0.10] [--out DEGENERACY.tsv] LABEL=FACTS ...
With --out, the rows are also written to DEGENERACY.tsv and its SHA-256 is printed; that file is committed and
its hash recorded in a committed record file (`shasum -a 256 FILE > FILE.sha256`) before any outcome is computed (F4,
N3); outcome scripts call gate.require(record, labels) on it. --lm-speakers comes from lm_speakers.py (N4).
"""
import gzip
import hashlib
import string
import sys
import unicodedata
from pathlib import Path
from collections import Counter, deque

WINDOW = 3
HEADER = ("label\tscope\tlines\tnorm_repeats\tnorm_share\texact_share\tdistinct_ratio\ttop_pair_share\t"
          "longest_run\tack_share\tbound\tdegenerate")


def normal(text):
    text = unicodedata.normalize("NFC", text).casefold()
    text = "".join(" " if unicodedata.category(ch).startswith("P") else ch for ch in text)
    text = "".join("#" if ch in string.digits or unicodedata.category(ch) == "Nd" else ch for ch in text)
    return " ".join(text.split())


def fields(payload, path):
    head, sep, text = payload.partition("|text=")
    if not sep:
        if not payload.startswith("text="):
            raise SystemExit(f"{path}: spoke facts carry no text; re-extract with --keep-text")
        head, text = "", payload[len("text="):]
    out = dict(item.split("=", 1) for item in head.split("|") if "=" in item)
    return out.get("speaker", "-"), out.get("listener") or "-", text


SILENCE_S = 300
"""The fallback conversation boundary: conversation's default `gap` (300 s of silence), used only for a file
that carries no conversation-started / conversation-ended facts, and for lines with no listener."""


def rows(path):
    opener = gzip.open if path.endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8") as handle:
        out = []
        for line in handle:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 5 and parts[2] in ("spoke", "conversation-started", "conversation-ended"):
                out.append((int(parts[0]), int(parts[1]), parts[2], parts[4]))
    out.sort()
    return out


def pair_of(payload):
    head = payload.partition("|text=")[0]
    out = dict(item.split("=", 1) for item in head.split("|") if "=" in item)
    return frozenset((out.get("speaker", "-"), out.get("listener") or "-"))


def measure(path, speakers, counted=None):
    """Repeats are judged within one conversation (operator ruling 2026-12-12): a conversation-started or
    conversation-ended fact for the pair empties both speakers' windows; without such facts, more than SILENCE_S
    of silence in the pair does. With `counted` (fact id, at, speaker -> bool), only lines it admits are counted;
    every line still fills the windows."""
    facts = rows(path)
    bounded = any(kind != "spoke" for _, _, kind, _ in facts)
    recent_n, recent_x, last_at = {}, {}, {}
    run = Counter()
    lines = rep_n = rep_x = longest = acks = 0
    forms = set()
    pairs = Counter()

    def reset(pair):
        for key in list(recent_n):
            if frozenset(key) == pair:
                recent_n[key].clear()
                recent_x[key].clear()
                run[key] = 0

    for fid, at, kind, payload in facts:
        if kind != "spoke":
            reset(pair_of(payload))
            continue
        speaker, listener, text = fields(payload, path)
        pair = frozenset((speaker, listener))
        if (not bounded or listener == "-") and pair in last_at and at - last_at[pair] > SILENCE_S:
            reset(pair)
        last_at[pair] = at
        key = (speaker, listener)
        window_n = recent_n.setdefault(key, deque(maxlen=WINDOW))
        window_x = recent_x.setdefault(key, deque(maxlen=WINDOW))
        form = normal(text)
        if (speakers is None or speaker in speakers) and (counted is None or counted(fid, at, speaker)):
            lines += 1
            forms.add(form)
            pairs[tuple(sorted(key))] += 1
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
    speakers, bound, out, items, controllers = None, 0.10, None, [], False
    args = iter(argv)
    for arg in args:
        if arg == "--lm-speakers":
            speakers = set(next(args).split(","))
        elif arg == "--controllers":
            controllers = True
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
    notes = []
    rows = [HEADER]
    for label, path in items:
        lines, rep, norm_share, exact_share, distinct, top, longest, ack = measure(path, speakers)
        degenerate = ("yes" if norm_share > bound else "no") if scope == "lm" else "n/a"
        rows.append(f"{label}\t{scope}\t{lines}\t{rep}\t{norm_share:.3f}\t{exact_share:.3f}\t{distinct:.3f}\t"
                    f"{top:.3f}\t{longest}\t{ack:.3f}\t{bound:.2f}\t{degenerate}")
        if controllers and scope == "lm":
            sys.path.insert(0, str(Path(__file__).resolve().parent))
            from drivers import Drivers

            drivers = Drivers(Path(path).parent)
            model = measure(path, speakers, lambda fid, at, who: drivers.of(who, at, fid) == "lm")
            lines, rep, norm_share, exact_share, distinct, top, longest, ack = model
            rows.append(f"{label}:model\tlm-model\t{lines}\t{rep}\t{norm_share:.3f}\t{exact_share:.3f}\t"
                        f"{distinct:.3f}\t{top:.3f}\t{longest}\t{ack:.3f}\t{bound:.2f}\tn/a")
            notes.append(f"# drivers {label}: {drivers.summary()}")
    text = "\n".join(rows) + "\n"
    sys.stdout.write(text)
    for note in notes:
        print(note)
    if out:
        with open(out, "w", encoding="utf-8") as handle:
            handle.write(text)
        print(f"sha256 {hashlib.sha256(text.encode('utf-8')).hexdigest()}  {out}")


if __name__ == "__main__":
    main(sys.argv[1:])
