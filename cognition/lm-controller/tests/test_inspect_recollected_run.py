"""`mineworld-memory recollection` over a real session (`person-memory.md` §7): two scripted seats live in a Market Town
that remembers, the run is stopped after a day and resumed, and the report is held against a recount of the raw logs
that shares no code with it.

No live model: `lockstep_teller.py` supplies a scripted one to the shipped `--lockstep` entry. Alice tells people the
newest price in her section and quotes its line; Bob tells a dollar more and quotes nothing.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from collections import Counter, defaultdict
from collections.abc import Callable, Iterable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import pytest
from binary import REPOSITORY, mineworld
from test_lockstep_closings import Lane
from test_memory_quality import tool

from mineworld_cognition.controller.recollection import without_recollection
from mineworld_cognition.inspect.recollected import RecollectionReport
from mineworld_cognition.memory.retrieve import MemorySection

pytestmark = pytest.mark.real_binary

type Raw = dict[str, Any]
HEADER = "What I did and know:"
BYTES = 600


@dataclass(frozen=True)
class Session:
    root: Path
    logs: dict[str, list[Path]]
    streams: dict[str, Path]

    def raw(self, seat: str) -> list[Raw]:
        """The seat's decisions as the log holds them, oldest first."""
        lines = [
            json.loads(line)
            for path in self.logs[seat]
            for line in path.read_text(encoding="utf-8").splitlines()
        ]
        return [line for line in lines if line["kind"] == "decision"]


def _lived(root: Path, *stops: int, settings: str = "") -> Session:
    """A session up to each day of `stops`, resumed from its save after each but the last."""
    world = root / "world" / "market-town"
    tool.town(REPOSITORY / "worlds" / "market-town", world)
    lane = Lane(root, script="lockstep_teller.py", world=world)
    config = lane.config()
    with config.open("a", encoding="utf-8") as controller:
        controller.write(settings)
    for day in stops:
        lane.run(day, config)
    streams = {seat: root / f"{seat}.jsonl" for seat in ("alice", "bob")}
    for seat, stream in streams.items():
        said = mineworld("perceived", world, "--save", lane.save, "--person", seat, "--json")
        stream.write_text(said, encoding="utf-8")
    logs = {
        seat: sorted(lane.store.glob(f"{seat}.decisions.jsonl*"), reverse=True) for seat in streams
    }
    return Session(root, logs, streams)


@pytest.fixture(scope="module")
def session(tmp_path_factory: pytest.TempPathFactory) -> Session:
    """Two people who think once an hour, which is off by default: otherwise they do too little to fill a section."""
    return _lived(tmp_path_factory.mktemp("teller"), 1, 2, settings="think_every_minutes = 60\n")


def test_a_shop_i_bought_from_is_nobody_i_know(session: Session) -> None:
    """#995: the seller of a shop is a counterpart of the purchase and has no name. It was "someone: met on day 1"."""
    for seat, stream in session.streams.items():
        bought = [
            fact
            for line in stream.read_text(encoding="utf-8").splitlines()
            if (fact := json.loads(line)).get("event_type") == "sold"
        ]
        assert bought, f"{seat} saw nothing sold, so this says nothing"
        known = [
            line["text"]
            for decision in session.raw(seat)
            for line in decision["input"]["memory"]["lines"]
            if line["level"] == "L3"
        ]
        assert known, "somebody has a line"
        assert [text for text in known if text.startswith("someone")] == []


def _run(
    streams: Iterable[Path], logs: Iterable[Path], *more: str
) -> subprocess.CompletedProcess[str]:
    command = [sys.executable, "-m", "mineworld_cognition.inspect.cli", "recollection", *more]
    for option, paths in (("--perceived", streams), ("--log", logs)):
        for path in paths:
            command += [option, str(path)]
    return subprocess.run(command, capture_output=True, encoding="utf-8", timeout=120, check=False)


def _report(streams: Iterable[Path], logs: Iterable[Path]) -> RecollectionReport:
    done = _run(streams, logs, "--json")
    assert done.returncode == 0, done.stderr
    return RecollectionReport.model_validate(json.loads(done.stdout), strict=False)


