"""The LM seat feels every own record's `felt` list (PS-1 D-PS1-3, T-9; M-10, M-13).

The recorded `commute-late` observation stands for the server; edited copies add `felt` lists as the packs
disclose them: needs' own, and a fake second pack's (`affect`), which must reach the prompt and the `feeling`
trigger with no change in cognition. A `felt` list in a record about somebody else is never read. A recording
without `felt` (made before PS-1) reads its `words` map as before. Expected values are written by hand.
"""

from __future__ import annotations

import copy
import json
import re
from pathlib import Path
from typing import Any

from memory_fixtures import open_view
from mineworld_sdk.wire.contract import Observation

from mineworld_cognition.controller.situation import Feeling, Situation
from mineworld_cognition.controller.triggers import feeling_due, felt_of
from mineworld_cognition.memory.names import NameBook

NEEDS = Path(__file__).resolve().parents[3] / "tests" / "fixtures" / "observations" / "needs"
SOURCES = Path(__file__).resolve().parents[1] / "src"


def recorded() -> dict[str, Any]:
    value: dict[str, Any] = json.loads((NEEDS / "commute-late.json").read_text(encoding="utf-8"))
    return value


def entity(raw: dict[str, Any], which: str) -> dict[str, Any]:
    return next(e for e in raw["entities"] if e["id"] == which)


def entry(
    state: str, word: str, band: int, bands: int, en: tuple[str, str], zh: tuple[str, str]
) -> dict[str, Any]:
    return {
        "state": state,
        "word": word,
        "band": band,
        "bands": bands,
        "texts": {
            "en": {"state": en[0], "word": en[1]},
            "zh_Hans": {"state": zh[0], "word": zh[1]},
        },
    }


def with_felt(
    raw: dict[str, Any], owner: str, component: str, felt: list[dict[str, Any]]
) -> dict[str, Any]:
    """A copy whose `owner`'s `component` record (added when absent) carries `felt`."""
    edited = copy.deepcopy(raw)
    records: list[dict[str, Any]] = entity(edited, owner)["components"]
    record: dict[str, Any] | None = next(
        (c for c in records if c["component_type"] == component), None
    )
    if record is None:
        record = {"component_type": component, "entity": owner, "payload": {}, "schema_version": 1}
        records.append(record)
    payload: dict[str, Any] = record["payload"]
    payload["felt"] = felt
    return edited


HUNGRY = entry("hunger", "famished", 3, 4, ("hunger", "famished"), ("饥饿", "饿极了"))
SLEEPY = entry("sleepiness", "drowsy", 1, 5, ("sleepiness", "drowsy"), ("困意", "有点困"))
TENSE = entry("stress", "tense", 1, 3, ("stress", "tense"), ("压力", "紧张"))


def situation(raw: dict[str, Any], locale: str = "en") -> Situation:
    return Situation.of(Observation.model_validate(raw), NameBook.load(open_view()), locale=locale)


def test_felt_is_read_from_every_own_record_in_record_order() -> None:
    raw = recorded()
    me = raw["observer"]
    raw = with_felt(raw, me, "needs", [HUNGRY, SLEEPY])
    raw = with_felt(raw, me, "affect", [TENSE])
    feelings = situation(raw).feelings
    assert feelings == (
        Feeling(need="hunger", word="famished"),
        Feeling(need="sleepiness", word="drowsy"),
        Feeling(need="stress", word="tense"),
    )


def test_the_owners_words_are_chosen_by_the_seats_locale() -> None:
    raw = with_felt(recorded(), recorded()["observer"], "needs", [HUNGRY])
    assert situation(raw, "zh-Hans").feelings == (Feeling(need="饥饿", word="饿极了"),)
    assert situation(raw, "fr").feelings == (Feeling(need="hunger", word="famished"),)


def test_a_felt_list_about_somebody_else_is_ignored() -> None:
    raw = recorded()
    me = raw["observer"]
    other = next(e["id"] for e in raw["entities"] if e["id"] != me)
    raw = with_felt(raw, me, "needs", [HUNGRY])
    raw = with_felt(raw, other, "affect", [TENSE])
    assert Feeling(need="stress", word="tense") not in situation(raw).feelings


