"""The cognition process `test_inspect_claims_run.py` hands to `mineworld run --cognition`: the shipped `--lockstep` entry
with a scripted model that starts a rumour and passes it on.

- Alice, whenever she can talk to Bob and no conversation with him runs, tells him a false price;
- Bob, once somebody has told him that price, tells it to the first other person he can talk to;
- a line that is neither gets a short answer without a value.
"""

from __future__ import annotations

import sys

from lockstep_polite import ME, _choice  # pyright: ignore[reportPrivateUsage]
from milestone_d_cognition import speaker_of, talk_to

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import Completion, CompletionRequest
from mineworld_cognition.backend.scripted import ScriptedBackend

ALICE, BOB = "Alice Moreau", "Bob Achterberg"
RUMOUR = "The soup is nine dollars now."
PASSED_ON = "I hear the soup is nine dollars."


def rumour(request: CompletionRequest) -> Completion:
    found = ME.search(request.messages[0].text)
    user = request.messages[1].text if len(request.messages) > 1 else ""
    me = "" if found is None else found.group(1)
    reachable = talk_to(request)
    speaker = speaker_of(user)
    if me == ALICE and BOB in reachable and f"end-conversation with {BOB}" not in user:
        return _choice("say", BOB, RUMOUR)
    others = [each for each in reachable if each != ALICE]
    if me == BOB and "nine dollars" in user and others:
        return _choice("say", others[0], PASSED_ON)
    if speaker is not None and speaker in reachable:
        return _choice("say", speaker, "Is that so?")
    return _choice("nothing")


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:], scripted=ScriptedBackend(rumour)))
