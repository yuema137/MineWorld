# PR S26-ac — standing arms that clear the thigh, then one relaxed hand for every body

**Lifecycle:** DRAFT (2026-11-30). Not frozen. Implementation needs the operator's freeze.
**Ruling:** the operator chose option A on 2026-11-30 ("都按你的推荐"), relayed by the coordinator: re-solve the
standing arm clearance from the measured thigh surface with the existing contact gates, so the hand and arm clear the
thigh together. The relaxed hand then applies to every body through one pipeline.
**Parent:** [`step-26-cast.md`](step-26-cast.md) §14 F-S26-12, F-S26-13 · **Origin:** PR #652 (protagonist 2048²
and the grip's finger axis) · **Base:** `origin/main` after #652 merges · **Lane:** cast / NPC.
**Credits:** none (no Meshy, no image calls).

## 1. The problem, measured

The 100STYLE `Neutral` idle (`DEP-146`) is the `Stand` clip of every body. On the fused cast bodies the skinned arm
crosses the body's own surface. G-9w (`mwcast/gait.py` `limb_frames` → `contact_gates.arm_depths`, libigl winding
number with a confirmed pseudonormal sign) records these readings on `main` (`tools/character_pipeline/ground_findings.json`,
PR S36-CC10). Bound: `self.arm_in_thigh` 5 mm (`contact_tolerances.json`).

| Body | `arms.stand.hand_mm` | Body | `arms.stand.hand_mm` |
| --- | --- | --- | --- |
| bob-achterberg | 95.8 | felix-okafor | 86.9 |
| dario-russo | 88.7 | dev-raman | 85.4 |
| greta-novak | 84.5 | grace-liu | 75.9 |
| ivan-petrov | 74.8 | alba-ferreira | 74.1 |
| otto-brandt | 71.7 | nils-aaltonen | 71.3 |
| alice-moreau | 68.0 | finn-halvorsen | 66.6 |
| elin-berg | 65.3 | celia-okafor | 64.4 |
| ines-duarte | 63.6 | bruno-lindqvist | 63.3 |
| wes-calloway | 63.0 | hana-sato | 61.1 |
| hugo-marchetti | 57.7 | erin-walsh | 50.5 |
| carol-mensah | 32.3 | vera-lindgren | 14.5 |

`arms.stand.limb_mm` (sleeve and upper arm) is recorded too, up to 103 mm (wes-calloway's left upper arm in the trunk).
The worst frames sit in the weight shift (`stand:333`–`339`, `stand:144`, `stand:36`), where the hip pushes out
under a hanging arm.

PR #652 measured what a relaxed hand adds. With Neff & Seidel's hanging hand (AMDO 2006, Table 2, "Angle" +
"Deviation"; MCP 15–21°, PIP 18–25°, DIP 1–12°) bent about the profile's +X, `hand_mm` moved by −6.1 to +5.1 mm.
Eleven bodies went deeper, so #652 shipped without the standing hand (step-26 F-S26-13). The fingers add a few
millimetres; the arm pose is the interpenetration.

## 2. What the deleted stance solver did, and why it was removed (audit)

- **`tools/character_pipeline/godot/stance.gd`** (`0bb06c62`, widened in `1f18a287`, deleted in `a068f980`). Per
  body, it searched abduction (≤ 15°, then ≤ 24°), forward swing (≤ 12°, then ≤ 21°), elbow bend (14/20/26°) and
  forearm twist. The goal was the side clearing the hip by 30 mm, least deviation first. The result was keyed into
  per-body `Stand` clips from each manifest's `stance` block.
- **`clients/3d-spike/tools/stand_pose.gd`** (deleted in `0c419000`). This was the procedural stand's sweep/eval tool
  and the grip solver. The grip constants `GRIP_*_D` are still its recorded output.
