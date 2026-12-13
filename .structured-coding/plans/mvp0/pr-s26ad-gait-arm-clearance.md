# PR S26-ad — walking and jogging arms that clear the body core (per-clip offline bake)

**Lifecycle:** **DESIGN FROZEN 2026-12-09, revision 2.** The operator approved the freeze: "定稿，开始实现"
(2026-12-09, relayed by the coordinator), after the red team passed revision 2. Revision 2 answers red-team review
`_reviews/802-20261209.md` (R1–R3, N1, N2; §7). Freeze questions: Q1 and Q2 agreed as recommended; Q3 owed here,
re-bounded under §2.5. The execution contract is §8. Implementation runs in a fresh session, after S26-ac (#801)
has merged with its post-#787 re-bake.
**Ruling it answers (operator, 2026-12-09, relayed by the coordinator):** walking and jogging arm clearance (#794) is
in MVP-0B B-3's scope. Q-S36P2-2's "recorded, not judged" is lifted for arms. S26-ac, the Stand PR, lands first;
this PR follows with a per-clip offline bake of `Walk` and `Jog_Fwd`, indexed by each clip's own playback position,
judged under G-9w / AC-1, with an AC-11-style blend rule. **Ruling 6 of S26-ac (operator, 2026-12-09):** Grace's
right-arm Stand ↔ Walk cross-fade finding (42.0 mm, `ground_findings.json` `arms.blend.Right.limb_mm`) is owed by
this PR.
**Operator rulings during implementation (relayed by the coordinator):**
1. **Look gate (2026-12-12):** the walking and jogging arms' look is accepted, all 22 bodies: "接受，做全部 22 人".
2. **AC-3 for walk and jog (2026-12-13, "同意两条，合并"):** restated as "the correction changes no CC-11 forearm or
   wrist reading (on = off within 0.5°), and abduction stays inside AAOS". The UAL `Walk` and `Jog_Fwd` clips miss
   CC-11 on their own (forearm supination, wrist deviation), with or without this PR; that is owed by the animation
   lane, issue #833. AC-3 on `Stand` is unchanged.
3. **AC-9 (2026-12-13, same ruling):** passes on the median frame-time delta over 6 rounds (walk 0.157–0.215 ms, jog
   0.140–0.195 ms, bound +0.3 ms). The p95 statistic is deferred to #832 (AC-9 restated as a share of the frame
   budget per body on the slowest supported platform).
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
  does for `Stand`. The blend space runs with `sync = true`. In Godot, `sync` means that a blend point with zero
  weight **keeps advancing**; it does not phase-align clips of different lengths (Walk 40 frames, Jog 28). So
  `Jog_Fwd`'s position at the moment it takes over is whatever it accumulated while hidden, and the table is read
  there, not from 0. C1 verifies on Godot 4.7.2 (as `bench/tree_params.gd` did for Stand), before anything else is
  built:
  - (i) a zero-weight point's `current_position` keeps advancing under `sync = true`;
  - (ii) it is that point's own clip time (modulo its length), at `Rate/scale` = 1 and ≠ 1 (1.5 and 0.8);
  - (iii) the drawn arm equals the clip's arm at the reported position (§2.5, the per-clip identity check).
  If (i) or (ii) fails, the client tracks each clip's own accumulated time instead (advancing by delta × the tree's
  `Rate/scale` each frame, as the tree advances it, wrapped at the clip's length). C1 checks that track against the
  drawn pose by (iii). If neither the reported position nor the tracked time matches the drawn pose, **stop**
  (§5).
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
keeps knowing nothing of speeds. If C1 finds the tree's per-point position unusable, `clip_position(c)` returns the
tracked clip time instead (§2.1); the modifier does not change. The rate limit stays `LimitAngularVelocityModifier3D`
at `max_arm_deg_per_s`. Its lag at the Walk ↔ Jog switch, where the weights jump, is judged as drawn (§2.5).

### 2.4 Vera's strap arm

She lets go of the strap as she sets off (`Posture.grip_weight` reaches 0 by half walking pace). Her left arm is
therefore baked and judged in `Walk` and `Jog_Fwd` like any other arm, and stays skipped in `Stand` (S26-ac §9a.4b).
On the Stand → Walk ramp, where the grip fades, her left arm stays excluded from the blend rule, as in S26-ac.

### 2.5 The gates

- **G-9w judges walk and jog** (`limb_mm`, `hand_mm` ≤ their 5 mm bounds) on the drawn pose, exactly as it judges
  Stand after S26-ac. The gait gate's `arms.walk` and `arms.jog` readings become verdicts, and CC-10 treats them
  like `arms.stand` (`ARMS_JUDGED` gains `walk` and `jog`; nothing stays recorded-only).
- **Transitions (the AC-11 rule, re-bounded; R1).** S26-ac bounded its cross-fade by max(the worse drawn end, the
  asset-only fade) + 0.1 mm. The asset-only term was there only because the walk end was uncorrected by ruling.
  Once both ends of a transition are baked here, that term would keep the bound at the asset's own swing (about
  42 mm for Grace), so a 40 mm transition between two clear ends would pass. So:
  - **Both ends baked (Stand ↔ Walk, Walk ↔ Jog):** every transition frame is a drawn frame. G-9w judges it under
    the same bound as AC-1 (the 5 mm of its region key, `self.limb_in_trunk` / `self.arm_in_thigh` /
    `self.hand_in_trunk` in `contact_tolerances.json`). In AC-11's terms that is max(the two drawn ends, ≤ 5 mm)
    + δ, with δ = the bound minus the worse end ≥ 0. δ is not tuned: it is G-9w's own penetration allowance, which
    already applies to every drawn frame. A transition is not allowed to be deeper than any other drawn frame.
  - **One end uncorrected:** keep S26-ac's form (+ 0.1 mm over the worse end and the asset-only transition).
    After this PR, the only such case is #608's stand-up end, which is recorded, not judged (S26-ac §9a.4).
  - **Grace:** her Stand ↔ Walk fade must read ≤ 5 mm. Her S26-ac finding then goes stale (CC-10 fails a passing
    finding) and is deleted in C4. If it does not pass, C4 stops and reports rather than re-recording it.
  - A weighted sum of per-clip corrections is not guaranteed to clear a mixed pose. That is why the rule is the
    full G-9w bound. If the Stand ↔ Walk ramp fails it, the stated remedy is §5's: bake the ramp itself, over
    sampled weights. The bound is never relaxed.
- **Walk ↔ Jog is a switch, judged as drawn (R2).** `human.gd` pins the blend position to the walk point or the jog
  point above walking pace, and crossing `(walk_mps + jog_mps) / 2` moves the weights from 1/0 to 0/1 in one
  frame. Nothing cross-fades. The summed correction jumps there, and `LimitAngularVelocityModifier3D` (720°/s)
  delays it, so for a few frames the new clip's swing is drawn with a lagging correction. The probe therefore dumps
  the client's own switch:
  - speed stepped across the threshold, walk → jog and jog → walk, at several clip phases (the two clips' positions
    at the switch are whatever they accumulated; §2.1);
  - every frame dumped, with the limiter running, from the switch until the drawn correction is within the search's
    resolution (0.1°, 1 mm) of the table's value;
  - each frame judged by G-9w under the 5 mm bound above, per arm.
  If the limiter's lag fails it, the remedy is one of two, brought to the coordinator with the evidence:
  re-derive `max_arm_deg_per_s` from its reference (it is twice the fastest normal joint swing, by reference to
  `foot_grounding.json`), or add a short stated cross-fade at the switch in `human.gd`, a behaviour change of the
  gait with its own skating check. Never a tuned bound.
