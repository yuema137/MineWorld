"""G-13: the order people are shown in a consult's prompt carries no information about them.

`[controller] shuffle_people` permutes `People here` and `I can talk to` at render, per consult, from a seed of the
seat, the trigger's event and the situation's instant (`prompt.people_order_seed`). The tests:

```text
off   the request is the situation's order, as before the switch existed (goldens elsewhere stay unchanged)
on    over many consults each person takes each place with uniform frequency (chi-square, p >= 0.001), and a
      person's place is uncorrelated with their familiarity rank; today's order fails both
pure  the same inputs give the byte-identical request (the cassette key replays); another trigger, another order
```

The six people are labelled so that the world's alphabetical order **is** their familiarity order: the confound the
switch exists to break, and the planted mutant to catch.
"""

from __future__ import annotations

import asyncio
import json
import math
from collections.abc import Callable
from pathlib import Path

from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import Accepted, ActionRequest, Observation
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import ActionId, ActionTypeId, EntityId, EntityKey, EventId
from scripted_seat import (
    INVITE,
    OBSERVER,
    PLACE,
    FakeClock,
    Link,
    ScriptedServer,
    perceived,
    spoke,
    until,
    welcome,
)
from support import completion, run

from mineworld_cognition.backend.canonical import cassette_key
from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    ModelBackend,
)
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.config import CognitionConfig
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.consult import (
    ConsultDeps,
    ConsultInput,
    ConsultLimits,
    LayerPolicies,
    NewestState,
    consult,
)
from mineworld_cognition.controller.deadline import NEVER, Expired
from mineworld_cognition.controller.homes import SeatHomes
from mineworld_cognition.controller.log import read_decisions, replay_log
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import (
    Trigger,
    build_request,
    offer_text,
    shown_situation,
)
from mineworld_cognition.controller.retry import RetryRegistry
from mineworld_cognition.controller.seat import SeatRunner
from mineworld_cognition.controller.situation import Offer, Person, Situation
from mineworld_cognition.gateway import Budget, Completed, GateOutcome, ModelGateway, Router
from mineworld_cognition.memory.config import MemoryConfig
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.record import Cassette, RecordingBackend, ReplayBackend

SEAT = EntityKey("alice")
# Alphabetical order = familiarity order: Ada is the most familiar (rank 0), Fay the least (rank 5).
PEOPLE = ("Ada Moss", "Ben Hale", "Cy Ward", "Dee Fox", "Eli Vance", "Fay Lund")
FAMILIARITY = {label: rank for rank, label in enumerate(PEOPLE)}
CONSULTS = 3_000
CHI_SQUARE_25_DF_P001 = 52.62
"""The chi-square critical value at p = 0.001 for a 6 x 6 table of positions (25 degrees of freedom)."""
CORRELATION_BOUND = 0.06
"""|r| between familiarity rank and position over 18 000 placements: about 4 standard errors (1/sqrt(n) = 0.0075)."""


def situation(at: int = 4_100) -> Situation:
    return Situation(
        me="Alice Moreau",
        place="The Daily Bean",
        at=at,
        present=tuple(
            Person(label=label, entity=EntityId(str(10 + n))) for n, label in enumerate(PEOPLE)
        ),
        talk_to=PEOPLE,
        offers=(),
    )


def shown(
    event: str, *, shuffle: bool, at: int = 4_100, base: Situation | None = None
) -> Situation:
    """The situation a consult on `event` shows: drawn (`shown_situation`) with the switch on, as is without."""
    given = base or situation(at)
    trigger = Trigger(
        event=EventId(event), kind="feeling", speaker=None, words="I notice how I feel."
    )
    return shown_situation(SEAT, trigger, given) if shuffle else given


def lists(event: str, *, shuffle: bool, at: int = 4_100) -> tuple[list[str], list[str]]:
    """`People here` and `I can talk to`, as the request shows them."""
    request = build_request(
        SEAT,
        Persona(),
        shown(event, shuffle=shuffle, at=at),
        MemorySection(lines=()),
        Trigger(event=EventId(event), kind="feeling", speaker=None, words="I notice how I feel."),
        (),
    )
    user = request.messages[1].text
    here = next(line for line in user.splitlines() if line.startswith("People here: "))
    talk = next(line for line in user.splitlines() if line.startswith("I can talk to: "))
    return here.removeprefix("People here: ").split(", "), talk.removeprefix(
        "I can talk to: "
    ).split(", ")


