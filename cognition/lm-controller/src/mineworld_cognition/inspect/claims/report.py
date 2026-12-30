"""The `claims` report: a row per value said, what the world contradicts, and the counts of each world day
(`pr-spoken-claims.md` §§4, 6). A function of the facts and the logs alone, so the same record gives the same bytes."""

from __future__ import annotations

from collections import Counter, defaultdict
from collections.abc import Iterable, Mapping, Sequence
from dataclasses import replace
from typing import Literal

from mineworld_sdk.wire.contract import PerceivedEvent
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.controller.consult import unsaid_for
from mineworld_cognition.controller.log import DecisionRecord
from mineworld_cognition.controller.validate import SUPPORTED
from mineworld_cognition.inspect.claims.lines import Descent, Line, line_of
from mineworld_cognition.inspect.claims.names import Names
from mineworld_cognition.inspect.claims.owned import Compared, Verdict, World
from mineworld_cognition.inspect.claims.promises import Promise, promises
from mineworld_cognition.inspect.claims.shown import Sources, Status
from mineworld_cognition.inspect.claims.summaries import Unattributed, unattributed
from mineworld_cognition.inspect.claims.values import Kind, Value, values_of
from mineworld_cognition.inspect.report import table

VERSION = 2
"""The reading's version. Two reports are comparable only with the same one. 2: the counts in a day's summary that ends
in a quote are the memory's, not spoken words."""
FLAG_SHARE_PERCENT = 5
FLAG_LEAST = 5
FLAG_PEOPLE = 3
"""A day is flagged when more than `FLAG_SHARE_PERCENT` of the values said that day, and at least `FLAG_LEAST` of them,
are doubtful; or when somebody says one such value for the first time and `FLAG_PEOPLE` people have said it by then, on
whichever days: a rumour takes its time. Proposed, without a source (§6)."""


SOURCELESS: frozenset[Status] = frozenset({"unshown", "no_log"})


class Origin(CognitionModel):
    """The first line, in this record, of the chain of tellings a value reached its speaker by."""

    event: int
    at: int
    speaker: str
    status: Status
    words: str


class ValueRow(CognitionModel):
    event: int
    day: int
    speaker: str
    listener: str
    kind: Kind
    value: str
    said: str
    status: Status
    strange: bool
    """A name nobody and no place in the world bears."""
    origin: Origin | None
    """`None` for a bare number, whose descent is not followed."""
    verdict: Verdict | None
    """What the world says of it here (`owned.World.compare`), when it settles it."""

    @property
    def traced(self) -> bool:
        """Whether the day's share counts it: not a bare number, nor the name of somebody the speaker was shown, nor a
        real name said by somebody without a log."""
        if self.origin is None or self.kind != "name":
            return self.origin is not None
        return self.origin.status == "unshown" or (self.strange and self.origin.status == "no_log")

    @property
    def doubtful(self) -> bool:
        """The world contradicts it; or the world does not confirm it and its first line had no source. A false value
        told on contradicts the world in every line, so it needs no descent."""
        if self.verdict == "differs":
            return True
        return self.traced and self.verdict != "agrees" and self._sourceless()

    def _sourceless(self) -> bool:
        return self.origin is not None and self.origin.status in SOURCELESS


class ComparedRow(CognitionModel):
    """A value the world itself settles, beside what it says."""

    event: int
    day: int
    at: str
    speaker: str
    status: Status
    compared: Compared
    line: str


class Widely(CognitionModel):
    """A value said by `FLAG_PEOPLE` people or more, whatever its status, with the first line that says it."""

    kind: Kind
    value: str
    people: tuple[str, ...]
    first: str
    line: str


class Unsaid(CognitionModel):
    """A line not said because of a word in it: for a reader to judge whether the name was wrong, or the prompt at fault."""

    day: int
    seat: str
    cause: Literal["unknown_name", "leak"]
    answers: tuple[str, ...]


class NotSaid(CognitionModel):
    """How many of the lines a person decided on that day were not said, by cause."""

    person: str
    causes: dict[str, int]
    of: int