- **Why removed** (`pr-s26c-natural-pose.md` §1, operator ruling 2026-10-19; `DEP-146`):
  1. The operator rejected hand-tuned pose numbers and searches as not robust.
  2. The search's palm test could not tell a palm from the back of a hand (180°) and had no joint limits. It twisted
     forearms by up to ±135°, so palms faced outward (Elin right 122°).
  3. It scored a hand ahead of the hip as clearance, so hands hung 147–434 mm forward.
  4. Its clearance instrument was a polar slab outline, which counted a flaring garment as inside (S26-c-pose F-2).
  5. The procedural stand itself was replaced by a recording.
- **Lessons this design must keep** (each becomes an acceptance criterion in §6):
  1. No per-body euler search with authored limits.
  2. Joint limits from anatomy (AAOS ranges, as in the existing CC-11 ROM gate), never from the search.
  3. Clearance measured by the true contact instrument (G-9w), never by a slab or outline.
  4. Clearance never bought by moving the hand forward (CC-11 reach bound) or by turning the palm out (CC-11 palm
     and supination).
  5. The recorded idle keeps driving the motion; a correction removes only the penetration.

## 3. Options (reuse policy: adopt → adapt → extend → build)

| # | Option | What | For | Against |
| --- | --- | --- | --- | --- |
| O-1 | **Runtime contact IK with Godot's own modifiers** (adapt) | A `SkeletonModifier3D` after `Posture` and `GroundContact`. Per arm, per frame, it tests the hand and forearm against a per-body thigh/hip proxy measured from the body's own skinned vertices, as `GroundContact` measures soles (`SkinArrays`). When a point is inside, it moves the wrist target out along the proxy's surface normal by the depth. `TwoBoneIK3D` (the node `FootGrounding` already uses per leg) solves upper and lower arm, with the clip's own elbow as the pole. `LimitAngularVelocityModifier3D` limits the correction rate, as in `FootGrounding`. | The same tool chain as the feet (`DEP-144`, `foot_grounding.gd`). Nothing per body is authored: the proxy is measured. The idle still drives the arm. It works for every body, any later clip and the sitting pose. | It is a new runtime modifier with per-frame cost (22 bodies × 2 arms); `FootGrounding`'s camera-distance stand-down applies. The runtime proxy (capsules or an SDF grid) is not G-9w's winding number, so G-9w stays the judge offline. |
| O-2 | **Offline per-body bake in Blender** (adopt) | Retarget `Stand` per body in Blender 5.2.2 (already pinned by the pipeline). Run an IK chain per arm with a Shrinkwrap/Floor-style target projected out of the thigh mesh, bake, and export one `Stand` per body. | Blender's IK and constraints are mature. No runtime cost. | Blender has no mesh-vs-mesh collision for IK: the push-out still has to be written, either S36-P3's winding-number push-out in Python or a Shrinkwrap target loop. That gives 22 per-body clips in the pack (size) and a second retarget path beside Godot's (`overwrite_axis`). It must be re-baked for every new clip or body. |
| O-3 | **Python push-out on the dump, then IK** (extend) | Reuse `contact.closest` and the winding-number push-out core (S36-P3, `5731ed35`) to compute, per stand frame, the minimal wrist displacement that takes the hand out of the core shell. Fit a per-body correction curve and key it. | It uses the gate's own instrument as the solver: measured equals solved. | It is still per-body keyed data, an offline curve over a recorded loop. A new clip or body needs a re-run, and that is close to the rejected search in spirit. |
| O-4 | **Physics ragdoll / collision solver** (Jolt via Godot physics, MuJoCo) | Colliders on arm and thigh, solved each frame. | General contact. | Heavy for a standing idle; tuning-sensitive (stiffness, damping), which is the hand-tuning the rules forbid; Jolt bodies on bones fight the AnimationTree. |
| O-5 | **Change the recording** | A different idle with arms clear of the thigh. | No code. | `DEP-146` read the open licences: 100STYLE is the only CC BY idle. A different performer still crosses a broad body's thigh. |

Read and rejected: FinalIK and Unity Animation Rigging (other engines, not reusable in Godot); `ikpy` (offline chains,
no mesh contact); SMPL penetration losses (non-commercial licence, as in `DEP-146`).

