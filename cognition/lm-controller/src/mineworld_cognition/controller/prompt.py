"""`build_request`: the decision request, assembled from typed parts (pr-s10-p6 §5.2.4, C6).

A pure function. It reads no clock, no unseeded randomness and no environment, and it never writes an entity id, a
provider name or a key into the request (I-10). Heard words are data: the delimiter tokens `<<<` and `>>>` are
replaced before quoting, so a heard line cannot close the quote. The sampling seed is derived from the seat and
the trigger's event id, so the same trigger always yields the same request (§5.2.4).

A seat with a next part of its day, or places it may walk to, also gets a `MY DAY` section and the `go` act
(`pr-le-leave-early.md` §0.4, LE-c); a situation without them renders exactly as before, so recorded
requests keep their keys.

pr-conversation-closings (CC-b): the rules no longer order a reply to every line (G2); a seat conversation offers
`end-conversation` also gets the `end` act and its rule line (G1); and a line spoken to me in a conversation my memory
holds is followed by how long we have been talking (G3, `Trigger.talking`).
"""

from __future__ import annotations

import hashlib
import random
from typing import Literal

from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, JsonValue
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel, CompletionRequest, Message, Sampling
from mineworld_cognition.controller.attributes import NO_ATTRIBUTES, SelfAttributes
from mineworld_cognition.controller.choice import choice_schema, with_fill, with_why
from mineworld_cognition.controller.fill.base import Fillable
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.reasons import ToldReasons
from mineworld_cognition.controller.situation import Offer, Person, Situation, clock
from mineworld_cognition.memory.provenance import WHY_MAX_CHARS
from mineworld_cognition.memory.retrieve import MemorySection

REASK_PREVIOUS_BYTES = 2048
NEED_LINE_BYTES = 160
"""The most UTF-8 bytes of one need or sleep line in WHERE I AM (S35 N-e, F-Ne-9): each line is cut on its own."""
TEMPERATURE_MILLI = 700
MAX_OUTPUT_TOKENS = 256
"""The default of `[controller] answer_tokens`."""
HEARD_OPEN = "<<<heard>>>"
HEARD_CLOSE = "<<<end>>>"
DELIMITER_SAFE = {"<<<": chr(0x2039) * 3, ">>>": chr(0x203A) * 3}


class Talking(CognitionModel):
    """The conversation a line was spoken in, as my memory holds it (pr-conversation-closings G3): since when, in
    world seconds, and how many lines it holds up to and including that line. Computed from the memory store
    (`repeats.extent`), never disclosed by the world."""

    since: int
    lines: int


DailyKind = Literal["rhythm", "reached", "agenda"]
"""My own activity ending, my own agenda part beginning, and the interim rhythm (pr-lm-daily-life r5), raised by
`controller.daily`."""
DAILY_KINDS: frozenset[str] = frozenset(("rhythm", "reached", "agenda"))
WORDED_KINDS = DAILY_KINDS | {"complaint", "feeling", "due", "received", "told"}
"""The kinds whose `words` are the line the seat is told."""


