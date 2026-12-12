# PR S26-ac — standing arms that clear the body core, then one relaxed hand for every body

**Lifecycle:** DESIGN FROZEN 2026-12-06, **revision 5** (§9a): the offline bake replaces O-1's runtime search,
AC-5(b) is restated, AC-10 is moot, AC-11 (blends) is added, and AC-1 excludes the strap-grip arm (§9a.4b).
- **Ruling.** The operator, 2026-12-06 evening, on the coordinator's list (the bake, recommended; AC-1 without the
  grip arm, recommended): "我觉得这些可以都按建议". Relayed by the coordinator the same evening.
- **Where r5 governs.** Wherever §§3–6 (revision 4) and §9a differ, §9a governs. In particular §§4.1–4.3's runtime
  fields, queries and search become the bake's offline instrument (§9a.2).
- **Ruling 2026-12-09 (operator-approved revision, relayed by the coordinator), all as recommended:**
  1. **The stance is accepted:** each arm's measured minimum shoulder abduction per frame (§9a.4a, §9a.4c). The
     look gate is closed. The range is as baked, superseded by ruling 7 below; "12–20°" was an understatement.
  2. **The offline bake is the approved design:** the arm table is baked per Stand frame in the pipeline, and the
     client looks it up (§9a.2). Revision 5 is operator-approved as dated here. This includes the sampled blend
     check (AC-11: G-9w on the Stand ↔ Walk cross-fade; the end of #608's stand-up from sitting is recorded as the
     limitation of §9a.4, since #608 is now on `main`).
  3. **Vera's strap arm** is excluded from AC-1's ≤ 5 mm (§9a.4b). Its 37.2 mm reading is a recorded finding owed
     by the grip lane.
  4. **AC-11's bound is revised** (approved 2026-12-09): per arm, the drawn fade ≤ max(the worse drawn end, the
     asset-only fade) + 0.1 mm (§9a.3, AC-11).
  5. **Walking and jogging arm clearance (#794) is in B-3's scope.** Q-S36P2-2's "recorded, not judged" is lifted
     for arms. This PR stays the Stand PR and lands first; the per-clip offline bake of `Walk` and `Jog_Fwd` follows
     in the next PR, under its own design (G-9w / AC-1 per clip, with an AC-11-style blend rule).
  6. **Grace's AC-11 exception (operator, 2026-12-09, option (a)):** her right arm's Stand ↔ Walk cross-fade reads
     42.0 mm against AC-11's 41.9 mm. It is recorded as a finding at exactly that value
     (`ground_findings.json`, `arms.blend.Right.limb_mm`, 42.0 mm), so any growth fails CC-10. Its single owner is
     S26-ad, the walking and jogging arm bake (design PR #802, tracked by #794). **2026-12-11:** after #787's refit
     and the re-bake, the 22-body run recorded 41.9 mm, at the bound. The finding was removed as stale, then
     **restored at 42.0 mm** under condition C2-1 (§10): at raw precision the fade is 41.950 mm against the walk's
     41.787 mm, 0.064 mm over the slack, and recorded at 0.1 mm it reads 41.9 or 42.0 from run to run. S26-ad
     still judges this fade at its 5 mm transition rule (#802 §2.5).
  7. **The stance's range is the baked one (operator, 2026-12-11, "接受，按实际角度合并", relayed by the
     coordinator):** the stance is the baked minimum abduction, 9.6–26.4° over all 22 bodies. That replaces the
     "12–20°" wording of ruling 1. Most arms fall in 12–20°; the outliers are Ines's right arm (9.6–10.4°) and
     Grace's right arm (25.6–26.4°). Both were already in the tables the operator judged, and #787's refit did
     not change them.
- **The relaxed hanging hand (C3) is not in this PR.** It folds the skin at the knuckles on every body (§9a.4c), which
  is step-26 F-S26-12's weight defect. The tool route is a re-derivation of the hand weights in pipeline stage 8b,
  which re-exports every body: a separate batch, not a pose fix. So every body keeps the clip's default hand pose
  (no finger keys on `Stand`, as on `main`). The tables are baked with that hand, and `hand_pose.gd` is one of their
  inputs, so the C3 change after F-S26-12 makes every table stale in CC-15 until re-baked. AC-7 moves with C3.
- **Revision 4's own lifecycle.** DESIGN FROZEN 2026-12-05 (the operator approved in the primary session: every
  question answered as recommended), revision 4 (2026-12-01). Revisions 2–4 answer red-team review
`_reviews/658-20261130.md` (FREEZE-AFTER-FIXES): H1, H2, M1–M3, L1–L3, then R2-H1, R2-M1 and R3 (the wrist search), listed in §9. Implementation starts in a fresh session
after this design PR merges.
**Ruling:** on 2026-11-30 the operator chose option A ("都按你的推荐"), relayed by the coordinator. Re-solve the
standing arm clearance from the body's measured surface with the existing contact gates, so the hand and the arm clear
the body together. After that, the relaxed hand applies to every body through one pipeline.
**Parent:** [`step-26-cast.md`](step-26-cast.md) §14 F-S26-12, F-S26-15 · **Origin:** PR #652 (protagonist 2048²
and the grip's finger axis) · **Base:** `origin/main` after #652 · **Lane:** cast / NPC.
**Credits:** none (no Meshy, no image calls).

## 1. The problem, measured

The 100STYLE `Neutral` idle (`DEP-146`) is the `Stand` clip of every body. On the fused cast bodies the skinned arm
crosses the body's own surface. G-9w measures this: `mwcast/gait.py` `limb_frames` calls `contact_gates.arm_depths`,
which tests the arm groups `hand`, `sleeve` and `upper_arm` (`ARM_GROUPS`) against `core_shell`. The core shell is the
trunk band plus the faces dominated by the Hips or an upper leg. The test is the libigl winding number, with the
pseudonormal sign confirmed. Each inside vertex is bounded by its closest core face's region: thigh faces by
`self.arm_in_thigh`, trunk faces by `self.limb_in_trunk` or `self.hand_in_trunk`, all 5 mm
(`contact_tolerances.json`).

`main` records two readings per body in `tools/character_pipeline/ground_findings.json` (PR S36-CC10).
`arms.stand.hand_mm` is the hand group:

| Body | `hand_mm` | Body | `hand_mm` |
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

`arms.stand.limb_mm` is the sleeve and upper arm. It is the larger interpenetration: up to 103.4 mm (wes-calloway's
left upper arm in the trunk; Vera's right sleeve 49.5 mm). The worst frames are the weight shift (`stand:333`–`339`,
`stand:144`, `stand:36`), where the hip pushes out under a hanging arm. **Every one of the 22 bodies has at least one
`arms.stand.*` finding**, so no arm of the default pack clears on every sampled frame.

PR #652 measured what a relaxed hand adds. Neff & Seidel's hanging hand (AMDO 2006, Table 2, "Angle" +
"Deviation"; MCP 15–21°, PIP 18–25°, DIP 1–12°), bent about the profile's +X, moved `hand_mm` by −6.1 to +5.1 mm.
Eleven bodies went deeper, so #652 shipped without the standing hand (step-26 F-S26-15). The fingers add a few
millimetres. The arm pose is the interpenetration.

## 2. What the deleted stance solver did, and why it was removed (audit)

- **`tools/character_pipeline/godot/stance.gd`** (`0bb06c62`, widened in `1f18a287`, deleted in `a068f980`).
  - Per body, it searched abduction (≤ 15°, then ≤ 24°), forward swing (≤ 12°, then ≤ 21°), elbow bend (14/20/26°)
    and forearm twist. The target was the side clearing the hip by 30 mm, least deviation first.
  - The result was keyed into per-body `Stand` clips from each manifest's `stance` block.
- **`clients/3d-spike/tools/stand_pose.gd`** (deleted in `0c419000`). This was the procedural stand's sweep and eval
  tool, and the grip solver. `GRIP_*_D` are its recorded output.
- **Why it was removed** (`pr-s26c-natural-pose.md` §1, operator ruling 2026-10-19; `DEP-146`):
  1. The operator rejected hand-tuned pose numbers and searches as not robust.
  2. Its palm test could not tell a palm from the back of a hand (180°) and had no joint limits. Forearms twisted by
     up to ±135°, so palms faced out (Elin right 122°).
  3. It scored a hand ahead of the hip as clearance, so hands hung 147–434 mm forward.
  4. Its instrument was a polar slab outline, which counted a flaring garment as inside (S26-c-pose F-2).
  5. The procedural stand itself was replaced by a recording.
- **Lessons kept** (each becomes an acceptance criterion in §6):
  1. No per-body search with authored limits.
  2. Joint limits from anatomy (the CC-11 AAOS ranges), never from a search.
  3. The true contact instrument (G-9w) judges, never a slab.
  4. No clearance bought by moving the hand forward, or by turning the palm out.
  5. The recorded idle keeps driving the motion; a correction removes only penetration.

