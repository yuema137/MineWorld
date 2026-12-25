"""The scale harness's per-PR smoke run (pr-s28g §5.3, AC-g-4, AC-g-6): the café tiled to 24 people, 2 days, one
home per block in two workers, two seats rebuilt alone. Every check holds; then each S-n is shown to fire on a
copy of the results with one planted violation. The 300-day gates are the nightly's (`test_memory_scale.py`).
"""

from __future__ import annotations

import json
import re
from dataclasses import replace
from pathlib import Path

import pytest
from binary import REPOSITORY
from memory_fixtures import ALICE, BOB, CAFE, INSTANCE, spoke
from mineworld_sdk.wire.ids import EntityKey
from scale_checks import RSS_PEAKS, check, rss_bound, seat_explained, timings
from scale_harness import (
    EXPLAINED_IDS,
    ScaleRun,
    ScaleSpec,
    SeatResult,
    explained_as,
    run_scale,
    tiled_world,
)
from scale_losses import Losses, Rule

from mineworld_cognition.memory.home import MemoryHome
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.records import StoreIdentity, event_key

TESTS = Path(__file__).resolve().parent
HARNESS = TESTS / "scale_harness.py"
MODULES = (
    HARNESS,
    TESTS / "scale_checks.py",
    TESTS / "scale_relations.py",
    TESTS / "scale_losses.py",
)


KNOWN_PLACES = 9
"""Some people meet more places than this within the two days, so they forget some; the others keep a good number of
rows, which S-5 compares. In the nightly gates nobody reaches the shipped limit of 256 (S-6)."""


@pytest.fixture(scope="module")
def smoke(tmp_path_factory: pytest.TempPathFactory) -> ScaleRun:
    scratch = tmp_path_factory.mktemp("scale")
    world = tiled_world(REPOSITORY / "worlds" / "social-cafe", 24, scratch)
    spec = ScaleSpec(
        world=world,
        days=2,
        seed=7,
        frame=4096,
        homes="per-block",
        workers=2,
        sample=2,
        continuity=False,
        steady=True,
        window_checks=False,
        anchors_max=KNOWN_PLACES,
    )
    return run_scale(spec, scratch)


def _one(run: ScaleRun, prefix: str) -> list[str]:
    return [message for message in check(run) if message.startswith(prefix)]


def _of(run: ScaleRun, seat: str) -> list[str]:
    """The planted seat's own messages (`S-n <seat>: ...`): another seat's finding never decides a plant."""
    return [message for message in check(run) if message.partition(":")[0].split(" ")[-1] == seat]


@pytest.mark.real_binary
def test_the_smoke_run_holds_every_check(smoke: ScaleRun) -> None:
    assert len(smoke.homes) == 2
    assert sum(len(home.seats) for home in smoke.homes) == 24
    assert len(smoke.rebuilt) == 2
    assert all(seat.facts > 0 for home in smoke.homes for seat in home.seats)
    assert check(smoke) == []


