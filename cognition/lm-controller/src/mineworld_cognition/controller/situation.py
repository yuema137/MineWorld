"""`Situation`: what the observer can see and do, in labels the model may use (pr-s10-p6 §5.2.2, C5).

The model never sees an entity id. People get labels from the name book (`NameBook.person`); equal names are
suffixed ` (2)`, ` (3)` in ascending `EntityId` order, so the labels are unique and deterministic. Offers are
the observation's *available, complete* affordances (`ARC-34`), numbered from 1 in observation order; each keeps
its index into `observation.affordances`, so `intent.py` can re-locate it in the newest observation. `talk_to`
reads the server's verdict (`available`) and computes nothing. Pure: no clock, no randomness (I-3).

`plans` (`pr-le-leave-early.md` §0.4 item 1, LE-c C3) states the next part of my day as schedule discloses it
(`agenda.next`) and, for a punctual part, about how long the way there takes, from movement's `ways` at the
seat's own walking speed (`gait`, `mineworld_sdk.ways`; a stride a world second, `ARC-391`). It
states facts only and gives no advice about when to leave. `places` are the places a `go` may name: those in
`ways`, then the next part's place if it is not among them, labelled from the name book and made unique.

`speaking` (CC-d §4.2, ARC-393) passes on conversation's `speaking { until }` disclosure: who still holds the
floor, so the prompt can say "Bob is still speaking". `talk_after`, for a seat that holds a decided line (the
hosted seat), lists those whose `talk` the world refuses `busy` for a line in flight; it reads the offer and the
disclosure only.

`home` and `now_part` (`pr-lm-daily-life.md` D-LDL-1, D-LDL-2): my own `home` record names the place that is my
home, labelled `my home`, or `<name> (my home)` once the name book holds its name (pr-home-pack §7: no second route
for a name); it is always among `places`. `now_part` is the part of my day in force now, as schedule discloses my
agenda to me, and whether I am at its place. A world without the records renders exactly as before.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from itertools import chain
from typing import Any, NamedTuple, cast

from mineworld_sdk import door_names, place_uses, ways
from mineworld_sdk.wire.contract import Observation, PlaceId, Wording
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, JsonValue
from pydantic import Field, ValidationError

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.attributes import description
from mineworld_cognition.memory.anchors import ANCHOR_KINDS, Anchor
from mineworld_cognition.memory.names import NameBook, one_line, place_kind
from mineworld_cognition.memory.render import worded
from mineworld_cognition.memory.scopes.interface import Tie

DISPLAY_NAME_COMPONENT = "display-name"
PASSAGES_COMPONENT = "passages"
ACQUAINTANCES_COMPONENT = "acquaintances"
PLACE = "place"
AGENDA_COMPONENT = "agenda"
HOME_COMPONENT = "home"
HOME_SCHEMA = 1
MY_HOME = "my home"
SLEEP_UNTIL = ActionTypeId("sleep-until")
WALKING_COMPONENT = "walking"
NEEDS_COMPONENT = "needs"
NEEDS_SCHEMAS = (2, 3)
"""The `needs` record schemas a food-energy reserve is read from: 2 (ARC-370) and 3, which is 2 plus
`portions` on a kind's entry (ARC-375)."""
OPENED_COMPONENT = "opened-units"
ITEM_CATALOGUE = "item-catalogue"
UNITS_COMPONENT = "units"
ASLEEP_COMPONENT = "asleep"
EMPLOYMENT_COMPONENT = "employment"
SHIFT_LABEL = "work"
BALLOTS_COMPONENT = "ballots"
SENT_INVITATIONS_COMPONENT = "sent-invitations"
RECOLLECTION_COMPONENT = "recollection"
SLEEP = ActionTypeId("sleep")
TALK = ActionTypeId("talk")
END_CONVERSATION = ActionTypeId("end-conversation")
DAY_S = 86_400


class Person(CognitionModel):
    label: str
    entity: EntityId
    asleep: bool = False
    """Whether sleep discloses this person as asleep (`asleep`, S35 N-e): a fact, shown as `(asleep)`."""
    description: str = Field(default="", exclude_if=lambda value: value == "")
    """Who I see (S30-f §5.6): the person's `observed` attributes, composed from their own entity record; empty
    when none are disclosed, and then left out of the log so an older log reads the same."""


class Feeling(CognitionModel):
    """One need of mine and the pack's word for it now (`needs`' `words` map, in the record's order)."""

    need: str
    word: str


class FoodEnergy(CognitionModel):
    """My food-energy reserve in kcal, as `needs` computed it for me (ARC-370): passed on, never computed."""

    available_kcal: int
    capacity_kcal: int
    use_kcal_per_world_day: int


class OpenedFood(CognitionModel):
    """A food I have started eating, as inventory's `opened-units` discloses it to me (ARC-375): its name
    from the place's `item-catalogue`, and how many of its portions remain. Passed on, never computed."""

    name: str
    left: int
    of: int


class Offer(CognitionModel):
    number: int
    action_type: ActionTypeId
    target_label: str | None
    position: int
    up_to: int | None = None
    """The integer `amount` the complete affordance carries, when it carries one: the most the model may
    choose (an LM boss's `penalize`, `pr-le-leave-early.md` §0.5). Read from the payload; never a rule."""
    wording: str | None = Field(default=None, exclude_if=lambda value: value is None)
    """The providing pack's sentence for the offer, read with my names (`ARC-396`): `buy one newspaper for $2.00
    here`. When present the prompt shows it instead of the action type and its details; `None`, and left out of the
    log, for an offer its pack does not word."""
    detail: str | None = Field(default=None, exclude_if=lambda value: value is None)
    """When a complete `sleep-until` offer ends (D-LDL-3). `None`, and left out of the log, for every other offer.
    A governance offer's choice is governance's own wording since FR-1 (`ARC-396`), so it is no longer composed
    here."""