def _of(session: Session, *seats: str) -> RecollectionReport:
    return _report(session.streams.values(), [log for seat in seats for log in session.logs[seat]])


def _rewritten(session: Session, change: Callable[[list[Raw]], list[Raw]]) -> RecollectionReport:
    """The report on Bob's real log after `change`."""
    path = session.root / "changed.jsonl"
    path.write_text(
        "".join(json.dumps(each) + "\n" for each in change(session.raw("bob"))), encoding="utf-8"
    )
    return _report(session.streams.values(), [path])


# --- The recount, from the raw log -------------------------------------------------------------------------------


def _section(decision: Raw) -> list[Raw]:
    return [
        line for line in decision["input"]["memory"]["lines"] if line["level"] == "recollection"
    ]


def _token(line: Raw) -> str:
    return f" [#{line['citation']['ranges'][0]['first']}]"


def _size(decision: Raw) -> int:
    lines = [HEADER, *(line["text"] + _token(line) for line in _section(decision))]
    return sum(len(line.encode()) + 1 for line in lines) if len(lines) > 1 else 0


def _me(decision: Raw) -> Raw:
    observed = decision["input"]["observation"]
    return next(each for each in observed["entities"] if each["id"] == observed["observer"])


def _rows(decision: Raw) -> list[Raw]:
    """The rows that could be shown: the newest alone of a slot that says so, and of two rows of one subject and fact
    the person's own."""
    found = [
        each for each in _me(decision)["components"] if each["component_type"] == "recollection"
    ]
    rows: list[Raw] = found[0]["payload"]["rows"] if found else []

    def age(row: Raw) -> tuple[int, int]:
        return row["last_at"], int(row["cites"][1])

    def own(row: Raw) -> bool:
        return row["source"] != "witnessed" or row["subject"] == "myself"

    return [
        row
        for row in rows
        if not (
            row["newest_only"] and any(o["slot"] == row["slot"] and age(o) > age(row) for o in rows)
        )
        and (
            own(row)
            or not any(
                own(o) and o["subject"] == row["subject"] and age(o) == age(row) for o in rows
            )
        )
    ]


def _telling(decision: Raw) -> str | None:
    """What the script had the seat say of a price, when it did."""
    proposal: Raw = decision["record"]["proposal"] or {}
    words: str = proposal.get("words", "")
    return words if proposal.get("kind") == "say" and " costs $" in words else None


def _elsewhere(decision: Raw, words: str, *, named: bool = True) -> bool:
    """Whether the page has the price outside the section: beside the thing's name, or, unless `named`, anywhere."""
    what, price = words.removeprefix("The ").removesuffix(".").split(" costs ")
    given = decision["input"]
    texts = [line["text"] for line in given["memory"]["lines"] if line["level"] != "recollection"]
    texts += [
        given["trigger"]["words"],
        *(offer.get("wording") or "" for offer in given["situation"]["offers"]),
    ]
    first = what.split()[0].lower()
    return any(price in text and (not named or first in text.lower()) for text in texts)


def _nowhere_else(decision: Raw, words: str) -> None:
    """Takes the price that `words` tell off the page, but for the section: every other line, offer and occasion that
    has it."""
    price = words.removesuffix(".").split(" costs ")[1]
    given = decision["input"]
    memory, situation = given["memory"], given["situation"]
    memory["lines"] = [
        line
        for line in memory["lines"]
        if line["level"] == "recollection" or price not in line["text"]
    ]
    situation["offers"] = [
        offer for offer in situation["offers"] if price not in (offer.get("wording") or "")
    ]
    if price in given["trigger"]["words"]:
        given["trigger"]["words"] = "I think about my day."


def _day(decision: Raw) -> int:
    return decision["input"]["observation"]["at"] // 86_400 + 1


# --- The tests -------------------------------------------------------------------------------------------------------


