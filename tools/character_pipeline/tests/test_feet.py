"""The foot-grounding judge (S36-P4 commit 3): a planted foot is held to the tolerance file's bounds, a
swinging foot and an unreached step are not, and the CLI's verdict follows the judge."""

from __future__ import annotations

import json
from pathlib import Path
from typing import cast

import pytest

from mwcast import cli, feet_record
from mwcast.feet import FeetError, judge
from mwcast.tolerances import Tolerances


def _frame(
    n: int, segment: str, left: tuple[float, bool], right: tuple[float, bool], **extra: float
) -> dict[str, object]:
    def foot(row: tuple[float, bool]) -> dict[str, object]:
        return {"height_mm": row[0], "planted": row[1], "influence": 1.0, **extra}

    return {
        "frame": n,
        "segment": segment,
        "lift_mm": 0.0,
        "feet": {"left": foot(left), "right": foot(right)},
    }


def _report(*frames: dict[str, object], body: str = "bob") -> dict[str, object]:
    frames = tuple(f for frame in frames for f in (frame, frame, frame))
    return {
        "format": 1,
        "seed": 1,
        "ik": True,
        "scene": "course",
        "bodies": [{"id": body, "frames": list(frames)}],
    }


def test_a_planted_foot_6_mm_under_fails_naming_body_foot_segment_and_frame() -> None:
    verdict = judge(_report(_frame(7, "kerb_up", (-6.0, True), (0.0, True))), Tolerances.load())
    assert not verdict.passed
    assert sorted({f.line() for f in verdict.failures}) == [
        "FAIL bob left foot, segment kerb_up, frame 7: -6.0 mm (sinks past 5.0 mm)"
    ]


def test_a_planted_foot_4_mm_under_and_a_swing_foot_40_mm_up_pass() -> None:
    verdict = judge(_report(_frame(1, "ramp", (-4.0, True), (40.0, False))), Tolerances.load())
    assert verdict.passed
    assert verdict.extents[("bob", "left", "ramp")].sink_mm == -4.0
    assert verdict.extents[("bob", "right", "ramp")].planted == 0


def test_a_planted_float_past_the_bound_fails_and_an_unreached_one_is_listed() -> None:
    floating = judge(_report(_frame(2, "stairs", (0.0, True), (11.0, True))), Tolerances.load())
    assert {f.why for f in floating.failures} == {"floats past 10.0 mm"}
    unreached = judge(
        _report(_frame(3, "stairs", (0.0, True), (-140.0, True), unreached=True)), Tolerances.load()
    )
    assert unreached.passed
    assert sorted(set(unreached.unreached)) == [
        "bob frame 3 left, segment stairs: unreached (+0.0 mm)",
        "bob frame 3 right, segment stairs: unreached (-140.0 mm)",
    ]


def test_hips_that_go_faster_than_a_jumper_s_jolt_while_a_body_walks() -> None:
    """#1164: a body on a 164 mm stair was drawn 164 mm higher from one frame to the next, 4.9 m/s."""

    def report(segment: str, body_mps: float) -> dict[str, object]:
        frames = [_frame(n, segment, (0.0, False), (0.0, False), body_mps=body_mps) for n in range(4)]
        for frame, speed in zip(frames, (None, 1.2, 4.9, -4.9), strict=True):
            if speed is not None:
                frame["hips_mps"] = speed
        return {"format": 1, "bodies": [{"id": "ivan", "frames": frames}]}

    walking = judge(report("stairs", 1.0), Tolerances.load())
    assert not walking.passed
    assert [jolt.line() for jolt in walking.jolts] == [
        "FAIL ivan jolts, segment stairs, frame 2: hips at +4.9 m/s",
        "FAIL ivan jolts, segment stairs, frame 3: hips at -4.9 m/s",
    ]
    assert feet_record.measured(walking)["ivan"]["jolting"] == 2
    for other in (report("jog_flat", 3.0), report("stairs", 0.0)):
        assert judge(other, Tolerances.load()).jolts == []


def test_a_foot_is_named_by_its_own_stretch_and_its_run_goes_on_across_two() -> None:
    frames = [_frame(n, "flat", (12.0, True), (0.0, True)) for n in range(3)]
    for n, over in enumerate(["flat", "kerb_up", "kerb_up"]):
        cast(dict[str, dict[str, object]], frames[n]["feet"])["left"]["segment"] = over
    report = {"format": 1, "bodies": [{"id": "bob", "frames": frames}]}
    failures = judge(report, Tolerances.load()).failures
    assert [(f.frame, f.segment) for f in failures] == [(0, "flat"), (1, "kerb_up"), (2, "kerb_up")]