class Day(CognitionModel):
    """One world day in counts. A percentage is given only with its count and total (`text`)."""

    day: int
    lines: int
    values: dict[str, int]
    """`<kind> <status>` → how many."""
    compared: dict[str, int]
    """`<topic> <verdict>` → how many."""
    quoted: dict[str, int]
    """A `quoted` outcome → the lines said that hold a citation with it."""
    doubtful: int
    """Of `traced`, the ones `ValueRow.doubtful` says so of."""
    traced: int
    not_said: tuple[NotSaid, ...]
    flagged: tuple[str, ...]


class Coverage(CognitionModel):
    """The world instants a person's decision log covers: a log drops its oldest days (`decision_log_mib`)."""

    person: str
    first: int
    last: int
    speech_rule: str | None
    """`None` in a log written before the rule had a name: what is said there is not comparable (§8)."""


class ClaimsReport(CognitionModel):
    view: Literal["claims"] = "claims"
    version: int = VERSION
    lines: int = Field(ge=0)
    days: tuple[Day, ...]
    logs: tuple[Coverage, ...]
    differs: tuple[ComparedRow, ...]
    """Every one, whatever its status and however few there are."""
    compared: tuple[ComparedRow, ...]
    widely: tuple[Widely, ...]
    unsaid: tuple[Unsaid, ...]
    unattributed: tuple[Unattributed, ...]
    promises: tuple[Promise, ...]
    values: tuple[ValueRow, ...]

    def text(self) -> str:
        out = [
            f"claims v{self.version}: {self.lines} lines said. Never says that a line is true; `differs` compares one"
            " value with the world's own facts."
        ]
        for log in self.logs:
            rule = log.speech_rule or "before record-1, not comparable"
            out.append(f"log {log.person}: at {log.first} to {log.last}, {rule}")
        for day in self.days:
            share = f"{100 * day.doubtful / day.traced:.1f} %" if day.traced else "-"
            out += ["", f"day {day.day}: {day.lines} lines"]
            out.append(f"  doubtful values: {day.doubtful} of {day.traced} ({share})")
            for name, counts in (
                ("values", day.values),
                ("compared", day.compared),
                ("lines by citation outcome", day.quoted),
            ):
                listed = ", ".join(f"{key} {count}" for key, count in counts.items())
                out.append(f"  {name}: {listed or 'none'}")
            for each in day.not_said:
                causes = ", ".join(f"{cause} {count}" for cause, count in each.causes.items())
                missing = sum(each.causes.values())
                out.append(f"  not said: {each.person} {missing} of {each.of} lines ({causes})")
            out += [f"  FLAG {reason}" for reason in day.flagged]
        out += ["", f"differs from the world: {len(self.differs)}"]
        for row in self.differs:
            world = ", ".join(row.compared.world)
            out.append(
                f"  #{row.event} {row.at} {row.speaker} ({row.status}): {row.compared.topic} {row.compared.said};"
                f" the world: {world}. «{row.line}»"
            )
        out += ["", f"values said by {FLAG_PEOPLE} people or more: {len(self.widely)}"]
        out += table(
            ("value", "people", "first"),
            [
                (each.value, len(each.people), f"{each.first}: «{each.line}»")
                for each in self.widely
            ],
        )
        out += ["", f"lines not said, for a name nobody bears or an identifier: {len(self.unsaid)}"]
        out += [
            f"  day {each.day} {each.seat} ({each.cause}): {' / '.join(each.answers)}"
            for each in self.unsaid
        ]
        out += ["", f"remembered without its speaker: {len(self.unattributed)}"]
        out += [f"  {each.person}: {each.value} in «{each.line}»" for each in self.unattributed]
        open_ = [each for each in self.promises if not each.kept]
        out += [
            "",
            f"offers of an item not received within the hour: {len(open_)} of {len(self.promises)}",
        ]
        out += [f"  #{each.event} {each.speaker}, {each.item}: «{each.line}»" for each in open_]
        return "\n".join(out) + "\n"