def test_the_feeling_trigger_fires_on_a_felt_change_from_any_pack() -> None:
    me = recorded()["observer"]
    before = with_felt(recorded(), me, "needs", [HUNGRY])
    after = with_felt(with_felt(recorded(), me, "needs", [HUNGRY]), me, "affect", [TENSE])
    line = feeling_due(felt_of(situation(after)), felt_of(situation(before)))
    assert line == "I notice how I feel: stress: tense."


def test_a_recording_without_felt_reads_its_words_map_as_before() -> None:
    raw = recorded()
    for record in entity(raw, raw["observer"])["components"]:
        if isinstance(record["payload"], dict):
            record["payload"].pop("felt", None)
    feelings = situation(raw).feelings
    assert feelings == (
        Feeling(need="hunger", word="famished"),
        Feeling(need="tiredness", word="exhausted"),
    )


def test_the_sleepiness_apart_from_having_just_woken_reaches_no_prompt() -> None:
    """AC-RB-7 (`ARC-425`): the controllers' number changes no byte of what a model is asked."""
    me = recorded()["observer"]
    plain = with_felt(recorded(), me, "needs", [HUNGRY, SLEEPY])
    needs = next(c for c in entity(plain, me)["components"] if c["component_type"] == "needs")
    needs["payload"]["sleepiness"] = {"kss_tenths": 78, "word": "drowsy"}
    told = copy.deepcopy(plain)
    needs = next(c for c in entity(told, me)["components"] if c["component_type"] == "needs")
    needs["payload"]["sleepiness"]["settled_kss_tenths"] = 34
    assert situation(told) == situation(plain)


def test_cognition_composes_no_text_for_the_overcome_facts() -> None:
    """I-PS1-9: no cognition source words the new states or facts itself."""
    sources = "\n".join(path.read_text(encoding="utf-8") for path in SOURCES.rglob("*.py"))
    for phrase in [
        "overcome",
        "fell asleep where",
        "keep my eyes open",
        "fighting sleep",
        "struggling to stay awake",
    ]:
        assert re.search(re.escape(phrase), sources, re.IGNORECASE) is None, phrase


# MT-1 T-11 (pr-mt1-traits-social.md): motivation's `motives` record carries `company` and `solitude` in its
# `felt` list, exactly as the server renders them (systems/motivation/src/felt.rs, labels/zh_Hans.yaml).
LONELY = entry("company", "lonely", 2, 3, ("Company", "lonely"), ("陪伴", "孤单"))
WANTING = entry(
    "company", "wanting-company", 1, 3, ("Company", "wanting company"), ("陪伴", "想有人陪")
)
CONTENT = entry("solitude", "content", 0, 3, ("Solitude", "content"), ("独处", "满足"))


def test_motivations_company_word_reaches_the_prompt_and_the_trigger() -> None:
    """T-11: no cognition change; the `feeling` trigger fires at the `lonely` crossing; derived urges are
    not in `felt`, so hunger is felt once (needs' own entry), never twice (M-11)."""
    me = recorded()["observer"]
    before = with_felt(
        with_felt(recorded(), me, "needs", [HUNGRY]), me, "motives", [WANTING, CONTENT]
    )
    after = with_felt(
        with_felt(recorded(), me, "needs", [HUNGRY]), me, "motives", [LONELY, CONTENT]
    )
    feelings = situation(after).feelings
    assert feelings == (
        Feeling(need="hunger", word="famished"),
        Feeling(need="Company", word="lonely"),
        Feeling(need="Solitude", word="content"),
    )
    assert [f.need for f in feelings].count("hunger") == 1
    assert situation(after, "zh-Hans").feelings[1] == Feeling(need="陪伴", word="孤单")
    line = feeling_due(felt_of(situation(after)), felt_of(situation(before)))
    assert line == "I notice how I feel: Company: lonely."


def test_cognition_composes_no_motive_words() -> None:
    """T-11: the words are the server's; no cognition source writes them."""
    sources = "\n".join(path.read_text(encoding="utf-8") for path in SOURCES.rglob("*.py"))
    for phrase in ["lonely", "wanting company", "had enough company", "craving solitude"]:
        assert re.search(re.escape(phrase), sources, re.IGNORECASE) is None, phrase