def test_a_walking_body_with_neither_foot_down_hops_and_a_jogging_or_standing_one_does_not() -> None:
    """#1020: greta-novak's foot was drawn 8 cm off the road and read as 27 mm over the kerb behind it."""
    heights = [(0.0, 90.0), (27.0, 110.0), (41.0, 90.0), (75.0, 80.0)]
    heights += [(0.0, 75.0), (-160.0, 194.0), (11.0, 11.0)]

    def report(segment: str, speed: float) -> dict[str, object]:
        frames = [
            _frame(n, segment, (left, False), (right, False), body_mps=speed)
            for n, (left, right) in enumerate(heights)
        ]
        return {"format": 1, "bodies": [{"id": "greta", "frames": frames}]}

    walking = judge(report("kerb_down", 1.0), Tolerances.load())
    assert not walking.passed
    assert [hop.line() for hop in walking.hops] == [
        "FAIL greta hops, segment kerb_down, frames 1 to 3: left +75.0 mm, right +80.0 mm",
        "FAIL greta hops, segment kerb_down, frames 6 to 6: left +11.0 mm, right +11.0 mm",
    ]
    assert "  4 of 7 walked frames in 2 hops, the longest 3 frames; no foot within both bounds in 5" in (
        walking.split()
    )
    for other in (report("jog_flat", 3.0), report("straddle_kerb_up", 0.0)):
        assert judge(other, Tolerances.load()).passed


def test_what_the_measurement_at_a_steps_edge_changes_is_counted() -> None:
    """#1002: a verdict that only the measuring point at the edge changes is printed."""
    cleared = judge(_report(_frame(1, "stairs", (4.0, True), (0.0, True), points_mm=54.0)), Tolerances.load())
    assert cleared.passed
    assert len(cleared.edge_cleared) == 6
    assert "bob frame 1 left, segment stairs: +54.0 mm, at the edge +4.0 mm" in cleared.split()
    added = judge(_report(_frame(1, "stairs", (-6.0, True), (-6.0, True), points_mm=0.0)), Tolerances.load())
    assert (len(added.failures), added.edge_added) == (6, 6)
    assert "failing foot-frames by stretch: stairs 6" in added.split()


def test_an_edge_reading_that_raises_a_foot_is_refused() -> None:
    """The edge may only lower a reading: raised, it would clear a foot that is in the ground."""
    sunken = _frame(1, "stairs", (4.0, True), (0.0, True), points_mm=-30.0)
    with pytest.raises(FeetError, match="may only lower"):
        judge(_report(sunken), Tolerances.load())


def test_the_bounds_come_from_the_tolerance_file(tmp_path: Path) -> None:
    pack = tmp_path / "pack.json"
    pack.write_text(
        json.dumps(
            {
                "format": 1,
                "regions": {
                    "floor.sink.foot": {
                        "bound_mm": 3,
                        "rationale": "a pack that tightens",
                        "source": "test",
                        "status": "inconclusive",
                    }
                },
            }
        ),
        encoding="utf-8",
    )
    report = _report(_frame(1, "flat", (-4.0, True), (0.0, True)))
    assert judge(report, Tolerances.load()).passed
    assert not judge(report, Tolerances.load().tightened_by(pack)).passed


def test_a_malformed_report_is_refused_by_field() -> None:
    empty: dict[str, object] = {}
    with pytest.raises(FeetError, match="height_mm"):
        judge(
            {
                "format": 1,
                "bodies": [{"id": "a", "frames": [{"frame": 0, "feet": {"left": empty, "right": empty}}]}],
            },
            Tolerances.load(),
        )
    with pytest.raises(FeetError, match="format"):
        judge({"format": 2, "bodies": []}, Tolerances.load())


