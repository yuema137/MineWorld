# PR S26-ac — standing arms that clear the body core, then one relaxed hand for every body

**Lifecycle:** DESIGN FROZEN 2026-12-05 (operator approved in the primary session: every question answered as recommended), revision 4 (2026-12-01). Revisions 2–4 answer red-team review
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

## 10. Execution ledger (writable after freeze)

Branch `mvp0/pr-s26ac-arm-clearance-impl`, worktree `/Users/yuema137/mineworld-worktrees/impl-s26ac`, base
`origin/main` `ee7bf46a5`. Evidence under `/Users/yuema137/mineworld-worktrees/_evidence/s26ac/`.

**Status on `main`:** only C0 below has landed, through its own PR (#717). C1 onward is on the implementation branch
and **stopped at AC-9** (O-1's runtime cost). It waits for the operator's ruling on a revised design. Nothing beyond
C0 is under way on `main`, and §§1–8 describe a design whose runtime part is not built.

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
