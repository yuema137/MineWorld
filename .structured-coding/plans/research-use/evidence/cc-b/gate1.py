"""CC-b Gate 1: §7.1's criteria, independent of the repeat guard, from one lockstep session folder.

Usage: python3 -I gate1.py SESSION_DIR LOOP_SHARE_PY MINEWORLD_BIN WORLD_DIR [--days N]

Facts are read with `mineworld perceived` for every person of the world, deduplicated by id (the save's `facts`
table alone holds only the history after its last sealed block; ledger §14 D-b8). SESSION_DIR holds `save/`, `cognition-state/<seat>.decisions.jsonl` and `calls.jsonl` (the run's
cassette, `[recording] mode = "record"`). LOOP_SHARE_PY is `loop_share.py` of research/experiments-2 @ 728dd16e7
(SHA-256 b565a605…0a31), run as a script on a facts.tsv this script writes from the save, so `norm_share`,
`exact_share` and `distinct_ratio` are the pre-registered measure's own.

Criteria (pr-conversation-closings §7.1), over conversations an LM seat is in, as the world ended them
(`conversation-ended`; a conversation still running when the run stopped is not counted and is reported):
  C-1  US$ per LM seat-day <= 0.012        (US$0.20 / US$1.20 per 1M input / output tokens, OpenAI pricing page,
                                           read 2026-11-29, as every luna row of the spend ledger)
  C-2  calls per LM seat-day <= 26
  C-3  median lines per conversation >= 2
  C-4  median minutes per conversation <= 11
  C-5  p90 minutes <= 36.6
  C-6  length closings <= 5 % of conversations
  C-7  consults per conversation (spoken_to consults reaching the model), median and max: reported
Classification: PASS (C-1..C-6 hold); FAIL by over-talk (C-1, C-2, C-4, C-5 or C-6 fails, norm_share <= 0.10);
FAIL by under-talk (C-3 fails); INCONCLUSIVE (fewer than 20 conversations involve an LM seat).
"""

import json
import statistics
import subprocess
import sys
from pathlib import Path

IN_USD, OUT_USD = 0.20 / 1e6, 1.20 / 1e6


def facts(save, binary, world):
    validated = subprocess.run([binary, "validate", world], capture_output=True, encoding="utf-8", check=True)
    people = next(line.split()[1:] for line in validated.stdout.splitlines() if line.split()[:1] == ["people"])
    seen = {}
    for person in (p.strip(",") for p in people):
        printed = subprocess.run(
            [binary, "perceived", world, "--save", str(save), "--person", person, "--json"],
            capture_output=True,
            encoding="utf-8",
            check=True,
        ).stdout
        for line in printed.splitlines():
            if line:
                fact = json.loads(line)
                seen[int(fact["id"])] = fact
    return [seen[key] for key in sorted(seen)]


def decisions(state):
    by_seat, counters = {}, {}
    for path in sorted(state.glob("*.decisions.jsonl")):
        seat = path.name.split(".")[0]
        # A decision log rotates to `.1`, `.2`, ... (oldest highest); read the oldest first.
        rotated = sorted(state.glob(f"{seat}.decisions.jsonl.*"), key=lambda p: -int(p.suffix[1:]))
        lines = [
            json.loads(line)
            for part in (*rotated, path)
            for line in part.read_text(encoding="utf-8").splitlines()
            if line
        ]
        by_seat[seat] = [line for line in lines if line.get("kind") == "decision"]
        found = [line for line in lines if line.get("kind") == "counters"]
        counters[seat] = found[-1] if found else {}
    return by_seat, counters


def percentile(values, q):
    ordered = sorted(values)
    if not ordered:
        return float("nan")
    k = (len(ordered) - 1) * q
    lo, hi = int(k), min(int(k) + 1, len(ordered) - 1)
    return ordered[lo] + (ordered[hi] - ordered[lo]) * (k - lo)


