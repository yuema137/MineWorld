"""The per-PR memory scale probe (step-28 §15.1.6, AS28-12' approved 2026-12-06): the 12-person café for 70 days, through
the real binary and the shipped memory code.

It checks AS28-12' (a), the shareable part's byte ratio, and (c), one daily pass for each fact day after the first.
It also checks the window relations R-W0 and R-W1 of `consolidate`, each of which must cover a non-zero count.
Seventy days because an episode merges into its chapter only once it is `l1_weeks` (8) weeks old, so R-W1 can only
be violated after about nine weeks; at 70 days about two weeks lie past the window. It does not check (b), whose
day-100 point the nightly's 300-day gate takes.

Marker `scale_probe`: deselected by the member's `addopts`, run by the `memory-scale-probe` Python area, which
`scripts/ci_impact.py` selects for a change to memory, forgetting, compress, the scale harness or the café.
"""

from __future__ import annotations

from pathlib import Path

import pytest
from binary import REPOSITORY
from scale_checks import check
from scale_harness import ScaleSpec, run_scale

pytestmark = [pytest.mark.scale_probe, pytest.mark.real_binary]

PROBE_DAYS = 70


def test_the_cafe_for_seventy_days_holds_the_steady_state_relations(tmp_path: Path) -> None:
    spec = ScaleSpec(
        world=REPOSITORY / "worlds" / "social-cafe",
        days=PROBE_DAYS,
        seed=7,
        frame=4096,
        homes="one",
        workers=1,
        sample=0,
        continuity=False,
        steady=True,
        window_checks=True,
    )
    run = run_scale(spec, tmp_path)
    seats = [seat for home in run.homes for seat in home.seats]
    assert len(seats) == 12
    # Every check first, so a failure names its S-n (a stopped daily pass is S-7c, not a missing count).
    assert check(run) == []
    # The relations covered something on every seat: never a vacuous pass.
    assert all(seat.rw0_covered and seat.rw1_covered for seat in seats), [
        (seat.seat, seat.rw0_covered, seat.rw1_covered) for seat in seats
    ]
