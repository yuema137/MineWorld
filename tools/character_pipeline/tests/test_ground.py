"""The ground probe's driver (PIPELINE.md §15.1): which bodies it measures and where it records them.

Godot runs only in the probe itself; these tests feed the driver a probe report."""

from __future__ import annotations

import json
from pathlib import Path

import pytest
from conftest import REPO_ROOT

from mwcast import ground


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


def _fake_probe(log: str, monkeypatch: pytest.MonkeyPatch) -> list[list[str]]:
    """Godot replaced: each call writes `log` to its log file and the probe writes an (empty) report."""
    calls: list[list[str]] = []

    def run_logged(args: list[str], log_path: Path | None, _timeout: int) -> None:
        calls.append(list(args))
        if log_path is not None:
            log_path.write_text(log)
        if "--ground-only" in args:
            out = Path(args[args.index("--out") + 1])
            (out / "ground.json").write_text(json.dumps({"godot": "4.7.2", "bodies": []}))

    def find_godot(_environ: object) -> str:
        return "godot"

    def stage(*_args: object) -> None:
        return None

    monkeypatch.setattr(ground.pose_sheet, "run_logged", run_logged)
    monkeypatch.setattr(ground.pose_sheet, "find_godot", find_godot)
    monkeypatch.setattr(ground, "stage", stage)
    return calls


def test_a_probe_whose_scripts_did_not_build_is_refused_not_judged(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _fake_probe(BROKEN_LOG, monkeypatch)

    with pytest.raises(ground.GroundError, match='SkinArrays" not declared'):
        ground.run(tmp_path, tmp_path / "out", [], {})

    assert ground.broken_build(BROKEN_LOG) == [
        'SCRIPT ERROR: Parse Error: Identifier "SkinArrays" not declared in the current scope.',
        'ERROR: Failed to load script "res://pose_sheet.gd" with error "Compilation failed".',
    ]
    from mwcast.tolerances import Tolerances

    _fake_probe("Godot Engine v4.7.2\nhuman.gd: MW_Meshy imported roughness 0.80\n", monkeypatch)
    assert ground.run(tmp_path, tmp_path / "clean", [], {}, tolerances=Tolerances.load())["bodies"] == []


def test_an_interpreter_without_the_contact_libraries_is_refused_before_godot_runs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls = _fake_probe("", monkeypatch)
    real = ground.importlib.util.find_spec

    def find_spec(name: str) -> object:
        return None if name == "igl" else real(name)

    monkeypatch.setattr(ground.importlib.util, "find_spec", find_spec)

    with pytest.raises(ground.GroundError, match="lacks libigl.*uv run --locked python"):
        ground.run(tmp_path, tmp_path / "out", [], {})
    assert calls == []