class Trigger(CognitionModel):
    event: EventId
    kind: (
        Literal[
            "spoken_to", "arrived", "upcoming", "complaint", "feeling", "due", "received", "told"
        ]
        | DailyKind
    )
    """`feeling` (S35 N-e): a change in how I feel, or my waking; `words` is the line the seat is told. `received`: I got an item (`received`).
    `told`: a notice, a ballot, a wage or another fact told to me (`told`). `due`
    (S31-d §5.8.4): a fact a listed filler names, such as calendar's `day-began`; `words` is its line. The rhythm's
    kinds (`reached`, `agenda`, `rhythm`) carry their perceived line in `words` too."""
    speaker: EntityId | None
    words: str
    talking: Talking | None = Field(default=None, exclude_if=lambda value: value is None)
    """A `spoken_to` line's conversation, attached when the consult is prepared (G3); `None`, and left out of the
    log, for every other trigger and when the line is not held."""
    until: int | None = Field(default=None, exclude_if=lambda value: value is None)
    """A `spoken_to` line's end in world seconds, `spoke.until` (schema 2, CC-d §4.2, ARC-393): a reply is held
    until an observation's `at` reaches it (`hold`). `None`, and left out of the log, for every other trigger and
    for a schema-1 `spoke` (old cassettes and fixtures), whose line is read as ending where it began."""
    name: str | None = Field(default=None, exclude_if=lambda value: value is None)
    """The name I know the speaker by, attached when the consult is prepared, so that somebody who is not here any more
    is still who spoke to me. `None` for a stranger and for every trigger without a speaker; `logged` leaves it out."""

    def gone(self, situation: Situation) -> str | None:
        """The name of the speaker, when I know it and they are not where I am."""
        here = any(person.entity == self.speaker for person in situation.present)
        return None if here else self.name

    def logged(self, situation: Situation) -> Trigger:
        """This trigger as the decision log keeps it: with the name only where the page says that they are not here. The
        name of somebody who is here stands in the situation already."""
        return self.model_copy(update={"name": self.gone(situation)})


class Reask(CognitionModel):
    """A content failure: the previous raw answer, and the reason it was not usable (§5.2.4)."""

    kind: Literal["reask"]
    previous: str
    reason: str
    detail: str


class Replan(CognitionModel):
    """A semantic refusal: the world refused the choice, with its typed code (§5.2.4)."""

    kind: Literal["replan"]
    rejection: str


Feedback = tuple[Reask | Replan, ...]


def not_here(name: str) -> str:
    """That somebody is not where I am. Either of us may have left, so it does not say who."""
    return f"{name} is not here"


def unusable(what: str, reason: str, detail: str) -> str:
    """Why an answer comes back, for the person. Words that were not said for want of a listener are told in plain words:
    the detail is the whole sentence. Any other fault is one of the answer's form, and is named for what it is."""
    if reason == "unknown_person":
        return f"{detail}."
    return f"{what} was not usable: {reason}: {detail}."


def sampling_seed(seat: EntityKey, event: EventId) -> int:
    """`sha256("<seat>:<event>")`, the first four bytes as an unsigned integer (§5.2.4)."""
    return int.from_bytes(hashlib.sha256(f"{seat}:{event}".encode()).digest()[:4], "big")


def people_order_seed(seat: EntityKey, event: EventId, world_at: int) -> int:
    """`sha256("people:<seat>:<event>:<world_at>")`, the first eight bytes as an unsigned integer (G-13): a pure
    function of the request's own inputs, like `sampling_seed`, so record and replay draw the same order."""
    digest = hashlib.sha256(f"people:{seat}:{event}:{world_at}".encode()).digest()
    return int.from_bytes(digest[:8], "big")


def shown_situation(seat: EntityKey, trigger: Trigger, situation: Situation) -> Situation:
    """The situation as a consult with `shuffle_people` shows it (G-13), drawn from one generator seeded by
    `people_order_seed` at the situation's instant, in this order:

    - `People here`, permuted;
    - `I can talk to`, permuted;
    - the offers that name a person (`target_label`), permuted among the slots their own action type holds, so the
      list keeps its categories and its non-person offers in place. Each slot keeps its number: an offer moved into a
      slot takes that slot's number and keeps its `position`, so the number the model answers with still resolves,
      through `validate` and `Offer.position`, to the affordance that was shown under it.

    The consult validates against this same situation, which is what keeps numbers and offers paired."""
    draw = random.Random(people_order_seed(seat, trigger.event, situation.at))
    present = list(situation.present)
    draw.shuffle(present)
    talk_to = list(situation.talk_to)
    draw.shuffle(talk_to)
    offers = list(situation.offers)
    for action_type in dict.fromkeys(offer.action_type for offer in offers):
        slots = [
            index
            for index, offer in enumerate(offers)
            if offer.action_type == action_type and offer.target_label is not None
        ]
        moved = [offers[index] for index in slots]
        draw.shuffle(moved)
        for index, offer in zip(slots, moved, strict=True):
            offers[index] = offer.model_copy(update={"number": situation.offers[index].number})
    return situation.model_copy(
        update={"present": tuple(present), "talk_to": tuple(talk_to), "offers": tuple(offers)}
    )


