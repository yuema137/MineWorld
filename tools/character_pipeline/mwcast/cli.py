"""Command-line parsing for `cast.py` (PIPELINE.md §3).

Each subcommand is wired by the commit that implements it. Until then it reports that it is not yet
implemented and returns 2, so a half-built tool cannot pass for a finished one.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import random
import sys
import time
from collections.abc import Sequence
from pathlib import Path
from typing import cast

from mwcast import (
    arm_record,
    compare,
    feet,
    feet_record,
    ground,
    identifiers,
    mask,
    meshy,
    pipeline,
    pose_sheet,
    standard,
    texture,
)
from mwcast import blender as blender_cli
from mwcast.brief import parse_brief
from mwcast.gates import GateResult, Verdict, run_static_gates
from mwcast.glb import GlbError, read_glb
from mwcast.records import RecordError, load_record, overrides, parse_fit, parse_generation_log
from mwcast.scratch import ScratchError, resolve_scratch
from mwcast.wardrobe import cli as wardrobe_cli

REPO_ROOT = Path(__file__).resolve().parents[3]
# The sitting-clip gates' seats (PR S34-f §5.3), height:depth in metres: a chair-height seat at 0.45 m
# (VISUAL_SLICE.md §3.4; ADA 2010 §903.5, as lakeside.yaml cites) and Social Café's depicted bar stool
# (`sit_points/social-cafe.yaml` window-stools: seat 0.6893 m, the pelvis 0.477 m behind the point).
SIT_SEATS = "0.45:0.45,0.6893:0.477"
# AC-34f-6's generated variant: chair seat heights across VISUAL_SLICE.md §3.4's range.
SWEEP_HEIGHTS_M = (0.42, 0.47)
MODEL_LIBRARY = REPO_ROOT / "clients/3d-spike/assets/models"

SUBCOMMANDS: dict[str, str] = {
    "gate": "G-1…G-6 and G-14 on one export",
    "check-characters": "validate every committed character",
    "run": "stages 6–10 for one character",
    "compare": "parity comparison of two exports",
    "compare-texture": "texel or mask comparison of two images",
    "mask": "stage 3, the mask",
    "meshy": "stage 4, the Meshy client (a live run needs the key in the environment)",
    "identifiers": "AI-identifier inspection of downloads",
    "pose-sheet": "the step-26 §6.4 pose sheet of one rigged character (Godot 4.7, windowed)",
    "ground": "the ground contact of every body the 3D client draws (Godot 4.7, headless; §15.1)",
    "feet": "planted feet on uneven ground with runtime foot grounding (S36-P4; Godot 4.7, headless)",
    "sit-gates": "joint limits, feet and seat contact over the sitting clips (S34-f C3; Godot 4.7, headless)",
    "fps-invariance": "a standing and a seated person's pose at 30-240 frames/s (S34-f; Godot 4.7, headless)",
    "contact": "C-1 limb in trunk at rest, and C-2 garment layer order with --outfit (S36-P1)",
    "contact-items": "C-3 floor rest and C-4 part overlap over every prop of a model library (S36-P1)",
    "contact-scene": "the drawn props of a props dump against their place's solids and support (S36-P5)",
    "walk-sheets": "the 2D walk atlas of every cast body, from its dumped Walk cycle (Blender)",
    "seated-arms": "how every body holds its arms beside a taken seat (#1159; Godot 4.7, headless)",
    "arm-bake": "the standing arm-clearance table of every body the 3D client draws (Godot 4.7; §15.5)",
}


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="cast.py", description="MineWorld character pipeline (mwcast-1).")
    subparsers = parser.add_subparsers(dest="command", required=True)
    for name, help_text in SUBCOMMANDS.items():
        subparser = subparsers.add_parser(name, help=help_text)
        if name == "gate":
            subparser.add_argument("asset", type=Path)
            subparser.add_argument("--fit", type=Path, required=True)
            subparser.add_argument("--run-dir", type=Path, default=None)
            subparser.add_argument("--repo-root", type=Path, default=REPO_ROOT)
        if name == "check-characters":
            subparser.add_argument("--root", type=Path, default=REPO_ROOT)
        if name == "meshy":
            subparser.add_argument("--fit", type=Path, required=True)
            subparser.add_argument("--input", type=Path, required=True)
            subparser.add_argument("--scratch", type=Path, default=None)
            subparser.add_argument("--cap", type=int, required=True)
            subparser.add_argument("--run-id", default=time.strftime("%Y%m%dT%H%M%S"))
            subparser.add_argument("--dry-run", action="store_true")
        if name == "run":
            subparser.add_argument("--fit", type=Path, required=True)
            subparser.add_argument("--download", type=Path, required=True)
            subparser.add_argument("--scratch", type=Path, default=None)
            subparser.add_argument("--from", dest="start", default=None, metavar="STAGE")
            subparser.add_argument("--to", dest="stop", default=None, metavar="STAGE")
            subparser.add_argument("--run-id", default=time.strftime("%Y%m%dT%H%M%S"))
            subparser.add_argument("--allow-blender", default=None, metavar="FIRST_LINE")
        if name == "compare":
            subparser.add_argument("candidate", type=Path)
            subparser.add_argument("accepted", type=Path)
        if name == "identifiers":
            subparser.add_argument("files", nargs="+", type=Path)
        if name == "mask":
            subparser.add_argument("--fit", type=Path, required=True)
            subparser.add_argument("--reference", type=Path, required=True)
            subparser.add_argument("--out", type=Path, required=True)
        if name == "pose-sheet":
            subparser.add_argument("asset", type=Path)
            subparser.add_argument("--out", type=Path, required=True)
            subparser.add_argument("--character-yaml", type=Path, default=None)
            subparser.add_argument(
                "--manifest",
                type=Path,
                default=None,
                help="a cast manifest: build the subject as the client does",
            )
            subparser.add_argument("--label", default=None)
            subparser.add_argument("--project", type=Path, default=None)
            subparser.add_argument("--grip", action="store_true")
            subparser.add_argument("--plant-seat-gap", type=float, default=0.0, metavar="METRES")
            subparser.add_argument("--keep-dumps", action="store_true", help="keep <out>/dumps/*.mwcf")
            subparser.add_argument(
                "--plant-arm-into-torso",
                action="store_true",
                help="G-9w plant: the right arm through the trunk",
            )
            subparser.add_argument(
                "--outfit", type=Path, default=None, help="S32-p outfit manifest (W-4w, S36-P3)"
            )
            subparser.add_argument(
                "--pair", type=Path, default=None, help="S32-p outfit B, beside A and Vera"
            )
        if name == "walk-sheets":
            subparser.add_argument(
                "--poses", type=Path, required=True, help="cast.py ground --dump-pose's poses/"
            )
            subparser.add_argument("--out", type=Path, required=True)
            subparser.add_argument("--only", nargs="*", default=None, metavar="ID")
            subparser.add_argument("--frames", type=int, default=12)
            subparser.add_argument("--write", action="store_true", help="copy into the 2D pack and bind")
        if name == "ground":
            subparser.add_argument("--out", type=Path, required=True)
            subparser.add_argument("--only", nargs="*", default=None, metavar="ID")
            subparser.add_argument("--write", action="store_true")
            subparser.add_argument(
                "--write-keys",
                nargs="+",
                default=None,
                metavar="KEY",
                help="with --write: replace only these keys of each recorded ground block (e.g. neck)",
            )
            subparser.add_argument(
                "--from-judged",
                type=Path,
                default=None,
                metavar="JSON",
                help="record a finished run's <out>/judged.json instead of running the probe again",
            )
            subparser.add_argument("--dump-pose", action="store_true")
            subparser.add_argument(
                "--plant-sole-offset",
                type=float,
                default=0.0,
                metavar="METRES",
                help="S36-P2 plant: raise the floor reference by this much (the body reads as sunk)",
            )
            subparser.add_argument(
                "--plant-stance-lift",
                type=float,
                default=0.0,
                metavar="METRES",
                help="S36-P2 plant: raise the left foot by this much in its stance frames",
            )
            subparser.add_argument(
                "--plant-arm-adduct",
                type=float,
                default=0.0,
                metavar="DEGREES",
                help="S36-CC10 plant: turn both upper arms toward the body by this much in every frame",
            )
            subparser.add_argument("--keep-dumps", action="store_true", help="keep <out>/dumps/*.mwcf")
            subparser.add_argument(
                "--arm-clearance",
                choices=("on", "off"),
                default="on",
                help="each body with its baked arm table (on, the judged pose) or the asset alone (off)",
            )
            subparser.add_argument(
                "--no-asset-reading",
                action="store_true",
                help="with --arm-clearance on: skip the second, asset-only run (arms_asset, recorded only)",
            )
        if name == "seated-arms":
            subparser.add_argument("--out", type=Path, required=True)
            subparser.add_argument("--only", nargs="*", default=None, metavar="ID")
            subparser.add_argument("--workers", type=int, default=4)
            subparser.add_argument(
                "--from-dump", type=Path, default=None, metavar="DIR", help="bake this dump again"
            )
            subparser.add_argument("--write", action="store_true", help="put the tables into the client")
        if name == "arm-bake":
            subparser.add_argument("--out", type=Path, required=True)
            subparser.add_argument("--only", nargs="*", default=None, metavar="ID")
            subparser.add_argument("--batch", type=int, default=2, help="bodies per probe run (dump disk)")
            subparser.add_argument(
                "--from-tables",
                type=Path,
                default=None,
                metavar="DIR",
                help="go on from these tables as round 1 (a finished bake's) instead of baking it again",
            )
            subparser.add_argument("--write", action="store_true", help="copy the tables into the 3D client")
            subparser.add_argument("--keep-dumps", action="store_true")
            subparser.add_argument(
                "--plant-arm-adduct",
                type=float,
                default=0.0,
                metavar="DEGREES",
                help="AC-5(b): bake the planted pose (never written to the client)",
            )
        if name == "feet":
            subparser.add_argument("report", type=Path, nargs="?", default=None, help="a feet.json to judge")
            subparser.add_argument(
                "--run", type=Path, default=None, metavar="OUT", help="run the probe into OUT"
            )
            subparser.add_argument("--seed", type=int, default=1)
            subparser.add_argument(
                "--self-test", type=Path, default=None, metavar="OUT", help="the probe's own checks"
            )
            subparser.add_argument("--scene", choices=("course", "street"), default="course")
            subparser.add_argument("--no-ik", action="store_true", help="foot grounding off (the mutation)")
            subparser.add_argument(
                "--record-only",
                action="store_true",
                help="print the verdict and what changed against feet_record.json; exit 0 (not a gate)",
            )
            subparser.add_argument(
                "--note", type=Path, default=None, metavar="FILE", help="append who got worse, as one line"
            )
            subparser.add_argument(
                "--write-record",
                action="store_true",
                help="write down fewer known faults, or a new body's (feet_record.json); never more",
            )
            subparser.add_argument("--only", nargs="*", default=None, metavar="ID")
            subparser.add_argument("--tolerances", type=Path, default=None, help="a pack's tightening file")
        if name == "sit-gates":
            subparser.add_argument("--out", type=Path, required=True)
            subparser.add_argument("--only", nargs="*", default=None, metavar="ID")
            subparser.add_argument(
                "--seats",
                default=SIT_SEATS,
                help="height:depth pairs in metres, comma-separated (default: S34-f §5.3's chair and stool)",
            )
            subparser.add_argument(
                "--sweep",
                type=int,
                default=None,
                metavar="SEED",
                help="AC-34f-6's generated variant: seeded seats",
            )
            subparser.add_argument("--write", action="store_true")
            subparser.add_argument(
                "--zones",
                action="store_true",
                help="also measure the hands' and feet's zones (with --write: sit_zones.json)",
            )
            subparser.add_argument("--no-ik", action="store_true", help="X-34f-7: foot grounding off")
            subparser.add_argument("--plant-knee", type=float, default=0.0, metavar="DEG", help="X-34f-5")
            subparser.add_argument("--plant-lift", type=float, default=1.0, metavar="FACTOR", help="X-34f-6")
            subparser.add_argument(
                "--plant-shrug", type=float, default=0.0, metavar="DEG", help="the girdle row's mutation"
            )
        if name == "fps-invariance":
            subparser.add_argument("--out", type=Path, required=True)
            subparser.add_argument("--body", default="hugo-marchetti", help="a cast body's id")
            subparser.add_argument("--seat", type=float, default=0.45, metavar="M", help="the seat's height")
        if name == "contact":
            subparser.add_argument("asset", type=Path)
            subparser.add_argument("--outfit", type=Path, default=None, help="outfit_manifest.json (C-2)")
            subparser.add_argument("--tolerances", type=Path, default=None, help="a pack's tightening file")
        if name == "contact-items":
            subparser.add_argument("--root", type=Path, default=MODEL_LIBRARY, help="the model library")
            subparser.add_argument("--tolerances", type=Path, default=None, help="a pack's tightening file")
        if name == "contact-scene":
            subparser.add_argument(
                "dump", type=Path, help="a directory of props-<place>.json (searched recursively)"
            )
            subparser.add_argument("--root", type=Path, default=MODEL_LIBRARY, help="the model library")
            subparser.add_argument("--tolerances", type=Path, default=None, help="a pack's tightening file")
        if name == "compare-texture":
            subparser.add_argument("candidate", type=Path)
            subparser.add_argument("accepted", type=Path)
            subparser.add_argument("--alpha-iou", action="store_true")
    wardrobe_cli.add_parser(subparsers)
    return parser


def _print_results(name: str, results: Sequence[GateResult]) -> bool:
    all_pass = True
    for result in results:
        print(f"{name} {result.gate.value}: {result.verdict.value}")
        for line in result.looked_at:
            print(f"    looked at: {line}")
        for reason in result.reasons:
            print(f"    reason: {reason}")
        if result.verdict is Verdict.FAIL:
            all_pass = False
    return all_pass


def _gate(args: argparse.Namespace) -> int:
    asset = Path(args.asset)
    fit_path = Path(args.fit)
    repo_root = Path(args.repo_root)
    try:
        glb = read_glb(asset)
        fit = parse_fit(load_record(fit_path), fit_path)
    except (GlbError, RecordError) as exc:
        print(f"gate: {exc}", file=sys.stderr)
        return 1
    results = run_static_gates(glb, fit, repo_root, args.run_dir)
    return 0 if _print_results(asset.name, results) else 1


# Files only a generation run writes: their presence without fit.yaml is a broken character directory.
GENERATION_RECORDS = ("generation_log.yaml", "character.yaml", "rederive_report.json")


def _check_characters(args: argparse.Namespace) -> int:
    root = Path(args.root)
    directories = sorted(p for p in root.glob("presentation/*/3D/characters/cast/*") if p.is_dir())
    failures = 0
    for directory in directories:
        name = directory.name
        if not (directory / "fit.yaml").exists():
            # Stage 1 (casting): a brief and its prompt packs exist before any generation. Such a
            # directory holds no generation record, and its brief must be valid (PIPELINE.md §§2-3).
            records = [r for r in GENERATION_RECORDS if (directory / r).exists()]
            if records:
                print(f"{name}: FAIL: {', '.join(records)} without fit.yaml")
                failures += 1
            elif not (directory / "brief.yaml").exists():
                print(f"{name}: FAIL: neither fit.yaml nor brief.yaml")
                failures += 1
            else:
                try:
                    parse_brief(directory / "brief.yaml", name)
                except RecordError as exc:
                    print(f"{name}: FAIL: {exc}")
                    failures += 1
                    continue
                print(f"{name}: brief only (no fit.yaml yet)")
            continue
        try:
            fit = parse_fit(load_record(directory / "fit.yaml"), directory / "fit.yaml")
            parse_generation_log(
                load_record(directory / "generation_log.yaml"), directory / "generation_log.yaml"
            )
        except RecordError as exc:
            print(f"{name}: FAIL: {exc}")
            failures += 1
            continue
        if (directory / "character.yaml").exists():
            problem = _manifest_problem(directory / "character.yaml", name, fit.stature_m, root)
            if problem:
                print(f"{name}: FAIL: {problem}")
                failures += 1
                continue
            # The static gates ran on the export at generation (records above); the assets are Git LFS objects
            # that CI does not fetch, and the manifest's client fields are checked by scripts/check_cast.py.
            print(f"{name}: character (manifest consistent with fit.yaml); overrides {overrides(fit)}")
            continue
        extra = overrides(fit)
        print(f"{name}: records only (no character.yaml); overrides {extra}")
    print(f"{len(directories)} character directories checked; {failures} failing")
    return 0 if failures == 0 else 1


def _meshy(args: argparse.Namespace) -> int:
    fit_path = Path(args.fit)
    image = Path(args.input)
    try:
        fit = parse_fit(load_record(fit_path), fit_path)
        scratch = resolve_scratch(str(args.scratch) if args.scratch else None, os.environ, REPO_ROOT)
    except (RecordError, ScratchError) as exc:
        print(f"meshy: {exc}", file=sys.stderr)
        return 1
    digest = hashlib.sha256(image.read_bytes()).hexdigest()
    if digest != fit.source.input_sha256:
        print(
            f"meshy: refused: the input's SHA-256 is {digest}, but fit.source.input_sha256 is "
            f"{fit.source.input_sha256}",
            file=sys.stderr,
        )
        return 1
    ledger_path = scratch / "credits.json"
    try:
        if args.dry_run:
            projection = meshy.plan(image, {}, meshy.load_ledger(ledger_path), args.cap)
            print(f"meshy dry run: endpoint {projection.endpoint}")
            print(f"    input {projection.image_path} sha256 {projection.image_sha256} (matches fit)")
            print(f"    params {dict(projection.params)}")
            print(
                f"    projected credits {projection.projected_credits} within cap {args.cap}; no request made"
            )
            return 0
        outcome = meshy.run_live(
            image=image,
            overrides={},
            run_dir=scratch / "meshy" / args.run_id,
            ledger_path=ledger_path,
            cap=args.cap,
            transport=meshy.UrllibTransport(),
        )
    except meshy.MeshyError as exc:
        print(f"meshy: {exc}", file=sys.stderr)
        return 1
    print(
        f"meshy: task {outcome.task_id} ended {outcome.status}; consumed credits {outcome.consumed_credits}"
    )
    for name in outcome.files:
        print(f"    wrote {outcome.run_dir / name}")
    return 0 if outcome.status == "SUCCEEDED" else 1


def _identifiers(args: argparse.Namespace) -> int:
    for path in args.files:
        print(f"== {path}")
        try:
            findings = identifiers.inspect_file(Path(path))
        except (GlbError, OSError) as exc:
            print(f"    could not read: {exc}")
            continue
        if not findings:
            print("    nothing found")
        for finding in findings:
            print(f"    {finding.where}: {finding.kind}")
    return 0


def _mask(args: argparse.Namespace) -> int:
    fit_path = Path(args.fit)
    try:
        fit = parse_fit(load_record(fit_path), fit_path)
    except RecordError as exc:
        print(f"mask: {exc}", file=sys.stderr)
        return 1
    box = mask.run_mask(fit, Path(args.reference), Path(args.out))
    print(f"mask: wrote {args.out} from crop {box}")
    return 0


def _compare_texture(args: argparse.Namespace) -> int:
    candidate = Path(args.candidate)
    accepted = Path(args.accepted)
    try:
        if args.alpha_iou:
            report = texture.compare_masks(candidate, accepted)
            print(
                f"mask: alpha IoU {report.alpha_iou:.5f}; RGB mean absolute difference "
                f"{report.rgb_mean_absolute_difference:.4f} / 255"
            )
            return 0
        texels = texture.compare_texels(candidate, accepted)
    except ValueError as exc:
        print(f"compare-texture: {exc}", file=sys.stderr)
        return 1
    verdict = "PASS" if texels.share >= standard.PARITY_TEXEL_SHARE else "FAIL"
    print(
        f"texels: {texels.within_tolerance} of {texels.texels} within 2/255 ({texels.share:.5f}); {verdict}"
    )
    return 0 if verdict == "PASS" else 1


def _run(args: argparse.Namespace) -> int:
    fit_path = Path(args.fit)
    try:
        fit = parse_fit(load_record(fit_path), fit_path)
        scratch = resolve_scratch(str(args.scratch) if args.scratch else None, os.environ, REPO_ROOT)
        blender_path = blender_cli.find_blender(os.environ, sys.platform)
        version = blender_cli.read_version_line(blender_path)
        allowed = blender_cli.check_pin(version, args.allow_blender)
        result = pipeline.run(
            fit=fit,
            fit_path=fit_path,
            download_dir=Path(args.download),
            scratch=scratch,
            run_id=str(args.run_id),
            start=args.start,
            stop=args.stop,
            blender=blender_path,
            blender_version=version,
            allowed_non_pin=allowed,
            executor=blender_cli.run_command,
        )
    except (RecordError, ScratchError, blender_cli.BlenderError, pipeline.PipelineError) as exc:
        print(f"run: {exc}", file=sys.stderr)
        return 1
    print(f"run: stages {', '.join(result.stages_run)}; manifest {result.manifest}")
    for stage, reason in result.skipped:
        print(f"run: skipped {stage}: {reason}")
    return 0


def _compare(args: argparse.Namespace) -> int:
    try:
        report = compare.compare_files(Path(args.candidate), Path(args.accepted))
    except GlbError as exc:
        print(f"compare: {exc}", file=sys.stderr)
        return 1
    for row in report.rows:
        for reason in row.reasons:
            print(f"compare: {row.quantity}: {reason}")
        print(f"{row.quantity}: {row.worst} (bound {row.bound}); {row.verdict.value}")
    print("compare: material name and provenance reported, not compared (F-B1-6)")
    print(f"compare: {'PASS' if report.passed else 'FAIL'}")
    return 0 if report.passed else 1


def _pose_sheet(args: argparse.Namespace) -> int:
    label = args.label or Path(args.asset).stem
    if args.character_yaml is not None:
        try:
            record = load_record(Path(args.character_yaml))
        except RecordError as exc:
            print(f"pose-sheet: {exc}", file=sys.stderr)
            return 1
        if isinstance(record, dict):
            fields = cast(dict[str, object], record)
            label = str(fields.get("character", fields.get("person", label)))
    try:
        sheet = pose_sheet.run(
            repo_root=REPO_ROOT,
            subject=Path(args.asset),
            out=Path(args.out),
            label=label,
            grip=bool(args.grip),
            plant_seat_gap=float(args.plant_seat_gap),
            environ=os.environ,
            project=args.project,
            outfit=args.outfit,
            pair=args.pair,
            manifest=args.manifest,
            plant_arm=bool(args.plant_arm_into_torso),
            keep_dumps=bool(args.keep_dumps),
        )
    except pose_sheet.PoseSheetError as exc:
        print(f"pose-sheet: {exc}", file=sys.stderr)
        return 1
    report = json.loads((Path(args.out) / "report.json").read_text())
    flagged = [f["id"] for f in report["frames"] if not f["pass"]]
    if isinstance(report.get("ground"), dict) and not report["ground"].get("pass", False):
        flagged.append("ground")
    print(f"pose-sheet: {len(report['frames'])} frames; flagged {flagged or 'none'}; sheet {sheet}")
    return 1 if flagged else 0


def _walk_sheets(args: argparse.Namespace) -> int:
    from mwcast import walk_sheets

    try:
        walk_sheets.run(
            REPO_ROOT,
            Path(args.poses),
            Path(args.out),
            args.only,
            int(args.frames),
            bool(args.write),
            os.environ,
        )
    except (walk_sheets.WalkSheetError, blender_cli.BlenderError) as exc:
        print(f"walk-sheets: {exc}", file=sys.stderr)
        return 1
    return 0


def _ground(args: argparse.Namespace) -> int:
    chosen = ground.bodies(REPO_ROOT)
    if args.only:
        chosen = [b for b in chosen if b.id in set(args.only)]
    plants = ground.Plants(
        float(args.plant_sole_offset), float(args.plant_stance_lift), float(args.plant_arm_adduct)
    )
    if plants.any and args.write:
        print("ground: a planted run is never recorded; drop --write or the plant", file=sys.stderr)
        return 2
    if args.from_judged is not None:
        report = cast(dict[str, object], json.loads(Path(args.from_judged).read_text()))
    else:
        try:
            both = args.arm_clearance == "on" and not args.no_asset_reading
            report = ground.run(
                REPO_ROOT,
                Path(args.out),
                chosen,
                os.environ,
                bool(args.dump_pose),
                plants=plants,
                keep_dumps=bool(args.keep_dumps) or both,
                arm_clearance=str(args.arm_clearance),
            )
            if both:
                arm_record.add_asset_reading(
                    REPO_ROOT, Path(args.out), chosen, os.environ, report, plants, bool(args.keep_dumps)
                )
        except (ground.GroundError, pose_sheet.PoseSheetError) as exc:
            print(f"ground: {exc}", file=sys.stderr)
            return 1
        (Path(args.out) / "judged.json").write_text(json.dumps(report, indent=2) + "\n")
    print(ground.table(report))
    for line in ground.reasons(report):
        print(f"ground: {line}")
    rows = cast(list[dict[str, object]], report["bodies"])
    failing = [str(r["id"]) for r in rows if not r["pass"]]
    if args.write:
        for path in ground.write(REPO_ROOT, report, chosen, keys=args.write_keys):
            print(f"ground: wrote {path}")
    print(f"ground: {len(rows)} bodies; failing {failing or 'none'}")
    return 1 if failing else 0


def _arm_bake(args: argparse.Namespace) -> int:
    from mwcast import arm_bake, arm_tables

    chosen = ground.bodies(REPO_ROOT)
    if args.only:
        chosen = [b for b in chosen if b.id in set(args.only)]
    try:
        tables = arm_tables.run(
            REPO_ROOT,
            Path(args.out),
            chosen,
            os.environ,
            batch=int(args.batch),
            plant_deg=float(args.plant_arm_adduct),
            write=bool(args.write),
            keep_dumps=bool(args.keep_dumps),
            from_tables=args.from_tables,
        )
    except (
        arm_tables.ArmTableError,
        arm_bake.BakeError,
        ground.GroundError,
        pose_sheet.PoseSheetError,
    ) as exc:
        print(f"arm-bake: {exc}", file=sys.stderr)
        return 1
    print(arm_tables.summary(tables))
    unreached = [f"{t['body']}: {u}" for t in tables for u in arm_tables.unreached(t)]
    for line in unreached:
        print(f"arm-bake: unreached {line}")
    print(f"arm-bake: {len(tables)} bodies; {len(unreached)} unreached arm-frames")
    return 1 if unreached else 0


def _seated_arms(args: argparse.Namespace) -> int:
    from mwcast import seated_arms, seated_dump

    chosen = [b for b in ground.bodies(REPO_ROOT) if not args.only or b.id in set(args.only)]
    if args.write and args.only:
        print("seated-arms: --write needs every body: the pairs are measured together", file=sys.stderr)
        return 2
    try:
        met = seated_arms.run(
            REPO_ROOT,
            Path(args.out),
            chosen,
            os.environ,
            workers=int(args.workers),
            write=bool(args.write),
            from_dump=args.from_dump,
        )
    except (
        seated_arms.SeatedArmsError,
        seated_dump.DumpError,
        ground.GroundError,
        pose_sheet.PoseSheetError,
    ) as exc:
        print(f"seated-arms: {exc}", file=sys.stderr)
        return 1
    for pair in met:
        print(f"seated-arms: {pair['right']} and {pair['left']} still meet, {pair['depth_mm']} mm deep")
    print(
        f"seated-arms: {len(chosen)} bodies; {len(met)} of {len(chosen) * (len(chosen) - 1)} pairs still meet"
    )
    return 0


def _depiction_depths() -> list[float]:
    """Every depicted seat's depth from its sit point, metres (`presentation/*/3D/sit_points/*.yaml`, JSON
    text): format 2's `seat_displacement_m` length, format 1's `seat_offset_m` magnitude."""
    depths: list[float] = []
    for path in sorted((REPO_ROOT / "presentation").glob("*/3D/sit_points/*.yaml")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        for point in cast(list[dict[str, object]], doc.get("points", [])):
            shift = point.get("seat_displacement_m")
            if isinstance(shift, dict):
                d = cast(dict[str, float], shift)
                depths.append(math.hypot(float(d.get("east", 0.0)), float(d.get("north", 0.0))))
            elif isinstance(point.get("seat_offset_m"), (int, float)):
                depths.append(abs(float(cast(float, point["seat_offset_m"]))))
    return [d for d in depths if d > 0.0]


def _fps_invariance(args: argparse.Namespace) -> int:
    from mwcast import fps_invariance
    from mwcast.tolerances import ToleranceError, Tolerances

    body = next((b for b in ground.bodies(REPO_ROOT) if b.id == args.body and b.manifest is not None), None)
    if body is None or body.manifest is None:
        print(f"fps-invariance: no cast body {args.body!r}", file=sys.stderr)
        return 2
    try:
        tolerances = Tolerances.load()
        step = fps_invariance.drift_step(REPO_ROOT)
        records = fps_invariance.run(REPO_ROOT, Path(args.out), body.manifest, os.environ, float(args.seat))
        found = fps_invariance.judge(records, tolerances, step)
    except (fps_invariance.FpsInvarianceError, pose_sheet.PoseSheetError, ToleranceError) as exc:
        print(f"fps-invariance: {exc}", file=sys.stderr)
        return 1
    lines = [fps_invariance.table(records), *(f.line() for f in found[:100])]
    status = "PASS" if not found else "FAIL"
    lines.append(
        f"fps-invariance: {status}; {args.body}, rates {list(fps_invariance.RATES)}, "
        f"{fps_invariance.SECONDS} s; {len(found)} findings"
    )
    print("\n".join(lines))
    (Path(args.out) / "verdict.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0 if not found else 1


def _sit_gates(args: argparse.Namespace) -> int:
    from mwcast import sit_gates
    from mwcast.tolerances import ToleranceError, Tolerances

    chosen = ground.bodies(REPO_ROOT)
    if args.only:
        chosen = [b for b in chosen if b.id in set(args.only)]
    seats = [(float(p.split(":")[0]), float(p.split(":")[1])) for p in str(args.seats).split(",")]
    if args.sweep is not None:
        # AC-34f-6's generated variant: chair seats drawn across VISUAL_SLICE.md §3.4's 0.42-0.47 m, depths
        # across the depiction files' range
        rng = random.Random(int(args.sweep))
        depths = _depiction_depths()
        seats = [
            (round(rng.uniform(*SWEEP_HEIGHTS_M), 3), round(rng.uniform(min(depths), max(depths)), 3))
            for _ in range(3)
        ]
    plants: list[str] = []
    if args.no_ik:
        plants.append("--no-ik")
    if args.plant_knee:
        plants += ["--plant-knee", repr(float(args.plant_knee))]
    if args.plant_lift != 1.0:
        plants += ["--plant-lift", repr(float(args.plant_lift))]
    if args.plant_shrug:
        plants += ["--plant-shrug", repr(float(args.plant_shrug))]
    if plants and args.write:
        print("sit-gates: a planted run is never recorded; drop --write or the plant", file=sys.stderr)
        return 2
    if args.zones:
        plants = [*plants, "--zones"]
    try:
        tolerances = Tolerances.load()
        report = sit_gates.run(REPO_ROOT, Path(args.out), chosen, seats, os.environ, plants)
        found = sit_gates.judge(report, tolerances)
    except (sit_gates.SitGatesError, pose_sheet.PoseSheetError, ToleranceError) as exc:
        print(f"sit-gates: {exc}", file=sys.stderr)
        return 1
    cut = sit_gates.cuts(report)
    lines = [sit_gates.table(report), *(c.line() for c in cut), *(f.line() for f in found[:200])]
    rows = cast(list[dict[str, object]], report["bodies"])
    status = "PASS" if not found else "FAIL"
    passes, n_cut, n_missed = sit_gates.tally(report, found)
    lines.append(
        f"sit-gates: {status}; {len(rows)} bodies, seats {seats}; pairs: {passes} pass, {n_cut} cut, "
        f"{n_missed} miss; {len(found)} misses"
    )
    print("\n".join(lines))
    (Path(args.out) / "verdict.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    if args.write and found:
        print("sit-gates: a failing run is never recorded; nothing written", file=sys.stderr)
    elif args.write:
        for path in sit_gates.write(REPO_ROOT, report, chosen, tolerances):
            print(f"sit-gates: wrote {path}")
        if args.zones:
            print(f"sit-gates: wrote {sit_gates.write_zones(REPO_ROOT, report)}")
    return 0 if not found else 1


def _feet(args: argparse.Namespace) -> int:
    from mwcast.tolerances import ToleranceError, Tolerances

    try:
        tolerances = Tolerances.load()
        if args.tolerances is not None:
            tolerances = tolerances.tightened_by(Path(args.tolerances))
        if args.self_test is not None:
            passed, lines = feet.self_test(REPO_ROOT, Path(args.self_test), os.environ)
            print("\n".join(lines))
            print(f"feet: self-test {'PASS' if passed else 'FAIL'}")
            return 0 if passed else 1
        if args.run is not None:
            chosen = ground.bodies(REPO_ROOT)
            if args.only:
                chosen = [b for b in chosen if b.id in set(args.only)]
            listing: list[dict[str, object]] = [
                {"id": b.id, "reference": True}
                if b.manifest is None
                else {"id": b.id, "manifest": str(b.manifest.resolve())}
                for b in chosen
            ]
            report = feet.run(
                REPO_ROOT, Path(args.run), listing, os.environ, args.seed, bool(args.no_ik), args.scene
            )
        elif args.report is not None:
            report = feet.load(Path(args.report))
        else:
            print("feet: give a feet.json or --run OUT", file=sys.stderr)
            return 2
        verdict = feet.judge(report, tolerances)
        scene = feet_record.key(report)
        counts = feet_record.measured(verdict)
        whole = args.run is not None and not args.only
        if args.write_record:
            if scene is None or args.tolerances is not None:
                raise feet.FeetError(
                    "--write-record: only a run with the grounding on and the project's bounds"
                )
            feet_record.write(scene, counts, whole)
        recorded = feet_record.load().get(scene or "", {})
        worse, better = feet_record.compare(counts, recorded, whole)
    except (feet.FeetError, pose_sheet.PoseSheetError, ToleranceError) as exc:
        print(f"feet: {exc}", file=sys.stderr)
        return 1
    passed = verdict.frames > 0 and not worse and not better
    status = ("PASS" if verdict.passed else "PASS, with the known faults") if passed else "FAIL"
    lines = [
        verdict.table(),
        *(f"listed, not judged: {line}" for line in verdict.unreached[:50]),
        *(failure.line() for failure in verdict.failures[:200]),
        *(hop.line() for hop in sorted(verdict.hops, key=lambda hop: -hop.frames)[:50]),
        verdict.split(),
        *(f"FAIL worse than recorded: {line}" for line in worse),
        *(f"FAIL better than recorded, write it down (--write-record): {line}" for line in better),
        f"feet: {status}; {verdict.frames} frames, {len(verdict.failures)} failing foot-frames, "
        f"{len(verdict.hops)} hops, "
        f"{len(verdict.unreached)} unreached; tolerances {tolerances.sha256[:12]}",
    ]
    print("\n".join(lines))
    if args.run is not None:
        (Path(args.run) / "verdict.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    if args.note is not None and worse:
        with args.note.open("a", encoding="utf-8", newline="\n") as notes:
            notes.write(f"3D feet, {scene}, not a gate: {'; '.join(worse)}\n")
    if args.record_only:
        print("feet: recorded, not judged (--record-only)")
        return 0
    return 0 if passed else 1


def _contact(args: argparse.Namespace) -> int:
    # numpy and the mesh libraries are imported here, not at the top: the stdlib-only subcommands
    # (check-characters runs from a bare interpreter in CI) must not need them (S36-P1).
    try:
        from mwcast import contact_gates
        from mwcast.tolerances import ToleranceError, Tolerances
    except ImportError as exc:
        print(f"contact C-1: FAIL\n    reason: cannot look: {exc.name} is not installed", file=sys.stderr)
        return 1
    asset = Path(args.asset)
    try:
        tolerances = Tolerances.load()
        if args.tolerances is not None:
            tolerances = tolerances.tightened_by(Path(args.tolerances))
        manifest = None if args.outfit is None else contact_gates.OutfitManifest.load(Path(args.outfit))
        glb = read_glb(asset)
    except (GlbError, ToleranceError, ValueError, OSError) as exc:
        print(f"contact: {exc}", file=sys.stderr)
        return 1
    results = contact_gates.run_body_gates(glb, tolerances, manifest)
    return 0 if _print_results(asset.name, results) else 1


def _contact_items(args: argparse.Namespace) -> int:
    """Exit 0 when every prop passes or fails only by a finding recorded in contact.json; otherwise name every
    failing prop and exit 1."""
    try:
        from mwcast import contact_gates
        from mwcast.tolerances import ToleranceError, Tolerances
    except ImportError as exc:
        print(
            f"contact-items C-3: FAIL\n    reason: cannot look: {exc.name} is not installed", file=sys.stderr
        )
        return 1
    try:
        tolerances = Tolerances.load()
        if args.tolerances is not None:
            tolerances = tolerances.tightened_by(Path(args.tolerances))
        results = contact_gates.run_item_gates(Path(args.root), tolerances)
    except (ToleranceError, ValueError, OSError) as exc:
        print(f"contact-items: {exc}", file=sys.stderr)
        return 1
    failing: list[str] = []
    known: list[str] = []
    for slug, gate_results in results.items():
        _print_results(slug, gate_results)
        reasons = [r for g in gate_results if g.verdict is Verdict.FAIL for r in g.reasons]
        if any(not r.startswith(contact_gates.KNOWN) for r in reasons):
            failing.append(slug)
        elif reasons:
            known.append(slug)
    print(
        f"contact-items: {len(results)} props; failing {failing or 'none'}; "
        f"recorded findings still open {known or 'none'}"
    )
    return 1 if failing else 0


def _contact_scene(args: argparse.Namespace) -> int:
    """Exit 0 when every drawn prop passes, or fails only by a scene finding recorded in contact.json."""
    try:
        from mwcast import scene_check
        from mwcast.tolerances import ToleranceError, Tolerances
    except ImportError as exc:
        print(f"contact-scene: FAIL\n    reason: cannot look: {exc.name} is not installed", file=sys.stderr)
        return 1
    try:
        tolerances = Tolerances.load()
        if args.tolerances is not None:
            tolerances = tolerances.tightened_by(Path(args.tolerances))
        places, rows = scene_check.run(Path(args.dump), Path(args.root), tolerances)
    except (ToleranceError, ValueError, OSError) as exc:
        print(f"contact-scene: {exc}", file=sys.stderr)
        return 1
    print(f"contact-scene: tolerances sha256 {tolerances.sha256}")
    print("place  prop  rule  measured  bound  verdict  note")
    for row in rows:
        print(row.line())
    failing = [r for r in rows if r.verdict == "FAIL"]
    known = [r for r in rows if r.verdict == "KNOWN"]
    props = sum(len(p.props) for p in places)
    print(
        f"contact-scene: {len(places)} places, {props} props; {len(failing)} failing; "
        f"{len(known)} recorded findings still open"
    )
    return 1 if failing else 0


def _manifest_problem(path: Path, name: str, stature_m: float, root: Path) -> str:
    """S26-c1: a cast character.yaml names this character, its fit's stature and an existing client scene."""
    try:
        raw: object = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        return f"{path}: not JSON-compatible YAML ({exc})"
    if not isinstance(raw, dict):
        return f"{path}: not an object"
    manifest = cast(dict[str, object], raw)
    if manifest.get("id") != name:
        return f"{path}: id {manifest.get('id')!r} is not the directory {name!r}"
    stature = manifest.get("stature_m")
    if not isinstance(stature, (int, float)) or abs(float(stature) - stature_m) > 1e-6:
        return f"{path}: stature_m {stature!r} differs from fit.yaml's {stature_m}"
    scene = manifest.get("scene")
    if not isinstance(scene, str) or not scene.startswith("res://"):
        return f"{path}: scene {scene!r} is not a res:// path"
    if not (root / "clients" / "3d-spike" / scene.removeprefix("res://")).is_file():
        return f"{path}: scene {scene} does not exist under clients/3d-spike"
    return ""


