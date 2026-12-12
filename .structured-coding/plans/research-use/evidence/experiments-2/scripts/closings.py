"""How a session's conversations ended (CC-a, conversation v7: `conversation-ended { ..., lines, how }`), by arm.

Input: facts.tsv(.gz) from extract.py (conversation-ended is kept since 2026-12-12). Payload fields: speaker,
listener, first_line_at, last_line_at, lines, how. `how` is "silence", "length", "begun-anew", or a farewell
object (flattened to JSON: {"farewell":{"by":...}}). A schema-1 fact without `how` reads as silence, as the
pack decodes it.

Usage: closings.py [--lm-speakers ID,ID,...] LABEL=FACTS [LABEL=FACTS ...]
  With --lm-speakers only conversations with at least one LM person count (scope "lm"); otherwise every
  conversation (scope "all"). One row per session:
  conversations, silence, farewell, length, begun_anew   counts by `how`
  median_lines, median_minutes                         over conversations (minutes = (last - first) / 60)
  longest_lines, longest_minutes
These are reported measures (Gate 1 of CC-b compares median lines >= 2 and median minutes <= 11); they do not gate.
"""
import gzip
import statistics
import sys


def ended(path):
    opener = gzip.open if path.endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 5 and parts[2] == "conversation-ended":
                yield dict(item.split("=", 1) for item in parts[4].split("|") if "=" in item)


def kind(how):
    if not how or how == "silence":
        return "silence"
    if how.startswith('{"farewell"'):
        return "farewell"
    if how in ("length", "begun-anew"):
        return how.replace("-", "_")
    raise SystemExit(f"closings: unknown how {how!r}")


def row(label, path, speakers):
    counts = {"silence": 0, "farewell": 0, "length": 0, "begun_anew": 0}
    lines, minutes = [], []
    for fact in ended(path):
        if speakers is not None and not ({fact.get("speaker"), fact.get("listener")} & speakers):
            continue
        counts[kind(fact.get("how"))] += 1
        lines.append(int(fact["lines"]))
        minutes.append((int(fact["last_line_at"]) - int(fact["first_line_at"])) / 60)
    n = len(lines)
    med = (lambda xs: f"{statistics.median(xs):.1f}" if xs else "0")
    return (f"{label}\t{'lm' if speakers is not None else 'all'}\t{n}\t{counts['silence']}\t{counts['farewell']}\t"
            f"{counts['length']}\t{counts['begun_anew']}\t{med(lines)}\t{med(minutes)}\t{max(lines, default=0)}\t"
            f"{max(minutes, default=0):.1f}")


def main(argv):
    speakers, items = None, []
    args = iter(argv)
    for arg in args:
        if arg == "--lm-speakers":
            speakers = set(next(args).split(","))
        elif "=" in arg:
            items.append(arg.split("=", 1))
        else:
            raise SystemExit(__doc__)
    if not items:
        raise SystemExit(__doc__)
    print("label\tscope\tconversations\tsilence\tfarewell\tlength\tbegun_anew\tmedian_lines\tmedian_minutes\t"
          "longest_lines\tlongest_minutes")
    for label, path in items:
        print(row(label, path, speakers))


if __name__ == "__main__":
    main(sys.argv[1:])