## 3. Options (reuse policy: adopt → adapt → extend → build)

| # | Option | What | For | Against |
| --- | --- | --- | --- | --- |
| O-1 | **Runtime contact correction with Godot's own modifiers** (adapt) | A `SkeletonModifier3D`, `ArmClearance`, after `FootGrounding`. It samples the arm query points against per-body signed-distance fields of the trunk and each thigh (§4.1). A shoulder-abduction term takes the upper arm and sleeve out of the trunk. A lateral wrist target, solved by `TwoBoneIK3D`, takes the forearm and hand out of the thigh. `LimitAngularVelocityModifier3D` limits the rate. | The same tool chain as the feet (`DEP-144`, `foot_grounding.gd`). The fields come from the gate's own instrument, so nothing is authored per body. The idle still drives. It works for every body and any later clip. | A new runtime modifier, with a per-frame cost (AC-9). The fields are per-body baked data. |
| O-2 | **Offline per-body bake in Blender** (adopt) | Retarget `Stand` per body in Blender 5.2.2 (already pinned). IK per arm, with targets projected out of the body mesh. Bake, and export one `Stand` per body. | Blender's IK and constraints are mature. No runtime cost. | Blender has no mesh-vs-mesh collision for IK, so the push-out must still be written. 22 per-body clips in the pack. A second retarget path beside Godot's (`overwrite_axis`). Re-bake for every new clip or body. |
| O-3 | **Python push-out on the dump, then key** (extend) | `contact.closest` and S36-P3's winding-number push-out (`5731ed35`) compute, per stand frame, the minimal arm displacement out of the core shell. The result is keyed as per-body curves. | The gate's instrument is the solver. | Per-body keyed data over one recorded loop; a new clip or body needs a re-run. Closest in spirit to the rejected search. |
| O-4 | **Physics collision solver** (Jolt via Godot, MuJoCo) | Colliders on arm and body, solved each frame. | General contact. | Stiffness and damping are exactly the hand-tuned numbers the rules forbid. Bone-attached bodies fight the AnimationTree. |
| O-5 | **Change the recording** | A different idle with arms clear of the body. | No code. | `DEP-146` read the open licences: 100STYLE is the only CC BY idle. Another performer still crosses a broad body. |
| O-6 | **Static per-body shoulder offset** (L3) | Per body, the measured shoulder abduction that clears the body at its worst frame (the §4.3.1 measured search on the fields at the worst frame, not a search over authored limits), applied as `rest_relative` like the grip. | No runtime cost; nothing searched. | One angle for the whole loop. Taken at the worst frame (the weight shift), it holds the arm out on every other frame. Taken anywhere else, it fails the worst frame. AC-5 (the idle drives) fails by construction. Kept as the fallback only if AC-9 fails. |

Read and rejected: FinalIK and Unity Animation Rigging (other engines); `ikpy` (offline chains, no mesh contact);
SMPL penetration losses (non-commercial licence, as in `DEP-146`).

**Recommendation: O-1.** It adapts what the client already runs: `TwoBoneIK3D`, `LimitAngularVelocityModifier3D`,
`SkinArrays` and `FootGrounding`'s structure. Its fields come from the same libigl instrument G-9w judges with. G-9w
stays the independent offline judge on the drawn pose (Q-ac-1, agreed by red team). Fallbacks: O-3 if the fields
cannot reach the bound on the broadest bodies (Bob, Dario, Felix); O-6 if AC-9's cost fails. Either switch comes back
as a deviation.

## 4. Design (O-1)

### 4.1 The body's signed-distance fields: measured, nothing authored (M3)

- **What.** One field per segment that the arms meet: the trunk (core-shell faces dominated by Spine, Chest,
  UpperChest or Hips) and each thigh (faces dominated by an upper leg). These are exactly G-9w's `core_shell` and
  `_thigh_faces` partitions. Each field is a regular grid in its segment bone's bind frame (Hips for the trunk,
  UpperLeg for a thigh). It holds the signed distance to the core shell: libigl `signed_distance` with the
  winding-number sign, the call `mwcast/contact.py` already makes.
- **Who makes it.** A pipeline stage, `cast.py arm-fields`, which writes one small resource per body beside its
  export. The client never computes it. No radius, percentile or margin is set: the field is the body's own surface.
  This replaces revision 1's capsule and its 95th-percentile radius, which the review flagged as a hand-tuned number.
- **Encoding (the default, measured; R2-M1).** The defaults are 10 mm cells, values in whole millimetres clamped to
  a ±60 mm narrow band (beyond it only the sign matters), and delta-encoding along one grid axis before compression.
  - **Why 10 mm is accurate enough.** Trilinear interpolation of a smooth distance field errs by about h²κ/8, where h
  is the cell and κ the surface curvature. For a thigh of radius ≈ 60 mm at h = 10 mm that is ≈ 0.2 mm, far under the
  5 mm bound. Sharp creases (the groin, the hem) err more, so C1's probe measures field-vs-G-9w disagreement over every
  body's sampled frames, and AC-1 is judged by G-9w regardless.
  - **Storage.** One Godot `ImageTexture3D` per segment, `Image.FORMAT_R8` slices, saved as a `.res` with
    `ResourceSaver.FLAG_COMPRESS`. That reuses the engine's resource format and compression; there is no bespoke
    binary.
  - **Runtime.** At load, the delta encoding is undone once into a `PackedByteArray` for CPU trilinear sampling. The
    GPU never samples it.
  - **If a sparse band is ever needed,** use OpenVDB-style tiles: empty 8³ tiles that hold one sign value. Do not
    invent a format.
- **Size, measured** (2026-11-30, `igl.signed_distance` with the fast winding-number sign, on the bind mesh,
  approximate partition by dominant bone, 60 mm padding, zlib level 6 as `package.py compressed_size` uses):

  | Body | cell | raw | zlib | zlib + delta | zlib + band ±60 + delta |
  | --- | --- | --- | --- | --- | --- |
  | bob-achterberg | 5 mm | 3.105 MB | 0.923 MB | 0.647 MB | 0.465 MB |
  | bob-achterberg | 10 mm | 0.393 MB | 0.188 MB | 0.126 MB | **0.094 MB** |
  | alba-ferreira | 5 mm | 2.765 MB | 0.880 MB | 0.615 MB | 0.456 MB |
  | alba-ferreira | 10 mm | 0.351 MB | 0.180 MB | 0.122 MB | **0.094 MB** |

  - Revision 1's "≈ 1.1 MB raw per body" was wrong. Red team's corrected box arithmetic gives ≈ 1.43 MB raw at 5 mm,
    and with the 60 mm padding the measured raw is 2.8–3.1 MB.
  - At 5 mm, even band + delta would cost ≈ 10 MB for 22 bodies, so 5 mm is not used.
  - The default (10 mm, band, delta) costs ≈ 0.094 MB per body, **≈ 2.1 MB for 22 bodies**, under AC-10's 3 MB cap.
  - C1 re-measures the real `.res` sizes, and re-measures the pack's base: 239.1 MB was measured on #652's branch
    before later merges.
- **Why bone-frame grids are valid.** In the idle the trunk and thighs move nearly rigidly with their bones. The
  residual skin deformation is an error in the field, and G-9w on the drawn pose (AC-1) catches it.

### 4.2 Queries

The client samples G-9w's own query vertices: `arm_queries` (`hand`, `sleeve`, `upper_arm`; outermost layer;
Hips→Neck range), ported to GDScript. C1 proves the vertex sets are identical on Vera and Bob. They are CPU-skinned
per frame for those bones only, through `SkinArrays`, as `GroundContact` does for soles.

### 4.3 Correction (H1, M1)

Two terms, in order, per arm:

1. **Shoulder abduction (upper arm and sleeve out of the trunk; H1, R2-H1).**
   - θ is the smallest abduction along the arc (`UpperArm` rotated outward about the body's forward axis, through
     the shoulder joint) at which **every** `upper_arm` and `sleeve` query point's sampled trunk-field distance is
     ≥ c (5 mm).
   - It is a 1-D search on measured data, not assumed monotone (revision 4): a coarse scan of [0, the remaining
     AAOS abduction range] in 2° steps, then bisection to 0.1° inside the first scanned interval that clears. 2° moves
     a point about 0.25 m from the shoulder (the distal upper arm and sleeve) by about 9 mm, one field cell. It is not
     a search over authored limits.
   - Revision 1's closed form, θ = asin((d+c)/r), was exact only for a vertical arm, a purely lateral normal and one
     inside point. The search handles all four cases red team listed:
     - a normal with little lateral component;
     - a non-vertical hanging angle;
     - (d+c)/r > 1 near the shoulder;
     - a shallower point at a smaller radius binding first.
   - If no angle inside the AAOS range clears every point (for example, a sleeve in front of or behind the trunk,
     where abduction moves it nearly tangentially), the frame keeps θ = 0, is reported `unreached`, and is never
     forced to the range limit.
   - It is applied as a rest-relative additive rotation after `Posture`. Abduction only: no forward swing, no twist.