**Recommendation: O-1.** It adapts the mature pieces the client already runs: Godot `TwoBoneIK3D` and
`LimitAngularVelocityModifier3D`, `SkinArrays`, and `FootGrounding`'s structure. Nothing is authored per body. The idle
keeps driving. G-9w stays the independent offline judge, so the runtime proxy can never hide a defect from the gate.
That is the same separation as F-P4-2, where G-4w judges bodies with grounding off. O-3 remains the fallback if O-1's
proxy cannot reach the bound on the broad bodies (Bob, Dario, Felix), and the switch is brought back as a deviation.

**Open question Q-ac-1 (for freeze).** G-9w today judges assets with the runtime modifiers off (F-P4-2). Clearance
here is a runtime correction, so CC-10 must judge the clip **with** `ArmClearance` on: the drawn pose is what must not
interpenetrate. The asset-only reading stays recorded. Recommendation: judge both, gate on the drawn one.

## 4. Design (O-1)

- `clients/3d-spike/scripts/arm_clearance.gd` (new, class `ArmClearance`, a sibling of `FootGrounding`). It is built
  by `Human` for every body, in the same place and order as `FootGrounding`. Its tunables live in
  `assets/characters/arm_clearance.json`, each with a reason and a source, as `foot_grounding.json` does: clearance
  target = `self.arm_in_thigh` bound (5 mm, read from the tolerances file, not copied), correction rate, stand-down
  distance.
- **Thigh/hip proxy, measured.** At build time, the body's `UpperLeg` and `Hips` dominant vertices (`SkinArrays`,
  CPU-skinned per frame for the few query bones only) give a capsule per thigh along the hip→knee joints. Its radius
  per slice is the 95th percentile of the vertex distances. It is refit only when the body changes. No radius is
  authored.
- **Queries.** The hand and forearm query vertices are those G-9w's `arm_queries` uses, the same selection rule
  ported (outermost layer).
- **Correction.** For the deepest inside query point, the wrist target is moved by depth + clearance along the
  capsule normal, limited to the horizontal plane. The hand never moves forward or up to clear (lesson 4).
  `TwoBoneIK3D` solves `UpperArm`/`LowerArm` with the elbow pole from the clip's elbow. The hand keeps its clip
  rotation relative to the forearm.
- **Joint limits.** After IK, shoulder abduction and elbow flexion are checked against the CC-11 AAOS ranges. A
  frame that cannot clear inside them is left at the closest legal pose and reported (`unreached`), never forced.