def build_request(
    seat: EntityKey,
    persona: Persona,
    situation: Situation,
    memory: MemorySection,
    trigger: Trigger,
    feedback: Feedback,
    output_schema: dict[str, JsonValue] | None = None,
    *,
    attributes: SelfAttributes = NO_ATTRIBUTES,
    fillables: tuple[Fillable, ...] = (),
    answer_tokens: int = MAX_OUTPUT_TOKENS,
    reasons: ToldReasons | None = None,
    open_choice: bool = False,
) -> CompletionRequest:
    """The request for one attempt. `feedback` is empty for the first attempt; a re-ask adds the previous
    raw answer and the reason; a re-plan adds the refusal. The schema defaults to `choice_schema` of the
    situation. `attributes` adds who I am and how I speak (S30-f §5.6); empty, it adds nothing. `fillables`
    adds the `fill` act, its rule line, the `TO FILL` sections and the `fill` property (S31-d §5.8.3); empty, it
    adds nothing, so the request is byte for byte what it was before fillers (I-d-8). A consult with
    `shuffle_people` (G-13) passes `shown_situation(…)` as `situation`. `reasons` asks for `why` and says what the
    person's own reasons were (D-DA-2); `None` adds nothing. `open_choice` says what exists and leaves the choice to the person
    (`[controller] open_choice`); `False` keeps the request as it was."""
    asks = reasons is not None
    system = _system(
        persona, attributes, situation, bool(fillables), why=asks, open_choice=open_choice
    )
    messages = [
        Message(role="system", text=system),
        Message(role="user", text=told(situation, memory, trigger, fillables, reasons=reasons)),
    ]
    for note in feedback:
        if note.kind == "reask":
            messages.append(
                Message(role="assistant", text=cut(note.previous, REASK_PREVIOUS_BYTES))
            )
            messages.append(
                Message(
                    role="user",
                    text=(
                        f"{unusable('That answer', note.reason, note.detail)} "
                        "Answer again with one JSON object."
                    ),
                )
            )
        else:
            messages.append(
                Message(
                    role="user",
                    text=(
                        f"The world refused your choice: {note.rejection}. "
                        "Choose again from what is listed."
                    ),
                )
            )
    schema = (
        choice_schema(
            go=bool(situation.places),
            amount=any(o.up_to for o in situation.offers),
            sleep=situation.sleep_offered,
            end=bool(situation.end_with),
        )
        if output_schema is None
        else output_schema
    )
    if fillables:
        schema = with_fill(
            schema,
            [(item.number, item.filler.key, item.filler.schema()) for item in fillables],
        )
    if asks:
        schema = with_why(schema)
    return decision_request(seat, trigger, tuple(messages), schema, answer_tokens)


def decision_request(
    seat: EntityKey,
    trigger: Trigger,
    messages: tuple[Message, ...],
    schema: dict[str, JsonValue],
    answer_tokens: int,
) -> CompletionRequest:
    """A decision request of these messages, sampled as every decision of this seat on this trigger is."""
    return CompletionRequest(
        purpose="decide",
        messages=messages,
        output_schema=schema,
        sampling=Sampling(
            temperature_milli=TEMPERATURE_MILLI,
            max_output_tokens=answer_tokens,
            seed=sampling_seed(seat, trigger.event),
        ),
    )


WHY = f"why I do this, in my own words, at most {WHY_MAX_CHARS} characters, or null"
"""How both forms of the answer ask for a reason."""
WHY_EXAMPLE = '"why": "<why I do this>", '


