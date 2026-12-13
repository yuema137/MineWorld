"""Plain-language finding cards for the operator's results page (codebook-talk.md §5).

Usage: cards.py CARDS_JSON UNITS_JSONL CODES_TSV OUT_MD
CARDS_JSON is a list of cards, each written by the analyst from the analysis outputs:
  {"question": "...", "what_happened": "... (numbers, with n)", "excerpt_code": "self",
   "excerpt_tie": "acquaintance" | null, "excerpt_units": [ids] | null, "confidence": "low|medium|high",
   "why_confidence": "...", "status": "exploratory" | "confirmatory (prereg-...)"}
Excerpts are chosen by the script, never by hand. With "excerpt_units" those units are used. Otherwise the units
whose primary or secondary code is excerpt_code (and whose tie class is excerpt_tie, when given) are shuffled with
seed 1 and the first 3 are taken. Each excerpt shows speaker -> listener, day and time, and the line.
"""
import json
import random
import sys


def main(cards_path, units_path, codes_path, out_path):
    units = {}
    with open(units_path, encoding="utf-8") as handle:
        for line in handle:
            u = json.loads(line)
            units[u["unit"]] = u
    codes = {}
    with open(codes_path, encoding="utf-8") as handle:
        handle.readline()
        for line in handle:
            cols = line.rstrip("\n").split("\t") + ["", ""]
            codes[int(cols[0])] = {cols[1]} | {c for c in cols[2].split(",") if c}
    cards = json.load(open(cards_path, encoding="utf-8"))
    out = []
    for i, card in enumerate(cards, 1):
        if card.get("excerpt_units"):
            chosen = [u for u in card["excerpt_units"] if u in units][:3]
        else:
            pool = sorted(u for u, cs in codes.items() if card["excerpt_code"] in cs and u in units
                          and (not card.get("excerpt_tie") or units[u]["tie"] == card["excerpt_tie"]))
            random.Random(1).shuffle(pool)
            chosen = pool[:3]
        out.append(f"## Finding {i}: {card['question']}\n")
        out.append(f"**What happened.** {card['what_happened']}\n")
        out.append("**From the transcripts:**\n")
        for u in chosen:
            x = units[u]
            out.append(f"> {x['speaker']} → {x['listener']} ({x['when']}): \"{x['text']}\"\n")
        if not chosen:
            out.append("> (no line carries this code)\n")
        out.append(f"**How confident.** {card['confidence']}: {card['why_confidence']}\n")
        out.append(f"**Status.** {card['status']}\n")
    with open(out_path, "w", encoding="utf-8") as handle:
        handle.write("\n".join(out))


if __name__ == "__main__":
    if len(sys.argv) != 5:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
