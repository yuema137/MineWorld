# PR S26-ad — walking and jogging arms that clear the body core (per-clip offline bake)

**Lifecycle:** DRAFT 2026-12-09, for freeze by the operator through the coordinator. Not frozen: nothing below is
implemented until a `DESIGN FROZEN` header is added by the operator's ruling.
**Ruling it answers (operator, 2026-12-09, relayed by the coordinator):** walking and jogging arm clearance (#794) is
in MVP-0B B-3's scope. Q-S36P2-2's "recorded, not judged" is lifted for arms. S26-ac, the Stand PR, lands first;
this PR follows with a per-clip offline bake of `Walk` and `Jog_Fwd`, indexed by each clip's own playback position,
judged under G-9w / AC-1, with an AC-11-style blend rule.
**Parent:** [`pr-s26ac-arm-clearance.md`](pr-s26ac-arm-clearance.md) (revision 5, §9a; this PR reuses its mechanism
unchanged and extends it from one clip to three) · [`step-26-cast.md`](step-26-cast.md) · issue #794.
**Base:** `origin/main` after S26-ac merges · **Lane:** cast / NPC · **Credits:** none (no paid generation).

## 1. The problem, measured

On S26-ac's branch (all 22 bodies, `_evidence/s26ac/ground22/judged.json`, 2026-12-09), G-9w records but does not
judge the walk and jog arms. Over the 5 mm bound (`self.limb_in_trunk` / `self.arm_in_thigh`):

- **Walk:** 16 of 22 bodies, up to 60.5 mm (Wes, `walk:11` Left upper_arm); Grace 41.8, Hugo 35.3, Dario 32.0,
  Greta 31.4; 19.7–25.2 mm on seven more.
- **Jog:** 11 of 22 bodies, up to 30.9 mm (Wes); Dario 24.7, Greta 19.7, Carol 18.8.
- **Hands:** 0.0 mm in both clips on every body. Only the upper arm and the sleeve cross the trunk, at the swing's
  ends, where the arm passes the flank.
- The S26-ac table is scaled to 0 at walking pace, so these readings are the assets' own.

## 2. Design (the S26-ac mechanism per clip; nothing new in kind)

### 2.1 What the bake solves

For each body and each locomotion clip `c ∈ {Stand, Walk, Jog_Fwd}`, one row per frame of `c` at 30 fps: the smallest
shoulder abduction θ and lateral wrist offset s at which every query point of the arm clears G-9w's core by c = 5 mm.
It uses S26-ac's search unchanged (2° scan then bisection to 0.1°; 10 mm scan then bisection to 1 mm; AAOS caps;
rounds on the drawn pose until no frame gains more than the resolution, `ROUNDS = 6`; `unreached` otherwise).

- `Walk` is 1.333 s, 40 frames; `Jog_Fwd` is 0.933 s, 28 frames (`human.gd`, `walk_mps` / `jog_mps` from the clip
  library). The ground probe already samples exactly these cycles (G-9w `walk` 40 frames, `jog` 28).
- **Index by the clip's own playback position**, `parameters/move/Locomotion/<clip>/current_position`, as S26-ac
  does for `Stand`. The blend space runs with `sync = true`; C1 verifies on Godot 4.7.2 (as `bench/tree_params.gd`
  did for Stand) that each blend point's `current_position` is its own clip's position under sync and under
  `Rate/scale ≠ 1`. If it is not, the stop rule applies (§5).
- Rate invariance: `human.gd` carries speeds above walking pace with `Rate/scale`, so the clip plays faster; the
  table is indexed by position, not by time, so it is unaffected.

### 2.2 The table (format 2)

One file per body, as now (`clients/3d-spike/assets/characters/arm_clearance/<id>.json`), with one block per clip:
`clips: {Stand: {clip_sha256, frames, arms, skip, unreached}, Walk: {…}, Jog_Fwd: {…}}`. The body-level fields
(plant, hips, inputs, inputs_sha256) stay as they are. Format 1 is refused (no adapter: no stable contract yet,
ENGINEERING_STANDARDS "no early compatibility debt"). Size: about 1.3× today's (68 more rows per arm).

### 2.3 The client

`ArmClearance` reads the three blend weights the tree is drawing and sums each clip's row at its own position:
`θ = Σ_c w_c · θ_c(pos_c)`, likewise s. The weights are the 1D blend space's own: below walking pace
`w_Stand = 1 − b / walk_mps`, `w_Walk = b / walk_mps`; at the walk point `w_Walk = 1`; at the jog point
`w_Jog = 1` (`human.gd` pins the blend to one of the two points above walking pace). `Human` exposes the weights and
positions (`clip_weights()`, `clip_position(c)`), replacing `stand_weight()` / `stand_clip_position()`; the modifier
keeps knowing nothing of speeds. The rate limit stays `LimitAngularVelocityModifier3D` at `max_arm_deg_per_s`.

### 2.4 Vera's strap arm