def main(argv: Sequence[str] | None = None) -> int:
    args = build_parser().parse_args(list(argv) if argv is not None else None)
    command = str(args.command)
    if command == "run":
        return _run(args)
    if command == "compare":
        return _compare(args)
    if command == "gate":
        return _gate(args)
    if command == "check-characters":
        return _check_characters(args)
    if command == "meshy":
        return _meshy(args)
    if command == "identifiers":
        return _identifiers(args)
    if command == "mask":
        return _mask(args)
    if command == "compare-texture":
        return _compare_texture(args)
    if command == "pose-sheet":
        return _pose_sheet(args)
    if command == "contact":
        return _contact(args)
    if command == "contact-items":
        return _contact_items(args)
    if command == "contact-scene":
        return _contact_scene(args)
    if command == "wardrobe":
        return wardrobe_cli.run(args)
    if command == "ground":
        return _ground(args)
    if command == "feet":
        return _feet(args)
    if command == "seated-arms":
        return _seated_arms(args)
    if command == "arm-bake":
        return _arm_bake(args)
    if command == "sit-gates":
        return _sit_gates(args)
    if command == "fps-invariance":
        return _fps_invariance(args)
    if command == "walk-sheets":
        return _walk_sheets(args)
    print(f"cast.py {command}: not yet implemented in this commit", file=sys.stderr)
    return 2
