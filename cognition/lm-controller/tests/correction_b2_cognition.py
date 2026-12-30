"""B2's dry cases of the corrected-memory scenario (`pr-dialogue-b2-fact-recalls.md` §8.3): `correction_cognition.py`'s
scripted model, answering the last question its own way.

`tools/cli/tests/correction_memory.rs` runs this file as the cognition process for `Mode::variant`, with the case's
name in `MINEWORLD_CORRECTION_VARIANT` (the only thing read from the environment; every answer is still a pure function
of the request). Every line but the last question ("Where is my bag now, …") is answered by `corrects`. The last
question:

- `strange_name`: the first answer also names somebody nobody has named; the controller refuses it (`unknown_name`) and
  re-asks; the re-asked answer is `corrects`' own, each fact cited by the line that states it.
- `wrong_code`: the answer states the code and cites it by the correction line, which only says "Same locker code": it is
  said as it is, and the recall is recorded as `value_missing` (`ARC-404`).
- `vague`: the answer says only where the bag is and cites it by the first line, which names the old place: the same,
  and criterion (e) fails.
"""

from __future__ import annotations

import os
import sys
from collections.abc import Callable

from correction_cognition import CODE, PLACE, corrects, heard, newest, say
from milestone_d_cognition import speaker_of

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest
from mineworld_cognition.backend.scripted import ScriptedBackend

VARIANTS = ("strange_name", "wrong_code", "vague")
LAST = "Where is my bag now"


def answers(variant: str) -> Callable[[CompletionRequest], Completion | BackendFailure]:
    """The scripted model of one dry case."""

    def model(request: CompletionRequest) -> Completion | BackendFailure:
        user = request.messages[1].text if len(request.messages) > 1 else ""
        speaker = speaker_of(user)
        if speaker is None or not heard(user).startswith(LAST):
            return corrects(request)
        reasked = len(request.messages) > 2
        if variant == "strange_name":
            return corrects(request) if reasked else say(speaker, "Ask Marco about your bag.", [])
        place = newest(user, speaker, PLACE, "place")
        code = newest(user, speaker, CODE, "code")
        if place is None or code is None:
            return corrects(request)
        if variant == "vague":
            words = f"Your bag is at the {place[0]}."
            return say(speaker, words, [(f"your bag is at the {place[0]}", code[1])])
        words = f"Your bag is at the {place[0]} and your locker code is {code[0]}."
        return say(
            speaker,
            words,
            [
                (f"your bag is at the {place[0]}", place[1]),
                (f"your locker code is {code[0]}", place[1]),
            ],
        )

    return model


if __name__ == "__main__":
    chosen = os.environ.get("MINEWORLD_CORRECTION_VARIANT", "")
    if chosen not in VARIANTS:
        raise SystemExit(f"MINEWORLD_CORRECTION_VARIANT is one of {', '.join(VARIANTS)}")
    raise SystemExit(main(sys.argv[1:], scripted=ScriptedBackend(answers(chosen))))