She lets go of the strap as she sets off (`Posture.grip_weight` reaches 0 by half walking pace). Her left arm is
therefore baked and judged in `Walk` and `Jog_Fwd` like any other arm, and stays skipped in `Stand` (S26-ac §9a.4b).
On the Stand → Walk ramp, where the grip fades, her left arm stays excluded from the blend rule, as in S26-ac.

### 2.5 The gates

- **G-9w judges walk and jog** (`limb_mm`, `hand_mm` ≤ their 5 mm bounds) on the drawn pose, exactly as it judges
  Stand after S26-ac. The gait gate's `arms.walk` / `arms.jog` readings become verdicts; CC-10 treats them like
  `arms.stand`.
- **Blends (AC-11-style):** the probe already dumps the Stand ↔ Walk cross-fade (90 frames). It adds the Walk ↔ Jog
  switch: a speed ramp across the threshold `(walk_mps + jog_mps) / 2`, both ways, every frame dumped. Per arm, the
  drawn transition is no deeper than max(the worse of its two drawn ends, the asset-only transition) + 0.1 mm.
- **CC-15** checks every clip block: present, its clip hash current, one row per frame, θ in AAOS, no unreached.

## 3. Acceptance

- **AC-1 (clearance):** G-9w `arms.walk` and `arms.jog` (limb and hand) ≤ 5 mm on every arm of every body, and
  `arms.stand` stays as S26-ac left it. `ground_findings.json` keeps no `arms.walk.*` / `arms.jog.*` entry.
- **AC-2 (no forward escape):** per frame, the wrist's displacement along the body's forward axis against the clip's
  ≤ 1 mm (`mwcast/arm_drawn.py`, per clip). The swing's reach is the recording's.
- **AC-3 / AC-4:** CC-11 (supination, AAOS) passes on every frame of all three clips; `unreached` = 0.
- **AC-5 (the swing still drives):** (a) an arm-frame already clear by c bakes to θ = s = 0 and is drawn as the clip
  within 0.5°; (b) the jitter clause per clip: the arm's angular speed ≤ the clip's own maximum + `max_arm_deg_per_s`
  (the limiter must not clip the jog's swing).
- **AC-6 (mutation):** with `--arm-clearance off`, the drawn run reproduces the pre-PR walk and jog readings within
  0.1 mm (§1's table).
- **AC-8 (2D = 3D):** the 2D walk sheets are rendered from the 3D walk, so they change: they are re-rendered,
  `test_walk_sheets.py` passes, and each sidecar's `pose_sha256` equals its new dump.
- **AC-9 (cost):** the S26-ac bench (21 bodies headless, off vs on) while walking and jogging, ≤ +0.3 ms p95.
- **AC-11 (blends):** §2.5, Stand ↔ Walk and Walk ↔ Jog, per arm. This PR also closes S26-ac's recorded AC-11
  finding on Grace's right arm, if the operator records it as owed here.
- **Look:** walking and jogging stills and clips of the worst bodies (Wes, Grace, Hugo, Dario, Greta) before and after,
  real client, to the progress page. Abducted swinging arms are the operator's call; the stance ruling of
  2026-12-09 covers Stand only.

## 4. Commit plan

- **C1:** `pose_sheet.gd` records each clip's positions and hash (`walk_clip`, `jog_clip`, like `stand_clip`) and
  dumps full cycles; the Walk ↔ Jog ramp dump; the sync/position verification.
- **C2:** `arm_bake.py` / `arm_tables.py` per clip, table format 2, CC-15 per clip; PIPELINE.md §15.5.
- **C3:** `ArmClearance` per-clip weights and lookups; `Human.clip_weights()` / `clip_position()`; PRESENTATION.md.
- **C4:** G-9w judges walk and jog; the blend rule on both transitions; re-bake all 22 bodies; re-record; findings.
- **C5:** 2D walk sheets re-rendered (AC-8).

## 5. Risks and stop rules

- **Sync positions.** If a blend point's `current_position` under `sync = true` is not its own clip's (Godot may
  report the synced master's), the lookup is wrong. Stop and bring the alternative (derive each clip's position
  from the master's normalised phase) to the coordinator.
- **The look.** Clearing a 60 mm swing (Wes) by abduction alone may read as arms held out. If the operator rejects it,
  the alternative is a re-targeted walk clip (a different asset), not a correction; that is a scope change.
- **Limiter vs the jog.** If `max_arm_deg_per_s` (720°/s by reference) clips the jog's own swing, AC-5's jitter
  clause fails; the bound is not tuned, the reference is re-derived and brought back.
- **Bake cost.** Three clips per body, about 1.2× S26-ac's bake time per round (68 more frames than Stand's 395).

## 6. Questions for freeze

1. Table format 2, one file per body with three clip blocks (recommended), or one file per clip?
2. Judge the Walk ↔ Jog switch with the blend rule too (recommended), or Stand ↔ Walk only?
3. S26-ac's Grace AC-11 finding (right arm, 42.0 mm against 41.9 mm, the walk's own swing): owed here (recommended)?
