"""The measuring tool of `person-memory.md` §7 on hand-made streams (T-10, T-12): what counts as an own act, how M-1
judges, and that the oracle of `agree` applies the rules of `ARC-405`. No binary, no model: the runs themselves are the
operator's of the tool, not of this suite.
"""

from __future__ import annotations

import importlib.util
import sqlite3
import sys
from pathlib import Path
from types import ModuleType
from typing import Any

import pytest
import yaml
from mineworld_sdk.wire.ids import JsonValue
from test_recollection import BREAD, COFFEE, DAY, NINE, bought, observation, saw, thing, voted

TOOL = Path(__file__).parent.parent / "tools" / "memory_quality.py"
WORLDS = Path(__file__).parents[3] / "worlds"
ME, BEN, SHOP, MART, KIOSK = "11", "12", "48", "4", "5"
FOOD = frozenset({BREAD})
PEOPLE = frozenset({ME, BEN})


def _load() -> ModuleType:
    spec = importlib.util.spec_from_file_location("memory_quality", TOOL)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


tool = _load()

type Fact = dict[str, JsonValue]


def fact(number: int, at: int, kind: str, payload: JsonValue) -> Fact:
    return {"id": str(number), "at": at, "event_type": kind, "payload": {"payload": payload}}


def item(entity: str) -> JsonValue:
    return {"entity": entity, "entity_type": "item"}


def sold(number: int, at: int, *, buyer: str = ME, price: int = 267, place: str = MART) -> Fact:
    shop: JsonValue = {"entity": place, "entity_type": "place"}
    payload: JsonValue = {
        "seller": SHOP,
        "buyer": buyer,
        "item": item(BREAD),
        "count": 1,
        "price": price,
        "place": shop,
    }
    return fact(number, at, "sold", payload)


def meal(number: int, at: int, *items: str) -> Fact:
    person: JsonValue = {"entity": ME, "entity_type": "person"}
    return fact(number, at, "meal-ended", {"person": person, "items": [item(i) for i in items]})


def vote(number: int, at: int, voter: str = ME) -> Fact:
    person: JsonValue = {"entity": voter, "entity_type": "person"}
    return fact(number, at, "voted", {"ballot": 1, "voter": person, "choice": "yes"})


def _rows(stream: list[Fact], *given: object) -> dict[tuple[str, str], Any]:
    return tool.expected(stream, *given)[0]


def test_an_own_act_is_mine_the_newest_of_its_subject_and_not_after_the_question() -> None:
    stream = [
        sold(1, NINE),
        sold(2, DAY),
        sold(3, DAY + 60, buyer=BEN),
        meal(4, DAY + 120, BREAD),
        meal(5, DAY + 180, COFFEE),
        vote(6, DAY + 240),
        sold(7, 9 * DAY),
    ]
    acts = tool.acts_of(stream, ME, FOOD, 2 * DAY)
    # Coffee alone is no meal of food; Ben's bread is not mine; day 9 has not come.
    assert [(act.kind, act.event) for act in acts] == [("bought", 2), ("ate", 4), ("voted", 6)]


def test_the_page_a_person_is_asked_with_is_the_section_itself() -> None:
    """The mutant of T-12, the reserved bytes given to own acts, fails the shop threshold: a crowd of own rows, and
    the bread on offer here is still shown."""
    from memory_fixtures import seat_view

    from mineworld_cognition.memory.names import NameBook

    crowd = [thing(n, source="mine") for n in range(40)]
    with seat_view() as store:
        names = NameBook.load(store)
        rows = [*crowd, saw(BREAD, 95)]
        page = tool.page_of(observation(rows), rows, names)
        elsewhere = tool.page_of(observation(rows, bread_here=False), rows, names)
        nothing = tool.page_of(observation([saw(COFFEE, 96)]), [saw(COFFEE, 96)], names)
        # A price that lost its sentence is asked about all the same, and is not shown.
        mute = [{**saw(BREAD, 95), "wording": None}]
        speechless = tool.page_of(observation(mute), mute, names)
    assert speechless.offered == {BREAD} and not speechless.offered_shown
    assert page.offered == {BREAD} and page.offered_shown and 95 in page.cited
    assert elsewhere.offered == frozenset() and nothing.offered == frozenset()
    assert 0 < page.bytes <= 600


def _shares() -> dict[str, object]:
    return {threshold.key: tool.Share() for threshold in tool.THRESHOLDS}


def _page(*cited: int) -> object:
    return tool.Page(frozenset(cited), frozenset(), False, 0)


def test_acts_are_counted_by_age_and_a_vote_of_the_first_day_apart() -> None:
    noon = 29 * DAY + 12 * 3_600
    acts = [
        tool.Act("bought", BREAD, noon - 7 * DAY, 10),
        tool.Act("bought", COFFEE, noon - 7 * DAY - 1, 11),
        tool.Act("voted", "1", NINE, 12),
    ]
    shares = _shares()
    tool.judge(shares, acts, _page(10, 12), "ann", noon)
    counted = {key: (share.asked, share.shown) for key, share in shares.items()}  # pyright: ignore
    assert counted == {"week": (1, 1), "month": (1, 0), "vote": (1, 1), "shop": (0, 0)}