def claims(facts: Iterable[PerceivedEvent], decisions: Sequence[DecisionRecord]) -> ClaimsReport:
    """`facts`: every person's perceived stream, joined; a fact seen by several counts once."""
    ordered = sorted({fact.id: fact for fact in facts}.values(), key=lambda fact: int(fact.id))
    made = {
        (
            int(event),
            str(record.input.observation.observer),
            record.record.proposal.delivered(),
        ): record
        for record in decisions
        if record.record.proposal is not None
        for event in record.said
    }
    """By speaker and words too: event ids start again in a fresh world, and a log can hold decisions of a stretch that
    the save lost."""
    deciding: dict[int, DecisionRecord] = {}
    world = World(places=_places(decisions))
    names = Names(world, decisions)
    lines: list[Line] = []
    values: list[ValueRow] = []
    compared: list[ComparedRow] = []
    descent = Descent()
    judged: dict[tuple[int, str], Status] = {}
    for fact in ordered:
        world.take(fact)
        said = line_of(fact, ())
        if said is None:
            continue
        decision = made.get((said.event, said.speaker, said.words))
        if decision is not None:
            deciding[said.event] = decision
        sources = None if decision is None else Sources(decision)
        line = replace(said, values=(*values_of(said.words), *names.of(said.words, sources)))
        lines.append(line)
        descent.take(line)
        settled = world.compare(line.words, speaker=line.speaker, listener=line.listener)
        verdicts: dict[str, Verdict] = {each.value: each.verdict for each in settled}
        status_of: dict[str, Status] = {value.key: _status(sources, value) for value in line.values}
        for value in line.values:
            judged[line.event, value.key] = status_of[value.key]
            row = _value_row(line, value, verdicts.get(value.key), descent, judged, world)
            values.append(row.model_copy(update={"strange": value.named != ""}))
        for each in settled:
            compared.append(
                ComparedRow(
                    event=line.event,
                    day=day_number(line.at),
                    at=clock(line.at),
                    speaker=world.people.get(line.speaker, line.speaker),
                    status=status_of.get(each.value, _status(sources, None)),
                    compared=each,
                    line=line.words,
                )
            )
    return ClaimsReport(
        lines=len(lines),
        days=_days(lines, values, compared, deciding, _not_said(lines, decisions, world.people)),
        logs=_coverage(decisions, world.people),
        differs=tuple(row for row in compared if row.compared.verdict == "differs"),
        compared=tuple(compared),
        widely=_widely(descent, values, world.people),
        unsaid=tuple(
            Unsaid(
                day=day_number(record.input.situation.at),
                seat=record.seat,
                cause=cause,
                answers=tuple(each.text or "" for each in record.record.attempts),
            )
            for record in decisions
            if (cause := unsaid_for(record.record)) is not None
        ),
        unattributed=unattributed(ordered, decisions, tuple(world.people.values())),
        promises=promises(ordered, lines, world),
        values=tuple(values),
    )


def _places(decisions: Sequence[DecisionRecord]) -> Mapping[str, str]:
    """The labels people know places by. No fact names a place."""
    return {
        str(place.entity): place.label
        for record in decisions
        for place in record.input.situation.places
        if "/" not in place.label
    }


def _status(sources: Sources | None, value: Value | None) -> Status:
    if sources is None:
        return "no_log"
    return "unshown" if value is None else sources.status(value)


def _value_row(
    line: Line,
    value: Value,
    verdict: Verdict | None,
    descent: Descent,
    judged: Mapping[tuple[int, str], Status],
    world: World,
) -> ValueRow:
    first = descent.origin(line, value)
    origin = None
    if first is not None:
        origin = Origin(
            event=first.event,
            at=first.at,
            speaker=world.people.get(first.speaker, first.speaker),
            status=judged[first.event, value.key],
            words=first.words,
        )
    return ValueRow(
        event=line.event,
        day=day_number(line.at),
        speaker=world.people.get(line.speaker, line.speaker),
        listener=world.people.get(line.listener, line.listener),
        kind=value.kind,
        value=value.key,
        said=value.words,
        status=judged[line.event, value.key],
        strange=False,
        origin=origin,
        verdict=verdict,
    )


def _widely(
    descent: Descent, values: Sequence[ValueRow], people: Mapping[str, str]
) -> tuple[Widely, ...]:
    """A name counts only when nobody bears it, or somebody said it without having been shown it: everybody says their
    friends' names."""
    unseen = {(row.kind, row.value) for row in values if row.status == "unshown" or row.strange}
    out: list[Widely] = []
    for (kind, value), speakers in descent.said_by.items():
        if len(speakers) < FLAG_PEOPLE or (kind == "name" and (kind, value) not in unseen):
            continue
        first = descent.opened[kind, value]
        out.append(
            Widely(
                kind="money" if kind == "money" else "time" if kind == "time" else "name",
                value=value,
                people=tuple(people.get(each, each) for each in speakers),
                first=f"#{first.event} {people.get(first.speaker, first.speaker)}",
                line=first.words,
            )
        )
    return tuple(out)