def chi_square(orders: list[list[str]]) -> float:
    counts = {(label, place): 0 for label in PEOPLE for place in range(len(PEOPLE))}
    for order in orders:
        for place, label in enumerate(order):
            counts[(label, place)] += 1
    expected = len(orders) / len(PEOPLE)
    return sum((count - expected) ** 2 / expected for count in counts.values())


def correlation(orders: list[list[str]]) -> float:
    """Pearson r between a person's familiarity rank and the place they are shown at, over every placement."""
    pairs = [(FAMILIARITY[label], place) for order in orders for place, label in enumerate(order)]
    n = len(pairs)
    mean_x = sum(x for x, _ in pairs) / n
    mean_y = sum(y for _, y in pairs) / n
    cov = sum((x - mean_x) * (y - mean_y) for x, y in pairs)
    var_x = sum((x - mean_x) ** 2 for x, _ in pairs)
    var_y = sum((y - mean_y) ** 2 for _, y in pairs)
    return cov / math.sqrt(var_x * var_y)


def test_off_the_lists_keep_the_situations_order() -> None:
    for event in ("7", "8", "9"):
        assert lists(event, shuffle=False) == (list(PEOPLE), list(PEOPLE))
    # And so today's order is exactly the confound: perfectly correlated with familiarity, never varied.
    off = [lists(str(event), shuffle=False)[0] for event in range(200)]
    assert correlation(off) == 1.0
    assert chi_square(off) > CHI_SQUARE_25_DF_P001


def test_on_every_person_takes_every_place_uniformly_and_independently_of_familiarity() -> None:
    drawn = [lists(str(1_000 + event), shuffle=True) for event in range(CONSULTS)]
    for name, orders in (
        ("People here", [d[0] for d in drawn]),
        ("I can talk to", [d[1] for d in drawn]),
    ):
        assert all(sorted(order) == sorted(PEOPLE) for order in orders), f"{name}: a permutation"
        chi = chi_square(orders)
        assert chi < CHI_SQUARE_25_DF_P001, f"{name}: positions not uniform (chi-square {chi:.1f})"
        r = correlation(orders)
        assert abs(r) < CORRELATION_BOUND, (
            f"{name}: place correlates with familiarity (r = {r:.3f})"
        )


def test_the_two_lists_are_drawn_apart() -> None:
    drawn = [lists(str(event), shuffle=True) for event in range(300)]
    assert sum(here != talk for here, talk in drawn) > 250, "not one order reused for both lists"


def test_the_order_is_a_pure_function_of_seat_trigger_and_instant() -> None:
    def key(event: str, at: int) -> str:
        return str(
            cassette_key(
                build_request(
                    SEAT,
                    Persona(),
                    shown_situation(
                        SEAT,
                        Trigger(event=EventId(event), kind="feeling", speaker=None, words="x"),
                        situation(at),
                    ),
                    MemorySection(lines=()),
                    Trigger(event=EventId(event), kind="feeling", speaker=None, words="x"),
                    (),
                )
            )
        )

    assert key("42", 4_100) == key("42", 4_100), (
        "the same inputs, the same request: a recording replays"
    )
    keys = {key(str(event), 4_100) for event in range(40)}
    assert len(keys) > 30, "another trigger, another order"
    assert len({key("42", at) for at in range(4_100, 4_140)}) > 30, "another instant, another order"


# ── The switch reaches the request: consult, and the seat runner from its configuration ─────────────────────────


def _user_lines(request_text: str) -> tuple[str, str]:
    here = next(line for line in request_text.splitlines() if line.startswith("People here: "))
    talk = next(line for line in request_text.splitlines() if line.startswith("I can talk to: "))
    return here, talk


def _policies() -> LayerPolicies:
    retry = RetryRegistry.installed()
    return LayerPolicies(
        transport=retry.bind("none", {}, "retry.transport"),
        content=retry.bind("none", {}, "retry.content"),
        semantic=retry.bind("none", {}, "retry.semantic"),
    )


