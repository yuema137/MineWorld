"""Accepted `say` answers that also name a listed offer (`pr-da-words-and-act.md` F-DA-2). Reads decision logs; no model call.

Usage: python3 dropped_halves.py SESSION_DIR...

"Meant" is a word test, not a judgement of intent: the spoken words name the offer's item, and for `give` the person
spoken to is also the one the offer names. It is an upper reading of what was lost, never a count of lost acts."""

import json
import re
import sys
from collections import Counter
from pathlib import Path

HANDS = ("buy", "eat", "drink", "pick")
ITEM = re.compile(r"^(?:buy|eat|drink|give|pick up|put down)\s+(?:one |a |an |the |my )?([A-Z][\w']+(?: [\w']+)?)")


def rows(session):
    for path in sorted((session / "cognition-state").glob("*.decisions.jsonl*")):
        with path.open(encoding="utf-8") as lines:
            for line in lines:
                row = json.loads(line)
                if row.get("kind") == "decision":
                    yield row


def main(sessions):
    count, kinds, named, samples = Counter(), Counter(), Counter(), []
    for session in map(Path, sessions):
        for row in rows(session):
            record, situation = row["record"], row["input"]["situation"]
            if record["outcome"] not in ("acted", "chose"):
                continue
            count["model decisions"] += 1
            try:
                answer = json.loads(record["attempts"][-1]["text"])
            except (json.JSONDecodeError, TypeError, IndexError):
                continue
            offers = {o["number"]: o for o in situation.get("offers") or []}
            request = record.get("request") or {}
            offer = offers.get(answer.get("offer")) if isinstance(answer.get("offer"), int) else None
            own = {"end": "end-conversation", "sleep": "sleep-until"}.get(answer.get("act"))
            if own and request:
                count[f"accepted {answer['act']}"] += 1
                count[f"accepted {answer['act']} with the number of its own offer"] += offer is not None and offer["action_type"].startswith(own[:5])
            if answer.get("act") != "say" or request.get("action_type") != "talk" or offer is None:
                continue
            wording = offer.get("wording") or offer["action_type"]
            kind = wording.split(" ")[0]
            count["say with a listed offer"] += 1
            kinds[kind] += 1
            item = ITEM.match(wording)
            said = item is not None and item.group(1).split(" ")[0].lower() in answer["words"].lower()
            same = kind != "give" or (offer.get("target_label") or "") == (answer.get("to") or "")
            named[f"{kind}: item said"] += said
            named[f"{kind}: other person"] += not same
            count["looks meant"] += said and same if kind in (*HANDS, "give") else True
            samples.append((wording, answer.get("to"), answer["words"][:90]))
    print(dict(count), dict(kinds), dict(named), sep="\n")
    return samples


if __name__ == "__main__":
    main(sys.argv[1:])
