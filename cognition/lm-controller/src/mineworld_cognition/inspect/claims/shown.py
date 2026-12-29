"""What a speaker had been shown when they decided on a line, from their decision log (`pr-spoken-claims.md` §4.2)."""

from __future__ import annotations

import re
from typing import Literal

from mineworld_sdk.wire.ids import EntityKey

from mineworld_cognition.controller.log import DecisionInput, DecisionRecord, refusal_notes
from mineworld_cognition.controller.prompt import build_request, shown_situation
from mineworld_cognition.inspect.claims.values import Value, values_of
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine

Status = Literal["shown", "told", "own", "unshown", "no_log"]
"""Where the speaker had a value from: something the world showed them; only another person's words; only their own
earlier words; nothing they were shown; or nobody knows, since no decision is logged for the line (a player, an outside
agent, a person run by rules, or a log that has dropped its first days)."""

SPEECH = "«"
"""Every rendered line of speech quotes it, and no other line does (`memory/render/conversation.py`)."""
SUMMARIES = ("L1", "L2")
"""The levels whose lines sum up a stretch of time."""


class Sources:
    """The texts of one decision's prompt, by who says them."""

    def __init__(self, decision: DecisionRecord) -> None:
        given = decision.input
        self.language = given.locale
        seat = EntityKey(decision.seat)
        people = (
            shown_situation(seat, given.trigger, given.situation)
            if given.shuffle_people
            else given.situation
        )
        request = build_request(
            seat,
            given.persona,
            people,
            MemorySection(lines=()),
            given.trigger.model_copy(update={"words": ""}),
            (),
            attributes=given.attributes,
            open_choice=given.open_choice,
        )
        speech = [line for line in given.memory.lines if SPEECH in line.text]
        facts = [line.text for line in given.memory.lines if SPEECH not in line.text]
        # A summary can end in a line somebody said: what stands before the quote is the memory's own count of the day
        # ("12 notable moments, 9 mine"), nobody's words.
        facts += [line.text.split(SPEECH, 1)[0] for line in speech if line.level in SUMMARIES]
        told = [_quoted(line) for line in speech if not line.mine]
        # What the world refused an earlier choice of this decision with, which the re-ask showed.
        refusals = refusal_notes(decision.record)
        prompt = [message.text for message in request.messages]
        texts: list[tuple[Status, str]] = [
            ("shown", "\n".join([*prompt, given.to_fill, *facts, *refusals, *given.unmet])),
            ("told", "\n".join([given.trigger.words, *told])),
            ("own", "\n".join([*(x.text for x in speech if x.mine), *_reasons(given)])),
        ]
        self._texts = texts
        self._values: dict[Status, tuple[Value, ...]] = {}
        """Read when a value is first looked for: most lines hold none, and a prompt is long."""

    def everything(self) -> str:
        return "\n".join(text for _, text in self._texts)

    def status(self, value: Value) -> Status:
        for status, text in self._texts:
            if value.kind == "name":
                if _named(text, value.words):
                    return status
                continue
            if status not in self._values:
                self._values[status] = values_of(text)
            spoken = status != "shown"
            if any(same(value, other, spoken) for other in self._values[status]):
                return status
        return "unshown"


def _quoted(line: SectionLine) -> str:
    """What of a line of speech somebody said: all of it, or a summary's quote."""
    return line.text[line.text.index(SPEECH) :] if line.level in SUMMARIES else line.text


def _reasons(given: DecisionInput) -> list[str]:
    """The person's own reasons, wherever the prompt repeated them (`[controller] keep_reasons`)."""
    beside = [line.reason.beside() for line in given.memory.lines if line.reason is not None]
    return beside if given.reasons is None else [*beside, given.reasons.words()]


def same(said: Value, held: Value, spoken: bool) -> bool:
    """A person may say a value as a bare number ("nine" for a price or an hour). What the world shows never does: it
    writes "$9.00" and "09:00", and its bare numbers count other things ("9. buy", "9 mine")."""
    if said.kind == held.kind:
        return said.amount == held.amount
    if held.kind == "number" and not spoken:
        return False
    pair = {said.kind: said.amount, held.kind: held.amount}
    number = pair.get("number")
    if number is None:
        return False
    if "time" in pair:
        return pair["time"] == number % 12 * 60
    return pair.get("money") == number * 100


def _named(text: str, name: str) -> bool:
    return re.search(rf"\b{re.escape(name)}\b", text, re.IGNORECASE) is not None
