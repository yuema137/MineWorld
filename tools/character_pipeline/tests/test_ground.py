"""The ground probe's driver (PIPELINE.md §15.1): which bodies it measures and where it records them.

Godot runs only in the probe itself; these tests feed the driver a probe report."""

from __future__ import annotations

import json
from pathlib import Path

import pytest
from conftest import REPO_ROOT

from mwcast import arm_record, ground
from mwcast.tolerances import Tolerances


def _row(body: str, walk_min: float) -> dict[str, object]:
    return {
        "id": body,
        "rest_mm": 0.0,
        "stand": {"min_mm": 0.0, "max_mm": 0.0},
        "walk": {"min_mm": walk_min, "frame_low_max_mm": 0.0},
        "jog": {"min_mm": -0.5, "foot_contact_mm": [-0.5, -0.2]},
        "worst_sink_mm": walk_min,
        "worst_float_mm": 0.0,
        "pass": walk_min >= -5.0,
        "gates": {"G-4w": "PASS" if walk_min >= -5.0 else "FAIL", "G-9w": "PASS"},
        "motion_scale": 0.82,
    }


def _repo(tmp: Path) -> Path:
    index = tmp / "clients/3d-spike/assets/characters/cast/index.json"
    index.parent.mkdir(parents=True)
    index.write_text(json.dumps({"format": 1, "characters": {"vera-lindgren": {"body": "reference"}}}))
    manifest = tmp / ground.PACK_CAST / "elin-berg/character.yaml"
    manifest.parent.mkdir(parents=True)
    manifest.write_text(json.dumps({"format": 1, "id": "elin-berg", "scene": "res://x.gltf"}))
    (tmp / ground.PACK_CAST / "greta-novak").mkdir()  # a brief-only directory: no body yet
    return tmp


def test_every_committed_body_is_measured_the_protagonist_first() -> None:
    found = ground.bodies(REPO_ROOT)

    assert found[0] == ground.Body("vera-lindgren", None, "Left")
    assert len(found) == 1 + len(list((REPO_ROOT / ground.PACK_CAST).glob("*/character.yaml")))


def test_write_records_the_block_in_the_manifest_and_the_reference_in_the_index(tmp_path: Path) -> None:
    repo = _repo(tmp_path)
    chosen = ground.bodies(repo)
    report = {"godot": "4.7.2", "bodies": [_row("vera-lindgren", -0.8), _row("elin-berg", -12.0)]}

    ground.write(repo, report, chosen)

    elin = json.loads((repo / ground.PACK_CAST / "elin-berg/character.yaml").read_text())
    assert elin["scene"] == "res://x.gltf"
    assert elin["ground"]["walk"]["min_mm"] == -12.0 and elin["ground"]["pass"] is False
    assert "motion_scale" not in elin["ground"]
    index = json.loads((repo / "clients/3d-spike/assets/characters/cast/index.json").read_text())
    assert index["characters"]["vera-lindgren"]["ground"]["pass"] is True
    assert "FAIL" in ground.table(report).splitlines()[2]


def test_measure_judges_a_body_from_its_dump_and_keeps_godots_numbers_as_diagnosis(tmp_path: Path) -> None:
    from mwcf_fixture import build

    from mwcast.tolerances import Tolerances

    row = _row("elin-berg", 0.0)
    row["jog"] = {"min_mm": 0.0, "foot_contact_mm": [0.0, 0.0]}
    row["walk"] = {"min_mm": 0.0, "frame_low_max_mm": 0.0, "hips_m": [0.9, 0.95], "lift_mm": {"max_mm": 1.0}}
    ground.measure(row, build(tmp_path), Tolerances.load())

    assert row["gates"] == {"G-4w": "PASS", "G-9w": "PASS"} and row["pass"] is True
    assert row["walk"]["hips_m"] == [0.9, 0.95] and row["walk"]["frames"] == 30  # type: ignore[index]
    assert row["probe_agreement_mm"] == 0.0
    assert row["ground_contact_lift_mm"]["walk"] == {"max_mm": 1.0}  # type: ignore[index]
    block = ground.recorded(row, "4.7.2")
    assert block["tolerances_sha256"] == Tolerances.load().sha256 and "probe" not in block