class Place(CognitionModel):
    """A place a `go` may name: its label in the prompt, and its id (never shown)."""

    label: str
    entity: EntityId
    kind: str = Field(default="", exclude_if=lambda value: not value)
    """What kind of place it is, by its tags (`public/shop/store`), when the label does not say it: every person knows
    the kind of each place they can walk to, and a name alone does not tell it (`ARC-281`)."""

    uses: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """What I can do there, when the place is mine: the sentences of the packs that provide it (`ARC-417`)."""

    @property
    def name(self) -> str:
        """The label without its own ` (my home)`: `The Flats`."""
        return self.label.removesuffix(f" ({MY_HOME})")

    @property
    def beside(self) -> str:
        """What the list shows in brackets behind the name: `my home` or the kind, then the uses. Empty when nothing."""
        first = self.kind if self.name == self.label else MY_HOME
        said = [each for each in (first, *self.uses) if each]
        return f"({'; '.join(said)})" if said else ""

    @property
    def listed(self) -> str:
        """How the list of places shows it: `The Daily Bean (cafe/public)`, and behind the kind what I can do there."""
        return f"{self.name} {self.beside}".rstrip()


class NextPart(CognitionModel):
    """The next part of my day, as schedule discloses it (`agenda.next`), with the way's estimate."""

    label: str
    place: EntityId
    from_at: int
    punctual: bool
    minutes: int | None
    """About how many world minutes the way takes at the seat's cadence; `None` when it is not in `ways`."""


class SpeakingNow(CognitionModel):
    """A person conversation discloses as speaking (`speaking { until }`, CC-d §4.2, ARC-393): their line ends at
    `until`, in world seconds. `mine` when it is my own line. The world clears the record at `until`; the
    instant is used for wording only, never to decide."""

    label: str
    until: int
    mine: bool = Field(default=False, exclude_if=lambda value: not value)


class CurrentPart(CognitionModel):
    """The part of my day in force now, as schedule discloses my agenda to me (D-LDL-2), and whether I am at its
    place. A habit I may ignore (CORE_CONCEPTS §14.1), never an order."""

    label: str
    place: EntityId
    since: int
    until: int
    here: bool


