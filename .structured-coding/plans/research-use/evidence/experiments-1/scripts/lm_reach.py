"""B1-DIFF-LM: reach of Alice's news token through talk. Standard library only.

Usage: python3.12 lm_reach.py TOKEN SESSION_DIR [SESSION_DIR ...]
Per session (extract.py output with --keep-text): token lines by Alice; persons TOLD the token by Alice
(hop 1, listener of her line); persons TOLD it by someone else (hop 2+, listener of a relayed line);
persons who could have OVERHEARD a token line (in the speaker's place at that instant, by the
person-entered-place timeline; genesis place from the world's person files); simulated minutes covered.
Alice is entity 10 in Market Town (validate).
"""

import gzip
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from analyse import world_people  # noqa: E402

WORLD = "/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1/worlds/lm-news/market-town"
ALICE = "10"


def ids_by_key():
    # Market Town's entity ids are fixed by its authoring order (validate): people 10..21.
    keys = ["alice", "bob", "carol", "dev", "erin", "felix", "grace", "hana", "ivan", "otto", "visitor",
            "wanderer"]
    return {k: str(10 + i) for i, k in enumerate(keys)}


def session(token, path):
    population, _, info = world_people(WORLD)
    ids = ids_by_key()
    place_ids = {k: str(i + 1) for i, k in enumerate(
        ["apartments", "cafe", "park", "station", "station-platform", "station-tickets", "store", "street",
         "workplace"])}
    where = {ids[k]: place_ids.get(info[k]["place"]) for k in population}
    rows = []
    with gzip.open(os.path.join(path, "facts.tsv.gz"), "rt", encoding="utf-8") as handle:
        for line in handle:
            fid, at, kind, place, pairs = line.rstrip("\n").split("\t", 4)
            rows.append((int(fid), int(at), kind, place, pairs))
    rows.sort()
    alice_lines = alice_token = 0
    told1, told2, overheard = set(), set(), set()
    relays = 0
    first = last = None
    for fid, at, kind, place, pairs in rows:
        first = at if first is None else first
        last = at
        p = dict(item.partition("=")[::2] for item in pairs.split("|")) if pairs else {}
        if kind == "person-entered-place":
            where[p["person"]] = p["place"]
        if kind != "spoke":
            continue
        text = p.get("text", "")
        has = re.search(token, text, re.I) is not None
        if p["speaker"] == ALICE:
            alice_lines += 1
            alice_token += has
        if not has:
            continue
        if p["speaker"] == ALICE:
            told1.add(p["listener"])
        else:
            relays += 1
            told2.add(p["listener"])
        for person, at_place in where.items():
            if at_place == place and person not in (p["speaker"],):
                overheard.add(person)
    told2 -= told1 | {ALICE}
    overheard -= {ALICE}
    minutes = (last - first) / 60 if first is not None else 0
    return alice_lines, alice_token, len(told1), relays, len(told2), len(overheard), minutes


def main():
    token = sys.argv[1]
    print("session\tAlice lines\tAlice lines with token\ttold by Alice\trelayed lines\ttold only by others"
          "\tcould have overheard\tsimulated minutes")
    for path in sys.argv[2:]:
        r = session(token, path)
        print(os.path.basename(path.rstrip("/")) + "\t" + "\t".join(f"{x:.0f}" for x in r))


if __name__ == "__main__":
    main()