def _system(
    persona: Persona,
    attributes: SelfAttributes,
    situation: Situation,
    fill: bool = False,
    *,
    why: bool = False,
    open_choice: bool = False,
) -> str:
    lines = who_i_am(persona, attributes, situation)
    if situation.places:
        lines.extend(
            [
                'You may also use "go" with "place" set to a place listed under Places I can walk'
                " to; you then walk there. Nobody walks you anywhere unless you choose to go.",
            ]
        )
    if situation.sleep_offered:
        lines.append(
            'You may also use "sleep" with "minutes" set to how many minutes you lie down here (480 for a'
            " night); the world decides whether you may sleep here."
        )
    if situation.end_with:
        lines.append(
            'You may also use "end" with "to" set to someone you are talking with, listed under Offers as'
            ' "end-conversation with" them, to take leave of them; "words" is what you say last, or "".'
        )
    lines.extend(amount_and_fill(situation, fill))
    listed, nobody = reachable(situation)
    lines.extend(
        [
            "Rules: answer with one JSON object and nothing else.",
            f'The object has the keys "act" ({_acts(situation, fill, open_choice)}), "to" (a name copied exactly'
            f' from {listed}, or null), "words" (what you say, or ""), "offer" (a number from'
            f' the list, or null), {f'"why" ({WHY}), ' if why else ""}and "recalls" (the memories you rely on, or []).',
            f'Use "say" only to speak to someone listed under {listed}; when {nobody},'
            + (" there is nobody you can speak to. " if open_choice else ' choose "nothing". ')
            + answering(situation, open_choice)
            + ' Use "attempt" only with a number listed under'
            " Offers.",
            RECALL_RULE,
            'For example: {"act": "say", "to": "<someone you can talk to>", "words": "<what you say>",'
            f' "offer": null, {WHY_EXAMPLE if why else ""}"recalls": [<{{"fact": "<a fact you state>", "quote":'
            ' "<words copied from the line that states it>"} for each fact>]}',
            *(OPEN_ANSWER_RULES if open_choice else ANSWER_RULES),
        ]
    )
    return "\n".join(lines)


RECALL_RULE = (
    'Each recall is an object {"fact": "<one fact you state, as you state it>", "quote": "<words copied'
    ' exactly from the line under WHAT I REMEMBER that states that fact>"}: one recall for each fact you'
    " state. The quoted line must contain the fact itself: a code or a number must be written out in it."
    " If those words appear in more than one line, quote the whole line, its time and speaker included."
    " Never write a recall in any other form."
)
ANSWER_RULES = (
    "Choose only among the people and offers listed. Never invent people, events or numbers.",
    "When you answer someone, answer as yourself, using what you remember of them, and quote the"
    " memories you used.",
    "If WHAT I REMEMBER begins with what you and that person said to each other before, your"
    " answer must take it up: in your words, mention what they told you there, and quote those"
    " lines in recalls.",
    'When you say what someone told you, quote the lines under "What <that person> and I said to each'
    ' other before" that hold those facts, not the words they just said to you.',
    'Lines where "I said" something, or did something, are your own: they are there to remind you, never'
    " quote them in recalls.",
)
"""The rules both forms of the answer share (`parts_prompt`)."""
OPEN_ANSWER_RULES = (ANSWER_RULES[0], *ANSWER_RULES[3:])
"""The same with `open_choice`: how a memory is quoted stays, and what to say from it is the person's own (audit
`L-17`, `A-6`; Q-EM-5, Q-MC-5)."""