def test_a_missing_dump_fails_both_gates(tmp_path: Path) -> None:
    from mwcast.tolerances import Tolerances

    row = _row("elin-berg", 0.0)
    ground.measure(row, tmp_path / "none.mwcf", Tolerances.load())

    assert row["gates"] == {"G-4w": "FAIL", "G-9w": "FAIL"} and row["pass"] is False
    assert "cannot look" in row["reasons"][0]  # type: ignore[index]


def test_a_planted_run_is_never_recorded(tmp_path: Path) -> None:
    repo = _repo(tmp_path)
    report = {"godot": "4.7.2", "plants": {"sole_offset_m": 0.006}, "bodies": [_row("elin-berg", 0.0)]}

    with pytest.raises(ground.GroundError, match="never recorded"):
        ground.write(repo, report, ground.bodies(repo))


def test_write_keys_replaces_only_the_named_reading(tmp_path: Path) -> None:
    repo = _repo(tmp_path)
    chosen = ground.bodies(repo)
    ground.write(
        repo, {"godot": "4.7.2", "bodies": [_row("vera-lindgren", -0.8), _row("elin-berg", -0.9)]}, chosen
    )
    later = _row("elin-berg", -3.0)
    later["neck"] = {"stand_ratio": [0.06, 0.061]}
    vera = _row("vera-lindgren", -2.0)
    vera["neck"] = {"stand_ratio": [0.062, 0.063]}

    ground.write(repo, {"godot": "4.7.2", "bodies": [vera, later]}, chosen, keys=["neck"])

    elin = json.loads((repo / ground.PACK_CAST / "elin-berg/character.yaml").read_text())
    assert elin["ground"]["neck"] == {"stand_ratio": [0.06, 0.061]}
    assert elin["ground"]["walk"]["min_mm"] == -0.9  # the earlier record, not the later run's -3.0
    index = json.loads((repo / "clients/3d-spike/assets/characters/cast/index.json").read_text())
    assert index["characters"]["vera-lindgren"]["ground"]["neck"]["stand_ratio"] == [0.062, 0.063]
    assert index["characters"]["vera-lindgren"]["ground"]["walk"]["min_mm"] == -0.8
    with pytest.raises(ground.GroundError, match="not a recorded ground key"):
        ground.write(repo, {"godot": "4.7.2", "bodies": [later]}, chosen, keys=["colour"])


def test_a_body_whose_neck_cannot_be_measured_records_why(tmp_path: Path) -> None:
    row = _row("elin-berg", 0.0)
    ground.measure_neck(tmp_path, row, tmp_path / "none.mwcf")

    assert "cannot_look" in row["neck"]  # type: ignore[operator]


# Issue #704: lines from the probe log of a scratch project that missed a file the client loads.
BROKEN_LOG = """Godot Engine v4.7.2.stable.official.ed1daf0bf - https://godotengine.org
SCRIPT ERROR: Parse Error: Identifier "SkinArrays" not declared in the current scope.
          at: GDScript::reload (res://scripts/ground_contact.gd:120)
ERROR: Failed to load script "res://pose_sheet.gd" with error "Compilation failed".
"""
CLEAN_LOG = "Godot Engine v4.7.2\nhuman.gd: MW_Meshy imported roughness 0.80\n"


def _probe_row(
    body: str,
    rest: float,
    low: float,
    high: float,
    change: float = 40.0,
    advanced: float = 13.133,
    stall: float = 0.0,
    readable: bool = True,
    arms: str = "applied",
) -> dict[str, object]:
    """A probe row; by default an animated body (its pose changing over the loop, the 13.166 s clip played
    through without a stall)."""
    return {
        "id": body,
        "rest_mm": rest,
        "stand": {"min_mm": low, "max_mm": high},
        "stand_clip": {"arm_clearance": arms},
        "stand_motion": {
            "position_readable": readable,
            "loop_change_deg": change,
            "clip_advanced_s": advanced,
            "clip_length_s": 13.166,
            "longest_stall_s": stall,
        },
    }