def main(argv):
    session, loop_share, binary, world = Path(argv[0]), Path(argv[1]), argv[2], argv[3]
    days = int(argv[argv.index("--days") + 1]) if "--days" in argv else 1
    by_seat, counters = decisions(session / "cognition-state")
    lm = {}
    for seat, rows in by_seat.items():
        if rows:
            lm[rows[0]["input"]["observation"]["observer"]] = seat
    seats = len(by_seat)
    calls = tin = tout = 0
    for line in (session / "calls.jsonl").read_text(encoding="utf-8").splitlines():
        usage = (json.loads(line).get("completion") or {}).get("usage")
        if usage:
            calls += 1
            tin += usage["input_tokens"]
            tout += usage["output_tokens"]
    usd = tin * IN_USD + tout * OUT_USD

    all_facts = facts(session / "save", binary, world)
    at_of = {f["id"]: f["at"] for f in all_facts}
    conversations, running = [], 0
    started = 0
    spoke_rows = []
    for f in all_facts:
        body = f["payload"]["payload"]
        kind = f["event_type"]
        if kind == "spoke":
            s, l = body["speaker"]["entity"], body["listener"]["entity"]
            text = str(body.get("utterance", "")).replace("\t", " ").replace("\n", " ")
            spoke_rows.append(f"{f['id']}\t{f['at']}\tspoke\t-\tspeaker={s}|listener={l}|text={text}")
        if kind == "conversation-started":
            if {body["speaker"]["entity"], body["listener"]["entity"]} & set(lm):
                started += 1
        if kind != "conversation-ended":
            continue
        pair = {body["speaker"]["entity"], body["listener"]["entity"]}
        if not pair & set(lm):
            continue
        how = body.get("how", "silence")
        how = next(iter(how)) if isinstance(how, dict) else how
        conversations.append(
            {
                "pair": pair,
                "first": body["first_line_at"],
                "last": body["last_line_at"],
                "lines": body["lines"],
                "minutes": (body["last_line_at"] - body["first_line_at"]) / 60,
                "how": how,
            }
        )
    running = started - len(conversations)

    consults = [0] * len(conversations)
    for seat_entity, seat in lm.items():
        for d in by_seat[seat]:
            trigger = d["input"]["trigger"]
            if trigger["kind"] != "spoken_to":
                continue
            heard = at_of.get(trigger["event"])
            if heard is None:
                continue
            for i, c in enumerate(conversations):
                if c["pair"] == {seat_entity, trigger["speaker"]} and c["first"] <= heard <= c["last"]:
                    consults[i] += 1
                    break

    tsv = session / "gate1-facts.tsv"
    tsv.write_text("\n".join(spoke_rows) + "\n", encoding="utf-8")
    measured = subprocess.run(
        [sys.executable, "-I", str(loop_share), "--lm-speakers", ",".join(sorted(lm)), f"{session.name}={tsv}"],
        capture_output=True,
        encoding="utf-8",
        check=True,
    ).stdout
    header, row = measured.strip().splitlines()[:2]
    loop = dict(zip(header.split("\t"), row.split("\t")))

    n = len(conversations)
    lines = [c["lines"] for c in conversations]
    minutes = [c["minutes"] for c in conversations]
    mix = {}
    for c in conversations:
        mix[c["how"]] = mix.get(c["how"], 0) + 1
    length_share = mix.get("length", 0) / n if n else 0.0
    seat_days = seats * days
    c = {
        "C-1 usd_per_seat_day": (usd / seat_days, usd / seat_days <= 0.012),
        "C-2 calls_per_seat_day": (calls / seat_days, calls / seat_days <= 26),
        "C-3 median_lines": (statistics.median(lines) if lines else float("nan"), bool(lines) and statistics.median(lines) >= 2),
        "C-4 median_minutes": (statistics.median(minutes) if minutes else float("nan"), bool(minutes) and statistics.median(minutes) <= 11),
        "C-5 p90_minutes": (percentile(minutes, 0.9), bool(minutes) and percentile(minutes, 0.9) <= 36.6),
        "C-6 length_share": (length_share, length_share <= 0.05),
    }
    norm_share = float(loop["norm_share"])
    if n < 20:
        verdict = "INCONCLUSIVE (fewer than 20 conversations involve an LM seat)"
    elif all(ok for _, ok in c.values()):
        verdict = "PASS"
    elif not c["C-3 median_lines"][1]:
        verdict = "FAIL by under-talk (C-3)"
    elif norm_share <= 0.10:
        verdict = "FAIL by over-talk (norm_share <= 0.10: D-CC-10 activates)"
    else:
        verdict = "FAIL (over-talk criteria fail with norm_share > 0.10: not the pre-registered activation case)"
    print(f"session {session}")
    print(f"lm seats {seats} ({', '.join(sorted(lm.values()))}); days {days}; calls {calls}; tokens in {tin} out {tout}; cost US${usd:.4f}")
    print(f"conversations with an LM seat: ended {n}, still running at the stop {running}")
    for name, (value, ok) in c.items():
        print(f"{name}\t{value:.4f}\t{'ok' if ok else 'FAILS'}")
    print(f"C-7 consults_per_conversation\tmedian {statistics.median(consults) if consults else 'n/a'}\tmax {max(consults) if consults else 'n/a'}\ttotal {sum(consults)}")
    print(f"lines p90 {percentile(lines, 0.9):.1f} max {max(lines) if lines else 'n/a'}; minutes max {max(minutes) if minutes else float('nan'):.1f}")
    print(f"closing mix {json.dumps(mix, sort_keys=True)}")
    print(f"loop_share norm_share {loop['norm_share']} exact_share {loop['exact_share']} distinct_ratio {loop['distinct_ratio']} longest_run {loop['longest_run']} lines {loop['lines']}")
    for key in ("suppressed_closed", "suppressed_repeat", "suppressed_budget", "superseded_triggers", "consults", "handbacks"):
        per = {seat: counters[seat].get(key, 0) for seat in sorted(counters)}
        print(f"{key}\t{sum(per.values())}\t{json.dumps(per, sort_keys=True)}")
    print(f"VERDICT {verdict}")


if __name__ == "__main__":
    main(sys.argv[1:])