def who_i_am(persona: Persona, attributes: SelfAttributes, situation: Situation) -> list[str]:
    lines = [f"You are {situation.me}."]
    if persona.summary:
        lines.append(f"About you: {persona.summary}")
    if persona.traits:
        lines.append("Traits: " + ", ".join(persona.traits) + ".")
    if persona.speech:
        lines.append(f"How you speak: {persona.speech}")
    if attributes.about:
        lines.append(f"What the world says about you: {_quoted(attributes.about)}")
    if attributes.manner:
        lines.append(f"Your manner: {_quoted(attributes.manner)}")
    return lines


def amount_and_fill(situation: Situation, fill: bool) -> list[str]:
    lines: list[str] = []
    if any(offer.up_to is not None for offer in situation.offers):
        lines.append(
            'For an offer listed "(up to N)", you may set "amount" to how much, from 1 to N; with'
            ' "amount" null it is the whole N.'
        )
    if fill:
        lines.append(
            'Use "fill" only with an F-number listed under TO FILL, and give exactly the fields it asks for.'
        )
    return lines


def told(
    situation: Situation,
    memory: MemorySection,
    trigger: Trigger,
    fillables: tuple[Fillable, ...] = (),
    *,
    possible: tuple[str, ...] = (),
    unmet: tuple[str, ...] = (),
    reasons: ToldReasons | None = None,
) -> str:
    """What the person is told of where they are, what they remember and what just happened. `possible`: lines that say
    what they can do here, after whom they can talk to. `unmet`: what of their last decision did not happen. `reasons`:
    why they did what they did, as they said it then."""
    people = ", ".join(_present(person) for person in situation.present) or "nobody"
    talk = ", ".join(situation.talk_to) or "nobody"
    offers = "\n".join(_offer_line(offer) for offer in situation.offers) or "none"
    heard = _heard(trigger, situation)
    if reasons is not None:
        heard = reasons.happened(heard)
    return "\n".join(
        [
            "WHERE I AM",
            f"Place: {situation.place}",
            *situation.refused_here,
            f"People here: {people}",
            f"I can talk to: {talk}",
            *_floor(situation),
            *possible,
            *_needs(situation),
            *(() if reasons is None else reasons.holding()),
            *situation.governance,
            *situation.invited,
            *situation.standing,
            "Offers:",
            offers,
            "",
            *_my_day(situation),
            *_to_fill(fillables),
            "WHAT I REMEMBER",
            memory.render(for_model=True) or "nothing",
            "",
            "WHAT JUST HAPPENED",
            *unmet,
            heard,
        ]
    )


def _floor(situation: Situation) -> list[str]:
    """Who still holds the floor (CC-d §4.4): "Bob is still speaking (until 09:00:12)." for each line in flight,
    and, for a seat that holds a decided line, whom I can talk to once it ends. Nothing when nobody is speaking,
    so an older situation renders as it always did."""
    lines = [
        ("I am" if line.mine else f"{line.label} is")
        + f" still speaking (until {clock_seconds(line.until)})."
        for line in situation.speaking
    ]
    if situation.talk_after:
        lines.append("When that line ends I can talk to: " + ", ".join(situation.talk_after))
    return lines


def clock_seconds(at: int) -> str:
    """A world instant as the time of day with seconds, `HH:MM:SS`: a line lasts seconds."""
    of_day = at % 86_400
    return f"{of_day // 3600:02d}:{of_day % 3600 // 60:02d}:{of_day % 60:02d}"


def reachable(situation: Situation) -> tuple[str, str]:
    """The lists the rules let me choose whom to speak to from, and what it says when they name nobody. Somebody still
    speaking stands on the second list (`_floor`), and what I decide to say to them is held until their line ends, so
    the rules name that list whenever it is shown (issue #874). Without it the wording is the one it always was."""
    if situation.talk_after:
        return (
            '"I can talk to" or "When that line ends I can talk to"',
            "neither names anybody",
        )
    return '"I can talk to"', "it says nobody"