def test_newer_prices_do_not_push_an_own_act_off_the_page() -> None:
    """T-10b. Forty prices seen after the purchase: the purchase is still stated, as gate M-1 asks. Mutant: the
    section is filled newest first."""
    from memory_fixtures import seat_view

    from mineworld_cognition.memory.names import NameBook

    prices = [saw(COFFEE, 200 + n, at=NINE + n * 60) for n in range(40)]
    with seat_view() as store:
        seen = observation([bought(BREAD, 95), *prices], bread_here=False)
        page = tool.page_of(seen, [], NameBook.load(store))
    shares = _shares()
    tool.judge(shares, [tool.Act("bought", BREAD, NINE, 95)], page, "ann", DAY)
    assert (shares["week"].asked, shares["week"].shown) == (1, 1)  # pyright: ignore


def test_agreement_needs_rows_and_something_forgotten_and_a_difference_always_fails() -> None:
    assert tool.agreement(50, [], 3, 40, 3)[0] == 0
    assert tool.agreement(50, [], 0, 40, 3)[0] == 2
    assert tool.agreement(0, [], 3, 40, 3)[0] == 2
    assert tool.agreement(50, [], 3, 40, 2)[0] == 2
    code, lines = tool.agreement(50, ["ann: differs"], 0, 40, 1)
    assert code == 1 and "ann: differs" in lines
    assert "3 row(s) forgotten by day 40" in tool.agreement(50, [], 3, 40, 3)[1][1]


def test_the_same_run_saved_again_is_one_run() -> None:
    """A save does not keep its seed, so runs are told apart by what happened. A longer save of one seed is that run."""
    ann, ben = [sold(1, NINE), sold(3, DAY - 1)], [vote(2, NINE + 60, BEN)]
    once = tool.history({"ann": ann, "ben": ben}, DAY)
    # The longer run also decides what is due at the instant where the shorter one stopped.
    assert tool.history({"ben": ben, "ann": [*ann, sold(9, DAY)]}, DAY) == once
    assert (
        tool.history({"ann": [sold(1, NINE), sold(3, DAY - 1, price=9)], "ben": ben}, DAY) != once
    )
    assert tool.history({"ann": ann, "ben": []}, DAY) != tool.history({"ann": [], "ben": ann}, DAY)


def _run(kinds: dict[str, int], mib: float) -> object:
    return tool.Run(1.0, kinds, int(mib * 1024**2), 10)


def test_cost_fails_over_the_growth_bound_and_compares_only_one_world_with_itself() -> None:
    plain = {"sold": 9, "voted": 2}
    ours = {**plain, "recollection-interactions-configured": 1, "recollection-dropped": 4}
    without = _run(plain, 4)
    assert tool.compared(_run(ours, 5), without, 10)[0] == 0
    code, lines = tool.compared(_run(ours, 5.1), without, 10)
    assert code == 1 and lines[0].startswith("FAIL  AC-SAVE-1")
    code, lines = tool.compared(_run({**ours, "sold": 10}, 5), without, 10)
    assert code == 2 and "they differ in sold" in lines[0] and "INCONCLUSIVE" in lines[1]
    code, lines = tool.compared(_run({**ours, "sold": 10}, 5.1), without, 10)
    assert code == 1 and "they differ in sold" in lines[0] and "FAIL" in lines[1]


def test_the_facts_of_a_save_are_read_from_what_inspect_prints() -> None:
    printed = "journal    advance 3\nfacts      11\n           sold 9\n           voted 2\ncauses     tick 4\n"
    assert tool.kinds_of(printed) == {"sold": 9, "voted": 2}
    for broken in ("nothing", printed.replace("11", "12")):
        with pytest.raises(tool.Unmeasured):
            tool.kinds_of(broken)


def test_a_missed_threshold_fails_and_names_who_and_nothing_asked_is_not_a_pass() -> None:
    shares = _shares()
    assert tool.verdict(shares, 3)[0] == 2
    for key in shares:
        for _ in range(100):
            shares[key].add(True, "")  # pyright: ignore
    assert tool.verdict(shares, 3)[0] == 0
    code, lines = tool.verdict(shares, 1)
    assert code == 2 and "1 different run(s)" in lines[-1]
    for number in range(30):
        shares["week"].add(False, f"ann {number}")  # pyright: ignore
    shares["vote"] = tool.Share()
    code, lines = tool.verdict(shares, 1)
    assert code == 1, "a missed threshold is a failure, whatever else was not asked"
    assert lines[0].startswith("FAIL") and "100 of 130 (77 %, at least 80 %)" in lines[0]
    assert "ann 0" in lines[1]


