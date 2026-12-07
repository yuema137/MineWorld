"""The scale gates' checks and measurements (pr-s28g §5.5; step-28 AS28-12', §15.1): every S-n over a `ScaleRun`
in one place, each violation as text, and the night's timings file. Split from `scale_harness.py`, which runs the
world and absorbs it; nothing here runs anything."""

from __future__ import annotations

import json
import math
import os
import sys
from pathlib import Path
from typing import cast

from binary import REPOSITORY
from scale_harness import (
    CACHE_RECORDS,
    EXPLAINED_IDS,
    FILE_SLACK,
    K_FILE,
    PLATEAU,
    RECORD_BYTES,
    RSS_SLACK,
    SHARED_STATE,
    ScaleRun,
    ScaleSpec,
    SeatResult,
)

# ── The checks (§5.5) ───────────────────────────────────────────────────────────────────────────


def check(run: ScaleRun) -> list[str]:
    """Every S-n violation of the run, as text; empty when every check holds."""
    bounds = run.bounds
    out: list[str] = []
    for home in run.homes:
        for seat in home.seats:
            if seat.largest_size > bounds.bound:
                out.append(f"S-1 {seat.seat}: view {seat.largest_size} B > bound {bounds.bound} B")
            if seat.largest_after_pass > bounds.target:
                out.append(
                    f"S-1 {seat.seat}: after a pass {seat.largest_after_pass} B > target {bounds.target} B"
                )
            if seat.seat in run.rebuilt and seat.dump_sha256 != run.rebuilt[seat.seat]:
                out.append(
                    f"S-5 {seat.seat}: rebuilt alone {run.rebuilt[seat.seat]} != in the run {seat.dump_sha256}"
                )
            if run.spec.continuity and seat.dump_sha256 is not None:
                if seat.l2_empty_days:
                    out.append(f"S-8 {seat.seat}: L2 empty on days {list(seat.l2_empty_days)}")
                if seat.most_met_in_l3 is False:
                    out.append(f"S-8 {seat.seat}: the most-met counterpart is not in L3")
                if seat.unexplained:
                    out.append(
                        f"S-9 {seat.seat}: {seat.unexplained} of {EXPLAINED_IDS} ids unexplained"
                    )
            out.extend(_seat_steady(run.spec, seat))
        seats = len(home.seats)
        if not home.physical <= home.logical <= seats * bounds.bound:
            out.append(
                f"S-2 {home.path}: physical {home.physical} B, logical {home.logical} B, {seats} seats"
            )
        limit = math.floor(home.physical * K_FILE) + FILE_SLACK
        if home.file_bytes > limit:
            out.append(
                f"S-3 {home.path}: file {home.file_bytes} B > {limit} B (physical * {K_FILE} + 8 MiB)"
            )
        rss = run.page_cache_kib * 1024 + CACHE_RECORDS * RECORD_BYTES + RSS_SLACK
        if home.peak_rss > rss:
            out.append(f"S-4 {home.path}: peak RSS {home.peak_rss} B > {rss} B")
        if home.anchor_rows_max > home.anchors_max:
            out.append(
                f"S-6 {home.path}: {home.anchor_rows_max} anchor rows > anchors_max {home.anchors_max}"
            )
        shareable = sum(seat.shareable for seat in home.seats)
        if run.spec.steady and home.shared_physical > SHARED_STATE * shareable:
            out.append(
                f"S-7a {home.path}: shared part {home.shared_physical} B > {SHARED_STATE} * {shareable} B"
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
                "file_bytes": home.file_bytes,
                "file_over_physical": home.file_bytes / home.physical if home.physical else None,
                "peak_rss": home.peak_rss,
                "anchor_rows_max": home.anchor_rows_max,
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
