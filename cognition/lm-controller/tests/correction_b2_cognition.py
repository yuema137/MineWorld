"""B2's dry cases of the corrected-memory scenario (`pr-dialogue-b2-fact-recalls.md` §8.3): `correction_cognition.py`'s
scripted model, answering the last question its own way.

`tools/cli/tests/correction_memory.rs` runs this file as the cognition process for `Mode::variant`, with the case's
name in `MINEWORLD_CORRECTION_VARIANT` (the only thing read from the environment; every answer is still a pure function
of the request). Every line but the last question ("Where is my bag now, …") is answered by `corrects`. The last
question:

- `reask_once` (i): the first answer cites the code by the correction line, which only says "Same locker code"; the
  controller refuses it (`unsupported_fact`) and re-asks; the re-asked answer is `corrects`' own, each fact cited by
  the line that states it.
- `wrong_code` (ii): both answers state the code and cite it by the correction line, which does not state it: the act
  is handed back, and no code is spoken.
- `vague` (iii): both answers say only where the bag is and cite it by the first line, which names the old place: a
  descriptive fact left unsupported, so the words stand with `value_missing`, and criterion (e) fails.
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

VARIANTS = ("reask_once", "wrong_code", "vague")
LAST = "Where is my bag now"


def answers(variant: str) -> Callable[[CompletionRequest], Completion | BackendFailure]:
    """The scripted model of one dry case."""

    def model(request: CompletionRequest) -> Completion | BackendFailure:
        user = request.messages[1].text if len(request.messages) > 1 else ""
        speaker = speaker_of(user)
        if speaker is None or not heard(user).startswith(LAST):
            return corrects(request)
        reasked = len(request.messages) > 2
        if variant == "reask_once" and reasked:
            return corrects(request)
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