def test_consult_passes_the_switch_to_the_request() -> None:
    policies = _policies()
    nothing = '{"act": "nothing", "to": null, "words": "", "offer": null, "recalls": []}'

    def shown(shuffle: bool) -> tuple[str, str]:
        seen: list[str] = []

        async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
            seen.append(request.messages[1].text)
            return Completed(completion(nothing))

        async def unused(_request: ActionRequest) -> Answered | RefusedRequest | Expired:
            raise AssertionError("nothing is submitted")

        trigger = Trigger(event=EventId("77"), kind="feeling", speaker=None, words="x")
        run(
            consult(
                ConsultInput(
                    seat=SEAT,
                    persona=Persona(),
                    situation=situation(),
                    memory=MemorySection(lines=()),
                    trigger=trigger,
                    shuffle_people=shuffle,
                ),
                ConsultDeps(
                    ask=ask,
                    newest=lambda: NewestState(situation=situation(), observation=None),  # type: ignore[arg-type]
                    current=lambda: True,
                    submit=unused,
                    clock=lambda: 0.0,
                    sleep=asyncio.sleep,
                    policies=policies,
                    limits=ConsultLimits(expiry=NEVER, max_calls=1),
                ),
            )
        )
        return _user_lines(seen[0])

    off, on = shown(False), shown(True)
    assert off == ("People here: " + ", ".join(PEOPLE), "I can talk to: " + ", ".join(PEOPLE))
    here, talk = lists("77", shuffle=True)
    assert on == ("People here: " + ", ".join(here), "I can talk to: " + ", ".join(talk))
    assert on != off


def test_the_seat_runner_takes_the_switch_from_its_configuration(tmp_path: Path) -> None:
    """`[controller] shuffle_people` reaches the request the hosted seat sends: the same spoken line, with the
    switch off and on, shows the five people present in the world's order and in the drawn one."""
    names = ("Eli Vance", "Ada Moss", "Dee Fox", "Ben Hale", "Cy Ward")
    place = {"place": {"entity": PLACE, "entity_type": "place"}, "local": None, "facing": None}
    people = [
        {
            "id": str(20 + n),
            "entity_type": "person",
            "location": place,
            "tags": [],
            "components": [
                {
                    "entity": str(20 + n),
                    "component_type": "display-name",
                    "schema_version": 1,
                    "payload": {"name": name},
                }
            ],
        }
        for n, name in enumerate(names)
    ]
    frame = json.dumps(
        {
            "t": "observation",
            "seq": 1,
            "revision": 1,
            "acted_through": None,
            "observation": {
                "observer": OBSERVER,
                "at": 4,
                "self_location": place,
                "entities": people,
                "relations": [],
                "events": [],
                "affordances": [
                    _affordance("order", None),
                    *(_affordance("invite", str(20 + n)) for n in range(len(names))),
                ],
            },
        }
    )
    prompts: dict[str, str] = {}
    nothing = '{"act": "nothing", "to": null, "words": "", "offer": null, "recalls": []}'

    def asked(
        shuffle: bool, store: str, backend: Callable[[ScriptedBackend], ModelBackend] = _same
    ) -> str:
        texts: list[str] = []

        def answer(_request: CompletionRequest) -> Completion:
            return completion(nothing)

        config = CognitionConfig.model_validate(
            {
                "recording": {"mode": "scripted"},
                "tiers": {"social": "local"},
                "backends": {
                    "local": {
                        "kind": "openai-compatible",
                        "base_url": "http://127.0.0.1:9/v1",
                        "model": "m",
                        "structured_output": "none",
                    }
                },
                "controller": {"shuffle_people": shuffle},
            }
        )
        budget = Budget.of(BudgetPolicy(), MemoryLedger(), _Wall())
        router = Router(
            {"social": ModelGateway(_Seen(backend(ScriptedBackend(answer)), texts), budget)}, budget
        )
        clock = FakeClock()
        link = Link(welcome(resume=1), frame)

        async def scenario() -> None:
            runner = SeatRunner(
                config,
                LmSeat(key=SEAT, memory=None),
                router=router,
                connector=ScriptedServer(link),
                invite=Invite(INVITE),
                nickname="cognition",
                store_dir=tmp_path / store,
                homes=SeatHomes(tmp_path / store, MemoryConfig()),
                clock=clock.time,
                sleep=clock.sleep,
            )
            task = asyncio.create_task(runner.run())
            await until(lambda: "join" in link.kinds(), "the join")
            link.say(perceived("2", spoke("2", speaker="20", at=4)))
            await until(lambda: bool(texts), "a consult")
            log = tmp_path / store / "alice.decisions.jsonl"
            await until(
                lambda: log.is_file() and '"kind":"decision"' in log.read_text(encoding="utf-8"),
                "the logged decision",
            )
            task.cancel()
            await asyncio.gather(task, return_exceptions=True)
            await router.aclose()

        run(scenario())
        prompts[store] = texts[0]
        return _user_lines(texts[0])[0]

    off, on = asked(False, "off"), asked(True, "on")
    assert off == "People here: " + ", ".join(sorted(names))
    assert on != off and sorted(on.removeprefix("People here: ").split(", ")) == sorted(names)
    # G13-3 on the hosted path: recorded with the switch on, the consult replays from the cassette, key for key.
    cassette = tmp_path / "people.jsonl"
    recorded = asked(
        True, "record", lambda inner: RecordingBackend(inner, cassette, binding="local", model="m")
    )
    replayed = asked(True, "replay", lambda _inner: ReplayBackend(Cassette.load(cassette)))
    assert recorded == replayed == on

    # N3 (red team 768): each logged decision says whether the switch was on; off, the key is absent, so a log written
    # without the switch reads byte for byte as before. On, the key by which a reader of older rows draws the order
    # again is absent, or it would draw twice (#1089). And a logged consult with it on replays to the same keys.
    def logged(store: str) -> list[dict[str, object]]:
        lines = (
            (tmp_path / store / "alice.decisions.jsonl").read_text(encoding="utf-8").splitlines()
        )
        return [json.loads(line)["input"] for line in lines if '"kind":"decision"' in line]

    assert [entry.get("as_shown") for entry in logged("on")] == [True]
    assert [("as_shown" in entry) for entry in logged("off")] == [False]
    assert all("shuffle_people" not in entry for entry in (*logged("on"), *logged("off")))
    log = tmp_path / "record" / "alice.decisions.jsonl"
    report = run(replay_log(log, cassette))
    assert report.checked == 1 and report.mismatches == (), report

    # Issue #1089: whoever looks an answer's number up in the row finds the offer the person read under it, and the
    # people stand in the order they were read in.
    for store in ("off", "record"):
        (entry,) = logged(store)
        given = Situation.model_validate(entry["situation"], strict=False)
        rows = prompts[store].split("Offers:\n", 1)[1].splitlines()[: len(names) + 1]
        assert [f"{offer.number}. {offer_text(offer)}" for offer in given.offers] == rows
        here, talk = _user_lines(prompts[store])
        assert "People here: " + ", ".join(person.label for person in given.present) == here
        assert "I can talk to: " + (", ".join(given.talk_to) or "nobody") == talk

    # A row from before #1089 holds the lists as they stood before the draw: it is still read, and replayed, as shown.
    (decision,) = read_decisions(log)
    (undrawn,) = read_decisions(tmp_path / "off" / "alice.decisions.jsonl")
    assert undrawn.input.situation != decision.input.situation
    older = decision.model_copy(
        update={
            "input": decision.input.model_copy(
                update={
                    "situation": undrawn.input.situation,
                    "shuffle_people": True,
                    "as_shown": False,
                }
            )
        }
    )
    old_log = tmp_path / "older.jsonl"
    old_log.write_text(older.model_dump_json() + "\n", encoding="utf-8")
    assert "as_shown" not in old_log.read_text(encoding="utf-8")
    (reread,) = read_decisions(old_log)
    assert reread.input.shown(SEAT) == decision.input.shown(SEAT) == decision.input.situation
    report = run(replay_log(old_log, cassette))
    assert report.checked == 1 and report.mismatches == (), report


