"""The cognition process of `test_words_and_act_run.py`'s good night: the shipped `--lockstep` entry with a scripted model.
Each of the two people, the first time somebody is there to hear it and sleep is offered, says good night and lies down in
one answer. After that they choose nothing."""

from __future__ import annotations

import json
import re
import sys

from milestone_d_cognition import talk_to

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import Completion, CompletionRequest, Usage
from mineworld_cognition.backend.scripted import ScriptedBackend

ME = re.compile(r"^You are (.+)\.$", re.MULTILINE)
in_bed: set[str] = set()


def good_night(request: CompletionRequest) -> Completion:
    asked = json.dumps(request.output_schema)
    people = talk_to(request)
    me = ME.search(request.messages[0].text)
    assert me is not None, "every prompt says who I am"
    going = me[1] not in in_bed and bool(people) and '"sleep"' in asked
    if going:
        in_bed.add(me[1])
    whole: dict[str, object] = {
        "talk": "say" if going else "none",
        "to": people[0] if going else None,
        "words": f"Good night, {people[0]}." if going else "",
        "act": "sleep" if going else "nothing",
        "minutes": 480 if going else None,
        "offer": None,
        "recalls": [],
    }
    text = json.dumps({key: value for key, value in whole.items() if f'"{key}"' in asked})
    usage = Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True)
    return Completion(text=text, finish="complete", usage=usage)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:], scripted=ScriptedBackend(good_night)))
