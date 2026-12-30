# The character pipeline — specification

Status: S26-b1, revision of 2026-10-14. Authority for the schemas, bounds, stage order, command line and provenance
of `tools/character_pipeline/`. Its decisions are recorded in `docs/DECISIONS.md` (`ARC-94`, `DEP-51`, `DEP-52`,
`DEP-55`). The step that owns the standard is `.structured-coding/plans/mvp0/step-26-cast.md`. Terms follow
`docs/CORE_CONCEPTS.md`.

## 1. Purpose and rules

The pipeline turns one generated mesh (a Meshy image-to-3D download) and one character record (`fit.yaml`) into a
game-ready character export, and checks the export against the per-character standard (`ARC-94`). It is tooling
under the rules of step-26 §5.1:

- It runs on an operator's machine, on demand. It writes **candidates**, never accepted assets.
- No server, client, kernel, System, contract, World Pack or cognition module imports it, and it is never a runtime
  dependency of MineWorld.
- Python 3.12 drives it. Blender 5.2.2 LTS runs its stages headless. Godot 4.7.2 runs the import check of §9.
- Every pipeline output goes to a scratch root outside the repository (§10). A scratch root inside the repository is
  refused.
- Per-character numbers live in that character's `fit.yaml`, never in code (I-B1-9). Blender scripts contain only
  method constants, each listed in §2.4 below, and parameters read from `params.json`.
- A gate bound is a literal in `mwcast/standard.py` with its source. No bound is computed from a candidate
  (`ARC-23` rule 2, I-B1-6). Every automatic gate prints where it looked before its verdict (`ARC-23` rule 1).

## 2. Stages

### 2.1 Stage table

| # | Stage | Implementation | D+ source | Notes |
| --- | --- | --- | --- | --- |
| 1 | Casting brief | not in this PR | — | S26-cast |
| 2 | Reference images | not in this PR | — | S26-b2 / S26-cast; `mineworld_gen` reused |
| 3 | Mask | `mwcast/mask.py` (tool venv) | `prep_inputs.py` | crop box from the alpha bounding box by default; `fit.mask.crop_box` overrides; session `birefnet-portrait`, `fg_ratio` 0.85, 1024 px, alpha threshold 16 |
| 4 | Meshy image-to-3D | `mwcast/meshy.py` | `meshy_i23d.py` | not called live in this PR; `--dry-run` only |
| 5 | Raw gate | `generation_log.yaml` schema | D+ §3 | agent judgement recorded per run; schema only |
| 6 | Game-ready mesh | `blender/gameready.py` | `gameready_mesh.py` | constants from `fit.gameready`; writes `gameready.json` |
| 7–8a | Fit armature, bind, head and pack-core fixes, smooth | `blender/fit_bind.py` | `rig_meshy.py` | armature from `fit.fit.rig_source`; hip front from `fit.fit.charmorph_front_y_at_hips`; `S`, `SOLE_M`, `SOLE_Z` read from `gameready.json` |
| 8b | Finger re-weight | `blender/weights_fingers.py` | `reweight_fingers.py` | |
| 8c | Pack side panels | `blender/weights_pack.py` | `reweight_pack.py` | only when `fit.accessories` contains `"backpack"` |
| 9 | Fleck repair | `blender/flecks.py` | `fix_flecks.py` | on by default for new characters (Q-B1-5); off for Vera (F-B1-4) |
| 10 | Export | `blender/export.py` | the export block of each D+ script | GLB (parity) and the stored-once format (§9); material renamed `fit.export.material` |
| 11 | Runtime tuning | not in this PR | — | S26-b2 |
| 12 | Gates and review frames | `mwcast/gates.py`, `blender/render_bones.py` | §§7–8 of D+; `render_rig.py` | static gates here; runtime gates G-7…G-13 in S26-b2 |

`rebake_head.py` is **dropped** (step-26 §5.2 stage 9), with D+ §8.4 step 7 as the reason.

### 2.2 Blender stage invocation

Every Blender stage is one subprocess with an argument list (never a shell string):

```text
<blender> --background --factory-startup [<input.blend>] --python-exit-code 1
          --python tools/character_pipeline/blender/<stage>.py -- <params.json>
```

`params.json` is written by the driver into the run directory and holds every value the script uses; nothing comes
from the environment. A script writes `<stage>.blend` (where the next stage needs it) and `<stage>.json` (every number
it decided, the same numbers D+ printed), and prints them too. `--factory-startup` keeps the user's preferences out of
the result (R-B1-3).

### 2.3 Port rule

Each Blender script keeps the D+ code statement for statement, in the same order. A typed constant becomes a read of
`params.json`; an environment variable becomes a params key; a print stays and is also written to the result JSON.
Nothing else changes. Every deviation is listed by its statement in the script's README and in the B7 port review.

### 2.4 Method constants

Method constants are the D+ values that describe how a stage works, not what a character looks like. They stay in
the Blender scripts, each with its D+ line in a comment:

- `fit_bind.py`: pick-to-joint slab half-widths `rx 0.03/0.04/0.02`, `rz 0.02`; the `xmin` filters `0.2/0.3`; the toe
  offset `0.012`; the foot selector `|x − xa| < 0.06, z < 0.06` (`rig_meshy.py`).
- `weights_fingers.py` and `weights_pack.py`: the algorithm constants of `reweight_fingers.py` and `reweight_pack.py`:
  the distance floor `1e-4` and `1e-12`, the keep-threshold `1e-4`, the smoothing `factor 0.5` and `limit 4`, the
  pack smoothing zone margins `0.02`, `0.13` and `0.02` (`reweight_pack.py:66-67`), and the `ARMISH` name suffixes.
- `flecks.py`: the straddle test (`6.0` times the median density and `12.0` texels, `fix_flecks.py:76`), the texel
  slack `1.5`, and the luminance weights `0.2126`, `0.7152`, `0.0722`.
- `fit_bind.py` also: the weight-sum floor `1e-4` (unweighted vertices), the slab minimum of 5 vertices, and the
  midpoint of the elbow and the wrist when no elbow pick exists.
- `fit_bind.py` reads the CharMorph front surface from the mesh named by `cm_front_mesh`: `cm_vitruvian` in D+'s
  `body_g5.glb`; `Body` in `vitruvian.glb`, which measured the same hip front within 1.0e-7 m (F-B1-B7-1).
