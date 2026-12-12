"""The arm bake's rounds (`mwcast/arm_tables.py`): a later round's table adds onto the earlier one frame by
frame, and the rounds stop when a round adds nothing."""

from __future__ import annotations

from mwcast import arm_tables


def _table(theta: list[float], shift: list[float], unreached: list[str] | None = None) -> dict[str, object]:
    return {
        "body": "b",
        "frames": len(theta),
        "arms": {"Left": {"theta_deg": theta, "shift_m": shift}},
        "unreached": unreached or [],
    }


def test_a_later_round_adds_onto_the_earlier_one_frame_by_frame() -> None:
    first = _table([12.0, 12.5, 13.0], [0.0, 0.0, 0.001])
    later = _table([0.0, 1.2, 0.3], [0.0, 0.002, 0.0])

    combined = arm_tables._combined(first, later)  # pyright: ignore[reportPrivateUsage]

    arms = combined["arms"]
    assert arms == {"Left": {"theta_deg": [12.0, 13.7, 13.3], "shift_m": [0.0, 0.002, 0.001]}}


def test_a_round_that_adds_nothing_ends_the_rounds_and_an_unreached_frame_does_not() -> None:
    assert not arm_tables._adds(_table([0.0, 0.0], [0.0, 0.0]))  # pyright: ignore[reportPrivateUsage]
    # a frame found short by less than the search's resolution (0.1 deg, 1 mm) is settled
    assert not arm_tables._adds(_table([0.0625, 0.0], [0.0, 0.0005]))  # pyright: ignore[reportPrivateUsage]
    assert arm_tables._adds(_table([0.0, 0.4], [0.0, 0.0]))  # pyright: ignore[reportPrivateUsage]
    assert arm_tables._adds(_table([0.0, 0.0], [0.0, 0.0], ["Left clip frame 3"]))  # pyright: ignore[reportPrivateUsage]