2. **Lateral wrist target (forearm and hand out of the thigh; M1).**
   - The wrist target moves along the body's lateral axis only (left or right in the body frame, outward). Its
     offset s is the smallest at which **every** `hand` and `sleeve` query point's sampled thigh-field distance is
     ≥ c (5 mm). This is the same measured search as step 1 (revision 4, red team R3).
   - **Why not the gradient.** Revision 3 used the field gradient. Inside the ±60 mm band's clamp, the gradient is
     zero and the push direction is undefined, yet hands sit up to 95.8 mm deep (Bob). The search reads only
     distances, and a clamped reading of −60 mm is still correctly "not clear".
   - **Search.**
     - Monotonicity is not guaranteed: a hand can leave one thigh face and meet the hip's flare further out. So the
       search first scans the bracket coarsely in 10 mm steps, the field's cell.
     - The bracket runs from 0 to the largest offset whose `TwoBoneIK3D` solution keeps shoulder abduction and elbow
       flexion inside the CC-11 AAOS ranges.
     - Bisection to 1 mm then runs only inside the first scanned interval where every point clears.
   - If no scanned offset clears inside the cap, the frame keeps s = 0, is reported `unreached`, and is never pushed
     to the cap.
   - **Forward and vertical components are 0.** The hand never moves forward, backward or up to clear (lesson 4).
   - `TwoBoneIK3D` solves `UpperArm`/`LowerArm`, with the elbow pole from the post-abduction elbow. The hand keeps
     its clip rotation relative to the forearm.
3. **Trunk re-check.** `TwoBoneIK3D` rewrites `UpperArm`, so after the wrist solve the `upper_arm` and `sleeve`
   points are sampled against the trunk field again.
   - If any is closer than c, step 1 runs once more from the IK's pose, then step 2 once more. At most two rounds.
   - A frame still inside after two rounds is `unreached`.
4. **Limits.** After both terms, shoulder abduction and elbow flexion are checked against the CC-11 AAOS ranges. A
   frame that cannot clear inside them stays at the closest legal pose and is reported `unreached`, never forced.
5. **Skipped:** Vera's left arm (the strap grip owns it, `Posture.holding_strap`).

### 4.4 Tunables and their sources (M3)

`assets/characters/arm_clearance.json` holds no new number. Every entry is a reference, resolved at load and refused
if missing:

| Key | Source | Value today |
| --- | --- | --- |
| clearance `c` | `contact_tolerances.json` `self.arm_in_thigh` / `self.limb_in_trunk` `bound_mm` | 5 mm |
| `max_arm_deg_per_s` | `foot_grounding.json` `max_leg_deg_per_s`, by reference: the same reason (twice the fastest normal joint swing; stops pops, not motion), and the same `inconclusive` status, closed by AC-5's measurement | 720°/s |
| stand-down distance | none by default (M2 policy below); fallback `foot_grounding.json` `ik_distance_m` by reference | — / 20 m |
| field cell and band | §4.1: the measured accuracy (h²κ/8 ≈ 0.2 mm at 10 mm) and size (≈ 0.094 MB per body) | 10 mm, ±60 mm |
| joint limits | CC-11's AAOS ranges (`stand_gates.gd`) | as recorded |

### 4.5 Order, statefulness, distance (M2)

- **Order:** AnimationTree → `Posture` → `GroundContact` → `FootGrounding` → `ArmClearance`.
- **Distant arms: no stand-down by default.** The correction is a few field samples per query point per frame, so
  the default is to run it at every distance. If AC-9 fails, the fallback stands down beyond `ik_distance_m` (20 m).
  There one pixel spans 26 mm at 70° vertical FOV and 1080 rows (that file's reason). The uncorrected crossing is
  accepted only beyond that distance. That is an explicit visual trade-off, recorded in the PR and brought to the
  operator before it ships.
- **The gate forces the modifier on.** `pose_sheet.gd --ground-only` gains `--arm-clearance on|off`. The judged
  dump runs with `ArmClearance` forced on, ignoring any stand-down.
- **The gate runs statefully.** The rate limiter carries state between frames, so the dump plays the `Stand` loop
  **continuously from frame 0 through two full loops (2 × 394 frames)**, modifier on, and judges the second loop.
  That includes the wrap from frame 393 to 0. The 132 sampled frames are read from that continuous run, never posed
  in isolation. The same protocol, with the modifier off, gives the asset-only reading, which stays recorded.

### 4.6 Then the relaxed hand

`hand_pose.gd` gains `HANGING` (#652's measured table), and `human.gd` `_with_hands` keys it into `Stand` and
`Sit` for every body (the code #652 removed before merge). This happens only after AC-1 holds on every body.

### 4.7 2D

`cast.py ground --dump-pose --write` and `walk-sheets --write` re-run. The dump includes the client's modifiers, so
the sheets carry the cleared arms and the relaxed hand.

## 5. Commit plan

### C1 — the fields, the queries, `ArmClearance`
- Goal: the drawn standing arm clears the trunk and thighs on every body.
- Scope:
  - New: `mwcast/arm_fields.py`, the `cast.py arm-fields` stage, per-body field resources,
    `scripts/arm_clearance.gd`, `assets/characters/arm_clearance.json`.
  - Changed: `human.gd` (build it), `PRESENTATION.md`, `pose_sheet.py` COPIED, `PIPELINE.md` §15.
  - Non-goals: the hand pose, the grip, sitting.
- [ ] `cast.py arm-fields` writes trunk and thigh fields per body. Its tests check a sphere fixture's field against
  the analytic distance within half a cell. A planted sign flip must fail.
- [ ] Port `arm_queries`; vertex-set parity with Python on Vera and Bob.
- [ ] Abduction term, lateral wrist target with `TwoBoneIK3D`, rate limit, AAOS check, `unreached`.
- [ ] Probe `tools/arm_clearance_probe.gd`: per body, field depth before and after on the continuous two-loop run.
  It also prints field-vs-G-9w disagreement and the field pack size (AC-10).

### C2 — G-9w judges the drawn pose, statefully
- [ ] `--arm-clearance on|off` and the continuous two-loop dump (§4.5). `gait.py` records both readings and gates
  the drawn one.
- [ ] `cast.py ground --write` on all 22 bodies. Every `arms.stand.*` finding that now passes is removed (CC-10
  fails a stale finding).

### C3 — one relaxed hand for every body
- [ ] `HANGING` plus `_with_hands`. `cast.py ground --dump-pose --write`, `walk-sheets --write`, and `P-9` sheets
  for every body of the default pack.

## 6. Acceptance (each kills a failure mode)

- **AC-1 (clearance, hand and arm):** on every body of the default pack, the drawn `arms.stand.hand_mm` and
  `arms.stand.limb_mm` are ≤ their bounds (5 mm), judged by G-9w on the second loop of the continuous run (§4.5).
  `ground_findings.json` keeps no `arms.stand.*` entry.
  Kills: too little correction; a field disagreeing with the gate; a rate limiter that hides or creates penetration
  between samples.
- **AC-2 (no forward escape):** CC-11 reach is no more than +5 mm against the pre-PR reading on every body, and the
  wrist's forward displacement against the clip is ≤ 1 mm on every frame (the projection's 0).
  Kills: clearing by swinging the hand forward.
- **AC-3 (no palm-out escape):** CC-11 supination and palm readings stay inside their gates, and the forearm twist is
  within 5° of the clip's on every frame.
  Kills: the deleted search's forearm twists.
- **AC-4 (anatomy):** every frame's shoulder and elbow angles are inside the CC-11 AAOS ranges, and `unreached`
  frames = 0.
  Kills: illegal joints.
- **AC-5 (the idle still drives; H2).** No arm of the default pack clears on every frame (§1), so this is judged two
  ways:
  - (a) On every frame where every query point of an arm is already at depth ≤ −c in the fields, and has been for
    at least the rate limiter's settle time (`max_arm_deg_per_s` over the correction's last angle), that arm's
    joints equal the clip's within 0.5°.
  - (b) A planted case, using the existing `--plant-arm-adduct` mechanism with a negative value: both arms abducted
    by the smallest whole degree at which the asset-only run reads ≤ −c on every frame of Vera and Bob (measured by
    the probe, not chosen). With the modifier on, the joints equal the planted clip's within 0.5° on every frame.
  - On every body, the arm's frame-to-frame angular velocity is ≤ the clip's maximum + `max_arm_deg_per_s`.
  Kills: a correction that overrides the recording, or one that jitters.
- **AC-6 (mutation; L1):** with `--arm-clearance off`, the drawn run reproduces the pre-PR finding set exactly. All
  22 bodies fail, each `arms.stand.*` reading within 0.1 mm of its `main` finding.
  Kills: a gate that passes without the fix, and a judge that drifted.
- **AC-7 (relaxed hand, C3; L2):** after C3, G-9w `hand_mm` ≤ 5 mm on every body with `HANGING` keyed in. On top of
  that, a finger-crossing check on the `P-9` frames of every body:
  - It counts hand-crop pixels whose surface normal faces away from the camera (a back face drawn because skin
    folded through itself).
  - Threshold: **0 such pixels on more than 4 connected pixels** (the MSAA 4× edge allowance).
  - Self-test: `pose_sheet.gd --plant-finger-cross`, #652's Z-axis curl replayed as a plant, must flag Vera's grip,
    and the real pose must pass.
  Kills: #652's deeper-hand regression and a crossed-finger fold.
- **AC-8 (2D = 3D):** `test_walk_sheets.py` passes with the re-rendered sheets, and each sidecar's `pose_sha256`
  equals its new dump.
  Kills: two clients drawing different arms or hands.
- **AC-9 (cost):** the slice's frame-time probe (`--frametime`, RL-b protocol) on the crowd view regresses ≤ 0.3 ms
  p95 with no stand-down. Otherwise the §4.5 fallback applies, and is brought to the operator.
  Kills: an IK too expensive for 22 people.
- **AC-10 (size):** all 22 bodies' fields together add ≤ 3 MB compressed to `3d.pck` (measured design default
  ≈ 2.1 MB, §4.1).
  - Measured with `package.py export --clients 3d` and the budget's `compressed_size`, against a base re-measured at
    C1 on the real `main`.
  - Raising the cap is a release-budget decision for the operator, not a design detail.
  Kills: a fix that takes the pack's shared headroom.