def test_the_cli_judges_a_file_and_fails_on_a_sunk_planted_foot(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    good = tmp_path / "good.json"
    good.write_text(json.dumps(_report(_frame(0, "flat", (0.5, True), (30.0, False)))), encoding="utf-8")
    bad = tmp_path / "bad.json"
    bad.write_text(json.dumps(_report(_frame(4, "kerb_down", (0.0, True), (-140.0, True)))), encoding="utf-8")
    assert cli.main(["feet", str(good)]) == 0
    assert cli.main(["feet", str(bad)]) == 1
    out = capsys.readouterr().out
    assert "FAIL bob right foot, segment kerb_down, frame 4: -140.0 mm" in out
    assert "feet: PASS" in out and "feet: FAIL" in out


def test_known_faults_are_held_exactly_and_the_record_is_never_raised(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(feet_record, "PATH", tmp_path / "feet_record.json")

    def feet(name: str, faults: int, *more: str) -> int:
        sunk = [_frame(n, "stairs", (-40.0, True), (0.0, True)) for n in range(faults)]
        report = tmp_path / "feet.json"
        document = _report(*sunk, _frame(99, "flat", (0.0, True), (0.0, True)), body=name)
        report.write_text(json.dumps(document), encoding="utf-8")
        return cli.main(["feet", str(report), *more])

    assert feet("bob", 2) == 1  # nothing is written down yet
    assert feet("bob", 2, "--write-record") == 0
    assert feet("bob", 2) == 0
    assert "PASS, with the known faults" in capsys.readouterr().out
    assert feet("bob", 3) == 1
    assert "FAIL worse than recorded: bob: 9 failing frames, 6 are recorded" in capsys.readouterr().out
    note = tmp_path / "notes.txt"
    assert feet("bob", 2, "--record-only", "--note", str(note)) == 0
    assert not note.exists()
    assert feet("bob", 3, "--record-only", "--note", str(note)) == 0
    assert note.read_text(encoding="utf-8") == (
        "3D feet, course, seed 1, not a gate: bob: 9 failing frames, 6 are recorded\n"
    )
    capsys.readouterr()
    assert feet("bob", 3, "--write-record") == 1
    assert "not raised" in capsys.readouterr().err
    assert feet("bob", 1) == 1
    assert "write it down (--write-record): bob: 3 failing frames, 6 are recorded" in capsys.readouterr().out
    assert feet("bob", 1, "--write-record") == 0
    assert feet("bob", 2) == 1  # the repair is not lost again
    assert feet("eve", 1) == 1  # a new body has no known fault


def test_a_recorded_person_missing_from_a_whole_run_is_reported() -> None:
    recorded = {"bob": {"failing": 0, "hopping": 0}, "eve": {"failing": 1, "hopping": 0}}
    drawn = {"eve": {"failing": 1, "hopping": 0}}
    assert feet_record.compare(drawn, recorded) == ([], [])
    assert feet_record.compare(drawn, recorded, whole=True) == (["bob: recorded, but not in this run"], [])


CLIENT = Path(__file__).resolve().parents[3] / "clients/3d-spike"


def test_foot_grounding_sends_nothing_and_writes_no_authoritative_state() -> None:
    """AC-5 (I-S36-6): the grounding names no link, no intent and no observation writer."""
    source = (CLIENT / "scripts/foot_grounding.gd").read_text(encoding="utf-8")
    code = "\n".join(line.split("##")[0].split("#")[0] for line in source.splitlines())
    for word in ("SliceLink", "Intent", "intent", "Observation", "observation", "rpc", "send", "WebSocket"):
        assert word not in code, word


def test_every_tunable_has_a_value_a_reason_and_a_status() -> None:
    """I-P4-2: the tunables are data with their reasons; the file and the script's key list agree."""
    document = json.loads((CLIENT / "assets/characters/foot_grounding.json").read_text(encoding="utf-8"))
    assert document["format"] == 1
    source = (CLIENT / "scripts/foot_grounding.gd").read_text(encoding="utf-8")
    for key, row in document["tunables"].items():
        assert f'"{key}"' in source, key
        assert isinstance(row["value"], int | float) and row["reason"].strip(), key
        assert row["status"] in {"cited", "inherited", "inconclusive"}, key


def test_a_planted_frame_outside_a_run_of_three_is_not_judged() -> None:
    """S36-P2's planted rule: a foot passing the drift rule for one frame in mid-swing is not planted."""
    sunk = _frame(0, "flat", (-40.0, True), (0.0, True))
    swing = _frame(1, "flat", (-40.0, False), (0.0, True))
    report = {"format": 1, "bodies": [{"id": "bob", "frames": [swing, sunk, swing, swing]}]}
    assert judge(report, Tolerances.load()).passed