class Situation(CognitionModel):
    me: str
    place: str
    at: int
    present: tuple[Person, ...]
    talk_to: tuple[str, ...]
    offers: tuple[Offer, ...]
    plans: tuple[str, ...] = ()
    places: tuple[Place, ...] = ()
    next: NextPart | None = None
    walking: bool = False
    feelings: tuple[Feeling, ...] = ()
    """My needs and the pack's words for them, as `needs` discloses them to me (S35 N-e); empty when none."""
    food_energy: FoodEnergy | None = Field(default=None, exclude_if=lambda value: value is None)
    """My food-energy reserve, in a world whose hunger is one (ARC-370); `None` otherwise, and then left out
    of the log so an older log reads the same."""
    opened: tuple[OpenedFood, ...] = Field(default=(), exclude_if=lambda value: not value)
    """The foods I have started eating (ARC-375); empty, and left out of the log, when none."""
    asleep_since: int | None = None
    """When I fell asleep, in world seconds, while sleep discloses me as asleep; `None` when I am awake."""
    alarm: int | None = None
    """When my alarm rings, while I sleep and sleep discloses it (to the sleeper only)."""
    sleep_offered: bool = False
    """Whether sleep offers me `sleep` now (S35 N-e): the act takes `minutes`, so its offer is never complete."""
    refused_here: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """Why I may not do something here, in the words of the pack that refuses it: `I may not sleep here: this is not my
    home, …` (`ARC-416`). Empty, and left out of the log, when no refused offer says why."""
    end_with: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """The people conversation offers me `end-conversation` with now, by label (pr-conversation-closings G1): the
    partners of my running, unparted conversations. Empty, and left out of the log, when none is offered."""
    governance: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """The provisions and my open ballots, as `governance` discloses them to me (ARC-380), one line each;
    empty, and left out of the log, in a world without governance."""
    invited: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """The invitations I made that still stand, as group-activity discloses them to me (operator,
    2026-12-22), one line each; empty, and left out of the log, when none does."""
    standing: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """What a record about me says in its owner's words, one line for each entry: an invitation to stay the night, made to
    me or by me (`ARC-416`). Empty, and left out of the log, when no record's entries are worded."""
    speaking: tuple[SpeakingNow, ...] = Field(default=(), exclude_if=lambda value: not value)
    """Who is still speaking, me included, as conversation discloses it (`speaking`, CC-d §4.2): the floor is
    theirs until their line ends. Empty, and left out of the log, when nobody is."""
    talk_after: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """With `holding` only (the hosted seat, CC-d §4.4): the people the world refuses me `talk` with as `busy`
    while they or I are disclosed speaking. A line to them is held until the line in flight ends, then sent
    on the world's re-offer (`hold`). Empty, and left out of the log, otherwise."""
    home: Place | None = Field(default=None, exclude_if=lambda value: value is None)
    """My home as my own `home` record names it, with the label it has under `places` (D-LDL-1); `None`, and left
    out of the log, without the record."""
    now_part: CurrentPart | None = Field(default=None, exclude_if=lambda value: value is None)
    """The part of my day in force now (D-LDL-2); `None`, and left out of the log, without an agenda."""

    def place_called(self, answer: str | None) -> Place | None:
        """The listed place an answer names: by its label, as the list shows it, or by its name with everything in brackets
        left out. In this order: a label may look like another place with its brackets."""
        by_label = ((place.label, place) for place in self.places)
        as_shown = ((place.listed, place) for place in self.places)
        by_name = ((place.name, place) for place in self.places)
        return next(
            (place for shown, place in chain(by_label, as_shown, by_name) if shown == answer), None
        )

    @staticmethod
    def of(
        observation: Observation,
        names: NameBook,
        *,
        locale: str = "en",
        holding: bool = False,
        elsewhere_only: bool = False,
    ) -> Situation:
        """`locale` is the seat's language for the people's descriptions (S30-k): the world's offered locale of
        it, else English. How long a way takes follows from the seat's disclosed walking speed (`ARC-391`).
        `holding` is whether the seat can hold a decided line until the floor is free (the hosted seat; a lockstep
        consult is made at one instant and cannot): then a person whose `talk` is refused only for a line in
        flight is in `talk_after`. `elsewhere_only` leaves the place I stand in out of `places`, as `ways` does: the
        part of my day in force and my home are added to them, and I may be there already (#945)."""
        learn_from(observation, names)
        people = _people(observation)
        labels = _labels(people, names)
        here_id = None if observation.self_location is None else observation.self_location.place
        here = names.place(None if here_id is None else here_id.entity)
        present = sorted(
            (
                Person(
                    label=labels[entity],
                    entity=entity,
                    asleep=_asleep_record(observation, entity) is not None,
                    description=description(observation, entity, locale),
                )
                for entity in people
                if entity != observation.observer and _is_at(observation, entity, here_id)
            ),
            key=lambda person: (person.label, person.entity),
        )
        talk_to: list[str] = []
        for affordance in observation.affordances:
            if affordance.action_type != TALK or not affordance.available:
                continue
            label = None if affordance.target is None else labels.get(affordance.target)
            if label is not None and label not in talk_to:
                talk_to.append(label)
        end_with: list[str] = []
        for affordance in observation.affordances:
            if affordance.action_type != END_CONVERSATION or not affordance.available:
                continue
            label = None if affordance.target is None else labels.get(affordance.target)
            if label is not None and label not in end_with:
                end_with.append(label)
        speaking = _speaking(observation, labels)
        talk_after = _talk_after(observation, labels, speaking) if holding else ()
        ballots = _ballots(observation)
        kinds = item_names(observation)
        offers = tuple(
            Offer(
                number=number,
                action_type=affordance.action_type,
                target_label=(
                    _payload_person(affordance.payload, labels, names)
                    if affordance.target is None
                    else labels.get(affordance.target)
                ),
                position=position,
                up_to=_amount(affordance.payload),
                wording=None
                if affordance.wording is None
                else worded.read(affordance.wording, names, kinds).text,
                detail=_sleep_until_detail(affordance.action_type, affordance.payload),
            )
            for number, (position, affordance) in enumerate(
                (
                    (position, affordance)
                    for position, affordance in enumerate(observation.affordances)
                    if affordance.available and affordance.payload is not None
                ),
                start=1,
            )
        )
        my_sleep = _asleep_record(observation, observation.observer)
        known_ways = ways.of(observation)
        next_part = _next_part(observation, known_ways, ways.speed(observation))
        home_id = _home(observation)
        now_part = _now_part(observation, here_id)
        extras = (
            None if next_part is None else next_part.place,
            None if now_part is None or now_part.here else now_part.place,
        )
        places = _places(known_ways, extras, names, home_id, _kinds(observation, known_ways))
        places = _with_uses(places, observation)
        home = next((place for place in places if place.entity == home_id), None)
        return Situation(
            me=labels.get(observation.observer, names.person(observation.observer)),
            place=here
            if home is None or here_id is None or here_id.entity != home_id
            else home.label,
            at=observation.at,
            present=tuple(present),
            talk_to=tuple(talk_to),
            end_with=tuple(end_with),
            offers=offers,
            plans=_plans(next_part, places),
            places=tuple(p for p in places if p.entity != here_id.entity)
            if elsewhere_only and here_id is not None
            else places,
            next=next_part,
            walking=component(observation, WALKING_COMPONENT) is not None,
            feelings=_feelings(observation, locale),
            food_energy=_food_energy(observation),
            opened=_opened(observation),
            asleep_since=None if my_sleep is None else my_sleep.since,
            alarm=None if my_sleep is None else my_sleep.alarm,
            sleep_offered=any(
                a.action_type == SLEEP and a.available for a in observation.affordances
            ),
            refused_here=_refused_here(observation, names, kinds),
            governance=_governance(ballots, names),
            invited=_invited(observation, labels, names),
            standing=_standing(observation, names, kinds),
            speaking=speaking,
            talk_after=talk_after,
            home=home,
            now_part=now_part,
        )


SPEAKING_COMPONENT = "speaking"
BUSY = "busy"


def _speaking(observation: Observation, labels: dict[EntityId, str]) -> tuple[SpeakingNow, ...]:
    """Every perceived person conversation discloses as speaking, in observation order (CC-d §4.2)."""
    found: list[SpeakingNow] = []
    for entity in observation.entities:
        until = speaking_until(observation, entity.id)
        label = labels.get(entity.id)
        if until is not None and label is not None:
            found.append(
                SpeakingNow(label=label, until=until, mine=entity.id == observation.observer)
            )
    return tuple(found)


