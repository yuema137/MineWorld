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
from mineworld_cognition.memory.attribution import FactWords

TALK_LINE = "I can talk to: "
AFTER_LINE = "When that line ends I can talk to: "
"""Whom a hosted seat may answer once the line in flight ends (`prompt._floor`, CC-d §4.4): a person who has just begun
speaking to it is listed here and not in `TALK_LINE`, and the seat holds the decided reply until then."""
AFTER_LINE_RULE = '"I can talk to" or "When that line ends I can talk to"'
"""How the prompt's rules let a model choose somebody from `AFTER_LINE` (`prompt._reachable`). Until 2026-12-22 they did
not: they forbade the very reply the seat would have held (issue #874). The scripted model does what the prompt tells a
model, so it uses that list only when the rules name it; were they to stop, the 100-day test's first reply is lost and
it fails. Duplicated on purpose, as `WHOLE_LINE_RULE` is."""
WHOLE_LINE_RULE = "If those words appear in more than one line, quote the whole line, its time and speaker included."
"""The prompt's rule for a quote whose words more than one line holds (`controller/prompt.py`); the scripted model
follows it only when the request carries it.

The sentence is duplicated here on purpose, not imported from the prompt: a rewording of the prompt then stops the
scripted model from quoting whole lines, and the 100-day fallback bound (`test_milestone_d_fallback.py`) fails loudly
instead of drifting silently (red team 774-771 N5). Change both together, deliberately."""
MINE = re.compile(r"^(?:Day \d+ \d\d:\d\d: )?I said to ")
"""A line of my own words as the prompt shows it (`I said to Vera: «…»`): never citable (§11.17)."""
REMEMBERED = re.compile(
    r"^(?:Day (?P<day>\d+) (?P<hm>\d\d:\d\d): )?(?P<who>.+?) said to me: «(?P<words>[^»]*)»$"
)
"""A remembered line addressed to me as the prompt shows it (`memory/render/conversation.py`, `retrieve.py`):
`Vera said to me: «…»`, a `Day 1 08:03: ` prefix allowed. A line cut with an ellipsis has no closing `»` and is
not quoted."""


def remembers(request: CompletionRequest) -> Completion | BackendFailure:
    """Answer the person who just spoke to me, if I can talk to them, with the earliest line I remember them
    telling me, citing it; else nothing."""
    system = request.messages[0].text if request.messages else ""
    user = request.messages[1].text if len(request.messages) > 1 else ""
    speaker = speaker_of(user)
    lines = [(words, line) for who, words, line in remembered(user) if who == speaker]
    if speaker is None or speaker not in talk_to(request) or not lines:
        return answer({"act": "nothing", "to": None, "words": "", "offer": None, "recalls": []})
    words, line = lines[0]
    # The reply echoes all but the first word (DM-20261128-4 A2'), unless those words state nothing but stop words
    # ("Hello again." → "again."): then it echoes the whole line, so the fact it cites names something (B2 C1).
    echo = words.split(" ", 1)[-1]
    if not FactWords.of(echo, ()).terms:
        echo = words
    return answer(
        {
            "act": "say",
            "to": speaker,
            "words": f'I remember you told me: "…{echo}"',
            "offer": None,
            "recalls": [cited(line, echo, user, whole_line=WHOLE_LINE_RULE in system)],
        }
    )


def cited(line: str, fact: str, user: str = "", *, whole_line: bool = False) -> dict[str, str]:
    """A shown line as the answer cites it (`pr-dialogue-b2-fact-recalls.md` §1): the fact the answer states, as the
    words state it, and the words said in the line, inside `«…»`, quoted whole. When another line said to me under
    WHAT I REMEMBER (`user`, the request's user message) holds the same words, and the prompt's rules ask for it
    (`whole_line`: the system message carries `WHOLE_LINE_RULE`), the whole line is quoted instead, its time and
    speaker included, so the quote names the one line it means (B2: an ambiguous quote supports nothing; red team
    774-771 R1: the scripted model does only what the prompt tells a model). Lines of my own are never citable
    (§11.17), so they do not make a quote ambiguous."""
    words = line.split("«", 1)[-1].rsplit("»", 1)[0]
    section = user.split("WHAT I REMEMBER", 1)[-1].split("WHAT JUST HAPPENED", 1)[0]
    holding = [shown for shown in section.splitlines() if words in shown and not MINE.search(shown)]
    return {"fact": fact, "quote": line if whole_line and len(holding) > 1 else words}


def speaker_of(user: str) -> str | None:
    """The label WHAT JUST HAPPENED names as having spoken to me (`prompt._heard`)."""
    happened = user.split("WHAT JUST HAPPENED", 1)[-1]
    found = re.search(r"^(?P<who>.+?) said to me: ", happened.strip(), re.MULTILINE)
    return None if found is None or found["who"] == "Someone" else found["who"]


def talk_to(request: CompletionRequest) -> list[str]:
    """Whom the request lets me speak to: now, and, when its rules say so, as soon as the line in flight ends."""
    system, user = request.messages[0].text, request.messages[1].text
    people: list[str] = []
    lists = (TALK_LINE, AFTER_LINE) if AFTER_LINE_RULE in system else (TALK_LINE,)
    for line in user.splitlines():
        for start in lists:
            listed = line.removeprefix(start)
            if listed not in (line, "nobody"):
                people.extend(label.strip() for label in listed.split(","))
    return people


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
