"""Conversation statistics from an extract.py facts.tsv.gz: count, mean/median duration, lines per conversation.

Usage: python3.12 -I convstats.py LABEL=FACTS ...
"""
import gzip
import statistics
import sys


def rows(path):
    with gzip.open(path, "rt", encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 5:
                continue
            payload = {}
            for item in parts[4].split("|text=")[0].split("|"):
                if "=" in item:
                    k, v = item.split("=", 1)
                    payload[k] = v
            yield int(parts[1]), parts[2], payload


def main():
    print("label\tconversations\tmean_s\tmedian_s\tp90_s\tmean_lines\tstarted\tspoke")
    for arg in sys.argv[1:]:
        label, path = arg.split("=", 1)
        durations, lines, started, spoke = [], [], 0, 0
        keys = set()
        for at, kind, p in rows(path):
            if kind == "conversation-started":
                started += 1
            elif kind == "spoke":
                spoke += 1
            elif kind == "conversation-ended":
                keys.update(p.keys())
                first = p.get("first_line_at") or p.get("started") or p.get("began")
                last = p.get("last_line_at") or p.get("last")
                if first and last:
                    durations.append(max(0, int(last) - int(first)))
                n = p.get("lines")
                if n:
                    lines.append(int(n))
        if not durations:
            print(label, "no durations; payload keys:", sorted(keys))
            continue
        durations.sort()
        p90 = durations[int(0.9 * (len(durations) - 1))]
        ml = statistics.mean(lines) if lines else float("nan")
        print(f"{label}\t{len(durations)}\t{statistics.mean(durations):.0f}\t{statistics.median(durations):.0f}\t{p90}\t{ml:.1f}\t{started}\t{spoke}")


main()
