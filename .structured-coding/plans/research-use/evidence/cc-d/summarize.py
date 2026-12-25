"""CC-d c6: speaking time and conversation length over `measure.sh`'s runs (pr-cc-d-speaking-time.md §5 c6).

For each model and pace, over seeds 1-5 (7 days each), from every resident's perceived facts, each fact read once
by event id:

- line duration: `spoke.until - at`, its distribution;
- conversation length: `conversation-ended.last_line_at - first_line_at` (first line's start to last line's end);
  mean, median, p90;
- lines per conversation: `conversation-ended.lines`, mean and median (the input to Q-CCd-5);
- talk share: the sum of conversation lengths per person-hour of the run (each conversation counts for its two
  people), without any per-conversation floor;
- `talk` refused `Busy` per 1 000 lines, from the run summary's request lines.

Usage: python3 summarize.py OUT_DIR
"""

import json
import statistics
import sys
from collections import defaultdict
from pathlib import Path

PEOPLE = 11
DAYS = 7


def quantile(values: list[int], q: float) -> float:
    ordered = sorted(values)
    if not ordered:
        return 0.0
    index = min(len(ordered) - 1, max(0, round(q * (len(ordered) - 1))))
    return float(ordered[index])


def run_facts(run: Path) -> tuple[list[int], list[tuple[int, int]], int, int]:
    """(line durations, (length, lines) per conversation, accepted talks, Busy-refused talks) of one run."""
    seen: set[str] = set()
    durations: list[int] = []
    conversations: list[tuple[int, int]] = []
    for path in sorted(run.glob("*.jsonl")):
        for raw in path.read_text(encoding="utf-8").splitlines():
            fact = json.loads(raw)
            kind = fact.get("event_type")
            if kind not in ("spoke", "conversation-ended") or fact["id"] in seen:
                continue
            seen.add(fact["id"])
            body = fact["payload"]["payload"]
            if kind == "spoke":
                durations.append(int(body["until"]) - int(fact["at"]))
            else:
                length = int(body["last_line_at"]) - int(body["first_line_at"])
                conversations.append((length, int(body["lines"])))
    accepted = busy = 0
    for line in (run / "summary.txt").read_text(encoding="utf-8").splitlines():
        fields = line.split()
        if fields[:3] == ["requests", "talk", "accepted"]:
            accepted = int(fields[3])
        if fields[:3] == ["requests", "talk", "rejected"] and "Busy" in line:
            busy += int(fields[-1])
    return durations, conversations, accepted, busy


def main(out: str) -> int:
    groups: dict[tuple[str, int], list[Path]] = defaultdict(list)
    for run in sorted(Path(out).iterdir()):
        if not run.is_dir():
            continue
        model, pace, _seed = run.name.split("-")
        groups[(model, int(pace))].append(run)
    print(
        f"{'model':10} {'pace':>4} {'runs':>4} {'lines':>7} {'dur mean':>8} {'p50':>4} {'p90':>4} {'max':>4} "
        f"{'convs':>6} {'len mean':>8} {'p50':>5} {'p90':>5} {'lines/conv':>10} {'p50':>4} {'share %':>7} "
        f"{'busy/1000':>9}"
    )
    for (model, pace), runs in sorted(groups.items()):
        durations: list[int] = []
        conversations: list[tuple[int, int]] = []
        accepted = busy = 0
        for run in runs:
            d, c, a, b = run_facts(run)
            durations += d
            conversations += c
            accepted += a
            busy += b
        lengths = [length for length, _ in conversations]
        lines = [count for _, count in conversations]
        person_seconds = PEOPLE * DAYS * 86_400 * len(runs)
        share = 100.0 * 2 * sum(lengths) / person_seconds if person_seconds else 0.0
        print(
            f"{model:10} {pace:>4} {len(runs):>4} {len(durations):>7} "
            f"{statistics.fmean(durations) if durations else 0:8.2f} {quantile(durations, 0.5):4.0f} "
            f"{quantile(durations, 0.9):4.0f} {max(durations, default=0):4d} {len(conversations):>6} "
            f"{statistics.fmean(lengths) if lengths else 0:8.1f} {quantile(lengths, 0.5):5.0f} "
            f"{quantile(lengths, 0.9):5.0f} {statistics.fmean(lines) if lines else 0:10.2f} "
            f"{quantile(lines, 0.5):4.0f} {share:7.3f} {1000.0 * busy / accepted if accepted else 0:9.2f}"
        )
        histogram: dict[int, int] = defaultdict(int)
        for duration in durations:
            histogram[duration] += 1
        cells = " ".join(f"{d}s:{n}" for d, n in sorted(histogram.items()))
        print(f"{'':10} line durations: {cells}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