def test_the_sections_bytes_and_the_rows_without_room_are_those_of_the_raw_log(
    session: Session,
) -> None:
    report = _of(session, "alice", "bob")
    assert (report.superseded, report.not_in_save) == (0, 0)
    found = {(row.day, row.person.split()[0].lower()): row for row in report.fullness}
    crowded = 0
    for seat in ("alice", "bob"):
        raw = session.raw(seat)
        for day in {_day(each) for each in raw}:
            of_day = [each for each in raw if _day(each) == day]
            sizes = [size for each in of_day if (size := _size(each))]
            out = [len(_rows(each)) - len(_section(each)) for each in of_day]
            row = found.pop((day, seat))
            assert (row.consults, row.shown) == (len(of_day), len(sizes))
            assert (row.largest_bytes, row.no_room) == (max(sizes), sum(o > 0 for o in out))
            assert row.rows_without_room == max(out)
            assert (
                sizes.count(row.median_bytes)
                and row.median_bytes in sorted(sizes)[len(sizes) // 2 - 1 :][:2]
            )
            assert row.largest_bytes <= BYTES and not row.squeezed and not row.unnamed
            crowded += row.no_room
    assert not found and crowded, "the session is long enough to fill a section"


def test_the_rows_left_out_are_told_by_slot_by_whose_act_and_by_age(session: Session) -> None:
    whose = {"mine": "my own act", "happened-to-me": "done to me", "witnessed": "seen or told"}
    held: Counter[tuple[str, str]] = Counter()
    hours: dict[tuple[str, str], list[int]] = defaultdict(list)
    for each in [*session.raw("alice"), *session.raw("bob")]:
        shown = {_token(line) for line in _section(each)}
        for row in _rows(each):
            key = row["slot"], whose[row["source"]]
            held[key] += 1
            if f" [#{row['cites'][1]}]" not in shown:
                hours[key].append((each["input"]["observation"]["at"] - row["last_at"]) // 3_600)
    report = _of(session, "alice", "bob")
    assert {(row.slot, row.whose): row.held for row in report.left_out} == held
    found = {(row.slot, row.whose): row for row in report.left_out if row.left_out}
    assert found.keys() == hours.keys() and found
    for key, row in found.items():
        ages = sorted(hours[key])
        assert (row.left_out, row.newest_hours, row.oldest_hours) == (len(ages), ages[0], ages[-1])
        assert row.median_hours == ages[(len(ages) - 1) // 2]


def test_a_row_left_out_is_in_question_when_it_was_just_spoken_of(session: Session) -> None:
    def spoken_of(raw: list[Raw]) -> list[Raw]:
        for each in raw:
            shown = {_token(line) for line in _section(each)}
            for row in _rows(each):
                if f" [#{row['cites'][1]}]" not in shown and "named" in row["subject"]:
                    named = row["subject"]["named"]
                    each["input"]["trigger"]["words"] = f"What of {named['kind']} {named['id']}?"
                    return [each]
        raise AssertionError("the session leaves out a row about something named")

    out = _rewritten(session, spoken_of).left_out
    assert sum(row.in_question for row in out) == 1
    assert not any(row.in_question for row in _of(session, "bob").left_out)


def test_the_log_of_a_real_session_says_what_gave_way(session: Session) -> None:
    """Each line a row of the person's own replaced under "The last day" is in the log, and no such line is missing:
    putting it back gives the sections in their order and that day newest first, with nothing of mine left."""
    levels = ["with", "L3", "L2", "L1", "L0"]
    put_back = 0
    for each in session.raw("alice"):
        memory = MemorySection.model_validate_json(json.dumps(each["input"]["memory"]))
        page = without_recollection(memory)
        order = [levels.index(line.level) for line in page.lines]
        last_day = [int(line.citation.ranges[0].first) for line in page.lines if line.level == "L0"]
        assert order == sorted(order) and last_day == sorted(last_day, reverse=True)
        assert len(page.lines) == len(memory.lines) - len(_section(each)) + len(
            memory.gave_way or ()
        )
        for gone in memory.gave_way or ():
            put_back += 1
            assert gone.line.level == "L3" or any(
                _token(one).strip() == gone.line.citation.token() for one in _section(each)
            )
    assert put_back


def test_a_step_aside_for_somebody_is_perceived_and_is_on_no_page(session: Session) -> None:
    """No pack words `gave-way`, for it is nothing to tell (`wordings-untold.txt`), so its name must not stand in for
    a sentence either."""
    for seat, stream in session.streams.items():
        kinds = Counter(
            json.loads(line)["event_type"]
            for line in stream.read_text(encoding="utf-8").splitlines()
        )
        assert kinds["gave-way"], f"{seat} saw people make room"
        for each in session.raw(seat):
            page = {part: each["input"][part] for part in ("memory", "trigger", "situation")}
            assert "gave-way" not in json.dumps(page)


def test_a_quoted_row_is_counted_by_slot_and_apart_when_the_page_said_it_elsewhere(
    session: Session,
) -> None:
    # Whether the page has a price elsewhere is chance: what others bought that day, what was said, where she stands. So
    # every second telling of a purchase of hers, and of one she saw, is held against a page without it.
    raw = session.raw("alice")
    told = [(each, words) for each in raw if (words := _telling(each)) is not None]
    for seen in (True, False):
        of = [pair for pair in told if bool(pair[0]["record"]["proposal"]["recalls"]) is seen]
        for each, words in of[::2]:
            _nowhere_else(each, words)
    path = session.root / "alice-apart.jsonl"
    path.write_text("".join(json.dumps(each) + "\n" for each in raw), encoding="utf-8")
    report = _report(session.streams.values(), [path, *session.logs["bob"]])
    twice = sum(_elsewhere(each, words) for each, words in told)
    assert told and twice and len(told) > twice, "the session holds both kinds"

    # Both kept and unkept recalls count: the controller keeps none of a record of my own act.
    own = [each for each, _ in told if not each["record"]["proposal"]["recalls"]]
    by_slot = {row.slot: row for row in report.slots}
    bought, saw = by_slot["economy.i-bought"], by_slot["economy.price-at"]
    assert own and bought.mine and not saw.mine
    for use, of in (
        (report.own, own),
        (report.seen, [each for each, _ in told if each not in own]),
    ):
        apart = sum(_elsewhere(each, words) for each, words in told if each in of)
        assert (use.cited, use.cited_shown_twice) == (len(of) - apart, apart)
        assert (use.unclear, use.misquoted) == (0, 0)
    everybody = [*raw, *session.raw("bob")]
    assert report.own.on_page == sum(
        any(x.get("mine") for x in _section(each)) for each in everybody
    )
    assert report.seen.on_page == sum(
        any(not x.get("mine") for x in _section(each)) for each in everybody
    )
    assert bought.cited + bought.cited_shown_twice == len(own)
    assert saw.cited + saw.cited_shown_twice == len(told) - len(own)
    assert not by_slot["consumption.i-ate"].cited and by_slot["consumption.i-ate"].on_page


def test_a_price_said_is_held_against_the_row_and_a_false_one_is_listed(session: Session) -> None:
    report = _of(session, "alice", "bob")
    lines = {
        fact["id"]: fact["payload"]["payload"]["utterance"]
        for stream in session.streams.values()
        for fact in map(json.loads, stream.read_text(encoding="utf-8").splitlines())
        if fact["event_type"] == "spoke"
    }
    said = {
        seat: [
            (each, words)
            for each in session.raw(seat)
            if (words := _telling(each)) is not None
            and any(lines.get(e) == words for e in each.get("said", ()))
        ]
        for seat in ("alice", "bob")
    }
    twice = sum(_elsewhere(each, words, named=False) for each, words in said["alice"])
    assert (report.said.agrees, report.said.agrees_shown_twice) == (
        len(said["alice"]) - twice,
        twice,
    )
    for rows, elsewhere in ((report.said.differs, False), (report.said.differs_shown_twice, True)):
        lines_of = [w for each, w in said["bob"] if _elsewhere(each, w, named=False) is elsewhere]
        assert lines_of and [row.line for row in rows] == lines_of
        assert all(row.person.startswith("Bob") for row in rows)


def test_the_share_stands_beside_the_words_lower_bound_and_no_use_is_said_to_be_none_found(
    session: Session,
) -> None:
    everybody = _run(
        session.streams.values(), [log for logs in session.logs.values() for log in logs]
    )
    share, _ = [
        line for line in everybody.stdout.splitlines() if line.startswith("decisions that cited")
    ]
    assert "lower bound" in share and "NO USE FOUND" not in everybody.stdout
    bob = _run(session.streams.values(), session.logs["bob"])
    assert (
        "cited a row of what they saw or were told that alone stated the fact: 0 of" in bob.stdout
        and "NO USE FOUND" in bob.stdout
    )
    assert _of(session, "bob").shares_are == "lower bound"


def test_a_section_that_was_never_full_is_said_to_be_so(session: Session, tmp_path: Path) -> None:
    """A day at the default settings, without the hourly thought."""
    quiet = _lived(tmp_path, 1)
    raw = [each for seat in quiet.logs for each in quiet.raw(seat)]
    assert raw and all(each["input"]["trigger"]["kind"] != "rhythm" for each in raw)
    for lived, never_full in ((quiet, True), (session, False)):
        said = _run(lived.streams.values(), [log for logs in lived.logs.values() for log in logs])
        assert said.returncode == 0, said.stderr
        assert ("NEVER FULL: every row held found room" in said.stdout) is never_full
    fullness = _of(quiet, *quiet.logs).fullness
    assert any(row.shown for row in fullness) and not any(row.no_room for row in fullness)


def test_a_report_without_any_section_says_nothing_of_its_room(session: Session) -> None:
    """The command refuses logs in which nobody was shown a row; the text does not rely on that."""
    [row, *_] = _of(session, "bob").fullness
    none = row.model_copy(update={"shown": 0, "no_room": 0, "squeezed": 0})
    report = _of(session, "bob").model_copy(update={"fullness": (none,), "left_out": ()})
    assert "NEVER FULL" not in report.text()


def test_a_stretch_that_was_run_again_counts_once(session: Session) -> None:
    """A stop and a resume from an earlier instant log the stretch between them twice."""

    def again(raw: list[Raw]) -> list[Raw]:
        at = raw[-20]["input"]["observation"]["at"]
        return raw + [each for each in raw if each["input"]["observation"]["at"] >= at]

    whole, twice = _of(session, "bob"), _rewritten(session, again)
    assert twice.superseded >= 20 and twice.decisions == whole.decisions + twice.superseded
    assert twice.fullness == whole.fullness and twice.said == whole.said


def test_a_row_that_would_have_fitted_is_not_one_without_room(session: Session) -> None:
    """The whole memory part has a ceiling too, and the section's last line gives way to it."""

    def squeezed(raw: list[Raw]) -> list[Raw]:
        each = next(
            one for one in raw if len(_section(one)) > 1 and len(_rows(one)) == len(_section(one))
        )
        each["input"]["memory"]["lines"].remove(_section(each)[-1])
        return [each]

    report = _rewritten(session, squeezed)
    [row] = report.fullness
    assert (row.no_room, row.squeezed) == (0, 1)
    # Held all the same: the row is one of its slot's.
    [each] = squeezed(session.raw("bob"))
    assert sum(slot.held for slot in report.left_out) == len(_rows(each)) == len(_section(each)) + 1
    assert not any(slot.left_out for slot in report.left_out)
    assert "NEVER FULL" not in report.text(), "the section had room, the memory part had none"


def test_a_row_about_a_thing_the_log_cannot_name_is_said_to_be_unnamed(session: Session) -> None:
    def nameless(raw: list[Raw]) -> list[Raw]:
        each = next(one for one in raw if _section(one))
        for entity in each["input"]["observation"]["entities"]:
            entity["components"] = [
                c for c in entity["components"] if c["component_type"] != "item-catalogue"
            ]
        return [each]

    [row] = _rewritten(session, nameless).fullness
    assert (row.shown, row.no_room, row.squeezed, row.unnamed) == (1, 0, 0, 1)


def test_a_thing_once_seen_keeps_its_name_where_no_catalogue_is(session: Session) -> None:
    """The report is the same when only the first decision had the catalogue in sight."""

    def seen_once(raw: list[Raw]) -> list[Raw]:
        stripped = 0
        for each in raw[1:]:
            for entity in each["input"]["observation"]["entities"]:
                kept = [c for c in entity["components"] if c["component_type"] != "item-catalogue"]
                stripped += len(kept) < len(entity["components"])
                entity["components"] = kept
        assert stripped
        return raw

    assert _rewritten(session, seen_once) == _rewritten(session, lambda raw: raw)


def _first_row(change: Callable[[Raw], None]) -> Callable[[list[Raw]], list[Raw]]:
    """The first decision with a seen price on the page alone, that price's row changed."""

    def changed(raw: list[Raw]) -> list[Raw]:
        for each in raw:
            shown = {_token(line) for line in _section(each)}
            for row in _rows(each):
                if row["slot"] == "economy.price-at" and f" [#{row['cites'][1]}]" in shown:
                    change(row)
                    return [each]
        raise AssertionError("the session shows a seen price")

    return changed


def test_a_slot_kept_longer_says_so(session: Session) -> None:
    def lasting(row: Raw) -> None:
        row["lasting"] = True

    path, plain = session.root / "changed.jsonl", _rewritten(session, _first_row(lambda _: None))
    assert not any(row.lasting for row in plain.left_out)
    kept = [row for row in _rewritten(session, _first_row(lasting)).left_out if row.lasting]
    assert [row.slot for row in kept] == ["economy.price-at"]
    printed = _run(session.streams.values(), [path]).stdout.splitlines()
    assert any(re.match(r"economy\.price-at +seen or told +yes ", line) for line in printed)


def test_what_somebody_told_about_me_is_called_so(session: Session) -> None:
    def about_me(row: Raw) -> None:
        row["subject"] = "myself"

    found = [row.whose for row in _rewritten(session, _first_row(about_me)).left_out]
    assert found.count("about me") == 1


def test_a_quote_for_something_the_row_does_not_state_is_no_use_of_it(session: Session) -> None:
    def misquoted(raw: list[Raw]) -> list[Raw]:
        each = next(one for one in raw if _telling(one) and _section(one))
        line = _section(each)[0]["text"]
        each["record"]["proposal"]["quoted"] = [
            {
                "quote": line,
                "resolved": None,
                "outcome": "value_missing",
                "fact": "rent is $7777.77",
            }
        ]
        return [each]

    report = _rewritten(session, misquoted)
    assert [(use.cited, use.cited_shown_twice) for use in (report.seen, report.own)] == [(0, 0)] * 2
    assert report.seen.misquoted + report.own.misquoted == 1


def _quoting(each: Raw, quote: str, fact: str) -> None:
    each["record"]["proposal"]["quoted"] = [
        {"quote": quote, "resolved": None, "outcome": "ambiguous", "fact": fact}
    ]


def test_a_decision_counts_once_by_the_best_it_did(session: Session) -> None:
    def right_and_wrong(raw: list[Raw]) -> list[Raw]:
        for each in raw:
            seen = [x for x in _section(each) if " for $" in x["text"] and not x.get("mine")]
            if each["record"]["proposal"] and len(seen) > 1:
                _quoting(each, seen[0]["text"], "rent is $7777.77")
                [wrong] = each["record"]["proposal"]["quoted"]
                _quoting(each, seen[1]["text"], seen[1]["text"].split(": ", 1)[1])
                each["record"]["proposal"]["quoted"].append(wrong)
                return [each]
        raise AssertionError("the session shows two seen prices together")

    seen = _rewritten(session, right_and_wrong).seen
    assert (seen.cited + seen.cited_shown_twice, seen.misquoted) == (1, 0)


def test_words_that_rows_of_several_facts_hold_are_credited_to_none(session: Session) -> None:
    where = "at The Daily Bean"

    def vague(raw: list[Raw]) -> list[Raw]:
        for each in raw:
            seen = [x for x in _section(each) if where in x["text"] and not x.get("mine")]
            if each["record"]["proposal"] and len({_token(x) for x in seen}) > 1:
                _quoting(each, where, "The Daily Bean")
                return [each]
        raise AssertionError("the session shows two prices of one shop")

    report = _rewritten(session, vague)
    assert (report.seen.cited, report.seen.cited_shown_twice, report.seen.unclear) == (0, 0, 1)
    assert not any(row.cited or row.cited_shown_twice for row in report.slots)


def test_two_rows_of_one_fact_keep_their_own_slots(session: Session) -> None:
    """Both lines cite one event and stand in another order than the rows; only the text tells which is which."""

    def twins(raw: list[Raw]) -> list[Raw]:
        for each in raw:
            rows, lines = _rows(each), _section(each)
            by_token = {f" [#{row['cites'][1]}]": row for row in rows}
            of = {by_token[_token(line)]["slot"]: line for line in lines}
            if not each["record"]["proposal"] or not {
                "economy.price-at",
                "governance.ballot-result",
            } <= set(of):
                continue
            price, result = of["economy.price-at"], of["governance.ballot-result"]
            row, other = by_token[_token(price)], by_token[_token(result)]
            other["last_at"], other["cites"] = row["last_at"], row["cites"]
            result["citation"] = price["citation"]
            when = price["text"].split(": ", 1)[0]
            result["text"] = when + ": " + result["text"].split(": ", 1)[1]
            _quoting(each, price["text"], price["text"].split(": ", 1)[1])
            held = _me(each)["components"]
            kept = next(c for c in held if c["component_type"] == "recollection")["payload"]
            first = {id(row): 0, id(other): 1}
            kept["rows"] = sorted(kept["rows"], key=lambda one: first.get(id(one), 2))
            shown = each["input"]["memory"]["lines"]
            shown.remove(price)
            shown.insert(shown.index(result) + 1, price)
            return [each]
        raise AssertionError("the session shows a price and a ballot's result together")

    by_slot = {row.slot: row for row in _rewritten(session, twins).slots}
    price, result = by_slot["economy.price-at"], by_slot["governance.ballot-result"]
    assert price.cited + price.cited_shown_twice == 1
    assert result.on_page == 1 and result.cited + result.cited_shown_twice == 0


def test_a_price_heard_just_now_is_no_slip_of_memory(session: Session) -> None:
    alone = {row.event for row in _of(session, "bob").said.differs}

    def heard(raw: list[Raw]) -> list[Raw]:
        each = next(one for one in raw if {int(event) for event in one.get("said", ())} & alone)
        each["input"]["trigger"]["words"] = _telling(each)
        return [each]

    said = _rewritten(session, heard).said
    assert alone and (len(said.differs), len(said.differs_shown_twice)) == (0, 1)


def test_another_saves_streams_and_a_world_without_rows_are_refused(session: Session) -> None:
    empty = session.root / "empty.jsonl"
    empty.write_text("", encoding="utf-8")
    refused = _run([empty], session.logs["bob"])
    assert refused.returncode == 2 and "another save" in refused.stderr

    forgetful = session.root / "forgetful.jsonl"
    raw = session.raw("bob")
    for each in raw:
        me = _me(each)
        me["components"] = [c for c in me["components"] if c["component_type"] != "recollection"]
    forgetful.write_text("".join(json.dumps(each) + "\n" for each in raw), encoding="utf-8")
    refused = _run(session.streams.values(), [forgetful])
    assert refused.returncode == 2 and "recollection" in refused.stderr

    raw[0]["world_instance"] = "f" * 32
    forgetful.write_text("".join(json.dumps(each) + "\n" for each in raw), encoding="utf-8")
    refused = _run(session.streams.values(), [forgetful])
    assert refused.returncode == 2 and "2 worlds" in refused.stderr