def _fake_probe(
    monkeypatch: pytest.MonkeyPatch,
    probe_log: str = CLEAN_LOG,
    import_log: str = "",
    rows: list[dict[str, object]] | None = None,
) -> list[list[str]]:
    """Godot replaced: the import writes `import_log`, the probe writes `probe_log` and a report of `rows`."""
    calls: list[list[str]] = []

    def run_logged(args: list[str], log_path: Path | None, _timeout: int) -> None:
        calls.append(list(args))
        probing = "--ground-only" in args
        if log_path is not None:
            log_path.write_text(probe_log if probing else import_log)
        if probing:
            out = Path(args[args.index("--out") + 1])
            (out / "ground.json").write_text(json.dumps({"godot": "4.7.2", "bodies": rows or []}))

    def find_godot(_environ: object) -> str:
        return "godot"

    def stage(*_args: object) -> None:
        return None

    def measure(*_args: object) -> None:
        return None

    monkeypatch.setattr(ground.pose_sheet, "run_logged", run_logged)
    monkeypatch.setattr(ground.pose_sheet, "find_godot", find_godot)
    monkeypatch.setattr(ground, "stage", stage)
    monkeypatch.setattr(ground, "measure", measure)
    monkeypatch.setattr(ground, "measure_neck", measure)
    return calls


def _run(tmp: Path, chosen: list[ground.Body]) -> dict[str, object]:
    from mwcast.tolerances import Tolerances

    return ground.run(tmp, tmp / "out", chosen, {}, tolerances=Tolerances.load())


ELIN = ground.Body("elin-berg", Path("elin-berg/character.yaml"))
VERA = ground.Body("vera-lindgren", None, "Left")