def speaking_until(observation: Observation, entity: EntityId) -> int | None:
    """When `entity`'s line in flight ends, from its disclosed `speaking { until }`; `None` when not speaking."""
    for perceived in observation.entities:
        if perceived.id != entity:
            continue
        for record in perceived.components:
            payload = record.payload
            if record.component_type == SPEAKING_COMPONENT and isinstance(payload, dict):
                return whole(payload.get("until"))
    return None


def _talk_after(
    observation: Observation, labels: dict[EntityId, str], speaking: tuple[SpeakingNow, ...]
) -> tuple[str, ...]:
    """The people whose `talk` the world refuses `busy` while they or I are disclosed speaking: the floor, which
    the world frees at the line's end (CC-d §4.3). Read from the offers and the disclosure; no rule is applied."""
    if not speaking:
        return ()
    me_speaking = any(line.mine for line in speaking)
    found: list[str] = []
    for affordance in observation.affordances:
        target = affordance.target
        if (
            affordance.action_type != TALK
            or target is None
            or affordance.unavailable_reason != BUSY
        ):
            continue
        label = labels.get(target)
        if label is None or label in found:
            continue
        if me_speaking or speaking_until(observation, target) is not None:
            found.append(label)
    return tuple(found)


def _refused_here(
    observation: Observation, names: NameBook, kinds: dict[EntityId, str]
) -> tuple[str, ...]:
    """The sentences of the refused offers that say why. An offer worded as something to choose carries its payload, so a
    refused one with words, no payload and nobody it is directed at can only be saying why it is refused. No action and
    no reason is named here."""
    return tuple(
        dict.fromkeys(
            worded.read(affordance.wording, names, kinds).text
            for affordance in observation.affordances
            if not affordance.available
            and affordance.payload is None
            and affordance.target is None
            and affordance.wording is not None
        )
    )


def _payload_person(payload: JsonValue, labels: dict[EntityId, str], names: NameBook) -> str | None:
    """The person an untargeted complete offer names in its payload (employment's `penalize` names the
    employee there, so a manager may act from anywhere): the first top-level person reference."""
    if not isinstance(payload, dict):
        return None
    for value in payload.values():
        if isinstance(value, dict) and value.get("entity_type") == "person":
            entity = value.get("entity")
            if isinstance(entity, str):
                return labels.get(EntityId(entity), names.person(EntityId(entity)))
    return None


def _amount(payload: JsonValue) -> int | None:
    amount = payload.get("amount") if isinstance(payload, dict) else None
    return amount if isinstance(amount, int) and not isinstance(amount, bool) else None


def _ballots(observation: Observation) -> list[dict[str, Any]]:
    """My `ballots` record's entries (ARC-380): the open ballots I may vote on; empty when none."""
    found = component(observation, BALLOTS_COMPONENT)
    if not isinstance(found, list):
        return []
    return [entry for entry in found if isinstance(entry, dict)]


def _sleep_until_detail(action: ActionTypeId, payload: JsonValue) -> str | None:
    """When a complete `sleep-until` offer ends (D-LDL-3): sleep's own instant, `at`, as the time of day."""
    at = payload.get("at") if action == SLEEP_UNTIL and isinstance(payload, dict) else None
    return f"until {clock(at)}" if isinstance(at, int) and not isinstance(at, bool) else None


def _governance(ballots: list[dict[str, Any]], names: NameBook) -> tuple[str, ...]:
    """One line per open ballot of mine, as `governance` discloses them (ARC-380): what my `vote` offers ask.

    No provision line (FR-1 §6.3, Q-FR-5): a static `Provision … in force` shown to everybody from genesis was a rule
    shown to people who never perceived it. What a person knows of a provision is what they perceived — the
    enactment, a posted notice, a worded deduction — and memory keeps it.

    Where the provision says `show_effects`, the lines its owners word follow the ballot's own, read with my names
    like any other wording (`ARC-412`). They are information: nothing here says which vote is better."""
    lines: list[str] = []
    for ballot in ballots:
        closes = ballot.get("closes_at")
        until = f" until {clock(closes)}" if isinstance(closes, int) else ""
        voted = "I have voted" if ballot.get("voted") else "I have not voted"
        lines.append(
            f"Ballot {ballot.get('ballot')} open{until}: {ballot.get('change')}"
            f" {ballot.get('provision')}; {voted}"
        )
        lines.extend(
            worded.read(Wording.model_validate(effect), names).text
            for effect in ballot.get("effects", ())
        )
    return tuple(lines)


def _invited(
    observation: Observation, labels: dict[EntityId, str], names: NameBook
) -> tuple[str, ...]:
    """One line per invitation I made that still stands: to whom, to do what, and whether they declined. The
    pack discloses none that lapsed or was accepted; nothing is judged here."""
    record = component(observation, SENT_INVITATIONS_COMPONENT)
    entries = record.get("sent") if isinstance(record, dict) else None
    lines: list[str] = []
    for entry in entries if isinstance(entries, list) else []:
        if not isinstance(entry, dict):
            continue
        to, kind = entry.get("to"), entry.get("kind")
        entity, until = to.get("entity") if isinstance(to, dict) else to, whole(entry.get("until"))
        if not isinstance(entity, str) or not isinstance(kind, str) or until is None:
            continue
        label = labels.get(EntityId(entity)) or names.person(EntityId(entity))
        lines.append(
            f"I invited {label} ({kind}): they declined"
            if entry.get("declined") is True
            else f"I invited {label} ({kind}): no answer yet, open until {clock(until)}"
        )
    return tuple(lines)


