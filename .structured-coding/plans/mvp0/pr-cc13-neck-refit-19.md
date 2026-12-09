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
| C1 | this design | [x] | N/A (docs) | [ ] |
| C2 | `pose_sheet.gd` P-8 neck profile shot | [ ] | [ ] a before sheet renders it | [ ] |
| C3 | the 19 re-fitted `.gltf`/`.bin` | [ ] | [ ] compare + texture SHA per body | [ ] |
| C4 | neck blocks, findings removed, 2D walk sheets | [ ] | [ ] ground judged, check_cast, mutants | [ ] |
| C5 | PIPELINE §15.3, step-26 F-S26-13, this ledger's evidence | [ ] | [ ] check_doc_headings | [ ] |

## 6. Evidence

(filled during execution)