- The driver's `GAMEREADY_HANDOFF_DECIMALS = 4` (`mwcast/pipeline.py`, F-B1-B10-3): `fit_bind` receives stage 6's
  `scale` and `sole_raw` rounded to 4 decimals, as D+ handed them over (`gameready_mesh.py:45` printed them with
  `:.4f`; `rig_meshy.py:26` typed `0.9563` and `-0.9516`). `gameready.json` keeps the full values. With the full
  values every joint moves by about 2.6e-5 m, the pack core gains one vertex (2,551 against D+'s 2,550), and the heat
  weights differ from `i23d/rig/meshy_char.glb` by up to 0.18 on 317 vertices; with the rounded values they differ by 0.
- `export.py`: the `EXPORT_SETTINGS` dict of `A-B1-8` (`:259-262`), verbatim.

Any other number in a Blender script is a parameter, and a review question (B7) checks it.

## 3. Command line

`python3 tools/character_pipeline/cast.py <subcommand>`

| Subcommand | Does | Needs |
| --- | --- | --- |
| `gate <asset.glb> --fit <fit.yaml> [--json]` | G-1…G-6, G-14 on one export; exit 1 on any FAIL | standard library |
| `check-characters [--root <repo>]` | for every `presentation/*/3D/characters/cast/*/`: validates `fit.yaml` and `generation_log.yaml`, and where `character.yaml` exists runs `gate` on its asset; prints one line per directory and the count; exit 1 on any failure. A directory with records only prints `records only (no character.yaml)`. A directory with no `fit.yaml` that holds a casting `brief.yaml` (stage 1, before any generation) passes, printing `brief only (no fit.yaml yet)`, only when the brief is valid (`mwcast/brief.py`: `person`, `from`, `casting`, `sources`; `person` equal to the directory; `casting.world`, `profile`, `template_version` (an integer), `seed`, `attempt`; every `sources` key a top-level key) and no generation record (`generation_log.yaml`, `character.yaml`, `rederive_report.json`) is present; a directory with neither `fit.yaml` nor `brief.yaml` fails | standard library |
| `run --fit <fit.yaml> --download <dir> [--scratch <dir>] [--from <stage>] [--to <stage>] [--run-id <id>]` | stages 6–10 (and 12's frames) into `<scratch>/<character>/<run-id>/`; writes `run_manifest.json` | Blender 5.2.2 LTS |
| `compare <candidate.glb> <accepted.glb> [--json]` | the parity comparison of §7; exit 1 when outside a bound | standard library |
| `compare-texture <candidate.png> <accepted.png> [--alpha-iou]` | texel comparison of §7, or with `--alpha-iou` the mask comparison | tool venv |
| `mask --fit <fit.yaml> --reference <png> --out <png>` | stage 3 | tool venv |
| `meshy --fit <fit.yaml> --input <png> --scratch <dir> --cap <credits> [--dry-run]` | stage 4; `--dry-run` prints the request without image bytes and the credit projection, and calls nothing | standard library; the key in the environment for a live run |
| `identifiers <file> …` | AI-identifier inspection (port of `inspect_ids.py`) | standard library |
| `pose-sheet <asset.glb or .gltf> --out <dir> [--character-yaml <path>] [--label <name>] [--grip] [--project <dir>] [--plant-seat-gap <m>]` | the step-26 §6.4 pose sheet (§15): frames, `report.json`, `sheet.html`; exit 1 when any frame is flagged | Godot 4.7, windowed |
| `contact <asset.glb> [--outfit <outfit_manifest.json>] [--tolerances <pack file>]` | C-1 on a body at rest; with `--outfit`, C-2 on an assembled outfit (§18); exit 1 on any FAIL | the root uv environment (numpy, libigl, trimesh, python-fcl) |
| `ground --out <dir> [--only <id> …] [--write] [--keep-dumps] [--dump-pose]` | the ground and arm contact of every body the 3D client draws (§15.1, G-4w, G-9w, CC-11's readings); `--write` records the blocks CC-9, CC-10 and CC-11 re-judge; exit 1 when a body fails. Run as `uv run --locked python tools/character_pipeline/cast.py ground …` (§15.1, "The reproducing command") | Godot 4.7, headless; the root uv environment |
| `arm-bake --out <dir> [--only <id> …] [--batch N] [--write] [--keep-dumps] [--plant-arm-adduct <deg>]` | the standing arm-clearance table of every body the 3D client draws (§15.5, CC-15); `--write` copies the tables into the client; exit 1 on any unreached frame. Run as `uv run --locked python tools/character_pipeline/cast.py arm-bake …` | Godot 4.7, headless; the root uv environment |
| `seated-arms --out <dir> [--only <id> …] [--workers N] [--from-dump <dir>] [--write]` | how every body holds its arms beside a taken seat, and the pairs that still meet (§15.6, CC-16); `--write`, over all bodies only, copies both into the client. Run as `uv run --locked python tools/character_pipeline/cast.py seated-arms …` | Godot 4.7, headless; the root uv environment |
| `contact-items [--root <model library>] [--tolerances <pack file>]` | C-3 and C-4 over every prop of the library (§18); exit 1 on a failure that is not a recorded finding | the root uv environment |
| `contact-scene <dump dir> [--root <model library>] [--tolerances <pack file>]` | the drawn props of a props dump (every `props-*.json` under the directory) against their places' solids and support (§18); exit 1 on a failure that is not a recorded finding | the root uv environment |

**Scratch resolution:** `--scratch`, else the environment variable `MINEWORLD_CAST_SCRATCH`, else refusal naming both.
A scratch path inside the repository (the repository top level from `git rev-parse --show-toplevel` is a prefix of the
resolved path) is refused.

**Blender resolution:** `MINEWORLD_BLENDER`, else `blender` on `PATH`, else `/Applications/Blender.app/Contents/MacOS/Blender`
on macOS. The first line of `<blender> --version` must be exactly `Blender 5.2.2 LTS` (`BLENDER_PIN` in `standard.py`).
Otherwise the run is refused, unless `--allow-blender "<first line>"` is given. That flag is recorded in
`run_manifest.json`, and the run becomes a **new parity baseline**, never evidence of reproduction.

## 4. `fit.yaml`

`fit.yaml` is written in the JSON-compatible subset of YAML and parsed with `json`, like `ARC-46`'s files. Unknown keys
are refused naming the key path (e.g. `fit.yaml: weights.pack_panels.x_out: expected a number`). Every number is a JSON
number. `_why` strings are allowed where this section shows them.

### 4.1 Schema and defaults

The defaults are Vera's values. An **override** is any value that differs from its default. `check-characters` prints the
override count. More than three overrides is a finding (step-26 §5.3). Hand-supplied landmark picks and the per-character
`source` block are not overrides.

| Key | Type and range | Default (Vera) | D+ origin |
| --- | --- | --- | --- |
| `format` | `1` | 1 | — |
| `character` | slug, lower-case, `[a-z0-9-]+` | — (required) | — |
| `stature_m` | number, metres, > 0 | 1.767 | the accepted record (G-6, G-4); the realistic range is step-26 §7.2's, applied by S26-cast |
| `accessories` | list of `"backpack"` or empty | `["backpack"]` | `rig_meshy.py` pack-core path |
| `source.meshy_task` | UUID form | `01a1155c-dafe-70bc-9279-9cef9a35856b` | D+ §3 |
| `source.download_file` | file name | `model_glb.glb` | `meshy_i23d.py:83-94` |
| `source.download_sha256` | 64 hex | `3de801cdb7dcf34d21ee45758982319096bd62f3a111ab354c46fb2eeb586ef7` | the download's bytes |
| `source.input_sha256` | 64 hex | `fc749a474dcb5b7c1ee1b45e601b2bb0aa8c38e6016811d67c5813d0a68b05fd` | the input image's bytes |
| `source.reference.path`, `.sha256`, `.generator` | repository path, 64 hex, string | `presentation/mineworld-default/3D/references/04_character_closeup.png`; `5b0c8f0b818a9ca7555515e7374f2ec40770a09bc990f8c568b6dc913e41a3a1` | `references/PROVENANCE.md §1` |
| `mask.session` | `"birefnet-portrait"` | same | `prep_inputs.py` |
| `mask.crop_box` | `[x0, y0, x1, y1]` integers, or absent for automatic | `[230, 40, 860, 1086]` | `prep_inputs.py:42-47` |
| `mask.fg_ratio` | number, 0 < x ≤ 1 | 0.85 | `prep_inputs.py` |
| `mask.size_px` | integer | 1024 | `prep_inputs.py` |
| `mask.alpha_threshold` | integer 0..255 | 16 | `prep_inputs.py` |
| `gameready.target_triangles` | integer | 95000 | D+ §5.2 |
| `gameready.eye_z_raw`, `centre_band_z_raw`, `centre_band_half_raw` | numbers | 0.779, 0.05, 0.03 | `gameready_mesh.py` |
| `gameready.sole_z_m` | number | −0.0177 | `gameready_mesh.py` |
| `gameready.eye_from_sole_m` | number | 1.655 | `gameready_mesh.py` |
| `gameready.weld_m` | number ≥ 0 | 1e-06 | `gameready_mesh.py` |
| `gameready.bake.size_px`, `samples`, `margin_px` | integers | 2048, 1, 8 | `gameready_mesh.py` |
| `gameready.bake.extrusion_m`, `ray_m` | numbers | 0.015, 0.04 | `gameready_mesh.py` |
| `gameready.bake.device` | `"auto"`, `"metal"`, `"cuda"`, `"optix"`, `"hip"` or `"cpu"` | `"auto"` | §5.13 |
| `fit.rig_source` | repository path | `clients/3d-spike/assets/characters/vitruvian/vitruvian.glb` | `rig_meshy.py` |
| `fit.charmorph_body` | repository path to the CharMorph body export whose mesh `cm_vitruvian` gives the front surface at the hips and the head top (F-B1-B10-2) | `tools/character_pipeline/rig_source/body_g5.glb` (CC0; `rig_source/PROVENANCE.txt`) | D+ `rig_meshy.py:99-100` |
| `fit.charmorph_landmarks_z` | list of 7 numbers | `[-0.0177, 0.083, 0.51, 0.947, 1.401, 1.531, 1.637]` | `rig_meshy.py` |
| `fit.picks` | object: `frame` (`"dplus-v1"`), `view_px` (1024), `px_per_raw_unit` (512), and the 2D picks `r_shoulder` … `eye` as `[x, y]` integers | Vera's picks | D+ §8.2 |
| `fit.depth` | `"dplus"` or `"midspan"` (optional) | `"dplus"` | S26-c, F-S26c-2 (§17) |
| `weights.head_rigid.above_chin_m`, `half_width_m` | numbers | 0.01, 0.16 | `reweight` head block |
| `weights.pack_core.behind_spine1_m`, `above_hips_m`, `above_spine2_m`, `half_width_m` | numbers | 0.075, 0.02, 0.10, 0.12 | `rig_meshy.py` pack core |
| `weights.smooth.factor`, `repeat`, `limit` | number, integers | 0.5, 4, 4 | `rig_meshy.py` |
| `weights.fingers.hand_share_min`, `power`, `keep` | numbers | 0.95, 6, 2 | `reweight_fingers.py` |
| `weights.pack_panels.x_in`, `x_out`, `sleeve_share_max` | numbers | 0.12, 0.21, 0.5 | `reweight_pack.py` |
| `weights.pack_panels.arm_zero`, `smooth` | booleans | true, true | `reweight_pack.py` |
| `weights.pack_panels.smooth_repeat` | integer | 8 | `reweight_pack.py` |
| `flecks.enabled` | boolean | **true** (default for new characters, Q-B1-5); Vera sets `false` | D+ §8.4 step 8: the reviewed bake was committed without the repair (F-B1-4) |
| `flecks.z_min_m`, `dark`, `lighter` | numbers | 1.65, 0.30, 0.12 | `fix_flecks.py` |
| `export.material` | string | `"MW_Cast"` | step-26 §4.5 |

Vera's `fit.yaml` therefore has exactly one override, `flecks.enabled: false`, and `check-characters` reports
`["flecks.enabled"]` for her.

### 4.2 Per-character method constants are not overrides

The keys `character`, `stature_m`, `accessories`, every key under `source`, and the `fit.picks` object describe the
character, and they are not counted (`OVERRIDE_EXEMPT` in `records.py`). Changing a method constant in §2.4 is a
code change under `ARC-94`, not a `fit.yaml` edit.

## 5. `generation_log.yaml`

One entry per Meshy run:

| Key | Type | Meaning |
| --- | --- | --- |
| `run` | string | run label |
| `task_id` | string | the Meshy task id; `task_id_complete: false` where D+ kept only a prefix |
| `params` | object | `remesh` and `raw` as D+ §3 recorded them |
| `credits` | integer | credits the run consumed |
| `verdict` | `rejected` or `kept` | the raw gate verdict (D+ §3) |
| `reason` | string | D+ §3's sentence |
| `date` | ISO date | the day of the verdict |

Vera's log has three runs (`01a11555-…`, `01a11559-…`, `01a1155c-dafe-70bc-9279-9cef9a35856b`; the first two marked
`task_id_complete: false`), 30 credits each, verdicts `rejected`, `rejected`, `kept`, dated 2026-10-07. Totals: 3 runs,
90 credits, 1 kept.

## 6. Gates G-1 … G-6 and G-14

Each gate returns `GateResult(gate, verdict, looked_at, reasons)`, with `verdict ∈ {PASS, FAIL}`. A gate that cannot look
reports FAIL with the reason (for example G-4(b) without a run directory). No gate takes a bound as an argument.

| Gate | Check | Bound (`standard.py`) and source |
| --- | --- | --- |
| G-1 | triangle count of the one skinned mesh ≤ `MAX_TRIANGLES`; exactly one skinned mesh | `100_000` (D+ §5.2) |
| G-2 | exactly one material, named `MATERIAL`; it has a `baseColorTexture` and no normal, occlusion, emissive or metallic-roughness texture; one primitive | `"MW_Cast"` (step-26 §4.5, G-2) |
| G-3 | base-colour image `TEXTURE_PX × TEXTURE_PX`, 8-bit RGB or RGBA; when a Godot `.import` beside it exists, `mipmaps/generate=true`; the compression mode is printed, not judged (Q-S26-5 is S26-f's) | `2048` (D+ §5.2) |
| G-4 | (a) soles: min glTF `y` within `SOLE_TOL_M` of `SOLE_Z_M`; (b) sole-to-eye: the eye height (the `eye` pick through stage 6's transform, `gameready.json`) minus the sole, within `EYE_TOL_M` of `stature_m × EYE_RATIO` | `-0.0177`, `0.005`, `0.9366`, `0.010` (step-26 G-4) |
| G-5 | the 52 joint names and their parent relation equal the reference skeleton read from `vitruvian.glb`; one `JOINTS_0`/`WEIGHTS_0` set and no `_1`; each vertex's weight sum within `WEIGHT_SUM_TOL` of 1; 0 vertices below `UNWEIGHTED_SUM`. Rolls are checked from `dump_rig.json` when a run directory is given, within `ROLL_TOL_RAD` of the reference. Each hand mesh's palm lies within `PALM_BIND_TOL_DEG` of its joints' palm about the forearm (§15.2; PR S26-c-pose) | `1e-3`, `1e-4`, `1e-4`, 15° |
| G-6 | (a) Winter: upper arm, forearm, thigh and shank on both sides, each `|joint→joint| / stature_m` within ±`WINTER_TOL` of Winter's ratio; (b) for the 18 trunk and limb joints (Hips, Spine, Spine1, Spine2, Neck, Head, and per side Arm, ForeArm, Hand, UpLeg, Leg, Foot) the joint lies inside the body: on a ray cast along the depth axis through it (the mesh vertices in a slab of ±`SLAB_HALF_M` at the joint's height whose x is within `DEPTH_RAY_HALF_M` of the joint's), the joint lies between the back-most and the front-most vertex, margin ≥ 0; a ray that meets no surface fails. Nothing is clipped by distance (R-B1-G6, 2026-10-14: the B3 rule clipped to 150 mm horizontally and read joints inside a fused body-and-pack shell as outside, F-B1-B3-1). Margins are printed per joint | `{upper_arm 0.186, forearm 0.146, thigh 0.245, shank 0.246}`, `0.12` (Winter, step-26 G-6); `0.010`; `0.03` (D+'s front-surface probe, `rig_meshy.py:57`) |
| G-14 | `scenes[0].extras.mineworld_provenance` has `source_type == "generated"`, `ai_generated` true, a non-empty `generator`, `meshy_task` in UUID form, `references` (each `{path, sha256}` with 64 hex, matching the file's SHA-256 when the path exists in the repository), `reference_generator`, `postprocess`, `pipeline` (`{version, fit_sha256, blender}`); no string in the provenance matches the key patterns of `scripts/check_secrets.py` | `ARC-9`, `DEP-8`, D+ §4 |

**Winter's figures.** Source: D. A. Winter, *Biomechanics and Motor Control of Human Movement*, 4th ed., Wiley 2009,
Fig. 4.1 (segment lengths as a fraction of height H). **Status in B1 (2026-10-14): INCONCLUSIVE.** The edition's figure
could not be read from the fetcher (the open pages checked returned 403 or nothing usable). The numbers are taken from
step-26 G-6 as the frozen gate, and they are not contradicted by anything read. The primary session re-checks against the
book before S26-b2 relies on G-6(a).

**Runtime gates.** G-7…G-13 (A_TPose, stride, sweep, headtrace, sit) belong to S26-b2 (step-26 §12). Until then a
character's runtime gates are recorded "by parity" with the operator-accepted asset when the parity comparison passes,
and never as PASS.

## 7. Parity comparison (`compare`, `compare-texture`)

Bounds are fixed before any run and are literals in `standard.py`:

| Quantity | Rule | Bound |
| --- | --- | --- |
| Triangles, vertex count, joint count | equal | — |
| Joint names | equal sets | — |
| Joint world position (from the inverse bind matrices), per joint | Euclidean distance | `PARITY_JOINT_M = 0.001` |
| Vertex position, by index | max absolute component difference | `PARITY_POSITION_M = 1e-05` |
| UV, by index | max absolute difference | `PARITY_UV = 1e-06` |
| Weights, by vertex index and joint name | max absolute difference over every (vertex, joint) | `PARITY_WEIGHT = 0.005` |
| Material name | reported, not compared | — |
| Provenance | reported, not compared | — |
| Base colour texels (`compare-texture`, same bake device only) | share of texels whose every channel differs by ≤ 2/255 | `PARITY_TEXEL_SHARE = 0.999` |

`compare` prints the counts it compared and the worst joint, vertex and weight with their indices, before its verdict.
If vertex counts agree but positions disagree at index 0, the verdict is FAIL with the message `vertex order differs`.
The comparison never re-matches vertices by search.

`compare-texture --alpha-iou` compares masks: alpha IoU at alpha > 127, and RGB mean absolute difference over the union
foreground (the stage 3 acceptance, AB1-13).

## 8. Provenance (stage 10)

Stage 10 writes this block into `scenes[0].extras`:

```json
"mineworld_provenance": {
  "source_type": "generated", "ai_generated": true,
  "generator": "Meshy image-to-3D, ai_model <from request.json>, pose_mode <from request.json>, paid plan",
  "meshy_task": "<from fit.source.meshy_task>",
  "references": [ { "path": "<fit.source.reference.path>", "sha256": "<…>" } ],
  "reference_generator": "<fit.source.reference.generator>",
  "input_sha256": "<fit.source.input_sha256>",
  "postprocess": "scaled to stature; welded; decimated to <n> triangles; base colour re-baked; fitted on the CharMorph 52-joint skeleton; heat weights with head, pack and finger fixes",
  "pipeline": { "version": "mwcast-1", "fit_sha256": "<sha256 of fit.yaml bytes>", "blender": "Blender 5.2.2 LTS" }
}
```

The Meshy model and pose mode come from the download's `request.json` (`params.ai_model`, `params.pose_mode`), read from
the scratch run directory. The export never copies `task.json`. Meshy's identifiers are kept: Terms §2.4 forbids
removing them, so the pipeline never strips a metadata chunk from the download.

## 9. The export format: stored once

`export.py` writes two outputs from the same `.blend`:

1. `<id>.glb`: embedded PNG, the D+ export settings, for the parity comparison with `meshy_d.glb`.
2. `<id>.gltf` with `<id>.bin` and `<id>_base_color.png`: Blender's `GLTF_SEPARATE`. The glTF exporter names a separate
   image after the basename of the image's file path, not after the datablock, so `export.py` packs the base-colour
   image (the packed bytes are written unchanged) and sets its path to `//<id>_base_color.png` before this export. The
   driver checks the result after stage 10 (`check_stored_once`): the `.gltf`'s only image URI is `<id>_base_color.png`
   and the file exists; otherwise the run stops.

**Decision (recorded in B10):** the decision rule is fixed here. Godot 4.7.2 headless, in a scratch project under
`S/godot-check/` (never in `clients/3d-spike`), imports the three files, `vitruvian_bonemap.tres`,
`godot/character.gltf.import` (renamed `<id>.gltf.import`) and `godot/inspect_import.gd`. The script prints the material's
albedo texture `resource_path`, the surface count, the bone count with the first three bone names, and the project files
with `base_color` in their name.

- **GLTF_SEPARATE is the stored-once format** if: the albedo path is `res://<id>_base_color.png`; one surface; 52 bones
  with `Hips` present; and no project file other than `<id>_base_color.png` and its `.import` holds the base colour.
- Otherwise the result is recorded and the question returns to the primary session. The fallback (GLB with
  `gltf/embedded_image_handling=3`) moves the texture's import policy out of a per-PNG `.import`, which touches Q-S26-5, so
  it is not chosen autonomously.

**§14 (stored-once outcome):** decided in B10 (run `r3`, 2026-10-14) and recorded in `rederive_report.json`.
**GLTF_SEPARATE is the stored-once format.** Godot 4.7.2 printed `surfaces=1`, `material=MW_Cast`,
`albedo=res://vera-lindgren_base_color.png`, `bones=52 first=["Hips", "LeftUpperLeg", "LeftLowerLeg"]`, and the only
project files holding the base colour were `res://vera-lindgren_base_color.png` and its `.import`. (The first run, `r1`,
before the export named the image's path, printed `albedo=res://base_color.png`.)

## 10. Scratch, and what is never committed

- Per run, the unmodified Meshy download, `request.json` and `task.json` live in the scratch root and are never committed
  or modified (I-B1-4, step-26 §5.1). Scratch roots are outside the repository (I-B1-5).
- Never committed: GLB, PNG, `.blend`, `.bin`, Meshy downloads, `request.json`, `task.json`, Blender or Godot outputs.
  The only committed records for a character are `fit.yaml`, `generation_log.yaml` and the re-derivation report.
- Committed binaries for the protagonist are the operator-accepted assets already in the repository
  (`clients/3d-spike/assets/characters/meshy_d/`). This PR changes none of them (I-B1-7).

## 11. Blender

- Pin: `Blender 5.2.2 LTS` (`BLENDER_PIN`). Checked at each run start (§3).
- Every stage runs with `--factory-startup`.
- The bake device is `auto`: Metal, then CUDA/OptiX/HIP, then CPU. The device actually used is recorded in
  `gameready.json` and in the run manifest. The texture parity bound (§7) applies within one device only.
- Scripts are GPL-2.0-or-later, in `blender/`, with `LICENSE` byte-identical to `clients/3d-spike/tools/blender/LICENSE`.
  The driver never imports them; it only runs them as subprocesses (I-B1-8).
- A change under `blender/` re-runs the local real-lifecycle Gate (B10 procedure) on macOS. This is a standing review
  question for every PR that edits `blender/`.

## 12. Platforms

The driver and the gates are standard-library Python 3.12 (`pathlib`, subprocess argument lists, binary reads for
GLB and PNG, UTF-8 reads for records). They are tested on Linux, macOS and Windows in CI. The Blender stages run
wherever Blender 5.2.2 runs. The local Gate of this PR runs on macOS. A Linux or Windows re-derivation is a new parity
baseline, recorded with its device and `--allow-blender`, and is not part of this PR's acceptance.

Mask and texel comparison use the tool venv (`tools/character_pipeline/requirements.txt`), which CI never installs.

Exception (S36-P1): the contact checks (§18) need numpy, libigl, trimesh and python-fcl. They are pinned in the root
dev dependency group, which CI installs (`uv sync --locked`), and in `requirements.txt` for the tool venv. Every other
subcommand stays standard-library: `cli.py` imports the contact gates only inside `contact`, `contact-items` and
`contact-scene`.

## 13. Origin of the code

Every ported D+ script, with its SHA-256 at B1 (`shasum -a 256`, in the operator's local D+ workspace, outside the repository):

| D+ script | Lines | SHA-256 | Port |
| --- | --- | --- | --- |
| `meshy_i23d.py` | 101 | `c20a978009f9f9796aea72ea21b27638b12c4d2556cc44fd5369c037909d393f` | `mwcast/meshy.py` |
| `prep_inputs.py` | 64 | `dbe8df01745b027fdd276b86175e6d3141fb70060f53e29f9ca07a153f02a9c0` | `mwcast/mask.py` |
| `gameready_mesh.py` | 157 | `24ae6453d8a447762679b351532fca0492ed2739cfcd3a0df342963e1b4ccb18` | `blender/gameready.py` |
| `rig_meshy.py` | 264 | `fd1756f69ade4c1d30ecda1efb1af287b1efa0153db5f13022069fa2b84111e2` | `blender/fit_bind.py` |
| `reweight_fingers.py` | 75 | `fdd0e08923dc61d7d809d3fc50a5039bd2ffc8234fd7aa9118ad447cc0ceed2f` | `blender/weights_fingers.py` |
| `reweight_pack.py` | 91 | `6b3f3a03b6aea3dcbcec403c30e3661dd643d074993cb8e12ce8a55e30b1ad20` | `blender/weights_pack.py` |
| `fix_flecks.py` | 107 | `f49c82bb97701b6ed82143bbd77539b92df383970eec02056a13a318f9b9311c` | `blender/flecks.py` |
| `render_ortho.py` | 63 | `27b4b08410a64766dc5e113499b384af12ed7d9d61b38a8573917310f1be2352` | `blender/render_ortho.py` |
| `render_rig.py` | 74 | `6dc3bef3910ebdae458b506f904cf8226766b6abcc6d3f31f40ed53689106c29` | `blender/render_bones.py` |
| `dump_bones.py` | 25 | `4bf2076521b8bcef607ae444a51051d7bea1038d892a856b1354f91cf66f14f3` | `blender/dump_rig.py` |
| `inspect_ids.py` | 55 | `849bf6d306e622ccc27c9e71808317e9e2a83730dbc9f632b7888f31fcab1623` | `mwcast/identifiers.py` |
| `rebake_head.py` | 143 | `355aecffb6f2a9901490c9f57137d12d4d85f9b572532de6e2029c895e4dfa84` | **dropped** (§2.1) |

## 14. Fixed numbers in this PR

Vera's download (`out/meshy/apose_v3/model_glb.glb`) has SHA-256 `3de801cdb7dcf34d21ee45758982319096bd62f3a111ab354c46fb2eeb586ef7`,
which matches `fit.source.download_sha256`. Her `request.json` has SHA-256 `c002a274d7ea6251df5eaabd8daf5902b2585a343f3b509a0370af8893573bbf`
and her `task.json` `6583a7698d517d293214cba7315a1b15a938d4a048cb433da850dde57b2703b5`.

## 15. The pose sheet (`pose-sheet`)

Step-26 §6.4 (operator, 2026-10-15) asks for every finished character in several poses, seated on a chair included,
rendered by a scripted, deterministic probe, with clipping flagged red and never hidden. `pose-sheet` is that probe. It
is tooling under §1: it reads one export and writes outside the repository.

**Command.** One per character, holding one machine slot for both Godot runs (R-LOAD-1):

```text
with-slot.sh python3 tools/character_pipeline/cast.py pose-sheet <export.glb|export.gltf> --out <dir> \
    [--character-yaml <character.yaml>] [--label <name>]
```

`--grip` holds the protagonist's strap grip (solved for her body only, `human.gd` `GRIP_*_D`); a cast character is
rendered with `Posture.natural_stance()`. `--plant-seat-gap <m>` raises the seated body by `m` metres after it settles
(acceptance X-26); `pose_sheet.gd` also takes `--plant-arm-into-torso` (the right arm forced through the trunk) and
`--debug`. Godot is `MINEWORLD_GODOT`, else `godot` on `PATH`.

**What runs.** `mwcast/pose_sheet.py` builds a scratch Godot project (default `<out>/.project`), never touching
`clients/3d-spike`: it copies the client's `human.gd`, `posture.gd`, the hair shader, the protagonist (`meshy_d`), the
Quaternius clip library and its bone map, the CharMorph bone map and textures, the café's `dining_chair_02` and
`round_wooden_table_02` (`cafe_interior.gd` `_loose_seating`), and the slice's HDRI; it copies the export to
`cast/subject.<ext>` with the protagonist's import settings (the same bone map and rest fixer), the skeleton path taken
from the export's armature node. It runs `godot --headless --import` (log: `<out>/import.log`), then
`godot --fixed-fps 30 --disable-vsync --script res://pose_sheet.gd` windowed (a headless Godot renders nothing). The
frames render off-screen in a 1000 × 1250 `SubViewport` (MSAA 4×, no TAA), so the window's size and the display do not
change them.

**The body.** The subject is built by `Human.build` on the `REFERENCE` slot (scale 1: an export is at its own stature),
so the clips, the `Stand` loop, the `Sit` clip and the retarget are the client's. A `MW_Cast` surface gets the same
surface response `human.gd` gives `MW_Meshy`. Blinking is held open and the reference body's head low-pass is set to 0
(its converged value at a steady gait), because `posture.gd` times that filter with the wall clock.

**The light.** The slice's: the `qwantani_puresky_2k` sky at 0.80, AgX at exposure 1.06, SSAO, the warm sun at
elevation −19.3°, azimuth −48°, energy 4.4, and the cool fill (`slice_main.gd`). The subject faces 25° round from the
sun's azimuth. The floor is a neutral grey plane.

**Frames** (`frames/<id>.png`):

| Id | Step-26 row | Pose and framing |
| --- | --- | --- |
| `P-1_front`, `P-1_three-quarter`, `P-1_side`, `P-1_rear` | P-1 | the `Stand` loop 1 s in; full body from 0°, 35°, 90°, 180°, fov 30°, distance from the skinned stature so nothing crops |
| `P-8_face` | P-8 | the same stand; the camera 2.5 m from the eyes, 8° off the front, fov 13.7° |
| `P-8_neck-side` | P-8 (CC-13 neck review, 2026-12-08) | the same stand; the head and neck in profile (90° from the front), 2.5 m from a point 20 mm above the Head joint, fov 13.7° |
| `P-9_hand-left`, `P-9_hand-right` | P-9 (operator hand review, 2026-11-29) | the same stand; each hand from 0.55 m, between the front and that side, aimed at the middle of the hand (wrist to the middle finger's second joint), a 0.26 m field |
| `P-1_lineup-with-vera` | P-1, §6.3 | the subject and the protagonist side by side, front, same light (the quality-tier control) |
| `P-6_two-shot-with-vera` | P-6 | facing the protagonist at 1.1 m, three-quarter on the subject; idle (no gesture clip exists yet) |
| `P-2_walk-contact`, `P-2_walk-passing` | P-2 | `Walk` at its clip speed on a treadmill; side; the frames of largest and smallest foot separation in one cycle, taken one cycle later |
| `P-3_jog-contact` | P-3 | `Jog_Fwd`, likewise, the contact frame |
| `P-4_seated-three-quarter`, `P-4_seated-side` | P-4, G-13 | on the café chair at its table, hands on the table; three-quarter and side |

**The seated pose.** The `Sit` clip's trunk reclines, its feet hang, and its hands lie by the thighs, so the sheet
layers a solved `Posture` (rest-relative, `posture.gd`'s convention) after it: the pelvis turned so the trunk leans 10°
forward of vertical; each leg so its ankle rests on the floor below the knee, the thigh about level; each arm so the wrist
lies on the table top 5 cm in from its near edge. The solves are grid searches with coordinate descent, so they are
deterministic. The table's pedestal would take the shins at the café's 0.66 m, so the chair stands until the base is
0.58 m ahead of the seat's middle (0.81 m for this table). The seat top (0.454 m) and the table top (0.746 m) are
measured from the assets' vertices. The body is then settled on its own seat surface: from the protagonist's
hips-over-seat height, three corrections move the hips until the lowest buttock-or-thigh vertex over the seat touches it,
the pose re-solved each time.

**Checks** (per frame, on the subject only, from CPU-skinned vertices: Σ w · pose · bind, with the poses read in
`Skeleton3D.skeleton_updated` so the SkeletonModifier3D results are included):

- **Arm vs torso (G-9w; S36-P2 replaced G-9's slab test).** Godot writes every captured frame's skinned vertices to
  `<out>/dumps/capture.mwcf` (§15.1's MWCF format, `--dump-frames`); after the run `mwcast/pose_sheet.py` `judge`
  decides each frame in Python (`mwcast/gait.py` `limb_frames`) and rewrites `report.json`'s `checks.torso_clip`
  and the frame's `pass`. The trunk band is every face whose three vertices are trunk-dominant (Spine, Chest or
  UpperChest) with a limb weight share ≤ 0.25 (`contact_gates.py` `trunk_shell`), over every mesh; C-1 builds the same
  band (one torso definition, PR S36-CC10). P1's first, pure-trunk band (share ≤ 0.05) is open at the flanks, so an
  arm forced through the flank read 0 mm; adding the Hips, the Neck
  or the shoulders wraps the hem and the deltoid round a hanging arm and reads it 40–50 mm "inside". The dump's faces
  wind counter-clockwise (glTF's order); Godot stores them clockwise, and read that way a closed body has a winding
  number of −1 inside. The query vertices are C-1's (`contact_gates.py`
  `limb_queries`): a hand, forearm (sleeve), distal-half upper-arm, distal thigh or lower-leg vertex (dominant bone of
  that limb, trunk share ≤ 0.05, within 0.08–0.12 m of the limb's bone segment, between the Spine joint and 5 cm below
  the Neck). A query vertex whose generalized winding number against the band exceeds 0.5 is inside, and its distance
  to the band is its depth; a limb deeper than `self.limb_in_trunk`, or a hand deeper than `self.hand_in_trunk`
  (`contact_tolerances.json`, 5 mm each), fails. In outfit mode a limb is asked about on its outermost covering layer
  only (F-S32p-6). The winding number reads an open or layered shell correctly, where the slab outline did not. The
  share and segment filters exist because a fused generated mesh blends trunk and arm where they meet: without them the
  protagonist's hanging arm read 60 mm "inside" her hoodie. A missing dump or library fails the check "cannot look".
- **Seat contact (G-13), P-4 only.** After settling, the lowest buttock-or-thigh vertex over the seat panel (from 10 cm
  behind the Hips joint forward, so a pack against the chair's back is not counted) must be within **±20 mm** of the
  seat top, and the body's settled hips-over-seat height within 20 mm of the protagonist's 0.250 m
  (`protagonist_rule_error_mm`: how far it would float or sink where one shared rule seats every body).
- `hands_above_table_mm` is reported, not judged.

A failing frame is still written and listed first-class in the sheet: the HTML card is red for any failing check, and
the PNG has a 14 px red border for the check Godot decides (G-13). In outfit mode W-4w (S36-P3, §17) is
Python's, from the dumps, and fills each frame's `checks.poke_through`. `report.json` holds
every frame's checks, the Godot version and the GPU, and notes (the clip periods and chosen frames, the furniture's
measured heights, the solves' residuals, every plant).

**Determinism (X-27).** Every pose is reached by counting frames under `--fixed-fps`; nothing reads the wall clock.
Two runs at the same commit on the same machine (Apple M5, Metal, Godot 4.7.2) wrote byte-identical `report.json` and
byte-identical P-1, P-2, P-3, P-6 and P-8 frames. The two P-4 frames differed in 13 and 24 pixels by 1/255 each, in
small patches; the poses and the checks were identical (waiting 45 frames after the chair and the table appear, for
their pipelines to compile, did not remove it). Another GPU or driver renders different bytes.

**The window must stay drawable.** The sheet waits for each drawn frame; on macOS a Godot window that is hidden,
minimised or on another desktop stops drawing, and two concurrent runs once stalled that way. The render runs
`--always-on-top`, and the driver stops Godot after 600 s (import: 900 s) with that explanation.

**Validated (2026-10-15).** The protagonist (`meshy_d.glb`, `--grip`) and the pipeline's re-derivation of her
(`vera-lindgren.gltf`, run `r3`): 11 frames, none flagged. The CharMorph town body (`vitruvian.glb`) renders, and is
flagged: its garments are separate layered meshes (a tee sleeve under a hoodie sleeve is "inside" the outer layer), so
the torso check does not apply to it, and its settled hips sit 55 mm under the protagonist's. Cast exports are one fused
mesh (G-1), which is what the check is for. Plants: `--plant-arm-into-torso` flagged every frame (210 mm);
`--plant-seat-gap 0.05` flagged both P-4 frames (+50.0 mm).

**Known limits.** P-5 (bench or stool) and P-7 (reaching over the counter) are not rendered. The two-shot has no
gesture. The pose sheet never judges identity or quality; the scorecard (step-26 §6.2) does, beside the protagonist.
The tool does not check the pack against the chair's back.

**Finding for the client (not changed here).** `human.gd` `sit(seat_y)` places the `Hips` joint itself at `seat_y`. In
its own `Sit` pose that leaves the protagonist's lowest buttock vertex 127 mm under the seat surface; in the sheet's
upright table pose the body rests on the seat with the `Hips` joint 0.250 m above it.

### 15.1 The ground contact (`ground`, G-4w, G-9w, CC-9)

Authority: PR S26-c-ground (`.structured-coding/plans/mvp0/pr-s26c-ground.md`), extended in place by PR S36-P2
(`.structured-coding/plans/mvp1/pr-s36-p2-gait-contact.md`). Every body the 3D client draws must stand, walk and jog
on the floor, with each foot down where the gait plants it, and with no arm in the trunk while it walks or jogs.

**Who decides.** Godot skins; Python decides (I-S36-3). `pose_sheet.gd --ground-only --dump-frames <dir>` builds each
body as the client does, visits its frames and writes what it skinned to `<dir>/<id>.mwcf`. `mwcast/gait.py` judges
the dump. Every bound is a key of `tools/character_pipeline/contact_tolerances.json` (I-S36-2); no bound literal is
in `pose_sheet.gd`, `ground.py` or `check_cast.py`.

**Frames.** `rest:0` (the rest pose, with the scene's sole lift); `stand:0…377` (every frame of the `Stand` loop);
`walk:0…` and `jog:0…` (every frame of one `Walk` and one `Jog_Fwd` cycle at the body's own clip speed, after one
cycle to settle, at 30 fps). Rest, every walk and jog frame and every 3rd Stand frame (PR S36-CC10, Q-CC10-2) carry every vertex; the other
Stand frames carry the ground set only.

**The dump (MWCF v1, little-endian).**

```text
header   "MWCF" u32 version=1  u32 vertex_count  u32 face_count  u32 bone_count  u32 frame_count
bones    bone_count × (u16 length, UTF-8 name)                       — the skeleton's bone names
faces    face_count × 3 × u32                                         — global vertex indices, all meshes
labels   vertex_count × (u16 dominant bone, f32 trunk share, f32 limb share,
                         u16 mesh index, i16 region index, u8 under flag, u8 layer)
meshes   u16 count, count × (u16 length, UTF-8 name)
ground   u32 ground_count, ground_count × u32 vertex index            — the ground set
frames   frame_count × (u16 tag length, UTF-8 tag "walk:12", f32 floor_y, f32 speed_mps,
                        f32 fwd_x, f32 fwd_z, bone_count × 3 × f32 bone origins,
                        u8 full, full ? vertex_count × 3 × f32 : ground_count × 3 × f32)
```

The vertices are `_skin_cache`'s, in its order (every visible skinned mesh, and an outfit's uncut shells `BodyCheck` and `PartCheck_<id>`, S36-P3b), world space,
metres, y up. The floor of a frame is `y = floor_y` (the body's `global_position.y`). The ground set is the drawn
vertices within 0.30 m of the lowest drawn rest vertex (the feet and the shins). The ground section comes before the
frames, not after them as the design first drew it, because a ground-only frame cannot be sized until the set's
length is known. `mwcast/frames.py` `read` refuses a bad magic, a bad version, a truncated file, trailing bytes and
any index out of range, by name. A cast body's dump is about 45 MB; it lives in scratch and is deleted once read
(`--keep-dumps` keeps it).

**G-4w (per foot, per frame).** The **foot set** of a side is the ground-set vertices whose dominant bone is that
side's `Foot` or `Toes`; the **shin set**, `LowerLeg`. The foot height in a frame is the lowest foot-set point minus
`floor_y`. A foot is **planted** in frame *k* (G-8's rule, on the treadmill: the body stays put while the floor would
move backward at the gait speed `v`) when its contact point drifts against that floor by at most 0.25 v. The contact
point is the foot set's lowest vertex in frame *k*; its velocity is a central difference of that same vertex over the
cyclic frames × 30 fps; the drift `|vel + v·fwd|` counts forward, sideways and vertical slip. Standing, every frame is
planted. A planted run shorter than 3 consecutive frames (0.1 s; a walking stance lasts about 0.6 s) is not a stance:
a swinging foot whose contact point passes the floor's speed for a frame or two is not standing on it. (The `Foot`
bone's own speed does not mark stance: the ankle rolls over the foot at 0.6–0.7 v in stance, and a foot lifting off
passes −v in the air.)
G-4w fails when, for any foot and any frame:

| Reading | Bound key | Bound |
| --- | --- | --- |
| foot height below the floor (rest, Stand, Walk, Jog) | `floor.sink.foot` | 5 mm |
| shin set below the floor | `floor.sink.shin` | 5 mm |
| a planted foot above the floor | `floor.float.planted` | 10 mm |
| a walk frame's lowest point above the floor; the Stand loop's lowest point; each foot's lowest point over the jog | `floor.float.walk_frame` | 20 mm |

The last row is S26-c-ground's rule, kept. G-8's contact share (`planted_share`) is reported, not judged. A failure
names the foot, the clip, the frames and the key, for example "G-4w right foot, walk frames 18–24, planted, float
12.0 mm (bound 10 mm, floor.float.planted)".

**G-9w on rest, the stand and the gait (PR S36-CC10).** One rule on every full frame of every clip (I-CC10-1): the
arm groups (hand, forearm, distal upper arm; `arm_queries`, from 5 cm above the higher knee joint to 5 cm below the
Neck) against the **body core** (`core_shell`: the trunk band, plus the faces whose vertices are dominated by the Hips
or an upper leg; a carried pack counts, Q-CC10-3; both of the protagonist's arms are tested, Q-CC10-4), and the leg
groups against the trunk band as before. An arm vertex is inside the core when its generalized winding number exceeds
0.5 **and** libigl's pseudonormal sign (`igl.signed_distance`, the closest feature's angle-weighted normal) agrees:
on an open or layered surface the winding number sums every sheet, so a garment hanging open round an arm lifts it
over 0.5 while the surface nearest the arm faces it from outside (F-CC10-3, F-CC10-8). Its depth is the distance to
the core, bounded by the region of its closest face: a thigh face `self.arm_in_thigh`, a trunk or Hips face
`self.hand_in_trunk` for the hand and `self.limb_in_trunk` otherwise. **Rest, stand, walk and jog frames are judged**
(walk and jog since PR S26-ad, which lifted Q-S36P2-2's "recorded, not judged" for arms once the walking arms were
baked, §15.5). The Stand ↔ Walk cross-fade (`blend:<k>`) and the Walk ↔ Jog switch (`switch:<n>`) are measured by the
same rule and recorded per arm with each reading's bound key (`arms.<clip>.sides.<Side>`); the transition rule judges
them (§15.5). Lines of a recorded clip are reported prefixed "recorded:". A failure names the limb, the clip, the frames, the depth,
the bound and the key, for example "G-9w Left hand, stand frames 120–141, 7.2 mm inside the core (bound 5 mm,
self.arm_in_thigh)".

**The block.** `cast.py ground --write` records, per body, in its manifest's `ground` (the reference body's in its
index entry): `rest_mm`; `stand` / `walk` / `jog` (`min_mm`, `max_mm`, `frame_low_max_mm`, `foot_contact_mm`,
`frames`, with Godot's own diagnosis beside them: `hips_m`, `min_bone`, `lift_mm`); `worst_sink_mm`,
`worst_float_mm`; `feet.{left,right}.{stand,walk,jog}` (`sink_mm`: the lowest foot height, signed;
`planted_float_mm`: the highest planted foot height; `planted_share`); `shin_sink_mm`; `arms` (per clip `rest`,
`stand`, `walk`, `jog`, `blend`, `switch`: `limb_mm` and `hand_mm`, the reading furthest over its bound; `keys`,
their bound keys; `at`, the frame and limb; `sides`, each arm's deepest limb and hand readings with their keys;
`frames`; `judged`); `ground_contact_lift_mm` (`GroundContact.last_lift`
per clip, max and mean: reported, not judged; S36-P4 decides a bound); `gates` (`G-4w`, `G-9w`); `pass`;
`tolerances_sha256` (the SHA-256 of the tolerance file it was judged under); `tolerances`;
`measured_by`. The run also checks the dump against Godot's own lowest-vertex reading (`probe_agreement_mm`, printed
in the table; within 0.1 mm).

**CC-9.** `scripts/check_cast.py` (CI's python layer, standard library) reads the tolerance file, refuses a block whose
`tolerances_sha256` differs from the file's ("measured under other bounds; re-run `cast.py ground --write`"), and
recomputes G-4w from the recorded numbers and the file's bounds for every body, never trusting the block's own
`pass`. **Findings.** `tools/character_pipeline/ground_findings.json` (written by hand, never by `--write`) lists the
readings that fail on a shipped body for a reason the probe cannot fix, each with its reading path
(`feet.right.stand.planted_float_mm`), the measured mm, the lane that owes the fix and why. CC-9 excuses such a
reading up to its recorded value + 0.1 mm; a deeper reading fails, and a finding whose reading now passes is stale and
fails until it is removed.

**CC-10 (PR S36-CC10, PR S26-ad).** `scripts/check_cast.py` re-judges every body's `ground.arms`: for each judged clip
(rest, stand, walk, jog), `limb_mm` and `hand_mm` within the tolerance file's bound for their recorded key, the block
measured under the current file; and the transition rule on `blend` and `switch` (§15.5). A reading is excused only
by a finding in `ground_findings.json` (`arms.stand.hand_mm`, `arms.blend.Right.limb_mm`, up to its recorded mm +
0.1); a finding whose reading now passes is stale and fails.

**Commands.** The pose sheet adds a `ground` block to `report.json` (judged the same way, from `ground.mwcf`).
`cast.py ground --out <dir> [--only <id> …] [--write] [--solve-stance] [--keep-dumps]` stages one scratch project
with every committed body at its own `res://` path (the client's index's reference bodies, then every manifest), runs
the probe headless at 30 fps with each body built exactly as the client builds it (`Human.build_character` from its
manifest; the protagonist on the `REFERENCE` slot), prints the table and every failure, writes `<out>/judged.json`,
and exits 1 if any body fails.

**The reproducing command (issue #704).** The recorded `ground`, `ground.arms` and `stand_gates` blocks are reproduced
by exactly one command, from the repository root, through the heavy-job slot on a shared machine:

```sh
uv run --locked python tools/character_pipeline/cast.py ground --out <dir> [--only <id> …]
```

No other step or flag produces `arms`: G-9w judges every full frame of the same run. The command needs the
repository's uv environment, whose dev group holds numpy and libigl (`pyproject.toml`, DEP-142); a bare `python3`
lacks them, every G-9w frame would "cannot look", and the arms block would come back empty. So `ground` refuses
before Godot runs when either is missing, naming this command. It also refuses, instead of judging, a run whose
scratch project did not build the client as the client builds it. On issue #704's branch a file the client loads was
missing from `pose_sheet.COPIED`, and every body stood unanimated and unlifted, rest −17.7 mm, so its numbers describe
no body. The checks, in order:
- an `ERROR:` line in `import.log`;
- a `SCRIPT ERROR:`, `Failed to load script`, `Failed loading resource`, `Resource file not found` or
  `Cannot open file` line in `probe.log` (named diagnoses, read first because they say what broke);
- the positive check, which holds whatever Godot printed: every body asked for has a row in `ground.json`, and its
  rest reading and its Stand loop's lowest and highest readings are not all equal. A body that never animated reads
  the same lowest point in all three; the refusal names the body and the three readings. Run without `--write`, the output
compares field by field with the recorded blocks; on `main` at `ee7bf46a` it matched them exactly for
`vera-lindgren` and `bob-achterberg`.

**Plants (generated variants).** `--plant-sole-offset <m>` raises the floor reference the gate reads by `m` in every
dumped frame, so the body reads as sunk by `m` (lowering the body itself would not work: `GroundContact` lifts it back
every frame). `--plant-stance-lift <m>` adds a modifier after `GroundContact` that raises the left `Foot` by `m` in
each frame its own speed calls stance. A planted run is never recorded (`--write` is refused).

**What keeps the bodies on the floor** (`clients/3d-spike/scripts/ground_contact.gd`, `human.gd`
`_stand_on_soles`): the scene is raised by its own rest sole (the exports' soles are at y = −0.0177, G-4), and a
`GroundContact` modifier after `Posture` skins the body's support points (taken once per scene from its own feet,
shins and hem over a fan of foot orientations) every frame and moves the `Hips` vertically: up by as much as
anything sank, always; down by as much as it floats times `pin` (1 standing and walking, 0 at a jog). The `Stand`
clip's hips position is keyed in normalised units (÷ `Skeleton3D.motion_scale`).

### 15.2 The standing pose and its gates (CC-11)

Authority: PR S26-c-pose (`.structured-coding/plans/mvp0/pr-s26c-natural-pose.md`, frozen 2026-10-19, part A revised
R1). It replaces the per-body arm search of PRs S26-c-ground and S26-c-arms-2 (`stance.gd`, deleted with every
manifest `stance` block): the operator rejected hand-tuned pose numbers and searches.

**Where the pose comes from.** Nothing in it is set by hand:
- **The mesh.** At bind (`blender/fit_bind.py`), each hand's palm frame is measured. The palm normal is the thinnest
  principal axis of the mesh's points beyond the wrist, inside the template hand's own scaled radius about the
  wrist → fingertip axis. It is signed toward the template palm's side.
- **Bind-time hand turn (R1).** The mesh's hand is turned about the forearm axis into the template's palm frame. The
  turn is split half on the forearm and half on the hand, as the radius turns along the forearm. The skinned result
  becomes the new geometry ("apply pose as rest"). The finger and thumb joints, which the hand chain's mapping
  already places in the template's frame, then lie inside the mesh's fingers and thumb, and stage 8b re-weights the
  fingers.
- **Why the mesh, not the rolls.** Godot's rest fixer (`overwrite_axis`) sets every bone's rest to the humanoid
  profile's reference orientation and discards the export's rolls. Every body imports with identical hand rest axes
  even where the glTF rolls differ by 95°. So a bone-roll fix cannot reach the client; the mesh has to carry the
  profile's palm convention. `fit_bind.json` records the turn removed (`hand_twist_deg`).
- **The recorded idle.** `Human` plays `assets/characters/stand_lib.glb` (100STYLE `Neutral` idle, CC BY 4.0,
  `DEP-146`) as `Stand` on every body. It is retargeted at import through the bone map and `SkeletonProfileHumanoid`,
  the same path as every body.
- **The protagonist's grip.** Her strap grip stays `Posture`'s additive layer on her left arm; her index entry's
  `grip` names that side.

**G-5 (static, on the export).** The hand mesh's palm against its joints' palm, about the forearm, at rest, is within
`PALM_BIND_TOL_DEG` = 15° (the design's bound).
- **Mesh palm:** the plane fit of the vertices the hand and its fingers carry (share ≥ `PALM_HAND_SHARE` = 0.95),
  signed toward the vertices the thumb carries.
- **Joint palm:** the thumb joint's side of the wrist → middle-finger line, by the hand's chirality.

**Stand gates (the probe, every frame of the `Stand` loop; `godot/stand_gates.gd`).**
- **ROM.** Shoulder flexion/extension and abduction (the upper arm's direction in the chest's frame), shoulder
  rotation, elbow flexion, forearm pronation/supination and wrist flexion/deviation. Each is measured from the
  clinical zero by swing–twist about the profile's axes (+Y along the bone, +X flexes; the reference pose is a T-pose
  facing +Z). Each must lie inside the AAOS normal active range (Greene & Heckman 1994; elbow and forearm agree with
  Zwerus et al. 2017). The ranges, in degrees:
  - shoulder: flexion 180, extension 60, abduction 180, adduction 50, internal rotation 70, external rotation 90;
  - elbow: flexion 0–150;
  - forearm: pronation 80, supination 80;
  - wrist: flexion 80, extension 70, radial deviation 20, ulnar deviation 30.
- **Forearm rotation** (operator ruling 2026-10-19, replacing the palm-direction gate). No supination, and
  pronation from the thumb-forward neutral within the relaxed band 0–60°, inside AAOS's 0–80°.
- **Recorded, not gated, until the 22-body table sets their bounds** (the same ruling):
  - the palm normal's angle from facing the same-side thigh (a plane fit of the metacarpal region, signed to the
    thumb's side) and the thumb's lead over the palm centre;
  - the reach: the fingertips against the thigh's most forward vertex (a separate `Pack` mesh is left out of the
    palm and reach readings).
- **Arm–body contact is G-9w's (§15.1), re-checked by CC-10.** The slab outline that measured a "clearance" here
  (2 cm slabs, 48-direction outline) is deleted (PR S36-CC10 F-CC10-1): it read every arm of all 22 bodies 41–175 mm
  "inside" wherever any body part bulged past the arm in the same direction, and could not tell touching from
  inside.

**Ground (§15.1).** The ground gate runs over the same loop.

**Recording and re-checking.**
- `cast.py ground --write` records the worst value of each gate, the misses and the verdict as the body's
  `stand_gates` block. The block goes in the manifest; the reference body's goes in its index entry.
- `scripts/check_cast.py` (CI) re-checks every recorded number. CC-11 fails on ROM and forearm rotation, and on a
  missing palm or reach measurement. A miss fails the build. CC-10 judges the rest and stand arm depths (§15.1).
- Arms the protagonist's grip holds are recorded but not gated.

### 15.3 The neck (`ground.neck`, CC-13)

The operator reported a man in orange whose neck looked too long (2026-11-30): Wes Calloway. His mesh is right; the
client lifted his head. Godot's rest fixer (`fix_silhouette`, threshold 15°, every cast import) straightens any bone
more than 15° off the profile's reference pose, and the profile's neck is vertical. The fit had tilted his Neck ->
Head bone 39.2° forward: the midspan step moved the head joint alone into the head's section (his spine joints sit in
the backpack's depth), so the rest fixer turned the head back by that much, and the `Stand` clip, whose neck leans
about 18° forward of the profile's, left it 18–22° chin up and 16–20 mm higher over the shoulders than authored.

**The fit (stage 7, `blender/fit_bind.py`).** The Neck -> Head bone keeps CharMorph's direction, not its 31 mm depth
offset: the landmark map stretches the neck's height per body, and a fixed offset over a shorter neck tilts it further.
In the midspan step the neck and the head move as one piece (the shift the head needs, or failing that the neck's), and
both must then lie inside their sections, or the stage stops and asks for a landmark override. A re-fit changes only
the Neck and Head joints and the weights the bind derives from them; the mesh and the texture are unchanged.

**The measurement (`mwcast/neck.py`, run by `cast.py ground` on every body's dump).** ANSUR II's D20 *Neck Link*
(cervicale to tragion, vertical) cannot be read off a clothed, haired mesh, so its landmarks are carried from ones the
pipeline fits, by ANSUR II's mean offsets scaled by stature (`neck_reference.json`, every value with its table):

| Landmark | From | ANSUR II offset (female / male, mm) |
| --- | --- | --- |
| tragion | the G-4 eye line, rigid with the head | Eye Height − Tragion Height: 17.5 / 17.3 below |
| cervicale | the authored shoulder joints (the fit's shoulder picks), then rigid with the upper chest | Cervicale Height − Acromial Height: 60.6 / 76.6 above |

The bind link is read on the glTF; the standing link on every full `Stand` frame. The rest frame is the bind placed
and re-rested, so the tragion goes bind -> rest by the trunk's joint origins and the turn of the Neck -> Head bone,
and the rest frame's own head vertices confirm it (`head_agreement_mm`, 0–4 mm on all 22 bodies). The block also
records the head's pitch from its authored pose in the trunk's frame (+ is chin up) and, per bone, how far Godot's
rest fixer turned it (`rest_fixes_deg`).

**The gate (CC-13, `scripts/cast_neck_check.py`, run by `scripts/check_cast.py`).**
- CC-13a (operator ruling 2026-12-05, option 2 of step-26 F-S26-14): over every full `Stand` frame, the standing
  link minus the bind (authored) link stays within 1 SD of ANSUR II D20, scaled by the body's stature over the
  mean stature of its sex (`runtime_gate_sd`; 13.5 mm for a 1.86 m man, 11.3 mm for a 1.56 m woman), recomputed
  from the block's `stand_mm` and `bind_mm`. Both links come from the same estimator, so its anchor's bias cancels.
  One SD is D20's person-to-person spread: a runtime that moves a neck by more makes it read as another person's.
  The absolute ratio to stature against D20's mean ± 2 SD (`band_ratio`, `band_sd`) stays in the block for
  information only, estimator-limited (Validation, below), and is never gated. Wes Calloway before the neck fix
  moves +36.9..+41.0 mm and fails; after it, −1.4..+4.5 mm.
- CC-13b: the committed scene's Neck -> Head tilt is CharMorph's (`vitruvian.glb`, 20.7°) within 1.0°, the
  protagonist's accepted rig's own distance from it (20.0°). The neck block records the tilt (`tilt_deg`) and the
  SHA-256 of the file it was read from (`scene_sha256`). With the real bytes, CC-13 re-reads the tilt from the
  inverse bind matrices and requires both to match. In a checkout without Git LFS (CI `fast`) the cast's `.bin` is a
  pointer: the recorded tilt decides, and only when the pointer's `oid sha256:` is the recorded SHA-256. A pointer
  is never parsed as joints, and a stale record fails by name.
- A reading this lane cannot fix is excused by a finding in `neck_reference.json` (`findings`) while it stays at
  its recorded value; a finding whose reading passes is stale and fails. No finding is recorded: the 19 bodies
  fitted before the neck fix (tilts 17.3–29.3°; Felix Okafor's, Greta Novak's and Nils Aaltonen's runtime change
  −16.6, +17.5 and +16.0 mm) were re-fitted through stage 7 from their own downloads (operator ruling 2026-12-08,
  MVP B-4; `.structured-coding/plans/mvp0/pr-cc13-neck-refit-19.md`), and every named Person passes.
- **CI.** `fast` checks out without Git LFS, so there CC-13b holds each recorded tilt to the pointer's SHA-256.
  On a pull request, `fast` then runs `scripts/ci_cast_lfs.py`: it pulls through Git LFS the `.bin` of every body
  the change reaches (every body when the tilt rule `cast_neck_check.py`, `neck_reference.json`, the step itself,
  the CharMorph template or `.gitattributes` changes; a body alone when its own files change; none otherwise, LFS
  bandwidth being metered), fails if any is still a pointer, and runs `check_cast.py` with those bodies in
  `MINEWORLD_CC13_REAL_BYTES`, so a pointer left for any of them is an error instead of the recorded-tilt fallback,
  and every one of their tilts is re-read from the real inverse bind matrices.

**Validation against the mesh's own landmarks (2026-12-05).** The red team asked whether eight of eleven men
sitting above +2 SD was the estimator or the assets. Four men were read on orthographic side and back renders of
the bind mesh with a 5 mm height grid (`validation/ortho_neck.py`, `validation/neck_grid.py`; the readings and
the invocation in `validation/neck_landmarks.json`; the marked renders are on the progress page): the tragion at the ear canal's notch (±5 mm), the cervicale at the neck's base on the back midline (±10 mm,
±15 mm where a collar covers it). Heights in mm on the glTF axis; links in mm; z in ANSUR II D20 SD after scaling
to the mean stature of the sex.

| Body | Tragion read / estimated | C7 read / estimated | Link read (z) | Link estimated (bind) |
| --- | --- | --- | --- | --- |
| Dev Raman (tight top) | 1535 / 1549 (+14) | 1445 / 1413 (−32) | 90 (−1.1) | 135 |
| Felix Okafor (jacket collar) | 1645 / 1651 (+6) | 1565 / 1488 (−77) | 80 (−2.3) | 163 |
| Bruno Lindqvist (shirt collar) | 1540 / 1549 (+9) | 1465 / 1408 (−57) | 75 (−2.4) | 140 |
| Finn Halvorsen (henley) | 1588 / 1595 (+7) | 1500 / 1484 (−16) | 88 (−1.5) | 111 |

The skew is the estimator's, and almost all of it is the cervicale: the shoulder picks it is carried from are the
A-posed arm's joint centres, not the acromion, and sit at varying depths below it, so the cervicale lands 16–77 mm
low and the link reads long. The tragion is 6–14 mm high (a smaller, steadier error). Read on the mesh, none of
these four necks is long; two read at the band's lower edge, within the reading's uncertainty. Bob Achterberg,
Elin Berg (a woman: the female offset differs), Hugo Marchetti, Ivan Petrov and Otto Brandt, whose estimated links
also sit above the band, were not read, and nothing here attributes their readings. Scaling the acromion rise
by stature changes nothing, because it already is (× stature / ANSUR II mean stature); the anchor is what is wrong.
The operator ruled on 2026-12-05 for gating only the runtime change (CC-13a above), which the anchor's bias
cancels out of; the other option, anchoring the cervicale by ANSUR II's cervicale-to-stature ratio, would have put
these four within 3–28 mm of the read C7 but pinned the bind link to a constant, because G-4 pins the eye.

**Why the cervicale rides the upper chest.** A first version read it from the shoulder joints in every frame. A
scratch run with the shoulders kept out of `fix_silhouette` (2026-12-01) showed that this counted the shoulders'
drop, when the `Stand` clip lowers the arms, as neck: Erin's, Ivan's and Nils's shoulders are never re-rested, yet
their standing links read 15–27 mm over their bind links. C7 is a trunk landmark, so it is carried with the upper
chest's vertices. The same run showed that keeping the shoulders out of the rest fixer is no fix for the neck: it
moved only one of six bodies into the band and deepened the arms' clipping into the body on all three it changed.
For Wes Calloway before the neck fix the error ran the other way: the rest fixer re-rested his shoulders
18.9°/19.5° upward, so the shoulder joints rose with them and the first version put his cervicale too high. It read
his runtime lift as +15.3..+20.0 mm; carried with the upper chest it is +36.9..+41.0 mm. The first reading
understated the lift.

**Known artefact: the upper chest still moves a little with the arms.** The upper-chest vertex set the cervicale
rides is chosen by dominant weight (`UpperChest`), so it includes vertices near the armpit that are partly weighted
to the arm chain. When S26-ac's arm table abducts the standing arms (§15.5), those vertices follow the upper arms by
skinning, the Kabsch fit turns a little, and the standing link reading moves through the whole loop. It moved by
+2.6 mm on Felix Okafor and +1.5 mm on Greta Novak in S26-ac's all-body run (2026-12-09). The neck itself does not
change, and an arm correction should not move a neck reading. The fix, owned by the neck lane, is to fit only
vertices with no arm-chain weight. Until that lands, compare neck readings only between runs that apply the same
arm tables.

`cast.py ground --write --write-keys neck` records only the neck block, and `--from-judged <out>/judged.json`
records a finished run without running the probe again.

### 15.4 The sitting clips and their gates (CC-14)

Authority: PR S34-f (`.structured-coding/plans/mvp0/pr-s34f-3d-sit-stand.md` §§5.2–5.3, SD-34f-2, SD-34f-3;
I-34f-5, I-34f-7, I-34f-8; AC-34f-6).

**The motion.** `Human` plays recorded CMU motion capture (`DEP-166`): `SitDown`, `SitIdle`, `StandUp` of a
chair-height take (114_05, `sit_chair_lib.glb`) and of a high-stool take (13_03, `sit_stool_lib.glb`). The set is
chosen per seat from the seat height against each take's own seated hips height (scaled to the body). Code only
fits a clip to a seat (I-34f-7): the pelvis is offset vertically so the body's own seat vertex (`SeatContact`)
lands on the seat, blended in step with the take's pelvis descent; the take's horizontal hips path is scaled to the
seat's depth; and `FootGrounding`'s IK (`DEP-144`) keeps the planted feet on the floor (`GroundContact.lift_hips`
is off while seated, so the seat, not the floor, carries the body). Where the seat is low for the body, the take's
seated feet reach below the floor and the IK raises them; while the body is on its way into, on or out of the seat,
the raised planted foot's IK target also steps forward along the floor by the distance that keeps the shin at its
posed tilt (`FootGrounding.seat_advance`: the thigh keeps its length, `|t + (0, r, a)| = |t|`, with `r` the IK's
raise) — I-34f-7 (d), amended by the operator's ruling of 2026-11-29. No bone rotation is keyed, searched
or solved beyond `DEP-144`'s IK.

**The probe** (`clients/3d-spike/tools/sit_gates.gd`, run by `cast.py sit-gates`, headless, in the client
project as `cast.py feet` runs). Every body the client draws (`mwcast/ground.py bodies()`) sits down, holds the
seated loop once and stands up at each seat (`--seats height:depth,...`; default the 0.45 m chair seat and Social
Café's depicted 0.6893 m bar stool), foot grounding on, a `LAYER_WORLD` floor under it. Every drawn frame, after
every modifier, it records the extreme of:
- **ROM**, per side, by geometry on the posed skeleton less the rest (the retargeted rest is the humanoid
  profile's: legs straight down, feet forward, trunk upright): hip flexion/extension (the thigh in the pelvis's
  sagittal plane), hip abduction/adduction (the thigh's angle out of that plane), hip rotation (the thigh's twist),
  knee flexion (signed about the pelvis's lateral axis, so hyperextension is negative), ankle dorsiflexion (the
  change of the shin–foot angle), and trunk flexion (the upper chest's up axis in the pelvis's frame). Ranges
  (`mwcast/sit_gates.py` `ROM_DEG`, each with its source there): hip −17.4…120 (extension CDC, flexion AAOS),
  abduction −20…40 (AAOS), rotation ±45 (AAOS 1965, read second-hand: inconclusive), knee 0…135 (AAOS), ankle
  −50…12.7 (plantarflexion AAOS, dorsiflexion CDC), trunk −25…80 (AAOS 1965, second-hand: inconclusive). AAOS:
  Greene & Heckman 1994, as tabulated by Hendriks et al. 2020; CDC: Soucie et al. 2011, the lower of the women's
  and men's means at 20–44, where stricter.
- **Ground.** Each foot's lowest support point (`GroundContact`'s) against the floor: no sink beyond
  `floor.sink.foot` of `contact_tolerances.json`.
- **G-13.** In the seated loop, the lowest seat vertex within ±20 mm of the seat.
- **Shoulder girdle.** Per side, the clavicle's elevation (`JointAngles.clavicle_elevation`, against the thorax's
  transverse plane) **less the body's own standing loop**: the probe first plays one whole loop of `Stand` and records
  its mean per side as `clavicle_zero_deg` (coordinator decision (B) of 2026-12-01, PR S34-f §5.3). The cited bounds
  (−5.3…+6, Hallaceli et al. 2006; Ludewig et al. 2009) are measured from relaxed standing, which is the standing
  loop, not the skeleton's rest (the rig's T-pose clavicle, 9.7 / 7.9° above vera-lindgren's standing loop). Also
  judged on a cut seat's placed seated loop (`SitIdle.placed`). A body without the zero fails.
**The cross-fade out of the standing loop** (operator ruling 2026-11-29; PR S34-f §5.3). The frames of `SitDown`
drawn while the engine's cross-fade from `move` still runs (the clip's position below `Human.SEAT_XFADE_S`, or the
state machine not yet in the clip) blend the standing loop with the take. The probe records them apart, as
`SitDown.xfade`, and they are judged by the standing loop's own rows only: the ground row (§15.1) here; the arm rows
(§15.2) are measured on the `Stand` loop itself. Not by the sitting ROM rows nor G-13. Explicitly and only those
frames: every later frame of `SitDown`, and every frame of `SitIdle` and `StandUp`, is judged by every row
(`mwcast/sit_gates.py` `XFADE`, `scripts/check_cast.py` `SIT_XFADE`).
The arm rows of §15.2 are not re-measured on the sitting clips (their measurement lives in `stand_gates.gd`, which
the client project does not hold).

**Generated variant (AC-34f-6).** `cast.py sit-gates --sweep <seed>` draws three chair seats across 0.42–0.47 m
(`VISUAL_SLICE.md` §3.4) and depths across the depiction files' range.

**Plants (the design's §8).** `--plant-knee 20` (X-34f-5: the left knee of one chair `SitDown` key 20° past full
extension), `--plant-lift 2` (X-34f-6: the fit's seated pelvis offset doubled), `--no-ik` (X-34f-7: no foot
grounding). A planted run is never recorded.

**Recording and re-checking.** `cast.py sit-gates --write` records the per-seat, per-clip extremes (each with the
frame it occurred on), the ranges, the tolerance file's hash, the hash of each recorded sitting library
and of its sidecar (`clips_sha256`) and the verdict as the body's `sit_gates` block (the manifest; the reference body's index entry).
`scripts/check_cast.py` CC-14 re-judges every recorded extreme in CI, and refuses a block measured under another
tolerance file or on other clip files than the client's own: whoever rebuilds a library runs `sit-gates --write` again.
The hashes cover the clip files, not the client's code: a change to how a body is fitted, posed or grounded can move the
recorded numbers unseen, and whoever makes one runs the gates too.

**Cut seats (PR S34-f §5.4, coordinator decision (iii) of 2026-11-30).** Before a body sits on a seat height it plays
the recorded clips onto it hidden, with the fit, and records its highest hip flexion (`Human.seat_flexion`, by the same
`JointAngles.hip_flexion` the probe uses; the cross-fade frames left out). Where that passes the hip-flexion range's
end, the seat is `cut` for that body: the client draws it seated in one frame and plays no clip, and the probe records
`{cut: true, seat_flexion_deg}` instead of clip extremes; `mwcast/sit_gates.py` and CC-14 accept a recorded cut only
when its flexion really passes `ROM_DEG` / `SIT_ROM_DEG`'s end, and count it neither as a pass nor as a miss. The client
reads the range from `clients/3d-spike/assets/characters/sit_joint_ranges.json` (the same rows, each with its source);
CC-14 fails when that file differs from `SIT_ROM_DEG`.

### 15.5 The arms' clearance (`arm-bake`, CC-15)

Authority: PR S26-ac revision 5 (`.structured-coding/plans/mvp0/pr-s26ac-arm-clearance.md` §9a) and PR S26-ad
(`pr-s26ad-gait-arm-clearance.md`, per-clip tables). The recorded idle (`Stand`) and the UAL `Walk` and `Jog_Fwd`
cross a broad or bulky-clothed body's own surface with its arms (G-9w measured up to 103 mm standing, 60.5 mm
walking). The correction is baked offline per body and per clip and applied by the client (`clients/3d-spike/scripts/arm_clearance.gd`,
PRESENTATION.md §2.2 step 6). Nothing is authored: the table is derived from the body's own surface.

**Command.** From the repository root, through the heavy-job slot:

```sh
uv run --locked python tools/character_pipeline/cast.py arm-bake --out <dir> [--only <id> …] [--batch 2] [--write]
```

Per batch of bodies it runs the ground probe with `--arm-clearance off --stand-full`: the asset as drawn (animation,
`Posture`, the hands as the client draws them, `GroundContact`), every `Stand` frame and every frame of one walk and
one jog cycle (each at weight 1 and rate 1, `godot/probe_gait.gd`) dumped with every vertex, and each frame's clip
position and the recording's hash in `ground.json` (`stand_clip`, `walk_clip`, `jog_clip`). Each clip is indexed
by its own playback position (`Human.clip_position`, the blend point's `current_position`): under the blend
space's `sync` a hidden clip keeps advancing at the tree's rate, wrapped at its own length (verified on Godot
4.7.2, PR S26-ad AC-12), so a clip that takes over is read where it has got to. A full-Stand dump is about 0.3 GB and is
deleted once baked (`--keep-dumps` keeps it). `mwcast/arm_bake.py` then solves every frame of each clip for every arm, except
the protagonist's strap arm (her index entry's `grip`) in `Stand`; it is baked in `Walk` and `Jog_Fwd`, where her hand has
let go of the strap (`Posture.grip_weight` is 0 from half walking pace):

1. the smallest shoulder abduction θ (the arm chain turned outward about the body's horizontal forward axis through
   the `UpperArm` joint, each vertex by its limb weight share) at which every `upper_arm` and `sleeve` query vertex is
   at least c outside the body core: a 2° scan, then bisection to 0.1°;
2. where the `sleeve` and `hand` vertices are still not clear, the smallest outward wrist offset s along the body's
   lateral axis (a two-bone solve with the elbow's pole held): a 10 mm scan, then bisection to 1 mm;
3. a trunk re-check after the solve, at most two rounds.

"Clear" is G-9w's own instrument (§15.1): `arm_queries`, the outermost layer, `core_shell`, inside by winding number
and the pseudonormal sign. c is the largest of `self.limb_in_trunk`, `self.hand_in_trunk` and `self.arm_in_thigh`
(5 mm). A frame that does not clear inside the AAOS caps (abduction to 180°, elbow flexion to 150°) keeps θ = s = 0
and is listed as unreached with its residual; the command then exits 1. The table is written to
`<out>/tables/<id>.json`, and with `--write` to `clients/3d-spike/assets/characters/arm_clearance/<id>.json`. A
planted bake (`--plant-arm-adduct`, AC-5(b)) is never written.

**The table** (format 2; format 1, the Stand-only table, is refused by CC-15 and the client). Per body:
`plant_arm_adduct_deg`, `hips_m` (the offset scales with the body), `clearance_mm`, `inputs` (each input file's
content SHA-256: the two recordings `stand_lib.glb` and `quaternius_ual.glb`, `posture.gd`, `hand_pose.gd`, the
tolerance file, `arm_bake.py`, and the body's scene and buffers) and `inputs_sha256`. Per clip, under
`clips.Stand`, `clips.Walk`, `clips.Jog_Fwd`: `source` and `source_sha256` (the recording file and its content
hash), `clip_sha256` (the client's `ArmClearance.clip_sha256` of the clip; the client refuses a table one of whose
blocks names another), `frames` and `fps` (the clip's own frames: 395, 40 and 28 at 30 fps), `arms.<side>.theta_deg`
and `shift_m` (one per frame), `skip` and `unreached`.

**CC-15** (`scripts/cast_arm_check.py`, run by `scripts/check_cast.py`): every drawn body has its table, in format 2; each
input's content SHA-256 is today's (a Git LFS pointer's `oid` is its content's, so a checkout without the LFS objects
reads the same); no plant; every clip block present, its recording file's hash today's, one row per clip frame,
θ inside 0–180°, s at least 0 and under a metre, no unreached frame. A stale
table fails naming the file that changed: re-bake.

**The gate.** `cast.py ground` draws every body with its table (`--arm-clearance on`, the default) and refuses a run
in which a body was drawn without it (no table, or refused as stale). G-9w judges the drawn Stand loop, walk and jog
(§15.1). It then runs the same probe again with `--arm-clearance off` and records that body's G-9w arms block as
`ground.arms_asset` (recorded, never judged; `--no-asset-reading` skips it). The `Stand` loop plays twice continuously
and the second loop is measured (§15.1), so the rate limit is judged as it runs; the walk and jog cycles are dumped
after one undumped cycle.

- **The transition rule** (`mwcast/arm_record.py` `transition_failures`, PR S26-ad §2.5). Both ends of every sampled
  transition are baked, so every frame of the Stand ↔ Walk cross-fade (`blend`, the blend position ramped to walking
  pace over 1 s, held 1 s, ramped back) and of the Walk ↔ Jog switch (`switch`: the speed stepped 2 % over and under
  (walk + jog) / 2, 15 frames each way, at four leads of the walk, the rate limiter running as in the client) is held,
  per arm, to G-9w's bound for its region key (5 mm). A reference body's strap arm is not judged on the cross-fade,
  where its grip fades; it is judged on the switch. `cast.py ground` judges it raw (`ground.judge_transitions`);
  CC-10 re-judges it on the committed blocks with `ground_findings.json`, where a finding is
  `arms.<blend|switch>.<Side>.<kind>_mm`. The readings are recorded at 0.1 mm and compared at that precision (a raw
  reading is refused); a finding is stale only once its reading is clear of it by more than one 0.1 mm step.
  `switch_window_failures` fails a switch dump whose window is shorter than the rate limiter's settle time from 0 to
  the table's largest θ. S26-ac's form (no deeper than the worse end and the asset-only fade, + 0.1 mm) applied only
  while the walk end was uncorrected; no sampled transition has an uncorrected end now (#608's stand-up end is not
  sampled, the S26-ac limitation).
- **The drawn against the asset** (`add_asset_reading`, `drawn_failures`, recorded as `arms_drawn` per clip):
  `arm_drawn.compare` on the Stand loop and the walk and jog cycles (AC-2: the wrist's displacement along the body's
  forward axis ≤ 1 mm; AC-5(a) on frames whose row is 0; AC-5's jitter clause: the drawn upper arm's angular speed ≤
  the asset's largest + `max_arm_deg_per_s`), and `arm_drawn.transition_identity` over the cross-fade and the switch
  (AC-5(a) at weights below 1: the drawn upper arm is the asset's turned by the summed row the probe recorded, within
  0.5°; the positions and weights are the probe's record, independent of the client's own reading).

### 15.6 The arms beside a taken seat (`seated-arms`, CC-16)

Authority: issue #1159. The seats of every bench in the shipped worlds are 600 mm apart, and the recorded sitting people
hold their elbows up to 400 mm to the side, so two neighbours reach into each other. The correction is baked offline per
body and played by the client (`clients/3d-spike/scripts/seated_arms.gd`) on the side of a taken seat only. It changes
what is drawn. Where people may sit is the world's and does not depend on it.

**Command.** From the repository root, through the heavy-job slot:

```sh
uv run --locked python tools/character_pipeline/cast.py seated-arms --out <dir> [--only <id> …] [--write]
```

1. `clients/3d-spike/tools/seated_dump.gd` seats every body the client draws on a 0.45 m seat, alone, and writes ten
   moments a second of sitting down, sitting and getting up, every modifier applied. A `cut` body takes the seat in one
   frame and has the seated moments only.
2. `mwcast/seated_arms.py` finds, per arm, one place for the hand on the thigh and one turn of the elbow inward (the
   search is in the module's docstring). A hand that finds no place on the leg has the nearest free one, `kind` "free".
   Up to `clearance_m` (5 mm) the arm may touch the person's own body, or as deep as the recording already has it.
3. For each moment of the two movements it finds how much of the correction the person's own body allows, as one course
   that changes at most `RATE_DEG_PER_S`.
4. It sets every body beside every other, both arms brought in, and lists each pair deeper than 5 mm.

**The table** (`assets/characters/seated_arms/<id>.json`, format 1): `body`, `seat_m`, `set` (the recorded seat set the
body takes there; on another set the client leaves the arms as recorded), `cut`, `fps`, `inputs` (each input file's
content SHA-256), and per side `kind`, `hand_gap_mm` (the least distance from the hand's surface to the body's, brought
in all the way; below zero they press together), `place_m` and `turn_xyzw` (the hand's place and turn in the thigh
bone's own frame, so that the hand follows the leg on every seat height and in every movement), `elbow_deg`,
`correction_deg` (the most the correction turns the arm), `reach_m` (metres from the pelvis point to the side at shares
0, 0.1 … 1), `down` and `up` (the course, `fps` values a second from the clip's start).

**What the client does with it.** With a neighbour on that side, both people bring that arm in by the smallest equal share
at which their two reaches and 10 mm of air fit between the seats. While one of them sits down or gets up, both bring it in
all the way, as far as each one's own course allows. No arm changes faster than `TURN_DEG_PER_S`. A person who is placed on
the seat in one frame has the arms in place in that frame.

**CC-16** (`scripts/cast_seated_arm_check.py`, run by `scripts/check_cast.py`): every drawn body has today's table; a
hand of `kind` "leg" is within 12 mm of the leg; no arm reaches further to the side brought in than recorded; no course
is faster than the rate; the pairs were measured over exactly these bodies; and the pairs that still meet are the ones
in `KNOWN_PAIRS`, by name and no deeper. A new or deeper pair is a fault to repair, not an entry to add.
`scripts/checks/seated_arms_check.gd` holds the client to the table.

**The solver is shared.** `clients/3d-spike/scripts/arm_reach.gd` moves a wrist to a place, turns the elbow and sets the
hand; `arm_clearance.gd` (§15.5) and `seated_arms.gd` both call it, and both bakes solve with `arm_bake._two_bone`.

## 16. Route B and the garment pipeline (S32-p)

Status: S32-p, 2026-10-18. Authority: `.structured-coding/plans/mvp0/pr-s32p-wardrobe-pilot.md` (frozen design, live
ledger §16), `step-32-wardrobe.md` §§5.2, 6. Records: `DEP-72` (MPFB2 as a hidden fitting tool), `DEP-74`.

**What a modular character is.** A body (one skinned mesh on the 52 joints, from a Meshy base-layer download through
stages 6–10), a hidden fitting template `T_P` (the 19,158 `hm08` vertices registered to that body), and parts (garments
and hair), each one neutral-rest mesh plus a binding that places it on any `T_P` (MakeHuman's `.mhclo` formula).

**Files** (all in scratch; nothing generated is committed, §10):

| File | Writer | Content |
| --- | --- | --- |
| `recipes/s32p-pilot.yaml` (committed) | the session | subjects, identity references and picks with SHA-256, the library (15 garments + 3 hair styles), outfits A and B, the budget, the fixtures; parsed by `mwcast/wardrobe/recipe.py`, unknown keys refused by key path |
| `wardrobe/template/hm08_regions.json` (committed) | `cast.py wardrobe regions` (R-5) | the 11-region partition of `hm08` and its rule |
| `<subject>_template.bin`, `_template_weights.bin`, `_corr.bin`, `register.json` | `wardrobe register` (R-4) | `T_P` in the body mesh's frame; its skin weights (joint table in the body's glTF skin order, so an index is a bind index); per body vertex the closest template triangle; per-region distances |
| `garment.glb`, `binding.bin`, `hides.bin` | `wardrobe bind` (R-10, R-11) | the neutral-rest mesh; MakeClothes' binding at full precision; the hidden set |
| `outfit_<subject>_<A|B>.glb`, `outfit_manifest.json` | `wardrobe assemble` (R-12 a) | the assembled outfit: `Body` (`MW_Cast`, hidden triangles removed, regions in UV2) and `part_<id>` (`MW_Cast_<id>`); beside them, never drawn, the uncut shells C-2 and W-4w judge (S36-P3b): `BodyCheck` (the unmasked body) and `PartCheck_<id>` (each part before the finish phase removes its faces under outer parts). The manifest's part entry: `layer`, `covers`, `class`, `rigid`, `open` (the recipe's `open_regions`) |
| `credits.json`, `images.json` | `wardrobe meshy`, `wardrobe image` | the measured-charge ledger (§4.6) and the image-call log (§4.7) |

The binary layouts are `mwcast/wardrobe/garment_format.py`'s docstring. Coordinates are the body mesh's frame: glTF
axes, +Y up, facing +Z, which are MakeHuman's axes at 1/10 scale, so a `.mhclo` binding applies unchanged.

**Commands** (`python3.12 tools/character_pipeline/cast.py wardrobe <sub>`; Blender and Godot only through
`MINEWORLD_CAST_SLOT=<with-slot.sh>`; MPFB2 stages with `BLENDER_USER_RESOURCES=<scratch>/blender-user`):

| Subcommand | Stage | Needs |
| --- | --- | --- |
| `check`, `budget` | recipe validation; the ledger against §4.6 | standard library |
| `image base-layer --subject K` / `image garment --garment G --clay <png>` [`--dry-run`] | R-1 / R-7: `mineworld_gen --model gpt-image-2.5-sunburst`, template v2's preamble verbatim, ≤ 70 calls | `MINEWORLD_GEN_PYTHON` (the tool venv), the OpenAI key |
| `mask body|garment` | stage 3 on the recorded pick | tool venv (rembg) |
| `meshy body|garment` [`--dry-run`] | R-2 / R-8 under the pilot ledger: admitted before the POST (cap, ceilings, retries, pool, IH gate), reconciled after it with the measured charge | the Meshy key; the recorded pick |
| `install-mpfb --zip` | MPFB2 2.0.18 into the isolated user resources (zip SHA-256 checked) | Blender 5.2.2 |
| `regions`, `register --subject K --body <glb>` | R-5, R-4 | Blender + MPFB2 |
| `bind --id G --glb <garment> --template <bin> --covers r,…` | R-10 (MakeClothes) and R-11 | Blender + MPFB2 |
| `fixtures`, `fixture-check` | W-5's fixture bodies and stock CC0 fixture garments; W-1 and the formula oracle against MPFB2's own fits | Blender + MPFB2; `MINEWORLD_MPFB_ASSETS` |
| `assemble --spec <json>` | R-12 (a) in two Blender phases with the push-out between them (S36-P3): `fit` (fit, stretched-face drop, plants; writes `<id>_fitted.npy`, `<id>_faces.npy`, `body_region.npy`), then `mwcast/wardrobe/pushout.py` in the calling Python (winding number and closest point, libigl; each part out of the body and then each lower layer, inner layer first; UV-seam copies welded; parameters gap 2 mm and reach 40 mm, ARC-138 L-b; writes `<id>_pushed.npy` and `pushout_report.json`), then `finish` (pushed positions, weights, body mask, outfit GLB). Test-only plants: `plant_shrink_chest_mm`, `plant_scale_pct` (before the push-out), `plant_after_pushout_mm` (after it). The mask's winding-number cover query (D-impl-22) runs in the calling Python through `mwcast/contact.py` | Blender; libigl in the calling Python (`requirements.txt`) |
| `w9 --template-dir … --garment id=dir` | W-9: `fit_at_load.gd` in Godot against the Python fit | Godot 4.7 |
| `preview --item path=r,g,b,a --out` | flat-colour review renders (judges nothing) | Blender |

**Exception to §11 (`DEP-72` item 4).** The `blender/mpfb/` scripts are GPL-3.0-or-later (they call MPFB2's API) and
run without `--factory-startup`, because the extension must load; nothing else changes.

## 17. Wardrobe gates (S32-p)

Bounds are literals with their sources (I-p-6): `mwcast/wardrobe/wgates.py` (G-1/G-2/G-3/G-14 per outfit, W-2, W-3,
V-1), `garment_format.py` (W-1), `cli.py` (W-9's 0.5 mm). The pose sheet's outfit mode (`pose-sheet <outfit.glb>
--outfit <manifest> --pair <outfit B>`) matches `MW_Cast_*` for the surface response, tests limbs only on their
outermost layer (F-S32p-6), dumps every frame (MWCF, §15) and renders the pair frame (fused Vera | A | B). The live
record of what each gate found is the ledger, §16 of the design.

**W-4w (S36-P3; W-4's slab outline retired).** `mwcast/wardrobe/w4w.py` runs C-2's rule (`layer_order`, §18) on
every full frame of `capture.mwcf` and `ground.mwcf`: the rest pose, each captured frame and every stand, walk and
jog frame. Meshes come from the dump's mesh labels: the uncut shells (`BodyCheck`, `PartCheck_<id>`, S36-P3b) when the
dump carries them, else the drawn `Body` and `part_<id>` (the verdict's first line says which); body regions come from
its region labels.
Bounds: `garment.poke.body`, `garment.poke.layer` (tolerance file). A reason names part, region, depth, bound key,
clip and frame. `report.json` carries each captured frame's row in `checks.poke_through` and `w4w` over all frames.

## 17. The fused cast (S26-c)

S26-c builds every named Person the way Vera was built (route D+): one Meshy image-to-3D run from the operator's v2
casting pick (`cast/PICKS.yaml`), then stages 6–10 and the static gates. Two bounded corrections came from the first
fused cast member (Alice, 2026-10-19). Both leave Vera's re-derivation unchanged.

- **F-S26c-1, G-6(b) by triangles.** The depth ray through a joint now also intersects the mesh's triangles
  (`gates._line_hits`), and the span is taken over those hits and the old vertex window together. Cause: a decimated
  fused body has large flat triangles on the back, so at Alice's Hips the ±10 mm × ±30 mm vertex window held only the
  apron's front vertices and read the joint 90.7 mm "outside"; the line crosses the back triangle 140 mm behind the
  front. The bound is unchanged (margin ≥ 0). A joint that is really outside still fails (test
  `test_g6_a_joint_behind_the_back_triangle_stays_outside`).
- **F-S26c-2, `fit.depth: "midspan"`.** D+ places a limb joint at the mean depth of its slab's vertices. A fused
  apron or skirt puts many vertices in front of one thigh, so Alice's left hip joint landed 55 mm in front of the
  right one. With `midspan`, a slab's depth is the middle of its depth span, and a centre joint (Hips … Head) left
  outside its section is moved 5 mm inside it, with every joint above it moved by the same amount so the head keeps
  its rest pitch (moving the Neck alone tipped Alice's head back in the pose sheet). Under `midspan` the centre
  points (Hips … Head) also keep CharMorph's fraction of the section's depth (front 0, back 1) instead of D+'s fixed
  offset behind the front surface, and both sections are read by the depth ray (Blender `ray_cast` from the front
  and the back), as G-6(b) reads them: a belly (Otto) or an apron moves the front surface, not the spine, and an
  open collar beside the centre line is not the neck's front (Hana). `dplus` stays the default, so
  Vera and every existing record are unchanged; `write_fit` sets `midspan` for the fused cast, and it is counted as
  one override.

The paid runs go through `cast.py wardrobe meshy body` under `recipes/s26c-cast.yaml`, a recipe with
`"route": "fused"`: its subjects are the 21 picks, it has no garments or outfits, and its own ledger is capped at
1,800 credits (S26's 3,000 less the S32-p pilot's 1,200). The base-layer slot of a fused subject holds its clothed
casting pick.


## 18. Contact checks (S36-P1)

Design: `.structured-coding/plans/mvp1/step-36-interpenetration.md` §§3–4.1 and `pr-s36-p1-contact-module.md`.
Records: `DEP-142` (libigl), `DEP-143` (trimesh + python-fcl), `DEP-145` (what was rejected).

**Module boundary (I-S36-1).** `mwcast/contact.py` is the only module that imports `igl`, `trimesh` or `fcl`. It
takes numpy arrays in glTF metres and returns typed results with depths in millimetres: `inside` / `outside` (the
generalized winding number against a surface, threshold 0.5, and the point-to-surface distance), `nearest`,
`lowest`, `clearance`, `scene_parts` (a glTF scene's meshes with world transforms) and `overlaps` (trimesh's
`CollisionManager` over python-fcl, the deepest contact per pair). `igl.copyleft` (GPL) is never imported;
`tests/test_contact_licence.py` scans every Python file in the repository for it and for a mesh-library import
outside `contact.py`, and checks `sys.modules` after the module ran. A missing library is `ContactUnavailable`, and
the gate reports FAIL "cannot look" (I-S36-4).

**Tolerances (I-S36-2).** `tools/character_pipeline/contact_tolerances.json` holds every bound: per region key a
`bound_mm`, a `rationale`, a `source` and a `status` (`cited`, `inherited` or `inconclusive`; an inconclusive bound is
still enforced). `mwcast/tolerances.py` refuses an unknown or missing key, a missing field, a non-positive bound and
an unknown status, by name. A pack may pass its own file with `--tolerances`; it may lower a bound and never raise
one (Q-S36-4). Every gate prints the SHA-256 of the tolerances it judged with.

**The gates** (`mwcast/contact_gates.py`):

| Gate | Input | Question | Bound |
| --- | --- | --- | --- |
| C-1 | a fused body GLB, bind pose | Does a hand, forearm, distal upper arm, distal thigh or shin vertex lie inside the trunk band? The band is the faces whose three vertices are dominated by Spine, Chest or UpperChest with a limb share ≤ 0.25 (`trunk_shell`, the one band G-9w also uses; PR S36-CC10 F-CC10-7: P1's ≤ 0.05 band was open at the flanks, where the arm's weights blend into the trunk, so an arm pushed through the flank read 0 mm); the query vertices are chosen by G-9's filters (`limb_queries`: dominant group, trunk share ≤ 0.05, proximal cut-off, segment radius, Spine … Neck − 5 cm), ported from `pose_sheet.gd` so P2 uses the same function on dumped frames. Bones are read by their Godot humanoid names (`humanoid` maps `mixamorig:` names). G-9w (§15.1) uses the same band for the legs and, for the arms, the body core built on it (`core_shell`: band + Hips + upper-leg faces), the core range (knee + `KNEE_MARGIN_M` 0.05 m … Neck − 5 cm) and the pseudonormal sign confirmation (`contact.inside(confirm_sign=True)`), bounded by `self.arm_in_thigh` at a thigh face. | `self.limb_in_trunk`, `self.hand_in_trunk`, `self.arm_in_thigh` (G-9w) |
| C-2 | an assembled outfit GLB and its `outfit_manifest.json` | In layer order, for each part that covers regions (hair and rigid parts never do; the manifest's `rigid`): the drawn body's vertices in a covered region that lie under the part, and each lower layer's vertices under the part in a covered region. "Under the part" is asked of the part itself (`beneath`, S36-P3): the vertex's outward normal ray meets it within 50 mm, or its inward ray within 40 mm, and its closest point on the part is not on an open edge (skin past a hem) (a part vertex takes its nearest body vertex's region), must lie inside the part or outside it by at most the bound. The meshes are the uncut shells when the GLB has them (S36-P3b: `BodyCheck`, `PartCheck_<id>`; the drawn body has lost its hidden set to the mask and a drawn inner part its faces under outer parts, so a poke under an outer layer is visible only there), else the drawn ones; the first `looked_at` line says which. "Inside" is the generalized winding number in a region the part encloses, and the **drape rule** in a region the part covers without enclosing (the manifest's `open`, from the recipe's `open_regions`: a front worn open, a skirt's hem, a brim; S36-P3b): the vertex lies on the part's inner side, by the part's face normal at the closest point turned to agree with the vertex's own outward normal (`drape_depth`). The push-out's rule 5 uses the same two rules. A check that tests no vertex fails. | `garment.poke.body`, `garment.poke.layer` |
| C-3 | every `<slug>/<slug>.gltf` under the model library | A `floor` prop's lowest vertex lies within the bound of y = 0. A `ground` prop's lowest vertex lies `embed_mm` below its rest plane `rest_mm`, within the bound, so its declaration stays true when the asset changes. Other mounts are listed, not judged (their placement is the place's check, `contact-scene`). | `item.rest.floor` |
| C-4 | the same props | No two mesh nodes of one prop interpenetrate beyond the bound. A pair declared `resting` may touch and still fails beyond the bound. | `item.overlap.parts` |

**The mount file.** `clients/3d-spike/assets/models/contact.json`: `{"format": 1, "items": {<slug>: {"mount":
"floor|surface|wall|ceiling|ground", "resting": [[node, node], …], "findings": {"C-3": mm, "C-4": [[node, node, mm],
…], "lane": "…"}}}}`.

**Planted and flush items: the `ground` mount** (S36-P5 commit 4, Q-S36-P1-2). Grass is rooted below the soil and a
manhole cover is set into the road, so their lowest vertex is not where they meet the ground. A `ground` entry
declares that plane and the depth below it, and all three fields are required:

- `rest_mm`: the height, in the prop's own frame, of the plane that meets the ground (0, the origin, for Poly Haven's
  ground plants; the flange top for a flush cover);
- `embed_mm`: how far the mesh goes below that plane by design (roots, a frame's collar), at least 0;
- `why`: one sentence. An entry without it is refused, and these fields on any other mount are refused.

C-3 checks the declaration against the mesh; `contact-scene` checks the rest plane against the drawn ground under the
prop. Any mount may also declare `walk_through: true` with its own `walk_through_why` (grass, low ground cover): a
person may pass through such a prop, so it needs no solid in the scene check. Anything a person should not walk
through (a shrub, a bollard) never declares it. The shipped entries: `grass_medium_01` (rest 0, embed 25.6,
walk-through), `celandine_01` (rest 0, embed 7.0, walk-through), `shrub_02` (rest 0, embed 25.2) and
`water_manhole_cover` (rest 38.8, embed 67.6); their former C-3 findings are gone. The slugs are the directory listing (I-S36-5): a directory without an entry fails C-3 "no mount
declared", and an entry without a directory fails too. A node whose mesh has several primitives is named
`<node>#<k>`. A recorded finding is a prop that fails today and is owed a fix by the named lane: the gate still
reports FAIL with the reason prefixed `known finding:`, and `contact-items` exits 0 only while every failure is a
recorded finding no deeper than recorded (+0.1 mm). A new failure, a deeper one, or a fixed finding left in the
file fails the command. CI's `python` layer runs `uv run --locked python tools/character_pipeline/cast.py
contact-items`.

**What the first run found** (2026-10-19; the ledger of `pr-s36-p1-contact-module.md` §8.3–8.4 has the numbers):
the protagonist (`meshy_d.glb`) passes C-1 with 5.0 mm margin on every arm group; `vitruvian.glb` cannot be judged by
C-1 or C-2 (no pure-trunk face; no region channel). Twelve of the forty props fail C-3 or C-4 and are recorded as
findings for the asset lane.

**The asset follow-up** (2026-10-19): four of the twelve are fixed outright (`outdoor_table_chair_set_01`,
`wooden_crate_01`, `wall_clock`, `modern_ceiling_lamp_01`) and both street lamps in part, by
`clients/3d-spike/tools/fix_props.py` from the data in `assets/models/prop_fixes.json` (a node or primitive moved by a
few millimetres, each with its reason), which both fetch scripts run, so a re-fetch reproduces the corrected files.
`street_lamp_02` is a wall lantern that was declared `floor`; its mount is now `wall`. The rest stay recorded, each with
a `note` in `contact.json`: four sink by design (`celandine_01`, `grass_medium_01` and `shrub_02` are rooted below the
soil; `water_manhole_cover` is set flush into the road), which is for P5 to judge (Q-S36-P1-2); four are
pass-throughs no rigid move separates without a visible gap (`hanging_industrial_lamp`'s holder through its glass,
`potted_plant_02`'s stems through its soil, both street lamps' panes into their posts), owed a mesh cut.

**The mesh cut** (operator ruling 2026-10-19). `fix_props.py` gained a `cut` fix: remove the part of one primitive
that lies inside another. `clients/3d-spike/tools/prop_cut.py` reads both primitives out of the glTF and hands them, in
the scene's frame, to `tools/blender/cut_part.py` (GPL, run as a separate Blender process): the cutter is inflated by
0.3 mm, Blender's exact intersect splits the cut part along it, every resulting triangle whose centre has a winding
number above 0.5 against the cutter is deleted, and the cut primitive is written back as new accessors. The cutter must
enclose a volume (a holder, a post, a stem, a pot wall). The four pass-throughs are cut this way and no longer recorded;
the four by-design sinks are now `ground` mounts (above).

**The scene check: drawn props against the place's truth** (S36-P5 commits 5–6;
`.structured-coding/plans/mvp1/pr-s36-p5-scene-layout.md`). Two different things can make a person walk through
furniture. The server's own data can be wrong (a start inside a table); that is P5a's Rust test. Or the drawing can
disagree with the data: the server's chair solid is 0.58 m wide and the drawn chair 0.70 m, so a person visibly walks
through 60 mm of chair. `contact-scene` checks the second.

*The dump.* `./mineworld-slice --world[=<pack>] --props [--props-dump=<dir>]` (headless; `slice_probe_props.gd`)
walks the café, out to the street and into the store, as `--geometry` does, and writes one `props-<place>.json` per
place (default directory `artifacts/props`, relative to the repository). Every prop is loaded through `Props.gltf`,
which tags its node `mw_prop` with the model slug; `SliceProps.keep` tags `mw_parts` with the members it kept. A file
holds the disclosed `place-shape` as observed, the floor and solids converted to the scene's frame by the client's
own mapping (metres, Y up), the body band (`BAND_LOW` 0.05 m, `BAND_HIGH` 1.72 m), and per tagged node whose bounds'
centre lies on the floor: `slug`, `parts`, `nodes` (its children as drawn), its global 4×4 (row-major, column
vectors), and nine support samples. A support sample is the height of the drawn surface under a corner, an edge
midpoint or the centre of the prop's bounds, cast down from 50 mm above its lowest point (above its rest plane for a
`ground` mount) against temporary trimesh colliders of every drawn, unskinned mesh near the place, on a probe-only
physics layer, the prop's own meshes excluded. Colliders are not used: a `put_solid` blocker is 0.92 × the prop's
height, so a cup's ray would meet it under the tabletop.

*The rules* (`mwcast/scene_check.py`; each prop's model loaded with `contact.scene_parts`, filtered to `nodes` when
`parts` is set, moved by its 4×4):

| Rule | Question | Bound |
| --- | --- | --- |
| inside | Every vertex, and a sample every 20 mm along every edge, in the band and on the floor lies within the bound of the union of the solids' footprints, or of the floor's edge (a wall clock). The link is the solid holding most points. No point in any solid and some away from the edge: "drawn where no solid is". A `walk_through` prop is listed, not judged. | `scene.mesh_over_solid` |
| apart | Two props whose bounds meet: `contact.overlaps` over both props' parts; deeper than the bound fails, naming both props and the parts. A `walk_through` prop is skipped. | `item.overlap.parts` |
| support | `floor` and `surface`: the lowest point within the bound of the support sample nearest it (a corner may meet a neighbour: a mat, a cup standing in the saucer); `ground`: the rest plane. `wall` and `ceiling`: listed, not judged. No hit under the prop fails. | `item.rest.floor` |

Each row prints place, prop (`<slug>#<index in the dump>`), rule, measurement, bound and verdict (PASS, FAIL, KNOWN,
LISTED). The check reads only the dump, `contact.json` and the tolerance file (I-P5-2): a slug only finds a model and
its entry, and the probe's walk stop (the dump's `label`, e.g. `GE-1 café`) only scopes a finding: a place id is renumbered when a world gains a place (the station did, 2026-10-20), and the stop is the same in every world the slice draws. A recorded finding is `findings.scene: [[stop, rule, mm], …]` on the
prop's `contact.json` entry (on either prop of an `apart` pair), with the ratchet of C-3/C-4: KNOWN while no deeper
than recorded + 0.1 mm, a failure when deeper, and a stale-finding failure when the prop passes in a dumped place.
The nightly `clients-probes` layer dumps `social-cafe` and `market-town` into `artifacts/nightly/props/<world>/` and
runs `contact-scene artifacts/nightly/props` last; the dumps are uploaded with the night's artifacts. `lakeside` is
not drawn by the slice yet (S33-d) and joins when it is, by the same dump.

*What the first run found* (2026-10-20; scratch nightlies 39378996727 and, after main gained the station, 39402676433;
`social-cafe` and `market-town` draw the same café, store and street): 199 props per
town; 227 rows pass, 37 are listed (wall and ceiling mounts, walk-through grass, nothing in the band), and 148 fail.
Every failure is recorded as a scene finding for the world lane (58 findings over 24 models), so `contact-scene`
exits 0 and a new or deeper failure fails it:

| Place | Rule | Rows | What they are |
| --- | --- | --- | --- |
| café | inside | 38 | the back bar's wall shelving (wine bottles, jugs, vases, baskets) has no solid: drawn 200–1000 mm from any solid and from the wall; the counter's dressing overhangs the back counter's solid by up to 205 mm |
| café | support | 12 | tea-set saucers float 25 mm over the counter and cups 13 mm in their saucers; a vase stands 230 mm above the shelf board under it and a calathea 983 mm above the floor (no board there) |
| café | apart | 4 | a jug in a bowl (8.9 mm), a basket in a shelf (74.8 mm), a vase in the display shelves (14.4 mm) |
| store | inside, support, apart | 14, 33, 8 | the florist's shelf dressing overhangs and floats or sinks (up to 81 mm); `shrub_03` pots sink up to 41 mm or float up to 20 mm; vases and baskets cut into `Shelf_01` (up to 16 mm) |
| street | inside | 23 | the terrace's table-and-chair sets overhang their crossed table solids by 235–285 mm (the chairs have no solid); `shrub_02` foliage spills 214–377 mm past its planter's solid; street lamps overhang their post solids by 57 mm |
| street | support, apart | 15, 1 | `shrub_02`'s rest plane stands 278–629 mm above the ground under it (planted by its bounds, not its rest plane); the manhole cover's flange stands 43.8 mm above the road (placed at +5 mm, as the audit expected); a planter's pot cuts a terrace chair (36.9 mm) |

The street's lamps and terrace sets, and the café's and store's shelving, are content (the place files' solids and
the client's dressing). They are owed a fix together, in both towns, by the world lane. The fix has two parts: solids
for the shelving and the chairs, and placement by declared rest planes and drawn support instead of hand-set heights.

*The content fix* (S36-P5c, `.structured-coding/plans/mvp1/pr-s36-p5c-content-fixes.md`). All 58 findings are fixed
in both towns and removed from `contact.json`. Placement: `SliceProps.put` stands a prop by its plane (true lowest
vertex, or a `ground` mount's rest plane) at the caller's height, then `SliceSettle.settle`
(`clients/3d-spike/scripts/slice/settle.gd`) moves it onto the drawn surface under it by the probe's own nine samples
(Godot's `TriangleMesh`, meshes under the same parent, nearest hit, at most 0.30 m); pots and troughs get soil
(`SliceProps.potted`). Solids: the café's back-wall dresser, the store's floor plants and door pot, the terrace chairs
(inside each table's east-west box), the lamp bases, the A-board, the planter boxes with their shrubs and the display
shelves' whole units, each with a scene collider. Dressing: moved onto its boards, into the display shelves' bays and
onto table tops (`furnishings.yaml` and the slice's scripts). Scratch nightly 39549116523: `contact-scene: 6 places,
394 props; 0 failing; 0 recorded findings still open`; its social-cafe dump (197 props) is the shipped fixture
`tests/fixtures/props-social-cafe/`.

## 19. The 2D walk sheets (`walk-sheets`, PR vf-2d-walk-cycle)

The 2D client draws a walking person from one atlas per body, rendered from the 3D client's own poses, so the 2D
legs move through the same cycle as the 3D body (`.structured-coding/plans/mvp1/pr-vf-2d-walk-cycle.md`).

1. `cast.py ground --dump-pose --out <dir>` writes `<dir>/poses/<id>.json`. Besides `stand`, `stride_a` and
   `stride_b`, each dump holds `walk_cycle` (every frame of the one `Walk` cycle the probe plays, 30 fps, after the
   client's retarget, `Posture` and ground contact), `walk_cycle_m` (the floor distance one cycle covers at the
   body's own clip speed: speed × cycle length) and `body_scale` (world metres per unit of the export).
2. `cast.py walk-sheets --poses <dir>/poses --out <scratch> [--only ID …] [--frames 12] [--write]` runs
   `blender/render_sprites.py --walk-frames N` for each body, from the export and stature its two-frame sprites were
   rendered from, and converts the atlas to lossless WebP with `cwebp` (libwebp; Homebrew, apt `webp`, or the
   Windows libwebp binaries). `--write` copies `<id>_walk.webp` into `presentation/mineworld-default/2D/art/cast/`,
   writes `art/provenance/cast_<id>_walk.json` and binds `cast_<id>_walk` in `assets/asset_bindings.yaml`.
3. The atlas: rows are the views `down`, `down_right`, `right`, `up_right`, `up` (0°, 45°, 90°, 135°, 180° between
   the walk and the direction toward the camera; all face screen right, and the client mirrors three of them);
   columns are the `Stand` pose, then N poses evenly spaced over the cycle starting at the largest
   left-foot-forward stride. Every cell has one size; the scale is the standing body's (pixel height = stature ×
   64) and the anchor is the armature origin on the floor, so the sheet keeps the 3D body's bob and sway.
4. **Foot drift as drawn** (`foot_drift_mm` in the sidecar, reported, not judged). G-4w's reading on the N drawn
   frames: a foot is planted while its lowest vertex is within 10 mm (`floor.float.planted`) of the floor; from
   drawn frame k to k+1 its lowest vertex is followed against a floor that moves back by `walk_cycle_m / N`. Per
   foot: the worst single step (`step_max_mm`), the worst stance (`stance_mm`, the steps of one stance summed) and
   the number of planted frames. Within one held frame the drawn foot moves with the body by up to
   `walk_cycle_m / N` (`hold_slide_mm`): that is the cost of drawing N frames.

`tests/test_walk_sheets.py` checks every committed sheet against its binding and sidecar.