def _standing(
    observation: Observation, names: NameBook, kinds: dict[EntityId, str]
) -> tuple[str, ...]:
    """One line for each worded entry of a record about me, whichever pack's it is. `recollection` words its entries too
    and has a section of its own, which chooses among them (`controller/recollection.py`)."""
    lines: list[str] = []
    for entity in observation.entities:
        if entity.id != observation.observer:
            continue
        for record in entity.components:
            if record.component_type == RECOLLECTION_COMPONENT:
                continue
            listed = record.payload.values() if isinstance(record.payload, dict) else ()
            for entry in chain.from_iterable(found for found in listed if isinstance(found, list)):
                if not isinstance(entry, dict) or "wording" not in entry:
                    continue
                try:
                    wording = Wording.model_validate(entry["wording"])
                except ValidationError:
                    continue
                lines.append(worded.read(wording, names, kinds).text)
    return tuple(lines)


def clock(at: int) -> str:
    """A world instant as the time of day, `HH:MM`."""
    of_day = at % DAY_S
    return f"{of_day // 3600:02d}:{of_day % 3600 // 60:02d}"


def component(observation: Observation, kind: str) -> JsonValue:
    """The payload of my own `kind` record, or `None` when I am shown none."""
    for entity in observation.entities:
        if entity.id != observation.observer:
            continue
        for record in entity.components:
            if record.component_type == kind:
                return record.payload
    return None


class Asleep(NamedTuple):
    """sleep's `asleep` record for one entity: since when, and the alarm where it is disclosed (the sleeper's)."""

    since: int
    alarm: int | None


def _asleep_record(observation: Observation, entity: EntityId) -> Asleep | None:
    """`entity`'s `asleep` record, when sleep says the entity sleeps and gives an instant it began."""
    for perceived in observation.entities:
        if perceived.id != entity:
            continue
        for record in perceived.components:
            found = record.payload
            if record.component_type != ASLEEP_COMPONENT or not isinstance(found, dict):
                continue
            since = whole(found.get("since"))
            if found.get("asleep") is True and since is not None:
                return Asleep(since=since, alarm=whole(found.get("alarm")))
    return None


def observer_asleep(observation: Observation) -> bool:
    """Whether sleep discloses the observer as asleep now."""
    return _asleep_record(observation, observation.observer) is not None


def whole(value: JsonValue) -> int | None:
    """`value` when it is a whole number; a JSON `true` is not one."""
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def _felt_text(entry: dict[str, Any], locale: str) -> Feeling | None:
    """One `felt` entry in `locale`'s server-rendered words, else English, else its slugs (PS-1 D-PS1-3)."""
    texts: object = entry.get("texts")
    chosen: object = None
    if isinstance(texts, dict):
        table = cast(dict[str, object], texts)
        chosen = table.get(locale.replace("-", "_")) or table.get("en")
    if isinstance(chosen, dict):
        said = cast(dict[str, object], chosen)
        said_state, said_word = said.get("state"), said.get("word")
        if isinstance(said_state, str) and isinstance(said_word, str):
            return Feeling(need=said_state, word=said_word)
    state, word = entry.get("state"), entry.get("word")
    if isinstance(state, str) and isinstance(word, str):
        return Feeling(need=state, word=word)
    return None


def _felt_entries(observation: Observation) -> list[dict[str, Any]]:
    """Every entry of every `felt` list of every record about me, in record order."""
    found: list[dict[str, Any]] = []
    for entity in observation.entities:
        if entity.id != observation.observer:
            continue
        for record in entity.components:
            payload = record.payload
            entries: object = payload.get("felt") if isinstance(payload, dict) else None
            for entry in cast(list[object], entries) if isinstance(entries, list) else []:
                if isinstance(entry, dict):
                    found.append(cast(dict[str, Any], entry))
    return found


def strong_feelings(observation: Observation, locale: str) -> tuple[str, ...]:
    """My felt words that are past their state's first value (its band, as its owner counts them). A record without
    bands (made before PS-1) says of no word which one is the first, so it gives none."""
    felt = (
        _felt_text(entry, locale)
        for entry in _felt_entries(observation)
        if (whole(entry.get("band")) or 0) > 0
    )
    return tuple(feeling.word for feeling in felt if feeling is not None)


def _feelings(observation: Observation, locale: str = "en") -> tuple[Feeling, ...]:
    """What I feel: every `felt` list of every record about me, in record order, in the owners' own words
    for `locale` (PS-1 D-PS1-3) — so a new pack's felt states reach the prompt and the `feeling` trigger
    with no change here. A record about anybody else is never read. With no `felt` anywhere (a world
    recorded before PS-1), the `needs` record's `words` map as it was. Nothing is named or worded here."""
    texts = (_felt_text(entry, locale) for entry in _felt_entries(observation))
    felt = tuple(feeling for feeling in texts if feeling is not None)
    if felt:
        return felt
    needs = component(observation, NEEDS_COMPONENT)
    words = needs.get("words") if isinstance(needs, dict) else None
    if not isinstance(words, dict):
        return ()
    return tuple(
        Feeling(need=need, word=word) for need, word in words.items() if isinstance(word, str)
    )


KCAL_MAX = 100_000
"""The largest kcal number `needs` states (`MODULE_SPEC.md` §4.2)."""


