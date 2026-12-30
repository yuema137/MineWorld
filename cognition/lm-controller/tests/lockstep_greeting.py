"""The cognition process `test_answer_while_speaking_run.py` hands to `mineworld run --cognition`: the shipped `--lockstep`
entry with a scripted model that says a line to somebody whenever it can, to each person in turn, so that people in one
place often speak to one another at once."""

from __future__ import annotations

import json
import sys

from milestone_d_cognition import talk_to

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import Completion, CompletionRequest, Usage
from mineworld_cognition.backend.scripted import ScriptedBackend

calls = 0


def greeting(request: CompletionRequest) -> Completion:
    global calls
    calls += 1
    people = talk_to(request)
    to = people[calls % len(people)] if people else None
    # Lines of different lengths, so that one is often over while another is still being said.
    words = (
        "" if to is None else f"Good day, {to}." + " It is a fine day for a walk." * (calls % 4 * 3)
    )
    act = "nothing" if to is None else "say"
    text = json.dumps({"act": act, "to": to, "words": words, "offer": None, "recalls": []})
    usage = Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True)
    return Completion(text=text, finish="complete", usage=usage)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:], scripted=ScriptedBackend(greeting)))