@pytest.mark.real_binary
def test_each_check_fires_on_its_planted_violation(smoke: ScaleRun) -> None:
    home = smoke.homes[0]
    seat = home.seats[0]
    bounds = smoke.bounds

    def with_home(**changes: object) -> ScaleRun:
        return replace(smoke, homes=(replace(home, **changes), *smoke.homes[1:]))  # type: ignore[arg-type]

    def with_seat(**changes: object) -> ScaleRun:
        return with_home(seats=(replace(seat, **changes), *home.seats[1:]))  # type: ignore[arg-type]

    assert _one(with_seat(largest_size=bounds.bound + 1), "S-1")
    assert _one(with_seat(largest_after_pass=bounds.target + 1), "S-1")
    assert _one(with_home(physical=home.logical + 1), "S-2")
    assert _one(with_home(file_bytes=home.physical * 10 + 9 * 1_048_576), "S-3")
    assert _one(with_home(peak_rss=10 * 1024**3), "S-4")
    # S-9b: one seat lost a fact; and rules that a forced pass kept from being judged for every followed seat.
    sound = Losses(Rule(1), Rule(1), Rule(1), Rule(1))
    assert _one(with_seat(losses=replace(sound, covered=Rule(1, ("7",)))), "S-9b")
    unjudged = with_seat(losses=replace(sound, covered=None, keepsakes=None))
    assert len(_one(unjudged, "S-9b")) == 2
    assert "not judged, forced pass" in json.dumps(timings(unjudged))
    sampled = next(key for key in smoke.rebuilt)
    owner = next(one for one in smoke.homes if any(s.seat == sampled for s in one.seats))
    planted = tuple(
        replace(s, dump_sha256="0" * 64) if s.seat == sampled else s for s in owner.seats
    )
    others = tuple(one for one in smoke.homes if one is not owner)
    assert _one(replace(smoke, homes=(replace(owner, seats=planted), *others)), "S-5")
    unbuilt = {key: digest for key, digest in smoke.rebuilt.items() if key != sampled}
    assert any("INCONCLUSIVE" in m for m in _one(replace(smoke, rebuilt=unbuilt), "S-5"))
    assert _one(with_home(anchor_rows_max=home.anchors_max + 1), "S-6")
    unreached = with_home(places_met_max=home.anchors_max)
    assert any("INCONCLUSIVE" in m for m in _one(unreached, "S-6"))
    assert '"not reached"' in json.dumps(timings(unreached))
    cafe = replace(smoke, spec=replace(smoke.spec, continuity=True))
    # AS28-12' (a): sharing lost, the shared lines as large as the seats' own copies would be.
    unshared = replace(
        cafe,
        homes=(
            replace(home, shared_physical=sum(s.shareable for s in home.seats) + 1),
            *smoke.homes[1:],
        ),
    )
    assert _one(unshared, "S-7a")
    # (b): private bytes grew past 1.5 x the plateau point, and a plateau point never measured.
    plateau = replace(cafe, spec=replace(cafe.spec, plateau_day=1))
    assert _one(plateau, "S-7b")  # the smoke run has no day-1 measurement: INCONCLUSIVE
    grown = replace(
        plateau,
        homes=(
            replace(
                home,
                seats=(replace(seat, private_at_plateau=100, private_end=151), *home.seats[1:]),
            ),
            *smoke.homes[1:],
        ),
    )
    assert any("S-7b" in m and "151" in m for m in _of(grown, seat.seat))
    # (c): a fact day without its daily pass, a repeated pass, and a seat with one fact day only.
    for planted in (
        with_seat(day_passes=seat.day_passes[:-1]),
        with_seat(day_passes=(*seat.day_passes, *seat.day_passes[-1:])),
        with_seat(fact_days=seat.fact_days[:1], day_passes=()),
    ):
        assert any(m.startswith("S-7c") for m in _of(planted, seat.seat))
    # The probe's windows: a broken relation, and one that covered nothing (INCONCLUSIVE).
    windowed = replace(smoke, spec=replace(smoke.spec, window_checks=True))
    broken = replace(seat, rw0_covered=10, rw0_broken=1, rw1_covered=10, rw1_broken=0)
    empty = replace(seat, rw0_covered=10, rw0_broken=0, rw1_covered=0, rw1_broken=0)
    for planted_seat, word in ((broken, "R-W0 broken"), (empty, "R-W1 INCONCLUSIVE")):
        run = replace(
            windowed, homes=(replace(home, seats=(planted_seat, *home.seats[1:])), *smoke.homes[1:])
        )
        assert any(m.startswith("S-7w") and word in m for m in _of(run, seat.seat))
    # R-W0 is judged only when the daily passes hold (S-7c): without them only S-7c speaks.
    no_passes = replace(broken, day_passes=broken.day_passes[:-1])
    run = replace(
        windowed, homes=(replace(home, seats=(no_passes, *home.seats[1:])), *smoke.homes[1:])
    )
    mine = _of(run, seat.seat)
    assert any(m.startswith("S-7c") for m in mine)
    assert not any("R-W0" in m for m in mine), mine
    marked = replace(
        seat,
        dump_sha256="0" * 64,
        l2_empty_days=(9,),
        most_met_in_l3=False,
        explained_as={"held": EXPLAINED_IDS - 3, "incoherent": 3},
    )
    messages = check(
        replace(cafe, homes=(replace(home, seats=(marked, *home.seats[1:])), *smoke.homes[1:]))
    )
    assert any(m.startswith("S-8") and "L2 empty" in m for m in messages)
    assert any(m.startswith("S-8") and "INCONCLUSIVE" in m for m in messages)
    assert any(m.startswith("S-8") and "most-met" in m for m in messages)
    assert any(m.startswith("S-9") and "'incoherent': 3" in m for m in messages)