def _food_energy(observation: Observation) -> FoodEnergy | None:
    """My reserve from a schema-2 or -3 food-energy `needs` record; `None` for any other schema, model or a
    block that does not read (ARC-370, ARC-375). Bounds are checked; nothing is computed."""
    schema = next(
        (
            record.schema_version
            for entity in observation.entities
            if entity.id == observation.observer
            for record in entity.components
            if record.component_type == NEEDS_COMPONENT
        ),
        None,
    )
    needs = component(observation, NEEDS_COMPONENT)
    if (
        schema not in NEEDS_SCHEMAS
        or not isinstance(needs, dict)
        or needs.get("hunger_model") != "food-energy"
    ):
        return None
    block = needs.get("food_energy")
    if not isinstance(block, dict) or block.get("unit") != "kcal":
        return None
    available = whole(block.get("available_kcal"))
    capacity = whole(block.get("capacity_kcal"))
    use = whole(block.get("use_kcal_per_world_day"))
    if available is None or capacity is None or use is None:
        return None
    if not (1 <= capacity <= KCAL_MAX and 1 <= use <= KCAL_MAX and 0 <= available <= capacity):
        return None
    return FoodEnergy(available_kcal=available, capacity_kcal=capacity, use_kcal_per_world_day=use)


OPENED_MOST = 3
"""The most started foods a situation carries: one prompt line's worth (ARC-375)."""

PORTIONS_MAX = 100_000
"""The most portions `inventory` divides a unit into (`MAX_PORTIONS`)."""


def _opened(observation: Observation) -> tuple[OpenedFood, ...]:
    """My started foods from inventory's `opened-units`, named by the first `item-catalogue` perceived; an
    entry that does not read, or whose kind is not named, is left out. Bounds are checked; nothing is
    computed."""
    record = component(observation, OPENED_COMPONENT)
    entries = record.get("opened") if isinstance(record, dict) else None
    if not isinstance(entries, list):
        return ()
    names = item_names(observation)
    found: list[OpenedFood] = []
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        item = entry.get("item")
        entity = item.get("entity") if isinstance(item, dict) else None
        name = names.get(EntityId(entity)) if isinstance(entity, str) else None
        left, of = whole(entry.get("left")), whole(entry.get("of"))
        if name is None or left is None or of is None:
            continue
        if 1 <= left < of <= PORTIONS_MAX:
            found.append(OpenedFood(name=name, left=left, of=of))
    return tuple(found[:OPENED_MOST])


def item_names(observation: Observation) -> dict[EntityId, str]:
    """Every kind's name from the first `item-catalogue` record perceived (a place's)."""
    for entity in observation.entities:
        for record in entity.components:
            if record.component_type != ITEM_CATALOGUE or not isinstance(record.payload, dict):
                continue
            kinds = record.payload.get("kinds")
            names: dict[EntityId, str] = {}
            for kind in kinds if isinstance(kinds, list) else []:
                item = kind.get("item") if isinstance(kind, dict) else None
                entity_id = item.get("entity") if isinstance(item, dict) else None
                name = kind.get("name") if isinstance(kind, dict) else None
                if isinstance(entity_id, str) and isinstance(name, str) and name:
                    names[EntityId(entity_id)] = name
            return names
    return {}


def _next_part(
    observation: Observation, known: tuple[ways.Way, ...], speed_mm_s: int
) -> NextPart | None:
    following = _agenda_next(observation)
    shift = _next_shift(observation)
    if shift is not None:
        # A disclosed shift is an appointment (S35 N-h R6), merged as the rule controller merges it: the
        # earlier `from` at the workplace wins, an earlier punctual part comes first, else the shift.
        if following is not None and following[1] == shift[1] and following[2] <= shift[2]:
            following = (following[0], following[1], following[2], True)
        elif following is None or not (following[3] and following[2] <= shift[2]):
            following = shift
    if following is None:
        return None
    label, entity, from_at, punctual = following
    way = next((way for way in known if way.place == entity), None)
    return NextPart(
        label=label,
        place=EntityId(entity),
        from_at=from_at,
        punctual=punctual,
        minutes=None if way is None else ways.minutes(ways.estimate(way, speed_mm_s)),
    )


def _agenda_next(observation: Observation) -> tuple[str, str, int, bool] | None:
    """schedule's `agenda.next`: label, place, from, punctual."""
    agenda = component(observation, AGENDA_COMPONENT)
    following = agenda.get("next") if isinstance(agenda, dict) else None
    if not isinstance(following, dict):
        return None
    place, label, from_at = following.get("place"), following.get("label"), following.get("from")
    entity = place.get("entity") if isinstance(place, dict) else None
    if (
        not isinstance(entity, str)
        or not isinstance(label, str)
        or not isinstance(from_at, int)
        or isinstance(from_at, bool)
    ):
        return None
    return label, entity, from_at, following.get("punctual") is True


def _next_shift(observation: Observation) -> tuple[str, str, int, bool] | None:
    """The next start of my shift, as employment discloses my job to me, strictly after now; `None` without
    one. Read by slug: no pack is named beyond its record."""
    employment = component(observation, EMPLOYMENT_COMPONENT)
    job = employment.get("job") if isinstance(employment, dict) else None
    if not isinstance(job, dict):
        return None
    workplace, start = job.get("workplace"), job.get("from")
    entity = workplace.get("entity") if isinstance(workplace, dict) else None
    if not isinstance(entity, str) or not isinstance(start, str) or ":" not in start:
        return None
    hours, minutes = start.split(":", 1)
    if not (hours.isdigit() and minutes.isdigit()):
        return None
    now = observation.at
    from_at = now - now % DAY_S + int(hours) * 3_600 + int(minutes) * 60
    if from_at <= now:
        from_at += DAY_S
    return SHIFT_LABEL, entity, from_at, True


