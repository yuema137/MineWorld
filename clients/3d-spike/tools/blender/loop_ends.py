# SPDX-License-Identifier: GPL-2.0-or-later
"""A looped clip that ends in the pose it starts in (#1058): plain numbers, so that it runs with and without Blender.

A recording of a person has no two equal frames. Looped at its two closest ones, every joint still turns by the
difference between them in the one frame in which the loop starts over. `spread` takes that step out of a joint's track by
giving each frame a share of it that grows evenly from nothing at the first frame to all of it at the last.

A clip asks for it in its spec (`clips/<name>.json`), on a `frames` action with `loop: true`:

    "spread_step_deg": 6.0    degrees; the largest turn of one joint that may be spread. A loop whose ends are further
                               apart is refused: that is another movement, not a small difference.

Every frame but the first then differs from the recording by at most that much, so the notice of the take says so.
"""

from __future__ import annotations

import math

Quat = tuple[float, float, float, float]  # w, x, y, z; unit length
Move = tuple[float, float, float]


class LoopError(ValueError):
    """The spec asks for something that cannot be done to this action."""


def limit_of(action: dict) -> float | None:
    """The `spread_step_deg` of an action of a spec, or None where it asks for none."""
    if "spread_step_deg" not in action:
        return None
    name = action.get("name")
    if not action.get("loop") or action.get("there_and_back"):
        raise LoopError(f"{name}: spread_step_deg is for a loop that starts over (loop, without there_and_back)")
    limit = action["spread_step_deg"]
    if isinstance(limit, bool) or not isinstance(limit, (int, float)) or not 0.0 < limit < 180.0:
        raise LoopError(f"{name}: spread_step_deg is {limit!r}, not an angle in degrees")
    return float(limit)


def times(a: Quat, b: Quat) -> Quat:
    aw, ax, ay, az = a
    bw, bx, by, bz = b
    return (
        aw * bw - ax * bx - ay * by - az * bz,
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
    )


def step(first: Quat, last: Quat) -> tuple[float, Move]:
    """What turns `last` into `first`: the angle in radians, the shorter way, and the axis."""
    w, x, y, z = times(first, (last[0], -last[1], -last[2], -last[3]))
    if w < 0.0:
        w, x, y, z = -w, -x, -y, -z
    sine = math.sqrt(x * x + y * y + z * z)
    if sine < 1e-12:
        return 0.0, (1.0, 0.0, 0.0)
    return 2.0 * math.atan2(sine, w), (x / sine, y / sine, z / sine)


def spread(turns: list[Quat], places: list[Move], limit_deg: float) -> tuple[list[Quat], list[Move], float]:
    """One joint's track, its last frame equal to its first; and the step that was spread, degrees."""
    if len(turns) != len(places) or len(turns) < 2:
        raise LoopError("a loop has at least two frames, each with a turn and a place")
    angle, axis = step(turns[0], turns[-1])
    if math.degrees(angle) > limit_deg:
        raise LoopError(f"its ends are {math.degrees(angle):.2f} deg apart, more than the {limit_deg:g} deg to be spread")
    move = [a - b for a, b in zip(places[0], places[-1])]
    out_turns: list[Quat] = []
    out_places: list[Move] = []
    for i, (turn, place) in enumerate(zip(turns, places)):
        share = i / (len(turns) - 1)
        half = angle * share / 2.0
        s = math.sin(half)
        out_turns.append(times((math.cos(half), axis[0] * s, axis[1] * s, axis[2] * s), turn))
        out_places.append((place[0] + move[0] * share, place[1] + move[1] * share, place[2] + move[2] * share))
    return out_turns, out_places, math.degrees(angle)
