"""The scale gates' checks and measurements (pr-s28g §5.5; step-28 AS28-12', §15.1): every S-n over a `ScaleRun`
in one place, each violation as text, and the night's timings file. Split from `scale_harness.py`, which runs the
world and absorbs it; nothing here runs anything."""

from __future__ import annotations

import json
import math
import os
import sys
from collections.abc import Iterable
from pathlib import Path
from typing import cast

from binary import REPOSITORY
from scale_harness import (
    EXPLAINED,
    EXPLAINED_IDS,
    FILE_SLACK,
    K_FILE,
    MIB,
    PLATEAU,
    SHARED_STATE,
    HomeResult,
    ScaleRun,
    ScaleSpec,
    SeatResult,
)

RSS_PEAKS: dict[str, tuple[int, str]] = {
    "linux": (240_586_752, "nightly 47948251700, memory-scale-12-linux"),
    "darwin": (269_287_424, "nightly 47948251700, memory-scale-12-mac"),
    "win32": (200_835_072, "nightly 48170943626, memory-scale-12-windows"),
}
"""S-4's measured peaks (AS28-17 as amended by the operator, 2026-12-09, #739): per OS, the largest `peak_rss` of a
worker in a completed 12-person gate on the current harness (after #736), with the run that measured it. Also
measured: Linux 240 111 616 (47927508779) and 240 218 112 (48170943626); macOS 259 850 240 (47927508779) and
261 210 112 (48170943626); Windows 181 018 624 (47948251700). Before #736: macOS 275 480 576 (46837570854) and
283 541 504 (#642's dispatch 46412434902), Windows 180 764 672 (46837570854); all under the bounds below."""
RSS_MARGIN_PERMILLE = 1250
"""The margin over the measured peak: x 1.25, as `K_FILE`'s (QS28g-3)."""