def _home(observation: Observation) -> EntityId | None:
    """My home's place, from my own schema-1 `home` record (`{"place": {"entity": …}}`); `None` without one, or
    for a record that does not read."""
    for entity in observation.entities:
        if entity.id != observation.observer:
            continue
        for record in entity.components:
            if record.component_type != HOME_COMPONENT or record.schema_version != HOME_SCHEMA:
                continue
            place = record.payload.get("place") if isinstance(record.payload, dict) else None
            found = place.get("entity") if isinstance(place, dict) else None
            return EntityId(found) if isinstance(found, str) else None
    return None


def _now_part(observation: Observation, here: PlaceId | None) -> CurrentPart | None:
    """schedule's agenda in force (`place`, `label`, `since`, `until`, flattened beside `next`), and whether my
    location is its place; `None` without one, or for a record that does not read."""
    agenda = component(observation, AGENDA_COMPONENT)
    if not isinstance(agenda, dict):
        return None
    place, label = agenda.get("place"), agenda.get("label")
    since, until = whole(agenda.get("since")), whole(agenda.get("until"))
    entity = place.get("entity") if isinstance(place, dict) else None
    if not isinstance(entity, str) or not isinstance(label, str) or since is None or until is None:
        return None
    at = None if here is None else here.entity
    return CurrentPart(
        label=label, place=EntityId(entity), since=since, until=until, here=at == entity
    )


def _places(
    known: tuple[ways.Way, ...],
    extras: tuple[EntityId | None, ...],
    names: NameBook,
    home: EntityId | None,
    kinds: Mapping[EntityId, str],
) -> tuple[Place, ...]:
    """The places a `go` may name: `ways`, then those not among them of the next part, of the part in force when I
    am not there, and my home. My home is labelled first, so its label stays as it is and a place of the same name
    takes the ` (n)` (D-LDL-1). A place has its kind beside its name; one without a name is labelled by its kind
    already, and of my home I know it."""
    entities = [way.place for way in known]
    for extra in (*extras, home):
        if extra is not None and extra not in entities:
            entities.append(extra)
    seen: dict[str, int] = {}
    labels: dict[EntityId, str] = {}
    if home is not None:
        named = names.name(home)
        labels[home] = MY_HOME if named is None else f"{named} ({MY_HOME})"
        seen[labels[home]] = 1
    for entity in entities:
        if entity == home:
            continue
        name = names.place(entity)
        seen[name] = seen.get(name, 0) + 1
        labels[entity] = name if seen[name] == 1 else f"{name} ({seen[name]})"
    return tuple(
        Place(
            label=labels[entity],
            entity=entity,
            kind="" if entity == home or kind == names.place(entity) else kind,
        )
        for entity in entities
        for kind in (kinds.get(entity, ""),)
    )


def _with_uses(places: tuple[Place, ...], observation: Observation) -> tuple[Place, ...]:
    """Each place with what the world says I can do there, in its words and its order."""
    uses: dict[EntityId, list[str]] = {}
    for use in place_uses.of(observation):
        uses.setdefault(use.place, []).append(one_line(use.words))
    return tuple(
        place.model_copy(update={"uses": tuple(uses[place.entity])})
        if place.entity in uses
        else place
        for place in places
    )


def _kinds(observation: Observation, known: Sequence[ways.Way]) -> dict[EntityId, str]:
    """What kind of place each place I perceive or can walk to is, by its tags. `ways` leaves out where I stand."""
    seen = {each.id: each.tags for each in observation.entities if each.entity_type == PLACE}
    seen |= {way.place: way.tags for way in known}
    return {place: place_kind(tags) or "" for place, tags in seen.items()}


def _plans(next_part: NextPart | None, places: tuple[Place, ...]) -> tuple[str, ...]:
    """The plan lines, in my own words (§0.4 item 1). Facts only: no advice about when to leave."""
    if next_part is None:
        return ()
    where = next((place.label for place in places if place.entity == next_part.place), "somewhere")
    if not next_part.punctual:
        return (f"Next: {next_part.label} at {where} from {clock(next_part.from_at)}.",)
    way = (
        "I do not know how far it is."
        if next_part.minutes is None
        else f"Walking there takes about {next_part.minutes} minutes."
    )
    return (
        f"My {next_part.label} at {where} starts at {clock(next_part.from_at)}; I mean to be"
        f" there when it begins. {way}",
    )


