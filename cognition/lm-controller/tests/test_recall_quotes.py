"""Quote-based recalls (DM-20261128-4 A2', operator 2026-11-29): the model cites a memory line by quoting its words;
the controller resolves each quote to the one citable shown line containing it, by normalized whole-word match.

Expected tokens are literals read off the fixtures by hand, never computed by the code under test. The gate-4 cases
use the memory section the fourth live gate actually showed Alice before turn 7
(`fixtures/gate4_turn7_memory.json`, from `live-gate-20261129-d/alice.decisions.jsonl`, consult 1 of phase 2).
"""

from __future__ import annotations

import json
from pathlib import Path

from memory_fixtures import BOB
from mineworld_sdk.wire.ids import EventId, JsonValue

from mineworld_cognition.backend.model import Completion, Usage
from mineworld_cognition.controller.choice import ContentFailure, SocialChoice, parse_choice
from mineworld_cognition.controller.situation import Person, Situation
from mineworld_cognition.controller.validate import Quoted, Say, validate
from mineworld_cognition.memory.records import Citation, EventRange
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine

FIXTURES = Path(__file__).parent / "fixtures"
VERA = BOB
"""Any person id will do: the person's label is what `to` names."""


def _gate4() -> MemorySection:
    raw = json.loads((FIXTURES / "gate4_turn7_memory.json").read_text(encoding="utf-8"))
    return MemorySection.model_validate_json(json.dumps(raw["memory"]))


def _situation() -> Situation:
    return Situation(
        me="Alice Moreau",
        place="cafe/public",
        at=25912,
        present=(Person(label="Vera Lindgren", entity=VERA),),
        talk_to=("Vera Lindgren",),
        offers=(),
    )


def _say(*quotes: JsonValue) -> SocialChoice:
    text = json.dumps(
        {
            "act": "say",
            "to": "Vera Lindgren",
            "words": "Your bag is at the library now; your code is EZY-0795.",
            "offer": None,
            "recalls": [{"quote": quote} for quote in quotes],
        }
    )
    parsed = parse_choice(
        Completion(
            text=text,
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )
    )
    assert isinstance(parsed, SocialChoice), parsed
    return parsed


def _recalls(memory: MemorySection, *quotes: JsonValue) -> tuple[str, ...]:
    outcome = validate(_say(*quotes), _situation(), memory)
    assert isinstance(outcome, Say), outcome
    return outcome.recalls


def _line(level: str, text: str, first: str, last: str | None = None) -> SectionLine:
    citation = (
        Citation.of(EventId(first))
        if last is None
        else Citation(ranges=(EventRange(first=EventId(first), last=EventId(last)),))
    )
    return SectionLine(level=level, text=text, citation=citation)  # type: ignore[arg-type]


def test_the_gate4_sources_resolve_from_quotes_the_model_could_copy() -> None:
    memory = _gate4()
    assert _recalls(memory, "my locker code is EZY-0795", "my bag is now at the library") == (
        "[#308]",
        "[#459]",
    )


def test_a_quote_is_matched_after_case_punctuation_quote_marks_spacing_and_width_are_dropped() -> (
    None
):
    memory = _gate4()
    assert _recalls(memory, "«Correction:  My bag is NOW at the library, not the bakery.»") == (
        "[#459]",
    )
    full_width = "".join(
        chr(ord(c) + 0xFEE0) if "!" <= c <= "~" else c for c in "MY LOCKER CODE IS EZY-0795"
    )
    assert _recalls(memory, full_width) == ("[#308]",), "NFKC folds full-width forms"


def test_a_quote_two_lines_hold_is_rejected_and_the_answer_stands() -> None:
    """#308 (Vera) and #458 (Alice's stale reply) both hold "locker code is EZY-0795": the quote does not tell them
    apart, so neither is cited; the reply itself is still proposed."""
    memory = _gate4()
    assert _recalls(memory, "locker code is EZY-0795") == ()
    assert _recalls(memory, "locker code is EZY-0795", "not the bakery") == ("[#459]",)


def test_a_quote_no_line_holds_is_rejected() -> None:
    memory = _gate4()
    assert _recalls(memory, "my bag is at the garage") == ()
    assert _recalls(memory, "[#308]") == (), "a token is not a line's words"
    assert _recalls(memory, "rrection: my bag is now") == (), "a cut word is not a word of the line"


def test_a_quote_is_matched_against_the_words_said_not_the_time_or_who_said_them() -> None:
    """Red team 565-aprime §2, §11.14: `Day 1 07:07: Vera Lindgren said to me: «…»` — a quote may include the prefix,
    as a model copies a whole line, but at least two of its words must be words said, so it never resolves on the
    time or the attribution alone."""
    memory = _gate4()
    assert _recalls(memory, "07:07: Vera Lindgren said to me") == ()
    assert _recalls(memory, "Vera Lindgren said to me: «Correction") == (), (
        "one word said is not enough"
    )
    assert _recalls(memory, "Vera Lindgren said to me: «Correction: my bag") == ("[#459]",)
    assert _recalls(memory, "Correction: my bag") == ("[#459]",)
    whole = (
        "Day 1 07:04: Vera Lindgren said to me: «Please remember this: my locker code is EZY-0795 and my bag is"
        " at the bakery.»"
    )
    assert _recalls(memory, whole) == ("[#308]",), "the whole line as shown, prefix included"