def _days(
    lines: Sequence[Line],
    values: Sequence[ValueRow],
    compared: Sequence[ComparedRow],
    deciding: Mapping[int, DecisionRecord],
    not_said: Mapping[int, tuple[NotSaid, ...]],
) -> tuple[Day, ...]:
    out: list[Day] = []
    people: dict[str, set[str]] = defaultdict(set)
    """A doubtful value → everybody who has said it so far."""
    for number in sorted({day_number(line.at) for line in lines} | set(not_said)):
        said = [line for line in lines if day_number(line.at) == number]
        rows = [row for row in values if row.day == number]
        traced = [row for row in rows if row.traced]
        doubtful = [row for row in traced if row.doubtful]
        quoted: Counter[str] = Counter()
        for line in said:
            record = deciding.get(line.event)
            if record is not None and record.record.proposal is not None:
                quoted.update({each.outcome for each in record.record.proposal.quoted})
        grown = dict.fromkeys(row.value for row in doubtful if row.speaker not in people[row.value])
        for row in doubtful:
            people[row.value].add(row.speaker)
        flagged = [
            f"{value} is doubtful and was said by {len(people[value])} people"
            for value in grown
            if len(people[value]) >= FLAG_PEOPLE
        ]
        if len(doubtful) >= FLAG_LEAST and 100 * len(doubtful) > FLAG_SHARE_PERCENT * len(traced):
            flagged.insert(0, f"{len(doubtful)} of {len(traced)} values are doubtful")
        out.append(
            Day(
                day=number,
                lines=len(said),
                values=_counted(f"{row.kind} {row.status}" for row in rows),
                compared=_counted(
                    f"{row.compared.topic} {row.compared.verdict}"
                    for row in compared
                    if row.day == number
                ),
                quoted=dict(
                    sorted(quoted.items(), key=lambda pair: (pair[0] not in SUPPORTED, pair[0]))
                ),
                doubtful=len(doubtful),
                traced=len(traced),
                not_said=not_said.get(number, ()),
                flagged=tuple(flagged),
            )
        )
    return tuple(out)


def _not_said(
    lines: Sequence[Line], decisions: Sequence[DecisionRecord], people: Mapping[str, str]
) -> dict[int, tuple[NotSaid, ...]]:
    """World day → each person with a line that was not said, in the order of their ids."""
    missing: dict[tuple[int, str], list[str]] = defaultdict(list)
    for record in decisions:
        if (cause := unsaid_for(record.record)) is not None:
            key = day_number(record.input.situation.at), str(record.input.observation.observer)
            missing[key].append(cause)
    said = Counter((day_number(line.at), line.speaker) for line in lines)
    out: dict[int, tuple[NotSaid, ...]] = {}
    for (day, person), causes in sorted(
        missing.items(), key=lambda each: (each[0][0], int(each[0][1]))
    ):
        row = NotSaid(
            person=people.get(person, person),
            causes=_counted(causes),
            of=len(causes) + said[day, person],
        )
        out[day] = (*out.get(day, ()), row)
    return out


def _counted(keys: Iterable[str]) -> dict[str, int]:
    return dict(sorted(Counter(keys).items()))


def _coverage(
    decisions: Sequence[DecisionRecord], people: Mapping[str, str]
) -> tuple[Coverage, ...]:
    by_person: dict[str, list[DecisionRecord]] = defaultdict(list)
    for record in decisions:
        by_person[str(record.input.observation.observer)].append(record)
    out: list[Coverage] = []
    for person, records in sorted(by_person.items(), key=lambda pair: int(pair[0])):
        rules = {record.input.speech_rule for record in records}
        instants = [record.input.situation.at for record in records]
        out.append(
            Coverage(
                person=people.get(person, person),
                first=min(instants),
                last=max(instants),
                speech_rule=rules.pop() if len(rules) == 1 else None,
            )
        )
    return tuple(out)