class _Seen:
    """A backend wrapper that keeps the user text of every request reaching it."""

    def __init__(self, inner: ModelBackend, texts: list[str]) -> None:
        self._inner = inner
        self._texts = texts

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self._texts.append(request.messages[1].text)
        return await self._inner.complete(request)

    async def aclose(self) -> None:
        await self._inner.aclose()


def _same(backend: ScriptedBackend) -> ModelBackend:
    return backend


class _Wall:
    def now(self) -> int:
        return 1_700_000_000


# ── Person-targeted offers (red team 768): shuffled within their action type, numbers remapped ────────────────────

INVITE_ACT = ActionTypeId("invite")
ORDER = ActionTypeId("order")


def offered_situation(at: int = 4_100) -> Situation:
    """`1. order`, then `2..7. invite with <person>` in declaration (= familiarity) order, then `8. order`. Each offer's
    `position` is its affordance's index in `offered_observation`."""
    offers = (
        Offer(number=1, action_type=ORDER, target_label=None, position=0),
        *(
            Offer(number=2 + n, action_type=INVITE_ACT, target_label=label, position=1 + n)
            for n, label in enumerate(PEOPLE)
        ),
        Offer(number=8, action_type=ORDER, target_label=None, position=7),
    )
    return situation(at).model_copy(update={"offers": offers})


def _affordance(action: str, target: str | None) -> dict[str, object]:
    return {
        "action_type": action,
        "target": target,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": False,
        },
        "payload": {},
    }