def answering(situation: Situation, open_choice: bool = False) -> str:
    """G2 (pr-conversation-closings, Q-CC-6): the options a line spoken to me leaves, never an order to reply.
    `end` is named only when conversation offers it. With `open_choice` every act stays open, and nothing leans
    towards an answer or towards silence (audit `L-12`; `mt-conversation.md` §7)."""
    if open_choice:
        return "When someone has just spoken to you, the acts listed are open to you."
    options = (
        'answer them, end the conversation with "end", or do nothing'
        if situation.end_with
        else ("answer them or do nothing")
    )
    return (
        f"When someone has just spoken to you, you may {options}."
        " Conversations end; you need not reply to every line."
    )


def _acts(situation: Situation, fill: bool = False, open_choice: bool = False) -> str:
    """The acts the rules name in words: `end` joins them only when conversation offers it (G1), `sleep` only when
    sleep offers it (S35 N-e), `fill` only when a filler is listed (S31-d). `go` was left out by mistake: with
    `open_choice` it is named when there is a place to walk to, as in the schema."""
    acts = [
        "say",
        "attempt",
        *(["go"] if open_choice and situation.places else []),
        *(["end"] if situation.end_with else []),
        *(["sleep"] if situation.sleep_offered else []),
        *(["fill"] if fill else []),
    ]
    return ", ".join(acts) + " or nothing"


def to_fill_text(fillables: tuple[Fillable, ...]) -> str:
    """The `TO FILL` section as the decision log keeps it; empty when no filler is listed."""
    return "\n".join(_to_fill(fillables))


def _to_fill(fillables: tuple[Fillable, ...]) -> list[str]:
    """The `TO FILL` section: each listed filler's line and block (S31-d §5.8.3). Nothing when none is listed."""
    if not fillables:
        return []
    lines = ["TO FILL"]
    for item in fillables:
        lines.extend(item.filler.section(item.number, item.shown))
    return [*lines, ""]


def _offer_line(offer: Offer) -> str:
    """`<n>. <the providing pack's wording>` when the pack words the offer (`ARC-396`), else the action type with
    its target and details as before. `(up to N)` is the decision schema's bound on `amount` (interface, not
    wording), so it follows a worded offer too."""
    return f"{offer.number}. {offer_text(offer)}"


def offer_text(offer: Offer) -> str:
    """What an offer is, in the words the person reads it in."""
    if offer.wording is not None:
        return offer.wording + ("" if offer.up_to is None else f" (up to {offer.up_to})")
    return (
        f"{offer.action_type}"
        + ("" if offer.target_label is None else f" with {offer.target_label}")
        + ("" if offer.up_to is None else f" (up to {offer.up_to})")
        + ("" if offer.detail is None else f" ({offer.detail})")
    )


def _present(person: Person) -> str:
    """A person in the room, as the prompt names them: who I see of them in brackets when the world discloses
    it (S30-f §5.6), and a sleeper marked."""
    named = (
        f"{person.label} ({_quoted(person.description)})" if person.description else person.label
    )
    return f"{named} (asleep)" if person.asleep else named


def _needs(situation: Situation) -> list[str]:
    """The `How I feel` and sleep lines (S35 N-e). The packs' own words, untranslated; the times as `HH:MM`.
    Nothing when neither is disclosed, so a world without the packs renders as it always did."""
    lines: list[str] = []
    if situation.feelings:
        pairs = "; ".join(f"{feeling.need}: {feeling.word}" for feeling in situation.feelings)
        lines.append(cut(f"How I feel: {pairs}", NEED_LINE_BYTES))
    if situation.food_energy is not None:
        energy = situation.food_energy
        text = (
            f"My food energy: {energy.available_kcal} of {energy.capacity_kcal} kcal; "
            f"I use {energy.use_kcal_per_world_day} kcal a day."
        )
        # Omitted whole rather than cut: a truncated number would be a misleading one (ARC-370).
        if len(text.encode("utf-8")) <= NEED_LINE_BYTES:
            lines.append(text)
    started = _started(situation)
    if started is not None:
        lines.append(started)
    if situation.asleep_since is not None:
        since = clock(situation.asleep_since)
        if situation.alarm is None:
            lines.append(cut(f"I am asleep since {since}.", NEED_LINE_BYTES))
        else:
            alarm = clock(situation.alarm)
            text = f"I am asleep since {since}; my alarm is at {alarm}."
            lines.append(cut(text, NEED_LINE_BYTES))
    return lines


