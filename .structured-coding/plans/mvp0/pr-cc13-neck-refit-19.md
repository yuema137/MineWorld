# PR CC-13 refit — the 19 named Persons fitted before the neck fix, re-fitted through `fit_bind.py`

**Lifecycle:** DESIGN FROZEN 2026-12-08 under the operator ruling "现在就重新贴合 19 人" (2026-12-08, relayed by the
coordinator). The method is the one #662 froze and merged for Wes Calloway (PIPELINE.md §15.3, "The fit"); this PR
applies it to the remaining bodies and adds no new mechanism. Scope, invariants and acceptance below are frozen;
progress and evidence stay writable.
**Parent:** [`step-26-cast.md`](step-26-cast.md) §14 F-S26-13, F-S26-14 · [`docs/MVP.md`](../../../docs/MVP.md)
§13.4 **B-4** · **Origin:** PR #662 (Wes, the fit fix and CC-13), PR #666 (the estimator's validation, CC-13b on real
LFS bytes) · **Base:** `origin/main` `be60c2bec` · **Branch:** `fix/cast-neck-refit-19c` · **Lane:** cast / NPC.
**Credits:** none (no Meshy, no image calls; every re-fit starts from the body's existing Meshy download).

## 1. The problem, measured

`tools/character_pipeline/neck_reference.json` excuses 22 CC-13 readings on 19 bodies, all fitted before #662's fix
(the midspan step then moved the head joint alone, so the Neck -> Head bone left CharMorph's direction):

- `neck.tilt_deg` (CC-13b), all 19: Alice 25.9, Bob 19.0, Bruno 19.6, Carol 22.8, Celia 23.9, Dario 22.2, Dev 22.8,
  Elin 26.1, Erin 24.8, Felix 17.3, Finn 29.3, Grace 27.3, Greta 27.3, Hana 24.3, Hugo 23.4, Ines 27.6, Ivan 25.7,
  Nils 23.8, Otto 22.5 deg, against CharMorph's 20.7 +/- 1.0.
- `neck.stand_change_mm` (CC-13a), three: Felix −16.6, Greta +17.5, Nils +16.0 mm, against 1 SD of ANSUR II D20
  scaled by stature.

Godot's rest fixer (`fix_silhouette`, 15 deg) re-rests each of these necks by its own tilt, so in the `Stand` loop the
head stands up to 11.1 deg chin up from its authored pitch (Finn, Grace, Greta, Ines 7–11 deg). B-4 requires every
named Person to pass CC-13 and no neck to look wrong in the trial.

## 2. The fix (no new code in the fit)

Each body is re-run through `cast.py run --fit <fit.yaml> --download <its Meshy download>` (stages 6–10) with the
committed `fit.yaml` and `blender/fit_bind.py` unchanged. The fit then keeps CharMorph's Neck -> Head direction and
moves the neck and head as one piece (#662). The export's `.gltf` and `.bin` replace the committed ones; the texture is
committed only if it changed (it is expected not to). Then, as in #662:

1. `cast.py ground --only <19> --out <scratch>` judges the new bodies (Godot 4.7, headless, the root uv environment
   with libigl, so G-9w can look).
2. `cast.py ground --from-judged <out>/judged.json --write --write-keys neck` records only the neck block.
3. `cast.py walk-sheets --only <19> --write` re-renders each 2D walk sheet from the new body.
4. The 22 findings are removed from `neck_reference.json`; nothing else in it changes.

**Tooling addition (evidence only).** `godot/pose_sheet.gd` gains one shot, `P-8_neck-side`: the head and neck in
profile, the same 2.5 m camera and field as `P-8_face`, centred on the Head joint. The operator's neck review needs a
profile close-up; `P-1_side` frames the whole body. No gate reads the new frame.

## 3. Invariants (frozen)

- I-1 No CC-13 bound, tolerance, reference value or SLACK changes; no finding is added, widened or re-valued.
- I-2 The mesh and the texture are unchanged: `cast.py compare` against the committed body within §7's parity
  bounds and the base colour byte-identical. Only the Neck and Head joints and the weights the bind derives move.
- I-3 Every other recorded reading is unchanged on every re-fitted body: G-4w and G-9w (`ground` blocks other than
  `neck`, `ground_findings.json`), CC-11, and the S34-f sit-gate rows. If a re-fit moves one, the dependent action
  stops and the evidence goes back to the coordinator; no accepted finding may grow (no-interpenetration rule).
- I-4 No body passes by an edited input: `fit.yaml`, the landmark map, `fit_bind.py` and the downloads are untouched.
  A body that cannot pass without changing a frozen bound or the body itself is reported with evidence, not worked
  around.

## 4. Acceptance

- A-1 `scripts/check_cast.py` PASS with `neck_reference.json` holding no `findings` entry for any of the 19, and its
  `--self-test` PASS. CC-13b's tilt re-read from the real inverse bind matrices (LFS present locally; CI `fast` pulls
  every body because `neck_reference.json` changes, `scripts/ci_cast_lfs.py`).
- A-2 Per body, before/after: tilt, standing link change, head pitch in the `Stand` loop.
- A-3 Per body, before/after stills by the real pipeline (`cast.py pose-sheet`, Godot windowed): `P-8_face` (front
  close-up) and `P-8_neck-side` (profile close-up), at
  `/Users/yuema137/mineworld-demos/progress/visual/evidence-20261208/neck-refit/<id>-{front,side}-{before,after}.png`.
  The progress page itself is the coordinator's.
- A-4 Planted mutants, each caught by `check_cast.py`: (a) one body's old `.gltf`/`.bin` restored with its finding
  absent; (b) a re-fitted body's recorded `stand_mm` moved past the CC-13a bound.
- A-5 pytest `test_ground`, `test_pipeline`, `test_gates`, `test_walk_sheets`; ruff on touched Python.

## 5. Commit plan

| # | Commit | Implementation | Validation | Review |
| --- | --- | --- | --- | --- |
| C1 | this design | [x] | N/A (docs) | [x] self-review against #662 |
| C2 | `pose_sheet.gd` P-8 neck profile shot | [x] | [x] 38 sheets render it | [x] |
| C3 | the 19 re-fitted `.gltf`/`.bin` | [x] | [x] parity + texture SHA per body | [x] |
| C4 | neck blocks, findings removed, 2D walk sheets | [x] | [x] ground judged, check_cast, mutants, pytest 287 | [x] |
| C5 | PIPELINE §15.3, step-26 F-S26-13, this ledger's evidence | [x] | [x] check_doc_headings | [x] |

## 6. Evidence

**Re-fit (C3).** `cast.py run` (Blender 5.2.2 LTS) for each of the 19, run id `r1`, scratch
`/Users/yuema137/mineworld-worktrees/cast-scratch-refit19c/refit/`. Every export is byte-identical to the
2026-12-01 scratch re-fit of the abandoned branch `fix/cast-neck-refit-19b` (same `fit.yaml`, same stage scripts):
the pipeline reproduces. Parity against the committed body (mwcast's GLB readers): equal triangle, vertex and joint
counts; the only joint that moved is `mixamorig:Head`; vertices identical within 0.0001 mm except Carol Mensah
(5 vertices beyond 0.01 mm, at most 0.88 mm) and Grace Liu (29 vertices, at most 1.17 mm); base colour
byte-identical on all 19. The weights move with the Head joint (max delta 0.08–0.22), as the bind derives them.

**N1 (red-team review, 2026-12-08): the cause of Carol's and Grace's vertex differences, shown.** The first version of
this ledger blamed stage 6's decimation. That was wrong: `blender/gameready.py` has not changed since the bodies were
committed (`811d44bc8`, "all 21 cast bodies re-bound with the bind-time palm frame"). Shown by re-running:
1. The pipeline at `811d44bc8` (detached worktree, same Blender 5.2.2 LTS, same download and `fit.yaml`) reproduces
   the committed `carol-mensah.bin` (`11a958244…`) and `grace-liu.bin` (`23737613a…`) byte for byte.
2. The same `811d44bc8` pipeline with only `blender/fit_bind.py` replaced by today's reproduces today's Carol byte for
   byte (`f4f7fb51a…`). Between the two, `fit_bind.py` changed in #662 (`1985149e2` "the fit moves the neck with the
   head", `6a7616c0c` "the fit keeps CharMorph's neck direction") and in S32-p (`5a786462f`, `486b08b9f`: an opt-in
   `spine_depth: body-centre`, which neither body's `fit.yaml` sets). So the difference is #662's neck fit.
3. Carol's 5 moved vertices sit at 1.24–1.30 m, at the shoulders, weighted mostly to `LeftArm` / `RightArm`
   (0.49–0.58): the export evaluates the bound mesh, and the re-derived weights move these few vertices by ≤ 0.88 mm.
   No gate reading moves for either body (I-3 below).
(`gameready.json`'s `decimate_ratio` reads 0.0 in one run and 2.6e20 in another: the stage reads the modifier's
ratio after the modifier is gone. That is a cosmetic defect of the record, not of the mesh; logged, not fixed here.)

**Gate readings (C4).** `cast.py ground --only <19> --dump-pose` (Godot 4.7.2, headless; the root uv environment with
libigl), then `--from-judged … --write`. Before = the block recorded on `main`; after = this run. Change = standing
link minus bind link, mm, against CC-13a's bound; head pitch = the head's pitch from its authored pose over the
`Stand` loop, + chin up (the protagonist reads 0.2..4.6, Wes after #662 −0.5..3.7).

| Person | Tilt deg (CharMorph 20.7 +/- 1.0) | Change mm (bound) | Head pitch deg | Head joint moved mm | Max vertex delta mm |
| --- | --- | --- | --- | --- | --- |
| alice-moreau | 25.9 -> 20.7 | −5.0..−3.9 -> −5.8..−5.1 (+/- 11.7) | 5.8..10.1 -> 0.6..4.8 | 6.89 | 0.0001 |
| bob-achterberg | 19.0 -> 20.7 | −9.7..−7.5 -> −8.2..−6.2 (+/- 13.1) | −2.4..1.7 -> −0.7..3.4 | 2.94 | 0.0001 |
| bruno-lindqvist | 19.6 -> 20.7 | −6.7..−5.1 -> −6.1..−4.6 (+/- 12.2) | −2.2..2.0 -> −1.1..3.1 | 1.81 | 0.0001 |
| carol-mensah | 22.8 -> 20.7 | −8.4..−6.0 -> −10.0..−7.5 (+/- 11.6) | 0.1..4.4 -> −2.0..2.3 | 3.13 | 0.88 |
| celia-okafor | 23.9 -> 20.7 | −0.8..1.1 -> −2.7..−0.6 (+/- 12.1) | 0.5..4.8 -> −2.8..1.5 | 4.65 | 0.0001 |
| dario-russo | 22.2 -> 20.7 | −4.8..−2.0 -> −6.7..−3.6 (+/- 12.8) | 0.4..4.5 -> −1.1..3.0 | 2.29 | 0.0001 |
| dev-raman | 22.8 -> 20.7 | −1.4..0.3 -> −2.7..−0.7 (+/- 12.2) | 2.0..6.1 -> −0.1..4.0 | 3.16 | 0.0001 |
| elin-berg | 26.1 -> 20.7 | 0.1..1.0 -> −3.9..−2.5 (+/- 10.7) | 4.4..8.4 -> −1.0..3.0 | 7.07 | 0.0001 |
| erin-walsh | 24.8 -> 20.7 | −2.7..−1.3 -> −3.7..−2.6 (+/- 11.4) | 1.2..5.5 -> −2.9..1.3 | 5.69 | 0.0001 |
| felix-okafor | 17.3 -> 20.7 | **−16.6**..−12.5 -> −11.8..−8.4 (+/- 13.0) | −4.6..−0.6 -> −1.2..2.8 | 6.52 | 0.0001 |
| finn-halvorsen | 29.3 -> 20.7 | 1.4..2.6 -> −2.4..−1.1 (+/- 12.6) | 6.7..10.8 -> −1.9..2.2 | 10.10 | 0.0001 |
| grace-liu | 27.3 -> 20.7 | −3.9..−2.4 -> −7.5..−5.6 (+/- 11.2) | 5.9..10.0 -> −0.8..3.3 | 8.33 | 1.17 |
| greta-novak | 27.3 -> 20.7 | 10.4..**17.5** -> −5.5..2.9 (+/- 11.3) | 7.1..11.1 -> 0.3..4.3 | 8.33 | 0.0001 |
| hana-sato | 24.3 -> 20.7 | −4.2..−2.9 -> −6.7..−4.9 (+/- 12.2) | 2.9..7.2 -> −0.7..3.5 | 5.13 | 0.0001 |
| hugo-marchetti | 23.4 -> 20.7 | −3.5..−1.8 -> −3.7..−2.5 (+/- 12.0) | 2.0..6.1 -> −0.8..3.3 | 3.99 | 0.0 |
| ines-duarte | 27.6 -> 20.7 | −6.5..−4.7 -> −5.9..−5.2 (+/- 11.7) | 6.9..11.1 -> −0.1..4.2 | 8.63 | 0.0001 |
| ivan-petrov | 25.7 -> 20.7 | 2.2..3.6 -> −1.7..0.2 (+/- 12.1) | 5.0..9.2 -> −0.3..4.1 | 6.67 | 0.0001 |
| nils-aaltonen | 23.8 -> 20.7 | 5.6..**16.0** -> −4.6..6.6 (+/- 13.2) | 1.4..5.7 -> −1.8..2.5 | 4.53 | 0.0001 |
| otto-brandt | 22.5 -> 20.7 | −4.2..−2.3 -> −4.9..−3.2 (+/- 12.2) | 2.3..6.6 -> 0.4..4.7 | 2.82 | 0.0001 |

Bold: a reading that failed before (excused by a finding). After, every tilt is 20.7 and every change is inside its
bound; all 22 findings are removed and `neck_reference.json` holds `"findings": {}`.

**I-3, other recorded readings.** Every key of every re-fitted body's `character.yaml` outside `ground.neck` compared
between `main` and the new run: 18 bodies identical. Alice Moreau: `ground.arms.stand.limb_mm` 58.6 -> 58.5,
`hand_mm` 68.0 -> 67.9 (both shallower), and the frame index of the walk's and jog's lowest point (28 -> 29,
27 -> 0; the depth unchanged). The full blocks are recorded as measured. `ground_findings.json` unchanged; CC-9,
CC-10, CC-11 pass.

**Deviation DV-1 from I-3 (N2, accepted by the red-team review 2026-12-08).** I-3 says a re-fit that moves another
recorded reading stops the dependent action and goes back to the coordinator. Alice's arm depths (0.1 mm shallower)
and the low-point frame index (an argmin tie between frames of equal depth; 27 -> 0 is the loop wrapping) moved, and
the lane recorded them and continued instead of stopping. The change is benign (clearance improved, no depth moved);
the review accepted it after the fact. Recorded here as the deviation it is.

**I-3, the S34-f sit gates.** `cast.py sit-gates --zones` over every body: every gated row of the 19 (ROM, ground,
G-13, shoulder girdle, cuts) is unchanged. Zone readings move on 5 bodies: `trunk_back_mm` (the farthest hips-to-neck
vertex behind the pelvis point, so it includes the re-weighted neck) by at most 3.6 mm (Celia, Dario, Erin, Grace,
Hugo), arm zones by at most 0.3 mm. In `clients/3d-spike/assets/characters/sit_zones.json` three reaches change, all
on the 0.45 m seat: `arm_lateral_by_forward_m` band −0.20 0.2281 -> 0.2296 m, `trunk_back_by_height_m` band 0.75
0.1338 -> 0.1372 m, and Grace's `arm_right_m` 0.3064 -> 0.3066 m.

**Re-recorded (review condition, option (a), coordinator 2026-12-08).** First kept out of the PR as bounded discovery
D-1 (furniture clearance is the sitting lane's). The review found that leaves `main` data-inconsistent: `pieces.gd` and
`streetscape.gd` place benches from these zones, so a trunk reaching 3.4 mm further back than the zones say could
meet a backrest placed from the old ones. So, in this PR:
- `cast.py sit-gates --zones --write` over every body recorded the five bodies' zones and `sit_zones.json`.
- The `sit_zones.json` pin in `tools/cli/tests/fixtures/seat-surfaces.json` is re-recorded, with a `repins` entry in
  #783's format (#783 is not merged yet; the two `repins` blocks are merged when it lands). Of the three changed
  reaches, the trunk band 0.75 m lies above every back slat (0.055–0.385 m over the seat), so it moves no back; the
  arm band and Grace's arm move a standard's clearance by at most 1.5 mm; none is a seat height, seat depth or
  drawing anchor.
- `client_sit_checks` (`sit_pose_check`, the pin's step 4) and the `--sit-points` item 4 run on the refit bodies:
  results below.

**Reproducibility of the zone probe.** Two full `sit-gates --zones` runs (2026-12-08, one hour apart) write
byte-identical records for every body, so the probe reproduces itself. Wes Calloway's recorded girdle rows
(`clavicle_zero_deg` −9.72 / −7.88 recorded, −9.39 / −7.69 now) differ by up to 0.3° from both runs though his body is
untouched here: the record on `main` is stale. It was written by #608 (squash-merged 2026-12-07); which change on
`main` it predates is not established (candidates: #662's re-fitted Wes, 2026-12-01; #738's `Stand` loop read
through `Human`, 2026-12-06). It is re-recorded here and passes CC-14. The coordinator's note asked for "not fully reproducible"; what the runs show is narrower:
the probe repeats exactly, and one record on `main` was stale.

**Validation.**
- `cargo test -p mineworld-cli --test client_sit_checks -- --ignored` (through `with-slot.sh`, 2026-12-08): 6 pass,
  1 FAIL, `sit_pose_check`, on exactly `main`'s pre-existing stale pins that #783 re-pins (`furnishings.gd` and the
  five Lakeside place files); the `sit_zones.json` pin re-recorded here passes ("measurement source unchanged" is not
  reported for it). INCONCLUSIVE for the whole test until #783 lands; PASS for this PR's pin.
- `--sit-points` with item 4 (`uv run --locked python scripts/ci_godot.py slice --limit 10800 --world=lakeside
  --sit-points --slice-seat-clips=groups --slice-seat-bodies=<the 19>`, through `with-slot.sh`, on this PR's head
  with the re-recorded zones): **PASS**, "all seat checks pass" (1570 s). Items 1–3, 5: 551 rows, 0 failures, 87
  seated-feet rows cut by reach. Item 4: 114 body runs, 0 FAIL rows, every play's deepest 0.0 mm, 23 points cut
  (never counted as passes). A partial run by its own label (`FILTERED`, 19 bodies), not the full gate.
  Baseline, the same command on `main` (`be60c2bec`, `main`'s bodies and zones): also PASS (1680 s), the same 551
  rows, 87 feet cut, 114 body runs, 23 points cut, 0 FAIL rows. Every (point, body) play is in both runs, and none of
  the 114 plays' deepest reading changed (0.0 mm in both). The refit and the re-recorded zones change no seat
  check on Lakeside.
- `scripts/check_cast.py`: PASS (exit 0); with `MINEWORLD_CC13_REAL_BYTES` naming all 19 (every tilt re-read from
  the real inverse bind matrices): PASS. `--self-test`: 62 cases, all as expected.
- Mutant (a): Finn Halvorsen's pre-refit `.gltf`/`.bin` restored, no finding -> FAIL, `CC-13 Neck -> Head tilt 29.3
  deg, CharMorph's is 20.7 +/- 1.0`, `the recorded tilt 20.7 deg is not the scene's 29.3 deg`, and the block
  measured on another `.bin`. Caught.
- Mutant (b): Greta Novak's recorded `stand_mm` moved +9 mm -> FAIL, `CC-13 standing neck link moves +3.5..+11.9 mm
  from the authored one, beyond +/- 11.3 mm`. Caught.
- Coordinator's mutant (2026-12-08, head `170f37393`): `TILT_TOL_DEG` 1.0 -> 10.0 **survived** — `--self-test`
  still 62/62. With every re-fitted body at exactly 20.7°, neither the cast nor any self-test case reached the bound.
  Fixed: four self-test cases pin it (`cast_neck_check._pointer_self_test`): the recorded tilt at the template ± 0.5°
  must pass and at ± 1.5° must fail (66 cases). Re-run, without stale bytecode: 10.0 -> FAIL (both ±1.5 passed),
  1.6 -> FAIL (the same), 0.4 -> FAIL (both ±0.5 failed), 1.0 -> PASS.

**Stills (A-3).** `cast.py pose-sheet` (Godot 4.7.2, windowed), stopped after the P-8 shots, on `main`'s body
(before) and the re-fitted body (after):
`/Users/yuema137/mineworld-demos/progress/visual/evidence-20261208/neck-refit/<id>-{front,side}-{before,after}.png`,
76 files. Finn's side pair shows the chin-up head (6.7..10.8 deg) come level.
