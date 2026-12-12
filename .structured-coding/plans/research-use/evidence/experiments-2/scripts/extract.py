"""Extract a compact fact table from the union of every Person's `mineworld perceived --json`.

Usage: python3.12 extract.py ALL_JSONL OUT_DIR [--keep-text]

The union of perceived streams, deduplicated by fact id, holds every fact whose audience includes at
least one Person (world truth seen through the server's audience rule). Facts with no Person in their
audience (internal facts such as `nourishment-assigned`) are absent: a platform gap (RU-3).

Writes:
  facts.tsv.gz   id, at, type, place, payload flattened as k=v pairs joined by '|'
                 (entity refs reduced to their id; lists joined by ';'); only KEEP types.
                 For `spoke`: utterance replaced by len, depth (quote nesting), names (third parties
                 named in the line, by person id, with their nesting depth as id@depth), and the
                 text itself only with --keep-text.
  counts.tsv     type, count of every fact type in the union
  people.tsv     person id, display name (from `named`)
"""

import gzip
import json
import re
import sys
from collections import Counter

KEEP = {
    "spoke", "conversation-started", "invited", "invitation-accepted", "invitation-declined",
    "group-activity-started", "group-activity-ended", "joined-group-activity", "left-group-activity",
    "became-acquainted", "relationship-changed", "acquaintance-forgotten", "person-entered-place",
    "fell-asleep", "woke", "sold", "money-transferred", "items-consumed", "meal-ended", "sat-down",
    "stood-up", "wage-due", "shift-started", "shift-ended", "items-produced", "late-for-shift",
    "wage-deduction-due", "named", "routine-assigned", "agenda-changed",
    # governance (T3): votes, ballots and the provision lifecycle, and employment's answers to it.
    "voted", "ballot-opened", "ballot-closed", "ballot-passed-over", "provision-enacted", "provision-repealed",
    "provision-applied", "provision-lifted",
    # conversation closings (CC-a, conversation v7): how each conversation ended (silence, farewell, length,
    # begun-anew); conversation's own provision answers (G20-A1); notices (T2 r3 seeding).
    "conversation-ended", "conversation-provision-applied", "conversation-provision-lifted",
    "notice-published", "subscribed", "unsubscribed",
    # normal-life check (daylife.py, 2026-12-12): travel intervals.
    "walk-started", "walk-ended",
}


def flat(value):
    if isinstance(value, dict):
        if "entity" in value:
            return str(value["entity"])
        return json.dumps(value, separators=(",", ":"), sort_keys=True)
    if isinstance(value, list):
        return ";".join(flat(v) for v in value)
    return str(value)


def quote_structure(text, names):
    """Nesting depth of quotes, and the third parties named with the depth at which each is named.

    Rule replies nest as: I remember you. You said "<line>". Earlier, <Name> said "<line>" to me.
    Depth is counted by scanning quote characters: an opening quote follows 'said ' (the rule
    format); every other '"' closes. A name at depth d was said by someone d levels removed.
    """
    depth = 0
    max_depth = 0
    found = []
    i = 0
    while i < len(text):
        if text.startswith('said "', i):
            depth += 1
            max_depth = max(max_depth, depth)
            i += len('said "')
            continue
        if text[i] == '"' and depth > 0:
            depth -= 1
            i += 1
            continue
        for pid, name in names.items():
            if text.startswith(name, i):
                found.append(f"{pid}@{depth}")
                i += len(name) - 1
                break
        i += 1
    return max_depth, found


def main():
    src, out = sys.argv[1], sys.argv[2]
    keep_text = "--keep-text" in sys.argv
    # Streamed: only kept types are held in memory (a 300-day union is over 1 GB of JSON lines).
    facts = {}
    seen = set()
    counts = Counter()
    with open(src, encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line:
                continue
            fid = int(line[7:line.index('"', 7)]) if line.startswith('{"id":"') else None
            if fid is not None and fid in seen:
                continue
            fact = json.loads(line)
            fid = int(fact["id"])
            if fid in seen:
                continue
            seen.add(fid)
            counts[fact["event_type"]] += 1
            if fact["event_type"] in KEEP:
                facts[fid] = fact
    names = {}
    for fact in facts.values():
        if fact["event_type"] == "named":
            p = fact["payload"]["payload"]
            names[str(p["person"]["entity"])] = p["name"]
    with open(f"{out}/counts.tsv", "w", encoding="utf-8") as handle:
        for kind, n in sorted(counts.items()):
            handle.write(f"{kind}\t{n}\n")
    with open(f"{out}/people.tsv", "w", encoding="utf-8") as handle:
        for pid, name in sorted(names.items(), key=lambda kv: int(kv[0])):
            handle.write(f"{pid}\t{name}\n")
    with gzip.open(f"{out}/facts.tsv.gz", "wt", encoding="utf-8") as handle:
        for fid in sorted(facts):
            fact = facts[fid]
            kind = fact["event_type"]
            if kind not in KEEP:
                continue
            payload = dict(fact["payload"]["payload"])
            if kind == "spoke":
                text = payload.pop("utterance")
                speaker = str(payload["speaker"]["entity"])
                listener = str(payload["listener"]["entity"])
                others = {k: v for k, v in names.items() if k not in (speaker,)}
                depth, found = quote_structure(text, others)
                payload["len"] = len(text)
                payload["depth"] = depth
                payload["names"] = ";".join(found)
                payload["recall"] = int(text.startswith("I remember you"))
                if keep_text:
                    payload["text"] = re.sub(r"[\t\n|]", " ", text)
            place = fact.get("place")
            place = str(place["entity"]) if isinstance(place, dict) else ""
            pairs = "|".join(f"{k}={flat(v)}" for k, v in sorted(payload.items()))
            handle.write(f"{fid}\t{fact['at']}\t{kind}\t{place}\t{pairs}\n")


if __name__ == "__main__":
    main()
