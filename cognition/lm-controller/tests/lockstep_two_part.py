"""The cognition process `test_words_and_act_run.py` hands to `mineworld run --cognition`: the shipped `--lockstep` entry
with a scripted model that speaks and acts in one answer (`ARC-402`).

- whoever can talk to somebody greets them, and in the same answer buys the first thing the prompt offers for sale;
- with `keep_reasons` it says why it buys (`WHY`);
- in each life of this process, once Alice has been told what she got, she gives Bob one thing instead: by then Bob has
  looked at what he holds, and not a cake, which he buys himself. She says why she gives it, too (`WHY_GIVEN`);
- an answer asked for again holds only the keys of the half that came back.
"""

from __future__ import annotations

import json
import re
import sys

from milestone_d_cognition import talk_to

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import Completion, CompletionRequest, Usage
from mineworld_cognition.backend.scripted import ScriptedBackend

WHY = "to have it with Quillfeather at noon"
"""Nothing in the town says this, so wherever it is found it came from the person's reason."""
WHY_GIVEN = "to thank him for Quillfeather"
FOR_SALE = re.compile(r"^(\d+)\. buy one ", re.MULTILINE)
FOR_BOB = re.compile(r"^(\d+)\. give one (?!Cake).* to Bob Achterberg", re.MULTILINE)
given: list[str] = []


def two_part(request: CompletionRequest) -> Completion:
    user = request.messages[1].text
    people = talk_to(request)
    asked = json.dumps(request.output_schema)
    chosen = FOR_SALE.search(user)
    why = WHY
    if not given and "I now have: " in user and '"act"' in asked and (gift := FOR_BOB.search(user)):
        chosen, why = gift, WHY_GIVEN
        given.append(gift[0])
    whole: dict[str, object] = {
        "talk": "say" if people else "none",
        "to": people[0] if people else None,
        "words": f"Good day, {people[0]}." if people else "",
        "act": "attempt" if chosen else "nothing",
        "offer": int(chosen[1]) if chosen else None,
        "why": why if chosen else None,
        "recalls": [],
    }
    text = json.dumps({key: value for key, value in whole.items() if f'"{key}"' in asked})
    usage = Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True)
    return Completion(text=text, finish="complete", usage=usage)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:], scripted=ScriptedBackend(two_part)))
