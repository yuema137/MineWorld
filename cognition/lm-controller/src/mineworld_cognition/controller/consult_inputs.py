"""What one consult is asked from: the situation, persona, attributes and recalled memory of one trigger.

Shared by the hosted `SeatRunner` and the lockstep `LockstepSeat` (`pr-ma-3-world-day-budgets.md` §4.4), so both
hosts build the same consult from the same observation, trigger and memory: the seat's state lives in its host, the
assembly here. Recall is made at the later of the observation's `at` and the trigger's `heard_at` (D-P6-41). A line
spoken to me carries its conversation's extent as my memory holds it (pr-conversation-closings G3, `repeats`). What the
world keeps of what the person perceived is added to the recalled memory as a section of its own (`recollection`).
"""

from __future__ import annotations

from dataclasses import dataclass

from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityKey

from mineworld_cognition.config import ControllerConfig, FillConfig
from mineworld_cognition.controller import fill
from mineworld_cognition.controller.attributes import SelfAttributes
from mineworld_cognition.controller.consult import ConsultInput
from mineworld_cognition.controller.log import DecisionInput
from mineworld_cognition.controller.memory_view import recall_view
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import (
    Talking,
    Trigger,
    shown_situation,
    to_fill_text,
)
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.reasons import ToldReasons
from mineworld_cognition.controller.recollection import with_recollection
from mineworld_cognition.controller.repeats import exchange
from mineworld_cognition.controller.said import SPEECH_RULE, checks_names
from mineworld_cognition.controller.situation import Situation, anchors_of, ties_of
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.nights import Nights
from mineworld_cognition.memory.retrieve import RecallQuery, with_reasons
from mineworld_cognition.memory.scopes.host import ScopeDefect
from mineworld_cognition.memory.scopes.stack import MemoryStack


@dataclass(frozen=True)
class Prepared:
    """One consult's input, what the decision log records of it, the world instant it is made for, and the scopes
    recall withheld (each logged by the host before the consult's record, QS28c-3)."""

    consult: ConsultInput
    decision: DecisionInput
    world_at: int
    defects: tuple[ScopeDefect, ...]


def prepare(
    *,
    seat: EntityKey,
    store: SeatView,
    stack: MemoryStack,
    controller: ControllerConfig,
    fill_config: FillConfig,
    said_from: SaidFrom,
    observation: Observation,
    trigger: Trigger,
    heard_at: int,
    holding: bool = False,
    unmet: tuple[str, ...] = (),
    reasons: ToldReasons | None = None,
) -> Prepared:
    """The consult on `trigger`, whose fact is at world time `heard_at`, from `observation` and the seat's memory.
    `holding`: the seat holds a decided line until the floor is free (the hosted seat, CC-d §4.4; `Situation.of`).
    `unmet` and `reasons`: as `ConsultInput`'s."""
    names = NameBook.load(store)
    trigger = with_name(names, with_talking(store, trigger))
    situation = Situation.of(
        observation,
        names,
        locale=controller.locale,
        holding=holding,
        elsewhere_only=controller.open_choice,
    )
    persona, _absent = Persona.of(observation)
    # What the consult will do, not only what is configured: a language without a rule is logged as unchecked.
    names_checked = controller.name_check and checks_names(controller.locale)
    attributes = SelfAttributes.of(observation, controller.locale)
    counterparts = tuple(person.entity for person in situation.present)
    if trigger.speaker is not None and trigger.speaker not in counterparts:
        counterparts = (*counterparts, trigger.speaker)
    world_at = max(observation.at, heard_at)
    recalled = recall_view(
        store,
        stack,
        RecallQuery(
            at=world_at,
            counterparts=counterparts,
            words=trigger.words,
            speaker=trigger.speaker,
            heard=trigger.event if trigger.kind == "spoken_to" else None,
            anchors=anchors_of(observation),
            ties=ties_of(observation),
        ),
        controller.recall_episodes,
    )
    memory = with_recollection(
        said_from.annotate(recalled.section),
        observation,
        names,
        trigger.words,
        Nights.load(store),
    )
    if reasons is not None:
        # Last: every line has its place by now, so a reason costs neither a memory nor a row of the recollection.
        memory = with_reasons(memory, store)
    fillables = fill.listed(observation, names, fill_config)
    return Prepared(
        consult=ConsultInput(
            seat=seat,
            persona=persona,
            situation=situation,
            memory=memory,
            trigger=trigger,
            attributes=attributes,
            fillables=fillables,
            locale=controller.locale,
            shuffle_people=controller.shuffle_people,
            open_choice=controller.open_choice,
            name_check=names_checked,
            words_with_act=controller.words_with_act,
            acts_after_words=frozenset(controller.acts_after_words),
            answer_tokens=controller.answer_tokens,
            unmet=unmet,
            reasons=reasons,
        ),
        decision=DecisionInput(
            persona=persona,
            situation=shown_situation(seat, trigger, situation)
            if controller.shuffle_people
            else situation,
            memory=memory,
            trigger=trigger.logged(situation),
            observation=observation,
            attributes=attributes,
            as_shown=controller.shuffle_people,
            open_choice=controller.open_choice,
            speech_rule=SPEECH_RULE,
            name_check=names_checked,
            locale=controller.locale,
            to_fill=to_fill_text(fillables),
            words_with_act=controller.words_with_act,
            acts_after_words=tuple(controller.acts_after_words),
            answer_tokens=controller.answer_tokens,
            unmet=unmet,
            reasons=reasons,
        ),
        world_at=world_at,
        defects=tuple(recalled.defects),
    )


def with_name(names: NameBook, trigger: Trigger) -> Trigger:
    """`trigger` with the name I know its speaker by, when somebody spoke to me and I know it."""
    if trigger.kind != "spoken_to" or trigger.speaker is None:
        return trigger
    return trigger.model_copy(update={"name": names.name(trigger.speaker)})


def with_talking(store: SeatView, trigger: Trigger) -> Trigger:
    """`trigger` with its conversation's start and lines (G3) when it is a line spoken to me that my memory holds, the
    start as `repeats.exchange` rebuilds it; otherwise unchanged."""
    if trigger.kind != "spoken_to" or trigger.speaker is None:
        return trigger
    held = exchange(store, trigger.speaker, trigger.event)
    if held.since is None:
        return trigger
    return trigger.model_copy(update={"talking": Talking(since=held.since, lines=held.lines)})