- **Per-clip identity check (R3c).** On every clip, an arm-frame whose table row is θ = s = 0 is drawn as the clip
  within 0.5° at the reported position (S26-ac's AC-5(a) comparison, `mwcast/arm_drawn.py`). It is checked at
  frames where that clip's blend weight is below 1 (a Stand ↔ Walk ramp frame, and the first frames after a
  switch), so a wrong position for a partly weighted clip cannot hide behind a full weight.
- **CC-15** checks every clip block: present, its clip hash current, one row per frame, θ in AAOS, no unreached.

## 3. Acceptance

- **AC-1 (clearance):** G-9w `arms.walk` and `arms.jog` (limb and hand) ≤ 5 mm on every arm of every body, and
  `arms.stand` stays as S26-ac left it. `ground_findings.json` keeps no `arms.walk.*`, `arms.jog.*` or
  `arms.blend.*` entry (Grace's goes stale and is deleted).
- **AC-2 (no forward escape):** per frame, the wrist's displacement along the body's forward axis against the clip's
  ≤ 1 mm (`mwcast/arm_drawn.py`, per clip). The swing's reach is the recording's.
- **AC-3 / AC-4:** CC-11 (supination, AAOS) passes on every frame of all three clips; `unreached` = 0.
- **AC-5 (the swing still drives):**
  - (a) the per-clip identity check of §2.5, at weights below 1;
  - (b) the jitter clause per clip: the arm's angular speed ≤ the clip's own maximum + `max_arm_deg_per_s` (the
    limiter must not clip the jog's swing).
- **AC-6 (mutation):** with `--arm-clearance off`, the drawn run reproduces the pre-PR walk and jog readings within
  0.1 mm (§1's table).
- **AC-8 (2D = 3D):** the 2D walk sheets are rendered from the 3D walk, so they change: they are re-rendered,
  `test_walk_sheets.py` passes, and each sidecar's `pose_sha256` equals its new dump.
- **AC-9 (cost):** the S26-ac bench (21 bodies headless, off vs on) while walking and jogging, ≤ +0.3 ms p95.
- **AC-11 (transitions):** §2.5. Stand ↔ Walk ramp frames and the Walk ↔ Jog switch, both ways, until settled; every
  frame ≤ 5 mm per arm. Grace's right arm included.
- **AC-12 (position, R3):** C1's verification (§2.1 (i)–(iii)) recorded with its evidence before C2. If the tracked-time
  fallback is used, its agreement with the drawn pose is recorded too.
- **Look (N1):** before C4's full re-bake, Wes Calloway (the deepest walk, 60.5 mm) is baked alone and his walking
  and jogging before/after stills and clips (real client) go to the coordinator for the progress page. The operator
  rules on the look of abducted swinging arms first; the stance ruling of 2026-12-09 covers Stand only. The other
  worst bodies (Grace, Hugo, Dario, Greta) follow with C4's evidence.

## 4. Commit plan

- **C1:** the position verification (§2.1 (i)–(iii), AC-12). The probe records each clip's positions and hash
  (`walk_clip`, `jog_clip`, like `stand_clip`) and dumps full cycles, plus the Walk ↔ Jog switch dump. The new gait
  probe code goes in its own file, `godot/probe_gait.gd`, called from `pose_sheet.gd`'s ground mode, so
  `pose_sheet.gd` grows only by its dispatch lines (N2; the rest of its split is #803). Any growth that remains is
  recorded in the ledger.
- **C2:** `arm_bake.py` and `arm_tables.py` per clip, table format 2, CC-15 per clip; PIPELINE.md §15.5.
- **C3:** `ArmClearance` per-clip weights and lookups; `Human.clip_weights()` / `clip_position()` (or the tracked
  time, per C1); PRESENTATION.md.
- **C3a (look gate, N1):** Wes alone baked and drawn; stills and clips to the coordinator. **C4 waits for the
  operator's look ruling.**
- **C4:** G-9w judges walk and jog; the transition rule (§2.5) on the ramp and the switch; re-bake all 22 bodies;
  re-record; findings (Grace's deleted once stale).
- **C5:** 2D walk sheets re-rendered (AC-8).

## 5. Risks and stop rules

- **Position (R3).** Stop if neither the tree's reported `current_position` nor the client's tracked clip time
  (delta × rate, wrapped at the clip's length) draws the clip's arm within 0.5° at weight < 1 (§2.1). Bring the
  measurements to the coordinator; do not guess a phase.
- **Mixed pose on the Stand ↔ Walk ramp.** If the weighted sum of the two clips' corrections fails the 5 mm bound
  mid-ramp, the remedy is to bake the ramp itself: per body, the Stand ↔ Walk mixed pose at sampled weights
  (w_Walk = 0.25, 0.5, 0.75), with the client interpolating between the samples. That is a table-format change, so
  it comes back as a revision. The bound is not relaxed.
- **The limiter at the switch.** §2.5's two remedies (re-derive the reference, or a stated cross-fade), brought to
  the coordinator with the failing frames. Never a tuned bound.
- **The look.** Clearing a 60 mm swing (Wes) by abduction alone may read as arms held out. If the operator rejects
  it at C3a, the alternative is a re-targeted walk clip (a different asset), not a correction. That is a scope
  change.
- **Bake cost.** Three clips per body, about 1.2× S26-ac's bake time per round (68 more frames than Stand's 395),
  plus the switch dumps.

## 6. Questions for freeze

1. Table format 2, one file per body with three clip blocks: **agreed** (recommended; red team, coordinator
   2026-12-09).
2. Judge the Walk ↔ Jog switch too: **agreed**, as the switch is drawn (§2.5, R2).
3. S26-ac's Grace AC-11 finding: **owed here** (operator ruling 6), re-bounded under §2.5's 5 mm rule.

## 7. Review response (revision 2, `_reviews/802-20261209.md`)

| Finding | Response |
| --- | --- |
| R1: the blend bound is vacuous once both ends are corrected | §2.5: with both ends baked, every transition frame is judged by G-9w's own 5 mm bound (δ = G-9w's allowance, not a tuned number); the asset-only term stays only where one end is uncorrected. Grace must pass at ≤ 5 mm, and her finding goes stale. |
| R2: Walk ↔ Jog is a one-frame switch | §2.5: the probe dumps the client's own switch, both ways, at several phases, with the limiter, every frame until settled, judged at 5 mm. Remedies if it fails: re-derive the limiter reference, or a stated cross-fade in `human.gd`. |
| R3(a): zero-weight points under sync | §2.1 (i)–(ii): verified on Godot 4.7.2 in C1, at rate 1 and ≠ 1, before C2 (AC-12). |
| R3(b): the master-phase fallback is wrong | Replaced: the client tracks each clip's own accumulated time (delta × rate), checked against the drawn pose; stop if neither matches. |
| R3(c): position-only check | §2.5: the per-clip identity check (θ = s = 0 → drawn as the clip within 0.5°) at weights below 1 (AC-5(a)). |
| N1: the look before the re-bake | C3a: Wes baked alone, stills and clips to the coordinator; C4 waits for the operator's ruling. |
| N2: `pose_sheet.gd` growth | C1 puts the gait probe in `godot/probe_gait.gd`; the rest of the split is #803; any remaining growth is recorded. |

## 8. Execution contract

```text
Frozen revision:          revision 2 (2026-12-09)
Frozen by / date:         the operator, "定稿，开始实现", 2026-12-09, relayed by the coordinator; red team passed r2
Implementation base:      origin/main after S26-ac (#801) merges with its post-#787 re-bake; the implementer records
                          the exact SHA in §9 at start. Fresh session, own worktree under
                          /Users/yuema137/mineworld-worktrees/, own branch (one session per worktree)
Authorized commits:       C1, C2, C3, C3a, C4, C5 as in §4, in that order, plus a final docs/ledger commit
Authorized files:         tools/character_pipeline/godot/pose_sheet.gd (dispatch lines only),
                          tools/character_pipeline/godot/probe_gait.gd (new),
                          tools/character_pipeline/mwcast/{arm_bake,arm_tables,arm_record,arm_drawn,ground,gait,
                          pose_sheet,cli}.py and their tests, scripts/cast_arm_check.py, scripts/check_cast.py,
                          clients/3d-spike/scripts/{arm_clearance,human}.gd,
                          clients/3d-spike/assets/characters/arm_clearance/*.json and arm_clearance.json,
                          the 22 re-recorded character.yaml / cast index.json ground blocks,
                          tools/character_pipeline/ground_findings.json (deletions only, plus the Grace stale
                          removal), the re-rendered 2D walk sheets and sidecars (C5),
                          tools/character_pipeline/PIPELINE.md §15.5, clients/3d-spike/PRESENTATION.md, this file.
                          Anything else is a bounded addition recorded in §9, or a stop.
Not authorized:           contact_tolerances.json (any change goes to the coordinator first); #608's sit records
                          and sit_joint_ranges.json; neck_reference.json; foot_grounding.json values; any paid
                          generation or secrets file; the progress page index.html (stills go to the coordinator)
Heavy jobs:               Godot and Blender only through /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh,
                          general slot (no priority); respect PRIORITY_ONLY / PAUSE
```

### 8.1 Per-commit checks (local, smallest sufficient)

| Commit | Deterministic validation | Logic review (planted mutants that must be caught) |
| --- | --- | --- |
| C1 | AC-12 bench on Godot 4.7.2 (§2.1 (i)–(iii), rates 1, 1.5, 0.8), recorded with numbers; `scripts/ci_gdparse.py` on the edited GDScript, or a probe log with no `SCRIPT ERROR`; one `cast.py ground --only wes-calloway grace-liu` with the new dumps | a probe that reads Walk's position from 0 at the switch (identity check fails); `probe_gait.gd` not staged (C0's broken-build refusal fires) |
| C2 | `tests/test_arm_bake.py`, `test_arm_tables.py` extended per clip; CC-15 self-test (format 1 refused, a clip block missing, a stale clip hash, a short Walk row) | CC-15's per-clip hash check disabled; a Jog row count off by one accepted |
| C3 | a two-body probe with tables applied: the per-clip identity check at weights < 1 (AC-5(a)); GDScript parses | weights not summed (Stand weight only); clip position swapped for the master's |
| C3a | Wes baked alone; real-client walk and jog stills and clips, before/after, to the coordinator | none (evidence only). **C4 waits for the operator's look ruling.** |
| C4 | `cast.py ground --write` all 22 through the slot: AC-1 walk and jog ≤ 5 mm, AC-2, AC-3/4, AC-5, AC-6, AC-11 (the Stand ↔ Walk ramp and the Walk ↔ Jog switch, both ways, until settled, every frame ≤ 5 mm), Grace's finding stale and deleted; `check_cast.py` valid and `--self-test`; pipeline `ruff check`, `ruff format --check`, `pyright`; `tests/test_ground.py` | the transition bound restored to the asset-only term (a 40 mm mid-ramp fixture must fail); the switch dump cut at the switch frame (a lagging frame fixture must fail); `ARMS_JUDGED` without `walk` |
| C5 | 2D walk sheets re-rendered; `test_walk_sheets.py`; each sidecar's `pose_sha256` equals its dump | a stale sidecar hash accepted |

Every commit tracks implementation, deterministic validation and logic review as separate items with evidence in §9.
A test not run is not a pass (`PASS`, `FAIL`, `INCONCLUSIVE` from evidence).

### 8.2 CI

- Relevant tests only, chosen by impact (`scripts/ci_impact.py`): the character pipeline's static checks and tests,
  `check_cast`, and the Godot jobs the changed client scripts reach. Never the `milestone` label on this PR.
- Local first, then CI on the exact head as the gate. No repeat of a local full run remotely, and no local
  full-workspace run (R-LOAD-1). Batch pushes: one push for C1–C3a's evidence round and one for C4–C5, plus fixes.

### 8.3 Stop conditions (stop the dependent action and report to the coordinator with evidence)

1. **Position (R3, §5):** neither the tree's per-point position nor the tracked clip time draws the clip's arm within
   0.5° at weight < 1.
2. **Mixed pose:** the Stand ↔ Walk ramp fails 5 mm under the weighted sum. The remedy (bake the ramp at sampled
   weights) is a format change, so it is a revision.
3. **The switch:** the limiter's lag fails the Walk ↔ Jog switch. Re-deriving `max_arm_deg_per_s`, or adding a
   cross-fade in `human.gd`, is brought back first.
4. **The look:** the operator rejects C3a's look. A re-targeted clip is a scope change.
5. **Grace:** her fade does not pass at 5 mm after C4.
6. **Any bound would need changing** (tolerances, the 0.5° identity, the 1 mm forward bound, the AC-9 budget), or
   any file outside §8's list, or a frozen invariant, public contract or ownership boundary.
7. **Unreached frames** remain after `ROUNDS = 6` on any body.

### 8.4 Merge path

PR ready for review, no milestone label. The red-team review and the coordinator's review (with a planted mutant
caught) come before the coordinator merges. The final report lists the head, every AC with its result, the
mutants, and the new debt.

## 9. Execution ledger (writable after freeze)

Branch `impl/s26ad-gait-arm-clearance`, worktree `/Users/yuema137/mineworld-worktrees/impl-s26ad`, base `origin/main`
`06ae6b3cb68fbd5083b1b6d244a191dd7dd4ed84` (S26-ac #801 merged, with its post-#787 re-bake). Fresh implementation
session, 2026-12-12. Evidence under `/Users/yuema137/mineworld-worktrees/_evidence/s26ad/`. Continuation aid:
[`handoff-s26ad.md`](handoff-s26ad.md) (a bounded addition to §8's file list: the workflow's handoff, no design
content).

### C1 — position verification (AC-12) and the gait probe

**AC-12 bench** (`_evidence/s26ad/bench/positions.gd`, `run_positions.sh`, log `positions.log`; Godot
4.7.2.stable.official.ed1daf0bf, headless, `--fixed-fps 30`, through the general slot). Wes Calloway and Grace Liu,
each built by `Human.build_character` exactly as the client builds them, with `ArmClearance` off and every
`SkeletonModifier3D` inactive, so the drawn pose is the AnimationTree's own output. The tree is driven directly
(blend position and `Rate/scale`), so the rate can be set apart from the speed.

- **(i) A zero-weight point keeps advancing under `sync = true`: PASS.** Over 60 frames at each blend (pinned walk,
  pinned jog, half-way Stand ↔ Walk, standing) and each rate, every point, including those at weight 0, advanced
  every frame: 0 frozen frames in 2 bodies × 3 rates × 4 blends × 3 clips.
- **(ii) Each point's position is its own clip time modulo its own length: PASS.** The per-frame step equals
  `Rate/scale` / 30 s to the printed 10⁻⁶ s (worst step error 0.000000 s), wrapped at each clip's length (Stand
  13.1664 s, Walk 1.3333 s, Jog_Fwd 0.9333 s), at rates 1, 1.5 and 0.8: total advance 2.0000, 3.0000 and 1.6000 s
  for every clip.
- **(iii) The drawn arm equals the clips at the reported positions: PASS.** Per frame, the drawn local rotation of
  the eight arm bones (`Shoulder`, `UpperArm`, `LowerArm`, `Hand`, both sides) against the clips sampled at each
  point's reported `current_position` (`Animation.rotation_track_interpolate`), blended as AnimationMixer's
  deterministic blend does (from the rest rotation, each clip's rotation relative to rest slerped from identity by
  its weight, composed):
  - at weights below 1 (Stand ↔ Walk at w_Walk = 0.25, 0.5, 0.75): worst 0.056–0.069°;
  - at weight 1 (walk and jog, rates 1, 1.5 and 0.8): worst 0.056°;
  - right after a Walk → Jog and a Jog → Walk switch, at four walk phases each (held 7, 13, 22 and 31 frames):
    worst 0.040–0.056°.
  - **Counterfactuals:** the same reconstruction one frame earlier reads 0.9–12.0° off; reading the newly weighted
    clip from 0 at the switch reads 11.1–44.9° off. So the 0.5° check discriminates a wrong position.
- **Decision:** the tree's per-point position is used (`Human.clip_position`). The tracked-time fallback (§2.1) is
  not needed and is not built. §8.3 stop 1 does not apply.
- Observed in passing: under `sync = true` a hidden Walk and Jog_Fwd keep their own positions while Stand plays
  (ramp25's first frame: W 0.0200, J 0.0200 s), as R3(a) said; the table is therefore read where each clip has got
  to, never from 0.

**Implementation.**
- `tools/character_pipeline/godot/probe_gait.gd` (new): the Stand ↔ Walk cross-fade (`blend:<k>`, moved out of
  `pose_sheet.gd` unchanged, now recording each frame's weights and positions as `blend_track`), the walk and jog
  cycles (moved out unchanged, now recording `walk_clip` and `jog_clip`: hash, fps, length and the dumped frames'
  positions, like `stand_clip`), and the Walk ↔ Jog switch (`switch:<n>`): the speed stepped 2 % over and under
  (walk + jog) / 2, 15 frames each way, at four leads of the walk (11, 20, 29, 37 frames), each frame recorded with
  its direction, lead, frame since the step, weights and positions.
- `godot/pose_sheet.gd`: the two loops replaced by three dispatch lines and a preload; `BLEND_FRAMES` moved with
  the ramp. 1,676 → 1,624 lines (it shrinks; N2).
- `clients/3d-spike/scripts/human.gd`: `clip_position(clip)` and `clip_weights()` (the tree layout stays in
  `Human`; the probe reads what `ArmClearance` will read). **Bounded deviation:** §4 lists them under C3; the
  probe needs them first, so they land in C1 beside `stand_weight()` / `stand_clip_position()`, which C3 removes.
- `mwcast/ground.py` `stage`, `mwcast/pose_sheet.py`: stage `probe_gait.gd` beside `pose_sheet.gd`.
- Order in the probe is kept (Stand loops, cross-fade, walk, jog), and the switch runs last, so the walk and jog
  phases of the existing records do not move.

- [x] Implementation: as above (commit C1).
- [x] Deterministic validation:
  - AC-12 bench: PASS (above).
  - `cast.py ground --out _evidence/s26ad/c1-ground --only wes-calloway grace-liu` through the general slot
    (`c1-ground.log`, `c1-ground/judged.json`; compared by `_evidence/s26ad/tools/c1_compare.py`). The probe log
    has no `SCRIPT ERROR` (so `pose_sheet.gd`, `probe_gait.gd` and `human.gd` parsed and ran; `ci_gdparse.py` is not
    usable on `tools/character_pipeline/godot`, S26-ac §10). Both bodies carry `walk_clip` (40 positions),
    `jog_clip` (28), `blend_track` (90 frames, weights 0.5/0.5 at frame 15) and `switch` (120 frames, window 15,
    each step's first frame at weight 1 for the new clip, positions as accumulated: e.g. Grace walk → jog at lead
    11, Jog_Fwd at 0.1234 s, not 0).
  - **Wes: every recorded ground key identical to his committed block** (0 differences).
  - **Grace: frame-index churn only, from the Stand loop on**, before any code this commit moved runs: the asset
    Stand worst moves `stand:78` → `stand:81` (75.9 → 76.0 mm), `walk.min_at_frame` 9 → 10, `jog` 17 → 18, the
    walk and jog worst frames by one index with the same values, and the blend readings by up to 0.4 mm (her fade
    42.0 mm, the known rounding edge of S26-ac C2-1). Bounded discovery: her clips' phases differ by one frame
    from the 22-body run that recorded her (she is the first body of this two-body batch; Wes, the second, is
    unchanged, and the code path is the same for both). The same churn was recorded in S26-ac §10 C2(part).
    Nothing is re-recorded in C1.
  - `ground` exit code 1 is Grace's raw AC-11 fade (42.0 mm against 41.8 + 0.1), the recorded finding of S26-ac
    ruling 6 that `cast.py ground` does not read (CC-10 excuses it on the committed block); owed by C4.
  - Pipeline `ruff check`, `ruff format --check`, `pyright` (0 errors); `tests/test_ground.py`,
    `tests/test_pose_sheet.py` 36 passed.
- [x] Logic review (mutants):
  - **A probe that reads the newly weighted clip from 0 at the switch:** the AC-12 identity check reads it 11.1–44.9°
    off (bound 0.5°): caught. (The production identity check of AC-5(a) lands with C3/C4 on baked tables.)
  - **`probe_gait.gd` not staged** (its line removed from `ground.stage`): `cast.py ground --only wes-calloway`
    refuses with "the probe's scratch project did not build (… Preload file "res://probe_gait.gd" does not
    exist.)" (`_evidence/s26ad/c1-mutant-unstaged.log`): caught by C0's broken-build refusal.
  - Review: `probe_gait.gd` reads positions and weights only through `Human`; `pose_sheet.gd`'s remaining callers of
    the moved loops: none (`BLEND_FRAMES` was used only by the ramp). The `_dump` member (the 2D sheet's pose
    dump) is passed through unchanged, so `walk_cycle`, `stride_a`, `stride_b` are written as before.

### C2 — the bake per clip, table format 2, CC-15 per clip

- [x] Implementation:
  - `mwcast/arm_bake.py`: `CLIPS` (client clip → dump tag, ground row block, recording file); `INPUTS` gains
    `quaternius_ual.glb` (the Walk and Jog_Fwd recording); `clip_rows` (each clip frame → the dumped frame whose
    recorded position is nearest; refuses a dump that leaves a clip frame further than half a frame from all);
    `bake(..., tag=)` solves one clip. The search itself (`solve`, the steps and tolerances) is unchanged.
  - `mwcast/arm_tables.py`: `FORMAT = 2`; one block per clip (`source`, `source_sha256`, `clip_sha256`, `frames`,
    `fps`, `arms`, `skip`, `unreached`); body-level `clearance_mm`; `skips` (the strap grip's arm skipped in
    `Stand` only, §2.4); rounds, `_adds` and `_combined` per clip; `unreached` and `summary` name the clip.
    `cli.py` reads unreached frames through `arm_tables.unreached`.
  - `scripts/cast_arm_check.py` (CC-15): format 2 required (format 1 refused, no adapter); per clip block: its
    recording file and that file's current hash (`source_sha256`), a `clip_sha256` for the client, exactly the
    clip's frame count (395 / 40 / 28) and one row per frame per arm, AAOS, the offset's range, no unreached frame;
    unknown clip blocks refused. Self-test: 13 cases (fresh passes; format 1; stale input; edited combined hash;
    planted; missing Walk block; stale Jog_Fwd clip hash; short Walk row; Jog row one too many; Walk frames off by
    one; past AAOS; unreached; another body). `check_cast.py`'s case count 79 → 84.
  - `mwcast/arm_record.py`: AC-2/AC-5's Stand comparison reads the table's `clips.Stand` block (the rest of the
    record path is C4's).
  - PIPELINE.md §15.5: the per-clip bake, indexing, table format 2 and CC-15 (the gate paragraph is C4's).
- [x] Deterministic validation: `tests/test_arm_tables.py` rewritten for format 2 (rounds add per clip; a round
  that adds nothing in any clip ends them; the grip skipped in Stand only; Walk indexed by its own position from
  mid-clip at a half-frame offset; a Jog read from 0 would map row 0 elsewhere; an uncovered clip refused): with
  `test_arm_bake.py`, `test_arm_drawn.py`, `test_ground.py` 48 passed. Pipeline `ruff check`, `ruff format`,
  `pyright` 0 errors. `check_cast.py --self-test` 84 cases. `check_doc_headings.py` clean.
  - **Expected until the re-bake:** `check_cast.py` on the repository now fails CC-15 on all 22 committed tables
    ("not a format-2 arm-clearance table"). They are format 1 until C3a (Wes) and C4 (all 22) re-bake them. Any CI
    run on a head between C2 and C4 is red on `check_cast` for exactly this reason.
- [x] Logic review (mutants, both caught by the CC-15 self-test):
  - per-clip hash check disabled (`if False and now != recorded`): "a stale Jog_Fwd clip hash table should fail";
  - a Jog row one too many accepted (row length allowed `frames + 1`): "a Jog row one too many table should fail".
  - Review: the bake's per-clip input is the ground row's own block, so a clip the probe did not report is refused
    by name (`_clip_blocks`) rather than baked from the wrong frames. Vera's left arm: `skips` gives `["Left"]` for
    `Stand` only; her Walk and Jog_Fwd blocks carry both arms.

### C3 — the client sums per-clip corrections by the blend weights

- [x] Implementation:
  - `clients/3d-spike/scripts/arm_clearance.gd`: format 2 only; `for_body(h, sk, id, anims)` takes the playing
    clips by name and refuses a table any of whose blocks names another recording (`clip_sha256`), a missing
    block, a missing key or rows not one per frame; `summed(side, weights)` = Σ_c w_c · row_c(pos_c), each clip read
    at `Human.clip_position(c)`; `at(clip, side, t)`; a side a clip did not bake reads 0 (Vera's strap arm in
    Stand); the limiter's chains are every side some clip baked.
  - `human.gd`: `_clear_arms` passes `Stand`, `Walk`, `Jog_Fwd`; `stand_clip_position()` and `stand_weight()`
    removed (replaced by C1's `clip_position` / `clip_weights`, design §2.3).
  - **Bounded additions to §8's file list** (renames of the removed accessor's callers, one line each, same
    semantics): `clients/3d-spike/tools/fps_invariance.gd` and `clients/3d-spike/scripts/checks/
    stand_animates_check.gd` read `clip_position("Stand")` / `clip_position(clip)`. `pose_sheet.gd`'s two Stand
    reads and its comment likewise; `ground.py`'s two messages name `Human.clip_position`.
  - `mwcast/arm_drawn.py`: `transition_identity` (AC-5(a) per clip at weights below 1, below), `summed`, `row_at`
    (the client's interpolation, mirrored).
  - PRESENTATION.md §2.2 step 6.
- **AC-5(a) as implemented (bounded strengthening, same 0.5° bound).** The two-body bake (below) found that no
  `Stand` row and no `Walk` row is 0 on Wes or Grace (θ ≥ 1.1° on every frame); only `Jog_Fwd` has zero rows. So
  the design's literal check ("a frame whose summed row is θ = s = 0 is drawn as the clip") is vacuous on every
  Stand ↔ Walk ramp frame, as S26-ac's AC-5(a) was on Stand. The check is therefore stated on every transition
  frame: the drawn upper arm is the asset's turned by the summed row the probe's record asks for (the angle between
  the asset's upper arm and that arm turned by θ about the body's forward axis), within 0.5°. Where the summed row
  is 0 that is exactly the design's "drawn as the clip"; elsewhere it is the same comparison with the expected
  turn. Positions and weights come from the probe's record, independently of the client's own reading. Frames
  with s ≠ 0 are skipped (none on these bodies), and frames within the rate limiter's reach of a larger target
  change than one frame's allowance (720°/s ÷ 30) are skipped for the frames it needs (none occurred).
- **Bake of Wes and Grace** (`cast.py arm-bake --only wes-calloway grace-liu --batch 2`, general slot,
  `_evidence/s26ad/bake-c3.log`, tables in `bake-c3/tables/`): settled in 5 rounds, 0 unreached arm-frames, every
  s = 0. θ per clip (min / mean / max):

  | Body | Arm | Stand | Walk | Jog_Fwd (zero rows) |
  | --- | --- | --- | --- | --- |
  | wes-calloway | Left | 14.2 / 15.0 / 15.4 | 2.2 / 4.2 / 5.6 | 0.0 / 0.5 / 3.8 (22 of 28) |
  | wes-calloway | Right | 17.3 / 18.5 / 19.2 | 2.4 / 5.1 / 8.6 | 0.0 / 1.6 / 7.8 (20 of 28) |
  | grace-liu | Left | 15.9 / 16.6 / 17.2 | 1.1 / 2.6 / 4.2 | 0.0 / 0.0 / 0.0 (28 of 28) |
  | grace-liu | Right | 25.6 / 26.1 / 26.4 | 10.4 / 12.1 / 13.9 | 0.0 / 2.2 / 8.9 (18 of 28) |

  The Stand rows match S26-ac's committed tables within the bisection's 0.1° (only their block layout changes).
- [x] Deterministic validation (two-body probe with both new tables copied in, `cast.py ground --only wes-calloway
  grace-liu --keep-dumps`, `_evidence/s26ad/c3-ground.log`, evaluated by `_evidence/s26ad/tools/c3_eval.py`,
  `c3-eval.txt`):
  - The edited GDScript parsed and ran (no `SCRIPT ERROR`; every round of the bake drew with the format-2 applier,
    which `ground.run` checks: "applied"). `scripts/ci_gdparse.py clients/3d-spike`: PASS, 170 scripts, 0 failed to
    load (`c3-gdparse.log`; covers `fps_invariance.gd` and `stand_animates_check.gd`, which the probe does not load).
  - **AC-5(a) at weights below 1: PASS.** Per arm 210 transition frames checked (58 at a clip weight strictly
    between 0 and 1; 31–60 with a summed row of 0), worst 0.000° (bound 0.5°), both bodies.
  - Walk and jog cycles (`arm_drawn.compare` per clip block): AC-2 forward 0.0 mm; arm speed at most 2.7°/s over
    the asset's own (jitter clause); the drawn turn equals the table (Wes walk 5.5° / 8.4°, Grace walk 4.3° / 13.9°).
  - G-9w drawn (limb / hand, per arm): stand, walk, jog and switch 0.0 mm on both bodies; the Stand ↔ Walk
    cross-fade 0.0 mm (Grace, both arms) and 3.1 mm (Wes, left upper arm, `blend:18`), within the 5 mm transition
    rule. **Grace's right-arm fade reads 0.0 mm** (S26-ac's 42.0 mm finding will be stale in C4).
  - Asset-only (AC-6's reference): Wes walk 60.5 mm (`walk:11 Left upper_arm`), jog 30.9 mm; Grace walk 41.8 mm:
    exactly §1's readings.
  - `ground` exit 0 (Grace's raw AC-11 now passes). `test_arm_drawn.py` 7 passed (three new: a client reading each
    clip where recorded passes; one reading Walk 0.5 s off fails; one weighting Stand alone fails); pipeline ruff,
    format, pyright clean.
- [x] Logic review (planted mutants, each a real client run on the same two bodies, drawn dumps against the C3
  run's asset dumps; `_evidence/s26ad/tools/mutant_eval.py`, `c3-mutant-*.eval.txt`):
  - **weights not summed (Stand weight only)**, `summed` over `["Stand"]`: AC-5(a) fails on every arm (2.8–13.9°
    off; Grace right 13.86°, Wes right 8.37°), and G-9w drawn walk reads the asset's 60.5 mm (Wes) / 41.8 mm
    (Grace): caught.
  - **clip position swapped for the master's** (every clip read at Stand's position): AC-5(a) fails on every arm
    (2.83–8.93°), G-9w drawn walk 20.1 mm (Wes) / 9.2 mm (Grace), jog 30.8 / 15.7 mm: caught.
  - Neither mutant fails `cast.py ground` yet (exit 0): walk, jog and the transitions are judged from C4 on; at C3
    the identity check and G-9w are run by the evaluation script. C4 wires both into the gate.
  - Review: the applier's refusal covers every block (a stale Walk recording refuses the whole table, never a
    partial correction); `clip_weights` is 0 in every sit state, so no table applies while seated (as S26-ac).

### C3a — the look gate (N1): Wes alone, real client

- [x] Implementation: Wes Calloway's format-2 table from the C3 bake (`_evidence/s26ad/bake-c3/tables/
  wes-calloway.json`, settled in 5 rounds, 0 unreached) committed to `clients/3d-spike/assets/characters/
  arm_clearance/wes-calloway.json`. No other table changes here.
- [x] Deterministic validation (evidence only):
  - CC-15: Wes's table passes; the other 21 still fail as format 1 (expected until C4's re-bake).
  - Real-client stills and a clip (`_evidence/s26ad/stills/gait_stills.gd`, `run_stills.sh`, windowed Godot
    4.7.2 through the general slot; log `stills/out/wes-calloway.log`): Wes built by `Human.build_character`, lit
    like the pose sheet, ArmClearance off (before) and on (after). Walk at clip positions 0.1667 s (his deepest
    asset frame, `walk:11`, 60.5 mm Left upper arm), 0.5, 0.8333, 1.1667 s; jog at 0.9 s (his deepest, `jog:13`,
    30.9 mm Right upper arm), 0.2333, 0.4667, 0.7 s; the tree paused for each shot so front, three-quarter and
    side show one pose; plus a stand → walk → jog → walk → stand run at 30 fps.
  - Drawn correction in the stills (from the log): walk θ 2.6–7.8° per arm (Left 5.4° at the deepest frame);
    jog 0–7.8° (Right 7.75° at the deepest frame, 0 on half the jog frames). The swing's reach is the recording's
    (AC-2 forward 0.0 mm in the C3 probe).
  - Delivered for the progress page: `/Users/yuema137/mineworld-demos/progress/visual/evidence-20261212/s26ad/`
    (`wes-calloway_{walk0..3,jog0..3}_before_above_after.png`, before above after, front / three-quarter / side;
    `wes-calloway_stand-walk-jog_before_after.mp4`, before left, after right).
  - Seen in both before and after (not this PR's): torn-looking shards at the jacket's front edge in the jog frames,
    a garment-mesh artefact of the asset.
- [x] Logic review: none planned (evidence only, §8.1).
- **C4 waits for the operator's look ruling** (§4, §8.3 stop 4), relayed by the coordinator.

### The look ruling and the bounded deviations (operator, 2026-12-12)

- **Look gate closed.** The operator accepted the look of Wes's walking and jogging arms (C3a stills) and ruled to
  do all 22 bodies: "接受，做全部 22 人" (2026-12-12, relayed by the coordinator). §8.3 stop 4 does not apply; C4
  proceeds.
- **Bounded deviations, accepted by the coordinator on the same relay:**
  1. AC-5(a) is checked on every transition frame (the drawn arm is the asset's turned by the summed row, within
     0.5°), a strengthening of the literal zero-row check, which would be vacuous on the Stand ↔ Walk ramp (no Stand
     or Walk row is 0). The bound is unchanged (C3).
  2. One-line renames outside §8's file list: `clients/3d-spike/tools/fps_invariance.gd`,
     `clients/3d-spike/scripts/checks/stand_animates_check.gd` (C3); the handoff file (C1).
  3. `Human.clip_position` / `clip_weights` landed in C1 instead of C3 (the probe needed them first).
- Grace's `arms.blend.Right.limb_mm` finding (42.0 mm) is removed in C4 once stale.

### C4 — G-9w judges walk and jog; the transition rule; re-bake and re-record all 22

Split for review into C4a (the gate code) and C4b (the 21 re-baked tables, the re-recorded ground blocks and the
findings).

**C4a — the gate code.**
- [x] Implementation:
  - `mwcast/gait.py`: `JUDGED_G9W` = rest, stand, walk, jog; `CLIPS_G9W` gains `switch`; each clip block's `sides`
    now carries each arm's deepest limb and hand readings **with their bound keys** (`limb_key`, `hand_key`), which
    the transition rule judges against.
  - `mwcast/arm_record.py`: `transition_failures` replaces `blend_failures` (§2.5, R1): every cross-fade and switch
    frame, per arm, at its region key's G-9w bound (5 mm), the strap grip's arm skipped on the cross-fade only; the
    0.1 mm precision guard, the finding slack (+ 0.1 mm) and the stale step (0.1 mm) are kept from S26-ac C2-1; a
    missing transition block fails. S26-ac's asset-only form is removed: it applied only to a transition with an
    uncorrected end, and none is sampled (#608's stand-up end is S26-ac's recorded limitation). `switch_window_failures`
    (R2): the switch dump's window must cover the limiter's settle time from 0 to the table's largest θ.
    `drawn_failures`: AC-2 and AC-5 per clip (Stand, walk, jog: `arm_drawn.compare(..., tag=)`), AC-5(a) over the
    transitions, the switch window; recorded as `arms_drawn` per clip.
  - `mwcast/ground.py`: `judge_transitions` runs the rule on every judged row inside `ground.run` (so it also runs
    with `--no-asset-reading`).
  - `mwcast/arm_drawn.py`: `compare` takes the clip's dump tag.
  - `scripts/check_cast.py` CC-10: `ARMS_JUDGED` = rest, stand, walk, jog; nothing recorded-only; the transition rule
    on the committed blocks with its findings (`arms.<blend|switch>.<Side>.<kind>_mm`). Self-test 86 cases (a 40 mm
    fade between clear ends fails; its finding excuses it; a 0.2 mm growth fails; the strap arm skipped on the
    fade; a stale finding; a lagging 6 mm switch frame fails even with the strap arm skipped; a missing switch
    fails; a walking hand 7 mm deep fails).
  - PIPELINE.md §15.1 (G-9w judges walk and jog; the block's `sides`; CC-10) and §15.5 (the gate).
- [x] Deterministic validation:
  - Pipeline suite 310 passed (`tests/test_ground.py`: the transition rule at the G-9w bound, its findings and
    stale step, the raw-reading refusal, the switch window; `tests/test_gait.py`: a walking hand 8 mm and a walking
    forearm 6 mm now fail G-9w); ruff, format, pyright clean; `check_cast.py --self-test` 86 cases.
  - Dry run of the new record path on the kept C3 dumps (`_evidence/s26ad/tools/c4_dry.py`): Wes and Grace,
    `drawn_failures` none (stand, walk, jog, transitions); the transition rule PASS on G-9w blocks recomputed with
    the new keys (Wes's fade 3.1 mm under `self.limb_in_trunk`).
- [x] Logic review (planted mutants, all caught):
  - the transition bound restored to the asset-only term (`allowed = max(bound, 41.8 + 0.1)`): `test_ground.py` 2
    failed (the 40 mm mid-ramp fixture passes under it) and the CC-10 self-test fails;
  - the switch dump cut at the switch frame accepted (window check disabled): `test_ground.py` fails (the
    1-frame window fixture);
  - the switch not judged (`TRANSITIONS = ("blend",)`): `test_ground.py` and the CC-10 self-test (the lagging 6 mm
    switch frame) fail;
  - `ARMS_JUDGED` without `walk`: the CC-10 self-test fails.

**C4b — the 21 re-baked tables, the re-recorded blocks, the findings.**
- [x] Implementation:
  - Re-bake of the 21 other bodies (`cast.py arm-bake --batch 7 --only <21>`, general slot, 2026-12-12/13,
    `_evidence/s26ad/bake22.log`, summary `bake22-summary.txt`): three batches settled in 5, 5 and 6 rounds;
    **0 unreached arm-frames; every wrist offset s = 0** (abduction alone clears). Walk θ up to 13.9° (Grace
    right), then Greta 8.5°, Elin 8.5°, Hugo 8.2°, Dario 8.0°; several bodies need no walk or jog correction at all
    (Bruno, Alba's left arm). Tables copied to `clients/3d-spike/assets/characters/arm_clearance/` (Wes's from C3a
    unchanged).
  - `cast.py ground --out _evidence/s26ad/ground22 --write --dump-pose` on all 22 (general slot): every `ground`
    block re-recorded (walk and jog judged, `blend` and `switch` per arm with keys, neck and stand gates
    re-recorded with the tables applied); the pose dumps kept for C5.
  - `ground_findings.json`: Grace's `arms.blend.Right.limb_mm` (42.0 mm) removed. CC-10 reported it stale ("42.0 mm
    recorded, now 0.0 mm"), exactly as §2.5 required. No other finding changes.
- [x] Deterministic validation (`_evidence/s26ad/tools/c4_report.py`, `c4-report.txt`):
  - **AC-1 PASS:** G-9w drawn walk and jog 0.0 mm (limb and hand) on every arm of all 22 bodies, Vera's strap arm
    included (it is baked in walk and jog). `arms.stand` as S26-ac left it (0.0 mm except Vera's recorded strap
    arm, 37.2 mm). `ground_findings.json` keeps no `arms.walk.*`, `arms.jog.*` or `arms.blend.*` entry.
  - **AC-11 PASS (the transition rule, both transitions):** the Stand ↔ Walk fade reads at most 3.6 mm (Alba), 3.1
    (Wes), 1.9 (Carol), 1.6 (Dario), 1.0 (Hugo), 0.7 (Erin), 0.0 elsewhere; **Grace's right arm 0.0 mm**; the
    Walk ↔ Jog switch, both ways at four phases, every frame 0.0 mm on all 22. Switch window 15 frames, over the
    3 the limiter needs for the largest θ (26.4°). §8.3 stops 2, 3 and 5 do not apply.
  - **AC-2 PASS:** the wrist's forward displacement ≤ 0.63 mm on every arm-frame of Stand, walk and jog (bound 1 mm).
  - **AC-3 / AC-4:** CC-11 (supination, palm, AAOS) passes on every body's recorded Stand gates; every table's θ is
    inside AAOS and `unreached` = 0 (CC-15). On walk and jog frames CC-11 is not measured by the probe
    (`stand_gates.gd` runs on Stand frames only); there the correction is an upper-arm abduction alone (s = 0
    everywhere, so no two-bone solve), which leaves the forearm's twist relative to the upper arm the clip's by
    construction. Recorded as a limitation, not a measurement.
  - **AC-5 PASS:** (a) at weights below 1, `transition_identity` worst 0.045° (Finn) over every transition frame of
    every arm (bound 0.5°); (b) the jitter clause per clip holds on every arm (no `arms_drawn` failure).
  - **AC-6 PASS:** the asset-only walk and jog readings equal the pre-PR records (`origin/main`) on every body, to
    0.0 mm (Wes 60.5 / 30.9, Grace 41.8 / 15.7, Hugo 35.3, Dario 32.0 / 24.7, Greta 31.4 / 19.7, Carol 21.9 / 18.8).
  - **AC-9 PASS** (`_evidence/s26ad/bench/arm_cost_gait.gd`, `run_cost.sh`, `cost.out`; S26-ac's bench, 21 cast
    bodies headless, off vs on, two rounds): p95 walk 1.482 → 1.396 and 1.242 → 1.416 ms (−0.09 and +0.17 ms), jog
    1.204 → 1.400 and 1.213 → 1.490 ms (+0.20 and +0.28 ms); medians +0.17 to +0.18 ms. Within the +0.3 ms bound, with
    jog's second round the closest (+0.28 ms). Walking costs about twice standing (S26-ac +0.10 ms): more clips are
    read and more rows are non-zero.
  - `cast.py ground` exit 1 is the two recorded findings only (Vera's strap arm, G-9w stand 37.2 mm; Bob's G-4w walk
    planted float 10.5 / 10.6 mm, recorded on `main` before S26-ac). `check_cast.py` on the records: every manifest
    valid (CC-9, CC-10 with the transition rule, CC-13, CC-15 on all 22 format-2 tables); `--self-test` 86 cases.
- [x] Logic review: no rule code changed in C4b. The re-recording moved no recorded asset reading (AC-6 at 0.0 mm);
  CC-10 caught Grace's stale finding before its removal.

### C5 — the 2D walk sheets (AC-8)

- [x] Implementation: `cast.py walk-sheets --poses _evidence/s26ad/ground22/poses --write` (Blender 5.2.2, general
  slot; `_evidence/s26ad/walk-sheets.log`): the 22 atlases (`presentation/mineworld-default/2D/art/cast/
  <id>_walk.webp`), their sidecars (`art/provenance/cast_<id>_walk.json`) and the bindings' sheet cells
  (`assets/asset_bindings.yaml`: 11 cells widen by 1–2 px, the abducted arms; a bounded addition to §8's list, the
  binding `--write` maintains beside the sheet).
- Observed: every pose dump changed, Bruno's included (no walk correction): the sheets' `stand` column is the first
  Stand frame, which S26-ac's table corrects but S26-ac did not re-render (its AC-8 found the walk unchanged). The
  stand column now shows the operator-accepted standing stance of S26-ac ruling 7 (Grace's right arm at about 26°),
  so 2D and 3D draw the same arms again. Before/after (Wes, Grace) for the page:
  `mineworld-demos/progress/visual/evidence-20261212/s26ad/<id>_2d_walk_sheet_before_left_after_right.png`.
- [x] Deterministic validation: `tests/test_walk_sheets.py` 1 passed; **AC-8 PASS:** each sidecar's `pose_sha256`
  equals the SHA-256 of its new dump on all 22 (`_evidence/s26ad/tools/c5_sidecars.py`: 0 stale; every hash changed
  from `main`'s).
- [x] Logic review (mutant): Grace's sidecar hash set back to `main`'s: the sidecar check reports it STALE and exits 1
  (caught). The sidecar hash is not checked in CI (the pose dumps are not committed); it is this PR's evidence check.

### Status and debt (at PR opening)

- C1–C5 complete. Every acceptance item is evidenced above (AC-1, 2, 5, 6, 8, 9, 11, 12 PASS; AC-3/AC-4 PASS on
  Stand and by construction on walk and jog, a stated limitation). No §8.3 stop condition was hit.
- **Debt:**
  - `godot/pose_sheet.gd` shrank, 1,676 → 1,624 lines; its probe-mode split stays #803.
  - `godot/probe_gait.gd` is new, 163 lines.
  - `mwcast/arm_record.py` is now 234 lines; `mwcast/arm_drawn.py` 262; `mwcast/arm_tables.py` 310.
  - `mwcast/ground.py` grows by 21 lines (`judge_transitions`), to 567, still past the 500-line review
    trigger as before.
  - `clients/3d-spike/scripts/arm_clearance.gd` is 296 lines.
- **Limitation (kept from S26-ac):** #608's stand-up end is not sampled, so its transition is neither baked nor judged.
- **Follow-up for the operator's attention:** AC-9's jog margin is the closest of the gates (+0.28 ms against +0.3 ms).
  A later clip or crowd growth should re-measure it.
- **CI expectation:** relevant tests only (character pipeline, `check_cast`, the Godot client jobs the edited scripts
  reach); no `milestone` label.

### Red-team conditions (#831 review `_reviews/831-20261213.md`, relayed by the coordinator 2026-12-13)

**C1 (CC-11 on walk and jog frames): STOP. CC-11 fails on the walk and jog clips themselves.**
- Bounded addition: an evidence probe (`_evidence/s26ad/gaitgates/gait_gates.gd`, `run.sh`, `gates.json`, judged by
  the committed rule `check_cast.stand_failures` in `tools/gaitgates_eval.py`, `eval.txt`). The five bodies with the
  largest walk θ (Grace, Greta, Elin, Hugo, Dario); one walk and one jog cycle after an undumped cycle, every 4th
  frame (10 walk, 7 jog), drawn with the tables (on) and without (off).
- **Result: FAIL on every body, clip and arm, on and off alike.** The failures are the UAL clips' own:
  - forearm rotation (walk) −26.1 to +4.4°, (jog) −47.1 to +10.3°, outside the relaxed band 0–60° (supination);
  - wrist deviation (walk) up to 25.8°, (jog) 22.8°, outside AAOS's −30..20°.
- The correction changes neither: forearm rotation and wrist deviation are identical on and off (to the 0.1°
  recorded; Grace's off run differs by ≤ 0.5° on sampled frames, a one-frame phase difference as in C1). What it
  changes is shoulder abduction (e.g. Grace's right walk 16.2–18.4° → 27.3–30.5°, inside AAOS's 0–180) and the palm
  angle by up to about 5° (recorded only, not a bound).
- So AC-3 as frozen ("CC-11 passes on every frame of all three clips") cannot pass on the recordings, with or without
  this PR. Changing AC-3's statement, or the walk and jog clips' forearm pose, is the operator's (§8.3 stop 6: a bound
  or a frozen invariant). Proposed: AC-3 restated for walk and jog as "the correction changes no CC-11 forearm or wrist
  reading (on = off within 0.5°), and abduction stays inside AAOS", with the clips' own CC-11 misses recorded as an
  issue for the animation lane.

**C2 (AC-9 noise), six rounds** (`_evidence/s26ad/bench/cost6.out`, `tools/cost_stats.py`; S26-ac's bench, 21 bodies
headless, off vs on per round):

| Gait | Frame-time median, on − off | Frame-time p95, on − off |
| --- | --- | --- |
| walk | median 0.188 ms, range 0.157–0.215 | median 0.200 ms, range 0.051–0.615 |
| jog | median 0.169 ms, range 0.140–0.195 | median 0.243 ms, range −0.147–0.453 |

- The median delta's upper end is within 0.3 ms (PASS on the median). The p95 delta, AC-9's frozen statistic, swings
  by 0.6 ms between rounds on this shared machine; its upper end exceeds 0.3 ms, so p95 is **INCONCLUSIVE**, not PASS.
- Follow-up filed: #832 (restate AC-9 as a share of the frame budget per body on the slowest supported platform, with a
  noise-robust statistic).

**N1 (2D sheets bound to the arm table): done.**
- `mwcast/walk_sheets.py` (bounded addition to §8's list) stamps each sidecar with `render.arm_table_sha256`, the
  content SHA-256 of the committed table the poses were drawn with. The 22 C5 sidecars are stamped with the C4b tables
  they were rendered from (`tools/n1_stamp.py`).
- `scripts/cast_arm_check.py` CC-15 fails a body whose walk sheet names another table (`sheet_failures`, via
  `drawn_failures`): a re-bake without re-rendered sheets fails CI. Self-test 89 cases.
- Mutants caught: a table re-baked (a θ changed) without a re-render fails `check_cast` naming the sheet; the sheet
  check removed from `drawn_failures` fails the CC-15 self-test.

### Operator rulings on C1 and C2 (2026-12-13, "同意两条，合并", relayed by the coordinator)

- **AC-3 for walk and jog, restated:** "the correction changes no CC-11 forearm or wrist reading (on = off within
  0.5°), and abduction stays inside AAOS".
  - Measured (`_evidence/s26ad/gaitgates/ac3.txt`, `tools/ac3_onoff.py`): over the five bodies, both clips and both
    arms, the largest on − off difference of the forearm rotation and wrist flexion and deviation ranges is **0.0°**;
    drawn abduction 18.0–45.8°, inside AAOS's −50..180°. **PASS.**
  - Phase matching: the first body of a probe run builds its off and on runs one frame apart, so its sampled frames
    differ (Grace first: 0.5–0.6°; re-run with Greta first, `gates2.json`, Greta then reads 0.5–0.8° and Grace
    0.0°). Each body is therefore read from the run in which it was not first (`tools/merge_gates.py`,
    `gates-matched.json`).
  - The UAL clips' own CC-11 misses: issue #833 (animation lane), with this evidence.
- **AC-9:** PASS on the median frame-time delta over 6 rounds (upper ends 0.215 ms walking, 0.195 ms jogging). p95
  deferred to #832.
