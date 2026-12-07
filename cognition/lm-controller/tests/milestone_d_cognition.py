"""The cognition process Milestone D's live test starts: `python -m mineworld_cognition`, with a scripted model.

`tools/cli/tests/milestone_d.rs` (S10 P7, `pr-s10-p7-milestone-d.md` D-P7-1) runs this file as a process, with the
workspace's interpreter and `--config FILE`, exactly as an operator runs `python -m mineworld_cognition`. Everything
but the model is the shipped controller: the assignment, the seat runner, the memory store, the triggers, the consult
engine, the decision log. The configuration says `recording.mode = "scripted"`, so no adapter is built and no network
client exists (`build_router`).

The model is `remembers`, a pure function of the request (step-17 §3.11.3: "it answers with a sentence that quotes the
newest remembered line and cites its Event ID"). It reads only what the request shows a model: the people it may talk
to, and the lines under WHAT I REMEMBER (shown without tokens since DM-20261128-4 A2'). It quotes the **earliest**
line it is shown as said to it (by the line's `Day N HH:MM` time, then its place in the prompt), and cites it by
quoting the words said in it, so a reply in the 3D view can only mention the 2D conversation if the memory the controller
assembled holds it. It has no other source: no save, no log, no store.
"""

from __future__ import annotations

import json
import re
import sys

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest, Usage
from mineworld_cognition.backend.scripted import ScriptedBackend

TALK_LINE = "I can talk to: "
REMEMBERED = re.compile(
    r"^(?:Day (?P<day>\d+) (?P<hm>\d\d:\d\d): )?(?P<who>.+?) said to me: «(?P<words>[^»]*)»$"
)
"""A remembered line addressed to me as the prompt shows it (`memory/render/conversation.py`, `retrieve.py`):
`Vera said to me: «…»`, a `Day 1 08:03: ` prefix allowed. A line cut with an ellipsis has no closing `»` and is
not quoted."""


def remembers(request: CompletionRequest) -> Completion | BackendFailure:
    """Answer the person who just spoke to me, if I can talk to them, with the earliest line I remember them
    telling me, citing it; else nothing."""
    user = request.messages[1].text if len(request.messages) > 1 else ""
    speaker = speaker_of(user)
    lines = [(words, line) for who, words, line in remembered(user) if who == speaker]
    if speaker is None or speaker not in talk_to(user) or not lines:
        return answer({"act": "nothing", "to": None, "words": "", "offer": None, "recalls": []})
    words, line = lines[0]
    # The reply echoes all but the first word: a verbatim echo of the whole line would hold every word of it, and a
    # quote of a line that another shown line holds whole names neither (DM-20261128-4 A2', quotes inside «…»).
    echo = words.split(" ", 1)[-1]
    return answer(
        {
            "act": "say",
            "to": speaker,
            "words": f'I remember you told me: "…{echo}"',
            "offer": None,
            "recalls": [cited(line, echo)],
        }
    )


def cited(line: str, fact: str) -> dict[str, str]:
    """A shown line as the answer cites it (`pr-dialogue-b2-fact-recalls.md` §1): the fact the answer states, as the
    words state it, and the words said in the line, inside `«…»`, quoted whole, since a quote is matched against the
    words said, never the time or attribution prefix."""
    return {"fact": fact, "quote": line.split("«", 1)[-1].rsplit("»", 1)[0]}


def speaker_of(user: str) -> str | None:
    """The label WHAT JUST HAPPENED names as having spoken to me (`prompt._heard`)."""
    happened = user.split("WHAT JUST HAPPENED", 1)[-1]
    found = re.search(r"^(?P<who>.+?) said to me: ", happened.strip(), re.MULTILINE)
    return None if found is None or found["who"] == "Someone" else found["who"]


def talk_to(user: str) -> list[str]:
    for line in user.splitlines():
        if line.startswith(TALK_LINE):
            listed = line.removeprefix(TALK_LINE)
            return [] if listed == "nobody" else [label.strip() for label in listed.split(",")]
    return []


def remembered(user: str) -> list[tuple[str, str, str]]:
    """(who, words, line) of every line said to me, earliest first: by `Day N HH:MM` (a line without one first),
    then by its place in the prompt, where "What … said to each other before" lists oldest first."""
    found: list[tuple[tuple[int, str, int], str, str, str]] = []
    section = user.split("WHAT I REMEMBER", 1)[-1].split("WHAT JUST HAPPENED", 1)[0]
    for place, raw in enumerate(section.splitlines()):
        line = raw.strip()
        match = REMEMBERED.match(line)
        if match is not None:
            when = (int(match["day"] or 0), match["hm"] or "", place)
            found.append((when, match["who"], match["words"], line))
    return [(who, words, line) for _, who, words, line in sorted(found)]


def answer(choice: dict[str, object]) -> Completion:
    text = json.dumps(choice)
    return Completion(
        text=text,
        finish="complete",
        usage=Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True),
    )


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:], scripted=ScriptedBackend(remembers)))
