"""Coding units and coder prompts for the talk codebook (codebook-talk.md §1, §3).

Usage:
  code_prepare.py units FACTS PEOPLE_TSV OUT_UNITS_JSONL
      one JSON object per spoke line: unit (fact id), at, when, speaker, listener (names), tie (script-assigned,
      speaker toward listener), previous (the prior line of the same conversation, or ""), text.
  code_prepare.py prompts CODEBOOK_MD UNITS_JSONL OUT_PROMPTS_JSONL [--shuffled]
      one prompt per unit for coder A (codebook §2 verbatim) or, with --shuffled, coder B (codes in a seeded
      shuffled order, the examples column removed). The model call itself is the Haiku backend's (§7.H).
  code_prepare.py sample UNITS_JSONL CODES_A_TSV N OUT_TSV
      the human-check sample: N units stratified by coder A's primary code, at least 5 per code where available,
      seed 1; written without any coder's codes (blind).
Codes files are TSV: unit, primary, secondary (comma-separated, may be empty), stance (may be empty).
"""
import json
import random
import re
import sys
from collections import defaultdict

from pathlib import Path as _Path

sys.path.insert(0, str(_Path(__file__).resolve().parent))
from facts_lib import Ties, clock, conversations, load, names

INSTRUCTION = ("Code ONE line of a conversation with the codebook below. Use only the words of the line; the "
               "previous line is context. Answer with JSON only: {\"primary\": CODE, \"secondary\": [CODE, ...], "
               "\"stance\": \"pro\"|\"con\"|\"neutral\"|\"unclear\"|null}. stance only when a policy code is "
               "present.")


def units(facts_path, people_path, out_path):
    facts = load(facts_path)
    who = names(people_path)
    ties = Ties()
    tie_at = {}
    for fid, at, kind, p in facts:
        ties.see(kind, p)
        if kind == "spoke":
            tie_at[fid] = ties.of(p.get("speaker"), p.get("listener"))
    with open(out_path, "w", encoding="utf-8") as out:
        for _, lines in sorted(conversations(facts).items(), key=lambda kv: kv[1][0][0]):
            previous = ""
            for fid, at, _, p in lines:
                if "text" not in p:
                    raise SystemExit("code_prepare: facts carry no text; extract with --keep-text")
                out.write(json.dumps({
                    "unit": fid, "at": at, "when": clock(at),
                    "speaker": who.get(p.get("speaker"), "someone"), "listener": who.get(p.get("listener"), "someone"),
                    "tie": tie_at[fid], "previous": previous, "text": p["text"],
                }, ensure_ascii=False) + "\n")
                previous = p["text"]


def codebook_table(md, shuffled):
    section = md.split("## 2. Codes", 1)[1].split("## 3.", 1)[0]
    rows = [r for r in section.splitlines() if r.startswith("| `")]
    if shuffled:
        random.Random(2).shuffle(rows)
        rows = ["|".join(r.split("|")[:5]) + "|" for r in rows]
    stance = re.search(r"\*\*Stance[^\n]*", section).group(0)
    return "\n".join(rows) + "\n\n" + stance


def prompts(codebook_path, units_path, out_path, shuffled):
    table = codebook_table(open(codebook_path, encoding="utf-8").read(), shuffled)
    with open(units_path, encoding="utf-8") as src, open(out_path, "w", encoding="utf-8") as out:
        for line in src:
            u = json.loads(line)
            user = (f"CODEBOOK\n{table}\n\nPREVIOUS LINE: {u['previous'] or '(none)'}\n"
                    f"LINE ({u['speaker']} to {u['listener']}): {u['text']}")
            out.write(json.dumps({"unit": u["unit"], "system": INSTRUCTION, "user": user}, ensure_ascii=False) + "\n")


def sample(units_path, codes_path, n, out_path):
    primary = {}
    with open(codes_path, encoding="utf-8") as handle:
        for line in handle:
            cols = line.rstrip("\n").split("\t")
            if cols[0] != "unit":
                primary[int(cols[0])] = cols[1]
    by_code = defaultdict(list)
    for unit, code in sorted(primary.items()):
        by_code[code].append(unit)
    rng = random.Random(1)
    chosen = []
    for code in sorted(by_code):
        pool = by_code[code][:]
        rng.shuffle(pool)
        chosen += pool[:5]
    rest = [u for u in sorted(primary) if u not in set(chosen)]
    rng.shuffle(rest)
    chosen = sorted(set(chosen + rest[: max(0, n - len(chosen))]))[:max(n, len(chosen))]
    text = {}
    with open(units_path, encoding="utf-8") as handle:
        for line in handle:
            u = json.loads(line)
            text[u["unit"]] = u
    with open(out_path, "w", encoding="utf-8") as out:
        out.write("unit\twhen\tspeaker\tlistener\tprevious\ttext\tprimary\tsecondary\tstance\n")
        for unit in chosen:
            u = text[unit]
            out.write(f"{unit}\t{u['when']}\t{u['speaker']}\t{u['listener']}\t{u['previous']}\t{u['text']}\t\t\t\n")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "units" and len(sys.argv) == 5:
        units(*sys.argv[2:5])
    elif cmd == "prompts" and len(sys.argv) in (5, 6):
        prompts(sys.argv[2], sys.argv[3], sys.argv[4], len(sys.argv) == 6 and sys.argv[5] == "--shuffled")
    elif cmd == "sample" and len(sys.argv) == 6:
        sample(sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5])
    else:
        raise SystemExit(__doc__)