## 7. Risks

- The bone-frame field may miss the hip's skin flare in the weight shift. Mitigation: AC-1 is judged by G-9w on the
  drawn pose; fallback O-3.
- **Broad bodies whose upper arm stays inside at every legal abduction (R2-H1).** Near the armpit the arm's weights
  blend into the trunk, and no legal abduction may separate the surfaces there.
  - The query already excludes most of that band. `upper_arm` points are only the distal half of the segment
    (`PROXIMAL_T["upper_arm"] = 0.5`), with trunk weight share ≤ `MIX_W` (0.05), within `LIMB_R` (90 mm) of the bone.
    So the armpit's blend region is never asked about.
  - What remains is the distal upper arm of a broad body (Bob, Dario, Felix), which may still read inside at the AAOS
    abduction limit. That frame is `unreached`, AC-4 fails for that body, and implementation stops.
  - The evidence then goes to the operator: per body, the residual depth at the limit and the frames.
  - Two possible answers, both the operator's: the asset is re-fitted (pipeline stages 7–8a, the body's own
    proportions), or that body's residual is a recorded finding.
  - Joint limits are never widened, the query is never narrowed, and a bound is never relaxed to pass.
- Abduction plus the lateral push may put the sleeve into the hoodie hem (Vera). Mitigation: `limb_mm` is in AC-1.
- `Sit` is out of scope for clearance (the table solve owns the arms). C3 keys the hand into `Sit`, so the seated
  pose sheet (`P-4`) is re-checked.

## 8. Not decided here

**Ruled 2026-12-05 (operator, primary session):** every question in this design is answered as recommended. That
covers Q-ac-1 (gate the drawn pose, with `ArmClearance` on, and keep the asset-only reading recorded) and the two items
below: the grip stays outside `ArmClearance`, and F-S26-12 stays a separate follow-up.