def learn_from(observation: Observation, names: NameBook) -> None:
    """Teaches every disclosed display name first (R-P6-2), in observation order; then the name over each
    doorway of the observer's place (`door-names`, ARC-363); then labels each place that has no name yet by
    its disclosed tags (D-P6-43): a perceived place's own tags, each doorway's `to_tags`, and the tags of each
    place I can walk to (`ways`, `ARC-281`: a person knows what kind of places their town has). A name always
    wins over a tag label, and a tag label never replaces a name. What each kind of thing in the place's catalogue
    is called is taught too, so a purchase remembered elsewhere still says what was bought. The default name is
    taught, never a form in another language: a seat has no language setting yet (pr-pdn OQ-3).

    A host calls it before it absorbs facts perceived with the observation: a remembered line is stored as text, so a
    fact absorbed first would keep `somewhere` and `an amount` for ever (FR-1 B5)."""
    for entity in observation.entities:
        for record in entity.components:
            if record.component_type != DISPLAY_NAME_COMPONENT:
                continue
            name = _display_name(record.payload)
            if name is not None:
                names.learn(entity.id, name)
    for door in door_names.of(observation):
        names.learn(door.to, door.name)
    for unit, symbol, scale in _units(observation):
        names.learn_unit(unit, symbol, scale)
    for kind, name in item_names(observation).items():
        names.learn_kind(kind, name)
    for entity in observation.entities:
        if entity.entity_type == PLACE:
            _learn_tags(names, entity.id, entity.tags)
        for record in entity.components:
            if record.component_type == PASSAGES_COMPONENT:
                for place, tags in _doorway_tags(record.payload):
                    _learn_tags(names, place, tags)
    for way in ways.of(observation):
        _learn_tags(names, way.place, way.tags)


def _units(observation: Observation) -> list[tuple[str, str, int]]:
    """The unit formats an owner disclosed to me (`units`, `ARC-396`): each `{unit, symbol, scale}`. The reader
    writes a worded amount with them and never learns what a unit measures."""
    found = component(observation, UNITS_COMPONENT)
    entries = found.get("units") if isinstance(found, dict) else None
    units: list[tuple[str, str, int]] = []
    for entry in entries if isinstance(entries, list) else []:
        if not isinstance(entry, dict):
            continue
        unit, symbol, scale = entry.get("unit"), entry.get("symbol"), entry.get("scale")
        if (
            isinstance(unit, str)
            and isinstance(symbol, str)
            and isinstance(scale, int)
            and not isinstance(scale, bool)
        ):
            units.append((unit, symbol, scale))
    return units


def _learn_tags(names: NameBook, place: EntityId, tags: Sequence[str]) -> None:
    label = place_kind(tags)
    if label is not None and names.name(place) is None:
        names.learn(place, label)


def _doorway_tags(payload: JsonValue) -> list[tuple[EntityId, list[str]]]:
    """movement's `passages` disclosure: each doorway's destination and that place's tags (`to_tags`, ARC-82).
    An entry that is not one is skipped, so a newer shape is read as far as it is understood."""
    leads = payload.get("leads_to") if isinstance(payload, dict) else None
    found: list[tuple[EntityId, list[str]]] = []
    for passage in leads if isinstance(leads, list) else []:
        if not isinstance(passage, dict):
            continue
        to, tags = passage.get("to"), passage.get("to_tags")
        entity = to.get("entity") if isinstance(to, dict) else None
        if isinstance(entity, str) and isinstance(tags, list):
            found.append((EntityId(entity), [tag for tag in tags if isinstance(tag, str)]))
    return found


def _display_name(payload: JsonValue) -> str | None:
    if isinstance(payload, dict):
        value = payload.get("name")
        if isinstance(value, str):
            return value
    return None


def _people(observation: Observation) -> list[EntityId]:
    """The observer and every person the observation lists, in ascending id order."""
    found = {observation.observer}
    found.update(entity.id for entity in observation.entities if entity.entity_type == "person")
    return sorted(found, key=int)


def _labels(people: list[EntityId], names: NameBook) -> dict[EntityId, str]:
    seen: dict[str, int] = {}
    labels: dict[EntityId, str] = {}
    for entity in people:
        name = names.person(entity)
        seen[name] = seen.get(name, 0) + 1
        labels[entity] = name if seen[name] == 1 else f"{name} ({seen[name]})"
    return labels


QUERY_ANCHORS = 16
"""The most anchors a consult's recall query carries (pr-s28d §5.7, R-d-4)."""


def anchors_of(observation: Observation) -> tuple[Anchor, ...]:
    """The places, items and organizations the person is with now, as the world disclosed them (pr-s28d
    §5.7): the observer's place first, then each observed entity of one of those kinds, in the observation's
    (ascending id) order, without repeats, at most `QUERY_ANCHORS`."""
    found: dict[EntityId, Anchor] = {}
    here = observation.self_location
    if here is not None:
        found[here.place.entity] = Anchor(here.place.entity, "place")
    for entity in observation.entities:
        kind = entity.entity_type
        if kind in ANCHOR_KINDS and entity.id not in found:
            found[entity.id] = Anchor(entity.id, kind)
    return tuple(found.values())[:QUERY_ANCHORS]


def ties_of(observation: Observation) -> tuple[Tie, ...]:
    """My own ties that my `acquaintances` record puts in words (`ARC-400`), in the record's order: whom, and the
    owner's words as they read now. Never another person's record. An entry without words, or one that does not read,
    is left out."""
    record = component(observation, ACQUAINTANCES_COMPONENT)
    known = record.get("known") if isinstance(record, dict) else None
    ties: list[Tie] = []
    for entry in known if isinstance(known, list) else []:
        if not isinstance(entry, dict) or entry.get("words") is None:
            continue
        counterpart = entry.get("counterpart")
        whom = counterpart.get("entity") if isinstance(counterpart, dict) else None
        if not isinstance(whom, str):
            continue
        try:
            words = Wording.model_validate(entry["words"])
        except ValidationError:
            continue
        ties.append(Tie(entity=EntityId(whom), words=words))
    return tuple(ties)


def _is_at(observation: Observation, entity: EntityId, place: PlaceId | None) -> bool:
    if place is None:
        return False
    for record in observation.entities:
        if record.id == entity:
            return record.location is not None and record.location.place.entity == place.entity
    return False
