"""Renderers: one perceived fact → one L0 gist, by event type, with a generic default (D-P4-6; I-9).

The line of a fact its owning pack worded (`ARC-396`) is that pack's sentence, read by `worded`. A plug-in or
`generic` still says the rest of its record (whose act it is, how much it matters), and gives the line of a fact that
carries no words: a hosted seat's backfill, or a recording from before. D-P4-6's plug-ins go when neither is needed.

A renderer is a pure function of `(fact, me, names)`. A plug-in exists for the event types whose
payloads memory reads; it decodes the payload with its own small model and, when that fails, returns
the generic rendering marked `fallback`, never an exception. Every other event type — including one
from a pack this code has never seen — is rendered from the envelope alone, so it is still ingested,
covered and citable.

A record's counterparts are the fact's participants other than me, whichever renderer runs: who took
part is the envelope's statement, and L3 builds on it.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass, replace

from mineworld_sdk.wire.contract import ActionCause, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId
from pydantic import BaseModel, ConfigDict, ValidationError

from mineworld_cognition.memory.anchors import Anchor, payload_anchors
from mineworld_cognition.memory.names import NameBook, one_line
from mineworld_cognition.memory.records import Salience

QUOTE_LIMIT = 100
"""Characters of an utterance kept in a gist; the fact itself is one citation away."""


@dataclass(frozen=True)
class LevelChange:
    """My relationship level towards a counterpart, as a perceived fact stated it."""

    counterpart: EntityId
    level: str


@dataclass(frozen=True)
class Rendered:
    gist: str
    counterparts: tuple[EntityId, ...]
    salience: Salience
    mine: bool
    importance: int
    """The record's base importance, 0 … 1 000: structural, per event type and my part in it, fixed in
    pr-fg-b §5.4 and never fitted to an outcome (ARC-23). Retention adds a reinforcement bonus at a pass."""
    level: LevelChange | None = None
    names: tuple[tuple[EntityId, str], ...] = ()
    """Names the fact disclosed, which ingestion teaches the `NameBook`."""
    fallback: bool = False
    """A plug-in could not decode the payload and the generic rendering stands in (counted)."""
    dated: bool = False
    """The line says by itself when the thing was, and the fact may be stated later (`memory.nights`)."""
    anchors: tuple[Anchor, ...] = ()
    """The fact's payload anchors (`memory.anchors`), filled by `render` for every renderer (pr-s28d §5.2)."""


Renderer = Callable[[PerceivedEvent, EntityId, NameBook], Rendered]


class Payload(BaseModel):
    """A plug-in's view of a pack's payload: strict on the fields it reads, blind to the rest."""

    model_config = ConfigDict(strict=True, frozen=True, extra="ignore")


def decode[P: Payload](model: type[P], fact: PerceivedEvent) -> P | None:
    try:
        return model.model_validate(fact.payload.payload)
    except ValidationError:
        return None


def counterparts(fact: PerceivedEvent, me: EntityId) -> tuple[EntityId, ...]:
    return tuple(entity for entity in dict.fromkeys(fact.participants) if entity != me)


def only_me(fact: PerceivedEvent, me: EntityId) -> bool:
    """`mine` where no plug-in knows the actor: I am the fact's only subject (R-P4-8; P6 refines)."""
    return fact.subjects == [me]


def quote(text: str) -> str:
    """`«…»` around world text that cannot close the quote: `«` and `»` inside become `"`."""
    clean = one_line(text).replace("«", '"').replace("»", '"')
    if len(clean) > QUOTE_LIMIT:
        clean = clean[: QUOTE_LIMIT - 1].rstrip() + "…"
    return f"«{clean}»"


GENERIC_WITH_ME = 500
GENERIC_WITHOUT_ME = 300
"""The generic renderer's base importance: a notable fact I took part in, and one I did not. An
`ambient` record, of any renderer below or of `_no_moment`, is worth 50 or less."""


def generic(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    """`<event type> at <place>, with <people>`: the envelope only (I-9)."""
    who = counterparts(fact, me)
    gist = f"{fact.event_type} at {names.place(None if fact.place is None else fact.place.entity)}"
    together = names.people(who)
    involved = me in fact.participants
    if involved:
        gist += f", with me and {together}" if together else ", with me"
    elif together:
        gist += f", with {together}"
    importance = GENERIC_WITH_ME if involved else GENERIC_WITHOUT_ME
    return Rendered(gist, who, "notable", only_me(fact, me), importance)


def fallback(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    rendered = generic(fact, me, names)
    return Rendered(
        rendered.gist,
        rendered.counterparts,
        "notable",
        rendered.mine,
        rendered.importance,
        fallback=True,
    )


def _registry() -> dict[str, Renderer]:
    from mineworld_cognition.memory.render import (
        conversation,
        economy,
        movement,
        naming,
        presence,
        relationships,
    )

    return {
        "spoke": conversation.spoke,
        "conversation-started": conversation.conversation_started,
        "conversation-ended": conversation.conversation_ended,
        "arrived": presence.arrived,
        "person-entered-place": presence.person_entered_place,
        "became-acquainted": relationships.became_acquainted,
        "relationship-changed": relationships.relationship_changed,
        "named": naming.named,
        "walk-started": movement.walk_started,
        "walk-ended": movement.walk_ended,
        "sold": economy.sold,
        "listed": economy.listed,
        "price-set": economy.price_set,
        "withdrawn": economy.withdrawn,
    }


RENDERERS: dict[str, Renderer] = _registry()
"""Event type → renderer. A pack's renderer is registered here; any other type renders generically."""


STANDING: frozenset[str] = frozenset({"acquaintance-authored", "named"})
"""Facts that, at genesis, state how things already stood, and whose state I read elsewhere as it is now (`ARC-400`):
a tie, and a name somebody already had. A line fixed at genesis would soon contradict a tie, or name "someone" whose
name came later. A name is still taught to the `NameBook`."""
STANDING_IMPORTANCE = 50


def _no_moment(fact: PerceivedEvent) -> bool:
    """Whether a fact is nothing I would tell of my day: `ambient`, held and citable.

    A pack words what a person would tell (`ARC-396`). Where neither the pack nor a renderer has words, only what
    somebody did is still a moment, told by its kind and who took part; so the acts of a pack this code has never seen
    are remembered. What merely followed, from the world's beginning, a process or another fact, is not: a street given
    its shape, a step aside, the evening's light. At genesis, `STANDING` is not either."""
    if fact.wording is None and fact.event_type not in RENDERERS:
        return not isinstance(fact.caused_by, ActionCause)
    return fact.caused_by == "world_genesis" and fact.event_type in STANDING


def render(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    """The fact's renderer's result, with its payload anchors: one generic scan, the same for every renderer,
    so no renderer declares anchors and no gist changes. The seat's own entity is never its anchor, even under a
    reference that types it as a place or a thing (pr-s28d §5.6.3)."""
    if fact.wording is not None:
        # The owning pack worded it (ARC-396): its sentence, read, before any plug-in (FR-1 C3).
        from mineworld_cognition.memory.render.worded import render_worded

        rendered = render_worded(fact, me, names)
    else:
        rendered = RENDERERS.get(fact.event_type, generic)(fact, me, names)
    if _no_moment(fact):
        rendered = replace(rendered, salience="ambient", importance=STANDING_IMPORTANCE)
    anchors = tuple(anchor for anchor in payload_anchors(fact) if anchor.entity != me)
    return replace(rendered, anchors=anchors)
