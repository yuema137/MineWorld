"""Accepted `say` answers that also name a listed offer (`pr-da-words-and-act.md` F-DA-2). Reads decision logs; no model call.

Usage: python3 dropped_halves.py SESSION_DIR...

"Meant" is a word test, not a judgement of intent: the spoken words name the offer's item, and for `give` the person
spoken to is also the one the offer names. It is an upper reading of what was lost, never a count of lost acts.

The number in an answer is looked up in the list the model read, taken from the recorded page of that very attempt
(`calls.jsonl`). A log row without the mark `as_shown` (#1089) keeps the list as it stood before `shuffle_people` drew the
offers that name a person in a new order, so there the number of a gift means another gift. Until 2026-12-29 this script read the log's list."""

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


OFFER = re.compile(r"^(\d+)\. (.+)$", re.MULTILINE)
HEAD = "\nOffers:\n"


def texts(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, (dict, list)):
        for part in value.values() if isinstance(value, dict) else value:
            yield from texts(part)


def pages(session, keys):
    """key of an attempt -> number -> wording, as the model read it."""
    out = {}
    with (session / "calls.jsonl").open(encoding="utf-8") as lines:
        for line in lines:
            call = json.loads(line)
            if call.get("key") in keys and "request" in call:
                page = next((t for t in texts(call["request"]) if HEAD in t), None)
                if page is not None:
                    listed = page[page.rindex(HEAD) + len(HEAD) :].split("\n\n")[0]
                    out[call["key"]] = {int(m[1]): m[2] for m in OFFER.finditer(listed)}
    return out


def main(sessions):
    count, kinds, named, samples = Counter(), Counter(), Counter(), []
    for session in map(Path, sessions):
        decisions = list(rows(session))
        read = pages(session, {r["record"]["attempts"][-1]["key"] for r in decisions if r["record"]["attempts"]})
        for row in decisions:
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
            wording = read.get(record["attempts"][-1]["key"], {}).get(answer["offer"])
            if wording is None:
                sys.exit(f"dropped_halves: {session.name}: the page of a decision, or its offer, is not in calls.jsonl")
            kind = wording.split(" ")[0]
            count["say with a listed offer"] += 1
            kinds[kind] += 1
            item = ITEM.match(wording)
            said = item is not None and item.group(1).split(" ")[0].lower() in answer["words"].lower()
            same = kind != "give" or wording.endswith(f" to {answer.get('to')}")
            named[f"{kind}: item said"] += said
            named[f"{kind}: other person"] += not same
            count["looks meant"] += said and same if kind in (*HANDS, "give") else True
            samples.append((wording, answer.get("to"), answer["words"][:90]))
    print(dict(count), dict(kinds), dict(named), sep="\n")
    return samples


if __name__ == "__main__":
    main(sys.argv[1:])