def test_a_probe_whose_scripts_did_not_build_is_refused_not_judged(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _fake_probe(monkeypatch, probe_log=BROKEN_LOG)

    with pytest.raises(ground.GroundError, match='did not build.*SkinArrays" not declared'):
        _run(tmp_path, [])
    assert ground.broken_build(BROKEN_LOG) == [
        'SCRIPT ERROR: Parse Error: Identifier "SkinArrays" not declared in the current scope.',
        'ERROR: Failed to load script "res://pose_sheet.gd" with error "Compilation failed".',
    ]


def test_an_import_error_is_refused(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    _fake_probe(monkeypatch, import_log="ERROR: Failed loading resource: res://assets/characters/x.glb.\n")

    with pytest.raises(ground.GroundError, match="did not import.*x.glb"):
        _run(tmp_path, [])


def test_a_body_the_probe_never_animated_is_refused_whatever_godot_printed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # #704's shape with a clean log: every reading at the exports' sole depth, the pose unchanged over the
    # loop and the clip's playback never advancing
    frozen = _probe_row("elin-berg", -17.7, -17.7, -17.7, change=0.0, advanced=0.0, stall=13.1)
    _fake_probe(monkeypatch, rows=[_probe_row("vera-lindgren", -0.0, -0.3, -0.2), frozen])

    with pytest.raises(ground.GroundError) as refused:
        _run(tmp_path, [VERA, ELIN])
    message = str(refused.value)
    assert "elin-berg: the Stand loop did not play" in message
    assert "changed at most 0.0° over the loop, the clip advanced 0.0 s of 13.166 s" in message
    assert "vera-lindgren" not in str(refused.value)


@pytest.mark.parametrize(
    ("change", "advanced", "stall"),
    [
        (40.0, 0.0, 13.1),  # posed but not playing (a clip stuck on one frame)
        (0.0, 13.133, 0.0),  # a clip that advances but whose tracks never reach the skeleton
        (40.0, 6.6, 6.5),  # half the clip played, then stopped (the old 0.5 threshold accepted it)
        (40.0, 12.0, 1.2),  # most of the clip, with a stall longer than 1 s
        (40.0, 6.6, 0.0),  # played without a stall, but at half rate: half the clip in the loop
    ],
)
def test_a_loop_that_did_not_play_through_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, change: float, advanced: float, stall: float
) -> None:
    row = _probe_row("elin-berg", -0.0, -0.4, -0.3, change=change, advanced=advanced, stall=stall)
    _fake_probe(monkeypatch, rows=[row])

    with pytest.raises(ground.GroundError, match="elin-berg: the Stand loop did not play"):
        _run(tmp_path, [ELIN])


def test_a_body_whose_lowest_point_never_moves_is_accepted_when_its_loop_played(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # hugo-marchetti on main: 0.0 mm at rest, at the Stand loop's lowest and at its highest, yet animated
    hugo = ground.Body("hugo-marchetti", Path("hugo-marchetti/character.yaml"))
    _fake_probe(monkeypatch, rows=[_probe_row("hugo-marchetti", 0.0, 0.0, 0.0)])

    assert [r["id"] for r in _run(tmp_path, [hugo])["bodies"]] == ["hugo-marchetti"]  # type: ignore[index]


def test_a_stand_position_that_cannot_be_read_is_refused_by_name(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # PR #738 review R1: a client tree whose layout the accessor does not follow reads no position
    _fake_probe(monkeypatch, rows=[_probe_row("elin-berg", -0.0, -0.4, -0.3, readable=False)])

    with pytest.raises(ground.GroundError, match="elin-berg: no Stand position"):
        _run(tmp_path, [ELIN])


def test_a_row_without_the_motion_reading_is_refused(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    row = _probe_row("elin-berg", -0.0, -0.4, -0.3)
    del row["stand_motion"]
    _fake_probe(monkeypatch, rows=[row])

    with pytest.raises(ground.GroundError, match="elin-berg: no Stand motion reading"):
        _run(tmp_path, [ELIN])


@pytest.mark.parametrize(
    ("path", "value"),
    [
        (("rest_mm",), None),
        (("stand", "min_mm"), None),
        (("stand", "max_mm"), None),
        (("rest_mm",), "missing"),
        (("stand", "min_mm"), "missing"),
        (("stand", "max_mm"), "missing"),
        (("rest_mm",), "-17.7"),
        (("stand", "min_mm"), True),
    ],
)
def test_a_row_without_a_numeric_rest_or_stand_reading_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, path: tuple[str, ...], value: object
) -> None:
    # a half-broken probe: the row exists, a reading is absent, null or not a number; never compared, refused
    row = _probe_row("elin-berg", -0.0, -0.4, -0.3)
    parent = row if len(path) == 1 else row[path[0]]
    assert isinstance(parent, dict)
    if value == "missing":
        del parent[path[-1]]
    else:
        parent[path[-1]] = value
    _fake_probe(monkeypatch, rows=[_probe_row("vera-lindgren", -0.0, -0.3, -0.2), row])

    with pytest.raises(ground.GroundError, match="elin-berg: no rest or Stand reading in the probe's result"):
        _run(tmp_path, [VERA, ELIN])


def test_a_body_missing_from_the_result_is_refused(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    _fake_probe(monkeypatch, rows=[_probe_row("vera-lindgren", -0.0, -0.3, -0.2)])

    with pytest.raises(ground.GroundError, match="elin-berg: no row in the probe's result"):
        _run(tmp_path, [VERA, ELIN])


def test_a_clean_probe_that_measured_every_body_is_judged(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    rows = [_probe_row("vera-lindgren", -0.0, -0.3, -0.2), _probe_row("elin-berg", -0.0, -0.4, -0.4)]
    _fake_probe(monkeypatch, rows=rows)

    assert [r["id"] for r in _run(tmp_path, [VERA, ELIN])["bodies"]] == ["vera-lindgren", "elin-berg"]  # type: ignore[index]


def test_an_interpreter_without_the_contact_libraries_is_refused_before_godot_runs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls = _fake_probe(monkeypatch)
    real = ground.importlib.util.find_spec

    def find_spec(name: str) -> object:
        return None if name == "igl" else real(name)

    monkeypatch.setattr(ground.importlib.util, "find_spec", find_spec)

    with pytest.raises(ground.GroundError, match="lacks libigl.*uv run --locked python"):
        _run(tmp_path, [])
    assert calls == []


def test_the_gate_refuses_a_body_drawn_without_its_arm_table(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # PR S26-ac §4.5: the judged run forces the arm clearance on; a body whose table was missing or refused as
    # stale is not the pose the client draws
    from mwcast.tolerances import Tolerances

    rows = [
        _probe_row("vera-lindgren", -0.0, -0.3, -0.2),
        _probe_row("elin-berg", -0.0, -0.4, -0.3, arms="none"),
    ]
    _fake_probe(monkeypatch, rows=rows)

    with pytest.raises(ground.GroundError, match="elin-berg: none"):
        _run(tmp_path, [VERA, ELIN])
    off = ground.run(
        tmp_path, tmp_path / "off", [VERA, ELIN], {}, tolerances=Tolerances.load(), arm_clearance="off"
    )
    assert off["arm_clearance"] == "off"


def _arms(blend: float, switch: float = 0.0, grip_blend: float = 0.0, key: str = "") -> dict[str, object]:
    """An arms block with per-arm transition readings: the right arm's limb as given (its bound key `key`, or
    none), the left (a strap grip) at `grip_blend` in the cross-fade."""

    def clip(right: float, left: float = 0.0) -> dict[str, object]:
        return {
            "sides": {
                "Left": {"limb_mm": left, "hand_mm": 0.0},
                "Right": {"limb_mm": right, "hand_mm": 0.0, "limb_key": key},
            }
        }

    return {"stand": clip(0.0), "walk": clip(0.0), "blend": clip(blend, grip_blend), "switch": clip(switch)}


def _bound(key: str) -> float:
    return Tolerances.load().bound(key)


def test_a_transition_between_clear_ends_is_judged_at_the_g9w_bound() -> None:
    # PR S26-ad §2.5 (R1): both ends baked, so every cross-fade and switch frame is held to its region key's
    # 5 mm; a 40 mm fade between clear ends fails, though S26-ac's asset-only term (41.8 mm) would have passed
    # it
    assert arm_record.transition_failures(_arms(5.0), _bound) == []
    found = arm_record.transition_failures(_arms(40.0), _bound)
    assert found == [
        "transition blend Right limb_mm: 40.0 mm inside the body (the self.limb_in_trunk bound of 5 mm)"
    ]
    # the bound is the reading's own region key
    assert arm_record.transition_failures(_arms(5.1, key="self.arm_in_thigh"), _bound) == [
        "transition blend Right limb_mm: 5.1 mm inside the body (the self.arm_in_thigh bound of 5 mm)"
    ]
    # a lagging switch frame fails too
    assert arm_record.transition_failures(_arms(0.0, switch=6.0), _bound)
    # the strap-grip arm is excluded on the cross-fade (its grip fades there), not on the switch
    assert arm_record.transition_failures(_arms(0.0, grip_blend=41.9), _bound, ["Left"]) == []
    assert arm_record.transition_failures(_arms(0.0, grip_blend=41.9), _bound)
    # a block without the switch is not judged as passing
    no_switch = {k: v for k, v in _arms(0.0).items() if k != "switch"}
    assert arm_record.transition_failures(no_switch, _bound) == [
        "arms.switch: no measurement (re-run cast.py ground)"
    ]


def test_a_transition_finding_excuses_only_its_value_and_goes_stale_once_clear() -> None:
    # Grace's S26-ac finding (42.0 mm) once her fade reads 0.0 mm: stale; a finding excuses its value + 0.1 mm
    # only
    assert any(
        "stale finding" in f
        for f in arm_record.transition_failures(_arms(0.0), _bound, (), {"arms.blend.Right.limb_mm": 42.0})
    )
    finding = {"arms.blend.Right.limb_mm": 40.0}
    assert arm_record.transition_failures(_arms(40.1), _bound, (), finding) == []
    assert arm_record.transition_failures(_arms(40.2), _bound, (), finding)
    # passing one recorded step under its finding is not stale (the rounding edge); two steps under is
    edge = {"arms.blend.Right.limb_mm": 5.1}
    assert arm_record.transition_failures(_arms(5.0), _bound, (), edge) == []
    assert any("stale" in f for f in arm_record.transition_failures(_arms(4.9), _bound, (), edge))
    # compared at the recorded 0.1 mm: 5.0 is the bound exactly
    assert arm_record.transition_failures(_arms(5.0, key="self.hand_in_trunk"), _bound) == []


def test_a_raw_reading_is_refused_by_the_transition_rule() -> None:
    with pytest.raises(arm_record.PrecisionError, match="the reading"):
        arm_record.transition_failures(_arms(4.95), _bound)
    with pytest.raises(arm_record.PrecisionError, match="the finding"):
        arm_record.transition_failures(_arms(40.0), _bound, (), {"arms.blend.Right.limb_mm": 40.04})


def test_the_switch_dump_must_cover_the_rate_limiters_settle_time() -> None:
    # the largest theta any clip asks for, 26 deg, at 720 deg/s: 2 frames of lag, so at least 3 frames per
    # step
    table = {"clips": {"Stand": {"arms": {"Right": {"theta_deg": [26.0, 25.0], "shift_m": [0.0, 0.0]}}}}}
    assert arm_record.switch_window_failures({"window": 15}, table, 720.0) == []
    assert arm_record.switch_window_failures({"window": 3}, table, 720.0) == []
    # a dump cut at the switch frame leaves the lagging frames unjudged
    found = arm_record.switch_window_failures({"window": 1}, table, 720.0)
    assert len(found) == 1 and "under the 3 the rate limiter needs" in found[0]
    assert arm_record.switch_window_failures(None, table, 720.0)