def test_the_oracle_counts_days_restarts_on_another_shop_and_forgets() -> None:
    """The rules of ARC-405 by hand: two days at one shop are two days; another shop starts again; what is over
    leaves at the next taught fact, also one that teaches me nothing of my own."""
    two = [sold(1, NINE), sold(2, NINE + 60), sold(3, DAY)]
    held = _rows(two, ME, FOOD, PEOPLE, DAY)
    key = ("economy.i-bought", BREAD)
    assert (held[key].days, held[key].first, held[key].newest) == (2, 1, 3)
    moved = _rows([*two, sold(4, 2 * DAY, place=KIOSK)], ME, FOOD, PEOPLE, 2 * DAY)
    assert (moved[key].days, moved[key].first) == (1, 4)

    stream = [vote(1, NINE), sold(2, NINE + 60)]
    on_the_last_day = _rows([*stream, sold(9, 30 * DAY, buyer=BEN)], ME, FOOD, PEOPLE, 99 * DAY)
    assert set(on_the_last_day) == {key, ("governance.my-vote", "1")}
    after = _rows([*stream, sold(9, 31 * DAY, buyer=BEN)], ME, FOOD, PEOPLE, 99 * DAY)
    assert set(after) == {("governance.my-vote", "1")}
    gone = tool.expected([*stream, sold(9, 31 * DAY, buyer=BEN)], ME, FOOD, PEOPLE, 99 * DAY)[1]
    assert gone == 1
    # A fact of a kind that teaches nothing clears nothing.
    quiet = [*stream, fact(9, 31 * DAY, "weather-changed", {})]
    assert key in _rows(quiet, ME, FOOD, PEOPLE, 99 * DAY)


def test_the_packs_rows_are_read_in_the_oracles_shape_and_a_difference_is_named() -> None:
    row = {**bought(BREAD, 3), "value": [267, MART], "last_at": DAY, "days": 2, "cites": ["1", "3"]}
    mine = {**voted(1, 8), "value": "yes"}
    theirs = tool.disclosed([row, saw(COFFEE, 5), mine])
    ours = _rows([sold(1, NINE), sold(3, DAY), vote(8, DAY + 60)], ME, FOOD, PEOPLE, 2 * DAY)
    key = ("economy.i-bought", BREAD)
    assert theirs[key] == ours[key]
    assert tool.differences("ann", {key: ours[key]}, {key: theirs[key]}) == []
    late = {**row, "days": 3}
    assert len(tool.differences("ann", {key: ours[key]}, tool.disclosed([late]))) == 1
    assert len(tool.differences("ann", {key: ours[key]}, {})) == 1


@pytest.mark.parametrize("remembering", [True, False])
def test_the_two_towns_differ_by_the_pack_alone(tmp_path: Path, remembering: bool) -> None:
    into = tmp_path / "market-town"
    tool.town(WORLDS / "market-town", into, remembering=remembering)
    world = yaml.safe_load((into / "world.yaml").read_text(encoding="utf-8"))
    was = yaml.safe_load((WORLDS / "market-town" / "world.yaml").read_text(encoding="utf-8"))
    added = ["governance", "recollection"] if remembering else ["governance"]
    assert world["systems"] == was["systems"] + added
    assert world["configure"] == [*was["configure"], "governance"]
    decisions = yaml.safe_load((into / "decisions.yaml").read_text(encoding="utf-8"))
    rule = decisions["models"]["rule"]["parameters"]
    assert rule["needs"], "what the world already said is kept"
    assert rule["governance"]["stances"][0]["provision"] == tool.PROVISION
    assert "Bread" in tool.food_names(into) and "Coffee" not in tool.food_names(into)
    assert len(tool.population(into)) == 12
    # The loader takes a pack only from a directory of its own name.
    with pytest.raises(tool.Unmeasured, match="must be called 'market-town'"):
        tool.town(WORLDS / "market-town", tmp_path / "town")
    assert not (tmp_path / "town").exists()
    for arm in tool.arms(tmp_path, tool.pack_id(into)).values():
        tool.town(WORLDS / "market-town", arm, remembering=remembering)
    with pytest.raises(tool.Unmeasured, match="exists already"):
        tool.town(WORLDS / "market-town", into)


def test_the_newest_snapshot_is_the_one_measured() -> None:
    connection = sqlite3.connect(":memory:")
    connection.execute("CREATE TABLE snapshots (revision INTEGER, snapshot BLOB)")
    assert tool.newest_snapshot(connection) == 0
    connection.execute("INSERT INTO snapshots VALUES (7, x'000000'), (1, x'0000')")
    assert tool.newest_snapshot(connection) == 3


def test_a_failing_binary_is_not_a_verdict(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    into = tmp_path / "market-town"
    tool.town(WORLDS / "market-town", into)
    given = ["gate", str(into), "--save", str(tmp_path), "--mineworld", str(tmp_path / "nothing")]
    assert tool.main(given) == 2, "a program that is not there"
    assert "INCONCLUSIVE" in capsys.readouterr().err
    given[-1] = "/usr/bin/false"
    if not Path("/usr/bin/false").exists():
        pytest.skip("needs a program that fails")
    assert tool.main(given) == 2
    assert "INCONCLUSIVE" in capsys.readouterr().err