- **Order.** AnimationTree → `Posture` (the grip still owns Vera's left arm, so that arm is skipped) →
  `GroundContact` → `FootGrounding` → `ArmClearance`.
- **Then the relaxed hand.** Bring back `HandPose.HANGING` (#652's measured table) keyed into `Stand` and `Sit` for
  every body (#652's `_with_hands`, removed from #652 before merge), after clearance passes on every body.
- **2D.** `cast.py ground --dump-pose --write` and `walk-sheets --write` re-run so the sheets carry the cleared arms
  and the relaxed hand; the dump already includes the client's modifiers.

## 5. Commit plan

### C1 — `ArmClearance`: measured thigh proxy, TwoBoneIK3D correction, its data file
- Goal: the drawn standing arm clears the thigh on every body.
- Scope: `scripts/arm_clearance.gd` (new), `assets/characters/arm_clearance.json` (new), `human.gd` (build it),
  `PRESENTATION.md` (the chain), `pose_sheet.py` COPIED list. Non-goals: the hand pose, the grip, sitting.
- [ ] Port `arm_queries`' selection to GDScript; prove parity on Vera and Bob against the Python one (same vertex set).
- [ ] Thigh capsule fit from `SkinArrays`; record the fitted radii in the probe output.
- [ ] Correction plus `TwoBoneIK3D` plus `LimitAngularVelocityModifier3D`; `unreached` reporting.
- [ ] Validation: a GDScript probe (`tools/arm_clearance_probe.gd`) over every body's 132 sampled stand frames
  prints the proxy depth before and after.

### C2 — G-9w judges the drawn pose; CC-10 on the cleared arms
- [ ] `pose_sheet.gd --ground-only` dumps with `ArmClearance` on (the drawn pose) and off (the asset). `gait.py`
  records both and gates the drawn one (Q-ac-1).
- [ ] `cast.py ground --write` on all 22 bodies. Every `arms.stand.*` finding that now passes is removed from
  `ground_findings.json` (a stale finding fails CC-10 by its own rule).

### C3 — one relaxed hand for every body
- [ ] `hand_pose.gd` gains `HANGING` (Neff & Seidel Table 2, Angle + Deviation); `human.gd` `_with_hands` keys it into
  `Stand` and `Sit` for every body.
- [ ] `cast.py ground --dump-pose --write`, `walk-sheets --write`; pose sheets `P-9` for Vera, Bob and Alba.

## 6. Acceptance (each kills a failure mode)

- **AC-1 (clearance):** on every body of the default pack, the drawn `arms.stand.hand_mm` and `arms.stand.limb_mm`
  are ≤ 5 mm (`self.arm_in_thigh` / `self.limb_in_trunk`), and `ground_findings.json` has no `arms.stand.*` entry
  left. Kills: the correction doing too little; the proxy disagreeing with the gate.
- **AC-2 (no forward escape):** CC-11 reach stays within its recorded bound on every body: fingertips behind the
  thigh front, no more than +5 mm against the pre-PR reading. Kills: clearing by swinging the hand forward
  (lesson 4).
- **AC-3 (no palm-out escape):** CC-11 supination and palm readings stay inside their gates, and the forearm twist
  changes ≤ 5° from the clip's. Kills: clearing by twisting the forearm (the deleted search's ±135°).
- **AC-4 (anatomy):** every frame's shoulder and elbow angles stay inside the CC-11 AAOS ranges; `unreached`
  frames = 0. Kills: illegal joints.
- **AC-5 (the idle still drives):** on a body that already clears (Vera's right arm), the corrected pose equals the
  clip's within 0.5° per joint. On every body, the frame-to-frame arm angular velocity stays ≤ the clip's maximum
  plus the modifier's limit. Kills: a correction that overrides the recording or jitters.
- **AC-6 (mutation):** with `ArmClearance` disabled (a planted flag, like `--no-ik`), AC-1 fails on ≥ 18 bodies.
  Kills: a gate that passes without the fix.
- **AC-7 (relaxed hand, C3):** after C3, every body's drawn `hand_mm` ≤ 5 mm with `HANGING` keyed in, and `P-9`
  shows no finger crossing (no back-face pixels in the hand crop: a pose-sheet check counting pixels whose shading
  normal faces away). Kills: #652's deeper-hand regression.
- **AC-8 (2D = 3D):** `test_walk_sheets.py` passes with re-rendered sheets whose sidecar `pose_sha256` matches the new
  dumps. Kills: two clients drawing different hands.
- **AC-9 (cost):** the slice's frame-time probe (`--frametime`, RL-b protocol) on the crowd view regresses ≤ 0.3 ms
  p95. Kills: an IK too expensive for 22 people.

## 7. Risks

- The capsule proxy may under-read the hip flare on broad bodies. Mitigation: AC-1 is judged by G-9w, not the proxy;
  fallback O-3.
- Clearing the hand moves the sleeve into the hoodie hem (Vera). Mitigation: `limb_mm` is in AC-1.
- `Sit` is out of scope for clearance (the table solve owns the arms). C3 keys the hand into `Sit`, so the seated
  pose sheet (`P-4`) is re-checked.

## 8. Not decided here

- Whether the grip (Vera's left arm) should also run through `ArmClearance`. Recommendation: no; the grip is solved
  on the strap.
- The knuckle crease of a flexed hand (F-S26-12), a weight problem in pipeline stage 8b.