- Whether the grip (Vera's left arm) should also run through `ArmClearance`. Recommendation: no; it is solved on
  the strap.
- The knuckle crease of a flexed hand (F-S26-12), a weight problem in pipeline stage 8b.

## 9. Review response (revision 2, `_reviews/658-20261130.md`)

| Finding | Resolution |
| --- | --- |
| H1 `limb_mm` unreachable | Covered, not scoped out: a trunk field (§4.1), `upper_arm`/`sleeve` queries (§4.2), a shoulder-abduction term, the measured search of §4.3.1 (revisions 3–4). AC-1 gates both readings. |
| H2 AC-5 premise false | Vera's right arm fails (14.5 mm hand, 49.5 mm sleeve), and every body has a finding. AC-5 is now judged on already-clear frames plus a measured planted abduction (§6 AC-5). |
| M1 direction | Lateral only. Forward, backward and vertical components are 0 (§4.3.2). AC-2 adds a per-frame forward displacement ≤ 1 mm. |
| M2 distance and statefulness | No stand-down by default; the gate forces the modifier on; two continuous loops including the wrap; the fallback stand-down is an explicit operator trade-off (§4.5). |
| M3 sources | The capsule and its P95 radius are replaced by measured signed-distance fields. Every tunable is a reference to an existing cited value (§4.4). |
| L1 AC-6 count | Reproduces all 22 pre-PR findings within 0.1 mm. |
| L2 AC-7 instrument | Threshold, a planted-crossing self-test, every body's `P-9`. |
| L3 static offset | Listed as O-6 and rejected (one angle cannot follow the weight shift); kept as the AC-9 fallback. |
| R2-H1 abduction formula | Replaced by the measured 1-D search (coarse scan, then bisection) on the field over all query points, capped by AAOS, `unreached` otherwise (§4.3.1). Trunk re-check after the wrist IK (§4.3.3). Armpit risk and its stop rule (§7). |
| R2-M1 size and budget | Arithmetic corrected and measured on Bob and Alba (§4.1). 10 mm cells, ±60 mm band and delta encoding are the default: ≈ 0.094 MB per body, ≈ 2.1 MB for 22. Godot `ImageTexture3D` R8 `.res` storage. AC-10 capped at 3 MB. Base re-measured at C1. |
| R3 wrist push undefined in the band | The gradient push is replaced by the same measured search as the shoulder: the smallest lateral offset at which every `hand`/`sleeve` point clears by 5 mm, a 10 mm coarse scan before bisection (not assumed monotone), capped where the IK leaves the AAOS ranges, `unreached` otherwise (§4.3.2). The shoulder search also scans first (2° steps). The band and AC-10 are unchanged. |

## 9a. Revision 5: the offline bake (DESIGN FROZEN 2026-12-06)

**Status: frozen.** The operator ruled 2026-12-06 ("我觉得这些可以都按建议"), relayed by the coordinator. This
section governs wherever it differs from §§3–6. The look of the resulting stance is still pending the operator's
visual confirmation, a gate before merge (see the header). Red-team view:
`/Users/yuema137/mineworld-worktrees/_reviews/s26ac-ac9-20261206.md` (the bake, under the conditions below).

### 9a.1 Why: AC-9 fails O-1 by two orders of magnitude, and the solve is nearly constant

- **Cost, measured** (`_evidence/s26ac/bench/bench.gd`, Godot 4.7.2 headless, this machine). CPU skinning of the
  ≈ 4,700 query vertices costs 1.5 ms per body-frame. A trilinear field sample costs ≈ 1.3 µs in GDScript. One arm's
  search, with early rejection, still touches ≈ 4,900 samples: the accepting abduction step (≈ 1,440 points), the
  wrist step (≈ 1,960) and the trunk re-check (≈ 1,440). Both arms then cost ≈ 13 ms per body per frame (≈ 25 ms
  without early exit). Each candidate wrist offset also needs its own two-bone solve and re-skin, which
  `TwoBoneIK3D`, a node modifier, cannot provide inside a scan.
- **Budget.** AC-9 allows +0.3 ms p95 for the whole crowd view. §4.5's fallback (stand down beyond 20 m) still runs
  every body inside 20 m, which is the crowd view. O-6 fails AC-5 by construction.
- **What it would take at runtime.** The red team estimates optimised GDScript at 0.3–1 ms per body (subsampling to
  the 10 mm cell, rigid bone-frame points, warm-started search). Only native code (GDExtension) reaches tens of µs.
  That is a three-platform build toolchain, CI and release work: a material dependency this design never scoped.
- **The solve barely moves** (prototype `_evidence/s26ac/proto/proto.py`, `bob.txt`, `vera.txt`, `wes.txt`). It
  used G-9w's own query vertices and core shell, libigl signed distance with the winding-number sign, the 2° abduction
  scan, then the 10 mm lateral scan, on every 33rd Stand frame of a kept dump. Smallest clearing abduction per arm
  over the sampled frames:

  | Body | Left arm | Right arm | Lateral shift | Unreached |
  | --- | --- | --- | --- | --- |
  | bob-achterberg | 14–16° | 16° | 0 mm | 0 |
  | vera-lindgren | (strap grip, skipped) | 12–14° | 0 mm | 0 |
  | wes-calloway (neck-lane dump, 2026-12-05) | 16–18° | 18–20° | 0 mm | 0 |

  Each arm varies by one 2° scan step over the loop, and once abducted the forearm and hand clear the thigh with no
  lateral shift. A runtime solve therefore buys little responsiveness for its cost. The prototype's own limits must
  not carry into the bake: 12 of 394 frames, no bisection, query points rotated rigidly instead of re-skinned.
  So far no body needs more than 20°, well inside AAOS abduction (§7's armpit stop rule did not trigger on these three).

### 9a.2 The revision (smallest diff to §§3–6)

O-1's runtime search is replaced by **O-3 carried out with O-1's measured search**: the same search, run offline in
the pipeline, per body and per Stand frame. The client applies its result.

- **Bake stage** (`cast.py arm-bake`, pipeline only). Per body, per arm (Vera's strap arm skipped, §4.3.5), for
  **every one of the 394 Stand frames** (not samples), it runs §4.3's search in full: the 2° abduction scan with
  bisection to 0.1°, the 10 mm lateral scan with bisection to 1 mm, the trunk re-check (at most two rounds), and the
  AAOS caps. Inputs:
  - the body's measured surface: §4.1's fields, or G-9w's instrument directly; the fields become pipeline-only;
  - G-9w's query vertices, re-skinned per candidate;
  - c from `contact_tolerances.json`.
  It is computed on the **drawn pose**: the AnimationTree, then `Posture` (its constants as shipped), then
  `GroundContact`, exactly as the ground dump draws it.
- **Table.** Per body, per arm, per Stand frame: θ (degrees), s (in rest-hips units, so a uniform scale keeps it
  exact), and the frame's `unreached` flag. A few KB per body.
  - **Input hash:** the Stand clip, the body mesh and skin, the `Posture` constants, `contact_tolerances.json` and the
    bake code. It is recorded beside the table and verified by `scripts/check_cast.py`. A stale hash fails, as a
    `ground` block measured under another tolerance file does.
  - The table is derived data, never hand-edited, the same status as `sit_zones.json`.
  - An `unreached` frame is reported with its residual depth and keeps θ = s = 0. It is never forced to a limit, and
    AC-4 still requires 0 of them.
- **Client** (`ArmClearance`, after `FootGrounding`). Per frame it reads the Stand clip's own playback position and
  interpolates the table between frames. It applies θ (rest-relative abduction about the body's forward axis through
  the shoulder) and s (a lateral-only `TwoBoneIK3D` wrist target, forward and vertical 0), scaled by Stand's blend
  weight. `LimitAngularVelocityModifier3D` then rate-limits the result at `max_arm_deg_per_s`.
  - Cost: O(1) per arm per frame.
  - **Refusal:** a table whose clip hash differs from the playing `Stand` is not applied at all, and the client logs
    it once, naming the body. A stale table never corrects a different recording; the idle keeps driving.
- **Gate (C2) unchanged.** G-9w judges the drawn pose over two continuous loops, modifier on, and the asset-only
  reading stays recorded. G-9w remains the independent judge. The bake's own search is not trusted to pass.

### 9a.3 Acceptance changes

- **AC-1–AC-4, AC-6–AC-8:** unchanged.
- **AC-5(a):** unchanged. A frame whose every query point is already clear by c bakes to θ = s = 0 exactly, and the
  drawn joints equal the clip's within 0.5°.
- **AC-5(b), restated for the bake.** The planted `--plant-arm-adduct` clip (the measured smallest abduction at which
  the asset-only run reads ≤ −c on every frame of Vera and Bob) is **re-baked**: its table must be θ = s = 0 on every
  frame. The client run with the planted clip and its own table must then equal the planted clip within 0.5° on every
  frame. Applying the unplanted table to the planted clip must be **refused** by the clip-hash check, not applied.
  This is the planted stale-table case.
- **AC-5's jitter clause:** unchanged (frame-to-frame angular velocity ≤ the clip's maximum + `max_arm_deg_per_s`).
- **AC-9:** met by construction. The applier's cost is still measured with the slice's `--frametime` (RL-b) on the
  crowd view, ≤ 0.3 ms p95.
- **AC-10: moot.** The fields are pipeline-only inputs and never enter `3d.pck`. Only the tables ship, a few KB per
  body. Their total is reported against the same budget measurement.
- **AC-11 (new, blends).** G-9w is sampled on cross-fade frames, recorded and bounded:
  - Stand → Walk and Walk → Stand: the blend position ramped through the `Locomotion` space at the client's own
    rate, every frame of the ramp dumped full;
  - after #608 lands, its `StandUp` → `move` → Stand end.
  - Bound: `arms.blend.hand_mm` and `limb_mm` are no deeper than the larger of the two endpoint poses' readings
    (Stand drawn and the gait's recorded walk reading) + 0.1 mm. A linear weight cannot be shown to clear a cross-fade
    by c, but it must never make one worse than either end.
  - If the operator prefers not to gate it now, it is recorded only, and the limitation below is stated in the PR.
  - **Revised bound, operator-approved 2026-12-09** (relayed by the coordinator, as proposed):
    - Per arm, the drawn fade's depth is ≤ max(the worse drawn end, the asset-only fade) + 0.1 mm. The
      correction may never make a fade worse than the uncorrected fade, nor worse than either end.
    - Vera's strap-grip arm is excluded from AC-11, as it is from AC-1.
    - Why: the first full run measured drawn fades of 5.5–13.0 mm (hand) on five bodies (alba, carol, grace, hana,
      ivan), at the fade back into Stand, between ends of 0.0 mm. The asset fades on the same bodies read 32.6–75.1
      mm. The correction improves every fade, but an intermediate of two clear poses need not be clear, so the
      frozen bound failed by construction.
    - Implementation: `ground.blend_failures`, judged after the asset-only run on G-9w's per-arm readings
      (`sides`).
    - #608's `StandUp` → Stand end: the table's weight is 0 in every sit state (`Human.stand_weight`), so the
      end of a stand-up is drawn as the asset until `move` resumes. It is recorded here as §9a.4's limitation,
      not sampled.

### 9a.4 What the bake cannot follow (stated limitation)

- **Blends are approximate.** θ and s scaled by Stand's blend weight are a linear guess. They over-correct toward a
  clip whose arms are already out (the walk's swing) and under-correct toward one whose arms are further in (the end
  of #608's `StandUp`). Two Stand instances at different phases in one blend are not represented. AC-11 bounds the
  effect; it does not make a cross-fade clear by c.
- **A new clip, body or `Posture` change needs a re-bake.** The input hash makes a stale table fail `check_cast`, and
  the client refuses it. A forgotten re-bake therefore fails CI and leaves the idle uncorrected, never wrongly
  corrected.
- **Held items** other than Vera's strap do not exist yet. A later held item needs its own table or an exclusion,
  decided then.
- O-1 would have followed each of these live, but it was never proven on blends either: it was judged on the same
  two Stand loops.

### 9a.4a The minimum angle, bisected (the look)

The operator reads the after stills (`_evidence/s26ac/stills/`) as arms held visibly out. Those stills used the 2°
grid's first clearing step, rounded up per arm (Bob 16/16°, Vera R 14°, Wes 18/20°). The prototype was re-run with
bisection to 0.1° inside the first clearing interval, as §4.3.1 specifies, on every 9th Stand frame (44 frames per
arm; `proto/{bob,vera,wes}-bisect.txt`):

| Body | Arm | Min | Mean | Max (the loop's worst frame) |
| --- | --- | --- | --- | --- |
| bob-achterberg | Left | 13.9° | 14.9° | 15.8° |
| bob-achterberg | Right | 14.7° | 15.2° | 15.6° |
| vera-lindgren | Right | 11.8° | 12.4° | 12.9° |
| wes-calloway | Left | 15.2° | 15.7° | 16.3° |
| wes-calloway | Right | 17.4° | 18.8° | 19.4° |

- Bisection saves 0.2–1.9° against the stills, not more. A per-frame bake follows the mean, not the max, so the drawn
  arm sits about 1–2° under the stills on most frames.
- With bisection, Bob needs a 10 mm lateral wrist offset on three of 88 arm-frames (`stand:72` left; `stand:108` and
  `stand:243` right). Elsewhere it is 0.
- What sets the angle is the clearance c = 5 mm outside the core, applied to every `upper_arm` and `sleeve` query
  vertex. These bodies' sleeves sit 50–70 mm inside their own cardigan or jacket front at rest of the idle
  (`proto/*.txt`, "upper"), so a smaller angle cannot clear without changing c (a frozen bound, `contact_tolerances.json`)
  or the asset.

### 9a.4b Vera's strap-grip arm and AC-1 (option (a), FROZEN 2026-12-06)

- G-9w on `main` (`_evidence/s26ac/i704/main2.log`, `cast.py ground --only vera-lindgren`):
  `ground: vera-lindgren: G-9w Left sleeve, stand frames 0–393, 37.2 mm inside the core (bound 5 mm,
  self.limb_in_trunk)`. That is Vera's left arm, the strap grip, on every Stand frame.
- §4.3.5 and §8's ruling keep the grip outside `ArmClearance`, and G-9w tests both of the protagonist's arms
  (Q-CC10-4). So AC-1 ("on every body … `limb_mm` ≤ 5 mm, `ground_findings.json` keeps no `arms.stand.*` entry")
  cannot pass for Vera as frozen, under O-1 or under the bake. Her after still keeps 36.5 mm in that arm.
- **Frozen (a), operator 2026-12-06:** AC-1 excludes the grip arm. Vera's left-sleeve `arms.stand.limb_mm` reading stays a recorded
  finding in `ground_findings.json`, re-worded to name the strap grip, and owed by the grip lane (`Posture.holding_strap`).
  `ground_findings.json` keeps no other `arms.stand.*` entry. CC-10 still fails it if it grows.
- **Alternative (b):** re-derive the grip against the trunk inside this PR. That is out of scope (§8: the grip is
  solved on the strap).

### 9a.4c Evidence after the first bakes (2026-12-06; the look is still the operator's to judge)

- **Real-client stills and clips** of Bob, Wes and Vera, before and after: `_evidence/s26ac/stills-real/`. Each is
  the client's own build with the baked table applied. G-9w on the drawn pose, with the asset-only reading beside it
  (`_evidence/s26ac/g9w3/judged.json`):

  | Body | Asset limb / hand (mm) | Drawn limb / hand (mm) |
  | --- | --- | --- |
  | Bob | 86.6 / 95.8 | 3.9 / 0.0 |
  | Wes | 103.4 / 56.9 | 0.0 / 0.0 |
  | Vera, right arm (her left grip arm keeps 37.2 mm, §9a.4b) | 49.5 / 12.7 | clear / 0.0 |

  On all three: AC-2's forward wrist displacement is ≤ 0.6 mm, and AC-5's arm speed stays under the asset's own. The
  garments render clean, but the stance reads as arms held out, about 15° on Bob and up to 19° on Wes.
- **Would another rotation direction give a more natural pose?** No. Measured with the same instrument and bound
  (`_evidence/s26ac/proto/directions.py`, `dir-bob.txt`, `dir-wes.txt`; 12 Stand frames per body):
  - Shoulder flexion alone needs 31–66° and puts the hand 290–530 mm forward.
  - Rotating the arm chain about the vertical never clears within 90°.
  - The best abduction + flexion combination saves 0–6° of abduction (only on Wes's right arm and Bob's right arm),
    at the cost of a hand 21–86 mm forward, which AC-2 forbids.
  - The binding constraint is the `upper_arm` and `sleeve` query vertices against the wearer's own garment bulk at
    the flank, at c = 5 mm. Once the abduction clears them, the hand ends 66–160 mm clear of the core.
  - So the operator has exactly two levers on the look: the bound on `upper_arm`/`sleeve` vertices against the
    wearer's own garment (`contact_tolerances.json`), or a garment re-fit at the flank. Changing the search
    direction is not one.
- **The hanging hand reads as a claw because the skin folds, not because of the angles.**
  - The drawn finger angles are exactly `HandPose.HANGING` on every body: PIP 18–25°, DIP 1–12°, MCP about 20° added
    to each body's own rest (`_evidence/s26ac/fingers.txt`, seven bodies). The same hand is used everywhere.
  - The skin between the fingers and at the knuckles folds through itself: back-face shards between index and
    middle, and a bunched palm (`_evidence/s26ac/hands/bob_{left,right}_compare.png`, the real client, rest hand
    against `HANGING`).
  - This is step-26 F-S26-12, palm skin weighted to the proximal phalanges, and C3 as written would fail its own AC-7
    fold check. The coordinator is taking a sequencing change to the operator: C3 waits for F-S26-12 (hand weights
    re-derived in pipeline stage 8b).
- **Baking is paused** until the operator rules on the stance. The tables code, the applier, CC-15 and the tests
  stay on the branch. When the 22 bodies are baked, they are baked with whichever hand ships: `hand_pose.gd` is one
  of each table's inputs, so a later hand change makes every table stale in CC-15 until re-baked. The three tables
  baked so far (Bob, Wes, Vera, with `HANGING`) are evidence for the stills and will be re-baked then.

### 9a.5 Commit plan delta

- **C1** becomes: `mwcast/arm_bake.py` (the search, with its fixtures: a sphere field against the analytic distance
  within half a cell, a planted sign flip, and a planted arm that must bake non-zero), the `cast.py arm-bake` stage,
  per-body tables plus input hashes, `check_cast` verification, `scripts/arm_clearance.gd` (the applier and the
  refusal), `assets/characters/arm_clearance.json` (references only, §4.4), `human.gd`, `PRESENTATION.md`,
  `pose_sheet.py` COPIED, PIPELINE.md §15.
- **C2** gains AC-11's blend sampling.
- **C3:** unchanged.

## 10. Execution ledger (writable after freeze)

Branch `mvp0/pr-s26ac-arm-clearance-impl`, worktree `/Users/yuema137/mineworld-worktrees/impl-s26ac`, base
`origin/main` `ee7bf46a5`. Evidence under `/Users/yuema137/mineworld-worktrees/_evidence/s26ac/`.

**Status:** C0 landed on `main` through its own PR (#717). C1 stopped at AC-9 (O-1's runtime cost) until the
operator froze revision 5 on 2026-12-06. C1 onward is implemented on this branch to §9a; the branch was rebuilt on
`origin/main` `a7559b9d7` without a duplicate of C0. **2026-12-09:** C1–C2 complete, every AC evidenced below; AC-11
fails on one arm (Grace's right, by 0.1 mm beyond the slack), recorded as a finding owed by S26-ad (#802) under
header ruling 6. C3 is out (#789). **Before merge (#801 red-team condition 2):** #787 merges first; then this
branch merges `main`, re-bakes the 19 re-fitted bodies' tables, re-records every neck block with the tables applied
(dropping this branch's Felix and Greta neck findings), and shows all 19 within bounds. **Done 2026-12-11**,
§10 "Condition 2".

### C0 — issue #704: the record path, reproducible by one command (bounded tooling fix, before C1)

- **Finding.** Not drift on `main`. `uv run --locked python tools/character_pipeline/cast.py ground --out <dir>
  --only vera-lindgren bob-achterberg` on `ee7bf46a5` reproduces the recorded `ground`, `ground.arms` and
  `stand_gates` blocks exactly, hash included (`i704/main2/judged.json`, `i704/compare.py`: 0 differences except
  `ground.neck.stand_change_mm`, which the code produces and the records lack; the neck lane's CC-13a field, not
  this PR's). #704's run was on #608's branch with `/opt/homebrew/bin/python3.12`: its scratch project did not
  compile (`Identifier "SkinArrays" not declared`, `Failed to load script "res://pose_sheet.gd"`,
  `sit_chair_lib.glb` not found), so every body stood unanimated and unlifted (rest = stand lo = stand hi =
  −17.7 mm) with its arms clear, and the probe still wrote a report. The neck lane's scratch runs judged with a
  `python3` that lacks libigl: G-9w "cannot look" on every frame and an empty arms block.
- [x] Implementation: `mwcast/ground.py` `require_judge` (refuses before Godot when numpy or libigl is missing,
  naming the command) and `broken_build` (refuses a probe log with `SCRIPT ERROR:` / `Failed to load script`);
  PIPELINE.md §3 `ground` row and §15.1 "The reproducing command".
- [x] Deterministic validation: `tests/test_ground.py` 9 passed (two new tests); ruff, ruff format, pyright 0
  errors on both files; `scripts/check_cast.py` valid and `--self-test` 46 cases; `check_doc_headings.py` clean.
  Six earlier `main`-based probe logs carry no `SCRIPT ERROR` line, so the new refusal does not fire on a good run.
- [x] Logic review: mutations planted and caught: the broken-build refusal disabled (the #704 log test fails); the
  interpreter check removed (the missing-libigl test fails).
- [x] #717 red-team S1 (required by the coordinator): the positive check `unmeasured` (every body asked for has a
  row; rest, Stand lowest and highest are not all equal), the `import.log` `ERROR:` scan, and more named probe-log
  diagnoses. `test_ground.py` 13 passed. Mutations planted and caught: the positive check removed (the #704-shape
  test with a clean log and the missing-row test fail); the import check removed (the import-error test fails); the
  script-error check removed (the #704 log test fails).

### Stop on AC-9 (2026-12-06) and the revision 5 proposal

- Before C1's runtime was built, a GDScript micro-benchmark (`bench/bench.gd`) put O-1 at ≈ 13 ms per body-frame
  against AC-9's +0.3 ms for the crowd. Reported to the coordinator. The red team concurred with an offline bake
  (`_reviews/s26ac-ac9-20261206.md`). §9a held the proposal until the operator froze it as revision 5 on 2026-12-06. Before that, no field resource,
  table or client applier is built until the ruling.
- Offline prototype and stills (`proto/`, `stills/`) went to the coordinator for the progress page.

### C2 (part) — the two-loop Stand protocol (common to O-1 and the proposal)

- [x] Implementation: `godot/pose_sheet.gd` `_ground` plays one full Stand loop undumped, then dumps the second,
  continuously (§4.5). The `--arm-clearance on|off` flag waits for the modifier.
- [x] Deterministic validation (`c2/twoloop-off`, Vera and Bob, through the slot): every `stand`, `arms.stand`,
  `arms.rest` and `stand_gates` reading equals the record. **Bounded discovery:** the later clips start at another
  phase, so `walk.min_at_frame`, `jog.min_at_frame` and `arms.walk.at.limb` name other frame indices (same values),
  and Vera's `neck.head_pitch_deg[1]` reads 4.7 against a recorded 4.6. Any re-record carries that churn. The
  judged readings are unchanged, so AC-6's within-0.1 mm holds on these two bodies. The edited script parsed and ran:
  the probe log has no `SCRIPT ERROR` (C0's refusal would have fired). `scripts/ci_gdparse.py
  tools/character_pipeline/godot` is INCONCLUSIVE ("no main scene defined", killed at 600 s): that directory is not a
  project.
- [x] Logic review: the modifier forced off under `on` is the table-not-applied case: `ground.run` refuses it, and
  removing that refusal fails `test_ground.py` (planted 2026-12-09, caught).

### C1–C2 under revision 5

Commits (branch, oldest first, after the merge of `origin/main` with #608 and #738 at `4a35dbad6`): `3452e2661`
and `b351fcb46` (work in progress, squashed in effect by the later ones), `871b2233c` (C3 out, the 2026-12-09
ruling), `de08912b8` (parallel bake), `9fdd88789` (first 22 tables), `bdf9ec95f` (rounds on the drawn pose),
`08ce0a2c6` (AC-11 per arm, revised bound), `9eba78959` + `c2e84cb25` (rounds settle at the resolution),
`a44875fb8` (the settled 22 tables), `79dc97ae4` (re-recorded ground blocks and findings), `b3671f543` (CC-15
self-test case).

Bounded discoveries and decisions inside §9a's contract (recorded as they arose):

- **The search's surface is G-9w's whole core, per drawn frame.** §4.1's per-segment fields were a runtime proxy for
  speed. Offline, the bake asks G-9w's own instrument (`contact.closest` and `contact.inside(confirm_sign=True)` on
  `core_shell`) of every drawn Stand frame. This is exact where the fields were approximate (bone-frame rigidity,
  10 mm cells, the open trunk/thigh partition). The fields are not built.
- **Re-skinning per candidate** is linear blend skinning of the one rotation applied to the whole arm chain, by each
  vertex's limb weight share. It is exact for vertices weighted only to the arm chain, which covers the query
  vertices (trunk share ≤ `MIX_W`). The lateral offset moves vertices rigidly with their dominant segment. G-9w
  judges the drawn result regardless.
- **Rounds on the drawn pose.** One bake from the asset pose left 6–10 mm drawn residuals on four bodies: flank and
  thigh vertices partly weighted to the arm follow it, which the per-candidate skinning does not model. `arm-bake`
  therefore iterates: round 1 bakes from the asset pose (arm clearance off), each later round re-probes with the
  previous round's tables applied and adds the angle the drawn pose still needs (θ and s are additive). It stops when
  no frame gains more than the search's resolution (0.1°, 1 mm), at most `ROUNDS = 6`; a body still moving after
  that is `unreached` ("not settled") and CC-15 fails it. All 22 bodies settled.
- **The client's wrist offset is the bake's own two-bone solve**, ported to GDScript, not a `TwoBoneIK3D` node. That
  way the drawn pose is the pose that was baked; the node's own solver could differ. Every baked `shift_m` is 0 on
  all 22 bodies (abduction alone clears the hand); the solve stays for a later clip that needs it.
- **The Stand clip's position** is read through `Human.stand_clip_position()`, `parameters/move/Locomotion/Stand/
  current_position` under #608's state machine (verified on Godot 4.7.2). `Human.stand_weight()` scales the table:
  0 outside the `move` state or when seated, otherwise 1 − blend / walk speed. The clip is 13.166 s, 395 frames at
  30 fps (§4.5 said 394).
- **No hanging hand (C3 out, ruling 2026-12-09).** The tables are baked with the clip's default hand; `hand_pose.gd`
  is one of their inputs, so C3 after F-S26-12 (#789) makes every table stale in CC-15 until re-baked.
- **Bake cost:** about 9 min per body-round (a 3 min probe, then 395 frames × 2 arms), batches in parallel processes;
  the 22 bodies took four rounds in all.
- **CC-15, not CC-14:** #608 took CC-14 and PIPELINE §15.4 first; this PR's check is CC-15 and §15.5.
- **Ground probe on a broken build:** a scratch project that fails to compile leaves Godot running until the
  probe's timeout. C0's refusal reads the log only afterwards. Recorded, not fixed here.
- **CC-13a side effect (Felix, Greta).** With the tables applied, the standing neck link reading shifts uniformly
  through the loop, +2.6 mm (Felix) and +1.5 mm (Greta): the cervicale is framed by a Kabsch fit on upper-chest
  vertices, and those near the armpit follow the abducted upper arms by skinning. Both readings were already
  findings owed by the neck re-fit; they are re-recorded at the new worst ends (−14.0, +19.0 mm) in
  `neck_reference.json`. The estimator's sensitivity to arm pose is the neck lane's to judge.

Implementation, validation and review per commit group:

- [x] Implementation (C1): `mwcast/arm_bake.py`, `mwcast/arm_tables.py`, `cast.py arm-bake`,
  `scripts/cast_arm_check.py` (CC-15) wired into `check_cast.py`, `clients/3d-spike/scripts/arm_clearance.gd`,
  `human.gd`, `assets/characters/arm_clearance.json` (references only), 22 tables, `pose_sheet.py` COPIED,
  PIPELINE.md §3 and §15.5, PRESENTATION.md §2.2 step 6.
- [x] Implementation (C2): `pose_sheet.gd` `--arm-clearance on|off`, the two-loop protocol, `stand_clip` positions
  and hash, the 90-frame cross-fade dump; `mwcast/ground.py` (the gate refuses a body whose table was not applied,
  the asset-only run as `arms_asset`, AC-2/AC-5 via `mwcast/arm_drawn.py`, AC-11 per arm via G-9w `sides`).
- [x] Deterministic validation (local, 2026-12-09):
  - `cast.py ground --out _evidence/s26ac/ground22 --write`, all 22, through the general slot (1 h 9 min):
    G-9w stand 0.0 mm (limb and hand, both arms) on 21 bodies and Vera's right arm. **AC-1 PASS** (Vera's strap arm
    excluded by the ruling: 37.2 mm sleeve, 18.3 mm upper arm, re-recorded as a grip-lane finding).
  - **AC-2 PASS:** wrist forward displacement ≤ 0.63 mm on every arm-frame (bound 1 mm); CC-11 reach at most
    +0.2 mm against `main` (bound +5 mm).
  - **AC-3 PASS:** CC-11 passes on all 22; the forearm pronation range moves by at most 0.1° against `main`.
  - **AC-4 PASS:** every table's θ inside AAOS; `unreached` = 0 on all 22 (CC-15).
  - **AC-5(a):** vacuous on this pack: no arm-frame is already clear (0 idle frames on 22 bodies), as §1 measured.
    **Jitter clause PASS:** each arm's speed is at most 0.3°/s over the clip's own maximum.
  - **AC-5(b) PASS** (Bob and Vera, `plant.log`, `plant2.log`):
    - Measured plant: 17° is the smallest whole degree. At 17° and 18° the planted re-bake is θ = s = 0 on every
      frame, with nothing added in round 1. At 16° Bob's right arm still needs up to 0.9° (3 rounds), so 16° does
      not clear. The 15° run was stopped as moot.
    - Refusal: the committed (unplanted) tables under the 17° plant, with arm clearance on, are refused for both
      bodies: "baked under the adduction plant 0.0, running under -17.0; not applied". G-9w on the planted asset
      pose then reads 0.0 mm.
    - Bounded deviation from §9a.3's wording: the plant is applied at runtime and leaves the clip file unchanged, so
      it is the table's recorded plant, not the clip hash, that refuses the table. The clip-hash refusal covers a
      changed `stand_lib.glb`.
    - Not run separately: the client run with the planted clip and its own all-zero table. With θ = s = 0 the applier
      adds no rotation, so this holds by construction.
  - **AC-6 PASS:** the asset-only run reproduces all 44 pre-PR `arms.stand.*` findings exactly (worst 0.0 mm).
  - **AC-7:** moves with C3 (#789).
  - **AC-8 PASS:** `test_walk_sheets.py` passes; the walk sheets are untouched (the table weight is 0 when
    walking), and the before/after walk clips are identical.
  - **AC-9 PASS (bench):** `bench/arm_cost.gd`, 21 cast bodies headless, off vs on, two rounds: p95 1.145 → 1.232 ms
    and 1.158 → 1.256 ms (+0.09 to +0.10 ms, bound +0.3 ms). The slice's `--frametime` is not used: it is the
    promenade with one body, and its run-to-run range (about 1 ms, step-15) is wider than the bound.
  - **AC-10:** moot (§9a.3); the 22 tables are 394 KB raw, 18 KB gzipped.
  - **AC-11:** PASS on every arm of every body but one: **Grace's right arm, limb 42.0 mm at blend frame 71, against
    the allowed 41.9 mm** (max(drawn Stand 0.0, walk 41.8, asset-only fade 41.8) + 0.1). The depth is the walk's
    own swing (walk frame 27 reads 41.8 mm in both runs); the residual table weight on the ramp back to walk adds
    0.2 mm. **Recorded as a finding** at exactly 42.0 mm (header ruling 6), owed by S26-ad (#802, #794). CC-10
    re-judges AC-11 on the committed blocks (`mwcast/arm_record.blend_failures` with `ground_findings.json`), so
    a growth past 42.1 mm fails, and the finding goes stale once the fade passes.
  - `check_cast.py` valid, `--self-test` 75 cases (AC-11 in CC-10: fails raw, excused at the finding, a 0.2 mm
    growth fails, the strap arm skipped, a stale finding fails); CC-15 clean; pipeline `ruff check`, `ruff format --check`,
    `pyright` clean; `test_ground.py`, `test_arm_bake.py`, `test_arm_drawn.py`, `test_arm_tables.py` 43 passed.
  - Real-client stills (Bob, Wes, Vera, Grace; 4 Stand frames front and three-quarter, before above after; walk
    clips side by side): `/Users/yuema137/mineworld-demos/progress/visual/evidence-20261209/s26ac/`.
- [x] Logic review: mutations planted and caught: the AC-2 forward check disabled (`test_arm_drawn.py` fails); the
  AC-11 slack widened to 1 mm (`test_ground.py` fails); the grip skip applied to every arm (`test_ground.py`
  fails); CC-15's combined-hash comparison disabled (survived the self-test at first; `b3671f543` adds the case,
  now caught); the table-not-applied refusal removed (`test_ground.py` fails); in CC-10's AC-11, the finding's
  excuse ignored and the stale check removed (each fails the self-test).
- [x] Debt (#801 red-team N1–N3):
  - `godot/pose_sheet.gd` grows from 1,637 to 1,670 lines. That is existing debt, already twice the 800-line
    warning on `main`. Its split by probe mode is issue #803, owned by the cast lane after S26-ad.
  - The asset-only record path and AC-11 moved out of `mwcast/ground.py` into `mwcast/arm_record.py` (152 lines,
    no numpy, so the checker imports it). `ground.py` is 546 lines against `main`'s 505; the remaining growth is
    the gate's own table refusal and the two-loop motion checks.
  - The new modules are 486 (`arm_bake.py`), 253 (`arm_tables.py`), 152 (`arm_record.py`), 138 (`arm_drawn.py`)
    and 258 (`arm_clearance.gd`) lines.
  - The neck estimator moving with the arm pose is noted in PIPELINE §15.3 as a known artefact owned by the neck
    lane.

### Condition 2 (#801 red team): after #787's neck refit (2026-12-11)

- [x] Implementation:
  - Merged `origin/main` with #787 (`a66b9050f`). `neck_reference.json` and the 19 re-fitted manifests take
    `main`, so this branch's Felix and Greta neck findings are dropped. The `check_cast` self-test count is
    reconciled (base 46, `main` +4, this branch +13).
  - CC-15 then marked exactly the 19 re-fitted bodies' tables stale (their `.gltf` and `.bin` changed). They were
    re-baked fresh from the asset pose: `cast.py arm-bake --batch 3 --write --only <19>`, through the general slot
    (`_evidence/s26ac/rebake19.log`). Each batch settled in 4–5 rounds, with 0 unreached arm-frames.
  - The angles are unchanged from before the refit within 0.1°: θ spans 9.6–26.4° over all 22 bodies, and every
    s is 0. Only the input hashes and bisection crumbs moved.
  - `cast.py ground --write` on all 22 with the tables applied (`_evidence/s26ac/ground22b/`) re-recorded every
    ground block, neck included.
- [x] Deterministic validation:
  - AC-1: G-9w stand 0.0 mm (limb and hand, both arms) on all 21 bodies and Vera's right arm.
  - **The `ground` run's exit code 1 is the two recorded findings, not a regression.** `cast.py ground` judges
    raw and never reads `ground_findings.json`; CC-10 and CC-9 excuse findings on the committed records. Its two
    failing bodies are exactly the recorded ones: Vera's strap arm (G-9w stand, 37.2 mm, grip lane) and Bob's
    walk planted float (G-4w, 10.5/10.6 mm, recorded on `main` before this PR). `check_cast.py` on the
    recorded blocks reports every manifest valid.
  - CC-13 with no neck findings left: every body is inside its CC-13a bound. The closest are Felix −9.2..−5.8 mm
    of ±13.0 (71 %), Carol −7.8..−5.3 of ±11.6 (67 %) and Nils −4.2..+6.9 of ±13.2 (52 %).
  - Applying the tables moves a neck reading by at most 2.7 mm (Grace) against `main`'s records, which were taken
    without tables. That is the artefact noted in PIPELINE §15.3.
  - AC-11: every arm passes but Grace's right arm, which is restored as a finding (C2-1 below). The 22-body run
    recorded 41.9 mm, exactly at the bound (walk 41.8 + 0.1).
  - `check_cast.py` reports nothing but `valid`; `--self-test` 79 cases; CC-15 clean. The pipeline's
    `ruff check` and 301 tests pass.
- [x] Logic review: no rule code changed in this step. The merge resolution was checked by the self-test, by
  CC-15 marking exactly the 19 refit bodies stale before the re-bake and none after, and by CC-10 catching the
  stale Grace finding.

### C2-1 (#801 red team): Grace's fade at the bound (2026-12-11)

- **Raw values.** A single-body re-run with the dumps kept (`cast.py ground --only grace-liu --keep-dumps`,
  `_evidence/s26ac/grace_raw.log`), replayed through `gate_g9w` with the rounding off
  (`_evidence/s26ac/raw_depths.py`):

  | Right sleeve | Drawn | Asset-only |
  | --- | --- | --- |
  | stand | 0.000 mm | 36.932 mm |
  | walk end | 41.787 mm | 41.787 mm |
  | cross-fade | **41.950 mm** (blend frame 71) | 41.787 mm |

  The raw margin over AC-11's bound (41.787 + 0.1 = 41.887) is **+0.064 mm, a fail at raw precision**. The
  rounded record reads 42.0 in this run and 41.9 in the 22-body run: the raw value sits at the 41.95 rounding
  edge, and a sub-micrometre difference between runs decides the rounded digit.
- **Precision AC-11 compares at.** G-9w records arm readings rounded to 0.1 mm (`gait._r`). AC-11 now compares
  explicitly at that precision (`arm_record.PRECISION_DP`): each difference is rounded to 0.1 mm before it meets
  the slack, so a float sum (0.7 + 0.1 = 0.7999…) never decides a verdict. The bound is not widened.
- **The finding.** Restored at exactly 42.0 mm (the deeper rounded reading), owner S26-ad (#802). A finding is
  stale only once its reading is clear of it by more than one recorded step (`STALE_STEP_MM` = 0.1 mm), so it does
  not flip between excused and stale on the rounding edge. Growth past 42.1 mm fails. A reading of 41.8 or less
  makes it stale.
- [x] Implementation: `mwcast/arm_record.py` (`PRECISION_DP`, `STALE_STEP_MM`); `ground_findings.json`.
- [x] Deterministic validation: `test_ground.py` 32 passed, with two new tests (the 0.1 mm comparison, and the
  rounding-edge finding at 41.9 / 42.0 / 41.8 / 42.2); pipeline tests 302 passed; ruff, format and pyright clean;
  `check_cast.py` valid with the finding, `--self-test` 79 cases. **Second platform:** CC-10 is pure Python on
  the committed JSON; CI's Linux `check_cast` run on the pushed head confirms the verdict.
- [x] Logic review: mutants caught: the naive float comparison (`depth <= allowed + slack`) fails the 0.1 mm
  test; the stale step removed fails the rounding-edge test.
- [x] Red-team nit (C2-1 pass): AC-11 refuses an input that is not already at 0.1 mm
  (`arm_record.PrecisionError`, for the cross-fade, either end, the asset-only fade and the finding). On raw
  depths, `round(diff, 1) <= 0.1` would let up to 0.149 mm through. `test_a_raw_reading_is_refused_by_ac11`
  covers a raw fade (41.95), a raw end (41.787) and a raw finding (42.04). Mutant caught: the guard disabled.
  `test_ground.py` 33 passed; pipeline 303 passed; `check_cast.py` valid on the records (all recorded at 0.1 mm).