def test_s9_sees_a_record_that_nothing_in_memory_accounts_for() -> None:
    # The record and its episode are both gone. With the episode left, the answer would be `merged` (`EXPLAINED`).
    # Every drawn id was perceived, so `never-perceived` cannot be the answer: a loss reads `incoherent`.
    facts = [spoke(n, 9 * 3600 + n, BOB, ALICE, "Hi.", CAFE) for n in range(10, 20)]
    perceived = frozenset(one.id for one in facts)
    drawn = [facts[n % len(facts)].id for n in range(EXPLAINED_IDS)]
    with MemoryHome.open(":memory:", INSTANCE) as home:
        view = home.seat(
            StoreIdentity(world_instance=INSTANCE, seat=EntityKey("alice"), self_entity=ALICE)
        )
        ingest(view, facts, facts[-1].id)
        sound = explained_as(view, drawn, perceived)
        lost = event_key(facts[4].id)
        with view.transaction() as db:
            view.release([lost])
            db.execute("DELETE FROM episodes WHERE seat = ?", (view.seat_id,))
        broken = explained_as(view, drawn, perceived)
    assert sound == {"held": EXPLAINED_IDS}
    assert broken == {"held": EXPLAINED_IDS * 9 // 10, "incoherent": EXPLAINED_IDS // 10}

    def seat(found: dict[str, int] | None) -> SeatResult:
        return SeatResult("alice", 10, 0, 0, 0, 0, None, explained_as=found)

    assert seat_explained(seat(sound)) == []
    assert "'incoherent': 100" in seat_explained(seat(broken))[0]
    late = {"held": EXPLAINED_IDS - 1, "not-yet-delivered": 1}
    assert "'not-yet-delivered': 1" in seat_explained(seat(late))[0]
    # Nothing asked is never a pass.
    assert "INCONCLUSIVE" in seat_explained(seat({}))[0]
    assert "INCONCLUSIVE" in seat_explained(seat(None))[0]


def test_s4_bounds_are_the_measured_peaks_times_one_and_a_quarter() -> None:
    # AS28-17 as amended (operator 2026-12-09, #739): per OS, the largest measured peak x 1.25, rounded up to a MiB.
    # Pinned: a new measured peak changes these numbers here, deliberately, with its run cited in RSS_PEAKS.
    assert {platform: rss_bound(platform) for platform in RSS_PEAKS} == {
        "linux": 287 * 1_048_576,  # 240 586 752 x 1.25 = 300 733 440
        "darwin": 322 * 1_048_576,  # 269 287 424 x 1.25 = 336 609 280
        "win32": 240 * 1_048_576,  # 200 835 072 x 1.25 = 251 043 840
    }
    for platform, (peak, run) in RSS_PEAKS.items():
        assert peak * 5 // 4 <= rss_bound(platform) < peak * 5 // 4 + 1_048_576, platform
        assert run.startswith("nightly "), run
    with pytest.raises(KeyError):
        rss_bound("an-unmeasured-platform")


def test_the_harness_writes_no_perceived_fact_and_imports_no_model() -> None:
    # AC-g-6: the only file the harness opens for writing is the timings file; no backend, gateway or record.
    text = "\n".join(module.read_text(encoding="utf-8") for module in MODULES)
    # A bare `open(` or `Path.open(` (never `MemoryHome.open(`, which opens the home) would be a file write.
    assert re.findall(r"\.write_text\(|\.write_bytes\(|(?<![\w.])open\(|\b\w+\.open\(", text) == [
        "MemoryHome.open(",
        "MemoryHome.open(",
        ".write_text(",
    ]
    assert not re.search(r"^(from|import) \S*(backend|gateway|record)\b", text, re.MULTILINE)