def offered_observation() -> Observation:
    return Observation.model_validate(
        {
            "observer": "1",
            "at": 4_100,
            "self_location": None,
            "entities": [],
            "relations": [],
            "events": [],
            "affordances": [
                _affordance("order", None),
                *(_affordance("invite", str(10 + n)) for n in range(len(PEOPLE))),
                _affordance("order", None),
            ],
        }
    )


def invite_numbers(event: str, *, shuffle: bool) -> dict[str, int]:
    """The number each person's invite is shown under."""
    situation_shown = shown(event, shuffle=shuffle, base=offered_situation())
    return {
        str(offer.target_label): offer.number
        for offer in situation_shown.offers
        if offer.action_type == INVITE_ACT
    }


def test_person_targeted_offers_are_shuffled_within_their_type_and_their_numbers_are_uniform() -> (
    None
):
    off = invite_numbers("5", shuffle=False)
    assert off == {label: 2 + n for n, label in enumerate(PEOPLE)}, "off: the declaration order"
    orders: list[list[str]] = []
    for event in range(CONSULTS):
        drawn = shown(str(5_000 + event), shuffle=True, base=offered_situation())
        numbers = [offer.number for offer in drawn.offers]
        assert numbers == list(range(1, 9)), "every slot keeps its number"
        assert [o.target_label for o in (drawn.offers[0], drawn.offers[7])] == [None, None], (
            "non-person offers stay in place"
        )
        by_number = sorted(
            (offer.number, str(offer.target_label))
            for offer in drawn.offers
            if offer.action_type == INVITE_ACT
        )
        orders.append([label for _, label in by_number])
    chi = chi_square(orders)
    assert chi < CHI_SQUARE_25_DF_P001, f"invite numbers not uniform (chi-square {chi:.1f})"
    r = correlation(orders)
    assert abs(r) < CORRELATION_BOUND, f"invite number correlates with familiarity (r = {r:.3f})"


def test_the_number_chosen_maps_to_the_offer_shown_under_it() -> None:
    """The model picks the number shown beside "invite with Cy Ward"; the request the consult submits targets Cy's
    affordance, whatever slot the draw put him in. A shuffle of the display that left the mapping alone fails here."""
    cy = "Cy Ward"
    targets_seen: set[int] = set()
    for event in ("31", "32", "33", "34", "35", "36", "37", "38"):
        seen: list[str] = []
        submitted: list[ActionRequest] = []

        async def ask(
            request: CompletionRequest, timeout: float, seen: list[str] = seen
        ) -> GateOutcome:
            text = request.messages[1].text
            seen.append(text)
            line = next(row for row in text.splitlines() if row.endswith(f". invite with {cy}"))
            number = int(line.split(".", 1)[0])
            choice: dict[str, object] = {
                "act": "attempt",
                "to": None,
                "words": "",
                "offer": number,
                "recalls": [],
            }
            return Completed(completion(json.dumps(choice)))

        async def accept(
            request: ActionRequest, submitted: list[ActionRequest] = submitted
        ) -> Answered | RefusedRequest | Expired:
            submitted.append(request)
            return Answered(
                action_id=ActionId("1"),
                result=Accepted.model_validate({"accepted": {"events": []}}),
            )

        base = offered_situation()
        record = run(
            consult(
                ConsultInput(
                    seat=SEAT,
                    persona=Persona(),
                    situation=base,
                    memory=MemorySection(lines=()),
                    trigger=Trigger(event=EventId(event), kind="feeling", speaker=None, words="x"),
                    shuffle_people=True,
                ),
                ConsultDeps(
                    ask=ask,
                    newest=lambda base=base: NewestState(
                        situation=base, observation=offered_observation()
                    ),
                    current=lambda: True,
                    submit=accept,
                    clock=lambda: 0.0,
                    sleep=asyncio.sleep,
                    policies=_policies(),
                    limits=ConsultLimits(expiry=NEVER, max_calls=1),
                ),
            )
        )
        assert record.outcome == "acted", record
        (request,) = submitted
        assert request.action_type == INVITE_ACT and request.target == EntityId("12"), (
            f"event {event}: Cy is entity 12; the consult submitted {request.target}"
        )
        shown_number = int(
            next(row for row in seen[0].splitlines() if row.endswith(f". invite with {cy}")).split(
                ".", 1
            )[0]
        )
        targets_seen.add(shown_number)
    assert len(targets_seen) > 1, "Cy was shown under more than one number across these consults"