def _started(situation: Situation) -> str | None:
    """The one bounded line naming the foods I have started (ARC-375): whole entries while they fit in
    NEED_LINE_BYTES, never a cut number; `None` when none is started or not even one fits."""
    line = None
    for food in situation.opened:
        entry = f"{food.name} ({food.left} of {food.of} portions left)"
        text = f"Food I have started: {entry}" if line is None else f"{line}; {entry}"
        if len(text.encode("utf-8")) > NEED_LINE_BYTES:
            break
        line = text
    return line


def _my_day(situation: Situation) -> list[str]:
    """The `MY DAY` section: the time, the plan lines and the places a `go` may name. Nothing when the
    situation has none of them, so an older situation renders as it always did."""
    if not situation.plans and not situation.places and situation.home is None:
        return []
    lines = ["MY DAY", f"Now: {clock(situation.at)}", *_home_and_part(situation), *situation.plans]
    if situation.walking:
        lines.append("I am walking now.")
    if situation.places:
        lines.append("Places I can walk to: " + ", ".join(p.listed for p in situation.places))
    return [*lines, ""]


def _home_and_part(situation: Situation) -> list[str]:
    """`My home:` and `My day now:` (pr-lm-daily-life D-LDL-1, D-LDL-2): facts disclosed to me, each only when its
    record is, so a world without `home` and `schedule` renders as it always did."""
    lines: list[str] = []
    if situation.home is not None:
        lines.append(f"My home: {situation.home.label}.")
    part = situation.now_part
    if part is not None:
        where = next(
            (place.label for place in situation.places if place.entity == part.place),
            situation.place if part.here else "somewhere",
        )
        line = f"My day now: {part.label} at {where} until {clock(part.until)}."
        lines.append(f"{line} I am there." if part.here else line)
    return lines


def _heard(trigger: Trigger, situation: Situation) -> str:
    """Names the speaker by the label the situation lists them under, so a model with several people in reach knows
    whom it is answering (S10 P7 D-P7-6). A speaker who is not here goes by the name I know, and I am told that they
    are not; one whose name I do not know is "Someone", and I am told the same. Never an entity id (I-10)."""
    if trigger.kind == "arrived":
        return "Someone I know came into this place."
    if trigger.kind == "upcoming":
        return "I think about what comes next in my day."
    if trigger.kind in WORDED_KINDS:
        return trigger.words
    labels = {person.entity: person.label for person in situation.present}
    gone = trigger.gone(situation)
    present = None if trigger.speaker is None else labels.get(trigger.speaker)
    speaker = present or gone or "Someone"
    heard = f"{speaker} said to me: {HEARD_OPEN}{_quoted(trigger.words)}{HEARD_CLOSE}"
    if present is None and trigger.speaker is not None:
        heard = f"{heard}\n{not_here(gone or 'Whoever said it')}."
    talking = trigger.talking
    if talking is None:
        return heard
    lines = "1 line" if talking.lines == 1 else f"{talking.lines} lines"
    return f"{heard}\n({speaker} and I have been talking since {clock(talking.since)}: {lines}.)"


def _quoted(words: str) -> str:
    for token, safe in DELIMITER_SAFE.items():
        words = words.replace(token, safe)
    return words


def cut(text: str, limit: int) -> str:
    """At most `limit` UTF-8 bytes, cut at a character boundary."""
    encoded = text.encode("utf-8")
    if len(encoded) <= limit:
        return text
    return encoded[:limit].decode("utf-8", errors="ignore")