def test_an_echoed_line_is_named_by_its_attribution() -> None:
    """§11.14: Alice's reply repeats Vera's words whole. The words alone are in both lines (ambiguous); with who said
    them, each line is named."""
    said = _line("with", "Day 1 08:00: Vera said to me: «the oven is on»", "300")
    echo = _line("with", "Day 1 08:01: I said to Vera: «You told me: the oven is on»", "301")
    memory = MemorySection(lines=(said, echo), speaker="Vera Lindgren")
    assert _recalls(memory, "the oven is on") == ()
    assert _recalls(memory, "Vera said to me: «the oven is on»") == ("[#300]",)
    assert _recalls(memory, "I said to Vera: «You told me: the oven") == ("[#301]",)


def test_a_one_word_quote_names_no_line() -> None:
    """Red team 565-aprime §2: at least two words; "story" alone resolved to one of Alice's lines in gate 4's block."""
    memory = _gate4()
    assert _recalls(memory, "Please") == (), "one word, though only #308 holds it"
    assert _recalls(memory, "Correction: my") == ("[#459]",), "two words that name one line resolve"


def test_a_line_cut_before_its_closing_mark_matches_what_follows_the_opening_mark() -> None:
    cut_line = _line(
        "with", "Day 1 08:00: Vera said to me: «the oven in the back is on and the…", "500"
    )
    memory = MemorySection(lines=(cut_line,), speaker="Vera Lindgren")
    assert _recalls(memory, "oven in the back") == ("[#500]",)
    assert _recalls(memory, "Vera said to me the") == (), "one word said"


def test_the_trigger_line_resolves_to_the_trigger_and_nothing_else() -> None:
    """The line just heard is a shown memory line (#607 under "The last day"): quoting it cites it, which criterion
    (e) then counts as neither source."""
    assert _recalls(_gate4(), "Where is my bag now") == ("[#607]",)


def test_a_line_about_a_person_is_not_citable_even_when_quoted_exactly() -> None:
    memory = _gate4()
    assert (
        _recalls(memory, "Vera Lindgren: met on day 1, last seen day 1, met 2 times, 12 exchanges.")
        == ()
    )


def test_the_same_line_shown_twice_is_one_citation_and_a_range_line_cites_its_range() -> None:
    said = _line("with", "Vera said to me: «the oven is on»", "308")
    again = _line("L0", "Vera said to me: «the oven is on»", "308")
    episode = _line("L1", "Day 1, 07:00 to 07:30, cafe: with Vera; 9 notable moments", "9", "75")
    memory = MemorySection(lines=(said, again, episode), speaker="Vera Lindgren")
    assert _recalls(memory, "the oven is on", "the oven is on") == ("[#308]",)
    assert _recalls(memory, "9 notable moments") == ("[#9-75]",)


def test_the_model_sees_no_token_and_every_other_reader_sees_every_token() -> None:
    memory = _gate4()
    shown = memory.render(for_model=True)
    assert "[#" not in shown
    assert (
        "«Correction: my bag is now at the library, not the bakery. Same locker code.»\n" in shown
    )
    assert "[#459]" in memory.render() and "[#10,#604]" in memory.render()


def test_the_retired_id_form_is_malformed_not_resolved() -> None:
    parsed = parse_choice(
        Completion(
            text=json.dumps(
                {
                    "act": "say",
                    "to": "Vera Lindgren",
                    "words": "hi",
                    "offer": None,
                    "recalls": [{"memory": 308}],
                }
            ),
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )
    )
    assert isinstance(parsed, SocialChoice)
    outcome = validate(parsed, _situation(), _gate4())
    assert isinstance(outcome, ContentFailure) and outcome.reason == "malformed_recall"


def test_gate6_my_own_reply_is_refused_as_evidence_of_what_vera_said() -> None:
    """§11.17, the sixth gate's turn 7: the model cited Alice's own reply #516 ("Yes, I do. My locker code is
    VKZ-7999 and your bag is at the bakery.") for the code. Alice's lines are shown for context but are not
    citable; that quote is refused as `own_line`, the others resolve as before. The fixture is the logged memory
    section with Alice's lines marked as the store now marks them (`access.mine`; the log predates the mark)."""
    raw = json.loads((FIXTURES / "gate6_turn7_memory.json").read_text(encoding="utf-8"))
    memory = MemorySection.model_validate_json(json.dumps(raw["memory"]))
    answer = parse_choice(
        Completion(
            text=raw["answer"],
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )
    )
    assert isinstance(answer, SocialChoice)
    outcome = validate(answer, _situation(), memory)
    assert isinstance(outcome, Say)
    assert outcome.recalls == ("[#628]", "[#524]")
    assert [q.outcome for q in outcome.quoted] == ["resolved", "own_line", "resolved"]
    assert "Yes, I do. My locker code is VKZ-7999" in memory.render(for_model=True), (
        "shown for context"
    )