def rss_bound(platform: str) -> int:
    """S-4's bound on `platform` (`sys.platform`): its measured peak x 1.25, rounded up to a whole MiB. A platform
    with no measured peak has no bound yet: a `KeyError`, never a guess."""
    peak, _ = RSS_PEAKS[platform]
    return -(-peak * RSS_MARGIN_PERMILLE // (1000 * MIB)) * MIB


# ── The checks (§5.5) ───────────────────────────────────────────────────────────────────────────


def check(run: ScaleRun) -> list[str]:
    """Every S-n violation of the run, as text; empty when every check holds."""
    bounds = run.bounds
    out = unseen(run)
    for home in run.homes:
        for seat in home.seats:
            if seat.largest_size > bounds.bound:
                out.append(f"S-1 {seat.seat}: view {seat.largest_size} B > bound {bounds.bound} B")
            if seat.largest_after_pass > bounds.target:
                out.append(
                    f"S-1 {seat.seat}: after a pass {seat.largest_after_pass} B > target {bounds.target} B"
                )
            if seat.dump_sha256 is not None and seat.seat not in run.rebuilt:
                out.append(f"S-5 {seat.seat}: INCONCLUSIVE, sampled and not rebuilt")
            if seat.seat in run.rebuilt and seat.dump_sha256 != run.rebuilt[seat.seat]:
                out.append(
                    f"S-5 {seat.seat}: rebuilt alone {run.rebuilt[seat.seat]} != in the run {seat.dump_sha256}"
                )
            if run.spec.continuity and seat.dump_sha256 is not None:
                if not seat.l2_days_asked:
                    out.append(f"S-8 {seat.seat}: INCONCLUSIVE, no day's L2 was looked at")
                if seat.l2_empty_days:
                    out.append(f"S-8 {seat.seat}: L2 empty on days {list(seat.l2_empty_days)}")
                if seat.most_met_in_l3 is False:
                    out.append(f"S-8 {seat.seat}: the most-met counterpart is not in L3")
                out.extend(seat_explained(seat))
            out.extend(seat_losses(seat))
            out.extend(_seat_steady(run.spec, seat))
        seats = home.in_file
        # The upper half follows from S-1, which holds every seat to the bound. It stays as a check of the sum.
        if not home.physical <= home.logical <= seats * bounds.bound:
            out.append(
                f"S-2 {home.path}: physical {home.physical} B, logical {home.logical} B, {seats} seats"
            )
        limit = math.floor(home.physical * K_FILE) + FILE_SLACK
        if home.file_bytes > limit:
            out.append(
                f"S-3 {home.path}: file {home.file_bytes} B > {limit} B (physical * {K_FILE} + 8 MiB)"
            )
        rss = rss_bound(sys.platform)
        if home.peak_rss > rss:
            out.append(
                f"S-4 {home.path}: peak RSS {home.peak_rss} B > {rss} B ({sys.platform}'s measured peak x 1.25)"
            )
        if home.anchor_rows_max > home.anchors_max:
            out.append(
                f"S-6 {home.path}: {home.anchor_rows_max} anchor rows > anchors_max {home.anchors_max}"
            )
        if run.spec.anchors_max is not None and not limit_reached(home):
            out.append(
                f"S-6 {home.path}: INCONCLUSIVE, nobody met more than {home.places_met_max} places, "
                f"anchors_max {home.anchors_max}"
            )
        if home.changed:
            out.append(
                f"S-10 {home.path}: changed after their own absorb by somebody absorbed later: "
                f"{', '.join(home.changed[:5])} ({len(home.changed)} of {seats} seats)"
            )
        shareable = sum(seat.shareable for seat in home.seats)
        if run.spec.steady and home.shared_physical > SHARED_STATE * shareable:
            out.append(
                f"S-7a {home.path}: shared part {home.shared_physical} B > {SHARED_STATE} * {shareable} B"
            )
    out.extend(unjudged_rules([seat for home in run.homes for seat in home.seats]))
    return out


def unseen(run: ScaleRun) -> list[str]:
    """S-0: what the other checks would pass over in silence, because there was nothing to look at (#923). Nobody or
    too few people, a person without a fact, an empty sample, a reading of 0: each is INCONCLUSIVE, never a pass."""
    seats = [seat for home in run.homes for seat in home.seats]
    sampled = [seat for seat in seats if seat.dump_sha256 is not None]
    out: list[str] = []

    def nothing(check: str, subject: str, why: str) -> None:
        out.append(f"{check} {subject}: INCONCLUSIVE, {why}")

    if not run.people or len(seats) != run.people:
        nothing("S-0", "run", f"{len(seats)} of {run.people} people absorbed")
    wanted = min(run.spec.sample, run.people) if run.sample is None else run.sample
    if len(sampled) != wanted:
        nothing("S-5", "run", f"{len(sampled)} of {wanted} seats sampled")
    if run.spec.continuity and not sampled:
        nothing("S-8", "run", "nobody was followed, so S-8, S-9 and S-9b looked at nobody")
    for home in run.homes:
        if len(home.digests) != home.in_file or home.in_file < len(home.seats):
            nothing("S-10", home.path, f"{len(home.digests)} of {home.in_file} seats compared")
        readings = [("S-2", home.physical), ("S-3", home.file_bytes), ("S-4", home.peak_rss)]
        if run.spec.steady:
            readings.append(("S-7a", home.shared_physical))
        for name, reading in readings:
            if not reading:
                nothing(name, home.path, "read as 0 B")
    for seat in seats:
        if not seat.facts:
            nothing("S-0", seat.seat, "perceived nothing")
        if not seat.largest_size:
            nothing("S-1", seat.seat, "its view read as 0 B")
        if not seat.passes:
            nothing("S-1", seat.seat, "no pass to measure after")
        watched = run.spec.continuity and seat.dump_sha256 is not None
        if watched and seat.most_met_in_l3 is None:
            nothing("S-8", seat.seat, "the most-met counterpart was not asked for")
        if (watched or run.spec.window_checks) and seat.losses is None:
            nothing("S-9b", seat.seat, "followed without its rules")
    return out


def limit_reached(home: HomeResult) -> bool:
    """Whether somebody met more places than they may know, so that S-6 could have failed."""
    return home.places_met_max > home.anchors_max


def seat_explained(seat: SeatResult) -> list[str]:
    """S-9: memory accounts for every drawn id, as held, merged or forgotten (what it cannot see: `EXPLAINED`)."""
    found = seat.explained_as or {}
    if sum(found.values()) != EXPLAINED_IDS:
        return [
            f"S-9 {seat.seat}: INCONCLUSIVE, {sum(found.values())} of {EXPLAINED_IDS} ids asked"
        ]
    defects = {kind: count for kind, count in sorted(found.items()) if kind not in EXPLAINED}
    if defects:
        return [
            f"S-9 {seat.seat}: {sum(defects.values())} of {EXPLAINED_IDS} ids unexplained: {defects}"
        ]
    return []


def unjudged_rules(seats: Iterable[SeatResult]) -> list[str]:
    """S-9b: a rule that a forced pass kept from being judged for every followed seat."""
    found = [seat.losses.rules() for seat in seats if seat.losses is not None]
    return [
        f"S-9b {name}: INCONCLUSIVE, judged for nobody (forced passes)"
        for name in (found[0] if found else {})
        if all(rules[name] is None for rules in found)
    ]


def seat_losses(seat: SeatResult) -> list[str]:
    """S-9b: what the seat perceived and memory lost (`scale_losses`). A seat that was not followed has none."""
    out: list[str] = []
    for name, rule in (seat.losses.rules() if seat.losses is not None else {}).items():
        if rule is None:
            continue  # a forced pass; `check` asks that somebody was judged
        if not rule.looked_at:
            out.append(f"S-9b {seat.seat}: {name} INCONCLUSIVE, looked at nothing")
        elif rule.broken:
            out.append(
                f"S-9b {seat.seat}: {name}, {len(rule.broken)} of {rule.looked_at} lost: "
                f"{', '.join(rule.broken[:5])}"
            )
    return out


def _seat_steady(spec: ScaleSpec, seat: SeatResult) -> list[str]:
    """AS28-12' (b), (c) and the probe's windows for one seat (S-7b, S-7c, S-7w)."""
    out: list[str] = []
    if spec.plateau_day is not None:
        if seat.private_at_plateau is None:
            out.append(f"S-7b {seat.seat}: INCONCLUSIVE, no measurement at day {spec.plateau_day}")
        elif seat.private_end > PLATEAU * seat.private_at_plateau:
            out.append(
                f"S-7b {seat.seat}: private {seat.private_end} B > {PLATEAU} * {seat.private_at_plateau} B "
                f"at day {spec.plateau_day}"
            )
    passes_hold = True
    if spec.steady:
        wanted = list(seat.fact_days[1:])
        passes_hold = bool(wanted) and list(seat.day_passes) == wanted
        if not wanted:
            out.append(f"S-7c {seat.seat}: INCONCLUSIVE, no fact day after the first")
        elif list(seat.day_passes) != wanted:
            missing = sorted(set(wanted) - set(seat.day_passes))
            extra = sorted(set(seat.day_passes) - set(wanted))
            twice = len(seat.day_passes) - len(set(seat.day_passes))
            out.append(
                f"S-7c {seat.seat}: daily passes {len(seat.day_passes)} for {len(wanted)} fact days "
                f"(missing {missing[:5]}, extra {extra[:5]}, repeated {twice})"
            )
    if spec.window_checks:
        out.extend(_seat_windows(seat, rw0=passes_hold))
    return out


def _seat_windows(seat: SeatResult, *, rw0: bool) -> list[str]:
    """R-W0 and R-W1 (S-7w): each must have covered something, and nothing may break it. R-W0 is judged only when
    S-7c held (step-28 section 15.1.6): "older than the last daily pass" means nothing without the daily passes, so with
    S-7c failed its message stands for both."""
    out: list[str] = []
    relations = [("R-W1", seat.rw1_covered, seat.rw1_broken)]
    if rw0:
        relations.insert(0, ("R-W0", seat.rw0_covered, seat.rw0_broken))
    for name, covered, broken in relations:
        if not covered:
            out.append(f"S-7w {seat.seat}: {name} INCONCLUSIVE, covered {covered}")
        elif broken:
            out.append(f"S-7w {seat.seat}: {name} broken by {broken} of {covered}")
    return out


def timings(run: ScaleRun) -> dict[str, object]:
    """The night's measurements (advisory, never asserted): walls, rates, bytes, ratios, peaks."""
    facts = sum(seat.facts for home in run.homes for seat in home.seats)
    absorb_s = run.wall.get("absorb", 0.0)
    return {
        "world": run.spec.world.name,
        "days": run.spec.days,
        "homes_mode": run.spec.homes,
        "workers": run.spec.workers,
        "platform": sys.platform,
        "cpus": os.cpu_count(),
        "wall_s": run.wall,
        "facts": facts,
        "facts_per_s_absorb": facts / absorb_s if absorb_s else None,
        "k_file": K_FILE,
        "homes": [
            {
                "path": Path(home.path).name,
                "seats": len(home.seats),
                "physical": home.physical,
                "logical": home.logical,
                "physical_over_logical": home.physical / home.logical if home.logical else None,
                "shared_physical": home.shared_physical,
                "shareable_logical": sum(seat.shareable for seat in home.seats),
                "shared_over_shareable": _ratio(
                    home.shared_physical, sum(seat.shareable for seat in home.seats)
                ),
                "rho": _ratio(home.distinct_held, home.held_copies),
                "plateau": {
                    seat.seat: [seat.private_at_plateau, seat.private_end]
                    for seat in home.seats
                    if seat.private_at_plateau is not None
                },
                "windows": {
                    seat.seat: [
                        seat.rw0_covered,
                        seat.rw0_broken,
                        seat.rw1_covered,
                        seat.rw1_broken,
                    ]
                    for seat in home.seats
                    if seat.rw0_covered is not None
                },
                "explained": {
                    seat.seat: dict(seat.explained_as)
                    for seat in home.seats
                    if seat.explained_as is not None
                },
                "losses": {
                    seat.seat: {
                        name: "not judged, forced pass"
                        if rule is None
                        else [rule.looked_at, len(rule.broken)]
                        for name, rule in seat.losses.rules().items()
                    }
                    for seat in home.seats
                    if seat.losses is not None
                },
                "file_bytes": home.file_bytes,
                "file_over_physical": home.file_bytes / home.physical if home.physical else None,
                "peak_rss": home.peak_rss,
                "peak_rss_after": dict(home.peaks),
                "seats_in_file": home.in_file,
                "anchor_rows_max": home.anchor_rows_max,
                "anchors_max": home.anchors_max,
                "places_met_max": home.places_met_max,
                "anchor_limit": "reached" if limit_reached(home) else "not reached",
                "wall_s": home.wall,
            }
            for home in run.homes
        ],
    }


def _ratio(part: int, whole: int) -> float | None:
    return part / whole if whole else None


def write_timings(run: ScaleRun, name: str) -> Path:
    out = REPOSITORY / "artifacts" / "nightly" / f"timings-{name}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    existing: dict[str, object] = {}
    if out.is_file():
        existing = cast(dict[str, object], json.loads(out.read_text(encoding="utf-8")))
    existing[run.spec.world.name] = timings(run)
    out.write_text(json.dumps(existing, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return out
