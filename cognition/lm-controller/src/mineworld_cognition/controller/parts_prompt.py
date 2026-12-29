"""The decision request of a seat whose answer may hold words and an act (`pr-da-words-and-act.md` D-DA-1).

The person is told the same as before (`prompt.told`), and that speaking and doing one thing go together. The rules say
what is possible and advise nothing. A re-ask says plainly what happened to each half and asks for the open one only.
"""

from __future__ import annotations

from mineworld_sdk.wire.ids import EntityKey

from mineworld_cognition.backend.model import CognitionModel, CompletionRequest, Message
from mineworld_cognition.controller.attributes import SelfAttributes
from mineworld_cognition.controller.fill.base import Fillable
from mineworld_cognition.controller.parts_choice import acts, parts_schema
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import (
    ANSWER_RULES,
    OPEN_ANSWER_RULES,
    REASK_PREVIOUS_BYTES,
    RECALL_RULE,
    WHY,
    Trigger,
    amount_and_fill,
    answering,
    cut,
    decision_request,
    reachable,
    told,
    who_i_am,
)
from mineworld_cognition.controller.reasons import ToldReasons
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.memory.retrieve import MemorySection

TOGETHER = "I can speak and do one thing at the same time."
"""The one line that says what is possible; the agent adapter's `say` tool carries it too."""

WHY_NONE = '"why": null, '
"""The example does nothing, so it has no reason."""


class PartsNote(CognitionModel):
    """What became of an answer whose halves are not all settled: shown before the open half is asked for again."""

    previous: str
    happened: tuple[str, ...]


def parts_request(
    seat: EntityKey,
    persona: Persona,
    situation: Situation,
    memory: MemorySection,
    trigger: Trigger,
    notes: tuple[PartsNote, ...],
    *,
    words: bool,
    act: bool,
    attributes: SelfAttributes,
    fillables: tuple[Fillable, ...],
    answer_tokens: int,
    unmet: tuple[str, ...],
    reasons: ToldReasons | None = None,
    open_choice: bool = False,
) -> CompletionRequest:
    """The request for the halves that are open. `open_choice` as `prompt.build_request`."""
    asks = reasons is not None
    schema = parts_schema(situation, fillables, words=words, act=act, reasons=asks)
    rules = _rules(
        persona, attributes, situation, bool(fillables), why=asks, open_choice=open_choice
    )
    lines = told(
        situation,
        memory,
        trigger,
        fillables,
        possible=(TOGETHER,),
        unmet=unmet,
        reasons=reasons,
    )
    messages = [Message(role="system", text=rules), Message(role="user", text=lines)]
    for index, note in enumerate(notes):
        messages.append(Message(role="assistant", text=cut(note.previous, REASK_PREVIOUS_BYTES)))
        text = " ".join(note.happened)
        if index == len(notes) - 1:
            required = schema["required"]
            assert isinstance(required, list)
            keys = ", ".join(f'"{key}"' for key in required)
            text = f"{text} Answer again with one JSON object that has only the keys {keys}."
        messages.append(Message(role="user", text=text))
    return decision_request(seat, trigger, tuple(messages), schema, answer_tokens)


def _rules(
    persona: Persona,
    attributes: SelfAttributes,
    situation: Situation,
    fill: bool,
    *,
    why: bool,
    open_choice: bool,
) -> str:
    listed, nobody = reachable(situation)
    lines = who_i_am(persona, attributes, situation)
    if situation.places:
        lines.append(
            'With "act" "go" and "place" set to a place listed under Places I can walk to, you walk there.'
            " Nobody walks you anywhere unless you choose to go."
        )
    if situation.sleep_offered:
        lines.append(
            'With "act" "sleep" and "minutes" set to how many minutes, you lie down here (480 for a night); the'
            " world decides whether you may sleep here."
        )
    if situation.end_with:
        lines.append(
            'With "talk" "end" and "to" set to someone you are talking with, listed under Offers as'
            ' "end-conversation with" them, you take leave of them; "words" is what you say last, or "".'
        )
    lines.extend(amount_and_fill(situation, fill))
    talks = "say, end or none" if situation.end_with else "say or none"
    *some, last = acts(situation, fill)
    lines.extend(
        [
            "Rules: answer with one JSON object and nothing else.",
            f'"talk" ({talks}) is what you say: with "to" (a name copied exactly from {listed}, or null) and'
            ' "words" (what you say, or "").',
            f'"act" ({", ".join(some)} or {last}) is what you do: "offer" is a number from the list, or null.',
            *([f'"why" is {WHY}.'] if why else []),
            '"recalls" are the memories your words rely on, or [].',
            f'Use "say" only to speak to someone listed under {listed}; when {nobody}, "talk" is "none". '
            + answering(situation, open_choice)
            + ' Use "attempt" only with a number listed under Offers.',
            RECALL_RULE,
            'For example: {"talk": "say", "to": "<someone you can talk to>", "words": "<what you say>",'
            f' "act": "nothing", "offer": null, {WHY_NONE if why else ""}"recalls": [<{{"fact": "<a fact you state>",'
            ' "quote": "<words copied from the line that states it>"} for each fact>]}',
            *(OPEN_ANSWER_RULES if open_choice else ANSWER_RULES),
        ]
    )
    return "\n".join(lines)