def test_gate7_my_own_reply_is_traced_back_to_what_vera_said() -> None:
    """§11.20 (operator ruling 2026-11-30, "全都同意"), the seventh gate's turn 7: the model's only quote was Alice's
    own turn-3 reply #591. That reply's recorded citations (its consult cited the correction #542) are followed
    back, so the quote stands for #542, Vera's line; the chain is in the record. The fixture is the logged turn-7
    section with Alice's lines marked as the store marks them and each carrying the recalls its consult logged."""
    raw = json.loads((FIXTURES / "gate7_turn7_memory.json").read_text(encoding="utf-8"))
    memory = MemorySection.model_validate_json(json.dumps(raw["memory"]))
    answer = parse_choice(
        Completion(
            text=raw["answer"],
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )
    )
    assert isinstance(answer, SocialChoice)
    outcome = validate(answer, _situation(), memory)
    assert isinstance(outcome, Say)
    assert outcome.recalls == ("[#542]",)
    traced = outcome.quoted[0]
    assert (
        traced.outcome == "traced"
        and traced.chain == ("[#591]", "[#542]")
        and traced.sources == ("[#542]",)
    )
    assert "#399" not in "".join(outcome.recalls), (
        "turn 3 cited only the correction: the code line is not reached"
    )


def _said(event: str, words: str, cites: tuple[str, ...]) -> SectionLine:
    line = _line("with", f"Day 1 08:00: I said to Vera: «{words}»", event)
    return line.model_copy(update={"mine": True, "cites": cites})


def test_a_trace_through_my_own_lines_ends_at_another_persons_line_and_guards_cycles() -> None:
    vera = _line("with", "Day 1 07:59: Vera said to me: «my locker code is QRT-1234»", "100")
    first = _said("200", "I noted your code", ("[#100]",))
    second = _said("300", "As I said, I noted your code earlier today", ("[#200]",))
    memory = MemorySection(lines=(vera, first, second), speaker="Vera Lindgren")
    assert memory.trace(second) == (("[#100]",), ("[#300]", "[#200]", "[#100]")), (
        "two of mine, then Vera's"
    )
    loop_a = _said("400", "round and round we go", ("[#500]",))
    loop_b = _said("500", "and round again we go", ("[#400]",))
    looping = MemorySection(lines=(loop_a, loop_b), speaker="Vera Lindgren")
    assert looping.trace(loop_a) == ((), ("[#400]", "[#500]")), "a cycle ends with no source"
    outcome = validate(_say("round and round we go"), _situation(), looping)
    assert isinstance(outcome, Say) and outcome.recalls == ()
    assert outcome.quoted[0].outcome == "own_line" and outcome.quoted[0].chain == (
        "[#400]",
        "[#500]",
    )


def test_a_trace_is_bounded_and_needs_shown_lines() -> None:
    vera = _line("with", "Day 1 07:59: Vera said to me: «my locker code is QRT-1234»", "100")
    deep = [
        _said(str(200 + i), f"step number {i} of mine", (f"[#{199 + i}]",)) for i in range(1, 5)
    ]
    deep[0] = deep[0].model_copy(update={"cites": ("[#100]",)})
    memory = MemorySection(lines=(vera, *deep), speaker="Vera Lindgren")
    assert memory.trace(deep[2])[0] == ("[#100]",), "three lines of mine deep reaches Vera"
    assert memory.trace(deep[3])[0] == (), "four is past TRACE_DEPTH"
    unshown = _said("600", "something you told me before", ("[#9999]",))
    assert MemorySection(lines=(unshown,)).trace(unshown)[0] == (), (
        "a cite naming no shown line gives nothing"
    )


def test_the_record_keeps_every_claimed_quote_with_what_it_resolved_to() -> None:
    """Red team 565-aprime §1: attribution quality is read from the decision record, claimed against resolved,
    without re-parsing the raw answer."""
    outcome = validate(
        _say("my locker code is EZY-0795", "locker code is EZY-0795", "my bag is at the garage"),
        _situation(),
        _gate4(),
    )
    assert isinstance(outcome, Say)
    assert outcome.recalls == ("[#308]",)
    assert outcome.quoted == (
        Quoted(quote="my locker code is EZY-0795", resolved="[#308]", outcome="resolved"),
        Quoted(quote="locker code is EZY-0795", resolved=None, outcome="ambiguous"),
        Quoted(quote="my bag is at the garage", resolved=None, outcome="no_line"),
    )
    logged = outcome.model_dump(mode="json")
    assert logged["quoted"][1] == {
        "quote": "locker code is EZY-0795",
        "resolved": None,
        "outcome": "ambiguous",
    }
    bare = validate(_say(), _situation(), _gate4())
    assert isinstance(bare, Say) and "quoted" not in bare.model_dump(mode="json"), (
        "a proposal without quotes is logged as before"
    )
