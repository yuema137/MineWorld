# PR S34-f — sitting and standing in the 3D client

## Lifecycle

```text
Design revision:        revision 2 (2026-10-26), DESIGN FROZEN 2026-10-27 (operator approved in the primary session: every question answered as recommended) — R2: recorded mocap replaces code-built clips (§15)
Approved by / evidence: the operator, 2026-10-27 (primary session, 21:11 UTC): §14 answered as recommended,
                        including the CMU mocap licence exception, whose recommendation was conditional on the
                        operator reading http://mocap.cs.cmu.edu/faqs.php; committing CMU-derived clips waits
                        for the operator's confirmation of that reading. CONFIRMED 2026-11-28: the operator read
                        the terms and accepted reading A ("6 我看过条款 A", 2026-11-28 decisions batch); recorded
                        in `DEP-8` (amended 2026-11-28) and `DEP-166`. The condition is met; C1 may proceed
Audit base:             origin/main @ 0b2faf2f (after #462 S33-f, #368 S34-c1, #363 S34-b, #301 S34-a)
Start condition:        S34-e merged (the shared walk-then-sit chain in clients/shared/sitting/, and the
                        2D half of AC-S34-8); #460 (16f-d2) merged or this branch rebased on it (§2.3)
Execution contract:     §12
Lifecycle:              FROZEN 2026-10-27 (header reconciled 2026-11-27); IN IMPLEMENTATION from 2026-11-28 (branch mvp0/pr-s34f-3d-sit-stand)
```

**Effort:** `mvp0`, release-blocking · **Step:** [`step-34-posture.md`](step-34-posture.md) §§8.2, 8.3, 9.1,
12–14 (the S34-f row; AC-S34-8 3D half, AC-S34-9, AC-S34-12; X-S34-6, X-S34-7; I-S34-4, -5, -8, -9;
Q-S34-12, Q-S34-14) · **Previous PRs:** [`pr-s34a-posture-pack.md`](pr-s34a-posture-pack.md) (#301),
[`pr-s34b-bodies-anchoring.md`](pr-s34b-bodies-anchoring.md) (#363),
[`pr-s34c-world-sit-points.md`](pr-s34c-world-sit-points.md) (#368, S34-c1) · **Sibling:**
`pr-s34e-2d-seated.md` (S34-e, designed in parallel; not on main at this audit) · **Consumes:**
[`pr-s33f-interiors-sit-points.md`](pr-s33f-interiors-sit-points.md) (#462: the shared decision, the depiction
file, `Human.stand()`, `SeatContact`, the `--seat` probe) · **Records:** a dated note on `ARC-147`; **a `DEP-`
record is needed** for adopting the recorded sitting clips (Q-S34f-2). This design does not write it; the
coordinator assigns the id and the record lands with C1.

**Working name:** S34-f. **Branch:** `mvp0/pr-s34f`. One worktree, one session.

**In one sentence.** S33-f already draws a seated person in 3D, but only by placing them on the seat in one
frame, only for other people, and only in Lakeside; this PR makes sitting down and standing up visible
motions recorded from real people (motion capture, retargeted onto the standard humanoid and checked
against anatomical joint limits), lets the player sit with E and stand by moving, draws the player's own body seated, gives Social
Café and Market Town their seat depictions, and turns the `--seat` probe into a gate over the points the
server discloses, in every world that has them.

---

## 0. Binding inputs

- `CLAUDE.md` §4 rules 3, 14, 15, 16. The client reports intent. The server decides who sits where.
  Height, pelvis and animation are presentation.
- Step 34 (frozen 2026-10-18): §8.1 SD-S34-8 (one shared decision), §8.2 (depictions bound by
  `{place tag, key}`; drawn-vs-disclosed check), §8.3 (the S34-f list), §9.1 (one path), I-S34-4
  (clients decide nothing), I-S34-8 (no height in the simulation).
- Q-S34c-2 (ruled 2026-10-19): `seat_offset_m` is signed. A chair's point stands behind the chair; the
  pelvis is drawn forward onto the seat.
- Q-S34-12 (ruled): clip adoption only after reading each licence at source; nothing is bought. Decided at
  this freeze (§4.2, Q-S34f-2). The step's "procedural transitions now" is superseded by the standing rule
  below, as the coordinator directed on 2026-10-26.
- Tools first, no hand-tuning (operator, 2026-10-19), as applied to natural pose by S26-c-pose (`DEP-146`):
  motion comes from real recordings, retargeted onto the standard humanoid, and checked by a joint-limit
  gate. Code may fit a clip to a seat; it never authors motion (I-34f-7).
- Q-S34-14 (ruled): Opus frame review, Haiku implementation.
- Lane-lead charter: no world-specific hard-coding; no interpenetration at rest or across animation;
  tools first, no hand-tuned per-asset numbers; every acceptance criterion names a second world or a
  generated variant.

## 1. What S34-f must still deliver (gap analysis)

The step's S34-f row predates S33-f. S33-f (#462) landed part of it. This table separates done from open.

| Step §8.3 item | State on main | Left for S34-f |
| --- | --- | --- |
| `human.gd` `stand()` | **Done**: `stand()` returns the tree to `move` and re-enables `Posture`, ground and feet (`human.gd:738-750`) | Nothing |
| Pelvis calibration | **Done, better than planned**: `sit_on(surface_y)` measures each body's own seat vertex (`SeatContact.hips_over_seat`, `seat_contact.gd:79-85`) instead of the fixed 0.250 m | Nothing |
| Sit-down / stand-up transitions, `xfade_time > 0` | **Open**: `mode.xfade_time = 0.0` (`human.gd:512`); a person snaps between poses. The seated pose itself is a code-built one-key clip (`_sit_clip`, `human.gd:544-571`), which the standing rule no longer allows | C1–C3: recorded clips, the state machine, the joint-limit gate |
| `figures.gd` reads `posture-state` | **Half**: `SliceSeating` reads it through the shared rule and calls `figures.seat()` (`seating.gd:24-42`), which **places** the figure on the seat in one frame (`figures.gd:69-80`) | C4: walk to `at`, turn, sit down; stand up, then walk |
| Player E / move-to-stand | **Open**: E is "ask words of the person faced" (`slice_link.gd:947`); nothing submits `sit` or `stand` | C5 |
| The player's own body seated | **Open**: `seating.observe` only walks `figures.nodes`; the observer is not among them (`slice_link.gd:372-395`) | C5 |
| Depictions bound by key | **Done for Lakeside only**: `sit_points/lakeside.yaml`. Social Café and Market Town disclose 21 points each (S34-c1) but have **no depiction file**, so `pose_of` returns `{}` and every seated person there is drawn standing (`seating.gd:47-50`) | C6 |
| Drawn-vs-disclosed check | **Open**: the probe only fails when no drawn seat lies under the pelvis (`slice_probe_seat.gd:138-142`); a disclosed point with no depiction is never reported | C7 |
| `--seat` probe on server-disclosed points | **Half**: the probe iterates the depiction file's points, and uses the disclosed `at` where the world discloses one (`slice_probe_seat.gd:127-131`); it runs only for Lakeside in CI (`scripts/ci_layer.py`, S33-f line) | C7 |
| AC-S34-8 (3D half of AC-13) | **Open** | C8 |
| `VIS-POSTURE` | **Open** | C9 |

## 2. Source audit (`origin/main @ 0b2faf2f`)

### 2.1 The 3D client

| # | Fact | Where |
| --- | --- | --- |
| A-1 | The tree is `Locomotion` → `Rate` → `Mode` (an `AnimationNodeTransition` with inputs `move`, `sit`), `xfade_time = 0.0` | `clients/3d-spike/scripts/human.gd:497-528` |
| A-2 | `Sit` is a one-key looping clip built in code; Quaternius' `Sitting_Enter/Idle/Exit` are in the paid tier | `human.gd:537-571` |
| A-3 | `sit(seat_y)` puts the `Hips` joint at `seat_y` after two frames (`_settle_seat`, `_place_on_seat`); `sit_on(surface_y)` then lifts it by the measured hips-over-seat | `human.gd:701-735`, `796-825` |
| A-4 | `SeatContact.lowest` CPU-skins the seat vertices (hips and upper legs) of the current pose; one rule for every body | `clients/3d-spike/scripts/seat_contact.gd:23-74` |
| A-5 | `SliceFigures.seat(id, at, yaw, height)` sets position and yaw and calls `sit_on` at once; `unseat` calls `stand()`; a seated figure is skipped by `_process` | `slice/figures.gd:66-90`, `152-159` |
| A-6 | `SliceSeating.pose_of` takes `at` and `facing` from the disclosed `sit-points` value when present, else the depiction's fallback; pelvis = `at` moved by `seat_offset_m` against facing | `slice/seating.gd:47-67` |
| A-7 | The shared decision has a posture branch: where the place discloses `sit-points`, a person is seated iff their `posture-state` names a point | `clients/shared/sitting/sit_rule.gd:95-113` |
| A-8 | The depiction file is `presentation/mineworld-default/3D/sit_points/<world>.yaml`; only `lakeside.yaml` exists | `presentation/mineworld-default/3D/sit_points/` |
| A-9 | `--seat` probe (`SliceProbeSeat`): walks the world's probe route; for each depiction point bound to the place, rays down for the drawn seat, seats every cast body, extra, default and the town figure, and fails beyond 20 mm. Windowed (skinning needs it) | `slice/slice_probe_seat.gd:1-199`; `mineworld-slice` (`--seat`) |
| A-10 | CI runs `--seat` for Lakeside only | `scripts/ci_layer.py` (the S33-f line under the clients layer) |
| A-11 | Key handling: E talk, F kick, G throw, R shove; `aim()` knows people and loose objects only | `slice/slice_link.gd:856-873`, `943-950` |
| A-12 | Every request is built in `SliceIntents`; `submit_offered` sends a complete affordance unchanged | `slice/intents.gd:1-70` |
| A-13 | `affordances(action, target)` with `target == null` returns offers directed at nobody; `sit` and `stand` have `target: None` and payloads `{point}` and `{}` | `clients/protocol/mineworld/observation.gd:200-226`; `systems/posture/src/action.rs:1-60` |
| A-14 | The player's body is an `NPC` PUPPET with a `Human` body; hidden in first person | `scripts/player.gd:159-177`; `npc.gd:83, 124-160` |
| A-15 | Furnishings are drawn from the world's `body: furnishings` by key and kind (`ARC-307`); café chairs and stools have keys such as `table.east.chair-w`, `stool.1` | `slice/furnishings.gd:149-349`; `worlds/social-cafe/places/cafe.yaml:50-64` |
| A-16 | The café's sit points stand behind their chairs and stools (Q-S34c-2): e.g. `table-1.1` at (3 648, 3 060) for the chair at (4 200, 3 060), facing 81 406 | `worlds/social-cafe/places/cafe.yaml:129-138` |
| A-17 | The street's benches are drawn by the slice's code, not from furnishings; the park has no drawn bench | `worlds/social-cafe/places/street.yaml:106-126`; `park.yaml:36-46` |
| A-18 | AC-13's harness compares frames the real Godot client submitted (`clients/protocol/evidence/request-<flavour>.json`) through `mineworld_server::semantic_core` | `tools/cli/tests/ac13_semantic_parity.rs:1-60, 176-230` |
| A-19 | The pose sheet renders P-4 seated with the client's own `human.gd` and `seat_contact.gd`; G-13 is decided there | `tools/character_pipeline/godot/pose_sheet.gd:21-35, 438-530`; `mwcast/pose_sheet.py:36` |
| A-20 | S36's contact module exists: libigl (`DEP-142`) and trimesh / python-fcl (`DEP-143`) behind `mwcast/contact.py`; tolerances in `contact_tolerances.json` (`item.overlap.parts`, `floor.sink.foot`, …) | `tools/character_pipeline/mwcast/contact.py:1-40`; `contact_tolerances.json` |
| A-21 | The station halls of Social Café and Market Town draw 34 bench rows each from furnishings, but no sit point is authored there | `worlds/social-cafe/places/station.yaml:25-40`; `grep sit-points worlds/` |
| A-22 | Lakeside does not enable `posture` yet (S34-c2 pending); its probe runs on the fallback branch | `worlds/lakeside/world.yaml` |
| A-23 | **The recorded-clip pipeline exists** (S26-c-pose, `DEP-146`): `clients/3d-spike/tools/blender/stand_from_bvh.py` imports a BVH with Blender's own importer, folds the extra chest joint in world space, renames bones to the `mixamorig_*` names, loops the take, removes root drift, and exports a GLB with one action. The GLB imports through `vitruvian_bonemap.tres` + `SkeletonProfileHumanoid` + the rest fixer, the same path as every body. Output: `assets/characters/stand_lib.glb`; attribution in `LICENSE.100style.txt` and `ASSETS.md` | `clients/3d-spike/tools/blender/stand_from_bvh.py:1-40`; `docs/decisions/DEP-146.md`; `clients/3d-spike/ASSETS.md:236-243` |
| A-24 | **The joint-limit gate exists for the arms only**: `stand_gates.gd` measures shoulder, elbow, forearm and wrist by swing–twist about the profile axes, against AAOS normal ranges (Greene & Heckman 1994), on every frame of the `Stand` loop, on all 22 bodies; `check_cast.py` re-checks the recorded numbers in CI. Hips, knees, ankles and spine are not measured | `tools/character_pipeline/godot/stand_gates.gd:1-37, 185-330`; `PIPELINE.md` §15.2 |
| A-25 | Foot planting on uneven floors uses Godot's built-in `TwoBoneIK3D` + `LimitAngularVelocityModifier3D` (`DEP-144`), wrapped in `foot_grounding.gd`. It is the adopted tool for keeping feet on the floor when a clip's pelvis is moved | `docs/decisions/DEP-144.md`; `clients/3d-spike/scripts/foot_grounding.gd` |
| A-26 | Earlier licence reading: `DEP-146` lists CMU as "licence wording ambiguous, and unverifiable here", Mixamo as "no redistribution (`DEP-8`)", HDM05 CC BY-SA, Bandai Namco and LaFAN1 non-commercial, SMPL/AMASS non-commercial. `DEP-8`'s test is whether a file may be relicensed, not only redistributed | `docs/decisions/DEP-146.md`; `clients/3d-spike/ASSETS.md:62-63, 298-306` |

### 2.2 Motion sources for sit-down, stand-up and the seated idle (licences read 2026-10-26)

| Source | Licence, as read | Sitting clips it actually has | Fit |
| --- | --- | --- | --- |
| **CMU Graphics Lab Motion Capture Database** | Notice, as mirrored: "free for use in research projects. You may include this data in commercially-sold products, but you may not resell this data directly, even in converted form"; older wording "free for use in research and commercial projects worldwide"; an acknowledgement line is asked for. Not a formal licence. The live page `mocap.cs.cmu.edu` failed TLS from this machine, so the text was read through mirrors (KIT, 4TU, Papers with Code) | Subject 114 (one performer, 120 Hz): **114_04 Getting up from chair, 114_05 Sitting in chair, 114_06 Getting up from chair**, 114_16 Sit down and stretch. High stool: 13_01–13_03 (sit on a high stool and stand), 14_27, 14_28 (high-stool sit-to-stand), 15_10. Trial names read on the KIT database's CMU import (motions #1131, #1015, #1017, #1019) | **Recommended.** The only redistributable set found with real chair and stool sit-down, stand-up and seated takes. Needs the operator's `DEP-8` ruling (the file cannot be resold, so it keeps its own notice and is not relicensed MIT) |
| 100STYLE (CC BY 4.0, adopted in `DEP-146`) | "This work is licensed under a Creative Commons Attribution 4.0 International License" (project page) | None. Every style has walks, runs, sidesteps, an idle and transitions (`BR, BW, FR, FW, ID, SR, SW, TR1–TR3`); no sitting | Keep for standing; no help here |
| ACCAD Open Motion Project | "licensed under a Creative Commons Attribution 3.0 Unported License" (ACCAD's mocap data page) | None listed: titles are dance, martial arts, running and general takes; no sit or chair take named | No |
| Quaternius UAL 1 | CC0 ("free to use in personal, educational and commercial projects"); the free Standard tier is 60–70 % of the pack | `Sitting_Enter`, `Sitting_Idle`, `Sitting_Exit` exist only in the paid tier (`human.gd:537`); the free tier's one idle was already rejected as an action-game idle (`DEP-146`) | Clean licence, but needs a purchase; game-authored, not recorded |
| Quaternius UAL 2 | CC0 (itch.io and OpenGameArt listings) | No sitting clip named in its listings | No |
| SFU Motion Capture Database | "free for research purposes. The data cannot be used for commercial products or resale" | None found | Excluded on licence |
| Mixamo | Use in projects allowed; raw character and animation files may not be distributed (Adobe FAQ text, as reposted on Adobe's forum; helpx returned HTTP 403) | Has sitting clips | Excluded (`DEP-8`, `ASSETS.md`) |
| Bandai Namco, LaFAN1, HDM05, SMPL/AMASS, COUCH | Non-commercial or ShareAlike (`DEP-146`; COUCH's licence page: non-commercial research) | COUCH has chair interactions | Excluded |

Sources: <https://www.ianxmason.com/100style/>, <https://accad.osu.edu/research/motion-lab/mocap-system-and-data>,
<https://motion-database.humanoids.kit.edu/details/motions/1131/>, <https://mocap.cs.sfu.ca/>,
<https://quaternius.com/packs/universalanimationlibrary.html>, <https://opengameart.org/content/universal-animation-library-2>,
<https://community.adobe.com/questions-696/mixamo-faq-licensing-royalties-ownership-eula-and-tos-589400>,
<https://data.4tu.nl/datasets/0448aab2-3332-449f-a8e2-d208cb58c7df>, <https://virtualhumans.mpi-inf.mpg.de/couch/license.html>.

### 2.3 Open PRs touching the same files

| PR | Touches | Effect on S34-f |
| --- | --- | --- |
| #460 (16f-d2, conflicting) | `slice/figures.gd` (one line in `_leave`), `slice_main.gd`, `slice_probe_world.gd`, both depiction scripts, `ci_layer.py` | Textual overlap only. S34-f starts after #460 merges, or rebases on it (start condition) |
| #496 | `slice/slice_layout.gd` | None expected; S34-f does not edit the layout |

## 3. Dependency on S34-e, stated precisely

S34-e owns three things S34-f consumes. S34-f does not write them.

1. **The shared walk-then-sit chain**, in `clients/shared/sitting/` (step §8.4). Given an observation and a
   sit point key, it answers the next intent: the complete `sit {point}` offer when it is available or
   refused for any reason but distance; a `walk-to` the point's `at` when the offer says `TooFarAway`; and,
   on the walk's end, the same `sit` offer again. Its file and function names are S34-e's; S34-f calls it
   by whatever name S34-e freezes.
2. **The 2D half of AC-S34-8**: the 2D client's recorded `sit` frame in `clients/protocol/evidence/` and the
   test case that compares it with the 3D frame.
3. **The rule-constant scan entry** (step §8.1) that no posture constant appears in `clients/3d-spike`.

If S34-e's design moves any of these into S34-f, that is a scope change for both designs and goes to the
operator. The posture branch of the shared decision itself already exists (A-7); neither PR rewrites it.

## 4. Scope and reuse

### 4.1 Scope

**In:**

1. Recorded clips `SitDown`, `SitIdle`, `StandUp` (a chair set and a high-stool set) from CMU mocap,
   converted by the existing BVH route and committed with their notice (C1).
2. `human.gd`: a state machine that plays them, and the fit of a clip to a seat (C2).
3. The joint-limit gate extended to hips, knees, ankles and spine, run over every frame of the new clips
   on every body, plus the ground and seat-contact gates (C3).
4. `slice/figures.gd`: a seated person walks to `at`, turns, sits down; on standing, stands up, then walks (C4).
5. The player: E on a sit point, movement or E to stand, the player's own body drawn seated, the seated
   eye height (C5).
6. `sit_points/social-cafe.yaml` and `sit_points/market-town.yaml`, generated from world data by a small
   committed tool (C6).
7. The `--seat` probe as the drawn-vs-disclosed gate over disclosed points, with the no-clipping check
   over the played clips, in every world with a depiction file, plus a generated variant (C7).
8. The 3D half of AC-S34-8 (C8).
9. `VIS-POSTURE`, `docs/HUMANOID_PROFILE.md`, `clients/3d-spike/PRESENTATION.md` §10, the `ARC-147` note (C9).

### 4.2 Reuse, both halves (`REUSE_POLICY.md`; `CLAUDE.md` §4 rule 16)

| Concern | Candidates | Choice |
| --- | --- | --- |
| Sitting motion | CMU mocap (subject 114 chair, subjects 13/14/15 stool); Quaternius UAL 1 paid clips; Mixamo; code-built keyframes | **Adopt CMU recordings** (§2.2). Mixamo excluded on licence; Quaternius needs spend; code-built motion is the hand-tuning the standing rule forbids |
| BVH → engine | Blender's BVH importer + `stand_from_bvh.py`'s steps (A-23); Expy Kit (GPL-3 add-on); Godot `RetargetModifier3D` | **Reuse the existing route.** Generalize `stand_from_bvh.py` into one script that cuts named frame ranges into named actions. No new dependency. CMU ships ASF/AMC and C3D; the BVH input is a published conversion of the same takes, named with its SHA-256 in the `DEP-` record (C1 picks and records it) |
| Retarget onto every body | `vitruvian_bonemap.tres` + `SkeletonProfileHumanoid` + rest fixer (in use) | **Reuse**, unchanged |
| Joint limits | `stand_gates.gd` ROM gate (arms, AAOS); published ROM tables | **Extend the existing gate** with hip, knee, ankle and spine rows from AAOS (Greene & Heckman 1994) and CDC Soucie et al. 2011, each with its citation. Facts, not licensed data |
| Feet on the floor when the pelvis is moved | `DEP-144` `TwoBoneIK3D` foot grounding (in use) | **Reuse** to keep the recorded feet planted when the clip is fitted to a different seat height |
| Blending states | Godot `AnimationNodeStateMachine` (engine) | **Adopt**; no hand-written blend timer |
| Interpenetration across the clip | S36's `mwcast/contact.py` (libigl `DEP-142`, trimesh / python-fcl `DEP-143`); `SeatContact`'s CPU skinning in Godot | **Reuse** the tolerance file and S36's rules; sample the clip in Godot with `SeatContact`'s skinning (no re-skinning outside Godot, as clipping-tools §1.3 advises) |

Forcing a wheel where it does not fit: a full-body IK solver that "makes the body sit" would author motion,
not fit it. Rejected for that reason (I-34f-7).

**Out:**

- The shared chain, the 2D drawing, the rule-constant scan (S34-e).
- Sit points in the station halls (A-21). That is world data (S34-c's kind of work), Q-S34f-6.
- Lakeside's `posture` and its server sit points (S34-c2).
- NPC frequency and the agent view (S34-d).
- Pulling a tucked chair out when a person sits behind it (Q-S34f-1 recommends a follow-up, S34-f2).
- Any server, contract or System change. If one seems needed, stop and escalate.

## 5. Design

### 5.1 Recorded clips (C1) — SD-34f-1

- **Takes.** Chair set: `SitDown` and `SitIdle` from 114_05 (Sitting in chair), `StandUp` from 114_04 or
  114_06 (Getting up from chair). Stool set: the same three from 13_01–13_03 or 14_27/14_28. C1 picks the
  take and the frame range of each by viewing them, records the choice and the reason in the ledger, and
  picks again only if C3's gates refuse the first choice. A take is never edited to pass a gate.
  **Correction 2026-12-29 (#1058):** the stool's `SitIdle` is 635–731 of 13_03 played there and back (`there_and_back`),
  no longer the closest pair inside 580–895: that pair's poses differ by 25.7° at the head, which jumped at each round.
  Every frame is still a recorded one (I-34f-7). The chair's loop has the same fault (9.7°) and no stretch of its take
  is still enough; §16 says what is done there.
- **Conversion.** `stand_from_bvh.py` becomes one script, `clip_from_bvh.py`, that applies the same steps
  (A-23) to named frame ranges and writes named actions; `stand_lib.glb` is re-made by it byte-equivalent,
  as its regression. Output: `assets/characters/sit_lib.glb` (chair and stool actions), imported through
  `vitruvian_bonemap.tres` like every body. A CMU skeleton maps onto `mixamorig_*` names with its own
  name table; extra joints fold away in world space, as the fourth chest joint does today.
- **Root motion.** The take's horizontal root path is kept as data on the action (a curve from the start
  to the end position). It is not played as translation; §5.2 uses it to shape the slide.
- **Notice.** `assets/characters/LICENSE.cmu-mocap.txt` carries CMU's notice and acknowledgement, the takes
  used and the changes made; `ASSETS.md` gains the entry. The `DEP-` record (id from the coordinator)
  states the `DEP-8` ruling (Q-S34f-2).
- `_sit_clip()` (the code-built seated pose) is deleted, not kept as a fallback (as S26-c-pose deleted
  `stance.gd`).

### 5.2 Playing and fitting the clips in `human.gd` (C2) — SD-34f-2

- Replace the `Mode` transition with Godot's own `AnimationNodeStateMachine`. States: `move` (the existing
  `Rate` → `Locomotion` chain), `sit_down`, `sit`, `stand_up`. `sit_down → sit` and `stand_up → move`
  advance at the end of the clip; the other two are travelled on request. Cross-fades use the engine's
  own `xfade_time`.
- **Fit, never author** (I-34f-7, amended 2026-11-29). Four adjustments are allowed, each computed from the
  seat and the body, none typed by hand:
  1. **Height.** The pelvis is offset vertically so that the body's own seat vertex (`SeatContact`) lands on
     the depiction's `seat_height_m` at the end of `sit_down` and through `SitIdle`; over the clip the
     offset blends from 0 (standing) to that value, in step with the take's own pelvis descent.
  2. **Depth.** The root slides from `at` to the pelvis point along the take's recorded root path, scaled
     to the distance the depiction asks for.
  3. **Feet.** `DEP-144`'s foot grounding keeps the recorded planted feet on the floor after (1) and (2).
  4. **Foot placement along the floor** (amended 2026-11-29, operator ruling, §15). Where the seat is low for the
     body (a long-legged body on a 0.45 m chair), the take's seated feet, on this body's leg proportions and with
     (1) applied, reach below the floor; (3) raises them, and with the foot kept flat the shin would tip forward
     over it. While the body is on its way into, on, or out of the seat (the fit's blend of (1) above 0), a planted
     foot's IK target is then also moved forward along the floor by the distance that keeps the shin at its posed
     tilt: with the thigh's vector `t` (hip to knee, as the take poses it on this body), the IK's raise `r` and the
     body's forward and up axes, `a = −t·fwd + √((t·fwd)² − r(2 t·up + r))`, the root of `|t + r·up + a·fwd| = |t|`
     that is 0 at `r = 0` (`FootGrounding.seat_advance`). Every term is the body's posed geometry or the seat's
     fit; no number is typed, no rotation is keyed, searched or solved, and the IK (`DEP-144`) still poses the leg.
     **h1 (2026-11-30, coordinator's bounded application of the 2026-11-29 ruling, §15):** `r` in the formula is
     the knee's share of the raise, `r · thigh / (thigh + shin)` (the posed bones' lengths,
     `FootGrounding.thigh_share`); the rest of the raise is taken by the shin tipping over the flat foot. Sharing
     by segment length turns hip and ankle by about the same angle for a small raise.
- The chair or stool set is chosen per seat from the depiction (`seat_height_m` above or below the two
  takes' measured seat heights' midpoint). No world or kind name decides it. **Restored 2026-12-01** (coordinator
  decision 2, §15 session 12; it had been replaced by D-s4-1's choice by reach): a take's seat height is measured on
  the body as its reach on that set (the seat its seated pose sits on with the soles on the floor), the stool set is
  taken only at or above the two reaches' midpoint, and which take is the higher is read from the takes' recorded
  seated hips heights. A seat the chosen set does not reach is `cut` (D-s4-1's fallback).
  **Added 2026-12-29** (coordinator, #1169): where the chosen set does not reach the floor, the lowest set is drawn; the
  seat stays `cut`. Reason: the higher take is a body half standing with its weight on its feet. On the café's 0.69 m
  stools, which no body reaches the floor from, it hung up to 13 cm over the seat, its sloping thighs on the stool's
  front edge. The feet then hang as they stand on an ordinary 0.45 m chair (`FootGrounding.hanging`).
- `sit_on(surface_y, animate := true)` and `stand(animate := true)`. `animate := false` jumps to `SitIdle`
  with the fit applied; the probe and the pose sheet use it for the at-rest checks.
- The hips-over-seat value is measured once per body in `SitIdle`'s first frame and cached on the `Human`.
- `is_settling()` reports a running transition, so callers do not start another.

### 5.3 The joint-limit, ground and contact gates on the clips (C3) — SD-34f-3

- `stand_gates.gd` gains rows for hip flexion, extension, abduction, adduction and rotation; knee flexion;
  ankle dorsiflexion and plantarflexion; and spine flexion, each from AAOS (Greene & Heckman 1994) or CDC
  Soucie et al. 2011 where stricter, with the citation beside the number, as the arm rows have.
- The pose sheet's probe runs the gates on **every frame** of `SitDown`, `SitIdle` and `StandUp`, on all 22
  bodies and both sets, with the fit applied at a 0.45 m seat. `check_cast.py` re-checks the recorded
  numbers in CI, as for `Stand`.
- The same run applies the ground gate (§15.1, `floor.sink.foot`) to planted feet and G-13 (±20 mm) to
  `SitIdle`. A miss fails the build and names body, clip, frame, joint and range.
- **The cross-fade out of the standing loop** (operator ruling 2026-11-29, §15). The frames of `SitDown` drawn
  while the engine's cross-fade from the standing loop (`move`) is still running are a blend of the standing loop
  and the take; they are judged by the standing loop's own gate rows (step-26 §15.1 ground; §15.2's arm rows are
  measured on the `Stand` loop itself), not by the sitting rows. Explicitly and only those frames: every other frame
  of `SitDown`, and every frame of `SitIdle` and `StandUp`, is judged by every sitting row.
- **The clavicle row's zero is the body's own standing loop** (coordinator decision (B), 2026-12-01, §15 session 13).
  CC-13's (renumbered **CC-14** at the merge with main, §15 session 14) clavicle bounds (−5.3 deg, Hallaceli et al. 2006; +6 deg, Ludewig et al. 2009) are measured from relaxed
  standing. A body's relaxed standing pose is its standing loop, not its skeleton's rest (the rig's T-pose clavicle).
  So `sit_gates.gd` first plays one whole loop of the body's `Stand` clip, after every modifier, records the mean
  `JointAngles.clavicle_elevation` per side as `clavicle_zero_deg`, and records every clavicle row (every sitting
  clip, `SitDown.xfade` and a cut seat's `SitIdle.placed`) less that zero. `mwcast/sit_gates.py` and check_cast CC-13 (now CC-14)
  fail a body or block without the zero. Generic: no body, set or world name; the zero is measured, not typed. The
  bounds are unchanged. **F1 (operator approved 2026-12-05, I-34f-7 amended):** the sitting libraries' clavicle rest is
  aligned to the standing library's (`clip_from_bvh.py` `rest_align`, the offset measured from `stand_lib.glb`), so a
  performer's relaxed stance plays as the standing loop's; the seated rows then read +4.1 / −2.7° at worst (§15
  session 14).

### 5.4 Other people (`figures.gd`, C4) — SD-34f-4

```text
posture-state appears (Seated {point})
    the figure walks to the disclosed `at` (its goal already: the server moved them there)
    → turns to the point's facing
    → sit_down (recorded `SitDown`, fitted per §5.2): the root follows the take's own path from `at`
      to the pelvis point
seated  (`SitIdle`, held; `_process` skips the figure, as today)
posture-state disappears
    stand_up (recorded `StandUp`, fitted): the root follows the take's path from the pelvis point to `at`
    → locomotion resumes toward the newest observed position
```

- **A figure first seen seated** is placed seated with no transition (it was seated before we looked).
- **A seat where the straight slide would pass through the drawn chair** is placed in one frame, as main
  does today, until S34-f2. The rule is data-derived and names no world: a negative `seat_offset_m`
  (the point behind a chair, Q-S34c-2) means the slide crosses the chair's back. The probe reports
  each such point as `cut` (never as a pass of the transition check). Q-S34f-1.
- **A seat is `cut` for a body where the played clips would bend its hip past the cited range** (operator ruling
  2026-11-30, "都按推荐", option h3 narrow form; applied as the coordinator's option (iii), 2026-11-30, which replaces
  the popliteal-height reading of that ruling; §15). Before a body first sits on a seat height, it plays the seat's
  recorded `SitDown`, the seated loop once and `StandUp` hidden, with the fit of §5.2 applied, and records its highest
  hip flexion over those frames (`Human.seat_flexion`, read by the gate's own `JointAngles.hip_flexion`, the
  cross-fade frames out of the standing loop left out as §5.3 judges them); the pair is `cut` when that exceeds the
  cited range's end, read from data (`assets/characters/sit_joint_ranges.json` `hip_flexion` max, AAOS 120°; CC-13, now CC-14,
  checks it equals the gate's table). `Human.sit_on` and `SliceFigures.seat` take a cut seat with the one-frame
  placement above and leave it in one frame; the sitting-clip probe reports the pair `CUT` (body, seat height,
  measured flexion), never as a pass or a miss. No world, seat or body name decides it; no bound changed. (Superseded
  reading, kept in §15: a seat below the body's popliteal height, `Human.knee_height()`.)
- A person who stands up and walks away at once (the server's auto-stand, SD-S34-6) plays `stand_up`
  before walking; the figure catches up by `CATCH_UP`'s existing rule. No new constant.

### 5.5 The player (C5) — SD-34f-5

- **Aiming at a seat.** `SliceSeating` adds one pickable body per depicted point in a drawn place: a box
  on the targeting layer at the pelvis point, the seat's width along the facing's normal from the drawn
  seat, carrying meta `sit_point = <key>`. `aim()` gains the kind `"sit_point"`. Nothing here evaluates
  distance or occupancy.
- **E** acts on what the reticle meets (Q-S34f-3): a person → talk (unchanged); a sit point → the shared
  chain of §3 with that key; while the player is disclosed seated → the complete `stand {}` offer.
- **Moving while seated** (Q-S34f-5). The first movement key press while disclosed seated submits the
  `stand {}` offer once. The body does not move until the observation shows the player standing. The
  client never predicts standing.
- **Far seat** (Q-S34f-4). The shared chain sends `walk-to` and then `sit`; the player's body follows the
  server's walk exactly as it does for any `walk-to`. 2D and 3D then send the same two intents.
- **The player's own body.** The observer's `posture-state` is read from the same observation; when Seated,
  the player's `Human` plays the same `sit_down` to the same pelvis point (`SliceSeating.pose_of`), and the
  correction rule (`ARC-50`) is suspended while seated, because the server's `at` and the drawn pelvis
  differ on purpose. On standing, the body returns to `at` and correction resumes.
- **The eye on the way down and up** (#903, 2026-12-24). The first-person eye is at the `Head` bone once seated. On the
  way it goes from the standing eye to the bone by how far the drawn hips have come (`HumanSeat.share`), and back the
  same way. While the body is measured on the seat (`HumanSeat.measuring`: hidden, in poses that are not where the
  person is) the eye stays where it was; it once followed those poses, down by up to 55 cm and up again. The player's
  look is measured by a hidden copy from joining on, like everybody's (`SliceFigures.premeasure_look`); a sit asked for
  before the copy is done does not wait for it but measures its one seat itself.
  This is about the eye's height. Along the ground the view still jumps to the seat and turns in one frame, as before
  (#930). A player who stands up while the body is still measured is let go at once: the measuring ends there, nothing
  of it is kept, and no getting-up clip plays, because nobody saw the body sit.
- **Camera.** First person: the eye follows the `Head` bone, so the seated eye height is whatever the body
  gives. Third person: unchanged rig. Both are presentation only.
- Refusals arrive as today (`_on_refused`) and are said in the HUD in the player's language: "that seat is
  taken" for `target_unavailable`, and so on. New catalog keys only; no rule.

### 5.6 Depictions for Social Café and Market Town (C6) — SD-34f-6

- A committed tool, `tools/presentation/sit_point_depictions.py`, writes a world's depiction file from
  world data. For each disclosed sit point it finds the furnishing whose solids are nearest along the
  point's facing line; `prop` is that furnishing's key; `seat_offset_m` is the signed distance from `at`
  to the furnishing's `at` along facing (A-16: `table-1.1` → about −0.55 m); `seat_height_m` is the
  kind's seat height from the furnishings catalogue when present, else 0.45 m (`VISUAL_SLICE.md` §3.4;
  ADA 2010 §903.5, as `lakeside.yaml` cites). A point with no furnishing on its line (the street's
  code-drawn benches) gets `prop: ""` and the bench default 0.45 m.
- The tool reads only the world's files. It names no world, place or key. Social Café and Market Town
  share place files today, so their outputs are equal; they are two files because a depiction file is
  scoped to one world (`sit_rule.gd:59`).
- Every value is then checked against what is drawn by the `--seat` probe (§5.7). A value the probe
  refuses is fixed in the world data or the catalogue, never patched in the output by hand.
- Lakeside's file stays as S33-f wrote it; S34-c2 removes its `fallback` blocks.

### 5.7 The gate: `--seat` over disclosed points (C7) — SD-34f-7

In a place that discloses `sit-points`, the probe's list is the **disclosed** points, not the file's:

1. A disclosed point with no depiction fails, naming world, place and key.
2. The pelvis point must lie over the drawn seat with margin: rays down at the pelvis and at ±100 mm
   along facing must all meet the same drawn surface within 20 mm of height. A depiction 200 mm off
   (X-S34-6) puts one ray off the seat or onto the table and fails, naming the key.
3. Every body (cast looks, extras, default, the town figure) seated there: contact within ±20 mm of the
   drawn seat (unchanged, G-13). X-S34-7 (+50 mm) fails naming point and body.
4. **The no-clipping gate over the played clips.** For each point not marked `cut`, every body plays the
   recorded `SitDown`, `SitIdle` and `StandUp` with the fit of §5.2 applied for that seat. At 30 samples per
   second, every skinned vertex (A-4's skinning) is tested against the drawn furnishings' triangles; only
   the seat surface under the pelvis and the floor under planted feet may be touched. Depth beyond
   `item.overlap.parts` in `contact_tolerances.json` fails; feet below the floor by more than
   `floor.sink.foot` fail. Bounds come from the tolerance file; none is set in code. A failure names world,
   key, body, clip, frame and the furnishing met.
   **Amendment (operator ruling D-s6-1, 2026-11-30, verbatim: "全都同意" — approved as proposed; the coordinator's
   reading, confirmed the same day, is the strict one):** the drawn seat's front edge and its backrest are named
   allowed contact surfaces, like the seat surface under the pelvis. They change the classification only: a graze
   on them within `item.overlap.parts` (2 mm) is reported as seat contact, not as a hit on other furniture. The depth
   bound does not change: penetration deeper than `item.overlap.parts` still fails on them, so the calves 17–22.5 mm
   into the seat's front edge and the chest 12.5 mm into the backrest still fail. They are fixed in the art
   (the backrest's setback or recline from the measured seated chest zone; the end standards from the knee zone) and
   in the fit (amended I-34f-7), or `cut` by a derived rule where no take clears. A bound is never widened.
5. A place the slice does not draw is reported `SKIP <place> not drawn`, never passed.

In a place that discloses none (Lakeside before S34-c2), the probe keeps S33-f's behaviour over the
fallback points. The verdict line is unchanged, so the CI layer reads it as before.

### 5.8 AC-S34-8, the 3D half (C8)

A real run of the 3D client against a real server, in Social Café: walk to `window-stools.1`, look at it,
press E. The submitted frame is committed as `clients/protocol/evidence/request-3d-sit.json` with its
transcript, the same way AC-13's talk frames were (A-18). S34-e's test case then compares it with the 2D
frame through `semantic_core`. The expected values come from the real clients, never from this PR's code.

## 6. Invariants

| Id | Invariant |
| --- | --- |
| I-34f-1 | **Clients decide nothing** (I-S34-4). No distance, occupancy or stillness test in `clients/3d-spike` for a world that discloses sit points. E sends; the server answers |
| I-34f-2 | **No seated pose without a disclosed Seated** (I-S33-5) in posture worlds, the player's own body included |
| I-34f-3 | **No interpenetration.** Seated: contact within ±20 mm. Transitions: no trunk or thigh in drawn furniture beyond the tolerance file's bound. A seat that cannot pass is `cut`, never drawn through furniture |
| I-34f-4 | **Generic.** No world, place, key or furnishing name in code or in the tool. Every number comes from world data, the furnishings catalogue, the depiction file or the tolerance file |
| I-34f-5 | **Seated contact holds at rest.** With the recorded `SitIdle`, G-13 (±20 mm) still holds on every body; the pose sheet's P-4 is re-rendered from the recording and its new numbers are recorded, not tuned |
| I-34f-6 | **No server change** (I-S34-8). Nothing in `systems/`, `contracts/`, `kernel/`, `server/` changes |
| I-34f-7 | **Fit, never author** (**amended 2026-11-29**, operator ruling "都按你的推荐", relayed by the coordinator; §15). Every frame of sitting, seated and standing comes from a recorded take. **Fitting may adjust pelvis height, foot placement along the floor, and foot IK; it never authors motion.** Concretely, code may only (a) offset the pelvis vertically to the seat height, (b) scale the take's own root path to the seat's depth, (c) keep planted feet on the floor with `DEP-144`'s IK, and (d) move a planted foot's IK target forward along the floor by the distance computed from the seat fit and the body's own leg geometry (§5.2 item 4). No bone rotation is keyed, searched or solved in code beyond `DEP-144`'s IK. `_sit_clip()` is deleted. (Before the amendment: "Code may only (a) …, (b) …, and (c) …".) **Amended 2026-12-05 (operator approved 2026-12-05): the clip builder may align a take's rest to the standing library's measured rest for bones where the two rests disagree (the clavicles); no motion is authored.** (Applied as F1 of §15 session 13: `clip_from_bvh.py`'s `rest_align`, §15 session 14.) **Amended 2026-12-29 (operator approved 2026-12-29, item 39): the clip builder may spread the step a loop makes where it starts over across that loop, where the clip's spec asks for it and up to the angle the spec names (§16). Approved for the chair's `SitIdle` only: another clip that asks needs the operator's yes.** |
| I-34f-8 | **Anatomically possible.** Every frame of every sitting clip, on every body, after the fit, lies inside the cited joint ranges (§5.3) |
| I-34f-9 | **Licence travels with the clip.** CMU's notice and acknowledgement, the takes and the changes ship beside `sit_lib.glb`; the clip is not relicensed beyond what the operator rules in the `DEP-` record |

## 7. Acceptance criteria (decided before measuring, `ARC-23`)

| Id | Criterion | Worlds |
| --- | --- | --- |
| AC-34f-1 | Another person who sits is seen walking to the point, turning and sitting down, at the recorded take's pace; on standing, standing up, then walking. A person first seen seated is drawn seated at once | Social Café (café table and street bench) **and** Lakeside (pier bench, fallback branch) |
| AC-34f-2 | The player looks at a free sit point within reach and presses E: the server records `sat-down`; the player's body (third person) is drawn seated; the first-person eye drops to the head bone. A movement key stands the player up; nothing moves before the observation says so | Social Café **and** Market Town |
| AC-34f-3 | E on a taken point shows the server's refusal and sends nothing else. E on a far point walks there and sits (the shared chain) | Social Café; Market Town |
| AC-34f-4 (AC-S34-9) | `--seat` passes: every disclosed point has a depiction; its pelvis is over the drawn seat with margin; every cast body and extra is within ±20 mm; every body passes the no-clipping gate over the played clips at every non-`cut` point | Social Café, Market Town, Lakeside, **and a generated variant**: a seeded scratch copy of Market Town whose benches and sit points are moved by a generator, with its depiction file written by C6's tool |
| AC-34f-5 (AC-S34-8) | The 3D frame for `window-stools.1` and S34-e's 2D frame have the same `semantic_core` | Social Café (the evidence world); the test is world-agnostic |
| AC-34f-6 | **Joint limits.** The extended ROM gate passes on every frame of `SitDown`, `SitIdle` and `StandUp` (chair and stool sets), on all 22 bodies, with the fit applied; the ground gate and G-13 pass on the same run; `check_cast.py` re-checks the recorded numbers | The pose sheet's cast, **and a generated variant**: the same run at seat heights drawn by a seeded generator across 0.42–0.47 m (`VISUAL_SLICE.md` §3.4) and depths across the depiction files' range |
| AC-34f-8 | **Provenance.** `sit_lib.glb` is rebuilt from the recorded BVH files (SHA-256 in the `DEP-` record) by `clip_from_bvh.py`, and the rebuild is byte-equivalent; the same script rebuilds `stand_lib.glb` byte-equivalent; no `_sit_clip` or other keyed pose remains in `human.gd` | Repository-wide (`git grep`) |
| AC-34f-7 (AC-S34-12) | `VIS-POSTURE`: the operator sits at a café table in 3D, watches a person sit and stand on a Social Café street bench, sees a seated person on the pier in Lakeside, tries a taken seat and reads the refusal, and stands by walking away | Social Café, Lakeside (the 2D step of AC-S34-12 is S34-e's) |

## 8. Planted mutations

| Id | Mutation | Must turn red |
| --- | --- | --- |
| X-S34-6 | move one Social Café depiction's `seat_offset_m` by 0.20 m | AC-34f-4 item 2, naming the key |
| X-S34-7 | raise one depiction's `seat_height_m` by 0.05 m | AC-34f-4 item 3, naming the point and the body |
| X-34f-1 | delete one point from `market-town.yaml` | AC-34f-4 item 1 |
| X-34f-2 | let `sit_down` slide straight through the chair for a negative offset (drop the `cut` rule) | AC-34f-4 item 4, naming the key and the depth |
| X-34f-3 | draw the player seated on the E press, before the observation | AC-34f-2's scripted run (`SEATED` logged before `sat-down` is observed) |
| X-34f-5 | in a test copy of `SitDown`, bend one knee 20° past full extension on one frame | AC-34f-6, naming body, clip, frame, joint and the AAOS range |
| X-34f-6 | double the fit's vertical pelvis offset | AC-34f-6's G-13 row and AC-34f-4 item 3 |
| X-34f-7 | skip the foot grounding during the fit | AC-34f-6's ground row (feet through the floor) |
| X-34f-4 | a distance test in `slice_link.gd` that refuses E beyond 0.75 m | S34-e's rule-constant scan entry |

## 9. Test ownership

| Failure class | Owner | Runs where |
| --- | --- | --- |
| Joint limits, ground and G-13 on every clip frame, every body | the pose-sheet probe with the extended `stand_gates.gd`; `check_cast.py` in CI | Godot (pose sheet) + Python |
| Clip provenance and rebuild | `clip_from_bvh.py` rebuild compared byte-wise; `git grep` for keyed poses | Blender (local, `with-slot.sh`) |
| Seat contact, depiction coverage, pelvis over seat, no clipping over the played clips | `--seat` probe (`slice_probe_seat.gd`), CI clients layer | Godot, windowed, Linux CI per `ci_layer.py`; locally through `with-slot.sh` |
| The 3D request equals the 2D one | `ac13_semantic_parity.rs` (S34-e's case, S34-f's evidence) | cargo |
| Player and figure behaviour (AC-34f-1…3) | a scripted connected run (`mineworld-slice --world=<w> --sit`), printing `SAT`, `STOOD`, `REFUSED <code>`, `CUT <key>` lines, compared by a `tools/cli/tests/` test like `agent_with_3d_observer.rs` | Godot + server, `#[ignore]`d locally, run by the clients layer |
| The tool's output | its own `pytest` over world fixtures plus the generated variant | Python |
| No server change | `git diff --stat` in review | — |
| Real-LLM Gate | **NOT REQUIRED**: no model is involved | — |

Static ownership: `gdlint`/Godot import errors and `ruff`/`pyright` for the tool; no unit test repeats them.

## 10. Commit plan

Each commit tracks Implementation, Validation and Review separately.

**Reconciled 2026-12-06 (session 14), strictly from the ledger.** Ticked, with the evidence: C0 (frozen design;
`check_doc_headings.py` PASS in C9; questions with recommendations at the freeze). C1 Validation (both sit GLBs, the
sidecars and `stand_lib.glb` rebuilt byte-equal, 2026-11-29 and again session 14). C2 Validation (G-13 PASS on all 22
bodies, both sets; `--seat` on Lakeside PASS, sessions 2-14; X-34f-6/-7 red; P-4's re-render recorded as not applicable
by the operator's decision 2, option (a), confirmed by the red team 2026-11-30). C3 Validation (AC-34f-6 PASS, sessions
5-14; X-34f-5 red, 2026-11-30 h3 and session 2; `--self-test` PASS 53) and Review (ranges sourced in a data file,
red team 2026-11-30; no bound changed, red team 2026-12-06). C6 Implementation (café rows format 2, the street rows from
the world's bench; the park outside the ruling) and Validation (tool tests PASS; X-34f-1 red; `cargo test --test
sit_point_depictions` PASS, session 4). C7 Implementation (items 1-5, item 4 headless) and Validation (items 1-5 PASS on
three worlds and the variant at 60 and 240 frames/s; X-34f-2, X-S34-6, X-S34-7 red on `b7a00835`'s code, §15 session 14).
**Ticked later (2026-12-06), red team `_reviews/608-20261206-final.md`:** C1 Review (PASS-WITH-NITS), C2 Review
(PASS-WITH-NITS; `Posture.seated()` deleted), C5 Review (PASS), C6 Review (PASS). **Ticked after the red team's R1/R2 re-check of `90f6ef6d` (PASS-WITH-NITS, both notes folded in):** C4 Review
(R1: a figure leaving while rising stands first; `leave_rising_check.gd` with the handover jump) and C7 Review (R2:
G-13 from `sit_joint_ranges.json` `seat_contact`). No C0-C7 Review item is left unticked; C9's Review (docs) stays
self-reviewed, independent review pending.

### C0 — Design (this file), docs only
- [x] Implementation: this file. **Ticked 2026-12-06 (session 14) from the ledger:** the frozen design (Lifecycle: FROZEN 2026-10-27).
- [x] Validation: `python3 -I scripts/check_doc_headings.py`. **Ticked 2026-12-06 (session 14) from the ledger:** PASS in C9 (session 8).
- [x] Review: scope equals step §8.3 minus S33-f's delivered part (§1); every question in §14 has a recommendation. **Ticked 2026-12-06 (session 14) from the ledger:** reviewed at the operator's freeze (2026-10-27); §14's questions each carry a recommendation.

### C1 — Recorded sitting clips (needs the `DEP-` ruling, Q-S34f-2)
- **Goal:** the motion comes from real people. **Files:** `clients/3d-spike/tools/blender/clip_from_bvh.py` (generalized from `stand_from_bvh.py`, which it replaces), `assets/characters/sit_lib.glb` and its `.import`, `assets/characters/LICENSE.cmu-mocap.txt`, `clients/3d-spike/ASSETS.md`, the `DEP-` record with the coordinator's id.
- [x] Implementation: SD-34f-1. Download the chosen takes (no purchase), record each file's SHA-256 and source URL; pick and record frame ranges; build `sit_lib.glb`. Done in `1fc7bf15` (two GLBs, bounded deviation, §15).
- [x] Validation: `clip_from_bvh.py` rebuilds `stand_lib.glb` byte-equivalent and `sit_lib.glb` reproducibly (AC-34f-8); Godot imports `sit_lib.glb` through `vitruvian_bonemap.tres` with no unmapped bone. Partial: `stand_lib.glb` byte-equal PASS and both sit GLBs import (`ci_gdparse` PASS), §15. 2026-11-29 (C1 repair, §15): the sit GLBs and sidecars rebuild byte-equal (PASS, before the repair, from `1fc7bf15`'s script); after the repair `stand_lib.glb` is still byte-equal (PASS) and the converted clips keep the take's segment tilts within 1.2° (PASS); the repaired sit GLBs' own byte-equal rebuild: NOT RUN. 2026-11-30: chair `SitIdle` and the stool set re-picked under §5.1 (`144372a3`, `aaaddf17`; §15); rebuilt by the unchanged converter; byte-equal re-run: NOT RUN. 2026-11-29 (after the ruling, §15): both sit GLBs, both sidecars and `stand_lib.glb` rebuilt **byte-equal (PASS)**; `ci_gdparse` PASS. Unchecked only for the Review item below.
- [x] Review: no rotation is written by the script except the world-space fold and the rename; the notice ships with the clip (I-34f-9). **Ticked 2026-12-06: red team `_reviews/608-20261206-final.md` C1 PASS-WITH-NITS (the rest edit of F1 within I-34f-7 as amended 2026-12-05; nit fixed: the Stand action by exact name).**

### C2 — Playing and fitting the clips in `human.gd`
- **Files:** `clients/3d-spike/scripts/human.gd`, `foot_grounding.gd` only if a call site is needed.
- [x] Implementation: SD-34f-2: the state machine; the three fits; the set choice from `seat_height_m`; cached hips-over-seat; `animate` flags; `is_settling()`; delete `_sit_clip()`. Committed as C2 (§15, 2026-11-29 entry); the feet fit needed `GroundContact.lift_hips` (bounded deviation, §15).
- [x] Validation: the pose sheet's P-4 re-rendered from `SitIdle`; G-13 passes on all 22 bodies (I-34f-5); `--seat` on Lakeside passes; X-34f-6 and X-34f-7 red with C3's run. `ci_gdparse` PASS. G-13 on the first two bodies: **FAIL** for the protagonist at the chair seat (−26.1 mm at the seated loop's first frame), PASS for bob-achterberg and for both at the stool (§15). P-4 re-render, the 22-body run, `--seat` on Lakeside, X-34f-6/-7: NOT RUN. 2026-11-30 (`1ebede9d`, `aaaddf17`, §15): G-13 **PASS on all 22 bodies, both sets** (chair −4.5…+12.7 mm, stool −4.8…+19.2) and ground PASS, after the grounded seat measurement and the IK-carry fix; X-34f-6 and X-34f-7 red (PASS as mutations). P-4 re-render and `--seat` on Lakeside: NOT RUN.
- [x] Review: I-34f-7 — the diff keys, searches or solves no bone rotation; every number traces to the seat, the body or the take. Self-review done: the clip is only moved (`_inst.position`) and grounded by `DEP-144`'s IK; `_sit_clip` deleted; `SEAT_XFADE_S` (0.2 s) is a blend time, not a pose. Independent review pending.

### C3 — The joint-limit gate on the clips
- **Files:** `tools/character_pipeline/godot/stand_gates.gd` (or a sibling `clip_gates.gd` sharing its swing–twist code), `pose_sheet.gd` (run the gates over the three clips), `scripts/check_cast.py`, `PIPELINE.md` §15.
- [x] Implementation: SD-34f-3: hip, knee, ankle, spine rows with citations; every frame, all 22 bodies, both sets, the fit applied; the ground gate and G-13 on the same run; the seeded seat-height and depth sweep (AC-34f-6's variant). As `clients/3d-spike/tools/sit_gates.gd` + `mwcast/sit_gates.py` + `cast.py sit-gates [--sweep SEED] [--write] [--no-ik|--plant-knee DEG|--plant-lift F]` + check_cast **CC-13** + PIPELINE.md §15.3 (bounded deviation: client-project probe, §15). CC-13 is not yet wired to the manifests (nothing recorded).
- [x] Validation: AC-34f-6 passes; X-34f-5 red naming the joint and range, reverted; recorded numbers re-checked by `check_cast.py --self-test`. `check_cast.py --self-test` PASS (44 cases, incl. CC-13: knee 20° past extension, ankle, sunk foot, seat +25 mm, stale hash). Two-body run **FAIL** (61 misses) because the converted clips' pelvis channel is impossible (C1 defect, §15); the 22-body run, the sweep and X-34f-5/-6/-7: NOT RUN (meaningless until C1 is repaired). After the C1 repair (§15, 2026-11-29 late): two-body run **FAIL, 20 misses** (from 61): trunk −18…+47°, hip flexion ≤114.3° now plausible; left: chair G-13 +25…+66 mm, feet −10…−37 mm in the transitions, chair hip rotation −59°, ankle dorsiflexion up to 13.6°. 2026-11-30 (§15): 22 bodies **FAIL, 19 misses** (from 188): chair ankle dorsiflexion 13.2–15.6° (IK on long legs; take ≤ 2.7°) and knee −0.2…−1.5° in the cross-fade's first frames; sweep (seed 1) FAIL, 49 misses, same two classes (ankle up to 16.9°). X-34f-5 red naming body, clip, frame, joint and range (PASS as mutation). Escalated; `--write`/CC-13 withheld. 2026-11-29, after the operator's ruling ((A) foot placement, (B) cross-fade judged by the standing loop's rows; §15): 22 bodies **PASS, 0 misses**; sweep (seed 1) **FAIL, 3 misses** (hip flexion 120.2–121.2° vs 120 at 0.427 m, three long-legged bodies); X-34f-5/-6/-7 red (PASS as mutations); `--self-test` PASS (46). Stopped; `--write`/CC-13 withheld pending a ruling on the hip class. 2026-11-30, h1 (coordinator, §15): 22 bodies **PASS**; sweep seeds 1–5: **FAIL** 2 / 4 / 1 / 5 misses, seed 5 PASS — hip flexion 120.2–121.3° at seats 0.423–0.432 m on vera, felix, nils; X-34f-5/-6/-7 red. Stopped again; `--write`/CC-13 withheld. 2026-11-30, h3 (operator ruling, popliteal knee, §15):
  22 bodies **PASS** (34 pass, 10 cut, 0 miss); sweep seeds 1–5 **PASS** (0 misses each; cut pairs reported);
  X-34f-5/-6/-7 red on alba-ferreira; `--write` done; CC-13 wired, `check_cast.py` PASS, `--self-test` PASS (48).
  **AC-34f-6: PASS.** Superseded 2026-11-30 (session 2) by option (iii) (§5.4, §15): 22 bodies **PASS, 44 pass / 0
  cut / 0 miss** (every body animates at the real seats); sweep seeds 1–5 **PASS, 0 misses** (cut 2 / 3 / 1 / 4 / 0);
  `--self-test` PASS (49). The `--write` and mutation re-runs on the final content: see the last §15 entry.
  Session 5 (D-s4-1, the set by reach): 22 bodies **PASS, 20 pass / 24 cut / 0 miss** (`--write`, recorded); sweep
  seeds 1-5 **PASS, 0 misses**; `--self-test` **PASS (51)**; `check_cast.py` PASS. Mutations not re-run this session.
  Session 7 (the stool rest 320 → 127; fit 4's step weighted by the cross-fade): 22 bodies **PASS, 20 / 24 / 0**
  (recorded), sweeps 1-5 **PASS, 0 misses**, `check_cast.py` PASS, `--self-test` PASS (51), stool GLB byte-equal on a
  second build. Mutations: NOT RUN this session.
  Session 11 (the trunk and played-leg zones added, the frame after `StandUp` left out of the zones): 22 bodies **PASS,
  20 / 24 / 0** (`--zones --write`, recorded), sweeps 1-5 **PASS, 0 misses**, `check_cast.py` PASS, `--self-test` PASS
  (51), pytest 253 passed. Mutations: NOT RUN this session.
  Session 12 (decision 1, the step faded out before `StandUp`'s last transition; decision 2, §5.2's set rule restored):
  22 bodies **PASS, 19 / 25 / 0** (`--zones --write`, recorded; hana-sato cut at 0.45 m), sweeps 1-5 **PASS, 0
  misses**, `check_cast.py` PASS, `--self-test` PASS (52), pytest 254 passed. Mutations: NOT RUN this session.
- [x] Review: each new bound has its source beside it; no bound was widened after a measurement. Bounds and sources were fixed before the first run and are unchanged; hip rotation and trunk ranges are flagged as second-hand sources.

### C4 — Other people sit and stand
- **Files:** `slice/figures.gd`, `slice/seating.gd`.
- [x] Implementation: SD-34f-4, including the first-seen and `cut` rules. The previous session's diff, committed after review (2026-11-29): `seat(id, at, yaw, height, point, depth)` walks a figure already in view to its point, turns, then plays `SitDown`; a figure first seen seated (`_fresh`), a seat without a point and `depth <= 0` (`cut`, logged `CUT`) are placed at once; `unseat` plays `StandUp` and walking resumes at `seat_settled("up")`; `SliceSeating.depth_of` reads the depth along the facing from the shared rule's `at` and pelvis.
- [x] Validation: the scripted run on Social Café and on Lakeside logs walk, turn, `sit_down`, `stand_up` per AC-34f-1. **Session 8: PASS on both** (`26d82bb0`: the runtime measure fixed to the gate's surroundings, `seat_measure_check` added; §15 session 8). `ci_gdparse` PASS only; the scripted run (`--sit`) does not exist yet: NOT RUN. Session 4: `--street --watch=300` with the server's `--town`: no person sat in 300 s, so watching cannot show AC-34f-1; a sitter is needed (§15 session 4). Session 5: `client_3d_sit_observer.rs` (2D sitter through the server, 3D observer): **Social Café `table-2.2` PASS** (SIT_DOWN, SAT, STAND_UP, STOOD in order; found and fixed a stand-during-measurement race); Lakeside: NOT RUN. Session 6: **Lakeside `pier-bench.2` PASS** (the sitter walks in from the cottages; SIT_DOWN, SAT, STAND_UP, STOOD in order, one `sat-down`, one `stood-up`). **AC-34f-1: PASS on both worlds.** Session 7: `table-2.2` is cut (D-s6-2), so the Social Café scene moved to the street
bench: **FAIL** (the sitter drawn `CUT` by a runtime hip-flexion measure of 138.7° that the probe and C3 do not see;
defect recorded, §15 session 7); Lakeside re-run **PASS**.
- [x] Review: `_process` still skips seated figures; `_leave` unseats; no position reaches the server. **Ticked 2026-12-06: red team re-check of `90f6ef6d` (`_reviews/608-20261206-final.md`), R1 PASS: a leaving figure stands, then walks; the open point below is fixed.** Self-review: `_process` skips seated figures except the `approach` walk; `_leave` calls `unseat` (a seated figure leaving starts `StandUp` and is then dropped — its `seat_settled` finds no node and clears the entry); positions are drawing only. Open: a figure leaving while rising keeps playing the clip as it walks; to settle in C4's scripted run.

### C5 — The player
- **Files:** `slice/slice_link.gd`, `slice/seating.gd`, `slice/intents.gd` (only if the chain needs a send helper), `player.gd`, `correction.gd` (suspension while seated), the HUD catalog files.
- [x] Implementation: SD-34f-5. Session 8: `slice/player_seat.gd` (`SlicePlayerSeat`: pick volumes on the new
  `Build.LAYER_TARGET`, E through S34-e's chain, the paced far-seat walk, the player's body seated from its own
  `posture-state`, hold/release), `player.gd` (`held`, `move_wished`, the eye at the `Head` bone), `camera_rig.gd`
  (`eye_height`), `targeting.gd` (the layer, `sit_point`), `intents.gd` (`SIT`, `STAND`, `walk_step`), `slice_link.gd`
  (`press_e`, no `move` and no correction while held or walking, `adopt_server_position`, `_reason_of`), catalog keys
  `reason.sit.target_unavailable` / `reason.sit.too_far_away` (en, zh_Hans, pot). Bounded deviations, §15 session 8.
- [x] Validation: AC-34f-2 and -3 on Social Café and Market Town; X-34f-3 red then reverted. Session 8:
  `client_3d_sit_player.rs` (`--slice-sit-play`, `slice_probe_sit.gd`) **PASS on both worlds** (§15 session 8);
  X-34f-3 **RED** ("drawn SEATED on a seat the world refused"), reverted.
- [x] Review: I-34f-1 — grep the diff for any distance or occupancy test; refusals come only from the server. Self-review
  done (§15 session 8); independent review pending.

### C6 — Depiction files from world data
- **Files:** `tools/presentation/sit_point_depictions.py` and its test; `presentation/mineworld-default/3D/sit_points/social-cafe.yaml`, `market-town.yaml`.
- [x] Implementation: SD-34f-6; sources block as `lakeside.yaml` has. 2026-11-30: café rows are S34-e's format-2 files
  (bounded deviation, §15); the street-bench rows are BLOCKED: the drawn bench (1.165 m wide, top 0.65 m) cannot carry
  the three disclosed places of a 1.9 m bench (escalated, §15 session 2, decision 4). Session 3 (coordinator decision,
  change the art): the street bench is drawn from the world's bench, and the tool writes the 6 street rows per world
  (`91df5803`, §15 session 3). Park points: no drawn bench, no row (outside the ruling).
- [x] Validation: tool tests on both worlds and on the generated variant; X-34f-1 red with C7. Session 3: the tool's
  tests 3 PASS (`python3 -I`, incl. a seeded moved-bench variant); its rows checked by `--sit-points` on both worlds:
  PASS (345 rows each). X-34f-1 red (session 2). `cargo test --test sit_point_depictions` after its count change: NOT RUN
  (both slots held by other lanes). Session 4: **PASS** (2 passed).
- [x] Review: the tool reads no name; each output value traces to a world field or a cited default. **Ticked 2026-12-06: red team `_reviews/608-20261206-final.md` C6 PASS (identical output on a fully renamed Market Town; a planted name dependency gives 12 differences).**

### C7 — The seat gate and the no-clipping gate over the played clips
- **Files:** `slice/slice_probe_seat.gd`, `mineworld-slice` (help text), `scripts/ci_layer.py` (Social Café and Market Town `--seat` lines), `contact_tolerances.json` only if an existing region does not fit (then a new region with rationale and source).
- [x] Implementation: SD-34f-7 items 1–5. Items 1, 2, 5 done (`bcb0c8d5`, `f4660ea1`); session 2: rows name the IK state,
  a run with no row fails. Item 4 (no-clipping over the played clips): NOT BUILT. Session 3: seats in place art; item 4
  built (`f289b633`, opt-in); the Social Café and Market Town lines in `ci_layer.py` (`--limit 1800`).
- [x] Validation: the probe passes on three worlds and the variant; X-S34-6, X-S34-7, X-34f-2 each red, reverted, outputs recorded.
  Session 3: items 1-3, 5 **PASS** on Social Café and Market Town (345 rows each) and Lakeside (667, session 2); item 4
  **INCONCLUSIVE** (built; feet sink findings and an inside test that misses the chair under X-34f-2; §15 session 3);
  X-34f-2 not red by its own class; the generated variant: NOT RUN. Session 4: item 4's two defects fixed (poses read
  after the modifiers; the empty triangle grid); **X-34f-2 RED** by the inside class naming `table-1.1`, the chair and
  the depth (Hips 30.7 mm, LeftUpperLeg 66.6 mm). §13 coverage on Social Café (partial, 52 body runs): item 4 **FAIL**,
  2 pass / 50 fail, on real clipping (hands through the street bench standards' armrests, feet into the standards,
  toes into `table-2.2`'s table base; D-s4-2); not in CI. Seated-feet row added to items 1-3, 5 (chair take; D-s4-1 for the stool take); X-34f-7 red by it.
  Session 5: items 1-3, 5 with the feet row on both takes: **Lakeside PASS (667), Social Café PASS (345), Market Town
  PASS (345)**; item 4 still not in CI: D-s4-2 stopped (the measured zones leave no clear standard on the 1.9 m bench;
  `table-2.2`'s pedestal), §15 session 5. Session 6 (zones on the seated loop, validated; street bench on end standards,
  no armrests): item 4 street bench `north.1` 16 pass / 2 cut / 5 fail, Lakeside 68 pass / 77 fail / 17 cut, both **FAIL**
  on classes D-s6-1 lists; `table-2.2` pedestal not built (D-s6-2); **item 4 not in CI**; X-34f-2 **RED** on Lakeside
  `long-table.1` (Hips 10.2 mm, RightUpperLeg 103.1 mm inside the chair), reverted.
  Session 7 (fixes (1) near camera, (2) bench rows clear of sitters, (3) the step's weight; D-s6-2 the slide rule):
  items 1-3, 5 **PASS on Lakeside (667), Social Café (345), Market Town (see §15)**; item 4 Lakeside 99 pass / 45 fail
  (from 68 / 77), Social Café 27 / 19, no hand and no foot-under-floor finding left; the rest is D-s6-1's classes
  (pending with the operator); **item 4 not in CI**.
  Session 11 (D-s6-1 strict): classification built; two gate defects fixed (the node not moved at the end of
  `StandUp`, which made the 17-22.5 mm "calves" class; undrawn frames passed); the back and end standards from the
  played zones. Fully sampled item 4: Social Café 28 / 2, Market Town 43 / 3, Lakeside 33 / 4 (chest and standards
  gone on the street benches; residual front-edge calves on hana-sato, hugo-marchetti, and end-of-`StandUp` pops on
  Lakeside), **FAIL**; 16 + 107 runs and the variant INCONCLUSIVE (undrawn display). Items 1-3, 5 PASS on all three and
  the variant (seeds 1, 2). X-34f-2 NOT RUN; item 4 not in CI (§15 session 11).
  Session 12 (decisions 1-4; `--sit-points` keeps its window on top): Market Town item 4 **FAIL**, 14 pass / 3 fail
  on drawn frames / 27 unmeasured (another lane's window beside it): a new class, lower legs into a standard's leg
  at the end of `StandUp` (alba-ferreira up to 21.4 mm), and hugo-marchetti's front edge (5.1-8.7 mm). Items 1-3, 5:
  see §15 session 12. Item 4 not in CI; X-34f-2 NOT RUN (both conditional on item 4 passing).
- [x] Review: no bound set in code; `SKIP` and `cut` never counted as passes. **Ticked 2026-12-06: red team re-check of `90f6ef6d` (`_reviews/608-20261206-final.md`), R2 PASS: G-13 read from one source; `pose_sheet.gd`'s existing constant pinned by a test.**

### C8 — AC-S34-8 evidence
- **Files:** `clients/protocol/evidence/request-3d-sit.json` and its transcript.
- [x] Implementation: §5.8. If S34-e's test case is not on main, this commit waits; it is not rewritten here. Session 9
  (`c512b0f6`): S34-e's design (AC-e-4) puts "the 3D half and the comparison" in S34-f and left no 2D frame on main, so
  both frames come from one recording test, `client_3d_sit_player.rs` `both_clients_ask_for_the_same_seat` (§15 session 9).
- [x] Validation: `cargo test -p mineworld-cli --test ac13_semantic_parity` through `with-slot.sh`. Session 9: **PASS** (3,
  incl. `a_click_and_an_e_on_a_seat_submit_the_same_sit`); planted `target: "10"` in the 3D frame: **RED**, restored.
- [x] Review: the frame came from a real run, not from an editor. Session 9: written by the recording test from the two
  clients' printed frames (`REQUEST` / `SIT-RECORD`), only whole numbers normalized (`godot3d::whole`) and the
  checkout's path in the transcripts written `<repo>`.

### C9 — Docs and VIS-POSTURE
- **Files:** `docs/ACCEPTANCE.md` (a `VIS-POSTURE` row), `docs/HUMANOID_PROFILE.md` (the sitting clips, their fit, the cached hips-over-seat), `clients/3d-spike/PRESENTATION.md` §10 (disclosed points first; the tool), `clients/3d-spike/README.md` (one line: how to sit), `docs/decisions/ARC-147.md` (dated note), `python3 -I scripts/check_decision_ids.py --write-index`.
- [x] Implementation: as listed; a short operator test list for `VIS-POSTURE`. Session 8 (ACCEPTANCE §7 row and
  test list with the known limitations; HUMANOID_PROFILE §4 "Sitting"; PRESENTATION §10 "Disclosed points first";
  README's E row; ARC-147 note 2026-11-30).
- [x] Validation: doc scripts PASS. Session 8: `check_decision_ids.py --write-index` (271 ids, index current),
  `check_doc_headings.py` PASS.
- [x] Review: no spec text contradicts step §8; the README stays short. Self-review done; independent review pending. **Ticked 2026-12-06: red team `_reviews/608-20261206-final.md` C9, FAIL until R3, then PASS-WITH-NITS; R3 and both nits fixed (§15 session 14); step §8.3's superseded parts go to the backward update (§12 note).**

## 11. Decisions proposed

- **SD-34f-1…7** as in §5.
- **Q-S34-12 answered (recommendation):** adopt CMU mocap takes for sit-down, seated idle and stand-up
  (chair: subject 114; stool: subjects 13/14), converted by the existing BVH route and retargeted through
  the standard humanoid import, gated by the extended joint-limit gate and the no-clipping gate. Mixamo
  is rejected (raw files may not be redistributed); Quaternius' sitting clips need a paid tier; 100STYLE and
  ACCAD have no sitting take; SFU, COUCH and the rest are non-commercial.
- **A `DEP-` record is needed** before C1 lands. It records the adoption, the rejections above, the takes
  and their SHA-256, and the operator's `DEP-8` ruling on CMU's notice. This design does not write it.

## 12. Execution contract

```text
Repository / worktree:  yuema137/MineWorld · /Users/yuema137/mineworld-worktrees/s34f-3d-sit-stand
Branch / base:          mvp0/pr-s34f from origin/main after S34-e and #460 merge and this design freezes
Implementer:            Haiku, from this commit plan (Q-S34-14); Opus picks the takes in C1, reviews C2's
                        frames and C3's and C7's gates
Start of C1:            only after the operator's DEP-8 ruling and the DEP- record (Q-S34f-2)
Authorized (on freeze): implement, validate locally through cast-slots/with-slot.sh, commit, push, open the PR
Validation budget:      the probes and tests named per commit (speed-first charter); full suites at milestone
Stop condition:         MERGE-READY: PR number and head SHA reported to the coordinator
Merge boundary:         the coordinator merges; never this session
Escalate:               any server or contract change; any change to S34-e's shared files; a bound in code
Post-merge sync owner:  this session owns this file's ledger; the primary session owns step-34 and overall
```

**Post-merge backward update (recorded 2026-12-06, coordinator):** step §8.3's procedural sit/stand transitions and
its fixed 0.250 m pelvis are superseded by this PR (recorded clips fitted per §5.2, the pelvis point from the
depiction; this file's line 52 and §1's pelvis row). The step-34 document must be corrected in the backward update
after merge; the primary session owns it.

## 13. Risks

| Risk | Mitigation |
| --- | --- |
| #460 and S34-f both edit `figures.gd` and the probe family | Start after #460, or rebase; the overlap is small (§2.3) |
| S34-e slips | C1–C4, C6, C7 do not need it; C5's far-seat path and C8 wait |
| Café chairs are all `cut` in S34-f, so the café shows snaps at tables | Recorded per point by the probe; S34-f2 (Q-S34f-1) |
| The operator does not accept CMU's notice under `DEP-8` | C1 stops; nothing else is lost. The fallback is the Quaternius UAL 1 paid tier (CC0), which needs a spend approval with a cap |
| CMU's live terms page could not be read here (TLS failure); the text came from mirrors | The `DEP-` record quotes the page as read in a browser by the implementer or the operator before C1 lands |
| The 2001–2003 takes are noisy: foot slide, hand jitter, no fingers | Foot grounding (`DEP-144`) pins planted feet; the gates decide; another take is picked if one fails. No take is edited to pass. Fingers keep the bodies' rest curl, as with `Stand` |
| One performer's chair height differs from ours | The fit (I-34f-7) moves the pelvis and scales the root path only; AC-34f-6's sweep proves it over the seat range |
| The recorded hands push on armrests our chairs do not have | Seen in C1's viewing; such a take is not picked |
| The no-clipping gate is slow (CPU skinning per frame, per body, per point) | Every body at one point per group and per set; one body per build class at the rest; the full sweep runs at the milestone |
| Correction suspended while seated hides a real server move | Suspension ends on any change of the disclosed point or on standing; a moved seated person is a server bug S34-b's tests own |
| The player's own seated body clips the camera in first person | The body is hidden in first person (A-14); only the eye moves |

## 14. Operator questions (each with a recommendation)

**Ruled 2026-10-27 (operator, primary session):** every question below is answered as recommended.

| Id | Question | Recommendation |
| --- | --- | --- |
| **Q-S34f-1** | A chair's sit point stands behind the chair (Q-S34c-2). Sliding the body onto the seat would pass through the chair's back. Split the "pull the chair out, sit, tuck in" motion into a follow-up S34-f2, and draw those seats with today's one-frame placement until then? | **Yes, split.** S34-f animates benches and stools with open fronts; chair seats are `cut` and reported per point. S34-f2 adds the chair motion with its own contact gate |
| **Q-S34f-2** | Q-S34-12: where does the sitting motion come from? CMU's notice lets the data go into products but forbids reselling it, even converted; under `DEP-8` it therefore keeps its own notice and is not relicensed MIT. Accept that? | **Adopt CMU mocap**: chair takes 114_04/114_05/114_06, stool takes 13_01–13_03 or 14_27/14_28, converted by the existing `stand_from_bvh.py` route (generalized), retargeted through `vitruvian_bonemap.tres` + `SkeletonProfileHumanoid`, gated by the extended AAOS/CDC joint-limit gate and the no-clipping gate. Code only fits a clip to the seat. Ship the clip with CMU's notice, not relicensed. A `DEP-` record is needed (not written here). Rejected: Mixamo (no redistribution), Quaternius sitting clips (paid), 100STYLE and ACCAD (no sitting take), SFU/COUCH/LaFAN1/AMASS (non-commercial) |
| **Q-S34f-3** | E is "talk" today. Make E act on what the reticle meets: a person → talk, a seat → sit, while seated → stand? | **Yes.** One key, as Minecraft-like play expects; no new binding to learn |
| **Q-S34f-4** | E on a seat that is too far: walk there and sit (the shared chain), or only say "too far"? | **Walk there and sit**, through S34-e's shared chain, so 2D and 3D send the same two intents (step §8.4) |
| **Q-S34f-5** | A movement key while seated: send `stand` and wait for the world (one round trip), or move at once and let the server auto-stand? | **Send `stand` and wait.** The client never predicts posture; the delay is one observation |
| **Q-S34f-6** | The station halls draw 34 benches each in Social Café and Market Town, but have no sit points. Add them here? | **No: a small data PR, S34-c3,** under S34-c's frozen rules. S34-f's gate covers whatever points the world discloses |
| **Q-S34f-7** | Social Café and Market Town depiction values: generate them from world data with a committed tool, or author them by hand? | **Generate** (tools first, no hand-tuning). The probe then checks every value against what is drawn |

## 15. Evidence ledger

**2026-10-26, revision 2 (design, before freeze).** The coordinator rejected revision 1's Q-S34f-2 ("build
the animations in code"): it breaks the standing rule "tools first, no hand-tuning", which S26-c-pose
(`DEP-146`) already applied to natural pose. Revision 2:

- surveys redistributable sitting motion at source (§2.2) and recommends CMU takes;
- reuses the repository's recorded-clip route (A-23) and joint-limit gate (A-24), and extends the gate to
  the lower body (§5.3);
- adds I-34f-7 (fit, never author), I-34f-8 (joint limits), I-34f-9 (licence), AC-34f-6 (joint limits on
  every frame), AC-34f-8 (provenance), X-34f-5…7, and the no-clipping gate over the played clips (§5.7
  item 4);
- re-orders the commit plan (C1 clips, C2 fit, C3 gates, then the client work);
- states that a `DEP-` record is needed and does not write it.

Implementation evidence: none yet.

**2026-11-28, implementation (C1, recorded clips).** Owner: Claude (Opus 5.5), worktree
`mineworld-worktrees/impl-s34f`, base `origin/main @ 6b7e856f`.

- **Licence.** The operator's `DEP-8` ruling (2026-11-28, reading A) is recorded as an amendment of `DEP-8` and in
  `DEP-166` (the id the coordinator left to this PR: the next free one). `LICENSE.cmu-mocap.txt` ships beside the
  clips (I-34f-9). No spend; the Quaternius fallback was not used.
- **Source.** B. Hahne's 2010 BVH conversion, mirrored at `github.com/meshula/cmu-mocap` @ `09a07f54` (downloaded
  through `gh api`). Candidates downloaded and hashed: 114_04, 114_05, 114_06, 114_16, 13_01–13_03, 14_27, 14_28.
- **Takes and frames, chosen from each take's hips-height profile** (`_scratch/s34f/tools/hips_track.py`) **and loop
  quality** (`loop_scan.py`, the same closest-pose measure the script uses):
  - chair, 114_05 (one take holds all three): `StandUp` 1573–1813 (last still seated frame to first still standing
    frame); `SitDown` 1849–2209 (last still standing to first still seated); `SitIdle` in 241–541, looped
    356–506. 841–1201 was tried first: its best loop closes at 92.0° summed over the joints against 31.7°.
  - high stool, 13_01: `SitDown` 349–601, `SitIdle` in 601–865 (looped 705–837, closing 64.1°; 14_27's quiet
    stretch was scanned and closes at 111°+), `StandUp` 865–1033.
- **Bounded deviation: two GLBs, not one `sit_lib.glb`.** Subjects 114 and 13 have different skeletons, so a single
  GLB would need two armatures. Each set is one take of one performer, in its own file: `sit_chair_lib.glb` and
  `sit_stool_lib.glb`. Each has a sidecar JSON with the hips path and the take's seated hips height (SD-34f-1's
  "root path kept as data").
- **Conversion.** `clip_from_bvh.py` (replaces `stand_from_bvh.py`) with specs in `tools/blender/clips/`.
  `clips/stand_lib.json` rebuilds `stand_lib.glb` **byte-equal** (`cmp`; Blender 5.2.2 LTS; the old script had
  also been re-run and was byte-equal) → AC-34f-8 PASS for `stand_lib`.
  - The CMU rig's extra joints are folded in world space: both hip joints, `Neck1`, the fingers and the thumbs.
  - The take is turned about +z so the seated performer faces the rest's facing: chair −1.2°, stool +26.0°.
  - Godot imports both through `vitruvian_bonemap.tres`: `ci_gdparse clients/3d-spike` PASS, import 69 s.

**2026-11-29, implementation (C2, playing and fitting; C3 probe started).** Owner: Claude (Opus 5.5), replacing the
session that died with uncommitted C2/C4 work (preserved: backup at `_backup-20261129/s34f.diff`, reviewed and
finished here, not discarded). S34-e has merged (#544), so §13's wait on it is lifted for C5 and C8.

- **C2 as found and finished.** The previous session's `human.gd`: an `AnimationNodeStateMachine` (`move`,
  `<set>_down/_idle/_up` per set, at-end advance, `SEAT_XFADE_S` 0.2 s), `sit_on(surface_y, animate, depth_m)`,
  `stand(animate, depth_m)`, `is_settling()`, the `seat_settled` signal, per-set hips-over-seat measured once in
  the seated loop, the set chosen from each take's own seated hips height (sidecar) scaled to the body, `_sit_clip`
  deleted. Corrected here: `_set_for_surface` scaled an already world-metre hips-over-seat by the body scale.
- **Bounded deviation: the feet fit needed one flag outside C2's file list.** As found, sitting switched
  `GroundContact` and `FootGrounding` off, so fit (3) (I-34f-7 (c), `DEP-144` keeps planted feet on the floor) was
  missing. `FootGrounding` is driven by `GroundContact`'s `settled` callback and stands down with it, so the only
  way to keep the IK while the seat (not the floor) carries the body is a `GroundContact.lift_hips` flag: off
  while seated, the hips are not lifted but support points are still measured and the IK still aims. `human.gd`
  `_ground_feet` sets it; the IK is held off while a set's seated pose is measured (the take's own pose). No
  rotation is authored; the IK is the adopted `DEP-144` tool. Without foot grounding the old behaviour stands.
- **Bounded deviation: C3's probe runs in the client project, as `cast.py feet` does, not in the pose sheet.**
  `clients/3d-spike/tools/sit_gates.gd` + `mwcast/sit_gates.py` + `cast.py sit-gates`; check_cast's new rule is
  **CC-13** (CC-12 is the S33-g `casts` rule; **renumbered CC-14 / PIPELINE §15.4** at the merge with main, whose
  neck gate took CC-13 / §15.3, §15 session 14; later mentions of CC-13 for the sitting gate are historical). The pose sheet's staged project does not carry the sitting clips,
  `seat_contact.gd` or the foot grounding; the feet probe already runs in the client. Consequence: the arm rows of
  `stand_gates.gd` are not re-measured on the sitting clips (recorded in PIPELINE.md §15.3).
- **ROM bounds fixed before any measurement** (`mwcast/sit_gates.py` `ROM_DEG`): hip −17.4…120, abduction −20…40,
  rotation ±45, knee 0…135, ankle −50…12.7, trunk −25…80. AAOS values read from Hendriks et al. 2020 SDC1 (AAOS
  table: hip ext 20, flex 120, abd 40, add 20; knee 0–135; ankle PF 50, DF 20); CDC from the CDC Joint ROM Study
  page (Soucie et al. 2011; 20–44 means: hip ext men 17.4, ankle DF men 12.7). Hip rotation and trunk flexion: no
  primary source read (AAOS 1965 values second-hand) — **inconclusive** sources, flagged.
- **First probe run (2 bodies, protagonist and bob-achterberg; chair 0.45/0.45, stool 0.6893/0.477), working tree
  on `1fc7bf15` + this diff: FAIL, and INCONCLUSIVE as a gate.** 61 misses. Readings that are plausible: knee
  0.2…86.6 (chair) / 0.2…72.2 (stool); ankle dorsiflexion up to 17.7 (chair) and 23.4 (stool) — over CDC's 12.7 and,
  for the stool, AAOS's 20; feet 7–24 mm under the floor in SitDown/StandUp with the IK on (`floor.sink.foot` 5 mm);
  seated contact −26.1…+5.2 mm (protagonist, chair: G-13 FAIL), −10.4…+6.0 (bob, chair), −14.3…−8.8 (stool).
  Readings that are measurement defects, not motion: trunk flexion jumping −175…+163 between neighbouring frames
  and hip flexion 158 while seated, and hip adduction −24…−27 on standing frames, identical across bodies — the
  pelvis-frame reading looked wrong. **Traced (2026-11-29): the reading is right; the clip is wrong.** A per-frame
  trace of the protagonist (chair `SitDown`) shows the `Hips` bone turning forward to 84° (euler x) while the
  upper chest turns only 27–29°, i.e. 55° of lumbar extension and a thigh at 121–132° to the pelvis. The review
  stills (`tools/sit_frames.gd`, 0.45/0.45, windowed) confirm it by eye: the seated body leans far back with the
  knees drawn up and the arms held out, and the first `SitDown` frame kicks a leg up. So the retargeted pelvis
  channel of the converted takes is anatomically impossible — a **C1 conversion defect** (`clip_from_bvh.py`: the
  CMU root's rotation as mapped onto `Hips`, after the world-space fold of the hip joints), not a property of the
  takes, and the same in both sets. The gate does its job (FAIL). No bound is widened and no take is edited; the
  fix is to repair the conversion and rebuild the GLBs (C1 re-opened), then re-run this gate. Not attempted in
  this session (budget).
  The check_cast CC-13 rule and its self-test cases exist (`--self-test`: 44 cases, all as expected) but are not
  wired to the manifests until a passing run is recorded.

**2026-11-29 (late), C1 repair (conversion), C3 re-run.** Owner: Claude (Opus 5.5), continuing on `8bbcb8cd`.

- **The earlier diagnosis was checked and corrected.** (1) The Blender conversion is faithful: the converted
  `SitDown` re-imported into Blender against the BVH (`_scratch/s34f/tools/cmp_bvh_glb.py`) has the same trunk,
  thigh and shank tilts at frames +0/+120/+240/+360 within 0.1–1.2°. (2) The BVH itself turns its root 27° forward
  while the performer stands upright (frame 1849: `Hips` 27.3° from rest, chest 16° the other way;
  `_scratch/s34f/tools/root_track.py`), rising to 84° mid-descent: the "84°" of the earlier trace is the raw root
  channel. The cause: in this conversion's rest the hip joints sit 0.83 forward / 1.64 down of the root
  (atan = 26.8°) and both legs are splayed 20°, so the rest is not a standing pose. (3) Godot's rest fixer keeps
  each frame as a rotation **from the rest** (the rest's rotations are replaced by the profile's axes, the pose
  converted so the shape is kept), and every body's rest is a neutral standing pose; so a body played the CMU
  root's offset from that non-standing rest as a pelvis pitch, and the legs' splay as adduction. Defect class:
  the conversion's choice of rest (C1), as suspected, but not the rotation mapping.
- **Attempt 1, rejected:** turning on the body's own `fix_silhouette` in the two `.import` files (every body
  imports with it; the clip libraries did not). Two-body run: 54 misses (abduction fixed, pelvis not: the root's
  27° is not a silhouette fault). Kept, because with the repaired rest (arms down) it brings the libraries' arm
  rests to the profile's T-pose, as the bodies'.
- **Repair:** `clip_from_bvh.py` gains a spec field `rest_frame`: the target skeleton's rest becomes the
  performer's own standing pose at that frame, turned rigidly about the vertical to the rest's facing and set
  back over the rest hips (no joint rotation written; the motion is baked in world space as before, so it is
  unchanged). Chair `rest_frame` 1849, stool 349: each set's `SitDown` first frame, the last still standing frame
  chosen in C1. Rest hips heights 0.912 → 0.961 m (chair), 0.986 → 1.012 m (stool); rest turned +3.0° / +36.8°.
  `stand_lib.json` has no `rest_frame`: **`stand_lib.glb` rebuilt byte-equal (`cmp`, PASS)**. Before the repair
  the two sit GLBs and sidecars were also rebuilt byte-equal from `1fc7bf15`'s script (PASS). Notice updated
  (`LICENSE.cmu-mocap.txt`: the rest change).
- **Two-body gate run after the repair (vera-lindgren, bob-achterberg; chair 0.45/0.45, stool 0.6893/0.477):
  FAIL, 20 misses** (from 61). Now plausible: hip flexion −16…114°, abduction −20…18°, knee 0…93°, trunk −18…+47°.
  Left:
  - chair `SitIdle` G-13: +25.5…+64.7 mm (vera), +39.1…+65.8 mm (bob) — the body sits above the seat, rising
    within the loop (a fit question: the offset is measured on the loop's first frame with the IK off and held);
  - feet under the floor in `SitDown`/`StandUp`: chair −13…−37 mm, stool −9.5…−10.7 mm (`floor.sink.foot` 5 mm);
  - chair left hip rotation −59.0° / −58.8° (`SitIdle`, `StandUp`) against ±45 (a second-hand bound, flagged);
  - ankle dorsiflexion 13.1–13.6° against CDC's 12.7.
  INCONCLUSIVE as to the take: G-13 and the feet are the fit's (C2) until shown otherwise; hip rotation and
  ankle may be the take's. No bound widened, no take edited.
- **All 22 bodies after the repair (`dd18654b` content; `cast.py sit-gates`, default seats, 63 s): FAIL, 188
  misses.** By class: chair `SitIdle` G-13 32; chair left hip rotation 38 (`SitIdle`, `StandUp`); chair feet
  under the floor 57 (`SitDown` both feet, `StandUp` left); stool `StandUp` left ankle dorsiflexion 18 and right
  foot 15; knee −1.5…(slight hyperextension) 17 over both sets; 6 others. Not recorded (`--write` withheld: a
  failing run is not recorded; CC-13 stays unwired).
- **Finding: the chair take's seated stretch has a crossed leg.** In `SitIdle` (114_05 356–506) and at `StandUp`'s
  first frame the left foot is 395 mm above the floor and the left hip turned −57…−59°: the performer sits with
  the left leg crossed. That is the take, not the conversion, and it explains the hip-rotation misses and plausibly
  the G-13 rise (+25…+66 mm). Under §5.1 the chair `SitIdle`/`StandUp` must be picked again.
- **X-34f-5** (`--plant-knee 20`, bob-achterberg): red, 9 misses against 8 unplanted, but the added miss is the
  left foot −50.0 mm at `SitDown` frame 47, not the knee naming the AAOS range: the plant is applied before the
  foot IK, which absorbs it. **INCONCLUSIVE** as the design's mutation (it must name the joint and range); the
  plant has to act after the IK. X-34f-6/-7: NOT RUN.
- **Next step (exact):** (1) re-pick the chair `SitIdle` and `StandUp` from a stretch with both feet on the floor
  (check the BVH foot heights first: 114_05 841–1201, or 114_04 / 114_06), record why, rebuild, re-run two bodies;
  (2) if the stool `StandUp` ankle (13.4–13.7° vs 12.7) persists, try 13_02/13_03, then 14_27/14_28; (3) the
  transitions' feet −10…−37 mm and the knee −1.5° are then the fit's (C2: foot IK during `SitDown`/`StandUp`) —
  diagnose with `--no-ik` against IK on; (4) then 22 bodies, `--sweep`, `--write`, CC-13 wiring; X-34f-5 plant
  after the IK. Run logs: `_scratch/s34f/gates3`, `gates22`, `x5`.
- C6 scope finding (not resolved here): S34-e (#544) already ships `sit_points/social-cafe.yaml` and
  `market-town.yaml` on main, format 2 (`seat_displacement_m`, "drawing anchors, not body-fit/contact
  acceptance (S34-f)"). C6's "write them with a committed tool" overlaps; the coordinator decides C6's scope.

**2026-11-30, re-picks (C1), fit repairs (C2), gates re-run (C3): 188 → 19 misses; two classes left, escalated.**
Owner: Claude (Opus 5.5), continuing on `28a42b87`. Commits `144372a3`, `1ebede9d`, `aaaddf17`. Run logs:
`mineworld-worktrees/_scratch/s34f/` (`g4`, `g4noik`, `g5`, `g22b`, `g22c`, `g6noik`, `x5b`, `x6`, `x7`, `sweep1`;
diagnostics `diag_sit.log`, `diag_dario.log`, `diag_finn.log`; BVH tools `tools/feet_track.py`, `tools/ankle_track.py`).

- **Re-pick, chair `SitIdle` (§5.1).** Forward kinematics over 114_05 (`feet_track.py`): 241–541 has the left leg
  crossed (left ankle 0.42–0.46 m up), 841–1201 the right. Uncrossed quiet seated stretches: 1–160, 1460–1575,
  2205–2265. Chosen **1460–1575** (both ankles 0.056–0.062 m, the stretch StandUp 1573 starts from; loop 1501..1558,
  closing 46.1° summed; 2205–2265's loop is 0.27 s). `face_frame` 400 → 1520 (it must lie in the seated stretch: it
  also sets the take's seated hips height). Result: chair hip rotation −35.2…+30.7° (was −59°), PASS on 22 bodies.
- **Re-pick, stool set (§5.1).** 13_01's StandUp dorsiflexes the left ankle 13.4° **in the BVH itself**
  (`ankle_track.py`, rest = the rest frame; the gate read 13.4–13.7), so no fit can pass it. 13_02's cycles read
  12.8–18.3°; 13_03's second seated stretch has the feet on a rung (0.4 m up). Chosen **13_03's first cycle**:
  `rest_frame` 320 (the last frame standing with both feet flat before the descent), `SitDown` 320–580 (580: both
  feet settled; ending at 560 left a +20…+32 mm seat-contact transient at SitIdle's start), `SitIdle` 580–895
  (loop 657..814, 64.6°), `StandUp` 895–1065 (last still seated frame to full height before a foot lifts). Recorded
  ankle ≤ 7.1°. Notice, `DEP-166` (with the reason) and `ASSETS.md` name 13_03 and its SHA-256 `90a36a4e…c276`.
  14_27/14_28 not needed.
- **Transition feet diagnosed (`--no-ik` vs IK, 2 bodies) — the fit's, fixed in C2.** (1) With the IK, feet
  −13…−25 mm at `SitDown` frames 3–6: the set's hidden measurement leaked its seated pose into the first frames and
  `FootGrounding`'s carried residual (`bias`, meant for a still standing body) drove the planted feet under the
  floor. Fix: the measurement returns to standing hidden with the IK off for two frames; `FootGrounding.pose_still`
  (false while a seat clip plays) stops the carry and `set_enabled(false)` clears it. (2) **G-13 investigated as
  instructed (hips-over-seat in SitIdle's first frame):** without the IK the chair seat contact was −1.8…+1.9 mm but
  the feet 37–87 mm under the floor; with the IK the feet are on the floor and the seat vertex +22…+33 mm up — the
  IK lifts the feet and the thighs with them, while hips-over-seat had been measured with the IK off. Fix (bounded,
  fit (a) measured with fit (c) applied): `_measure_seat_grounded` draws the seated loop hidden on the surface with
  the IK on and lowers the pelvis until the drawn seat vertex is on it (≤ 4 rounds, < 2 mm; read inside
  `skeleton_updated`, since outside it the poses are pre-modifier — the first attempt measured nothing for that
  reason), cached per set and surface height. Cost: the first sit on a new height hides the body up to about a
  second (finding for C4/C5). (3) The grounded measurement left the first `SitDown` frame on the seated offset (a
  147 mm pop); it now returns to the standing offset. No rotation keyed, searched or solved (I-34f-7).
- **22 bodies, both sets, default seats (`g22c`, head `aaaddf17` content): FAIL, 19 misses** (188 → 46 → 19). PASS
  on every body and seat: G-13 (chair −4.5…+12.7 mm, stool −4.8…+19.2), ground (≥ −0.6 mm), hip flexion ≤ 117.1,
  abduction, rotation, spine. Left:
  - **(A) chair ankle dorsiflexion 13.2–15.6°** (CDC 12.7) in `SitDown` ~frame 37 and `StandUp` ~frame 33, on vera,
    felix, nils (8 misses). The take reads ≤ 2.7° (BVH); `--no-ik` on felix and nils: ankles ≤ 4.3° but feet
    60–96 mm under the floor. So for long-legged bodies on a 0.45 m seat, keeping the recorded feet flat on the
    floor (`DEP-144`, foot orientation kept) bends the knee forward over the fixed foot: the dorsiflexion is the
    leg-length-to-seat geometry, not the take or a fit defect. Any chair take would need the same raise
    (114_04/114_06 have no sit-down; mixing takes per set is not in the converter). Sweep (seed 1: 0.427/0.614,
    0.458/0.464, 0.445/0.513): up to **16.9°**, more bodies at lower seats (bruno, dario, erin, ivan, wes too).
  - **(B) knee −0.2…−1.5°** (AAOS 0) on elin, finn, hugo, ines, wes, both sets, only at `SitDown` frames 0–4: the
    knee is held straight while the engine's 0.2 s cross-fade starts from the standing loop (constant −1.2° on finn
    over frames 0–4, `diag_finn.log`); the sitting take's own knee starts at 0. A straight knee reads negative
    against these bodies' rest; whether that is the standing loop (`DEP-146`, out of scope) or the gate's zero is
    not settled here.
  - Finding: elin, greta and hana (short bodies) take the stool set at a 0.45 m seat (`_set_for_hips`: hips heights
    scaled by the body; after the re-pick the chair take's seated ratio is 0.645 against 0.662). Their gates pass
    except (B). §5.2 words the choice by seat heights; recorded, not changed.
- **Mutations (bob-achterberg, clean baseline in `g22c`).** **X-34f-5 PASS (red as designed)**: the plant now acts
  as the skeleton's last modifier, after the IK; 1 miss, "bob-achterberg seat 0.450m/0.450m/chair SitDown frame 45:
  left_knee_flexion −18.4 outside 0.0..135.0 deg (ROM_DEG)". **X-34f-6 PASS (red)**: `--plant-lift 2`, G-13 +152…+155
  (chair) and +363…+367 mm (stool). **X-34f-7 PASS (red)**: `--no-ik`, feet −58…−87 mm in all three clips. The plants
  are flags; nothing to revert in source.
- **Not done, blocked on (A)/(B):** `--write` and CC-13's wiring (a failing run is never recorded); AC-34f-6 FAIL.
  `stand_lib.glb` byte-equal and the sit GLBs' own byte-equal rebuild: NOT RUN this session (the converter did not
  change). No bound widened; no take edited.
- **Escalation (operator decision needed; the smallest reviewable options).** (A) cannot pass under I-34f-7 with the
  12.7° bound: (a1) keep CDC 12.7 and let the fit also move the planted feet forward along the take's own foot path
  (an I-34f-7 change), (a2) take AAOS's 20° for dorsiflexion during transitions (a bound change after measuring —
  only by ruling), or (a3) accept that tall bodies at chairs below their knee height are `cut` (drawn seated without
  the transition). (B): rule whether the cross-fade frames are judged against the standing loop's own gate (S26/
  DEP-146) or whether the knee zero should be the profile's straight leg rather than each body's rest.
- **Exact next step after the ruling:** apply it, re-run `cast.py sit-gates` (22 bodies) and `--sweep 1`; on PASS run
  `--write`, wire CC-13 to the manifests, `check_cast.py` and `--self-test`; then C4's scripted run.

**2026-11-29, OPERATOR RULING on the escalation above.** The operator, relayed by the coordinator: **"都按你的推荐"**
("all as you recommend"), 2026-11-29. Recorded as:

- **(A) option (a):** the fit may move the planted feet forward along the floor to meet the seat. **I-34f-7 is amended**
  (§6, marked amended 2026-11-29) to read: "fitting may adjust pelvis height, foot placement along the floor, and foot
  IK; it never authors motion". §5.2 gains fit item 4 (the forward distance computed from the seat fit and the body's
  posed leg; no typed number). The 12.7° CDC bound is unchanged.
- **(B):** the cross-fade frames out of the standing loop (`SitDown`'s first frames, while the engine's cross-fade from
  `move` runs) are judged by the standing loop's gate (§5.3, last item; PIPELINE.md §15.3). No bound is changed.

**2026-11-29 (after the ruling), (A) and (B) implemented; gates re-run: default seats PASS, sweep FAIL (3 misses,
a new class); stopped as instructed.** Owner: Claude (Opus 5.5), on `e0331e31`. Run logs:
`mineworld-worktrees/_scratch/s34f/` (`r1`, `r2`, `r22`, `rsweep1`, `rx5`, `rx6`, `rx7`, `rebuild2`, `gdparse2.log`).

- **(A) implemented** (I-34f-7 (d), §5.2 item 4): `FootGrounding.seat_advance(t, r)` moves a planted foot's IK target
  forward along the floor by `a = −t.z + √(t.z² − r(2t.y + r))` (thigh `t` hip→knee as posed, the IK's raise `r`,
  floor-node frame), while `Human._fit_seat`'s blend (`seat_share`) is above 0. First attempt capped `r` at the fit's
  own pelvis lowering: 4 bodies (`r1`) chair ankle only 15.6→15.3 (vera), 14.8→13.2 (felix) — the raise is mostly the
  take's seated feet on these bodies' leg proportions, not the fit's lowering; so the cap was dropped (`r2`: 4 bodies
  PASS, ankle ≤ 7.8°). No rotation keyed, searched or solved; the IK still poses the leg.
- **(B) implemented**: `sit_gates.gd` records `SitDown` frames whose clip position is below `Human.SEAT_XFADE_S`
  (or the machine not yet in the clip) as `SitDown.xfade`; `mwcast/sit_gates.py` `XFADE` and `check_cast.py`
  `SIT_XFADE` judge that record by the ground row only. `check_cast.py --self-test` **PASS (46 cases**, +2: a straight
  knee passes in the cross-fade record, a sunk foot there fails).
- **22 bodies, both sets, default seats (`r22`): PASS, 0 misses** (from 19). Chair ankle dorsiflexion now
  −13.5…+7.8° (was up to 15.6), knee ≥ 11.9° outside the cross-fade, hip flexion ≤ 118.3°, G-13 chair −2.1…+12.7 mm,
  stool −4.8…−0.5 mm, feet ≥ −0.6 mm.
- **Sweep, seed 1 (`rsweep1`, seats 0.427/0.614, 0.458/0.464, 0.445/0.513): FAIL, 3 misses** (from 49), one class:
  **hip flexion 120.2–121.2° against AAOS 120** at the 0.427 m seat, `SitDown` frames 64–68, on vera-lindgren (120.8),
  felix-okafor (121.2), nils-aaltonen (120.2). Before (A) the same seat read 119.0 / 120.0 / 119.2 (felix exactly on
  the bound). Cause: keeping the shin's tilt while the foot rises lifts the knee by the same raise, so the thigh
  flexes further; at a low seat for long legs some joint must take the raise (ankle before, hip now). Ankle and knee
  classes are gone at every sweep seat. **AC-34f-6: FAIL. No bound widened; stopped here as instructed.**
  Options for the operator (smallest first): (h1) a lower foot advance that splits the raise between shin tilt and
  thigh lift by the body's segment lengths (still geometry, but a choice between two joints — needs a ruling, as it
  trades one gate against another); (h2) CDC's hip flexion 130.4 (not stricter than AAOS, so not the rule today:
  a bound change, ruling only); (h3) seats below a body's measured knee height are `cut` for that body (drawn seated
  without the transition). Recommendation: (h3) is the honest one if the hip bound is to stay; (h1) is the one that
  keeps every transition, if the operator accepts that the fit chooses where the raise goes.
- **Mutations after the change (bob-achterberg): all red as designed.** X-34f-5 (`--plant-knee 20`): 1 miss, "SitDown
  frame 45: left_knee_flexion −18.4 outside 0.0..135.0 deg (ROM_DEG)". X-34f-6 (`--plant-lift 2`): G-13 +151.4…+154.4
  (chair), +363.0…+366.7 mm (stool). X-34f-7 (`--no-ik`): feet −58.3…−87.0 mm in all three clips.
- **AC-34f-8 PASS**: `clip_from_bvh.py` rebuilt `sit_chair_lib.glb`, `sit_stool_lib.glb`, both sidecars and
  `stand_lib.glb` byte-equal (`cmp`, Blender 5.2.2, `rebuild2`). `ci_gdparse clients/3d-spike`: **PASS** (153 scripts).
- **Withheld (a failing AC-34f-6 is never recorded):** `--write`; CC-13 wiring into `character_failures` /
  `reference_failures` (tried, removed: unwired until a recorded block exists); P-4 re-render from `SitIdle`
  (needs the sit GLBs staged in the pose sheet's project, `mwcast/pose_sheet.py` `COPIED`; the sheet's `_table_pose`
  layers a code-solved table pose over the clip, which a re-render under I-34f-5 must address — scope to settle with
  the re-render).
- **C6 overlap (bounded deviation, recorded):** S34-e (#544) already ships format-2 `sit_points/social-cafe.yaml` and
  `market-town.yaml` on main (and in this branch's base). C6 does not duplicate them: it reuses them as the depiction
  files and does not add `tools/presentation/sit_point_depictions.py`; C7's gate checks them against what is drawn.
- **Hidden body on the first sit at a new seat height (proposal).** `_measure_seat_grounded` hides the body for up
  to ~1 s (≤ 4 rounds × ≤ 40 frames) the first time a body sits on a new height, and players see it vanish.
  Options: (p1) **pre-measure at load**: for each body, for each distinct seat height in the world's depiction files,
  run the grounded measurement on a hidden measuring double (a second instance of the body built by the same
  `Human.build_character`, never shown) when the world loads, and cache it on the body's look; (p2) keep the visible
  body standing until the measurement is ready — not possible on the same skeleton, which must draw the seated pose
  to be measured, so it also needs a double. **Recommendation: (p1)**, done once per look and height (cheap: the
  depiction files hold 2–3 distinct heights). Not small and not inside C2's file list (it needs the slice's loader
  and the depiction heights), so left proposed for C4/C5.
- **Exact next step:** the operator rules on the hip-flexion class (h1/h2/h3); apply, re-run `cast.py sit-gates`
  (22 bodies) and `--sweep 1`; on PASS `--write`, wire CC-13 (the two calls above), `check_cast.py` + `--self-test`,
  stage the sit GLBs in the pose sheet and re-render P-4; then C4's scripted run.

**2026-11-30, COORDINATOR DECISION h1 (dated 2026-11-29), applied; a miss survives; stopped as instructed.** Owner:
Claude (Opus 5.5), on `10e298ea`. Run logs: `mineworld-worktrees/_scratch/s34f/` (`h22`, `hsweep1`…`hsweep5`, `hx5`,
`hx6`, `hx7`, `gdparse_h1.log`; summary tool `tools/summ.py`).

- **Decision, as recorded.** The coordinator approved option (h1) on 2026-11-29 as a **bounded application of the
  operator's 2026-11-29 ruling** (amended I-34f-7: fitting may adjust pelvis height, foot placement along the floor and
  foot IK, and never authors motion): the raise is split between ankle and hip in proportion to segment lengths,
  computed from body geometry. Exactly that; no other change of scope, invariant or bound. (h2) bound change and (h3)
  cut seats were not chosen here; the instruction was to stop and report if any miss survived.
- **Implemented** (`foot_grounding.gd`): `FootGrounding.thigh_share(thigh, shin) = thigh / (thigh + shin)`, the posed
  bones' lengths each frame; the knee's share `r · thigh_share` goes into `seat_advance`, the rest of the raise is taken
  by the IK tipping the shin over the flat foot. A small turn of either joint moves the knee by the turn times its
  own segment's length, so this split turns hip and ankle by about equal angles. No typed number; no rotation keyed,
  searched or solved. §5.2 item 4 carries a dated note. `ci_gdparse clients/3d-spike` **PASS** (153 scripts).
- **22 bodies, both sets, default seats (`h22`): PASS, 0 misses.** Hip flexion ≤ 117.9° (was 118.3), ankle
  dorsiflexion ≤ 10.5°, knee ≥ 4.1° outside the cross-fade, feet ≥ −0.5 mm, G-13 −4.8…+12.7 mm.
- **Seeded sweep, 22 bodies, 3 chair seats each (0.42–0.47 m, depths over the depiction files' range):**

  | Seed | Seats (height/depth m) | Verdict | Misses (all hip flexion, `SitDown` frames 64–68, AAOS 120°) |
  | --- | --- | --- | --- |
  | 1 | 0.427/0.614, 0.458/0.464, 0.445/0.513 | **FAIL, 2** | 0.427: vera 120.3, felix 120.8 (nils 119.9, passes) |
  | 2 | 0.468/0.639, 0.423/0.421, 0.462/0.586 | **FAIL, 4** | 0.423: vera 120.8, felix 120.2 (L) and 121.3 (R), nils 120.4 |
  | 3 | 0.432/0.537, 0.438/0.552, 0.451/0.417 | **FAIL, 1** | 0.432: felix 120.2 |
  | 4 | 0.432/0.426, 0.440/0.439, 0.423/0.501 | **FAIL, 5** | 0.432: felix 120.2; 0.423: vera 120.8, felix 120.2/121.3, nils 120.4 |
  | 5 | 0.451/0.587, 0.460/0.638, 0.457/0.633 | **PASS, 0** | — (hip ≤ 117.8) |

  Every other row (ankle ≤ 10.5°, knee, feet ≥ −4.6 mm, G-13 −5.2…+12.8 mm, abduction, rotation, spine) passes at
  every sweep seat. **AC-34f-6: FAIL.**
- **Why h1 cannot close it (evidence, seed 1, 0.427 m):** felix's hip flexion is 120.0° with **no** advance (before
  (A), `sweep1`, with ankle 15.9° failing), 121.2° with the full advance ((A), `rsweep1`, ankle ≤ 7.8°) and 120.8° with
  h1. So for felix at seats ≤ 0.432 m no split of the raise keeps the hip ≤ 120° while the ankle is ≤ 12.7°: the hip
  is already at the bound before any advance. The hip class is the take's own seated thigh on these three long-legged
  bodies, lowered with the pelvis to a seat below their knee height — not the share. The remaining levers are outside
  this agent's authority: (h2) the hip-flexion bound (CDC 130.4) or (h3) `cut` for seats below a body's measured knee
  height (or limiting the sweep range to seats every body can reach). Both go to the operator.
- **Mutations under h1 (bob-achterberg): all red as designed.** X-34f-5: 1 miss, "SitDown frame 45: left_knee_flexion
  −18.4 outside 0.0..135.0 deg (ROM_DEG)". X-34f-6: G-13 +151.6…+154.6 mm (chair), +363.0…+366.7 mm (stool). X-34f-7:
  8 misses, feet −58.3…−87.0 mm in all three clips.
- **Withheld (a failing AC-34f-6 is never recorded):** `--write`, CC-13's wiring (prepared and reverted, unwired),
  the P-4 re-render, C4–C9.
- **Exact next step:** the operator/coordinator rules between (h2) and (h3); apply it; re-run `cast.py sit-gates`
  (22 bodies) and `--sweep 1..5`; on PASS `--write`, add the two `sit_failures(...)` calls (`character_failures` and
  `reference_failures`, rule CC-13), `check_cast.py` + `--self-test`; stage `sit_chair_lib.glb`, `sit_stool_lib.glb`
  and their sidecars in `mwcast/pose_sheet.py` `COPIED` and re-render P-4 from `SitIdle` via `sit_on(seat, false)`
  without the code-solved `_table_pose` layer (I-34f-5/-7); byte-equal GLB rebuilds; then C4 (pre-measure seat heights
  at load on a hidden copy of each body, then the scripted `--sit` run).
- Pushed head with h1 and this entry: `bf696ae6`. PR #608 body updated.

**2026-11-30, OPERATOR RULING on the hip-flexion class: h3, narrow form.** The operator, relayed by the coordinator:
**"都按推荐"** ("all as recommended"), 2026-11-30. Recorded as: a seat is `cut` for a body whose knee height, derived from
that body's own geometry, exceeds the seat height. **No bound changes** (AAOS hip flexion 120° stays). A cut pair
follows §5.4's existing meaning of `cut` (placed seated in one frame, no transition clip played through it, reported by
the probe), now per body. In the sweep a cut pair is reported `CUT` (body, seat height, knee height) and counts neither
as a pass nor as a miss; every non-cut pair must pass on seeds 1–5; the 22 bodies on the depicted seats must still pass.
§5.4 carries the dated rule.

**2026-11-30, h3 implemented; offer-path audit; C3 recorded; C4 pre-measure.** Owner: Claude (Opus 5.5), on `970f6362`.
Run logs: `mineworld-worktrees/_scratch/s34f/` (`k22`, `ksweep1`…`ksweep5`, `kx5`, `kx6`, `kx7`).

- **Knee height, which and why.** First attempt, rejected by measurement: the bare knee joint's rest height
  (`Human.knee_joint_height()`: the `LeftLowerLeg` / `RightLowerLeg` origins in the rest pose, the instance on its
  standing offset, the body's scale). Run `k22` (default seats): joint heights 0.452–0.555 m, so every body was `cut` at
  the 0.45 m chair (21 cut, 23 pass, 0 miss) — requirement 1 (the 22 bodies pass on the depicted seats) fails, and
  the joint alone does not order the misses (wes 0.555 m passes at every sweep seat, vera 0.503 m misses at 0.427 m).
  The joint is the wrong datum: a seat meets the thigh's underside, not the joint. **Adopted: the popliteal height**,
  the anthropometric knee height that seat design uses (the seat height that just meets the underside of the thigh
  behind the knee): `Human.knee_height()` = the knee joint's rest height less `SeatContact.under_knee` — how far the
  thigh's skin reaches below the knee joint on the knee half of the thigh (lowest vertex whose strongest bone is that
  upper leg, projection on hip→knee past the middle) in the chair take's own seated pose on this body (measured with
  the set, IK off, cached per look) — the higher of the two legs. Seated with the shin upright and the foot flat, as
  the takes sit, the knee joint stands at its standing height, so a seat below the popliteal height leaves the thigh
  on the knee's side unsupported or, with the pelvis lowered onto the seat, the hip below the knee — what drove the
  hip past 120°. `Human.seat_cut(surface_y) = knee_height() > surface_y` (−1, unmeasured, never cuts). No body,
  world or seat name; the one partition (the thigh's middle) is geometry, not a tuned number.
- **Where it acts.** `Human.sit_on` takes a cut seat with `animate` off (the seated loop at once, fitted) and
  `Human.stand` leaves it at once; `SliceFigures.seat` logs `CUT <id>: seated at once (seat … below the body's knee …)`
  and never starts the approach-and-sit for it, and `unseat` stands it at once. `sit_gates.gd` records the pair as
  `{cut: true, knee_height_m}` and plays no clip; `mwcast/sit_gates.py` (`is_cut`, `cuts`, `tally`) prints `CUT` lines and
  `pairs: N pass, N cut, N miss`; `check_cast.py` CC-13 accepts a recorded cut only when its knee is above its seat
  (self-test +2 cases: 48, PASS). Each body's knee height is recorded in the run (`knee_height_m`).
- **Offer-path audit (the coordinator's "never offer a cut seat to that body, or make it walk to another seat").**
  Audited on `origin/main @ 6680dee5`. **What happens today:**
  1. *Server, `systems/posture`.* `perception.rs` `offers` gives every standing observer one complete `sit {point}` per
     sit point of their place, refused only by `system.rs` `sit_verdict` (list forbids → `PermissionDenied`; unknown
     point → `NoSupportedInteraction`; seated or walking → `Busy`; beyond reach → `TooFarAway`; occupied, crowded or
     arrival refused → `TargetUnavailable`). `SitPoint` is `{key, at, facing, group}` (`point.rs`): no seat height, and
     no person carries a body dimension. By I-S34-8 ("no height in the simulation") none may. So the server offers a
     cut seat to every body, and accepts it.
  2. *NPC choice, S34-d1.* Not on main (open branch `mvp0/pr-s34d1`; design frozen, "not yet implemented"). Its rest
     band picks the first **available** `sit` offer, else walks to a seat refused only `TooFarAway`, and never picks an
     offer refused for any other reason (SD-d-3). It reads no height. S34-d2 (merged, #594): the agent view lists
     `Here.seats` without height; agents choose by the same offers.
  3. *S34-c3 station sit points.* Not implemented (frozen design); generated from world geometry, no height.
  4. *The shared chain, `clients/shared/sitting/sit_chain.gd` (S34-e).* Sends the offer for the point the player chose,
     or walks to it on `too_far_away`; it chooses no seat and reads no height. `sit_rule.gd` carries the depiction's
     `seat_height_m` (presentation data) but decides only who is drawn seated.
  **What would be missing to honour "never offer".** The decision must be the server's (I-34f-1, I-S34-4; a client that
  hid an offered seat would decide, and 2D and 3D would disagree). It would need (a) a seat height on `SitPoint` (world
  data, mm) and (b) a knee or popliteal height on each person (a body component, mm, from the look's geometry or the
  person's `height_mm` by a cited anthropometric ratio), and (c) `sit_verdict` refusing a seat lower than the actor's
  knee (`TargetUnavailable` or a new reason). Then S34-d1's rest band already skips such an offer and walks to another
  seat (SD-d-3 step 3), and the 3D/2D clients show the server's refusal. That changes a frozen step invariant
  (I-S34-8), `contracts`/`systems/posture` (`SitPoint`, the person component, the verdict), `MODULE_SPEC.md`
  `sit-points:` and `ARC-147`, and would put a body dimension into the simulation. **Escalated, not done** (I-34f-6, the
  §12 escalation rule). Smallest proposal: a separate PR "S34-g, seat fit in the simulation" with that change, after an
  operator ruling that amends I-S34-8. Until then (this PR): the server may seat any body anywhere, and the 3D client
  draws a cut seat with the one-frame placement.
- **C4 hidden-body fix (proposal p1 of the 2026-11-29 entry, implemented).** The seat measurements are cached per look
  and scale (`Human._seat_cache`, keyed by the scene for a cast body, by slot and garments for a stock one; colours do
  not change a vertex) and shared by every body of the look. `SliceFigures._premeasure`, when a figure of a look not yet
  measured is first built, builds a hidden copy with the same `NPC.make_body` arguments at the figure's position (no
  collider, never shown), runs `Human.premeasure(heights)` on it for every seat height of the world's depiction file
  (`SliceSeating.heights`, wired by one line in `slice_link.gd`, outside C4's file list: bounded) and frees it. A shown
  body that sits while its look is being measured waits for the copy (at most `PREMEASURE_WAIT_FRAMES`), standing at
  the sit point when it is about to sit down, hidden only when it is placed seated at once. Validation: `ci_gdparse`;
  the connected run that would show it is C4's scripted run, not built (below).
- **Results (popliteal rule; logs `p22`, `psweep1`…`5`, `ax5`…`ax7`, `pwrite`, `rebuild3`, `gdparse_p.log`).**
  - Default seats, 22 bodies (`p22`): **PASS, 0 misses; pairs 34 pass, 10 cut, 0 miss.** Popliteal heights 0.377–0.511 m.
    **Finding for the coordinator:** 10 bodies are `cut` at the 0.45 m chair (vera 0.464, bob 0.479, bruno 0.457,
    celia 0.459, dario 0.482, dev 0.461, felix 0.475, finn 0.453, nils 0.479, wes 0.511 m); the stool (0.6893 m) cuts
    none. Requirement 1 ("the 22 bodies on the depicted seats still all pass") holds as a verdict (no miss) but not
    as "every body animates": no geometric knee height can both cut felix at 0.432 m and leave him animated at 0.45 m
    without being fitted to that window (hand-tuning), and real tall adults' popliteal heights do exceed 0.45 m
    (ergonomics designs chairs to the 5th-percentile popliteal height). Café chairs are cut anyway (§5.4, negative
    offset); the bodies above are drawn seated in one frame on 0.45 m benches and on Lakeside's 0.40 m benches.
  - Sweep, 22 bodies × 3 seats: **seed 1 PASS (27 pass, 39 cut, 0 miss); seed 2 PASS (36/30/0); seed 3 PASS (27/39/0);
    seed 4 PASS (18/48/0); seed 5 PASS (40/26/0).** Every non-cut pair passes on every seed. **AC-34f-6: PASS** (with cut
    pairs reported, per the ruling).
  - Mutations: on bob-achterberg (now cut at the chair) X-34f-5 and X-34f-7 went **green** — the plants act on chair
    clips that a cut seat no longer plays — and X-34f-6 red (stool G-13 +363 mm). Re-run on alba-ferreira (popliteal
    0.437 m, not cut): **X-34f-5 red** ("chair SitDown frame 45: left_knee_flexion −19.0 outside 0.0..135.0 deg");
    **X-34f-6 red** (G-13 +210…+212 mm chair); **X-34f-7 red** (feet −18.9 / −21.5 mm, `floor.sink.foot`). The
    mutation body is alba-ferreira from now on.
  - `--write` (`pwrite`, PASS, same numbers as `p22`): 21 manifests and `cast/index.json` (vera, the reference body)
    carry `sit_gates`; `check_cast.py` with CC-13 wired: **PASS**; `--self-test` **PASS (48)**.
  - AC-34f-8: `sit_chair_lib.glb`, `sit_stool_lib.glb`, both sidecars and `stand_lib.glb` rebuilt **byte-equal**
    (`rebuild3`). `ci_gdparse clients/3d-spike`: **PASS** (153 scripts).
- **Commits:** `da85308e` (h3 + C4 pre-measure), `f275cdd9` (records + CC-13), `bcb0c8d5` (probe items 1, 2, 5),
  `f4660ea1` (probe reads the settled pose; probe routes for Social Café and Market Town). Pushed head `91610ce7`
  before the probe runs.
- **C7 `--seat` runs (local, `ci_godot.py slice --world=<w> --seat`, logs `seat_<world>.log`, `seat_xs6/xs7/x1.log`).**
  - First runs found two probe defects, fixed in `f4660ea1`: (1) Social Café's and Market Town's depictions had
    `probe_route: []`, so the probe reached no place (every point "in no place the route reached"); both now walk
    `street → cafe → street`. (2) The at-rest contact was read one frame after `sit_on`, outside the skeleton update,
    before the foot IK had ramped in (Lakeside: −21…−50 mm on most rows); `Human.seat_settled_pose()` now waits by the
    grounded measurement's own rule (calm 0.5 mm over two frames, 10–40 frames).
  - **Social Café: FAIL, 6.** 207 café rows (9 points × 23 bodies) all within ±20 mm, every pelvis over its seat with
    the ±100 mm margin. The 6 failures are item 1, as designed: the street's disclosed `street-bench-north.1–3` and
    `street-bench-south.1–3` have **no depiction** (S34-e's format-2 file covers the café only). **Market Town: FAIL,
    6**, the same (207 rows pass). So reusing S34-e's files (the C6 deviation) leaves the street benches undepicted:
    C6 must add them, from world data (they are drawn by the slice's code, A-17, so item 2 must also find their
    drawn surface).
  - **Lakeside: FAIL, 120 of 667 rows**, all at 8 points: `platform-bench-n.1–3`, `tree-bench-east.1–3`,
    `tree-bench-north.1–2`, contact −21…−46 mm. Every other point passes, including `platform-bench-s.*` at the same
    seat height, so this depends on the place, not the height. Likely cause (not yet proved): the grounded
    hips-over-seat (`_measure_seat_grounded`) is cached per set and **seat height**. But the IK's lift depends on the
    floor under the feet relative to the seat, which differs at these benches, so the value measured at the first
    0.45 m seat is wrong there. A C2 defect, exposed now that `--seat` runs after C2. The fix: measure or correct at
    each seat (key the cache by the seat's floor profile, or a one-shot correction from the settled contact at the
    seat).
  - **Mutations (each run on top of the baseline's own failures; the planted miss is the additional named line):**
    **X-S34-6 red**: "table-1.1: no drawn seat under the pelvis at (6.34, 0.29, −11.52) (prop table.east.chair-w)".
    **X-S34-7 red**: 23 rows, "table-1.1 with <body>: contact 0.503 m, drawn seat 0.453 m, +49.8 mm", naming point and
    body. **X-34f-1 red**: "market-town 2 table-1.1: disclosed, no depiction". Each file was restored with
    `git checkout` (tree clean afterwards). **X-34f-2: NOT RUN**: item 4 (the no-clipping gate over the played clips)
    is not built.
  - Cut bodies are reported per row ("CUT <point> with <body>: seat … below the knee …") and their contact is still
    judged.
  - Process note: a `pkill -f "ci_godot.py slice"` while stopping my stale chain matched by pattern. No other
    session's probe was running under that name at the time (`pgrep` afterwards showed only another worktree's Godot
    slice, which survived). Recorded so the coordinator can check.
- **Not done, exact next steps (in order):** (1) Lakeside's 8 points: key `_seat_grounded` by the seat's floor profile,
  or correct once from the settled contact at the seat, then re-run `--seat` on Lakeside. (2) C6: depictions for the
  street benches of Social Café and Market Town, generated from world data (no hand values), then re-run `--seat`
  on both. (3) C7 item 4, the no-clipping gate over the played clips, and X-34f-2. Then add the Social Café and
  Market Town `--seat` lines to `ci_layer.py` once they pass. Also check that the new probe routes do not change the
  `--world --geometry` CI probe. (4) P-4 re-render: `pose_sheet.gd` P-4 seats with `s.sit()` plus a code-solved
  `_table_pose` (keyed and searched rotations, against I-34f-7), and its G-13 row also judges a "protagonist rule"
  (0.250 m hips-over-seat). Re-rendering from `SitIdle` changes the pose sheet's G-13 definition for every cast body:
  scope to settle with the coordinator before editing. Stage the two sit GLBs and sidecars in `COPIED`. (5) C4's
  scripted `--sit` run (AC-34f-1) needs a person who really sits on a server. NPCs do not sit on main (S34-d1 is
  unmerged), so the script must seat a second client over HTTP, or wait for S34-d1. (6) C5, C8 (S34-e's 2D frame is
  on main via #544), C9.
- Pushed head with the C7 runs recorded: `c77b0301`. PR #608 body updated. Build cache (`target/`) removed.

**2026-11-30 (session 2), COORDINATOR DECISIONS and their application.** Owner: Claude (Opus 5.5), continuing on
`07d3c79b`. Run logs: `mineworld-worktrees/_scratch/s34f/` (`m2_*`, `m3_*`, `m4_*`; C6 evidence tools in `c6/` and
`tools/dbg_*.py`). The coordinator decided (2026-11-30):

1. **Option (iii) replaces the popliteal cut**, approved as the correct reading of the operator's narrow h3 ("都按推荐"):
   a seat/body pair is `cut` only where the played clip, measured with the fit applied, would exceed the 120°
   hip-flexion bound. Derived, not hand-tuned; no bound changes. Requirement: every one of the 22 bodies animates at
   the real 0.45 m seats, and seeds 1–5 report pass/cut/miss with 0 miss; if any body is cut at a real seat, stop.
2. **Offer path: no server change.** A cut pair falls back to the one-frame placement (§5.4's `cut`). Known limitation:
   **the server never declines a cut seat**: it offers and grants every seat to every body, and the 3D client draws a
   cut pair seated in one frame. Candidate follow-up **S34-g** ("seat fit in the simulation": a seat height on
   `SitPoint`, a knee or hip-reach dimension per person, `sit_verdict` refusing a seat the body cannot take) needs an
   I-S34-8 amendment and an operator ruling. Not started.
3. Fix the Lakeside per-height seat cache. 4. Fill the C6 street-bench gap from world data (stop if S34-e's shared
   client files would change). 5. Build C7 item 4 and the CI lines; run X-34f-2. 6. Write the P-4 scope; stop if it
   changes a frozen rule.

**Decision 1, (iii), implemented.**
- **The popliteal attempt and why it was rejected** (kept from the entry above): `Human.knee_height()` (the knee joint's
  rest height less the thigh's underside below it in the chair take's seated pose) cut 10 bodies at the real 0.45 m
  chair (popliteal 0.453–0.511 m), against the requirement that every body animates there; and no geometric knee height
  can both cut felix at 0.432 m and leave him animated at 0.45 m without being fitted to that window. Removed:
  `Human.knee_height`, `measure_knee`, `knee_joint_height`, `SeatContact.under_knee`, the gate's `knee_height_m`.
- **The rule as built.** `Human._measure_seat_flexion(surface, over)` plays the seat set's `SitDown`, the seated loop
  once and `StandUp` hidden on the body, with the fit applied exactly as `sit_on` will (pelvis height, the planted feet
  grounded and stepped forward by `FootGrounding`; depth 0, since the take's horizontal path moves the whole body and
  floor, not a joint), reads `JointAngles.hip_flexion` (both sides) after every modifier on every frame, leaving out the
  `SitDown` frames of the cross-fade out of the standing loop (§5.3, ruling 2026-11-29), and records the highest
  (`Human.seat_flexion`), cached per look and seat (`_seat_key`: set and surface mm) where the feet stood on a drawn
  floor throughout. `Human.seat_cut(surface) = seat_flexion(surface) > JointAngles.ranges()["hip_flexion"][1]`;
  unmeasured never cuts. `sit_on` measures before it decides; `premeasure` (the hidden copy of C4) measures every
  depicted height; the measurement's own clip ends are not reported (`_quiet`).
- **One measurement, shared.** The angle functions moved from `tools/sit_gates.gd` into
  `clients/3d-spike/scripts/joint_angles.gd` (`class_name JointAngles`), used by the gate and by `Human`; nothing in
  them changed. The bound is data, not code: `clients/3d-spike/assets/characters/sit_joint_ranges.json` holds the six
  rows with their sources; `check_cast.py` CC-13 (`sit_ranges_failures`) fails when it differs from `SIT_ROM_DEG`
  (self-test +1: a changed row fails; 49 cases, PASS). The pose sheet stages `joint_angles.gd` and the ranges file
  (`mwcast/pose_sheet.py` `COPIED`), since it stages `human.gd`.
- **The gate.** `tools/sit_gates.gd` first measures each seat as the client does (`Human.premeasure([height])`), records
  `seat_flexion_deg` on every row, and for a cut pair records `{cut: true, seat_flexion_deg}` and plays nothing;
  `mwcast/sit_gates.py` `is_cut` and CC-13 accept a recorded cut only when the recorded flexion passes the range's end.
- **Results (content fingerprint of `clients/3d-spike/scripts/*.gd` + `tools/sit_gates.gd`: `256d1f3c`, before the
  Lakeside change below, which acts only where the IK has no floor or is beyond its camera distance -- never in the
  gate's flat, camera-less stage).** Smoke (felix, seed 2): 0.423 m cut at 121.3°, the other seats pass.
  - **Default seats, 22 bodies (`m2_22`): PASS; pairs 44 pass, 0 cut, 0 miss.** Every body animates at the real 0.45 m
    chair and the 0.6893 m stool; chair hip flexion ≤ 117.0° (nils), seat contact −4.8…+12.7 mm.
  - **Sweep seeds 1–5 (`m2_sweep1`…`5`): all PASS, 0 misses.** Seed 1: 64 pass / 2 cut / 0 miss; seed 2: 63 / 3 / 0;
    seed 3: 65 / 1 / 0; seed 4: 62 / 4 / 0; seed 5: 66 / 0 / 0. The cut pairs are exactly the hip misses h1 left: vera
    0.423 m 120.8°, 0.427 m 120.3°; felix 0.423 m 121.3°, 0.427 m 120.8°, 0.432 m 120.2°; nils 0.423 m 120.4°.
    **AC-34f-6: PASS** (cut pairs reported, per the ruling as applied).

**Decision 3, Lakeside: the suspected cause was wrong; the real one fixed.**
- **Diagnosis.** Every `--seat` row now names the foot grounding's state (`Human.ik_state`). Run `m3` (before the fix):
  all 118 failing rows are at the 8 points, and at every one the IK did not stand the feet on a floor: 75 rows "no
  floor" under either foot (the square's tree benches: no `LAYER_WORLD` surface within the rays' ±0.30 m of the
  bench's floor), 40 rows "ik far" (`platform-bench-n.*`: beyond the IK's 20 m camera distance, `ik_distance_m`), 3
  rows with the feet's rays meeting a surface 0.35–0.40 m up (short bodies on the stool set at `tree-bench-east`).
  Every passing row: IK near, floor met. The ground was not at a different height (the coordinator's suspicion);
  the cache was right for where it was measured. The defect: the fit applied the **grounded** hips-over-seat (measured
  with the IK lifting the feet and thighs, +22…+33 mm, more on long legs) where the IK does not act, so the body sank
  by that lift (−21…−62 mm).
- **Fix (C2, `human.gd`).** `sit_on` keeps both values, the take's own hips-over-seat (IK off) and the grounded one,
  and `_fit_seat` uses the grounded one only while `Human.feet_on_floor()` (IK enabled, near, both feet's rays on a
  drawn floor), else the take's own. A grounded measurement or a seat-flexion measurement taken without the feet on a
  floor is used once and never cached for the look. Known limitation: crossing the 20 m IK distance switches the
  pelvis by that lift (≤ 62 mm, about 2 px at 20 m by `ik_distance_m`'s own reason).
- **Fix (`foot_grounding.gd`).** While the seat fit acts (`seat_share` > 0) a ray hit more than `max_step_m` (0.20 m,
  cited: IBC riser) above the body's floor is not taken as the floor: it is the seat's own frame (a rail under a
  bench, where the stool take's tucked feet reach). Without it elin-berg was lifted onto the rail (+108 mm).
- Run `m4` (the first fix only): **Lakeside 667 rows, 2 FAIL** (from 120): elin-berg at `tree-bench-east.1/.2`,
  +108/+111 mm, feet on the rail. Run `m5` (both fixes, committed content `c7519796`): **Lakeside `--seat` PASS, 667
  rows, 0 failures, 0 places skipped.**
**Decision 4, C6 street benches: STOPPED, the drawn bench cannot carry the disclosed points (escalation).**
- Tool written (not committed; `_scratch/s34f/c6/sit_point_depictions.py`): for each disclosed point the format-2 file
  lacks, it reads the world's place files, the 3D depiction's frame origin and anchored models, each place asset's GLB
  and the client-library models its `node_<hash>` recipes draw (`material_rules.yaml` `nodes`), and ray-samples the
  point's facing line behind it for the drawn seat, as the gate does. Standard library only; names no world or key.
- **Finding.** The street benches are Poly Haven's `painted_wooden_bench`, placed at each world bench box's centre
  (box (−18.45, 0.20) and (−6.45, −10.00) m = model nodes (−15.0, −5.1) and (−3.0, 5.1) less the frame origin): the
  model is **1.165 m wide and its top is 0.65 m above the pavement** (horizontal faces at 0.19–0.21 m, a shelf, and
  0.63–0.65 m; 0.89 m back), while the world discloses **three places 600 mm apart on a 1.9 m bench** (S34-c, Q-S34-8).
  The outer points `.1`/`.3` (±0.6 m) lie outside the drawn bench (edge ±0.58 m): no drawn seat under them. The middle
  point's drawn top is 0.65 m (the gate's window would take the 0.21 m shelf). So rows cannot be generated that the
  gate's items 1–2 accept for 4 of the 6 points, and the middle ones would sit people on a 0.65 m top. Per §5.6 a value
  the probe refuses is fixed in the world data or the art, never in the output; both are outside this PR (world data
  is S34-c's kind; the street art is the presentation pack's). **Decision needed:** (a) draw a 1.9 m bench at ~0.45 m in
  the street art (presentation), or (b) disclose places that fit the drawn bench (world data, S34-c), or (c) accept
  Social Café and Market Town `--seat` failing items 1–2 on the street until then. No rows written; S34-e's files
  (including `tools/cli/tests/sit_point_depictions.rs`, which asserts 9 rows) untouched.

**Decision 5, C7 item 4 and the CI lines: NOT BUILT (budget; dependency).** The Social Café and Market Town `--seat`
lines are not added to `scripts/ci_layer.py`: both worlds fail on the street points (decision 4), and a failing line
would turn the clients layer red. X-34f-2 needs item 4: NOT RUN.

**Decision 6, P-4: the minimal scope changes a frozen rule; STOPPED, not implemented.** Minimal scope: stage
`sit_chair_lib.glb`, `sit_stool_lib.glb` and their sidecars in `mwcast/pose_sheet.py` `COPIED`; seat P-4 with
`sit_on(seat_top, false)` (the recorded `SitIdle`, fitted) instead of `s.sit()` plus `_table_pose` (code-solved trunk,
leg and arm rotations, which I-34f-7 forbids for a sitting pose); judge G-13 on that pose with each body's own
hips-over-seat, dropping the sheet's shared "protagonist rule" (`HIP_OVER_SEAT_M` 0.250). This changes step-26's
frozen P-4 row ("seated on a café chair at a table (G-13), **hands on the table**": the recorded take's hands are not on
a table, and no code may pose them there) and the pose sheet's G-13 placement rule, which every cast body's recorded
G-13 verdict was decided under. Operator decision needed: amend step-26 P-4 to "seated, the recorded seated loop" (and
G-13 to each body's own hips-over-seat), or keep P-4 as is and record I-34f-5's re-render as not applicable to P-4.

**Final runs on the committed content (`c7519796` code, `a920badb` records; local, `with-slot.sh`).**
- `ci_gdparse clients/3d-spike`: **PASS** (154 scripts). `check_cast.py`: **PASS**; `--self-test`: **PASS (49)**.
- `cast.py sit-gates --write` (`m4_22`): **PASS, 44 pass / 0 cut / 0 miss**; 21 manifests and `cast/index.json` recorded.
- Mutations on alba-ferreira, all **red as designed**: X-34f-5 "chair SitDown frame 45: left_knee_flexion −19.0 outside
  0.0..135.0 deg"; X-34f-6 G-13 +210.0…+211.6 mm; X-34f-7 feet −18.9 / −21.5 mm (`floor.sink.foot`). Flags only;
  nothing to revert.
- `--seat`: **Lakeside PASS** (667 rows, `m5`); **Social Café FAIL, 6** and **Market Town FAIL, 6** (`m4`): every café
  row passes (207 each, ±20 mm, pelvis over the seat with margin, 0 cut at the café's 0.45 m chairs and 0.6893 m
  stools); the 6 are the undepicted street points (decision 4). Note: a `git stash` / `stash pop` pair (milliseconds)
  ran while the Social Café probe was running; the tree was verified restored, and its numbers equal the earlier runs.
- Sweep seeds 1–5 on the final content (`m4_sweep*`): **all PASS, 0 misses**, pass/cut 64/2, 63/3, 65/1, 62/4, 66/0,
  the same six cut pairs (vera 0.423/0.427, felix 0.423/0.427/0.432, nils 0.423 m; 120.2–121.3°). **AC-34f-6: PASS.**
- Ruff on the changed Python: no new finding against the base (the base already carries E501, ISC004, EXE001 and
  format drift in these two files; one E501 fewer now).
- Pose sheet: NOT RUN (it now stages `joint_angles.gd` and the ranges file; P-4 itself is decision 6).

- Commits: `c7519796` (code), `a920badb` (records), `1778adbf` (this ledger); pushed head `1778adbf`. PR #608 body
  updated. Remote CI: not consulted.

**Exact next steps.** (1) Operator/coordinator: decision 4 (street benches: art, world data, or accept), decision 6
(P-4 / G-13 amendment), S34-g (server seat fit). (2) C7 item 4: per non-cut point, each body plays the three clips
with the fit; at 30 samples/s skin the body's vertices (`SkinArrays`, as `SeatContact`) and test them against the drawn
furnishings' triangles near the seat (ray parity for inside, nearest-triangle distance for depth), allowing only the
seat surface under the pelvis and the floor under planted feet; bounds `item.overlap.parts` and `floor.sink.foot`
from `contact_tolerances.json`; per §13 one body per build class at the rest to bound cost. Then X-34f-2 (drop the
`depth <= 0` cut in `SliceFigures.seat`). (3) The Social Café and Market Town `--seat` lines in `scripts/ci_layer.py`
once decision 4 lets them pass. (4) C4 scripted `--sit` run (needs a sitting person on a server: S34-d1 or a second
client), C5, C8, C9.

- Also: the probe now fails a run that seated nobody (`rows 0`): a run whose body script did not compile printed a
  pass with no row (`m1`, a run started while `human.gd` was being edited).


**2026-11-30 (session 3), COORDINATOR DECISIONS on decisions 4 and 6, and their application.** Owner: Claude (Opus 5.5),
continuing on `024b46f0`; `origin/main @ 9c1ba5de` merged in first (`e8341cef`, clean: S34-d1 #551, SJ #630 which
renamed the probe flag to `--sit-points`). Run logs: `mineworld-worktrees/_scratch/s34f/bench/`. The coordinator ruled
(2026-11-30), recorded here as coordinator decisions:

1. **Street benches: change the art** (decision 4 above). The world data is the authority: draw the street bench from
   the world's own bench definition (its 1.9 m length, a seat in the ADA 0.43–0.48 m range, cited), with every sit point
   over drawn seat; the existing furnishing/depiction pipeline; no hand-modelled one-off, no paid generation, no
   untraced number. Then `--sit-points` on Social Café and Market Town must pass, street rows included, before their CI
   lines are added. Before/after stills of the street bench with a seated body.
2. **P-4: option (a).** Keep step-26's frozen P-4 pose and the pose sheet's G-13 placement rule unchanged; add a separate
   recorded-sitting check that gates the recorded `SitIdle` on all bodies with the fit applied. No frozen rule changes.

**Decision 1 applied.**
- **The art.** `tools/presentation/social_cafe/builders/streetscape.gd` draws each street bench with the station's
  furnishing piece `StationPieces.bench_row` (slatted seat, back, iron standards; the same builder `furnishings.yaml`'s
  `bench.station` binds) from a table that mirrors the world's own data (`worlds/social-cafe/places/street.yaml`): the
  bench solid's box (length 1.9 m, depth 0.7 m, height 0.84 m; the collider is that box, as before), the facing of its
  three sit points (the back on the side they face away from) and their `at`s (the standards at the bench's ends and
  halfway between neighbouring points, never under a sitter: `bench_row` gains an optional `standards` list; the
  station's benches are unchanged). Seat 0.45 m, cited as `lakeside.yaml` cites it (VISUAL_SLICE §3.4 0.42–0.47 m; 2010
  ADA §903.5, 430–485 mm); a new SCALE row (`street bench seat height 0.450 [0.42 .. 0.47] ok`) refuses an export outside
  the range. `source.gd`'s `FRAME_ORIGIN` now reads the streetscape's, one authority. Re-exported with
  `export_place_art.gd`: only `social-cafe-street.glb`, its `asset.yaml` (the Poly Haven bench's licence rows out,
  `brown_planks_09`'s in) and `material_rules.yaml` changed; the other four assets are byte-identical. Market Town
  draws the same street asset.
- **A correction to the escalation above.** The previous session read the Poly Haven bench's top as 0.65 m "above the
  pavement"; its tool measured from the street frame's y 0, not from the pavement (0.14 m): the drawn top was about
  0.49–0.51 m above the pavement. The width finding (1.165 m against three points 600 mm apart) stood, and the ruling
  replaced the art in any case.
- **The rows.** `tools/presentation/sit_point_depictions.py` (committed, from the scratch tool of session 2) adds a
  format-2 row for every disclosed point a world's file lacks, measured from the drawn art; two fixes on the way: the
  floor is the drawn ground under the point (the highest surface there below LOWEST_SEAT), and a gap between slats
  narrower than the gate's item-2 margin does not end the seat's run. Both worlds: 6 rows each, `seat_height_m` 0.4475,
  the anchor 0.49 m behind each point (the seat's middle); S34-e's nine café rows untouched. Its tests
  (`tools/presentation/test_sit_point_depictions.py`: slat gaps over a raised pavement, a seeded generated variant of
  moved benches, no row where nothing is drawn): 3 PASS (`python3 -I`). Not wired into a CI layer (no pytest member
  covers `tools/presentation`). Park points (`park-bench-west/east.*`, 6 per world) have no drawn bench (A-17) and get
  no row; the probe route does not reach the park; out of this ruling's scope.
- **The probe.** `slice_probe_seat.gd` now looks for the drawn seat in the place's furnishings **and** the depiction's
  place art (a street's benches are art), reading only meshes whose bounds the ray meets. `tools/cli/tests/
  sit_point_depictions.rs` counted 9 rows per file; it now counts the café-tagged rows (9), the street rows being S34-f's.
- **Results** (local, `with-slot.sh`, `ci_godot.py slice --limit 2400 --world=<w> --sit-points`, logs `bench/seat_sc.log`,
  `bench/seat_mt.log`): **Social Café PASS, 345 rows** (15 points × 23 bodies; 0 failures; 0 places skipped; 869 s);
  **Market Town PASS, 345 rows** (855 s). The 6 street points: pelvis over the drawn seat with the ±100 mm margin, every
  body within −3.2…+3.0 mm of the drawn 0.447 m seat. Both runs take ~860 s against `ci_godot.py`'s 900 s default, so
  their CI lines (added to `scripts/ci_layer.py`'s clients layer after both passed) carry `--limit 1800`; the clients
  layer is ~30 min longer. Remote CI: not consulted.
- **Stills** (same camera, the same body (wes-calloway) seated by the same depiction row at `street-bench-north.2`,
  taken by the probe's new `--slice-seat-shot-key/-dir`): before, on `origin/main`'s art (a copy of the pack at
  `9c1ba5de` with the new rows, `--presentation=`): `/Users/yuema137/mineworld-worktrees/_evidence/s34f-bench/before/
  social-cafe-street-bench-north.2.png` -- the 1.165 m Poly Haven bench, the body sitting in the air over its front
  edge; that run's gate: drawn seat 0.207 m (the bench's low shelf under the pelvis), every body +239…+243 mm, FAIL as
  expected. After, at this head's art: `/Users/yuema137/mineworld-worktrees/_evidence/s34f-bench/after/
  social-cafe-street-bench-north.2.png` -- the 1.9 m slatted bench with standards between the places, the body on the
  seat.

**Decision 2 applied (P-4, option (a)).** No file of the pose sheet or of step-26 changed. The separate recorded-sitting
check is C3's: `cast.py sit-gates` plays the recorded `SitIdle` (and both transitions) on all 22 bodies with the fit
applied and records G-13 (±20 mm), the joint ranges and the ground per body; `check_cast.py` CC-13 re-checks the
recorded numbers in CI's cast layer (`scripts/ci_layer.py`, `check_cast.py` and `--self-test`). Last run: 44 pass / 0 cut /
0 miss, seat contact −4.8…+12.7 mm (§15 session 2). It gates; it does not render a sheet. I-34f-5's "P-4 re-rendered from
the recording" is therefore recorded as not applicable to P-4, per the ruling. Gap noted: no rendered still per body of
the recorded `SitIdle` (the bench stills are the only renders).

**C7 item 4, the no-clipping gate over the played clips: built; first measurements FAIL; not in CI.**
- **Built** (`clients/3d-spike/scripts/slice/clip_contact.gd`, `SliceClipContact`; wired in `slice_probe_seat.gd`, opt-in
  `--slice-seat-clips=all|groups`, with `--slice-seat-points=<prefix>` / `--slice-seat-bodies=a,b` for a partial local
  run, each printed `FILTERED`). Per point whose pelvis is behind its point (`depth` > 0; else `CUT`, never a pass), a
  body plays `SitDown` (`Human.sit_on(height, true, depth)`), 1 s of the seated loop and `StandUp` exactly as a drawn
  person; the drawn pose is recorded at `RenderingServer.frame_pre_draw` and judged every 1/30 s of play: every skinned
  vertex (SeatContact's skinning, SkinArrays' checked read) against the drawn triangles within 2 m (furnishings and
  place art; the floor = triangles wholly under LOWEST_SEAT; nothing hanging beyond 2 m): inside = an odd count of
  triangles straight above (exact `Geometry3D` rays on a 5 cm plan grid), depth = distance to the nearest triangle
  (Ericson's closest point) against `item.overlap.parts` (2 mm); the seat surface under the pelvis is allowed for hips
  and thighs; the feet by `GroundContact`'s support points against `floor.sink.foot` (5 mm), any other part below the
  floor likewise. Bounds read from `contact_tolerances.json`; none in code. A failure names world, key, body, clip,
  frame, the part and the drawn node met; the deepest finding of each kind is printed first, then the count.
  ~11 s per body and point locally.
- **Two false starts, fixed before any result was kept:** physics-ray parity through a temporary Jolt trimesh (Jolt
  returns no face index by default, and its back-face hits miss from inside, so it found nothing, then false insides);
  and poses read at `skeleton_updated`, before `Human`'s fit moved the body that frame (frame 0 drawn at the pelvis
  point, feet "inside" the bench). Both replaced as above.
- **Coverage run so far (partial, `FILTERED`):** Social Café `street-bench-north.1` × {alba-ferreira, wes-calloway};
  Lakeside `pier-bench.1` × the same two; Social Café `window-stools.1`: **`CUT`** -- the stools' depiction anchors lie
  in front of their points (`depth` <= 0), so the café's stools are placed in one frame like its chairs: **every café
  point is cut in Social Café and Market Town; the street benches are their only animated seats.** §13's coverage
  (every body at one point per group, one body elsewhere: `--slice-seat-clips=groups`) over Lakeside's 29 and the 6
  street points: NOT RUN.
- **Findings: FAIL.** No vertex inside drawn furniture on either bench. **The feet sink below the floor during
  `SitDown`**: by `GroundContact`'s support points, 5.2–15.1 mm from about frame 5–6 (0.2 s, just past the cross-fade)
  to past frame 16, on both bodies, on the street bench and on Lakeside's pier bench alike (~320–860 findings per
  body run). C3's gate (`cast.py sit-gates`) passes the same clips with the same measure on a flat stage. Open
  question for the next session, not settled here: whether the difference is a real fit defect in the connected client
  (the depth slide, or the IK's floor in a drawn world) or C3 judging only planted frames (its rule) where item 4 judges
  every frame (the design's wording). Item 4 is therefore **not** added to CI, and AC-34f-4's item 4 is not passed
  (INCONCLUSIVE, next bullet).
- **X-34f-2: NOT red by its own class (the gate is not yet trustworthy).** Planted twice on table-1.1 × alba-ferreira,
  reverted each time (tree verified clean): (1) the probe's `depth <= 0` cut dropped -- `Human` then plays no slide for a
  negative depth, so nothing crosses the chair; (2) that plus `Human._fit_seat` sliding for a negative depth (the take's
  path from the point behind the chair, through its back, to the pelvis): the run is red only by the feet class
  (deepest: right foot 35.1 mm below the floor, `SitDown` frame 16; 191 findings, 104 samples) and reports **no vertex
  inside the chair**. So the inside test misses the café's Poly Haven chair (an unclosed or two-sided mesh breaks the
  odd-crossings count, the likeliest cause; not proved). The re-run street smoke (unplanted) also shows larger sinks than
  the first lines suggested: wes-calloway's right foot 147.4 mm below the floor at `SitDown` frame 62 and a lower leg
  102.3 mm below it in `SitIdle` (alba-ferreira: 49.2 / 12.6 mm). Whether these are a real fit defect in the connected
  client or the gate's floor reference (`GroundContact`'s frame against the place's floor) is unresolved.
  **Status: item 4 built, INCONCLUSIVE; AC-34f-4 item 4 not passed; not in CI.**
- **Exact next step for item 4:** compare, for one body at depth 0 on a flat drawn floor, this gate's per-frame feet
  numbers with C3's `sit_gates.gd` on the same clip (same `GroundContact`), to separate a reference error from a fit
  defect; replace the odd-crossings inside test with a test that does not need closed meshes (e.g. signed distance by the
  nearest triangle's normal, or libigl winding number via S36's `mwcast/contact.py`, `DEP-142`) and re-run X-34f-2 until it
  is red by the inside class naming `table-1.1` and the depth; then §13's coverage (`--slice-seat-clips=groups`) on
  Lakeside and the street points.

**Not done this session (budget spent on the two rulings and item 4), exact next steps.** (1) Item 4: the next step in
the bullet above. (2) C4 scripted run (AC-34f-1): S34-d1 is now on main (`7d16d6ae`, the rule controller's rest band), so
NPCs sit through the normal server path; a `--slice-sit` probe mode can watch the café / street for `[figures]
SIT_DOWN/SAT/STAND_UP/STOOD/CUT` lines with the server's `--town`, compared by a `tools/cli/tests/` test against the
save's `sat-down`/`stood-up` facts as `agent_with_3d_observer.rs` compares crossings: NOT STARTED. Note: with every café
point `cut`, AC-34f-1's animated sit in Social Café can only be seen at the street benches. (3) C5, C8, C9: NOT STARTED.
(4) `cargo test -p mineworld-cli --test sit_point_depictions` after the count change: NOT RUN (both cast slots were held
by other lanes for most of the session). (5) Rebase/merge: `origin/main @ 9c1ba5de` merged in (`e8341cef`).

- Commits: `e8341cef` (merge of main), `91df5803` (C6 art, rows, tool), `f289b633` (C7 probe, item 4, CI lines),
  and this ledger with the item-4 reporting change. Run logs: `mineworld-worktrees/_scratch/s34f/bench/`.

- Pushed head with this session recorded: `48921d64`. PR #608 body updated. Remote CI: not consulted.

**2026-11-30 (session 4), the seated feet, item 4's two defects, X-34f-2 red; two decisions needed.** Owner: Claude
(Opus 5.5), continuing on `1d71b13b`. Order set by the coordinator mid-session: the feet first, then (c), C4, C5, C8,
C9. Run logs and scripts: `mineworld-worktrees/_scratch/s34f/s4/`.

- **(c) `cargo test -p mineworld-cli --test sit_point_depictions`** (after `91df5803`'s count change, through
  `with-slot.sh`): **PASS, 2 passed, 0 failed** (`cargo_spd.log`).
- **(b) The "hanging feet" still: the protagonist's feet are on the floor; the still misleads.** New probe measure
  (`_feet_on_drawn_floor`): each foot's lowest support point (GroundContact's, read inside `skeleton_updated`, after the
  IK) against the floor drawn under it (the place art's triangles) and against the collider (`LAYER_WORLD`). At
  `street-bench-north.2`, wes-calloway (the body in the still): L +0.0 mm, R +0.0 mm over both, drawn floor and
  collider at the body's floor (0 mm); the same for every row of the partial runs (`feet1.log`, `shotfull*.log`). The
  stills are taken by `ci_godot.py`, which adds `--render-cost=low` (no directional shadows, SSAO or glow, half scale):
  no contact shadow, so a grounded boot reads as floating from above. New stills at the full render cost, same camera,
  plus an orthographic side view clipped to a 0.5 m slab around the body (the floor a line, the soles on it):
  `/Users/yuema137/mineworld-worktrees/_evidence/s34f-bench/after-feet/social-cafe-street-bench-north.2.png` and
  `.../after-feet/social-cafe-street-bench-north.2-side.png` (the side view's first render was occluded by the
  street's bins and standards; re-rendered with the slab; see the final list below). No fit change was needed for it.
- **A real hang found by the same measure: short bodies on the high-stool take at a 0.45 m bench.** The recorded C3
  numbers (`character.yaml` `sit_gates`, 0.45 m seat) show every chair-take body's seated feet at −0.5…+0.1 mm, but
  `_set_for_hips` (body-scaled take hips heights) gives three bodies the **stool** take at 0.45 m: elin-berg (1.48 m)
  feet +36.1…+48.0 mm over the floor, greta-novak (1.56 m) +12.4…+28.8 mm, hana-sato (1.68 m) ±0.1 mm. The stool
  performer rests the feet on the stool's footrest (13_03), which no bench has. In the connected probe at
  `street-bench-north.1`: elin-berg L +34.4 / R +44.3 mm, greta-novak L +15.8 / R +6.3 mm (`cover_social-cafe.log`).
  **Tried and reverted** (not committed): (1) the set chosen from the takes' unscaled seated hips heights (SD-34f-2's
  literal "the two takes' measured seat heights' midpoint"), together with (2) a still seated chair-take body's planted
  feet lowered onto the floor whole (kept alone, next bullet). 22-body C3 run of (1)+(2) (`g22.log`): greta-novak on the
  chair take, feet −0.4 mm, seat contact −14.0…−11.7 mm (PASS); **elin-berg FAIL**: knee −0.2° (fully straight), feet
  −37.5/−54.7 mm, seat contact −54.9…−26.7 mm: her legs cannot reach the floor from a 0.45 m seat (anthropometrically
  expected at 1.48 m), and the grounded hips-over-seat measurement then sinks her into the seat. So there is no fit that
  plants every body's feet at 0.45 m without authoring; **decision D-s4-1 below**.
- **A chair-take hang, fixed inside the fit.** At the street benches (0.4475 m) greta-novak gets the **chair** take
  (her set flips between 0.4475 and 0.45 m), and her seated feet hung L +15.6 / R +6.4 mm (Market Town, 8 rows,
  `final_market-town.log`): `FootGrounding` lowers a floating planted foot by at most `max_planted_lower_m` (13 mm, a
  walking swing foot's clearance, Winter 1992). Fix (fit 3, I-34f-7 (c), the `DEP-144` IK unchanged): a body seated and
  still (the seated loop, the fit wholly in, no transition playing) on a take that rests the feet on the floor
  (`Human.SIT_FEET_ON_FLOOR`, chair only) has its planted feet lowered onto the floor whole; the swing-clearance cap
  still holds in the transitions and on the stool take. No tunable or bound changed. C3 after it (`g22b.log`): **22
  bodies PASS, 44 pass / 0 cut / 0 miss**.
- **The gate rows that catch it.** (1) `--sit-points` gains a seated-feet row per body and point: on the chair take
  (`Human.SIT_FEET_ON_FLOOR`, a fact of each take as recorded), each foot no higher than `floor.float.planted` (10 mm)
  over the floor's collider under it (else the floor as drawn there; the first version took the drawn floor first and
  met a café chair's stretcher at +194 mm under a foot, so the collider leads; both heights are printed on the row),
  no deeper than `floor.sink.foot` (5 mm); both bounds read from
  `contact_tolerances.json` (by `SliceClipContact`), none in code. A body on the stool take or beyond the IK's camera
  distance is `SKIP`ped and counted (`feet <n> ... not judged`), never passed. (2) `check_cast.py` CC-13 gains the same
  row on the recorded seated loop of chair-take seats (`_sit_feet_float`; self-test +1, a seated foot hanging 36 mm:
  **50 cases PASS**); `check_cast.py` on the recorded manifests: **PASS**. (3) `mwcast/sit_gates.py` judges the same
  row in its own verdict (`FLOAT`, `FEET_ON_FLOOR`). The stool-take hang is outside both rows by that fact, and is
  D-s4-1's subject.
- **Mutations on the feet row** (planted, reverted, tree verified clean): **X-34f-7** (no foot grounding in the seat
  fit, `human.gd` `_ground_feet`) at `street-bench-north.1`, wes-calloway: **red by the new row**, "seated feet over the
  floor L −87.5 mm, R −81.6 mm" (`x7.log`). X-S34-7 (+0.05 m on `street-bench-north.2`): red by G-13 (+48.1 mm), the
  feet row green (the IK lowers the feet onto the floor through its carried bias, ≤ 50 mm): the feet row is not this
  mutation's class (`xs7.log`).
- **(a) Item 4 had two defects; both fixed.** (1) **Poses read outside the skeleton's update.** Godot restores a
  skeleton's poses after `skeleton_updated`; the gate read them at `frame_pre_draw`, i.e. the animation's legs before
  `GroundContact` and the foot IK. That is session 3's "feet 5–147 mm below the floor": the street smoke on the fixed
  read has no foot finding (`clips_street.log`: 158 and 160 samples, 0 findings, alba-ferreira and wes-calloway). The
  bones are now read on `skeleton_updated`, the node's transform at `frame_pre_draw`. (2) **The triangle grid was
  empty.** `_solids` appended to a `PackedInt32Array` read out of a Dictionary (a copy): every cell stayed empty, so the
  inside test and the depth search never met a triangle — session 3's X-34f-2 miss. Found by a known-penetration check
  (`_scratch/s34f/s4/winding/inside_test.gd`: a 1 × 0.45 × 1 m box; before: every point outside, depth INF; after:
  (0.1, 0.44, 0.1) inside, depth 10.0 mm; (0.1, 0.30, 0.1) inside, 150 mm; two outside points outside). Cells are plain
  Arrays now. The inside test is one triangle, the first straight above, seen from behind (Godot's winding checked on
  `BoxMesh.get_faces()`: `(c−a)×(b−a)` outward on 12 of 12; the street bench's iron standards' mesh: bottoms down, tops
  up), which also judges an unclosed mesh. The seat's own contact is exempt only within G-13's 20 mm of the drawn top.
  Each clips row now prints the triangles judged, the hips' travel, the lowest seat vertex and the inside samples.
- **X-34f-2: RED by its own class** (the `depth <= 0` cut dropped and `_fit_seat` sliding for a negative depth;
  `table-1.1`, alba-ferreira; reverted, tree clean): "Hips 30.7 mm inside 2/table_east_chair-w" (`SitDown` frame 5),
  "LeftUpperLeg 66.6 mm inside 2/table_east_chair-w", deepest "LeftToes 202.1 mm inside" (`StandUp` frame 26); 627
  findings, 108 samples, 94 411 drawn triangles; the hips travel 0.65 m (`x2c.log`). Before the grid fix the same
  plant gave 0 inside samples (`x2b.log`).
- **§13 coverage, Social Café (`--slice-seat-clips=groups`, every body at each group's first point), partial: item 4
  FAILS on real clipping.** 52 body runs before the run was stopped at `table-2.2` (each body there takes minutes
  against 94 411 café triangles; `cover_social-cafe.partial.log`): **2 pass, 50 fail.** Street benches, all six points:
  the hands, fingers or a forearm pass through a standard's armrest (~20 mm, i.e. through its thickness; vertex 0.67 m
  over the floor) in `SitDown`, `SitIdle` or `StandUp` for 22 of 23 bodies at `.1` of each bench and for the one body
  at `.2` and `.3`; some feet, toes or a lower leg enter a standard by 21.6–25.0 mm; a foot 6.4 mm under the floor
  (vera-lindgren, `SitDown` frame 10, past the cross-fade). The town figure passes both benches (deepest 0.4 mm). The
  meshes are the bench's standards with their armrests (`mesh_7ab4cd50fb94_584/585`, winding consistent: bottoms
  down, tops up). **`table-2.2` is not cut** (its pelvis is behind its point; session 3's "every café point is cut" was
  wrong for it): the toes enter `table_north`'s base (top 0.20 m) by ~197–199 mm (town figure, alba-ferreira). These
  are drawn interpenetrations (I-34f-3), not gate artefacts. **Decision D-s4-2 below.** Item 4 is **not** added to CI.
  Lakeside and Market Town coverage: NOT RUN (the café run alone exceeded the session's slot time).
- **C4 (AC-34f-1) evidence attempt:** `--street --watch=300` on Social Café with the server's `--town` (S34-d1 on main):
  **no person sat** in 300 s (no `[figures] SIT_DOWN`), so AC-34f-1 cannot be shown by watching; the scripted run needs
  a sitter (a second client or an agent submitting `sit`). Not built. The same run: S-1, S-3, S-5 PASS, **S-2 FAIL** (15
  placements after first sight, at most 2) and **S-4 FAIL** (4 overlaps over 0.05 m in 301 samples) — no figure sat, so
  not this PR's code path; not compared with main here.

**Final local runs on `7552eded` (through `with-slot.sh`).** `ci_gdparse clients/3d-spike` **PASS** (157 scripts);
`check_cast.py` **PASS**, `--self-test` **PASS (50)**; `cast.py sit-gates` 22 bodies **PASS (44/0/0)**, sweep seed 1
**PASS (64/2/0)** (seeds 2–5 not re-run: NOT RUN); `--sit-points` with the seated-feet row: **Social Café PASS** (345
rows, 97 feet rows skipped: stool take or IK far), **Market Town PASS** (345 rows, 97 skipped), **Lakeside FAIL** (667 rows, 100 FAIL,
all D-s4-3). Remote CI: not consulted. Not done this session: C4's scripted run (needs a sitter), C5, C8 (needs C5's E
on a seat; S34-e left no committed 2D sit frame or comparison case, so both halves land here), C9.

**Exact next steps.** (1) The coordinator's rulings on D-s4-1, D-s4-2, D-s4-3. (2) C5 (E on a sit point, stand on
move, own body seated, HUD refusals; X-34f-3), then C8 from a real C5 run, then C4's scripted run with the player as the
sitter seen by a second client, then C9.

**Decisions needed (operator / coordinator).**
- **D-s4-1, short bodies at a 0.45 m seat.** (a) Accept: a body whose legs do not reach plays the stool take and its
  feet hang (realistic at 1.48 m; elin-berg +36…+48 mm, greta-novak +12…+29 mm), recorded per body; or (b) the chair
  take for every body at chair height plus whole lowering of still seated feet (greta-novak grounded), and a cut for a
  body whose legs cannot reach (elin-berg) — a new cut rule from a reach measure (I-34f-3 / §5.4 change); or (c) draw a
  footrest. Recommendation: (a) now, (b) with S34-g (seat fit in the simulation), since reach is a body dimension.
- **D-s4-2, clipping over the played clips.** On the street bench the recorded hands rest where the standards'
  armrests are drawn (each standard carries one, 0.65–0.69 m), and feet reach the standards; at `table-2.2` the feet
  enter the table's base. (a) Change the art: the street bench's standards without armrests at the places' sides (or
  armrests only at the bench's ends, beyond the hands' reach), re-run item 4; (b) a data-derived cut: a point is `cut`
  for a body where item 4 finds a part inside drawn furniture (I-34f-3 says "a seat that cannot pass is `cut`"; this
  needs the gate's measurement at runtime or a recorded cut list, a §5.4 change); (c) accept and keep item 4 out of CI.
  Recommendation: (a) for the bench (the art was drawn in this PR), (b) for `table-2.2` until S34-f2's chair motion.
- **D-s4-3, Lakeside's tree benches have no floor under the seated feet.** The new row finds neither a floor collider
  nor a drawn floor within 0.2 m of the body's floor under the feet at `tree-bench-east.1–3` and `tree-bench-north.1–2`
  (Lakeside `--sit-points` on `7552eded`: 667 rows, **100 FAIL, every one "no floor under it"**, 20 chair-take bodies ×
  5 points; 147 rows skipped (stool take or IK far); every other row passes; `seat_lakeside.log`). Session 2 saw the
  IK's rays meet nothing there either. So the IK cannot ground those feet and the row fails
  them: **the Lakeside `--sit-points` CI line turns red with this row.** (a) Give the square's ground a `LAYER_WORLD`
  collider (Lakeside art, outside this PR), (b) count such rows as `SKIP` (not judged), or (c) keep the line red until
  S34-c2 rebuilds Lakeside's sit points. Recommendation: (a); until then (c), since a seated body with no floor is a
  real defect.

**2026-11-30 (session 5), COORDINATOR DECISIONS D-s4-1, D-s4-2, D-s4-3 and their application.** Owner: Claude (Opus
5.5), continuing on `a0b53020`. Run logs and scripts: `mineworld-worktrees/_scratch/s34f/s5/` (the first rule's runs in
`s5/v1/`). The coordinator decided (2026-11-30), each a bounded correction:

- **D-s4-1:** choose the take (chair or stool set) per body from that body's leg length against the seat height, with
  `cut` as the fallback; a short body must neither hang more than `floor.float.planted` (10 mm) nor sink more than
  `floor.sink.foot` (5 mm); the 22-body gate must still pass and animate every body at the real seats unless the rule
  cuts a pair, and every pair cut at a real seat is reported.
- **D-s4-2:** derive the street bench's armrest and standard positions from the take's measured hand and foot zones;
  fix the toes in `table-2.2`'s base by whichever the measurement says (the take's foot zone, or the table's placement
  in world data); then put C7 item 4 into CI as a real gate, keeping X-34f-2 red.
- **D-s4-3:** real ground under Lakeside's tree benches in the world/art data (terrain or a floor collider matching
  what is drawn), not a cut; Lakeside `--sit-points` must pass with the seated-feet row; stop on any S34-e shared file
  or server/world-semantics change.

**A correction first: both takes rest the feet on the floor.** Session 4 read 13_03 as a stool take whose feet rest on
a footrest (`SIT_FEET_ON_FLOOR` stool false). Forward kinematics over the BVH (`_scratch/s34f/tools/feet_track.py`,
`ft_13_03.txt`) says otherwise: in the clips' seated stretch 580-895 both ankles are 0.052-0.061 m over the take's
floor, as when the performer stands (0.054-0.064 m); the rung is in 13_03's second stretch, which no clip uses. So
`Human.SIT_FEET_ON_FLOOR`, `check_cast.py` `SIT_FEET_ON_FLOOR` and `mwcast/sit_gates.py` `FEET_ON_FLOOR` now name both
sets, and the seated-feet rows judge both.

**D-s4-1 applied (`human.gd`).**
- **Leg length against the seat: the body's reach.** Per set, measured with the set's seated loop on this body (IK
  off, `_measure_seat`): `Human.seat_reach(set)` = the body's lowest seat vertex (`SeatContact`) over its lowest sole
  (`GroundContact`'s support points), i.e. the seat height from which that take, on this body's legs, just stands the
  soles on the floor. On a higher seat the feet hang by the difference; on a lower one the foot grounding raises them
  (fit (c), (d)). No number is typed.
- **The rule** (`_set_for_surface`): the set whose take sits nearest this body's hips height (the existing
  body-scaled classifier, `_set_for_hips`) where its reach is at least the seat; else another set that reaches, the
  one with the least to raise; else the pair is `cut` (`Human.seat_unreached`; `seat_cut` now also true there) and the
  body is drawn in one frame on the set with the most reach. An unreached pair is neither grounded-measured nor
  clip-measured, and its still feet are not lowered onto the floor (that pulled the pelvis into the seat: Lakeside
  `long-table.*` with elin-berg, contact −43.9 mm, in the first run of this rule). A first form of the rule ("the
  least to raise" among all reaching sets) put 16 of 22 bodies on the stool take at 0.45 m and was replaced (its runs
  in `s5/v1/`): the stool performer sits knees wide (13_03 knee gap 0.35 m), which widened the bench zones below.
- **Reaches at the 0.45 m chair** (`gwrite2`, m): chair 0.3868 (elin-berg) … 0.5343 (wes-calloway); stool 0.4055 …
  0.5362. **Pairs cut at real seats:** elin-berg (chair 0.3868, stool 0.4055) and greta-novak (0.4379, 0.4318) at the
  0.45 m chair seats and benches (the street's 0.4475 m and Lakeside's 0.45-0.454 m), where their feet would hang 13-63
  mm; and **every body at the café's 0.6893 m stools** (reach ≤ 0.5362 m: 153-302 mm of hang) -- those stools were
  already one-frame placements in the café (their pelvis is not behind their point, §5.4). hana-sato (chair 0.445,
  stool 0.4694) takes the stool set at 0.45 m. Everyone else animates at the real chair seats.
- **Gate (`cast.py sit-gates --write --zones`, `gwrite2`): PASS, 22 bodies, 20 pass / 24 cut / 0 miss**; recorded
  (21 manifests, `cast/index.json`); `check_cast.py` PASS; `--self-test` **PASS (51)**, +1 case: a recorded cut by
  reach passes only while every recorded reach is below the seat. The seated-feet row now judges the stool take too.
- **Sweep seeds 1-5 (22 bodies × 3 seeded seats, `sweep1`…`sweep5`): all PASS, 0 misses.** Pass / cut: 59/7,
  50/16, 60/6, 58/8, 59/7. Cut pairs: by hip flexion (the 2026-11-30 rule) vera-lindgren 0.423/0.427 m (120.3-120.8°),
  felix-okafor 0.423-0.432 m (120.2-121.3°), nils-aaltonen 0.423 m (120.4°); by reach (D-s4-1) elin-berg at every
  seat, greta-novak at 0.438 m and up, and at 0.460-0.468 m alba-ferreira, carol-mensah, erin-walsh, grace-liu,
  hugo-marchetti (reach 0.445-0.465 m).
- `--sit-points`, seated-feet row on both takes (local, `with-slot.sh`, `seat_<world>.log`, code as at `f08c1ebe` plus
  the unreached-feet line of `human.gd`): **Lakeside PASS** (667 rows, 0 failures; 69 feet rows not judged, IK far; 52
  feet rows `CUT` by reach: elin-berg and greta-novak), **Social Café PASS** (345 rows; 93 feet rows `CUT` by reach),
  **Market Town PASS** (345 rows; 93 feet rows `CUT`). The Lakeside CI line is green again.

**D-s4-3 applied (art data): the square is flat at its floor.** The cause was not a missing collider: Lakeside's
terrain (`depictions/lakeside.yaml`, region `square`) ramped the square's paving 0.0-0.6 m with the village's rise,
while the slice draws the square's furniture on the place's planar floor at its door's in-point (0.0 m). Under the tree
benches the drawn setts and their `HeightMapShape3D` collider stood 0.35-0.39 m above the benches' floor (outside the
IK's ±0.30 m rays): the benches and the well were half buried and seated feet had no ground. The region is now
`flat_m: 0.0` (its source line says why); the terrain's collider is that ground. No world file, server or S34-e file
changed. Partial run (stopped by me at `tree-bench-*`, recorded PIDs, to run the next fix; `seat_lakeside_partial.log`):
362 rows ok, every tree-bench row's feet on the collider at −0.4…+0.1 mm; the only failures were elin-berg's cut
contact (fixed above). Full run: PASS (667 rows, above).

**D-s4-2: STOPPED with evidence -- the measured zones leave no room on the world's bench.**
- **The measurement (built).** `sit_gates.gd --zones` skins every forearm, hand and finger vertex above the seat and
  every shin, foot and toe vertex below it on every frame of the three clips (the fit applied) and records the
  farthest each reaches to either side of the pelvis point, per 0.05 m band of how far forward it is
  (`SliceClipContact.CELL_M`); `cast.py sit-gates --zones --write` keeps the most over the bodies per seat height in
  `clients/3d-spike/assets/characters/sit_zones.json`. At 0.45 m (20 bodies): **hands 0.514 m** to the side over the
  armrest's and back post's span (nils-aaltonen, `StandUp`), **feet 0.341 m** under the seat on the chair take
  (alba-ferreira, `StandUp`) and **0.524 m** on the stool take (hana-sato, `SitDown`); forward reach 0.715 m.
- **The generator (built).** `streetscape.gd` `_layout` takes the candidates (the piece's ends, `END_INSET` in, and the
  points halfway between sitters) and keeps a standard only where every sitter's feet zone over the leg's span
  (`StationPieces.bench_leg_span`) leaves half its width, an armrest and back post only where the hands zone over
  their span (`bench_arm_span`) does; `bench_row` takes the armrest list. A new SCALE row, `street bench clear of
  sitters`, refuses an export where a bench has no standard clear of its sitters.
- **Result: the export refuses** (`export.log`: `SCALE street bench clear of sitters -1.000 [0.00 .. inf] OUT OF
  RANGE`; nothing written; the committed street art is still session 3's). With places 0.6 m apart (S34-c, one person
  per 600 mm) and the zones above, the midpoints (0.30 m from two sitters) and the end standards (0.31 m from the outer
  sitter) are all inside the feet zone (0.341 + 0.025 m needed) and the hands zone (0.514 + 0.03 m). A standard clear
  of the chair-take feet needs a bench at least 2 × (0.6 + 0.366 + 0.04) = 2.01 m long; armrests clear of the hands
  2 × (0.6 + 0.544 + 0.04) = 2.37 m; the stool take's feet (hana-sato) also 2.37 m. The world's bench is 1.9 m.
  Two neighbours playing the clips at once would also meet (each sweeps more than 0.3 m to the side).
- **`table-2.2`: neither offered fix applies, by measurement.** The seated loop's feet reach 0.51-0.66 m in front of
  the pelvis on the chair take (an ordinary seated posture: ANSUR II buttock-knee length, 50th percentile men, about
  0.62 m). The pelvis stands 0.638 m from `table.north`'s centre; the drawn table's base (Poly Haven
  `round_wooden_table_02`, scaled to the 874 × 837 mm solid) spreads 0.33-0.34 m from its centre up to 0.24 m high
  (`s5/gltf_bounds.py`). Clearing it needs the pelvis about 1.0 m from the centre: the chair moved 0.36 m back, where
  the café's east wall stands 0.244 m behind it (`cafe.yaml`). So the feet are not the take's fault and the table's
  placement cannot move far enough; the conflict is the drawn pedestal's spread (art), or a cut.
- **So item 4 is not added to CI** (it would be red on real clipping at the street benches and `table-2.2`), and
  X-34f-2 stays red as before (session 4). **Decision needed, smallest first:** (a) the street bench drawn without
  armrests and with end standards only, accepting feet into the end standards by ≤ 0.056 m (chair take) until (b);
  (b) the world's street bench 2.4 m long for three places (world data, S34-c's kind of change), or two places on the
  1.9 m bench; (c) `table-2.2` and the street benches `cut` (one-frame placement) until S34-f2, with item 4 in CI over
  the points that remain animated (Lakeside's benches); (d) a table base drawn within the toe clearance.

**The still (coordinator request).** Full render cost (shadows on; not `--render-cost=low`), the protagonist
(vera-lindgren, the reference body) seated at `street-bench-north.2` in Social Café, the probe's three-quarter view:
`/Users/yuema137/mineworld-worktrees/_evidence/s34f-bench/after-shadows/social-cafe-street-bench-north.2.png` (and
`-side.png`, the orthographic slab). Measured on that run: contact −1.0 mm, feet L +0.0 / R +0.0 mm over the drawn
floor and the collider. The bench in it is session 3's art (D-s4-2 above).

**C4, the scripted sitter (AC-34f-1).** `tools/cli/tests/client_3d_sit_observer.rs`: a real server (Social Café), the
3D client as `wanderer` observing its own place (`--slice-observe --observe-here`, a probe option added here), and the
real 2D client as `visitor` driven by its seat-click steps through the normal server path (`click_sit table-2.2`, then
`floor_near_seat`); the save's one `sat-down` and `stood-up` for the sitter against the observer's `[figures] SIT_DOWN`,
`SAT`, `STAND_UP`, `STOOD` lines in order, and no `CUT`. Its three comparison cases run without Godot: **PASS (3)**.
The Godot run (`--ignored`, through `with-slot.sh`): the first two runs **FAILED** and found a real defect. Run 1 (`c4run.log`): the
2D step `floor_near_seat` clicked a figure; the test now stands from the sitter's own menu (`open self`, `choose stand`).
Run 2 (`c4run2.log`): the server recorded `sat-down` then `stood-up`, but the observer drew `SIT_DOWN`, then `SAT`
**after** the stand, and never stood the figure up: the stand arrived while the observer's body was still measuring
its look (`sit_on`'s awaits), the stand found it not yet seated, and the sit then completed (I-34f-2 broken). Fix
(`f0f067fe`): each `sit_on`/`stand` takes a number; a sit overtaken by a stand is not drawn and leaves the seat. The
test now stands only after the observer has drawn the sitter seated (the 2D harness's `--sync` mark, written by the
test on `[figures] SAT`). Run 4 (`c4run4.log`, `--nocapture`): **PASS** -- `SIT_DOWN 20`, `SAT 20`, `STAND_UP 20`,
`STOOD 20` in order for the visitor, the save's one `sat-down` (point `table-2.2`) and one `stood-up`. `cargo clippy
-D warnings` on the test: PASS; `cargo fmt --check`: PASS. Lakeside's run of AC-34f-1: NOT RUN.

**Mutations this session.** X-34f-2: not re-run (item 4 unchanged since session 4, where it is red). The C4 test's
comparison is checked by its three cases (a cut seat and a missing `STAND_UP` fail, naming them). The race above was
a real failure of the Godot run before its fix (`c4run2.log`).

**Commits:** `f08c1ebe` (D-s4-1, zones measurement, records), `5a2d8a73` (D-s4-2 generator, refusing), `1852e10b`
(D-s4-3), `d284e56c` (C4 test), `f0f067fe` (the stand-during-measurement fix and the synced test), and this ledger.
Pushed head before this entry: `f0f067fe`. Remote CI: not consulted.

**Not done, exact next steps.** (1) The coordinator's ruling on D-s4-2 (the options above); then re-export the street
art (`_scratch/s34f/s5/run_export.sh`), run item 4 (`--slice-seat-clips=groups`) on the three worlds, and add it to
`scripts/ci_layer.py` if it passes. (2) C5 (E on a sit point, stand on move, own body seated, HUD refusals; X-34f-3).
(3) C8 from a real C5 run (S34-e left no committed 2D sit frame or comparison case). (4) C9. (5) AC-34f-1 on
Lakeside's pier (the test names a point; a Lakeside sitter seat and point are needed).

**2026-11-30 (session 6), COORDINATOR DECISIONS on D-s4-2 and the two concerns, and their application.** Owner: Claude
(Opus 5.5), continuing on `9200daf1`. Run logs and scripts: `mineworld-worktrees/_scratch/s34f/s6/`. The coordinator
decided (2026-11-30):

1. **D-s4-2, (a) first.** Re-measure the hand and foot zones on `SitIdle` only (the held pose, not the transitions,
   not a bounding box), per body and per place; first validate the measuring tool against a known pose and record the
   check. If the corrected zones leave room, generate the armrests and standards from them; if they still block, (b):
   no armrests, end standards only, plus a narrower pedestal base for `table-2.2` derived from the measured toe zone
   (art data, not hand-typed). Then C7 item 4 in CI as a real gate, and X-34f-2 re-run (red, then reverted). Stop and
   report if this needs world semantics, server, or S34-e shared files.
2. **Concern 1, accepted as an interim known limitation:** elin-berg and greta-novak are cut at every 0.45 m seat
   (D-s4-1, by reach), so they appear seated in one frame. **Follow-up candidate** under the "NPC same standard as hero"
   rule: a short-body take, or a retarget that brings the feet to the floor, found with tools and not hand-tuned. Not
   implemented here.
3. **Concern 2, the Lakeside square:** before/after stills, shadows on, same camera, three-quarter view; a still of
   elin-berg seated on a 0.45 m bench; a new shadowed street-bench still if the art changes.

**The measuring tool, validated first (`sit_gates.gd --zones-check`, windowed; `chk22/sit.json`, `chk22/probe.log`).**
On every one of the 22 bodies, before any sitting is measured, the zone measure is compared on poses whose answer is
known without it:
- **Against Godot's own skinning.** In each checked pose the measure's skinned forearm/hand/finger and shin/foot/toe
  vertices are compared with the same vertices as Godot skins them (`MeshInstance3D.bake_mesh_from_current_skeleton_pose`,
  read in the skeleton's update, after every modifier). Largest distance: T-pose 0.04–0.06 mm on 20 bodies (alice-moreau
  8.85 mm, celia-okafor 10.66 mm, bob-achterberg 4.93 mm), standing loop 0.37–1.09 mm (elin-berg 5.75), seated loop
  2.31–3.14 mm (hana-sato 5.40). So the measure is Godot's drawn mesh to within about a centimetre at worst, a few
  millimetres in the seated loop. (Headless, Godot's dummy renderer registers no skin and cannot bake: the check needs
  a window; the first headless attempt and its "bind pose" oracle, which compared against the unskinned mesh and is
  wrong because the retarget changes the rests, are discarded.)
- **A T-pose (`A_TPose`).** Fingertip-to-fingertip span over the body's stature: **0.982–1.060** on the 21 cast bodies
  (arm span is about the stature in adults). vera-lindgren (the reference body) 0.659: that rig's `A_TPose` leaves its
  left arm down (L 294 / R 905 mm), so its span is not a T-pose span; its skinning error is 0.05 mm.
- **Skin against joints.** In every checked pose the skinned extent to each side lies 6–60 mm beyond the farthest joint
  centre of the same bones (flesh past the finger and forearm joints), as expected.
- **Result: the tool was right; the scope was wrong.** Standing, the hands reach 0.18–0.29 m to the side (joints 0.12–0.26
  m). In the seated loop the take really holds the hands wide: joints 0.21–0.36 m, skin 0.25–0.43 m, the right hand about
  50 mm wider than the left on every body (the take's own asymmetry); the hips stay on the point's line (−1.1…+0.9 mm).
  Session 5's 0.514 m was `StandUp` (the hands pushing off beside the thighs, 0.42–0.51 m) and its 0.524 m feet were
  `SitDown`'s stool take; neither is the held pose.

**The corrected zones (`cast.py sit-gates --zones --write`, 22 bodies, `gw.log`): gate PASS, 20 pass / 24 cut / 0 miss**
(unchanged), `check_cast.py` PASS, `--self-test` PASS (51). `sit_zones.json` now holds the seated loop only, with each
body's own per side (`by_body`). At 0.45 m, 20 bodies: hands **0.426 m** (nils-aaltonen, right), feet **0.413 m**
(hana-sato, stool take), forward **0.657 m** (wes-calloway). Over the street bench's spans (the zones banded by forward
distance): hands over the armrest span 0.309–0.426 m on every body; feet over the standard span **0 on 17 chair-take
bodies** (the feet stand in front of the seat), alba-ferreira 0.236, hugo-marchetti 0.163, **hana-sato 0.376** (stool
take, knees wide).

**D-s4-2 (a) still blocks, so (b) on the street bench.** Places 0.6 m apart: a midpoint standard is 0.30 m from two
sitters, an end standard 0.31 m from the outer one. Armrests need hands ≤ 0.28 m: none. Standards need feet ≤ 0.275 /
0.285 m: every chair-take body clears, hana-sato's stool take does not, so no standard is clear of every sitter. The
generator (`streetscape.gd` `_layout`) now falls back, as decided, to the piece's two end standards and no armrest, and
prints it; the SCALE row refuses only unmeasured zones (`inf` when nothing is zone-placed). Export: `export.log`
("stands on its end standards [-0.91, 0.91] with no armrest" for both benches). New still at the same camera as
session 5, shadows on, the reference body: `/Users/yuema137/mineworld-worktrees/_evidence/s34f-bench/after-shadows/social-cafe-street-bench-north.2.png`
(overwritten; `-side.png` too); contact −1.0 mm, feet +0.0 mm over the drawn floor and the collider.

**Item 4 on the street bench after (b) (`cover_street.log`, `street-bench-north.1`, every body; stopped by me after that
group to free the slot).** Before (session 4): 2 pass / 50 fail. Now: **16 pass, 2 cut (elin-berg, greta-novak; this run
predates the fix below and printed them as failures), 5 fail**, in four classes, none of them an armrest or a
standard-placement question:
- **The stool take's knees into the end standard:** hana-sato, RightToes 25.0 mm inside the standard (`StandUp` frame
  13), lower leg 3.6–7.2 mm in `SitDown`; 198 findings.
- **Calves into the seat's front edge while rising:** bruno-lindqvist and finn-halvorsen, `StandUp` frames 49–50, both
  lower legs 17.2–17.5 mm inside the seat slab (vertex 0.430 m, the slab top 0.447 m): the take draws the feet back under
  an open chair front; the bench's slab is there.
- **The upper chest into the backrest in the seated loop:** vera-lindgren and wes-calloway, `UpperChest` 12.5 mm inside the
  back slats (`SitIdle` frames 15–21; 2.4–12.2 mm in `SitDown` 70–77).
- **A foot under the floor in the cross-fade:** vera-lindgren, left foot 7.2 mm below the floor at `SitDown` frame 10
  (`floor.sink.foot` 5 mm).
- **Gate defect fixed:** the clip gate counted a cut pair (no clip plays) as a failure; it now reports `CUT` and counts
  it as cut, never a pass or a miss (`clip_contact.gd`, `slice_probe_seat.gd`).

**`table-2.2`, (b)'s narrower pedestal: STOPPED with evidence, not built.** The seated loop's feet reach 0.48–0.66 m
forward of the pelvis; the pelvis stands 0.638 m from the table's centre; so the toes of the longer bodies reach the
table's centre line. A base "derived from the measured toe zone" needs the feet's inner extent per band (how close to
the facing line the feet come), which the zones do not measure (they keep the outer extent), and a radius from it would
be a few centimetres: a pole, not a pedestal. Drawing it means deforming the Poly Haven model's lower vertices at runtime
in `SliceFurnishings` (one mesh, no separate base part), a new presentation capability. Neither the chair's placement
(the wall 0.244 m behind it) nor the zones give a base that a seated person's feet clear. **Decision needed** (below).

**Item 4 in CI: NOT ADDED on Social Café and Market Town** (red on real clipping above and at `table-2.2`). Lakeside:
**NOT ADDED either** (`cover_lakeside.log`, `--slice-seat-clips=groups`, every
point: 144 body runs, **68 pass, 77 fail**, 17 cut; exit 1). Classes: calves into the bench seat's front edge in
`StandUp` (tree, pier and platform benches, 17–22.5 mm; the street bench's class (iii)); feet or shins **44–100 mm below
the floor in `SitDown` at the station's `platform-bench-n.*`/`-s.*`** (the platform's drawn floor against the body's
floor: a depiction or terrain question), and 6.3–6.4 mm at frame 10 (the cross-fade, class (iv)); fingers and forearms
into `Merged_1` at `wall-bench.*` and the platform benches in `SitIdle` and `StandUp` (the bench model's own arms or the
wall behind). Item 4 is therefore not a gate on any world yet; it stays opt-in (`--slice-seat-clips`).

**X-34f-2:** re-run on Lakeside (`run_x2.sh`, `x2lake.log`; the `depth <= 0` cut dropped in the probe and `_fit_seat` sliding
for a negative depth, `long-table.1`, alba-ferreira): **RED by its own class**, naming world, key, body, clip, frame and
the furnishing: "Hips 10.2 mm inside 1/long-table_chair-1" (`SitDown` frame 12), "RightUpperLeg 103.1 mm inside
1/long-table_chair-1", deepest "LeftToes 201.3 mm inside 1/long-table_chair-1" (`StandUp` frame 29); 1100 findings, 163
samples. Reverted; tree verified clean (`git status`). (Item 4 is not in CI, so this is the mutation against the gate as
run locally, not against a CI line.).

**The stills (coordinator request; full render cost, shadows on).**
- Lakeside square, the same camera (`--slice-seat-shot-wide` from `tree-bench-east.2`, four times the review view's
  distance, three-quarter from above), before = origin/main's `depictions/lakeside.yaml` swapped in for the render and
  restored by git (tree verified clean), after = this head:
  `/Users/yuema137/mineworld-worktrees/_evidence/s34f-lakeside-square/before.png` (the paving ramps up over the square,
  the benches half buried; the probe's feet row fails "no floor under it", as D-s4-3 found) and `.../after.png` (the
  square paved flat at its floor, the tree benches standing on it; feet on the collider −0 mm).
- Concern 1: `/Users/yuema137/mineworld-worktrees/_evidence/s34f-short-bodies/elin-berg-bench.png` (and `-side.png`):
  elin-berg on Social Café's 0.4475 m street bench, cut by reach (chair 0.3864 m, stool 0.4048 m), placed in one frame:
  her feet hang 30–32 mm over the floor and the one-frame pose leans the head back. This is the accepted interim
  limitation.

**C4, AC-34f-1 on Lakeside.** `client_3d_sit_observer.rs` now runs one scene per world: Social Café (`wanderer` watches,
`visitor` sits at `table-2.2`) and Lakeside (`nils`, who starts on the pier, watches; `alba` walks in from the cottages
through the lane with the 2D harness's `walk_into` and sits at `pier-bench.2`); the server is given the repository's pack
roots as an operator gives them (Lakeside requires packs outside the build). Run (`run_c4.sh`, `c4lake.log`, through `with-slot.sh`): **PASS** —
`SIT_DOWN 11`, `SAT 11`, `STAND_UP 11`, `STOOD 11` in order, the save's one `sat-down` (point `pier-bench.2`) and one
`stood-up`. The whole file afterwards (`c4all.log`, `--include-ignored`): **5 passed** (both Godot scenes and the three
comparison cases). `cargo clippy -p mineworld-cli --tests -D warnings` PASS; `cargo fmt --check` PASS (after `cargo fmt`
on the test). **AC-34f-1: PASS on Social Café and Lakeside.**

**Other local runs (head `0a9871b4`).** `ci_gdparse clients/3d-spike` **PASS** (157 scripts); `cast.py sit-gates --zones
--write` **PASS** (22 bodies, 20 pass / 24 cut / 0 miss); `check_cast.py` **PASS**, `--self-test` **PASS (51)**. Not
re-run this session: the sweeps (the fit is unchanged), `--sit-points` items 1–3, 5 on the three worlds (the probe's
changes are the points filter, the wide still and item 4's cut count; the street art changed only its standards and
armrests, which no item 1–3 ray meets: NOT RUN, to confirm on the next run). Remote CI: not consulted..

**Commits this session:** `23233539` (the zone measure on the seated loop, per side; `--zones-check`; records; a cut pair
in the clip gate reported cut), `24de280b` (the street bench's end-standard fallback, D-s4-2 (b), and its art),
`3002ab47` (the probe: comma list of point prefixes, item 4's cut count, the wide still), `0a9871b4` (C4 on Lakeside), and
this ledger. Pushed head before this entry: `0a9871b4`.

**Decisions needed (coordinator / operator), smallest first.**
- **D-s6-1, the street bench's four remaining clip classes** (item 4 above). (i) Accept the seated loop's chest-to-backrest
  contact up to G-13's 20 mm as seat contact (the backrest is a seat surface; today only the seat top is exempt) — a gate
  rule change, needs a ruling; (ii) hana-sato's knees and the end standards: give the stool take's bodies the chair take
  at bench height when it reaches (D-s4-1's rule picks by hips height first), or cut that pair; (iii) the calves against
  the seat's front edge in `StandUp`: a cut for long-shinned bodies at benches, or another `StandUp` take that keeps the
  feet in front; (iv) the 7.2 mm foot in the cross-fade's frame 10: the cross-fade frames are judged by the standing
  loop's rows under §5.3, but item 4 judges every frame — align item 4 with §5.3 (judge the cross-fade by the floor row of
  the standing loop). Lakeside adds two: (v) feet and shins 44–100 mm under the station platform's floor in `SitDown`
  (the platform's drawn floor against the body's floor: a depiction or terrain fix like D-s4-3), and (vi) hands into the
  wall bench's and platform bench's model (`Merged_1`). Recommendation: (iv) and (i) as gate alignments, (ii) by the reach
  rule, (iii) as a cut until a take is found, (v) as art data, (vi) measured against the zones like the street bench.
- **D-s6-2, `table-2.2`.** (a) `cut` (one-frame placement) until S34-f2's chair motion; (b) a table kind drawn with legs
  at the solid's corners (`form: table`, existing) instead of the pedestal model; (c) the pedestal deformed at runtime
  from a new inner-feet zone (new presentation capability). Recommendation: (a) now, (b) as S34-f2's art.

**Not done, exact next steps.** (1) The rulings above; then item 4 on the three worlds (`_scratch/s34f/s6/run_cover.sh
<world> <log>`) and, where it passes, into `scripts/ci_layer.py`; re-run `--sit-points` items 1–3, 5 on the three worlds
on the new art.
(2) C5 (E on a sit point through `clients/shared/sitting/sit_chain.gd`, stand on move, own body seated, HUD refusals;
X-34f-3). (3) C8 from a real C5 run (S34-e left no committed 2D sit frame or comparison case). (4) C9.

**2026-11-30 (session 7), COORDINATOR DECISIONS D-s6-1 (pending), D-s6-2 and the fit/data fixes; their application.**
Owner: Claude (Opus 5.5), continuing on `1d95ca3e`. Run logs and scripts: `mineworld-worktrees/_scratch/s34f/s7/`. The
coordinator decided (2026-11-30):

- **D-s6-2:** `table-2.2` is `cut` until S34-f2, the same generic way other cut pairs are decided if possible; else the
  narrowest data-driven marking, the reason recorded; no key name in code.
- **D-s6-1 is PENDING with the operator** (whether the seat's front edge and the backrest become allowed contact
  surfaces). §5.7 item 4 and the gate's allowed-surface rule are unchanged; item 4 stays out of CI until the ruling.
- **Fix the data/fit bugs now:** (1) feet 44-100 mm under the station platform's floor; (2) hands into the wall-bench
  models; (3) the 7 mm foot under the floor at `SitDown` frame 10; each derived, with before/after numbers.
- **Investigate elin-berg's head tipped back when seated**; fix if it is a retarget/mapping bug in scope.
- Re-run `--sit-points` items 1-3, 5 on the new street art and item 4 on every world.

**D-s6-2 applied: a seat off its point's facing line is `cut` (`SliceSeating.slide_of`).** Neither existing rule cut
`table-2.2`: its depth is +0.062 m (the pelvis behind its point), and no body is cut there by reach or hip flexion.
Measured over every disclosed point of the three worlds (`laterals.py`): `table-2.2`'s pelvis lies **0.497 m to the
side** of its point's facing line (its point stands north of the chair, `cafe.yaml`: "its point is north of it");
every other animated point lies on its line (0.000 m). The fit only scales the take's root path along the facing
(I-34f-7 (b)); `SliceFigures._approach` reached the pelvis by **a 0.497 m sideways jump** at `SIT_DOWN`. The takes' own
sideways hips travel (sidecar `hips_path`, span times `rest_hips_height_m`) is at most 0.106 m (stool `StandUp`; chair
0.030 m). Rule: the slide is played only where the pelvis is behind the point **and** off its line by no more than
that travel; otherwise the seat is `cut` (one-frame placement), in the figures and in the probe's item 4, which prints
the depth, the side distance and the travel. Data of the world, the depiction and the takes; no key or name in code.
Cut by it now: `table-2.2` (Social Café, Market Town) and, already cut by depth, every other café chair. The toes in
the pedestal (session 6) are then not played; S34-f2's chair motion owns it. `client_3d_sit_observer.rs`'s Social Café
scene therefore moves to the street bench (`street-bench-north.2`; the observer walks onto the street, the sitter walks
out through the café's door, `walk_into street`).

**Fix (1), feet under the station platform's floor: the floors agree; the gate judged bodies the IK had stood down
for.** Session 6's Lakeside item-4 run (`s6/cover_lakeside.log`), split by point: every body at `platform-bench-n.1-3`
reads `ik far` (46 rows each) and the feet sink 71-100 mm (`SitDown` and `StandUp`); at `platform-bench-s.1-3` (the
same bench kind, the same drawn platform, the same collider) every row is `ik near` and no foot sinks past 5 mm. The
foot grounding stands down beyond `ik_distance_m` (20 m, `foot_grounding.json`) from the active camera; the probe's
camera rides its own body at the platform's door (place y −16 000), 20.4-21.6 m from the north bench's points (y +4 400
… +5 600) and 10.4-11.6 m from the south bench's. With the IK off a body plays the take's own feet: X-34f-7's class
(−58…−87 mm, session 2). So neither the drawn floor, its collider nor the depiction disagree (nothing to change in data);
the gate judged a body as a viewer 20 m away draws it. Fix (`slice_probe_seat.gd`): each point's rows (items 3, the
seated-feet row and item 4) are judged from a camera at the review view of that seat (`_view_near`, the still's own
framing, 2.9 m away), restored after. Before: `platform-bench-n` 0 pass / 23 fail, feet to 100.1 mm under the floor,
its 69 seated-feet rows `SKIP` (ik far). After: see the Lakeside run below.

**Fix (2), hands into the wall-bench and platform-bench models: the generator's standards ignored the sitters.**
`Merged_1` is the bench row's iron (`StationPieces.bench_row`, merged by `SliceBatch`): Lakeside's `bench.platform`
furnishings are drawn by that piece with a standard **and an armrest** every `STANDARD_PITCH` (1.5 m): on the 5 m wall
bench at −2.46, −1.23, 0, +1.23, +2.46 m from its middle, with sitters (S34-c, 0.6 m apart) at ±0.3, ±0.9, ±1.5, ±2.1 m —
armrests 0.27-0.33 m from a sitter's pelvis, inside the seated loop's measured hand zone (0.309-0.426 m, session 6); on
the 2 m platform benches a standard and armrest at 0, under the middle sitter. Not a wrong prop or offset: the
depiction places the sitters on the drawn seat (items 1-3 pass); the art placed its parts without them. Fix: the
street bench's rule (D-s4-2, zones from `sit_zones.json`) moves into `StationPieces` (`bench_zones`, `bench_layout`),
the street generator calls it unchanged (its export would be identical), and `SliceFurnishings` gives every piece the
place's disclosed sitters (a point belongs to the furnishing its facing line meets first behind it, as the depiction
tool finds a seat), so a bench row with sitters stands its standards and armrests where their measured zones allow,
else on its end standards with no armrest. Before (session 6, `wall-bench`): 7 pass / 21 fail, hands and fingers up
to 20.2 mm into `Merged_1`; `platform-bench-s` 15 / 8, a lower leg "beyond 250 mm" in `Merged_0` (the middle standard).
After: see the Lakeside run below.

**Fix (3), the 7 mm foot under the floor at `SitDown` frame 10-11: the fit's step along the floor came in whole in one
frame.** Traced on vera-lindgren at `street-bench-north.1` (`trace2.log`, the clip gate's per-sample IK state): the
left foot +0.8 mm at frame 10, **−6.8 mm at frame 11**, +1.0 mm at frame 12 (first run; the second run +0.2 at the same
frame), IK near, influence 1, planted. At frame 11 the seat blend leaves 0 (`seat_share` 0.0017) and fit 4's advance
(`FootGrounding.seat_advance`, gated on `seat_share > 0`) jumps from 0 to **120.6 mm (left) / 80.3 mm (right)** in one
frame: the raise is already 24-35 mm there (the take's knees bend before its hips descend), and near a vertical thigh
`a ≈ √(2 r |t_y|)`. C3's own run never sampled that frame under the floor (−0.4 mm). Fix inside amended I-34f-7 (d): the
advance is weighted by the engine's own cross-fade into `SitDown` and out of `StandUp` (`SEAT_XFADE_S`, 0→1 over the
clip's first 0.2 s, 1→0 over `StandUp`'s last 0.2 s, 1 between; `FootGrounding.seat_advance_weight`), so the step is
never taken in one frame. Tried first and rejected: the raise weighted by the seat blend — continuous, but it took
the step away mid-transition and brought back the ankle class (A): vera-lindgren 13.0° (22 bodies) and 12.8° (sweep 1)
against CDC's 12.7. With the cross-fade weight: **22 bodies PASS (20 / 24 / 0), vera's ankle max 7.9°** (7.8° before),
sweeps 1-5 PASS. The §5.2 item 4 wording "(the fit's blend of (1) above 0)" now reads, in the code, "a seat clip
playing, over the engine's cross-fade": a bounded correction of the condition, not of the formula or the invariant.

**elin-berg's head: a retarget defect of the stool set's rest (C1), fixed in the converter's data.** Measured in Godot
(`head_diag.gd`, the head bone's pitch in the body frame against the upper chest, seated loop at 0.45 m): **every
stool-set body** read head −32.3° (back of vertical) and head−chest **−56.2°** (elin-berg, hana-sato: identical), every
chair-set body +10.4° / +15.7° (alba, bob, greta). Identical numbers across bodies rule out a body's bone map; `Posture`
is inactive while seated (`_enter_seat`). The take does not tip the head (forward kinematics over 13_03,
`head_end.py`: the head 3.9-5.9° forward of vertical through the seated loop). The cause is `rest_frame` 320, the
stool set's rest: there the performer already looks down at the stool, the head **56.0°** forward and the trunk 14.2°
forward, the feet 0.63 m apart. The client retargets each frame as a rotation from the rest onto each body's neutral
rest, so the seated head came out ~50° back of the take's (the C1-repair defect class, in the neck and head). The
chair set's rest 1849 is the most neutral standing frame of its take within 1-2° (no frame is nearer neutral in every
term). Fix: the stool spec's `rest_frame` is the take's standing frame nearest a neutral stance (`rest_scan.py`: hips
at standing height, both feet flat; least trunk lean, head bend and knee bend) — **127** (trunk −1.9°, head on trunk
−0.6°; nearer neutral than 320 in every term, Pareto-optimal among the take's standing frames under the head
end-site measure too). Rebuilt by the unchanged converter, **byte-equal on a second build** (GLB and sidecar);
`LICENSE.cmu-mocap.txt` names the rest per take. After: head −3.6°, head−chest **−22.1°** (from −56.2°); the remaining
chin-up is the stool take's own posture (it leans the trunk forward 18° on a high stool and keeps the head level) played
on a 0.45 m bench: hana-sato (stool set by D-s4-1's reach rule) and elin-berg (cut, drawn on the set with the most reach)
perch at the seat's front edge. Stills, shadows on, the same camera as session 6's:
`/Users/yuema137/mineworld-worktrees/_evidence/s34f-fixes/elin-head/social-cafe-street-bench-north.2.png` (and `-side`),
`/Users/yuema137/mineworld-worktrees/_evidence/s34f-fixes/hana-head/social-cafe-street-bench-north.2.png` (and `-side`);
before: `_evidence/s34f-short-bodies/elin-berg-bench.png`. **Proposal (not done):** the stool set only for seats near its
take's own seat height, a short body at a 0.45 m seat then `cut` on the chair set — a D-s4-1 rule change, the
coordinator's.

**C3 after the fixes (`g22c`, `sweep1b`…`sweep5b`):** 22 bodies **PASS, 20 pass / 24 cut / 0 miss**, recorded
(`--zones --write`; manifests, `cast/index.json`, `sit_zones.json`); sweeps seeds 1-5 **PASS, 0 misses** (pass/cut 59/7,
56/10, 61/5, 60/6, 60/6). `check_cast.py` **PASS**, `--self-test` **PASS (51)**; `ci_gdparse` **PASS** (157). Two tool
defects found and fixed: `cast.py sit-gates --write` wrote the records of a failing run (it now refuses: "a failing run
is never recorded"; the failing run's records were overwritten by the passing one before any commit); and reaches
were recorded rounded to 0.1 mm, so erin-walsh's 0.46196 m at sweep 2's 0.462 m seat was recorded equal to it and the
judge refused the client's own cut (now to the micrometre).

**`--sit-points` items 1-3, 5 and item 4 (`--slice-seat-clips=groups`) after the fixes, every world** (local, through
`with-slot.sh`, `cover_<world>.log`; code as at `584689f4`):

| World | Items 1-3, 5 | Item 4 (body runs: pass / fail; points or pairs cut) | Item 4 before (session 6) |
| --- | --- | --- | --- |
| Lakeside | **PASS**: 667 rows, 0 failures; 0 seated-feet rows `SKIP`ped (69 before: ik far), 58 `CUT` by reach | **99 / 45**; long-table (every point cut by depth), 17 points cut in all | 68 / 77 |
| Social Café | **PASS**: 345 rows, 0 failures; 93 seated-feet rows `CUT` by reach | **27 / 19** (both street benches); every café point cut (`table-2.2` now by the slide rule) | street `north.1`: 16 / 5 (one group) |
| Market Town | **PASS**: 345 rows, 0 failures; 93 seated-feet rows `CUT` by reach | **29 / 17** (both street benches); every café point cut | not run |

Lakeside per bench (pass / fail): pier 20 / 5, platform north 14 / 9, platform south 14 / 9, tree east 17 / 6, tree
north 15 / 7, wall 19 / 9. **No hand, finger or forearm finding anywhere** (wall bench: 21 failures before, hands to
20.2 mm in the iron) and **no foot under the floor anywhere** (platform north: to 100.1 mm before; the cross-fade's
6.4-7.2 mm on tree-bench-north.1 and the street bench: gone). What fails now is only D-s6-1's classes, for the
operator's ruling: (iii) the calves into the seat's front edge in `StandUp` (79 of Lakeside's findings, 17.0-22.5 mm;
the street bench 17.5 mm), (i) the upper chest into the backrest in `SitDown` and `SitIdle` (12.5 mm, on every bench
with a back), (ii) a foot or lower leg into an end standard or a bench's own frame (the platform bench's end standard
25.0 mm; the pier bench's head 33.5-33.9 mm, the feet drawn back under the seat; the street bench's standard 25.0 mm).
Item 4 therefore stays out of CI, as decided. Mutations: X-34f-2 not re-run (item 4's code unchanged apart from the
cut report; red in session 6 on Lakeside).

**C4, AC-34f-1 re-run (`client_3d_sit_observer.rs`, `c4all.log`, `c4cafe.log`).** Lakeside `pier-bench.2`: **PASS**
(SIT_DOWN, SAT, STAND_UP, STOOD for the sitter, in order). The three comparison cases: PASS. `cargo clippy -p
mineworld-cli --tests -D warnings` PASS; `cargo fmt --check` PASS. **Social Café: FAIL, a defect found, not fixed.**
`table-2.2` is now cut (D-s6-2), so the scene moved to the street bench (`street-bench-north.2`). Two observer seats
failed first: wanderer's straight walk out of the café (S33-i's `--slice-observe`) is stopped by the window stools
(`stopped short … by a wall or a solid`, four times), and carol's apartments are not a drawn place; ivan starts on
the street (`--observe-here`). Then the 3D client drew the sitter (look vera-lindgren) **`CUT` "on a 0.448 m seat the
clips bend the hip to 138.7 deg"**, so no `SAT` and the run timed out. The same body at the same bench animates in the
seat probe (`cover_social-cafe.log`: `street-bench-north.1 with vera-lindgren` played, not cut) and in C3 (0.4475 m:
hip flexion ≤ 117.7°). So the runtime measure of `Human.seat_flexion` depends on where the figure was first measured:
`SliceFigures._premeasure` measures a look where the figure first appears (here the café's door on the street) and the
look's cache keeps it. **Exact next step:** trace `_measure_seat_flexion` in that run (floor and IK state at the
premeasure position), and measure on the seat's own floor or a flat reference instead; then re-run this scene.

**Commits this session:** `ebb08e78` (the stool rest, the cross-fade-weighted step, the sit-gates write guard and reach
precision, records), `5db6529d` (D-s6-2: the slide rule), `584689f4` (bench rows clear of their sitters, the probe's
near camera, the observer test's street scene, the notice), and this ledger. Remote CI: not consulted.

**Not done this session (budget), exact next steps.** (1) The Social Café AC-34f-1 defect above (the premeasure's
position). (2) C5, the player, by §5.5: a pickable box per depicted point in `SliceSeating` (meta `sit_point`, the
targeting layer `SliceTargeting` reads) and the kind `"sit_point"` in `SliceLink.aim()`; E (`_unhandled_input`, today
`ask_words_facing`) → a person: talk; a sit point: `MineWorldSitChain.choose` (S34-e's chain; `walk` answers through
`SliceIntents.walk_to`, `walk_ended` on arrival); seated: `chain.leave`; the first movement key while disclosed seated
(`player.gd _physics_process`) sends `chain.leave` once and the body waits for the observation; the observer's own
`posture-state` drives the player's `Human.sit_on` at `SliceSeating.pose_of`'s pelvis with correction (`ARC-50`)
suspended while seated; HUD catalog keys for the refusals; X-34f-3 (draw seated on the press) red. (3) C8 from a real
C5 run (`request-3d-sit.json`), with a 2D frame and comparison case (S34-e left none on main), `cargo test -p
mineworld-cli --test ac13_semantic_parity`. (4) C9 docs. (5) The operator's D-s6-1 ruling, then item 4 into CI.

**2026-11-30 (session 8), the Social Café C4 defect: a seat measured on the pavement.** Owner: Claude (Opus 5.5),
continuing on `dc6e8f9c`. Run logs and scripts: `mineworld-worktrees/_scratch/s34f/s8/`.

```text
Previous assumption:
  The client's runtime cut (`Human.seat_flexion`, read by `SliceFigures.seat`) and the seat gate (`tools/sit_gates.gd`,
  C3) measure a body on a seat the same way: both call `Human.premeasure`.
Audit evidence:
  Same call, different surroundings. The gate measures on a level `LAYER_WORLD` slab at y = 0 with no camera. The
  client measures a look with a hidden copy standing where the figure first appeared (`SliceFigures._premeasure`),
  and `FootGrounding` grounds that copy's feet on whatever its rays meet there, and stands down beyond
  `ik_distance_m` of the camera. In the C4 run the sitter appeared at the Flats' door on the High Street's pavement,
  0.14 m above the carriageway its node stands on (`SliceFarFieldView.PAVEMENT_M`), so the IK raised the seated feet
  by 0.14 m: the seat measured as a 0.31 m one. `flex_diag.gd` (the reference body as the figures build it, 1.72 m,
  on the street bench's 0.4475 m): level floor 116.5 deg; the whole floor +0.14 m 138.6 deg (the run's 138.7); one
  foot on it 136.5; one foot 0.14 m lower 112.7; camera 25 m away (IK off) 102.1 (and not cached for the look).
  Not the take, not the set (chair in every case), not the fit, not the frame rate (116.5 with and without
  `--fixed-fps 30`), not the cross-fade. Residual, separate: the gate builds the reference body at
  `Human.CANONICAL_HEIGHT` (1.767 m, 117.7 deg) where the client builds it at 1.72 m (116.5 deg); the gate is the
  stricter of the two; recorded, not changed (its records are C3's).
Corrected understanding:
  A body's measurement of a seat must be a function of the body and the seat only.
Implementation consequence:
  `FootGrounding.reference_floor`: while `Human` measures itself hidden (`_measure_seat_grounded`,
  `_measure_seat_flexion`, through `Human._reference_floor`), the ground under both feet is the floor node's own
  level plane (y = 0) and the IK acts at any camera distance -- the gate's surroundings. The measurements are then
  cached unconditionally (the "kept only where the feet stood on a drawn floor" rule and `_flex_here` are gone: the
  case they guarded cannot occur). The drawing of a seated body is unchanged (it still grounds on the drawn floor).
Validation consequence:
  `clients/3d-spike/scripts/checks/seat_measure_check.gd`, run by `client_sit_checks.rs`
  (`the_3d_client_measures_a_seat_the_same_wherever_the_body_stands`): the reference body measured on the Social Café
  and Lakeside depiction heights in the gate's surroundings and on a pavement (`PAVEMENT_M`), with one foot on it,
  with no floor and beyond `ik_distance_m`; reach and grounded hips-over-seat within 0.5 mm, flexion within 0.1 deg
  (the gate's recorded precision), or `[FAIL]` naming the surroundings, seat and quantity.
```

Results (local, through `with-slot.sh`): `seat_measure_check` **PASS** (5 heights, 4 surroundings). Mutation
(`Human._reference_floor` a no-op): **RED**, 32 disagreements, e.g. "pavement, seat 0.4475 m: hip flexion 138.6241
where the gate's surroundings give 116.5358" (the defect's number), reverted, PASS again. `client_sit_checks` through
cargo: the new case **PASS**; `the_shared_pose_keeps_legacy_outputs_and_validates_vectors` **FAIL**, pre-existing and
not this change: S34-e's `tools/cli/tests/fixtures/seat-surfaces.json` pins the SHA-256 of its measurement sources, and
on `origin/main` itself the world files (`worlds/*/places/cafe.yaml`, ARC-363's `fe41c84c`, and Lakeside's) and
`contact.json` no longer match it; this branch adds `furnishings.gd` and `station/pieces.gd` (session 7) to that list.
Regenerating S34-B's measured fixture is S34-e's generator's work, not done here (reported to the coordinator).
**C4, AC-34f-1 (`client_3d_sit_observer.rs`, both scenes): PASS** -- Social Café `street-bench-north.2`: `SIT_DOWN`,
`SAT`, `STAND_UP`, `STOOD` for the sitter in order, no `CUT`; Lakeside `pier-bench.2` the same; `cargo fmt --check`
PASS. AC-34f-1: **PASS on both worlds** again. Commits: `26d82bb0` (fix and check), `4a7bb03a` (ledger), pushed.

**Session 8, C5 (the player) and C9 (docs).**

Implementation as §10 C5 lists. Decisions and bounded deviations (none touches the server, a contract, a System or
`clients/shared/sitting/`):

- **The 3D client had no follower for a server walk** (premise of §5.5 "the body follows the server's walk exactly as
  it does for any `walk-to`": the 3D player never sent `walk-to`; only probes did, walking the waypoints themselves,
  which ends the server's walk). The far seat is therefore paced as the 2D walker paces it (`ADOPTION.md` §4.2: one
  `walk-step` per wall second while the observer's own `walking` is disclosed; `UNSEEN_PATIENCE_MS` 5 s, the SDK
  pacer's), the link sending no `move` while it lasts, the body drawn by the correction rule where each observation
  puts it; on the record's end, `chain.walk_ended(obs, true)` sends the newest offer once.
- **The pick volume** sits on a new layer, `Build.LAYER_TARGET` (128), which only the targeting ray masks (on
  `LAYER_OBJECTS` the player's body would collide with it). It spans the seat and the floor in front of it, from the
  pelvis to the point's `at`, a person wide (`Player.CAPSULE_RADIUS`), from the floor to a person's width above the
  seat: E on the front of a taken seat meets the seat, not the sitter's capsule. Sizes are the depiction's and the
  person's; no rule.
- **The player's own body** uses the figures' rules unchanged: the same pose (`SliceSeating.pose_of`), the same
  slide and `cut` (`slide_of`, `Human.seat_cut`), animated only when the player was seen standing before (a player
  first seen seated is drawn seated at once). While seated or rising the controller is `held` (no stride, jump or
  gait; the first-person eye at the `Head` bone, `CameraRig.eye_height`), the link reports no `move` and the
  correction rule is not consulted; on `STOOD` the body is put where the world holds it (`adopt_server_position`, the
  first view's path). E while seated and the first movement key both send the offered `stand` once.
- **Refusals in the player's language:** `_offer_answered` words a rejection by `reason.<action>.<code>` where the
  catalog has one, else `reason.<code>`; two keys (`reason.sit.target_unavailable` "that seat is taken",
  `reason.sit.too_far_away`), en and zh_Hans, `messages.pot` by its template's rule.
- **Size:** `slice_link.gd` grows by ~35 lines to ~1 020 (existing debt past the 800-line warning); the seat logic
  lives in its own file (`player_seat.gd`, ~280 lines) so the link only routes to it.

Validation (local, through `with-slot.sh`): `ci_gdparse` PASS (160 scripts). `client_3d_sit_player.rs`, the real 3D
client (`--slice-sit-play`, `slice_probe_sit.gd`) against a real server with a real 2D client sitting on the taken
seat, **PASS on Social Café and on Market Town** (`c5b.log`), each world: taken `street-bench-north.2` -- sent
exactly `[sit]`, answered `rejected target_unavailable`, HUD "Sit down: the world said no — that seat is taken",
never drawn seated; near `street-bench-north.3` -- sent `[sit, stand]`, drawn seated only in the frame the
observation disclosed it, `SAT` at the clip's end on the chair set, first-person eye 1.660 → 1.152 m at the head bone
(1.152 m, within 0.5 mm), the movement key moved the body 0.000 m before the world stood it up, `STOOD`; far
`street-bench-south.1` -- `walk-to`, 12 `walk-step`s, `sit`, then E: `stand`. The server's save: the 3D player's
`sat-down` exactly `[north.3, south.1]` and two `stood-up`. X-34f-3 (draw seated on the press): **RED**, "FAIL taken
street-bench-north.2: drawn SEATED on a seat the world refused" (the first form of the probe checked only after a
second and missed it, since the next observation stood the body again; strengthened to watch every frame), reverted.
First runs found two probe defects, fixed: it stood two body widths off (server `too_far_away`, 750 mm reach), so the
chain walked first; it took the last answer instead of the `sit`'s. Final run (`c5final.log`, both worlds) **PASS**
as above. Then `client_text` (AC-SET-3) **FAIL** on `player_seat.gd`'s log helper `_say(` (a UI sink name, the
literal " CUT"), and clippy **FAIL** (`manual_contains` in the new test): the helper renamed `_log_line` (it prints;
it shows nothing) and `contains` used. After: `client_text` **PASS** (6), `cargo clippy -p mineworld-cli --tests -D
warnings` **PASS**, `cargo fmt --check` PASS, `ci_gdparse` PASS (160). The rename is an identifier only; the C5 run
was not repeated after it.

**C8 not done (budget), exact next step.** S34-e left no 2D sit frame on main. (1) Add `--sit-record=<file>` to
`slice_probe_sit.gd` (write `[{flavour: "3d", request, token}]` for the `sit` request, the form of
`clients/protocol/evidence/request-3d.json`) and a case that crosses into the café (`_cross(link, <the café place>)`)
and does the near case on `window-stools.1` (a `cut` seat: the frame is the same); run it as seat `visitor` on a fresh
Social Café server and commit `request-3d-sit.json` and the transcript. (2) The 2D frame from the 2D harness
(`--drive=steps`, `click_sit window-stools.1`, seat `visitor`, fresh server, its `REQUEST` line) as
`request-2d-sit.json`. (3) A case in `ac13_semantic_parity.rs` comparing the two by `semantic_core`/`differing_fields`
(permitting only `actor_location`, as the talk case does). (4) `cargo test -p mineworld-cli --test ac13_semantic_parity`
through `with-slot.sh`.

**Not changed, reported:** `client_sit_checks`'s S34-B pose case fails on `origin/main` already (fixture hashes of
world files and `contact.json`); this branch adds `furnishings.gd` and `station/pieces.gd` to that list. The C5 test
and the C4 test are `#[ignore]`d Godot targets not yet listed in `scripts/ci_godot.py` (as C4's was not); listing them
is the coordinator's CI call.

**2026-11-30 (session 9), merge of main, C8, CI wiring, the seat fixture; READY except D-s6-1.** Owner: Claude (Opus
5.5), continuing on `986f9542`. Logs: `mineworld-worktrees/_scratch/s34f/s9/`.

- **Merge of `origin/main` @ `37b9c4bd`** (`e429a470`; the coordinator's instruction: merge, never rebase). Two
  conflicts. `ARC-147`: both dated notes kept, main's first. **`DEP-165`: main took the id** (psutil, CI lane). This
  PR's CMU record is renumbered **`DEP-166`** and every reference this branch owns follows (`DEP-8`'s amendment,
  `DEP-146`, `LICENSE.cmu-mocap.txt`, `ASSETS.md`, `human.gd`, `clip_from_bvh.py`, both clip specs' `about` text, which
  the converter does not read, so the GLBs are unchanged, `HUMANOID_PROFILE.md`, `PIPELINE.md`, this file). Main's
  `DEP-165` references are untouched. `check_decision_ids.py --write-index`: 275 ids, all distinct. Earlier entries
  of this ledger that say `DEP-165` for the CMU record now read `DEP-166`: the same record.
- **The S34-B seat fixture (`tools/cli/tests/fixtures/seat-surfaces.json`).** Session 8 reported 10 stale source pins.
  The cause was that the branch predated #638, which re-pinned main's eight. After the merge, 2 of 23 are stale, and
  both are files this branch changes: `slice/furnishings.gd` (it hands each bench row its disclosed sitters) and
  `station/pieces.gd` (it places a bench row's standards and armrests clear of their measured zones). The diff
  leaves the slats, the back and their heights as they were, so no seat moved. Both pins were refreshed by hand,
  as #638 refreshed main's (`71524b60`; S34-e ships no regeneration tool for the pins), in `161d18f1`.
  `client_sit_checks` (all four, ignored included): **PASS** (134.6 s), the S34-B pose case included.
- **C8, AC-S34-8 / AC-34f-5.** `client_3d_sit_player.rs` `both_clients_ask_for_the_same_seat` serves Social Café twice,
  fresh, the way the sitting tests serve it. On the first, the real 2D client (seat `visitor`) runs `click_sit
  window-stools.1` and sends `walk-to`, three `walk-step`s and `sit` (S34-e's chain on `too_far_away`). On the
  second, the real 3D client (seat `visitor`, `--slice-sit-play --sit-near=window-stools.1`) walks up to the seat,
  looks at it and presses E, and sends `sit` with its position. The seat is `cut` for that body
  (`SEATED window-stools.1 CUT`); the frame is the same. Each run sent one `sit` naming the point. Their
  `semantic_core` values are equal, and `differing_fields` is `[ActorLocation]` only. The test writes
  `request-{2d,3d}-sit.json` and `transcript-{2d,3d}-sit.log` into `clients/protocol/evidence/` with
  `S34F_RECORD_EVIDENCE` (evidence README updated). `ac13_semantic_parity.rs` gains
  `a_click_and_an_e_on_a_seat_submit_the_same_sit` over those files: **PASS**. With `target: "10"` planted in the 3D
  frame it is **RED** ("actor, action type, target and payload"); restored. The first recording run found a probe
  defect, not a client one: on a `cut` seat the near case counted the frame whose observation stood the player as
  movement before standing (0.467 m, the seat's depth, because `adopt_server_position` puts the body back at the
  point in that frame). The probe now stops measuring in that frame (`c512b0f6`).
- **CI wiring** (`f7c516c9`). `scripts/ci_godot.py` `GODOT_TESTS` gains `client_3d_sit_observer` (AC-34f-1) and
  `client_3d_sit_player` (AC-34f-2/3, AC-S34-8). Both are run by the clients layer (`ci_layer.py --list clients`:
  `ci_godot.py tests`) and sharded by weight. Local weights are 103 s and 199 s; `client_sit_checks` goes 15 → 135 s,
  since `seat_measure_check` already runs inside it, so that check was always in a listed target. `--self-test`: PASS.
  §9's other scripted runs (`--sit-points` items 1-3 and 5) were already in `ci_layer.py`. Item 4 stays out of CI
  until D-s6-1 is ruled.
- **Local results, session 9** (through `with-slot.sh`; code as committed): `client_3d_sit_player` (3, ignored
  included) **PASS** (199 s); `client_3d_sit_observer` (5) **PASS** (103 s); `ac13_semantic_parity` **PASS**;
  `client_sit_checks` **PASS**; `ci_gdparse clients/3d-spike` **PASS** (161 scripts); `cargo clippy -p mineworld-cli
  --tests -D warnings` **PASS**; `cargo fmt --check` **PASS**; `check_doc_headings.py` PASS. Remote CI: not consulted.
  No server, contract, System or `clients/shared/sitting/` change (`git diff origin/main --stat` over `systems/`,
  `contracts/`, `kernel/`, `server/`, `clients/shared/sitting/`: empty).

**READY FOR REVIEW except D-s6-1** (summary at session 9's head).

| AC | Evidence | Status |
| --- | --- | --- |
| AC-34f-1 other people sit and stand | `client_3d_sit_observer`: Social Café street bench and Lakeside pier, `SIT_DOWN`/`SAT`/`STAND_UP`/`STOOD` in order (sessions 8, 9) | PASS |
| AC-34f-2 the player sits by E, stands by moving | `client_3d_sit_player`, Social Café and Market Town: drawn seated only once disclosed, eye at the head bone, 0.000 m moved before standing (sessions 8, 9) | PASS |
| AC-34f-3 taken seat and far seat | same runs: one `sit`, `rejected target_unavailable` shown; far seat `walk-to` then `sit` | PASS |
| AC-34f-4 `--seat` gate | items 1-3 and 5 plus the seated-feet row PASS on Social Café, Market Town and Lakeside, all in CI. The depiction tool is tested on a seeded moved-bench variant (C6). Item 4 (no clipping over the played clips) is built but not in CI. **Generated variant (session 10):** `sit_point_variant.py` seeds 1 and 2 of Market Town, items 1-3 and 5 PASS (345 rows each); X-S34-6 on the variant RED | PASS for items 1-3 and 5, the generated variant included (re-run session 11: PASS); **item 4: FAIL** — session 11 fixed the chest and standard classes and found the calves class was a gate defect; residual front-edge calves (hana-sato, hugo-marchetti) and end-of-`StandUp` pops wait for the coordinator's ruling; Social Café's, Lakeside's and the variant's item 4 re-runs INCONCLUSIVE (undrawn display) (§15 session 11). **Session 12:** items 1-3, 5 re-run under §5.2's set rule (§15 session 12); item 4 **FAIL** on Market Town (a standard's leg at the end of `StandUp`, hugo-marchetti's front edge), the other worlds' item 4 not re-run; not in CI. **Known AC-34f-4 gap (coordinator decision (a), 2026-12-01):** the generated variant cannot move the street benches until S34-f3 (`pr-s34f3-street-benches-furnishings.md`, DRAFT); it moves the café's seat groups only |
| AC-34f-5 (AC-S34-8) | `ac13_semantic_parity` over the two real frames (session 9) | PASS |
| AC-34f-6 joint limits | 22 bodies 20 pass / 24 cut / 0 miss; sweeps 1-5 PASS; CC-13 in CI (session 7). Session 12: 19 / 25 / 0 (hana-sato cut at 0.45 m), sweeps 1-5 PASS, re-recorded | PASS |
| AC-34f-7 VIS-POSTURE | operator test list, `docs/ACCEPTANCE.md` §7 | the operator's hand check (milestone) |
| AC-34f-8 provenance | sit GLBs, sidecars and `stand_lib.glb` rebuilt byte-equal; no `_sit_clip` | PASS |

Open: the C1, C2, C3, C5, C7 and C9 Review items are self-reviewed; independent red-team review is pending, and the
coordinator arranges it. A milestone CI run on the exact head is the coordinator's (lane brief rule 11).

**Known limitations.**
- Café chairs and `table-2.2` are `cut` (placed in one frame) until S34-f2.
- Bodies whose clips would bend the hip past 120°, and bodies that reach the floor from neither take, are `cut` on
  those seats. **Short bodies cut on low seats** (session 12, decision 2): a 0.45 m seat takes the chair set
  (§5.2's rule, restored), and elin-berg, greta-novak and hana-sato do not reach the floor from it.
- The server still offers `cut` seats (S34-g).
- On a 0.45 m bench a short body on the stool take perches with its chin up. That is the take's own posture.
- The no-clipping gate's remaining findings (calves on the seat's front edge, the chest on the backrest, feet on end
  standards) are D-s6-1's classes.

**Follow-ups.**
- S34-f2: chair motion (pull out, sit, tuck in) with its own contact gate.
- S34-g: the server offers only seats the client can draw animated, or says why.
- (Done in session 12, decision 2: §5.2's set rule restored; short bodies are cut on low seats.)
- S34-f3 (proposed, session 12, decision 5): the street benches as world furnishings, so the drawn bench follows the
  world and the generated variant can move it.
- The stool take's chin-up.
- S34-c3: sit points in the station halls.
- After D-s6-1: item 4 into CI.

**2026-11-30 (session 10): the generated variant (AC-34f-4), the D-s6-1 ruling, and the red-team review's nits.**
Owner: Claude (Opus 5.5), continuing on `7fe918eb`. Logs and one-off scripts: `mineworld-worktrees/_scratch/s34f/s10/`.

- **The generated variant (AC-34f-4's last row, items 1-3 and 5).** No generator existed (searched for a variant,
  a seeded world copier and `--variant`; only C6's synthetic test benches and `scripts/far_field_variant.py`, which
  is for far fields). New: `tools/presentation/sit_point_variant.py <world> <seed> <out>`. It writes a scratch copy
  outside the repository (it refuses a path inside): `worlds/<world>` and the 3D pack. Every furnished seat group is
  moved with its sit points by one translation drawn by `random.Random(seed)`: a table and its chairs (`ARC-332`
  group), or a stool. A sit point belongs to the furnishing whose solid is nearest. The translation is drawn uniformly
  from those that keep the group on the floor, and a draw is kept only if the world's load rules hold: no overlap with
  another solid, and every standing point (sit points, doorway points, the people placed there) 260 mm from every
  solid and from the walls (S34-b's rule as the place files state it). The furnishing lines, solids and sit points
  move together, through world data only. The depiction rows C6's tool writes (`prop: ""`) are removed and written
  again by C6's tool on the copy (`sit_point_depictions.py` gains `--root DIR`). S34-e's rows are drawing anchors
  relative to their point, so a translated seat keeps its row. **What does not move: the street benches.** They are
  baked into `social-cafe-street.glb` from the constant table in `streetscape.gd` (C6, decision 4), not drawn from
  world data. A world-data move would leave the drawn bench behind, so the generator leaves them. Their rows come back
  byte-equal to the committed ones, which the test checks. Moving them would need a seeded re-export of the street art.
  That is outside this narrow task; it is recorded here as the variant's limit.
  The test (`tools/presentation/test_sit_point_variant.py`, 3 PASS under `python3 -I`) checks: one translation per
  group, with its points and furnishing lines; the load rules after the move; same seed, same copy, and another seed
  gives another; and the real Market Town copy's C6 rows equal the repository's. ruff (`check`, `format --check`)
  PASS. Like the C6 tests, it is not wired into a CI layer.
  Moves. **Seed 1:** `seating.back` (+1861, −3881) mm, `seating.east` (−2417, −553), `seating.north` (−797, +1117),
  `stool.1` (+2121, +399), `stool.2` (−3570, +1855), `stool.3` (+1202, +2737). **Seed 2:** `seating.back` (+1445,
  −4415), `seating.east` (−1063, −198), `seating.north` (−3207, +869), `stool.1` (+1007, +6773), `stool.2` (−1744,
  +7263), `stool.3` (+916, +3118). The server loaded both copies (48 entities, its load rules held).
  Run: `run-seat.sh` hosts the copy with `target/debug/mineworld server` (as the launcher does: `--agent alice`, port
  0, only its own PID stopped). Then `ci_godot.py slice --limit 2400 --server=… --invite=… --world-key=market-town
  --presentation=<copy>/presentation/mineworld-default/3D --sit-points` runs through `with-slot.sh`. The client draws
  the moved furnishings from the disclosure and the rows from the copy's pack. **Seed 1: PASS, 345 rows**, 0
  failures, 0 places skipped, 93 seated-feet rows `CUT` by reach (509 s). **Seed 2: PASS, 345 rows**, the same counts
  (512 s). **X-S34-6 on the variant** (`mutate_x_s34_6.py`: seed 1's copy, `window-stools.1`'s anchor 0.20 m further
  along its displacement, on the moved stool; run with `--slice-seat-points=window-stools`): **RED**, "FAIL:
  window-stools.1: the pelvis is not over the drawn seat with margin: +100 mm along the facing meets no seat". The
  mutated copy was a separate copy, so the unmutated seed-1 run above is the revert. Item 4 is not run on the variant
  (D-s6-1, below), and the variant is not in CI.
- **D-s6-1 ruled, 2026-11-30.** The operator's words, verbatim: "全都同意" (approved as proposed). The coordinator
  confirmed the **strict reading** the same day (recorded as §5.7 item 4's amendment). The seat's front edge and the
  backrest are named allowed contact surfaces, but still bound by `item.overlap.parts` (2 mm). Only the
  classification changes: a graze there is seat contact, not a hit on other furniture. So the calves (17–22.5 mm into
  the front edge in `StandUp`), the chest (12.5 mm into the backrest) and the knees on end standards (25 mm) still
  fail. They are to be fixed: the backrest's setback or recline from a measured seated chest zone (the way standards
  and armrests come from the hand and foot zones), the end standards from the knee zone, and the calves through the
  fit (amended I-34f-7), or by a derived `cut` where no take clears. A bound is never widened. **Status: not done
  this session** (budget: the variant and the review's nits came first; see the next steps).
- **Red-team review (`_reviews/608-20261130.md`, PASS-WITH-NITS), its three findings.**
  1. **The cut rule was in two places (MEDIUM).** `scripts/check_cast.py` now imports `ROM_DEG` and `is_cut` from
     `mwcast/sit_gates.py` (stdlib only). A new `tools/character_pipeline/tests/test_sit_gates_cut.py` pins both
     directions and that check_cast's names are the same objects. Mutants planted in `is_cut` (`mutate_is_cut.py`):
     **always-true RED** (pytest "assert not True" on an inside-the-range cut; check_cast `--self-test` "a seat cut
     by reach should pass only…"). **Always-false RED** (pytest "assert False"; the self-test the same). Both
     restored (no diff). While there: `mwcast/sit_gates.py` had 18 ruff E501 and 3 pyright errors that this branch
     introduced. They are fixed with no behaviour change: the recorded `about` text is byte-equal (same md5 of the
     joined string). After: the pipeline's ruff, `ruff format --check` and pyright (`mwcast`, `tests`, `cast.py`)
     PASS; pytest `tools/character_pipeline/tests` **253 passed**; check_cast `--self-test` 51 PASS; check_cast
     PASS.
  2. **NOTICE (MEDIUM).** A third exception paragraph names `sit_chair_lib.glb`, `sit_stool_lib.glb` and their
     sidecars. It gives CMU's acknowledgement and terms, says the MIT licence does not cover them, and points to
     `clients/3d-spike/assets/characters/LICENSE.cmu-mocap.txt`, DEP-8 and DEP-166.
  3. **Size: `human.gd`.** The seat logic is now `clients/3d-spike/scripts/human_seat.gd` (`class_name HumanSeat`,
     `RefCounted`). `Human` owns one (`var seat := HumanSeat.new(self)`) and keeps one-line delegators for its public
     seat calls (`sit`, `sit_on`, `stand`, `seat_*`, `premeasure`, `seats_measured`, `is_sitting`, `is_settling`), as
     `foot_grounding.gd` and `joint_angles.gd` are done. The move was mechanical (`split_human.py`): the same
     declarations, with references to the body rewritten through `h.` and `Human.`. The only hand edit renames a loop
     variable `h` to `height` in two loops that shadowed the body. The tree building, the clip library, `SIT_SETS`,
     `sit_data` and `_play` stay in `Human`. Callers that reached into the private seat state follow it:
     `sit_gates.gd`, `sit_frames.gd`, `seat_measure_check.gd`, `foot_grounding.gd`'s two comments. The pose sheet's
     copied-file list gains `human_seat.gd`.
     **Sizes (lines, `origin/main` → now):** `human.gd` 831 → 1510 (session 9) → **897**; `human_seat.gd` **693**;
     `check_cast.py` 849 → 1087; `slice_probe_seat.gd` 203 → 599; `tools/sit_gates.gd` 543 (new); `mwcast/sit_gates.py`
     538 (new); `clip_contact.gd` 437 (new); `player_seat.gd` 291 (new); `station/pieces.gd` 284 → 390;
     `slice/figures.gd` 301 → 398; `slice_link.gd` 983 → 1024 (existing debt, +41); `foot_grounding.gd` 432 → 507.
     Checked for a natural split, none taken. `check_cast.py`'s growth is CC-13, one rule set in a script whose every
     rule set lives in the one file; splitting out only CC-13 would break that pattern (existing-file debt growth,
     recorded). `slice_probe_seat.gd`, both `sit_gates` files and `clip_contact.gd` are each one cohesive probe or
     gate, under 600 lines.
     **No behaviour change, shown on the moved code** (through `with-slot.sh`): `ci_gdparse clients/3d-spike`
     **PASS (162 scripts)**; `--sit-points` on Social Café **PASS, 345 rows** (503 s); C4 `client_3d_sit_observer`
     **5 passed**; C5 `client_3d_sit_player` **3 passed**; `client_sit_checks` **4 passed** (ignored included, the S34-B pose case and `seat_measure_check` among them); the 22-body sit gate
     (`cast.py sit-gates --zones --write --out …`) **PASS, 22 bodies, 20 pass / 24 cut / 0 miss**, the committed
     verdicts exactly. The re-recorded numbers differ from the committed records only by the real-time sampling's
     jitter (`compare_records.py --values`): every recorded extreme within 0.9 mm (`leg_forward_mm`), angles within
     0.1°, reaches within 0.05 mm, the zones within 0.4 mm. Only the frame index of an extreme moves. The committed
     records are therefore kept, not re-committed. `check_cast.py` PASS on them. The pose-sheet's pytest
     (`test_pose_sheet.py`, copied files) is in the 253 passed above.
- Remote CI: not consulted. No server, contract, System or `clients/shared/sitting/` change.

**Exact next steps (D-s6-1 fixes, in order).** (1) The allowed-surface classification in `clip_contact.gd`. A finding
whose nearest drawn triangle is the seat's own (the owner of the face under the pelvis), ahead of the pelvis within
G-13's band of the seat top, is named "the seat's front edge". One behind the pelvis and above that band is named "the
backrest". No depth changes. (2) A seated chest zone in `tools/sit_gates.gd` `--zones` (spine and chest vertices
behind the pelvis point, per seat height and band, over `SitDown` and `SitIdle`), recorded in `sit_zones.json` (22
bodies). Then `StationPieces.bench_row` places the back behind it, or reclines it; the street art is re-exported; the
furnished benches follow at runtime. (3) A knee zone, the same way, for `bench_layout`'s end standards. (4) The calves
in `StandUp`: measure the front-edge clearance per body over the fit (pelvis height, feet stepped back along the floor
before rising); where no take clears, `cut` by that measured rule. (5) Item 4 on the three worlds, then the
`--sit-points` lines in `ci_layer.py` with `--slice-seat-clips`; X-34f-2 red, reverted; item 4 on the variant
(`run-seat.sh <copy> <logs> --slice-seat-clips=groups`).

**2026-11-30 (session 11): D-s6-1's classes — classification, a gate defect, the back and the standards from the played
zones; residual calves escalated.** Owner: Claude (Opus 5.5), continuing on `dae88448`. Logs and one-off scripts:
`mineworld-worktrees/_scratch/s34f/s11/`.

- **(1) Classification (§5.7 item 4, D-s6-1 strict reading), `fa499924`.** `SliceClipContact.seat_surface` names a
  finding's nearest drawn point from the seat as drawn: "the seat's front edge" ahead of the pelvis point (along the
  body's facing) within G-13's band (`SEAT_MM`) of the seat top; "the backrest" behind the pelvis point and above that
  band; anything else is other furniture. A graze on either within `item.overlap.parts` counts as seat contact (the
  probe's pass line prints `front edge n, backrest n`); deeper still fails, named "inside the seat's front edge, <mesh>"
  or "inside the backrest, <mesh>". No furnishing, key or part name is read; no bound changed (`_depth` became
  `_nearest`, which also returns the point).
- **A gate defect behind the "calves into the front edge" class, `fa499924`.** A trace (`trace_bruno.log`, scratch
  instrumentation, reverted) showed the class at the frame after `StandUp`: the state machine is in `move`, the hips
  0.000 m from the pelvis point, the feet 0.076 m behind it. At the end of `StandUp` the body comes back onto its node
  and the drawer moves the node by the settled offset in the same call (`SliceFigures._on_settled`; the player's
  `adopt_server_position`), so no such frame is drawn; the gate did not move the node, so it judged a body standing at
  the pelvis point with its shins through the seat slab. That is why every finding of the class was exactly half a
  slab's thickness deep (17.5 mm in the 35 mm bench-row slat, 22.4 mm in the tree benches' 45 mm) on the last one or
  two frames. The gate now moves the node as the drawer does. The same frame was in `sit_gates.gd --zones`; the zones
  are now measured only while the body is seated (`Human.is_sitting()`).
- **(2) The back from the seated trunk zone, (3) the end standards from the played legs' zone, `b264c485`.**
  `sit_gates.gd --zones` gains the trunk (hips, spine, chest, shoulders, neck): per 50 mm band of height over the seat,
  the farthest vertex behind the pelvis point (`trunk_bins`). `mwcast/sit_gates.py` writes, over every frame of
  `SitDown`, `SitIdle` and `StandUp` (the cross-fade's frames, which §5.3 gives to the standing loop and which are drawn
  in front of the seat, left out), `trunk_back_by_height_m` and `leg_played_lateral_by_forward_m` into
  `sit_zones.json`. At 0.45 m: the trunk reaches **0.3231 m** behind the pelvis point at 0.25-0.30 m over the seat
  (vera-lindgren, `SitIdle`); the played legs reach **0.4278 m** to the side at 0.05 m forward of it (hana-sato, stool
  `SitDown`), 0.258 m at 0.00 m. `StationPieces.bench_layout` then gives `setback` (`bench_back_setback`: over the
  slats' heights, the most the trunk passes a slat's face, the faces being the piece's own geometry for a pelvis over the
  seat's middle, where the depiction tool puts it) = **0.0836 m**, and per standard where its leg ends
  (`bench_leg_front`: forward over every band where the played legs stay within the standard's room, its gap to the
  nearest sitter less half its width) = **0.05 m** forward of the seat's middle for the street bench's end standards
  (room 0.285 m); a standard left no room anywhere is `legless` and the street export's SCALE row refuses it.
  `bench_row` takes both (named back constants replace the inline ones; values unchanged). The street art was
  re-exported (`export.log`: back set back 0.0836 m, legs end 0.05 m, legless []; only `social-cafe-street.glb`
  changed); the furnished bench rows (Lakeside's station benches) follow at runtime. The S34-B fixture's
  `station/pieces.gd` pin refreshed (`0bbd1ed4`; slats and seat heights unchanged).
- **The 22-body gate** (`cast.py sit-gates --zones --write`, re-recorded): **PASS, 20 pass / 24 cut / 0 miss**;
  `check_cast.py` PASS, `--self-test` PASS (51); pytest `tools/character_pipeline/tests` **253 passed**; ruff, ruff
  format and pyright on `mwcast/sit_gates.py` PASS.
- **`--sit-points` items 1-5 on the three worlds** (`--slice-seat-clips=groups`, through `with-slot.sh`, code at
  `b264c485`). **A second gate defect found reading these runs:** many passing runs judged only 1-49 samples of ~160.
  The machine's display was off from 15:59:59 to 16:22:35 (`pmset -g log`) and the windows did not draw again after it
  (a second attempt at 16:59, display on, drew 1 of 805 frames: the session is locked or the window covered). A window
  that does not draw keeps running its scripts, so the clips played, the clock advanced, and the gate, which records a
  pose per drawn frame, judged one pose and passed. Fixed in `08dba165`: every processed frame of the play must have
  been drawn (one frame per clip boundary either way), else the run fails as "unmeasured, not a pass". So only runs
  with full sampling (≥ 100 samples; the drawn runs have 149-167) are evidence:

| World | Items 1-3, 5 | Item 4: fully sampled runs pass / fail; undersampled (INCONCLUSIVE) | Item 4, session 7 |
| --- | --- | --- | --- |
| Social Café | **PASS**, 345 rows, 0 failures | **28 / 2**; 16 undersampled (vera-lindgren and wes-calloway among them) | 27 / 19 |
| Market Town | **PASS**, 345 rows, 0 failures | **43 / 3**; 0 undersampled (vera-lindgren and wes-calloway on every street-bench point, 157-166 samples) | 29 / 17 |
| Lakeside | **PASS**, 667 rows, 0 failures | **33 / 4**; 107 undersampled (the wall and platform benches all) | 99 / 45 |

  Items 1-3 and 5 do not depend on the drawn frames (rays and the seated rest pose, after `seat_settled_pose`). The
  re-runs of Social Café and Lakeside, and the variant, could not be drawn this session (`cover2_social-cafe.log`:
  "1 of 805 played frames were drawn ... unmeasured"); stopped to free the slot.

- **Each class, before → after.**
  - **(a) Chest into the backrest:** 12.5 mm (vera-lindgren, wes-calloway; every bench row with a back: the street
    benches and Lakeside's wall and platform benches) → **0 findings on the street benches** (Market Town, fully
    sampled, all eight vera/wes runs); Lakeside's station benches: INCONCLUSIVE (undersampled; same piece, runtime).
  - **(b) Knees and feet into the end standards:** 25.0 mm (hana-sato: street bench `SitDown` frames 46-47, Lakeside
    `platform-bench-n.1`) → **0 findings on the street benches** (hana fully sampled on both, both worlds; what she
    still meets is the front edge, below); Lakeside `platform-bench-n.1`: INCONCLUSIVE.
  - **(c) Calves into the seat's front edge:** 17.0-22.5 mm on 79 Lakeside findings and both street benches → the gate
    defect above; after it, **residual, all real motion**:
    - hana-sato (stool set, chosen by reach: chair reach 0.44496 m < seat 0.4475 m) on both street benches in both
      worlds: the lower legs through the front of the slab, **17.5 mm**, `SitDown` frames 15-46 and `StandUp`; 3.4 mm on
      Lakeside `tree-bench-north.1`.
    - hugo-marchetti, Market Town `street-bench-south.1` only (not in Social Café's run of the same bench): the seated
      calf on the front edge, **6.3-8.0 mm**, `SitIdle` frames 0-1 and `StandUp` frames 9-12.
    - At the end of `StandUp`: dario-russo **7.8 mm** (`tree-bench-north.1`, frame 50), alba-ferreira **28.9 mm** and
      dario-russo **13.4 mm** into the pier bench (`bench_head`, frames 51 and 53, the shins 0.10 m over the floor). The
      session's trace shows why: fit 4's step along the floor is weighted out over `left / SEAT_XFADE_S` of `StandUp`,
      but Godot starts the at-end transition `SEAT_XFADE_S` before the clip ends, so the weight is still 1.00 on the
      last `StandUp` frame (vera-lindgren: advance 0.1308 m) and the step drops to 0 in one frame when the machine
      enters `move`: the planted feet are pulled back under the seat.
- **Why (c)'s residual is not fixed here (stop and report).** The fit cannot place a foot or a pelvis against the seat's
  front edge: the client knows the seat's height and the depth of the slide, not where the drawn front edge is (it is
  not in the depiction file, S34-e's shared format), and a derived `cut` for hana needs a rule the client can evaluate,
  which today means changing D-s4-1's set-by-reach rule. Proposals, for the coordinator:
  1. **The end-of-`StandUp` pop (bounded, within amended I-34f-7 (d), like session 7's fix (3)):** weight fit 4's step
     out over the `SEAT_XFADE_S` before the transition starts (`clamp((left - SEAT_XFADE_S) / SEAT_XFADE_S, 0, 1)`), so
     it is 0 when the machine enters `move`. Needs C3's 22 bodies and sweeps re-run (session 7 saw the ankle class come
     back when the step left early).
  2. **hana-sato (no take clears; a derived cut):** either (A) the stool set only at or above the two takes' measured
     seat heights' midpoint (§5.2's original set rule) — hana is then cut on 0.45 m seats, placed in one frame; or (B) a
     set whose reach is within `floor.float.planted` (10 mm) of the seat counts as reaching it — hana takes the chair
     set (her feet 2.5 mm over the floor, within that bound). Both change D-s4-1's rule. Recommendation: (A), the
     strict one (no tolerance is read into a cut rule).
  3. **hugo-marchetti's 6-8 mm, intermittent:** re-judge after (1); if it stays, the seat's front edge needs to be
     known to the fit (a depiction field: S34-e's format) or the bench seat's front set from the measured seated calf
     zone (the art; the ruling names the fit for this class).
- **(4) The generated variant and the street benches: not extended, and why.** The street benches' positions are world
  data (the solids and sit points of `places/street.yaml`) that the generator could move, but the drawn bench does not
  follow: it is baked into `social-cafe-street.glb` by `export_place_art.gd` from the constant table `BENCHES` in
  `streetscape.gd` (a copy of the world's rows), and the copy's pack carries that GLB. Moving them needs `streetscape.gd`
  to read the bench rows from a world file (removing the duplicated constant) and the variant to run the Godot place-art
  export into the copy's pack per seed: a change to the place-art pipeline, outside item 4. The variant's copies were
  regenerated on the new street art (seeds 1 and 2, same moves as session 10) and run (`var-1.out`, `var-2.out`):
  items 1-3 and 5 **PASS on both seeds** (345 rows, 0 failures); item 4 **INCONCLUSIVE on both** (46 body runs each;
  42 of seed 1's and all 46 of seed 2's judged 1-49 samples: the display, above). The copies were
  deleted afterwards (`sit_point_variant.py market-town <seed> <out>` remakes them byte-for-byte).
- **X-34f-2: NOT RUN** this session (it needs a drawing window; the mutation script is ready,
  `_scratch/s34f/s11/run_x2.sh`, on `human_seat.gd` now). **Item 4 into CI: NOT ADDED** — it is red on every world on
  the residual (c) findings and on fresh evidence still owed; adding it would make the clients layer red.
- **Sweeps 1-5** (`cast.py sit-gates --sweep N`, code at `b264c485`): **PASS, 0 misses** each (pass/cut 61/5, 59/7,
  56/10, 60/6, 60/6). `ci_gdparse clients/3d-spike`: **PASS (162 scripts)**. `client_sit_checks` (4, ignored
  included, the S34-B pose case with the re-pinned `station/pieces.gd`): **PASS** (128.9 s).
- **(5) The still.** Re-rendered at the same camera, shadows on, vera-lindgren:
  `/Users/yuema137/mineworld-worktrees/_evidence/s34f-bench/after-shadows/social-cafe-street-bench-north.2.png` (and
  `-side.png`), overwritten; contact −1.0 mm, feet +0.0 mm. The back now stands 84 mm further back. Seen in it, not
  new: with no armrest (D-s4-2 (b)) the back has no posts, so it is drawn without visible support; the end standards'
  legs end 0.05 m forward of the seat's middle.
- No server, contract, System or `clients/shared/sitting/` change. Remote CI: not consulted. Commits: `fa499924`,
  `b264c485`, `0bbd1ed4`, `08dba165`, and this entry.

**Exact next steps.** (1) With a display that draws (unlocked, the window uncovered; one windowed Godot at a time):
`_scratch/s34f/s11/run_probe.sh <world> <log> --slice-seat-clips=groups` on Social Café and Lakeside, and the variant
(`sit_point_variant.py market-town 1|2 <out>`, then `with-slot.sh /bin/bash _scratch/s34f/s10/run-seat.sh <out> <logs>
--slice-seat-clips=groups`); the drawn-frames check now refuses an undrawn run. (2) The coordinator's ruling on (c)'s
residual (proposals 1-3 above); then apply, re-run C3 (22 bodies, sweeps 1-5) and item 4. (3) When item 4 is green on a
world: add `--slice-seat-clips=groups` to that world's `--sit-points` line in `scripts/ci_layer.py`; X-34f-2
(`run_x2.sh`) red, reverted.

**2026-11-30 (session "shoulders", WIP — paused on the operator's low battery): seated shoulder shrug, diagnosis.**
Owner: Claude (Opus 5.5), branch `mvp0/pr-s34f-shoulders` from `6bd4c4a8`. Scratch tools and logs:
`mineworld-worktrees/_scratch/s34f/shoulders/` (`shoulder_track.py` BVH forward kinematics, `shoulder_diag.gd` Godot
per-frame measure, `rest_check.gd` imported rests; logs `d2.log`, `d2p10.log`, `rest1.log`).

- [x] **Measure validated on a known pose:** `shoulder_diag.gd --plant-shrug 10` (left clavicle turned 10 deg up after
  every modifier) reads Stand L +10.0 / R -0.0 deg (unplanted 0.0 / 0.0); clavicle elevation = (Shoulder -> UpperArm)
  above the thorax plane (up = Chest -> Neck), shoulder height over the neck joint, shoulder-to-head distance. PASS.
- [ ] **Measure, 2 of 22 bodies so far** (fit applied, seats 0.45:0.45 and 0.6893:0.477, every frame; deltas against the
  same body's standing loop). **Stool set shrugs, chair set does not.** hana-sato (stool at 0.45): SitIdle clavicle
  L +21.6..+22.0 / R +23.6..+24.0 deg, shoulder joint +40 / +41 mm higher on the neck, shoulder-to-head -34 / -23 mm;
  SitDown up to +22.0 / +24.9; StandUp +22.5 / +23.9. vera-lindgren: chair SitIdle +1.8 / -0.4 deg (+6 / -1 mm);
  stool (0.6893, cut, placed seated) +21.9 / +24.1 deg. 22-body run: NOT RUN (paused).
- [x] **Cause (evidence): Godot's rest fixer re-rests the stool library's clavicles, not the chair's.** BVH (forward
  kinematics, same measure): 13_03's performer at `rest_frame` 127 holds the clavicles at L +15.0 / R +29.6 deg (the
  skeleton's own offsets are 19.5 / 25.3 deg); its seated loop 19.1 / 26.0 (change from the rest only +4.1 / -3.6).
  114_05 at rest 1849: 13.0 / 11.0; seated 15.4 / 6.7. Imported (`rest_check.gd`): `sit_chair_lib` rest clavicle
  **13.0 / 11.0** (the rest frame kept), `sit_stool_lib` rest **-2.4 / +2.4** (moved by `fix_silhouette`, threshold 15
  deg, which the stool rest's R 29.6 deg exceeds), every body's rest 0.0 / 0.0. So the chair clips play the clavicle
  as a rotation from the performer's own rest (+2 deg), the stool clips play the performer's whole resting clavicle
  angle as elevation (+22..+25 deg) on every body: the shrug. Same class as elin-berg's head (the rest is not the
  performer's neutral for that joint), but in the import's silhouette fix, not the rest frame: no standing frame of
  13_03 can fall under the threshold while the skeleton's own clavicle offset is 25 deg (to be confirmed by a scan).
- [ ] **Fix (proposed, not applied):** add `LeftShoulder`, `RightShoulder` to `fix_silhouette/filter` in both
  `sit_*_lib.glb.import` (the clavicle then keeps the rest frame as its zero, as the chair already does; arms still
  fixed to the T-pose). No GLB change (byte-equal rebuilds unaffected). Then 22 bodies, the gate, sweeps 1-5, stills.
- [ ] Gate (bound to cite: Ludewig et al., JBJS 91(2):378-389, 2009, Table I: resting SC elevation 5.9 +- 1 deg (SE),
  +6 deg over humeral elevation), mutation, CC wiring, stills: NOT DONE.

**2026-12-01 (session "shoulders", resumed): the fix, the clavicle row of CC-13, 22 bodies before and after.** Owner:
Claude (Opus 5.5), `mvp0/pr-s34f-shoulders`. The coordinator approved the fix on 2026-12-01. This entry closes the
open items of the WIP entry above. Commits: `9b09a8d0` (fix) and `b2238ecc` (gate and records), plus this entry. Logs:
`mineworld-worktrees/_scratch/s34f/shoulders/` (`before22`, `after22` with `summ.txt`; `g22`, `xshrug`, `gbefore`,
`sweep1`…`sweep5`, `rebuild/`, `export.log`, `gdparse.log`, `rest2.log`, `rest3.log`).

- [x] **Fix at the cause (C1 import data, no authored rotation, no typed number).** Both `sit_*_lib.glb.import` add
  `LeftShoulder` and `RightShoulder` to `fix_silhouette/filter`. After the reimport, `rest_check.gd` reads the stool
  library's rest clavicle at **+15.0 / +29.6 deg**, the rest frame kept (before: −2.4 / +2.4). The chair library stays
  at +13.0 / +11.0. `docs/HUMANOID_PROFILE.md` records the filter and the reason. GLBs are untouched.
- [x] **22 bodies, before → after** (`shoulder_diag.gd`, fit applied, every frame, seats 0.45:0.45 and 0.6893:0.477;
  the most clavicle elevation over the same body's standing loop, L / R; shoulder joint on the neck; shoulder-to-head):
  - **Stool set, every body** (placed seated at 0.6893, where every body is cut; and hana-sato animated at 0.45):
    **+21.8…+22.5 / +23.9…+24.9 deg, +29…+51 mm, −27…−43 mm → +1.2…+2.0 / −1.1…−0.1 deg, +3…+6 mm, −9…−18 mm.**
    The street bench's three stool-set bodies: hana-sato SitIdle +22.0/+24.0 → +1.4/−1.0 (StandUp +22.5/+23.9 →
    +2.0/−1.1, SitDown +22.0/+24.9 → +1.5/−0.1); elin-berg and greta-novak (cut at 0.45 m, placed seated)
    +22.2/+23.9 → +1.3/−1.0 and +1.4/−1.0.
  - **Chair set, every body: unchanged**, as predicted (its rest was under the threshold). SitIdle +1.7…+2.2 /
    −0.4…−0.1 deg, SitDown ≤ +0.5/+1.0, StandUp ≤ +2.0/+0.2, before and after alike.
  - Per body and clip: `summ.txt`. Every body's rest clavicle angle differs by rig (0 deg; −11.3…−14.9 deg for
    erin-walsh, finn-halvorsen, ines-duarte (left), ivan-petrov and nils-aaltonen). So the measure is posed less rest.
- [x] **Measure validated on a known pose** (WIP entry): a planted +10 deg reads +10.0 deg. PASS.
- [x] **Gate: CC-13's clavicle row.** `JointAngles.clavicle_elevation` is the clavicle (Shoulder → UpperArm joints)
  against the thorax plane (Chest → Neck), posed less rest. `sit_gates.gd` records it on every frame of SitDown, SitIdle
  and StandUp. It also records a **cut seat's placed seated loop** (`SitIdle.placed`), which the game draws and which no
  row measured before; elin-berg's and greta-novak's street-bench pose is one. Bound **−10..+6 deg** in
  `sit_joint_ranges.json` and `mwcast/sit_gates.py` `ROM_DEG`, with the source beside it. +6: Ludewig et al., J Bone
  Joint Surg Am 91(2):378-389, 2009 — the clavicle rises 6 deg over the whole of humeral elevation, from the
  relaxed-standing rest of Table I (5.9 ± 1 deg, mean ± SE); a seated body with its arms at rest raises it no more. −10:
  depression, Physio-pedia, read second-hand: **INCONCLUSIVE** until a primary text is read, as the hip-rotation row is.
  `check_cast.py` CC-13 re-judges both from the records (`_sit_placed` for cut seats; a missing record fails). The
  self-test adds a seated shrug, a placed shrug and a missing placed record: **PASS, 51 cases**.
- [x] **Mutation** (`cast.py sit-gates --plant-shrug 10`, left clavicle +10 deg on SitIdle's middle frame, after
  every modifier): **RED**, "FAIL vera-lindgren seat 0.450m/0.450m/chair SitIdle frame 7: left_clavicle_elevation
  +11.8 outside -10.0..6.0 deg". A planted run is never recorded (`write` refuses `shrug_deg`). Reverted by
  construction: the plant is a flag. **The real defect, also RED** (the filter taken out in scratch, `gbefore`): 16
  misses, e.g. "hana-sato seat 0.450m/0.450m/stool SitIdle frame 6: right_clavicle_elevation +24.0" and "elin-berg seat
  0.450m/0.450m/cut SitIdle.placed frame 8: right_clavicle_elevation +23.9". The files were restored (`git checkout`)
  and reimported.
- [x] **22-body sit gate after the fix** (`--zones --write`): **PASS, 20 pass / 24 cut / 0 miss** (the committed
  verdicts). Clavicle −9.8…+2.2 deg. The −9.8 is the placed loop's frame 0, the one frame in which the tree switches to
  the seated loop (elin-berg, vera-lindgren); it is inside the bound and the bound is not moved. Recorded: 22 manifest
  blocks, `cast/index.json`, `sit_zones.json`. The zones moved for hana-sato's stool arms (+4.6 / +8.3 mm) and for the
  trunk bands at 0.65–0.95 m over the seat. The street art re-exported from them is **unchanged** (back set back 0.0836 m,
  legs at 0.05 m, no armrest; `git status` shows no art change).
- [x] **Sweeps 1-5: PASS, 0 misses** (pass/cut 59/7, 56/10, 61/5, 60/6, 60/6, as in session 11). Clavicle ≤ +2.2 deg.
- [x] **AC-34f-8 rebuild:** `sit_chair_lib` and `sit_stool_lib` (GLB and sidecar) and `stand_lib.glb` were rebuilt by
  `clip_from_bvh.py`: **byte-equal (`cmp`), PASS**.
- [x] Static: `ci_gdparse clients/3d-spike` **PASS (162)**; `check_cast.py` **PASS**; ruff, ruff format and pyright
  on `mwcast/sit_gates.py` and `cli.py` **PASS**; `test_sit_gates_cut.py` 2 passed. The full pipeline pytest was not run
  here (this venv lacks numpy; INCONCLUSIVE); CI's impact run covers it.
- [x] **Stills**, shadowed, Social Café `street-bench-north.2`, the seat probe's review camera (session 7's), before
  (filter out) and after: `/Users/yuema137/mineworld-worktrees/_evidence/s34f-shoulders/{hana-sato,elin-berg,greta-novak}-{before,after}.png`
  (and `-side`). Before, the jacket's shoulders peak beside the neck; after, they are level. Still seen, not this
  defect: the stool take's chin-up (session 7).
- Not changed: `human_seat.gd`, the bench art and item 4's gate. No server, contract, System or
  `clients/shared/sitting/` change. Remote CI: not consulted.

**2026-12-01 (session 12): COORDINATOR DECISIONS 1-5 (dated 2026-12-01) and their application.** Owner: Claude (Opus
5.5), continuing on `6bd4c4a8`. Logs and one-off scripts: `mineworld-worktrees/_scratch/s34f/s12/`. The coordinator
decided, each recorded here as given:

1. **Approved:** fade fit 4's step along the floor out before `StandUp`'s last transition starts (a bounded fit fix
   inside amended I-34f-7 (d)); re-run C3 (22 bodies, sweeps 1-5, `--write` if the numbers move, check_cast).
2. **hana-sato:** apply §5.2's original set-choice rule -- the stool set only at or above the two takes' measured
   seat-height midpoint. Recorded as **restoring §5.2**, not as a new rule. The strict 2 mm bound stays; hana is then
   cut on 0.45 m seats; "short bodies cut on low seats" goes under the existing known limitation (ledger and C9 docs).
3. **hugo-marchetti:** re-check after (1) and report.
4. **The floating backrest is a real visible defect:** derive back supports (posts or frame) from the measured zones,
   the way the standards are, so the back is visibly supported and nothing enters the hand, arm or trunk zones;
   re-export the street art; re-render the shadowed still at the same camera into
   `_evidence/s34f-bench/after-shadows/social-cafe-street-bench-north.2.png` (overwrite).
5. **Variant benches:** the street art is baked from a constant table in `streetscape.gd` and does not follow the
   world's bench definitions -- record that as a defect; fix it here if contained (the street art derives from the
   world's bench definitions, the variant moves the benches, the place-art export runs per seed); otherwise stop on
   this item and write the smallest split-out proposal.
Then item 4 on all three worlds and the variant (seeds 1, 2), fully drawn; if it passes, item 4 into CI
(`ci_layer.py` `--sit-points`), X-34f-2 red then reverted, and the READY table updated.

- **(1) Applied (`190214fa`).** `HumanSeat._fit_seat`: in `StandUp` the step's weight is
  `clamp((left - SEAT_XFADE_S) / SEAT_XFADE_S, 0, 1)` (was `left / SEAT_XFADE_S`), so it reaches 0 when the engine
  starts the at-end transition, `SEAT_XFADE_S` before the clip ends, and is 0 when the machine enters `move`. No
  number added; the cross-fade time is the engine transition's own.
- **(2) Applied, as restoring §5.2 (`190214fa`, then `22936bbe`).** §5.2's words: "the chair or stool set is chosen per
  seat from the depiction (`seat_height_m` above or below the two takes' measured seat heights' midpoint)". The take's
  seat height has to be measured somewhere; three readings were tried, in order, and the evidence chose the third:
  - (a) The take's recorded seated hips height (sidecar `seated_hips_height_m`, 0.6193 / 0.8803 m) less this body's
    hips-over-seat in that take's loop. **Refused by its own numbers:** on our bodies it gives the chair take a seat of
    0.30-0.40 m and the stool take 0.45-0.52 m, so 15 of 22 bodies took the stool set at 0.45 m, and vera-lindgren
    missed G-13 (+20.6 mm, stool `SitIdle`). The performer's hips height and our body's hips-over-seat do not belong
    to one body. Not committed as a result.
  - (b) The take's seat height measured on the body: its **reach** (D-s4-1's measurement: the seat height from which
    that take's seated pose, on this body, just stands the soles on the floor), the set the one whose reach is nearest
    the seat. C3 passed on it (22 bodies 19 pass / 25 cut / 0 miss; sweeps 1-5 PASS) and it was committed in
    `190214fa`, but Market Town's items 1-3 then **failed ines-duarte on all four street-bench points, +26.1 to
    +27.4 mm** (G-13): her two reaches are 0.4899 and 0.4901 m, so "nearest" turns on 0.17 mm of measurement, and the
    client measured them the other way round from the gate and put her on the stool set at 0.4475 m.
  - (c) **Adopted:** the stool set only at or above the midpoint of the two reaches, with which take is the higher
    one read from the takes themselves (their recorded seated hips heights, `HumanSeat.take_order`), not from the
    body's measurement. A seat 42 mm below ines's midpoint is then the chair set whichever reach is a hair larger.
    The targeted probe (Market Town `street-bench-north.1`, ines-duarte, hana-sato, vera-lindgren, `ines.log`):
    ines -0.6 mm, vera -0.3 mm, hana `CUT` ("the legs do not reach the floor from its set, chair (reach chair
    0.4451 m, stool 0.4905 m)"), all seat checks pass.
  - What the rule replaced: D-s4-1's choice of "another set that reaches" when the nearest does not. A seat the
    chosen set does not reach is `cut` (D-s4-1's fallback); no other set is tried. The gate records `set` and
    `sets_by_take` on every row; check_cast CC-13 re-judges both the set (`sit_gates.set_for`) and the reach cut
    (`unreached`) from the record; a new self-test case fails a recorded set the rule does not choose (52 cases), and
    `test_sit_gates_cut.py` pins hana's numbers, the midpoint tie and ines's reversed reaches.
- **(4) Applied (`c92ca4a6`).** `StationPieces.bench_row` draws a **back post** on each standard `bench_layout` lists
  in `posts`: an iron upright from the floor to the top slat's top, in the slats' own plane and lean (its front face
  never ahead of the slats', which `bench_back_setback` already puts behind the measured trunk), the slats' own
  thickness deep and a standard's width wide. A standard carries one where the sitters' measured hands zone
  (`arm_lateral_by_forward_m`), over the post's span behind the back (`bench_post_span`), leaves half the post's width
  (`bench_layout`); unmeasured, every standard does, as on a bench with no disclosed sitters. No dimension is new: the
  post is the slats' and standards' own geometry. Previously the back posts went only with armrests, and the street
  bench (D-s4-2 (b), no armrests) had none. The export's SCALE row now refuses a bench whose back stands on no post.
  The street art was re-exported twice (the second after the C3 `--write` changed `sit_zones.json`: with hana cut,
  the played legs' zone narrowed to 0.3363 m, so the street bench now stands on four standards, ends and mid, each
  with a post, legs ending 0.15 m forward of the seat's middle, back set back 0.0836 m, `export.log`). The S34-B
  fixture's `station/pieces.gd` pin is refreshed (the slats and seat heights did not move).
  **Still:** `/Users/yuema137/mineworld-worktrees/_evidence/s34f-bench/after-shadows/social-cafe-street-bench-north.2.png`
  (and `-side.png`), overwritten, same camera, vera-lindgren: contact -1.6 mm, feet +0.0 mm; the back visibly stands
  on four posts.
- **(3) hugo-marchetti, re-checked after (1).** Targeted, fully drawn (Market Town `street-bench-south.1`, all three
  clips, `hugo.log`): **PASS**, 140 samples, front edge 0, backrest 0. In the whole-world run (below) the same point
  and `street-bench-north.1` (both undersampled, 549-605 of ~850 frames drawn, but these findings are on drawn
  frames): the seated calf **5.1-8.7 mm** into the seat's front edge on `SitIdle` frames 0-1, as session 11 saw
  (6.3-8.0 mm), so (1) did not clear it; it is intermittent (the first seated frames only, and not in the targeted
  run). Session 11's proposal 3 stands: the fit cannot know where the drawn front edge is (not in S34-e's depiction
  format), so it needs either that field or the bench seat's front from a measured seated-calf zone (art).
- **Decision 5, the variant's benches: NOT CONTAINED; stopped on this item; split-out proposal.** Recorded as a
  defect: the street's two benches are drawn from the constant table `BENCHES` in
  `tools/presentation/social_cafe/builders/streetscape.gd`, a hand copy of two anonymous solids and six sit points of
  `worlds/social-cafe/places/street.yaml`, baked into `social-cafe-street.glb` at export. The drawn bench therefore does
  not follow the world's bench definition, and the generated variant (AC-34f-4) cannot move it. Why fixing it here is
  not contained (audited this session):
  1. The place-art builders cannot read the world's place files. They run under `export_place_art.gd`, the shared
     export tool for every place-art source ("This tool knows no world"); the client side reads only the JSON subset of
     YAML (`pack.gd`, `depiction_file.gd`), while `places/street.yaml` is block YAML. Reading it means a new world-file
     reader in the shared art pipeline, or a new input file and argument through `export_place_art.gd`.
  2. The world has no bench definition to derive from: the two benches are untyped entries of `body: solids` (their
     only label is a YAML comment). Which solid is a bench would have to be inferred from the sit points in front of
     it, a new rule, or the world data would have to say it (a world-data change shared by Social Café and Market Town,
     which changes what the server discloses: S34-c's kind of work).
  3. The variant would then run the Godot place-art export into each seed's copy of the pack: the whole street GLB
     re-made per seed, not only the benches.
- **Smallest split-out proposal (S34-f3, for the coordinator).** Make the street benches world furnishings, the way
  Lakeside's station benches already are: in `places/street.yaml`, replace the two bench solids with two `body:
  furnishings` entries of the existing kind `bench.platform` (`furnishings.yaml`: `piece: bench_row`, `style:
  timber`, the street art's own style) at the same boxes and seat height; delete `BENCHES` and the bench drawing from
  `streetscape.gd` (the bins stay) and re-export the street GLB. The 3D client then draws them at run time from the
  disclosure through `furnishings.gd` → `StationPieces.furnishing`, with the zone-derived standards, back setback and
  back posts of this PR (`bench_layout`), so a moved bench is drawn where the world puts it. `sit_point_variant.py`
  then moves them as it moves every furnished seat group (a furnishing and its sit points), with no per-seed art
  export, and C6's tool writes their rows like any furnished seat's. Touches: world data (two places files share it),
  the server's disclosure of the street (furnishings instead of solids; snapshot and fixture tests that pin the street
  follow), the S34-B seat fixture, the street GLB. Needs the operator's or coordinator's approval as a world-data change
  (S34-c's rules), outside S34-f's frozen scope (§4.1 "Out": world data).
- **The window drew only intermittently, and a launcher fix.** The first Market Town run of this session drew 1 of
  807 frames per body run (the session was not locked: `IOConsoleLocked = No`; the display on). The no-clipping gate
  judges each drawn frame, and an occluded window is not drawn; `mineworld-slice` already keeps the far-field and
  station-shot windows on top for that reason, so `--sit-points` now does too (`22936bbe`). The targeted run after it
  drew every frame (140 samples). The whole-world run still lost frames mid-run while another lane's pose-sheet
  Godot (`cast.py ground`, slot 2) ran beside it: those body runs are reported "unmeasured, not a pass" by the gate,
  and counted INCONCLUSIVE here, never as passes.
- **Item 4, Market Town, whole world** (`--slice-seat-clips=groups`, code at `22936bbe`, `item4_market-town.log`):
  items 1-3 and 5 **PASS** (345 rows, 0 failures; 105 seated-feet rows `CUT` by reach). Item 4: 44 body runs, **14
  pass fully drawn, 3 fail on drawn frames, 27 unmeasured** -> **FAIL** (and INCONCLUSIVE for the 27). The findings:
  - **New: lower legs into a standard's iron leg at the end of `StandUp`** (the face over the vertex at 0.410 m, the
    standards' top, `seat_h - 0.04`): alba-ferreira `street-bench-north.1` frames 49-53, **7.1-21.4 mm**;
    hugo-marchetti frames 53-54, 5.4-11.4 mm. Two changes of this session meet here: with hana cut, the played legs'
    zone narrowed (0.4893 -> 0.3363 m at its widest), which freed the mid standards and moved the legs' ends from
    0.05 to 0.15 m forward of the seat's middle (decision 4's export); and (1)'s earlier fade pulls the planted feet
    back under the seat over the last 0.4 s of `StandUp`. The zone the standards are placed from is measured by
    `sit_gates.gd --zones` at the gate's seat (0.45 m high, 0.45 m deep, a floor-only stage), and the street bench
    is 0.4475 m high and 0.49 m deep; the zone did not contain what the world run plays. Not fixed this session (see
    the next steps): whether the zone needs the depiction files' depths, or the end-of-`StandUp` frames are missing
    from it, is to be measured, not guessed.
  - hugo-marchetti's front edge, (3) above.
- **Items 1-3 and 5 on Social Café, Lakeside and the variant (no clips, the new set rule):** Social Café **PASS** (345 rows, 0 failures, 105 seated-feet rows `CUT` by reach, `items13_social-cafe.log`); Market Town **PASS** (345 rows, from the item-4 run above); Lakeside **INCONCLUSIVE** (stopped at the operator's battery pause after 989 `ok` rows and 0 failures, no verdict); the variant seeds 1 and 2: **NOT RUN** (pause).
- **Not done, by the coordinator's condition** ("if it passes"): item 4 is not added to `ci_layer.py`, and X-34f-2
  was not run (its script is ready, `_scratch/s34f/s12/run_x2.sh`). The item-4 whole-world runs of Social Café,
  Lakeside and the variant were stopped after Market Town: item 4 already fails on real findings, and with
  another lane's windows beside them most body runs were coming back unmeasured.
- **Other checks** (through `with-slot.sh`): 22 bodies **PASS, 19 pass / 25 cut / 0 miss** (`--zones --write`,
  recorded; was 20 / 24 / 0: hana-sato at 0.45 m is now cut), sweeps 1-5 **PASS, 0 misses** (pass/cut 57/9, 50/16,
  59/7, 59/7, 56/10), `check_cast.py` PASS, `--self-test` PASS (52), pipeline pytest **254 passed**, ruff, ruff
  format and pyright on the changed pipeline files PASS, `ci_gdparse clients/3d-spike` PASS (162 scripts).
  `client_sit_checks` after the fixture re-pin: **NOT RUN** (pause).
- No server, contract, System or `clients/shared/sitting/` change (`git diff origin/main --stat` over those paths:
  empty). Remote CI: not consulted. Commits: `190214fa`, `c92ca4a6`, `22936bbe`, and this entry.

- **PAUSED (operator's laptop at 13 % battery, relayed by the coordinator).** Every heavy job this session launched was stopped by its task; `cast-slots/PAUSE` is set; this entry is a WIP commit.

**Exact next steps.** (0) On resume: Lakeside `--sit-points` items 1-3, 5 and the variant seeds 1, 2 (`_scratch/s34f/s12/run_items13.sh`, skipping Social Café), then `client_sit_checks` (the re-pinned fixture). (1) The standards class: record, per body, the shins' lateral reach over the last 0.4 s of
`StandUp` in the world run against the gate's `leg_played_lateral_by_forward_m`, at the street bench's 0.4475 m /
0.49 m; if the gate misses those frames or that depth, measure the zone at every depiction (height, depth) pair
(`cast.py sit-gates --zones` with the depiction files' seats) and re-export; if it does not, the coordinator decides
between (1)'s timing and the mid standards. (2) hugo-marchetti's front edge: a decision between a depiction field for
the seat's front (S34-e's format) and the bench seat's front from a measured seated-calf zone. (3) Then item 4 on the
three worlds and the variant with no other windowed job beside it (the gate refuses undrawn frames); if green,
`--slice-seat-clips=groups` on the three `--sit-points` lines of `ci_layer.py`, X-34f-2 (`run_x2.sh`) red, reverted.
(4) Decision 5's split-out (S34-f3) needs the coordinator's or operator's approval.

**2026-12-01 (session 12b, after the battery pause): COORDINATOR DECISIONS (a)-(d), the shoulders merge, the clavicle
bounds; stopped on the clavicle row.** Owner: Claude (Opus 5.5), resuming on `5a3dd49c`. Logs:
`mineworld-worktrees/_scratch/s34f/s12/` (`zm/`, `b/`, `c/`, `diag/`, `diag_vera.txt`). Decided by the coordinator
(2026-12-01), each recorded as given:

- **(a)** S34-f3 as a separate DRAFT design doc; #608 does not wait on it; the variant's inability to move the street
  benches recorded as a known AC-34f-4 gap. **Done** (`48054d3d`): `pr-s34f3-street-benches-furnishings.md`
  (DRAFT, not frozen: gap, scope, design, invariants, ACs, mutations, commit plan, questions Q-f3-1..3); the readiness
  table's AC-34f-4 row carries the gap.
- **(b)** hugo-marchetti: derive the seat front from the measured leg zone (no depiction field, no hand-typed value).
  **Built** (`bd989553`): `sit_gates.gd --zones` records `leg_front_bins` (per band of depth below the seat
  top, the nearest any shin, foot or toe vertex comes forward of the pelvis point, over the three played clips);
  `mwcast/sit_gates.py` merges them (least) into `sit_zones.json` `leg_front_by_drop_m`; `StationPieces.bench_seat_front`
  ends a bench row's seat behind the nearest value over the slats' own thickness (`SEAT_SLAB`, the drawn 0.035 m), the
  three slats sharing what is left, the standards' legs ending as far in from the new front. **Measured:** the gate's
  zone in the slab band is 0.2438 m (all bodies; hugo 0.2438-0.2454 at 0.45 m and at the street bench's 0.4475 m /
  0.49 m), in front of the 0.21 m seat front, so the rule leaves the seat as it is. The world run's 5.1-8.7 mm (§ session
  12) is therefore **not reproduced by the gate**: the gate and the world place hugo's calf about 3.4 cm apart at the
  first seated frames. Not yet explained; the world-side measurement needs an item-4 run (decision (d)).
- **(c)** the standards / lower-leg class: measure it and fix it in the generator. **Measured in the gate**
  (`zm/sit.json`): alba-ferreira's played legs' lateral reach at the street bench's seat (0.4475 m / 0.49 m) is 0.2752 m
  in the 0.15-0.20 m forward band and nothing in 0.10-0.15 m; at the gate's 0.45 / 0.45 m, 0.2614 m in 0.10-0.15 m. The
  mid standard's inner face is 0.275 m from her and its leg ends 0.15 m forward, so **the gate predicts no contact**, while
  the world run found her shin 7.1-21.4 mm inside it at the end of `StandUp`. Same gap as (b). The no-clipping gate's
  findings now say where the vertex is from the pelvis point (forward, to the side), so one targeted world run names
  the difference. Not fixed: a generator change without that number would be a guess.
- **(d)** item-4 runs only alone, after a hand-back "READY FOR ITEM-4 RUN". Not reached this session (below).
- **The shoulders branch merged** (`540e5701`, a merge of `origin/mvp0/pr-s34f-shoulders` @ `b1788b05`): conflicts in
  `sit_gates.gd`, `check_cast.py`, this file, `sit_zones.json` and hana-sato's manifest, resolved keeping both sides (cut
  rows carry the set, `sets_by_take` and the placed loop; check_cast imports `GIRDLE`, `PLACED`, `set_for`; both ledger
  entries kept; the re-recorded data taken from the shoulders branch, to be re-recorded on the merged code).
  `uv run --locked pytest tools/character_pipeline` (the repo's uv environment, numpy): **254 passed**. gdparse PASS.
- **The clavicle bounds (coordinator, 2026-12-01)** written into `sit_joint_ranges.json` and `ROM_DEG` with the
  citations as given: lower **-5.3 deg** (Hallaceli H, Cimbiz A, Cavlak U, Gunal I, Joint Dis Rel Surg 2006;17(2):85-88,
  Table I, Fig. 1; 907 seated men aged 19-30, active movement, goniometer along the jugular-notch-to-anterior-acromion
  line; rest R 9.48 +- 4.37 / L 10.71 deg, depression R 4.16 +- 4.47 / L 5.38 deg; -5.3 deg = mean maximum active
  depression relative to relaxed rest, **derived by subtraction, not stated in the paper**); upper **+6 deg** kept
  (Ludewig PM et al., JBJS Am 2009;91(2):378-389; Table I rest 5.9 +- 1 deg; the "about 6 deg rise" is "from 11 to 17
  deg" in Fig. 5-A, which starts at 11 deg, not at rest, so the rise from rest may be larger; the online appendix not
  read). The Physio-pedia citation is gone. check_cast `--self-test` PASS (52).
- **The switch frame, fixed with the clip's own transition mechanics.** A seat taken in one frame (a cut seat, a person
  first seen seated) now travels the state machine's existing `move` -> seated-loop transition, which gets the same
  `SEAT_XFADE_S` cross-fade as every other seat transition (it had 0); the fit's height follows the drawn hips while
  that cross-fade runs (`AnimationNodeStateMachinePlayback.get_fading_from_node()`, I-34f-7 (a)), so the standing pose
  is not pushed into the seat. The hidden measurements still start the loop at once. No new blend time.
- **STOPPED on the clavicle row: real standing-loop frames below -5.3 deg.** The 22-body gate on the merged code
  (`c/g22.log`) **FAILS**: every cut pair's placed loop reads the clavicles at -7.9 / -6.7 deg (stool, frame 1) and
  elin-berg -9.8 / -7.8 deg (frame 0). A per-frame trace (vera-lindgren, `diag_vera.txt`) shows why, and that it is not a
  switch frame any more:
  - In `SitDown.xfade` (the cross-fade out of the standing loop, already judged by the standing loop's rows under the
    2026-11-29 ruling): frame 0, in `move`, **L -9.6 / R -7.5 deg**; then linearly to L -0.1 / R +0.1 at the
    cross-fade's end (0.2 s).
  - In the placed loop: frame 1 (fade from `move`, 0.033 s in) L -7.9 / R -6.7; f2 -6.1 / -5.6; f3 -4.3 / -4.5; f4
    -2.4 / -3.4; f5 -0.7 / -2.2; f6 (fade done) +1.1 / -1.1; then the seated loop holds +1.0 / -1.0.
  - So the cross-fade does what it should (monotonic, no overshoot), and the frames below the bound are the start of a
    blend whose other end is **the standing loop itself, at -9.6 / -7.5 deg from the skeleton's rest**, which is
    `JointAngles.clavicle_elevation`'s zero. The standing loop is a real pose, drawn whenever a person stands.
  - Implication for the bound's reference: the sources measure from relaxed rest; our zero is the skeleton's rest,
    and the relaxed standing loop sits about 8.5-10 deg below it. Measured from the standing loop, the seated loops
    would read about +8.5 to +10.6 deg, past the +6 bound.
  Not widened, not reclassified. **A coordinator decision is needed**: (A) judge the placed loop's cross-fade frames by
  the standing loop's rows, as `SitDown.xfade` is (the 2026-11-29 ruling's reading applied to the one-frame
  placement), with the bound's zero left at the skeleton rest; or (B) zero the clavicle measure on the relaxed standing
  loop (what the sources call rest), and judge both the seated and the cross-fade frames against -5.3 / +6 from it,
  which would make the seated loops' +8.5..+10.6 deg a shrug finding; or (C) another reading. Recommendation: (B) is
  what the citations measure, so its consequence (a seated shrug relative to standing, of 8.5-10.6 deg) should be seen
  before choosing; the planted shrug and depression runs are pending until then.
- **Not run this session:** the clavicle plants (+10 / -10), sweeps 1-5, the street export and `--sit-points` items 1-3
  and 5 on the merged code (the chain was stopped on the gate's failure); the zones are not re-recorded (the gate
  failed, so `--write` recorded nothing). No item-4 run.
- No server, contract, System or `clients/shared/sitting/` change. Remote CI: not consulted.

**Exact next steps.** (1) The coordinator's decision on the clavicle row's reference (A / B / C above); then re-run the
22-body gate with `--zones --write`, check_cast and its self-test, the planted shrug and depression (`cast.py
sit-gates --only vera-lindgren --plant-shrug 10` and `-10`), sweeps 1-5, the street export and items 1-3, 5 on the three
worlds and the variant (`_scratch/s34f/s12/run_s14.sh`). (2) Hand back "READY FOR ITEM-4 RUN" for a targeted world
run naming where alba-ferreira's and hugo-marchetti's findings stand from the pelvis point (decisions (b), (c)); then the
generator fix from that number; then the full item-4 runs, alone.


**2026-12-01 (session 13): COORDINATOR DECISION 1-3 on the clavicle row (dated 2026-12-01); (B) adopted in the gate;
STOPPED on the fix, which needs a ruling.** Owner: Claude (Opus 5.5), resuming on `4ef50761`. Logs and scripts:
`mineworld-worktrees/_scratch/s34f/s13/` (`clav_side.gd`, `side.log`, `plant.log`, `g2/`, `g2.log`, `gdparse.log`,
`self_test.log`). The decision, as given: (1) side by side first, vera-lindgren on the chair set and hana-sato on the
stool set, the fit applied, `SitIdle`: (i) seated less the body's own standing loop (mean over the loop) and (ii)
seated less the skeleton's rest, per side, a planted 10 deg shrug reading +10 on both; (2) adopt (B), the clavicle
row's zero the body's own standing loop, generically in the gate, recorded in §5.3, bounds kept; if (i) is about +9,
find the remaining cause with tools and fix it at the cause through the pipeline, never by the bound, and stop and
report if the fix needs an invariant change; (3) then re-record, check_cast, plants, sweeps, gdparse, push.

- [x] **Why the two earlier readings disagreed (tools).** Session "shoulders"' `shoulder_diag.gd` measured its
  "Stand" window before the AnimationTree had started the standing loop: it read the skeleton's rest (exactly
  0.0 / 0.0 on every body, `after22.log`), so its "over the same body's standing pose" numbers are over the rest.
  `clav_side.gd` (that tool extended) starts the loop as `sit_gates.gd` does (`_tree.active = true; _play("move",
  true)`) and averages one whole `Stand` loop (395 frames). Session 12b's estimate was the right one.
- [x] **Side by side, means over the loop** (`side.log`; `abs` = the clavicle against the thorax plane, posed;
  standing loop vera L −9.72 / R −7.88, hana L −9.73 / R −7.89 deg from the rest; rest 0.00 / 0.00 on both):

  | body, set, seat | (i) seated − standing loop, L / R | (ii) seated − skeleton rest, L / R |
  | --- | --- | --- |
  | vera-lindgren, chair, 0.45 m animated `SitIdle` | **+11.37 / +6.23 deg** | +1.65 / −1.65 deg |
  | hana-sato, stool, 0.47 m animated `SitIdle` (also 0.48, 0.49: equal) | **+10.86 / +6.76 deg** | +1.13 / −1.13 deg |
  | hana-sato, stool, 0.6893 m placed loop (cut; mean includes the 6 cross-fade frames) | +9.68 / +6.06 deg | −0.05 / −1.83 deg |

  hana-sato animates on the stool set from 0.47 m (the set rule's midpoint of her reaches is 0.4678 m).
- [x] **Measure validated on a known pose** (`plant.log`, `--plant-shrug 10`, left clavicle +10 deg after every
  modifier during the seated window only): every left (i) and (ii) moves by **+10.00** (vera +21.37 / +11.65, hana
  +20.86 / +11.13), every right unchanged. PASS. It also shows that an offset of the clavicle adds linearly to both
  readings.
- [x] **(B) implemented, generically** (§5.3 bullet; PIPELINE.md "Shoulder girdle"). `sit_gates.gd`
  `_standing_clavicles()`: before the seats, one whole loop of the body's `Stand` clip, after every modifier; its mean
  `JointAngles.clavicle_elevation` per side is recorded per body as `clavicle_zero_deg`, and every clavicle row
  (sitting clips, `SitDown.xfade`, `SitIdle.placed`) is recorded less it. `mwcast/sit_gates.py` `zero_failures` and
  check_cast CC-13 fail a body / block without the zero; `write` records it in the block. `JointAngles`' doc no longer
  calls the skeleton's rest the relaxed standing pose. `sit_joint_ranges.json`'s source text says where the zero is.
  Bounds unchanged (−5.3 / +6).
- [x] **The gate with (B) is RED on the real defect** (`g2.log`, vera-lindgren and hana-sato, default seats, not
  recorded): 12 misses, e.g. "vera-lindgren seat 0.450m/0.450m/chair SitIdle frame 8: left_clavicle_elevation +11.5
  outside -5.3..6.0", StandUp +11.4 / +7.9, SitDown +9.8 / +8.6, the placed loops +11.0…+11.6 / +6.3…+6.9. The
  recorded zeros: −9.72 / −7.88 (vera), −9.73 / −7.89 (hana). The placed loop's cross-fade frames no longer read below
  −5.3 (the standing loop is now the zero). So case "about +9" applied: the shrug is only partly fixed.
- [x] **The remaining cause (tools): the libraries disagree on what the clavicle's zero is.**
  - Every body's rest clavicle is 0.0 (the rig's T-pose). `stand_lib`'s rest is 0.0 too (100STYLE's own T-pose,
    `fix_silhouette` off, `rest3.log`), so the standing loop plays 100STYLE's relaxed stance as it was recorded
    against that T-pose: BVH forward kinematics (`shoulder_track.py`, Neutral_ID frames 0-2000) −8.56 / −6.34 deg,
    on the body −9.72 / −7.88.
  - The sitting libraries' rest is the performer's **relaxed standing frame** (`rest_frame`: 114_05 frame 1849,
    clavicles 12.97 / 10.98 deg; 13_03 frame 127, 14.97 / 29.58 deg), which the `LeftShoulder`/`RightShoulder`
    `fix_silhouette` filter keeps. The retarget maps a clip's rest onto the body's rest, so the sitting clips play the
    clavicle as its change from the performer's relaxed stance, placed on the body's **T-pose** clavicle: (ii)
    +1.65 / −1.65 (chair), +1.13 / −1.13 (stool), i.e. 9.7 / 7.9 deg above the body's relaxed stance.
  - The same performers seated less their own standing (BVH): 114_05 +2.4 / −4.3 deg (idle 1460-1575 against 1849),
    13_03 +4.1 / −3.6 (580-895 against 127). Small, as expected of a seated rest. Mapped relaxed-to-relaxed, (i)
    would equal (ii) (linearity, the plant above): **+1.65 / −1.65 and +1.13 / −1.13, inside −5.3 / +6.**
  - Not the cause on its own: the chair take's +13 / +11 rest. Using the CMU conversion's own T-pose for the clavicles
    instead of `rest_frame` does not help: 13_03's skeleton offsets are 19.5 / 25.3 deg and its seated loop 19.1 / 26.0,
    so seated would sit at −0.4 / +0.7 from that T-pose, still about +9 / +8 over the standing loop (the two
    datasets' relaxed stances sit differently against their T-poses; neither take has a T-pose frame: frame 0 of
    114_05 12.9 / 10.3, of 13_03 18.9 / 25.9, of Neutral_ID −7.4 / −7.9).
- [ ] **Fix: NOT APPLIED. It needs a ruling (stop rule of decision 2).** The only consistent anchor across the two
  datasets is the one the sources use, relaxed standing. Making the libraries agree means one of:
  - **(F1) Recommended.** The sitting libraries' clavicle rest anchored to the standing loop: in `clip_from_bvh.py`'s
    `rest_frame` step, the arm chain's rest turned about each clavicle joint (the thorax's front axis) by the standing
    take's own relaxed clavicle elevation (measured from Neutral_ID by the same forward kinematics, not typed), so the
    performer's relaxed stance maps onto the body's standing loop. Keeps the reviewed standing loop; predicted (i)
    +1.65 / −1.65 (chair), +1.13 / −1.13 (stool). Rebuilds both sitting GLBs (AC-34f-8's byte-equal rebuild then
    pins the new bytes). **Why it needs a ruling:** it writes a rotation computed in code into a library's rest, from
    another take (a cross-take dependency), against `clip_from_bvh.py`'s stated property "no joint rotation is
    written" and arguably I-34f-7 ("No bone rotation is keyed, searched or solved in code beyond `DEP-144`'s IK").
  - (F2) The standing library anchored at its own relaxed stance (a `rest_frame` for Neutral_ID, `fix_silhouette`
    with the clavicles filtered, as the sitting libraries): every library then maps relaxed standing to the body's
    rest. Changes every body's standing look (shoulders up 9.7 / 7.9 deg, to the T-pose clavicle line) and the
    step-26 standing gates: outside S34-f's scope (S26 / `DEP-146`).
  - Not an option: a per-body offset at run time (I-34f-7), or a wider bound.
- [x] Static: `ci_gdparse clients/3d-spike` **PASS (162)**; check_cast `--self-test` **PASS (53 cases**, new: a block
  without `clavicle_zero_deg` fails); `test_sit_gates_cut.py` 3 passed; ruff (pipeline config) on
  `mwcast/sit_gates.py`: no new finding (one pre-existing E501), formatted. check_cast over the committed records:
  **FAIL**, every body "CC-13 sit_gates.clavicle_zero_deg: no measurement": the records predate (B), and a re-record
  cannot pass until the fix. Expected, not hidden.
- **Not run (decision 3 waits on the fix):** `--zones --write`, the +10 / depression plants on a green base, sweeps
  1-5, the street export, items 1-3 and 5. No item-4 run. No server, contract, System or `clients/shared/sitting/`
  change. Remote CI: not consulted.

**Exact next steps.** (1) The coordinator's or operator's ruling on F1 (or F2). (2) With F1: the rest anchor in
`clip_from_bvh.py` (the standing take's relaxed clavicle elevation measured there from its BVH), rebuild both sitting
GLBs and sidecars, reimport, re-run `clav_side.gd` (expect (i) ≈ (ii) ≈ ±1.7 deg), then decision 3: the 22-body gate
`--zones --write`, check_cast and `--self-test`, plants +10 (red) and a depression past −5.3 (red), sweeps 1-5,
gdparse, the street export, items 1-3 and 5 (`_scratch/s34f/s12/run_s14.sh`), push; then "READY FOR ITEM-4 RUN".


**2026-12-05 (session 14): F1 applied (operator approved 2026-12-05); the gate-versus-world discrepancy found and fixed
at its cause.** Owner: Claude (Opus 5.5), resuming on `f8d76047`. Logs and scripts: `mineworld-worktrees/_scratch/s34f/s14/`.

- **Operator ruling, as relayed by the coordinator: "operator approved 2026-12-05"** — shoulder F1, with the I-34f-7
  amendment, now in the invariant's text (§6): "Amended 2026-12-05 (operator approved 2026-12-05): the clip builder may
  align a take's rest to the standing library's measured rest for bones where the two rests disagree (the clavicles);
  no motion is authored." The clavicle zero is no longer parked.
- [x] **F1 implemented** (`clip_from_bvh.py` `rest_align`; both sit specs name `stand_lib.glb`). The builder imports the
  standing library, plays its `Stand` action (frames 0..316) and measures, by the client's own clavicle measure
  (`JointAngles.clavicle_elevation`: Shoulder → UpperArm against Chest → Neck), how far its rest holds each clavicle
  above the loop's mean: **L +9.585 / R +7.690 deg** (`rebuild/chair.1.log`; the body's own loop read −9.72 / −7.88 in
  session 13). In the `rest_frame` rest, each clavicle and the arm it carries turn rigidly about the clavicle joint by
  that angle (chair L +12.994 → +22.579, R +10.956 → +18.646; stool L +14.966 → +24.551, R +29.576 → +37.266 deg); the
  motion is baked in world space as before. No number typed. `stand_lib.glb` rebuilt **byte-equal**; both sit GLBs
  rebuilt twice **byte-equal to each other** (reproducible) and equal to the committed ones; the sidecars unchanged.
  LICENSE.cmu-mocap.txt's "changes made" and HUMANOID_PROFILE.md say what changed. ruff: no new finding (the two SIM115
  are pre-existing).
- [x] **Baseline reads the real loop, plant reads +10** (`side.log`, `plant.log`; `clav_side.gd`, the loop started as
  the gate starts it): standing loop vera L −9.72 / R −7.88, hana −9.73 / −7.89 (not 0.0); seated − standing now
  **vera chair +1.71 / −1.51, hana stool +3.17 / −1.81, hana placed +2.84 / −1.56 deg** (session 13: +11.37 / +6.23,
  +10.86 / +6.76); a planted +10 deg shrug moves every left reading by exactly +10.00, the right unchanged.
- [x] **22 bodies, both sets, every frame** (`c2/g22.log`, recorded with `--zones --write`): **PASS**, 19 pass, 25 cut,
  0 miss; clavicle rows **−2.3 … +3.4 deg** inside −5.3 / +6 (`clav_range.py`); every body's zero read from its loop
  (L −9.75…−9.72, R −7.89…−7.58). Sweeps 1-5 **PASS** (57/9, 50/16, 59/7, 59/7, 56/10 pass/cut, 0 miss; clavicle worst
  +4.1 / −2.7 in sweep 2). Plants on vera-lindgren: +10 shrug **FAIL as required** ("SitIdle frame 7:
  left_clavicle_elevation +11.8 outside −5.3..6.0"), −10 depression **FAIL as required** (−8.2); plants are run-time
  flags, nothing to revert. check_cast **PASS** (22 looks), `--self-test` **PASS (53)**. gdparse **PASS (162)**.
- [x] **Stills** (shadowed, normal render cost, Social Café street-bench-north.2's review camera):
  `mineworld-worktrees/_evidence/s34f-shoulders-f1/{vera-lindgren,hana-sato,elin-berg}{,-side}.png`. vera-lindgren
  animates there; hana-sato and elin-berg are `cut` at 0.4475 m (legs reach no floor from the set) and show the
  placed loop.
- [x] **The gate-versus-world discrepancy (hugo-marchetti, alba-ferreira) — found with tools.** `world_clip.gd` runs the
  world's item-4 path headless: the world's bench builder (`streetscape.gd` `_seating_and_bins`), a LAYER_WORLD floor
  at the walk height, the review camera, `NPC.make_body` from the cast manifest, item 3's placed sit first, then
  `SliceClipContact.judge` exactly as `_clip_rows` calls it (`frame_pre_draw` emitted once per frame). Geometry, seat
  set, fit, IK floor, camera distance and take were the same as the gate's (traced; the grounded hips-over-seat
  0.2227 vs 0.2231 m at 30 and 240 frames/s). **What differed was the frame rate:** at 30 and 60 frames/s nothing
  clipped; faster (the world's undrawn frames run at ~140/s), it did: alba-ferreira's LeftLowerLeg 23.3 mm (120/s)
  and 25.0 mm (uncapped) into the mid standard at the end of `StandUp` (world: 21.4 mm, frame 53); hugo-marchetti's
  25.0 mm into a standard and 17.0 mm into the seat's front edge at 240/s (world: 11.4 and 8.7 mm). Which body and how
  deep varies with the rate, as a per-frame drift would. A per-frame trace showed the whole body turned
  **~32 deg** about the vertical at 240 frames/s. Cause: `NPC._process`'s standing heading drift,
  `rotation.y += sin(_t * 0.35) * 0.0006` **per frame**, also ran while the person sat (an `NPC` drawn by
  `SliceFigures` and the seat probe is `Pose.STAND` throughout), so a seated person turned on the seat by an amount
  that grows with the frame rate. The gate built bodies with `Human.build_character` directly (no `NPC`), so it never
  turned.
- [x] **Fix at the cause** (`npc.gd`): a person sitting, sitting down or getting up (`Human.is_sitting()`) holds the
  seat's facing; the drift acts only standing. After it, the headless world path at 30 / 60 / 240 / uncapped
  frames/s, street-bench-north.1 and south.1: **0.0 mm** for both bodies (`wcall.out`). Planted mutation: the drift
  restored = the runs above (25.0 mm), red. No bound changed, no generator or fit change needed for these two findings.
- [x] **One measurement path** (`sit_gates.gd`): bodies built as the client draws a person (`NPC.make_body`, seeded by
  id; the reference body by `NPC.make` at `Human.CANONICAL_HEIGHT`, as before), every placement through `_home()`, and
  the zones measured in the seat's frame from the pelvis point (`_seat_xf`, as the world's clip gate measures), so a
  body turning on the seat widens the measured zones. Records re-written (`c2`): 22 manifests, `cast/index.json`,
  `sit_zones.json`; the street art re-exported from them (`social-cafe-street.glb`; the back's setback 0.0836 →
  0.0837 m from the trunk zone the clavicle change moved; standards and seat front unchanged).
- Noted, not changed (outside this PR): the standing drift is still per frame, not per second (its rate depends on the
  frame rate while standing); the reference body is measured at `CANONICAL_HEIGHT` (1.767 m) while `SliceFigures`
  draws it at 1.72 m.
- [x] `uv run --locked pytest tools/character_pipeline`: **254 passed**.
- Pushed `2bf4a525` (F1 `44eeccb9`, then the fix and records).
- [x] **`--sit-points` items 1-3 and 5** on `2bf4a525` (`s14/items/`, windowed, normal slots): Market Town **PASS** (345
  rows, 0 FAIL, 0 places skipped), Social Café **PASS** (345), Lakeside **PASS** (667); the generated variant seeds 1
  and 2 **PASS** (345 rows each; the generator's rc 1 is its documented "no drawn seat" for the park benches the
  slice does not draw, A-17, judged by the gate). Seated-feet rows `cut` (legs reach no floor from the set) are counted,
  never passed (105 / 105 / 87).
- **First item-4 attempt (coordinator, under PRIORITY_ONLY, stopped):** every failure was an undrawn window (Market Town 41
  body runs with 1 of ~815 frames drawn, 9 partly drawn; Social Café 19 + 4); no clip or seat finding in any drawn frame;
  the 4 fully drawn runs, street-bench-north.1 among them, passed at 0.0 mm. Display and system sleep were held off; the
  pattern (~135 frames/s uncapped while undrawn, drawing coming back mid-run) is macOS not letting the window draw
  (another Space, a full-screen app, a lock), not the run itself. Not a verdict.
- [x] **Drawn-window wait and bounded retry (coordinator approved 2026-12-05)** in `slice_probe_seat.gd` and
  `clip_contact.gd`: before each body's play the probe waits for the window to draw (`SliceClipContact.await_drawing`:
  two process frames running each followed by `frame_post_draw`; at most `DRAW_WAIT_S` 120 s; a wait of 0.5 s or more
  is logged `WAIT`); a play not drawn (`undrawn`) is played again on a new body, `CLIP_TRIES` 3 plays in all (`RETRY`
  rows); still undrawn, it stays "unmeasured, not a pass"; `UNDRAWN_ABORT` 3 bodies running unmeasured stop item 4 for
  the world ("FAIL: item 4 stopped ... the window is not drawable"; later points `SKIP`, never passes). Run policy, not
  bounds; no bound changed. Planted mutation `--slice-seat-force-undrawn=<body,...|all>` (records no drawn frame).
  Evidence (`s14/retry/`, windowed, normal slot): gdparse **PASS (162)**; alba-ferreira forced: 2 `RETRY`, then
  unmeasured FAIL, while hugo-marchetti was measured (169 samples, deepest 0.0 mm), verdict FAIL as required; all
  forced: alba, alice, bob each 3 plays unmeasured, then "item 4 stopped", north.2 and north.3 `SKIP`, `clips STOPPED`,
  verdict FAIL as required. The runs also logged real waits of 2.0-2.7 s for the window to draw again.
- [x] **Item-4 run on `0f29ede8` (coordinator, PRIORITY_ONLY, `s14/item4/`): Social Café PASS** — rc 0, "all seat
  checks pass", 345 rows, item 4 44 body runs (cover groups), 15 points cut (never passes), 0 FAIL, no WAIT or RETRY.
  Market Town and Lakeside: **not a verdict** — item 4 stopped by the fail-fast after 3 bodies running stayed
  unmeasured ("the window drew no frame in 120 s"; Lakeside waits of 79 and 120 s): the window was not drawable for
  minutes while the operator worked on the machine. Variant generation rc 1 is the depiction tool's documented exit for
  the park's six sit points (no drawn seat; the repository's own `sit_point_depictions.py market-town` exits 1 with the
  same six `NO SEAT` lines; the park is not in the slice's depiction file), not a variant defect.
- **Proposed (to the coordinator, not applied):** item 4 needs a drawn window only because `SliceClipContact` records
  each pose on `RenderingServer.frame_pre_draw`; the animation, the fit, the IK and the skeleton advance on every
  processed frame whether or not the window draws (undrawn runs ticked ~815 frames), and the skinning is on the CPU.
  Recording in `skeleton_updated` (bones and node transform, after every modifier) and running `--sit-points`
  headless removes the window from the gate; the headless world-path tool (`world_clip.gd`) already reproduced the
  world's findings that way. To be shown equal to a drawn run before it replaces it; then item 4 in CI (Linux,
  headless, per-world shards, X-34f-2).
- [x] **DEVIATION (measurement method; coordinator approved 2026-12-05 as a bounded change; bounds and judged
  quantities unchanged): item 4 records in the skeleton's update and `--sit-points` runs headless.**
  - *Source checked* (Godot 4.7 class reference, `Skeleton3D`; `scene/3d/skeleton_3d.cpp` at `4.7-stable`):
    `skeleton_updated` is "emitted when the final pose has been calculated will be applied to the skin in the update
    process. This means that all SkeletonModifier3D processing is complete"; `NOTIFICATION_UPDATE_SKELETON` "is called
    once per frame in a deferred process"; in the source it runs `_process_modifiers()` (every modifier, each
    `process_modification`, the foot IK's `TwoBoneIK3D`, `FootTilt` and `LegAngularLimit` among them), then
    `emit_signal(skeleton_updated)`, then sets each skin bone from the same `global_pose` (`skeleton_bone_set_transform`
    ... `bonesptr[bone_index].global_pose * skin->get_bind_pose(i)`), then restores the unmodified poses. So a pose read
    in `skeleton_updated` is the pose the skin is drawn from; the node transform read there is after the frame's
    `_process` (the fit). `SliceClipContact` already read the bones there; it now also takes the node transform there
    and records the pose (one per processed frame; a second update replaces it), not at `frame_pre_draw`.
  - *Guard:* "every processed frame produced a skeleton update" (frames 1 .. ticked − 1), fail closed: "N of M processed
    frames produced a skeleton update; unmeasured, not a pass". Retry (3 plays) and fail-fast (3 bodies running) kept; the
    draw wait removed (`await_drawing` gone). Mutation `--slice-seat-skip-update=<body|all>` drops one update (frame 10)
    of each play: alba-ferreira 817 of 818 updated, 2 `RETRY`, unmeasured FAIL, hugo-marchetti measured (deepest 0.0 mm);
    all forced: item 4 stopped after 3 bodies, north.2 / north.3 `SKIP`, `clips STOPPED` (`s14/hl/mutA.log`, `mutB.log`).
  - *Launcher:* `--sit-points` runs headless; with `--slice-seat-shot-key=` (stills) it stays windowed on top.
  - *Settle rule (`Human.seat_settled_pose`):* also waits `Human.SEAT_XFADE_S` of time before accepting; counted in
    frames alone, ~300 frames/s headless read a body placed in one frame mid-fade (greta-novak north.3 −5.2 vs −0.7 mm
    windowed; after: −1.0). Unchanged at ≤ 50 frames/s (10 frames ≥ 0.2 s).
  - *Equivalence with the windowed Social Café PASS (`0f29ede8`), same points and bodies* (`compare_runs.py`): items 1-3
    345 / 345 contact rows, verdicts identical, |Δ| ≤ 4.6 mm (mean −0.09, sd 0.46; two windowed runs: ≤ 1.0 mm);
    seated feet 240 / 240, |Δ| ≤ 0.6 mm; item 4 44 / 44 body runs, deepest 0.0 / 0.0 mm per body (Δ 0.0), the lowest seat
    vertex |Δ| ≤ 0.7 mm. **Tolerance:** a contact row is one reading of the moving seated loop at the instant the settle
    rule stops, and the loop's own seat contact moves by up to 10-14 mm over a loop (the gate's `SitIdle`
    `seat_contact_mm`, e.g. finn-halvorsen 10.4 mm, wes-calloway 13.6 mm, `loop_spread.py`); the differences (≤ 4.6 mm)
    are inside that, and no verdict changed. Item 4's deepest values are compared exactly (0.0 = 0.0).
  - *Known FAIL reproduced headless* (`s14/hl/drift.log`; npc.gd's seated guard removed, then restored, `git diff`
    clean): alba-ferreira LeftLowerLeg **24.4-25.0 mm** into the bench standard at the end of `StandUp` at all six street
    points; hugo-marchetti did not clip in this run (his world finding came from a run with 605 of 859 frames drawn;
    `world_clip.gd` reproduced his 25.0 mm at 240 frames/s only: the drift's depth depends on the frame rate).
- [x] **Item-4 verdict, headless, normal slots, no PRIORITY_ONLY** (`s14/verdict/`, on the change above): Social Café
  **PASS** (345 rows, 44 body runs, 15 points cut), Market Town **PASS** (345, 44, 15), Lakeside **PASS** (667, 138,
  23), variant seed 1 **PASS** (345, 44, 15), variant seed 2 **PASS** (345, 44, 15); 0 FAIL, 0 RETRY; gdparse PASS (162).
  Cut points and pairs are never counted as passes.
- CI (X-34f-2): a draft for a small separate PR after #674 is with the coordinator (`s14/ci_seat_job_draft.md`).
- **Red team, 2026-12-06 (`_reviews/608-20261206-item4.md`): PASS-WITH-FIXES on `64bed6bf`** (skeleton_updated claim,
  fail-closed guard, cross-fade wait and "no bound changed" confirmed). Fixed:
  - [x] **F1 (must), fixed frame rates.** `mineworld-slice --fixed-fps=N` runs headless with Godot `--fixed-fps N
    --max-fps N` (command-line reference: "Force a fixed number of frames per second. This setting disables real-time
    synchronization"; `main/main_timer_sync.cpp` `advance_checked`: `p_process_step = 1.0 / fixed_fps`, physics steps
    accumulated from it in `advance_core`; `--max-fps` keeps game time to the wall clock the hosted server runs on).
    **The drift mutation** (npc.gd's seated guard removed, restored after, `git diff` clean) on Market Town's six street
    points (`s14/f1/drift_*.log`): **@60: not caught** (alba, hugo 0.0 mm: the per-frame drift is small at 60/s);
    **@240: caught, both bodies at all six points** — alba LeftLowerLeg 25.0 mm into the standard + 17.3-17.5 mm into
    the seat's front edge, hugo 25.0 mm + 15.2-16.9 mm (12 FAIL). The matrix as a whole catches both, which is why it
    runs at both rates. (The uncapped run was dropped from the matrix: its rate is the machine's, not reproducible.)
  - [x] **The item-4 verdict, fixed-fps matrix** (headless, normal slots, no PRIORITY_ONLY, `s14/f1/fps{60,240}/`):

    | world | @60 | @240 |
    | --- | --- | --- |
    | Social Café | PASS (345 rows; 44 body runs; 15 cut) | PASS (345; 44; 15) |
    | Market Town | PASS (345; 44; 15) | PASS (345; 44; 15) |
    | Lakeside | PASS (667; 138; 23) | PASS (667; 138; 23) |
    | variant seed 1 | PASS (345; 44; 15) | PASS (345; 44; 15) |
    | variant seed 2 | PASS (345; 44; 15) | PASS (345; 44; 15) |

    0 FAIL, 0 RETRY in all ten. Cut points and pairs never count as passes. (A first Social Café @60 started together
    with the @240 one was refused "seat occupied" by the shared hosted world in 12 s and was run again alone; same-world
    runs must not overlap.)
  - [x] **Per-frame accumulators, grep** (`+=`/`-=`/`*=` and `lerp`/`slerp`/`move_toward` without a delta in `npc.gd`,
    `human.gd`, `human_seat.gd`, `foot_grounding.gd`, `ground_contact.gd`, `posture.gd`, `seat_contact.gd`,
    `slice/figures.gd`, `slice/player_seat.gd`, `player.gd`): the drift (`npc.gd`, fixed while seated; standing it is
    still per frame) is the only per-frame *addition to a pose*. `FootGrounding`'s `bias` adds the residual left under
    the ground each frame, clamped: an integrator whose fixed point (no residual) does not depend on the rate, only how
    fast it converges. `Posture`'s head lag uses the wall clock (`Time.get_ticks_usec`), not game time: frame-rate free,
    but in a `--fixed-fps` run faster than real time it would lag differently; `Posture` is off while seated
    (`_enter_seat`). Neither changed here; both noted.
  - [x] **F2 (should), a fixed loop phase.** Items 1-3 read the seated pose at the seated loop's start
    (`Human.seat_loop_start`: the loop's play position wraps, read inside that skeleton update; every row says "at the
    seated loop's start", or that the loop did not wrap: none did). Windowed vs headless @240, Social Café
    (`compare_runs.py`, `bound_distance.py`): contact 345 / 345, |Δ| ≤ **1.3 mm** (was 4.6), mean −0.38 (one frame's
    granularity after the wrap), feet ≤ 0.5 mm; each row's distance to G-13's ±20 mm bound under both modes: nearest
    7.3 mm (wes-calloway, window-stools), modes differ 0.0 mm there; **0 rows refused** (no row nearer its bound than the
    two modes differ).
  - [x] gdparse PASS (162) (`s14/f1/gdparse.log`).
  - [x] CI draft revised: fps axis (60, 240), impact reach (#674's client prefixes + `systems/posture/` + all of
    `presentation/mineworld-default/3D/` and more), the required `test` gate judging `seat3d` when wanted (as farfield),
    timeout from these times (65 min). Not opened; with the coordinator.
- **Red team PASS on `c7374810`** (appended to `_reviews/608-20261206-item4.md`), with two additions, done:
  - [x] **Frame-rate invariance check** (`cast.py fps-invariance`, `mwcast/fps_invariance.py`, `tools/fps_invariance.gd`;
    tests `test_fps_invariance.py`): one standing and one seated person (`NPC.make_body`, hugo-marchetti, seat 0.45 m)
    advanced over the same game time at `--fixed-fps` 30, 60, 144, 240; at every whole second (frame `k * rate`, the same
    instant at every rate), inside the skeleton's update, node yaw and position and Hips, LeftShoulder, LeftFoot; the
    seated person's record starts on a whole second after its loop first starts over, where the loop is started again.
    Judged against @30: positions within `item.overlap.parts` (2 mm, the smallest contact bound the seat gate judges);
    yaw within two ticks of the standing drift's step (read from `npc.gd`: Godot's tick accumulator leaves each rate
    within one tick of the exact count, so two rates within two — first set at one tick, which flagged exactly that
    two-tick spread at @144 / @240, 0.0685 deg; corrected to the mechanism's two, recorded here); the seated person's
    yaw equal to its seat facing within the same. **Result `inv/final`: PASS** — standing ≤ 0.204 mm / 0.0685 deg,
    seated ≤ 0.668 mm / 0.0516 deg, seated turn 0.0000 deg at every rate. **Mutations, both red:** (m1) `npc.gd` as of
    `f8d76047` (the drift per drawn frame, seated too): 140 findings, standing 100.8 mm / 34.5 deg and seated 248.8 mm /
    40.7 deg apart @240, the seated person turned 4.5-16 deg; (m2) the drift per tick but not held while seated: 80
    findings, seated turn 3.6-8.9 deg. `npc.gd` restored (`cmp` with the saved copy).
  - [x] **The standing drift made frame-rate free** (`npc.gd`): the step now runs in `_physics_process`, once per tick
    of the engine's default 60 a second (unchanged step: what a 60 frames/s display drew), not per drawn frame. A
    standing person's heading no longer depends on the client's frame rate; the client's frame rate is not capped.
  - [x] **Claim** (narrowed per the red team, `_reviews/608-20261206-fps.md` F1): no clip at 60 and 240 frames/s (the
    item-4 matrix). Standing and seated idle poses of one cast body (hugo-marchetti) agree within 2 mm and two drift
    ticks at fixed 30/60/144/240 frames/s, sampled each second at the node, pelvis, left clavicle and left foot.
    Transitions, walking, the right side, the head and hands, and variable frame times are not checked (#702). The
    time a person takes to be seated is frame-counted and differs by about 2 s between 30 and 240 (`seated_from_s`
    8/7/7/6; #701). **The matrix again on the final code** (`s14/f1c/`): Social Café, Market
    Town, Lakeside, variant seeds 1, 2 **PASS at 60 and at 240** (345 / 345 / 667 / 345 / 345 rows; 44 / 44 / 138 / 44 /
    44 body runs; 15 / 15 / 23 / 15 / 15 cut; 0 FAIL). Two runs started while another hosted `--world` run was starting
    were refused at the join ("unknown seat", 87-115 s, no verdict) and were run again alone: **hosted runs must not
    start together** (any two worlds), a harness constraint, not a gate result. Times (wall s, two runs sharing the
    machine): @60 521-978, @240 956-1731.
  - [x] pytest `tools/character_pipeline` **257 passed**; ruff (pipeline config) on the new and changed files clean;
    gdparse **PASS (163)**.
  - CI draft: one rate per PR must be 240 (60 cannot see the class); the invariance check runs with every seat3d
    selection; timeouts from these times. With the coordinator; not opened.
- **Tidy pass (coordinator, 2026-12-06), on `b7a00835` plus this pass's changes** (`s14/x/`, `s14/sg/`):
  - [x] **The hosted-run race, fixed at its cause** (`mineworld-slice`): every hosted `--world` launch wrote
    `shots/slice/server.log`, so a run started while another was starting read the other server's join line ("unknown
    seat", "seat occupied"). Each launch now writes `shots/slice/server-<pid>.log`; the launcher's comment says the saves
    named by `--street` and `--bodies` are still shared. Check: Social Café `table-1.1` and Market Town
    `street-bench-north.1`, alba-ferreira, started together (both servers at 02:56:37, logs `server-52811.log` and
    `server-52812.log`): **both PASS**.
  - [x] **X-34f-2 red** (`xmut.py x2`: the seat gate's `depth <= 0` cut and the fit's `_seat_depth > 0` dropped, so the
    slide goes straight through the chair; `ci_godot.py slice --world=social-cafe --sit-points
    --slice-seat-points=table-1.1 --slice-seat-bodies=alba-ferreira --fixed-fps=60 --slice-seat-clips=all`, headless):
    **FAIL**, 1150 findings, "table-1.1 alba-ferreira SitDown frame 33: LeftLowerLeg 213.4 mm inside
    2/table_east_chair-w", "StandUp frame 37: LeftUpperLeg 127.2 mm inside the backrest", "SitDown frame 50:
    LeftLowerLeg 70.5 mm inside the seat's front edge". Restored (`cmp`).
  - [x] **X-S34-6 red** (`xmut.py x6`: `table-1.1`'s pelvis 0.20 m further along its displacement; same command without
    clips): **FAIL**, "table-1.1: no drawn seat under the pelvis at (6.34009, 0.29, -11.51764) (prop
    table.east.chair-w)". Restored.
  - [x] **X-S34-7 red** (`xmut.py x7`: `table-1.1`'s seat height +0.05 m): **FAIL**, "table-1.1 with alba-ferreira:
    contact 0.498 m, drawn seat 0.453 m, +45.3 mm". Restored.
  - [x] **The yaw bound pinned** (red team nit): `fps_invariance.PINNED_STEP_RAD` (0.0006); `drift_step` refuses any
    other step in `npc.gd` instead of widening the bound (test `test_a_larger_drift_step_is_refused_not_a_wider_bound`).
    pytest **258 passed**; ruff clean.
  - [x] **Issues:** #699 (Posture's head lag on the wall clock; the red team's note added), #700 (the reference body
    measured at 1.767 m, drawn at 1.72 m), #701 (time to seated is frame-counted: `seated_from_s` 8/7/7/6), #702 (the
    invariance check's coverage gaps).
  - [x] **`cast.py sit-gates` re-run on the final code** (red team, fps delta: the standing drift now steps 60 times
    a second at the gate's fixed 30 frames/s): 22 bodies **PASS, 19 pass / 25 cut / 0 miss**, sweeps 1-5 **PASS** (57/9,
    50/16, 59/7, 59/7, 56/10 pass/cut, 0 miss) — **no outcome changed**; against the recorded run (`c2`,
    `compare_sit.py`): no cut or set changed, the largest change of any recorded extreme 3.5 mm (wes-calloway's right
    leg zone in `SitDown.xfade`, the cross-fade out of standing, not a judged row), sweeps ≤ 0.9 mm (seated feet). The
    records are not re-written (they still pass check_cast; the differences are within the standing frames' drift).
  - §10's commit plan reconciled from this ledger (ticked and left unticked, with reasons, under §10's heading).
- **Red team on `d4bd160c` (`_reviews/608-20261206-final.md`): FAIL on R1 and R2; C1, C2, C5, C6 PASS(-WITH-NITS);
  coordinator: fix R1, R2 and the nits in one push.**
  - [x] **R1 (C4): a seated figure told to stand and leave stands up first, then walks** (`figures.gd`): the door walk
    of a going figure waits while its body is still sitting (`is_sitting()`), and `_on_settled("up")` moves the going
    node by the stand's offset as it does one in view. Regression check `scripts/checks/leave_rising_check.gd` (the
    red team's reproduction on the reference body; `client_sit_checks.rs`
    `a_seated_person_leaving_stands_up_before_walking`): **PASS** at fixed 60 (110 frames rising, node moved 0.0000 m,
    stood, walked into the door), 240 (450 frames) and uncapped (264 frames); on `d4bd160c`'s `figures.gd` it **FAILS**:
    "the node moved 2.199 m while the body was still getting up", "the body never stood before it was freed" (`s14/r1/`).
  - **R2 (C7): built, STOPPED before push on a blast radius outside the frozen scope.** `seat.contact` (20 mm, G-13,
    step-26 §6.1, inherited) added to `contact_tolerances.json` and `KEYS`; read by `clip_contact.gd` (`seat_m`, the
    file's existing reader), `slice_probe_seat.gd` (`_seat_mm`, from that reader; fails closed without it),
    `mwcast/sit_gates.py` (`SEAT`), `check_cast.py` (`SIT_SEAT`) and `sit_point_depictions.py`; `pose_sheet.gd` keeps
    its constant, pinned to the region by `test_tolerances.py`. pytest **259 passed**, `--self-test` PASS (53). But
    every recorded block names the tolerance file's SHA-256: adding a region makes all 22 bodies' `ground` (CC-9),
    `ground.arms` (CC-10, S36's) and `sit_gates` (CC-13) records "measured under other bounds", and check_cast fails.
    `cast.py ground` (no `--write`) on the same code does not reproduce the recorded `ground` blocks: 2052 differences
    besides the hash, every body's `arms` empty (`s14/r1/ground`, `compare_ground.py`), so re-recording with it would
    erase S36's arm records. A ruling is needed: (a) as ruled, with S36's owners re-recording `ground`/`arms` by their
    full pipeline; (b) G-13's region in a sit-owned data file (`sit_joint_ranges.json`, already read by the client and
    checked by CC-13), touching no other record; (c) each recorded hash covering only the regions its block reads
    (CC-9/10/13's scheme, S36's code). Recommended: (b).
  - [x] **R2 ruled (b) by the coordinator (2026-12-06); bounded discovery against I-34f-4, recorded.** I-34f-4 reads:
    "Every number comes from world data, the furnishings catalogue, the depiction file or the tolerance file". It does
    not name `contact_tolerances.json` literally; "the tolerance file" here has meant that file. G-13's bound now
    lives in **`clients/3d-spike/assets/characters/sit_joint_ranges.json` `seat_contact`** (20 mm, step-26 §6.1 G-13,
    with its rationale and source), because `contact_tolerances.json`'s SHA-256 is stored in every recorded `ground`
    (CC-9), `ground.arms` (CC-10, S36's) and `sit_gates` (CC-13) block: a region added there makes all 22 bodies'
    records stale, and S36's cannot be regenerated (#704). The coordinator accepts reading "the tolerance file" as
    the sit gate's own data file for G-13 (a wording deviation, his call; the red team confirms or objects in its
    re-check); the red team accepted (b) on three conditions, met:
    1. **One source, every reader:** `clip_contact.gd` (`JointAngles.seat_contact_m()`), `slice_probe_seat.gd` (through
       `SliceClipContact.seat_m`), `mwcast/sit_gates.py` (`seat_contact_mm()`), `check_cast.py` (`sit_seat_mm()`) and
       `sit_point_depictions.py` read it; `pose_sheet.gd` keeps its constant, pinned equal by `test_seat_contact.py`;
       `git grep` finds no other typed ±20 mm. CC-13 checks the file: `sit_ranges_failures` refuses it without a
       `seat_contact` bound and source.
    2. The reading of I-34f-4 is this entry.
    3. `sit_joint_ranges.json` is not hashed into the CC-13 blocks (they name `contact_tolerances.json`'s hash, which is
       back to `d4bd160c`'s file, unchanged); the sit records were re-written anyway on the final code (below).
    The held WIP's `contact_tolerances.json` region and `KEYS` entry are reverted. pytest **260 passed**; check_cast
    and `--self-test` (53) PASS; the depiction tool's output on Market Town is unchanged and its tests PASS.
  - [x] **The sit records re-written on the final code** (`s14/r2c/`; `cast.py sit-gates --zones --write`, through the
    slot, `uv run`): 22 bodies **PASS, 19 / 25 / 0**; against the recorded run (`/opt/homebrew/bin/python3.12
    compare_sit.py`): **0 cut/set changes**, largest change of a four-value recorded extreme 3.5 mm (wes-calloway,
    `SitDown.xfade` leg
    zone; the standing drift now per tick). **Every body's `ground` and `stand_gates` blocks byte-identical** before and
    after (`blocks_snapshot.py`, 22 bodies). check_cast PASS, `--self-test` PASS (53). The street art re-exported from
    the re-recorded zones (the back's setback 0.0837 → 0.0839 m). (A first `--write` crashed in the record path,
    `failures()` missing the new `seat_mm` argument; fixed, then this run.)
  - [x] **The zones, stated in full (red team re-check, note 2):** the 3.5 mm above covers the four-value extremes
    only. The per-band zone values (`*_bins`) moved up to **28.2 mm** (nils-aaltonen, `SitDown.xfade`,
    `leg_front_bins` band −10), and the furniture built from the zones moved **0.2 mm** (the street bench's back
    setback 0.0837 → 0.0839 m). A band keeps the nearest vertex inside a fixed 5 cm slice of height or depth, so a
    vertex that moves a millimetre across a band's edge changes which band's value it sets, by up to the band's
    width: the value jumps, the pose does not.
  - [x] **Note 1 (red team re-check): the R1 check now covers the stand offset.** `leave_rising_check.gd` records the
    drawn pelvis at every skeleton update and fails when it moves more than G-13's band (`JointAngles.seat_contact_m`,
    20 mm) between the last sitting and the first standing frame: **PASS** at 60 (0.0001 m) and 240 (0.0000 m); with
    `_on_settled`'s going-node fallback removed (`mut_offset.py`, restored after, `git diff` clean) it **FAILS**,
    "the pelvis jumped 0.468 m between the last sitting and the first standing frame (bound 0.020 m)" (`s14/n1/`).
    gdparse PASS (164).
  - [x] **C9 (red team R3, coordinator ruling): the docs made to match the code** (docs only, no gate re-run).
    Decision under CLAUDE.md §2.1(4): the code is right and the spec was stale. PRESENTATION.md §10 described
    `sit_point_depictions.py` as taking "the furnishing on each point's facing line: its key, the signed offset, the
    catalogue's seat height, else the 0.45 m bench default"; the tool measures the drawn place art with rays inside the
    gate's window, takes the first run within G-13's band, reads no catalogue, has no default and reports `NO SEAT`
    (its docstring, session 3). §10 now says so. ACCEPTANCE's VIS-POSTURE limitations: the stale "still finds a calf …
    so it is not in CI yet" replaced (item 4 passes on all five targets at 60 and 240; not in CI only pending seat3d);
    the seat set stated per body (at 0.45 m elin-berg and greta-novak take the stool set, hana-sato the chair set, none
    reaching the floor from it) and the 0.689 m seat cut for all 22 bodies. Nits: ARC-147 gains a dated line that
    D-s6-1 was ruled; "a resident" replaced by "a Person the world runs" (CORE_CONCEPTS' term). The two doc-check gaps
    are filed as one issue, #705. C9 Review ticked.
  - [x] **Issue #704** (S36): `uv run --locked python tools/character_pipeline/cast.py ground --out <dir>` (no
    `--write`) differs from the recorded CC-9/CC-10 blocks in 2052 places besides the hash, every body's `arms` empty.
    **Corrected 2026-12-06 (coordinator; the S26-ac lane's diagnosis, `_evidence/s26ac/i704/`): a defect on this
    branch, not S36 drift.** Two causes on #608: (1) `mwcast/pose_sheet.py` `COPIED` lacked `scripts/skin_arrays.gd`
    and the sitting libraries (`sit_{chair,stool}_lib.glb`, `.import`, `.json`), so the scratch project did not
    compile (`SkinArrays` not declared, `pose_sheet.gd` failed to load, `sit_chair_lib.glb` not found) and the probe
    still wrote `ground.json`; (2) found once it compiled, the bodies still stood static: #608's state machine left
    `Start` by an ENABLED transition, so a body nobody sat or stood stayed in its rest pose. Fixed: `COPIED` gains the
    seven files; `Start` → `move` is an AUTO transition (`human.gd`). On this branch, `uv run --locked python
    tools/character_pipeline/cast.py ground --out <dir> --only vera-lindgren hugo-marchetti` (through the slot) now
    runs with no script error and no missing resource and reproduces the recorded `ground`, `ground.arms` and
    `stand_gates` blocks with **0 differences, hash included** (`s14/i704b/`). After the start fix: the 22-body sit
    gate unchanged (0 cut/set changes, every recorded extreme 0.0 mm different), `leave_rising_check` PASS, and
    `fps-invariance` PASS with the standing person now playing its loop (standing ≤ 0.831 mm, 0.0685 deg; the earlier
    runs' standing person stood in its rest pose, so they checked only its heading drift; the seated person, placed by
    `sit_on`, played its loop throughout); Social Café item 4 @240 PASS (345 rows, 44 body runs). #704 corrected and left open for the tooling half (fail closed on a broken
    build), which the S26-ac lane is adding on its own branch; not done here. **Pipeline commands run under `uv run
    --locked`**: the system `python3` lacks numpy and libigl, and without libigl the arm columns are silently zero.
  - [x] **Clip matrix @240 on this working tree** (R1, R2's reading of `seat.contact` = 20 mm): Social Café, Market
    Town, Lakeside, variant seeds 1, 2 **PASS** (345 / 345 / 667 / 345 / 345 rows; 0 FAIL; `s14/f1d/`).
    **Again on the final tree** (R2 option (b), the re-written sit records and the re-exported street art;
    `s14/f1e/`): Social Café, Market Town, variant seeds 1, 2, Lakeside **PASS** at 240 (345 / 345 / 345 / 345 / 667
    rows; 44 / 44 / 44 / 44 / 138 body runs; 0 FAIL); `leave_rising_check` @60 PASS; gdparse PASS (164).
  - [x] Nits: `clip_from_bvh.py` takes the standing library's action by its exact name (`STAND_ACTION`), refusing
    any count but one; `Posture.seated()` (hand-authored, uncalled) deleted; the launcher's `--street` and `--bodies`
    scratch saves are per launch (`street-save-<pid>`, `bodies-save-<pid>`), and at exit a passing launch's server log
    and every scratch save are removed (`launch_cleanup`); the sit-gates comparison is the Python 3.12 run
    (`/opt/homebrew/bin/python3.12 compare_sit.py`: 0 cut/set changes, largest recorded-extreme change 3.5 mm; the
    red team's re-run agrees; the crashed `python3` line is void).
  - **Size growth (new debt, disposition):** `human.gd` 831 → 903 lines (main → branch; the seat code moved out to
    `human_seat.gd`, 743, but the fit's call sites, the seat set and the reach stayed: split further only with the
    `HumanSeat` boundary below, follow-up); `slice_link.gd` 983 → 1024 (the player's seat hold, `press_e`,
    `adopt_server_position`: kept, the player seat's own logic is in `player_seat.gd`); `check_cast.py` 862 → 1178
    (CC-13 and its self-test cases: the largest growth; CC-13's judging should move beside `mwcast/sit_gates.py`, which
    it already imports, follow-up). `HumanSeat` reads `Human`'s private fields (`_inst`, `_tree`, `_ground`, `_feet`,
    `_posture`): **new** debt of this PR (the extraction moved code, not the boundary; S34-f's own split), recorded
    for a follow-up that gives `Human` a seat-facing interface.
- **Red team final review on `e82596c3`: FAIL until R1, R2 (coordinator ruling: one push, with the merge of main and
  the seat gate failing closed on unbuilt bodies).** The frozen-standing defect was in the game: from `3599f0dd7`
  (2026-11-29) to `e82596c3` the body's state machine left `Start` only on a travel, so every person built by
  `NPC.make_body` and never seated stood in its rest pose, standing or walking (0.04 deg from rest).
  - **Which earlier PASS claims were weakened (taken with frozen non-sitting bodies), and which stand:**
    - Weakened: item 4's matrix (every run before `e82596c3`: the walk-in to the point and the cross-fade into
      `SitDown` started from a frozen pose); `leave_rising_check`'s walk to the door (the walk was a frozen glide);
      the walk part of AC-34f-1 (`client_3d_sit_observer`: the sitter's walk to the seat); the standing half of
      `fps-invariance` (it compared rest poses: only its heading drift was checked); the stills and clips of this
      branch since 2026-11-29 that show bystanders or walk-ins. All re-taken on the final head below.
    - Stand: the 22-body sit gate (every body is seated by `sit_on` / `premeasure`, which travel the machine; on the
      final head every recorded extreme changed by at most 0.3 mm, no cut or set changed), items 1-3 and 5 (seated
      bodies), the sitting clips' joint, clavicle and G-13 rows, and the seated half of `fps-invariance`.
  - [x] **R1: `scripts/checks/stand_animates_check.gd`** (`client_sit_checks.rs`
    `a_standing_and_a_walking_person_animate`): the reference body and a cast body (the first buildable look), at
    gait 0 and at `Player.WALK_SPEED`, built by `NPC.make_body`, must be in `move` and drawn at least 1 deg from their
    rest after 10 frames, the pose read between updates (what the animation wrote). The line: frozen bodies read
    0.04 deg, moving ones 79.8-86.8 deg (the red team's probe and this check agree); 1 deg is 25 times the one and an
    eightieth of the other. **PASS** on the fix (reference 79.77 / 86.82 deg, alba-ferreira 79.80 / 86.82 deg, all in
    `move`); **FAIL** on `a2ef2430`'s `human.gd` ("Start never advances": every case in `Start`, 0.04 deg).
    `fps-invariance` is no longer vacuous: each standing row carries the machine's state and the animation pose's
    distance from rest, and fails unless `move` and at least 1 deg (`STAND_OFF_REST_DEG`); **PASS** on the fix,
    **FAIL** on `a2ef2430`'s `human.gd` (24 findings, "not in its standing loop ... 0.040").
  - [x] **The seat gate fails closed on bodies it could not build** (the CI lane's A/B on `e82596c3`: with the cast's
    files as LFS pointers, Social Café @60 seated 2 of 22 bodies and printed "all seat checks pass"):
    `SliceProbeSeat.requested_bodies` lists every requested character, and one with no buildable body FAILS by name
    with why (missing files, an LFS pointer) and how to fetch; a subset is only the explicit `--slice-seat-bodies=`
    (a name the pack lacks fails too); the run prints how many bodies were requested and how many were not built.
    `--sit-points` and `--seat` share the probe. `scripts/checks/seat_bodies_check.gd` (`client_sit_checks.rs`
    `the_seat_gate_fails_a_body_it_could_not_build`) builds one cast body whose glTF is an LFS pointer: **PASS** (the
    body missing, the pointer named); with the old silent skip planted it **FAILS** (4); end to end, `--sit-points`
    asking for `alba-ferreira,no-such-body` gives "1 SEAT CHECKS FAILED". **Every #608 matrix result must state
    "0 bodies not built"** (the run's `bodies N requested, 0 not built` line); the final matrix below does.
  - [x] **Main merged twice** (`4246a6df`, then `e840a4fa` with #717): main's neck gate took CC-13 and PIPELINE
    §15.3, so the sitting gate is **CC-14**, PIPELINE **§15.4** (check_cast keeps both; the self-test counts 62 cases);
    `pose_sheet.py` keeps main's `hand_pose.gd` beside #608's staged files. The matrix and every check below ran on the
    merged head (`11731c55` plus the fixture re-pin below; `s14/r2last/`).
  - [x] **R2: the re-runs on the merged head, standing bodies moving.** Item 4, hosted runs one at a time, cover
    groups; every run printed **"23 requested, 0 not built"**:

    | world | @60 | @240 |
    | --- | --- | --- |
    | Social Café | PASS (345 rows; 44 body runs; 15 cut; 0 not built) | PASS (345; 44; 15; 0) |
    | Market Town | PASS (345; 44; 15; 0) | PASS (345; 44; 15; 0) |
    | Lakeside | PASS (667; 138; 23; 0) | PASS (667; 138; 23; 0) |
    | variant seed 1 | PASS (345; 44; 15; 0) | PASS (345; 44; 15; 0) |
    | variant seed 2 | PASS (345; 44; 15; 0) | PASS (345; 44; 15; 0) |

    0 FAIL in all ten; no clip failed with animated walk-ins. Also on this head: `stand_animates_check` PASS;
    `fps-invariance` PASS (FAIL on `a2ef2430`'s `human.gd`); the 22-body sit gate PASS 19 / 25 / 0, 0 cut/set changes,
    largest recorded-extreme change 0.3 mm; **AC-34f-1** (`cargo test -p mineworld-cli --test client_3d_sit_observer --
    --ignored --test-threads=1`) **PASS (2)**, the sitter's walk to the seat with moving bodies (a first parallel run
    failed on the harness, two tests sharing one scratch, "already in use by another test in this process"; one thread
    is how the suite runs); `client_sit_checks` (same flags) **PASS (7)**, `stand_animates_check`, `seat_bodies_check`
    and `leave_rising_check` among them; `cast.py ground --only vera-lindgren bob-achterberg` passes #717's positive
    check and reproduces the recorded blocks but for main's new `neck.stand_change_mm` field (which the records do not
    carry yet, as on main). **#717 note (not #608):** its positive check refuses hugo-marchetti, "the Stand loop did not
    move", because his rest, stand lowest and stand highest read 0.0 mm; his recorded block on main reads the same, so
    main refuses him too: a false positive in #717's check.
  - [x] **The S34-B seat fixture re-pinned** (`tools/cli/tests/fixtures/seat-surfaces.json`, `station/pieces.gd`'s
    SHA-256): `sit_pose_check` failed "measurement source unchanged: clients/3d-spike/scripts/station/pieces.gd" since
    `bd989553` (the bench's seat front from the measured shins). The seat surfaces do not move: the bench row draws its
    full seat whenever the zones' front is at least half the seat depth, and the one measured seat height reads 0.2429 m
    against 0.21 m (`front_check.py`); the slats and seat heights are unchanged, as at the last re-pin (`0bbd1ed4`).
  - [x] **Stills retaken** on this head (shadowed, normal render cost; standing bodies moving):
    `mineworld-worktrees/_evidence/s34f-retake-20261206/` — `{vera-lindgren,elin-berg,greta-novak,hana-sato}-street-bench-north-2{,-side}.png`
    (Social Café's street-bench-north.2 review camera) and `lakeside-square-wide.png`, `lakeside-tree-bench-east-2.png`
    (Lakeside's square from tree-bench-east.2, the bystanders on the pier standing in their loop).
  - [x] **R3, the clip plays (red team, re-check of `0479b908`).** The red team's mutant, a body held in a clip
    pose with the locomotion `Rate` scale at 0, is in `move` and drawn 80-87 deg off its rest, so it passed both
    `stand_animates_check`'s one-degree condition and `fps-invariance`'s standing half. Added to both a
    playback-advance condition on the clip itself, summed per frame with `fposmod` over the clip's length (the S26-ac
    lane's reading): `stand_animates_check` reads `parameters/move/Locomotion/<clip>/current_position` for Stand
    (gait 0) and for Walk (1.45 m/s), each on its own clip, over `WINDOW_S` = 0.5 s of game time after the existing
    checks, and requires an advance of at least `ADVANCE_SHARE` = 0.5 of the time; `fps_invariance.gd` records the
    Stand clip's advance over the second before each row (`stand_advance_s`), and `fps_invariance.judge` requires
    `STAND_ADVANCE_SHARE` = 0.5 s per row (a unit test plants a held clip). **Window and line, from measurement**
    (`_scratch/s34f/s14/r3/`): healthy, Stand advanced 0.502-0.503 s in 0.502-0.505 s (share 1.00), Walk 0.703 s in
    0.502-0.504 s (1.39-1.40, the gait's rate above the authored walk speed); fps-invariance rows 0.93-1.00 s per 1 s at
    every rate (0.93 the first row at @30, counted from frame one); the mutant 0.000 everywhere. Half a second is
    shorter than either clip (no frame wraps twice) and gives an advance three orders above float noise; one half is
    the line between the two measured states, not a rate criterion. Half a loop was not used: the advance plus the
    bone off rest is shown. **Mutant runs** (`sed` of `human.gd`'s `Rate/scale` write to `0.0`, restored after,
    `cmp` equal): `stand_animates_check` FAIL, 4 (both bodies, Stand and Walk, "advanced 0.000 s"), head PASS;
    `fps-invariance` FAIL, 24 findings (every standing row at every rate, "its Stand clip did not play"), head PASS
    (table unchanged: standing 0.831 mm / 0.0685 deg worst, seated turn 0). gdparse 169 scripts, 0 failed.
  - [x] **AC-34f-1 test isolation.** The two scenes shared one `SaveDir` and scratch names
    (`s34f-sit-observer{,-done,-steps}`) and only `--test-threads=1` kept them apart. Every scratch is now named after
    the scene's world (`s34f-sit-observer-<world>{,-done,-steps}`), so the two tests never share a directory. Clippy
    `-D warnings` and fmt clean on the test; the Godot run itself is not repeated locally (R-LOAD-1; CI's seat3d job).
  - [x] **The red team's re-check of `0479b908`** (`_reviews/608-20261206-final.md`, appended): FAIL until R5 and R6.
    **R5** (a body in `move` but static, mutant M2: `human.gd`'s `Rate/scale` written as 0) is the R3 item above,
    closed by the playback-advance condition, with the measured table there: healthy Stand 1.00, Walk 1.39-1.40 of the
    0.5 s window, fps-invariance 0.93-1.00 s per 1 s; M2 0.000 everywhere, `stand_animates_check` FAIL 4 and
    `fps-invariance` FAIL 24. The red team proposed a pose difference over 0.5 s instead; the clip's own advance was
    chosen (coordinator's instruction, the S26-ac lane's reading) and kills M2 alike.
    **R6** (the gate's own fail-closed count was uncovered; mutant S2 removes `_fails += 1` in
    `SliceProbeSeat._bodies`): the gate's summary is now one function, `_seat_verdict()`, which also sets the mode's
    exit status to 1 on any counted failure (before, the status rested only on the `FAIL:` line the verdict log
    scrapes). `seat_bodies_check` drives the gate itself (`_gate`): a seat probe takes its bodies from the pointer
    binding with every body requested, as the gate runs, and its counted failures, verdict and `_exit_status()` must
    be failed beside the seated town figure. Head: `GATE bodies ["town-figure"], 1 counted failures, verdict 1, exit
    status 1`, PASS. **S2** (`_scratch/s34f/s14/r6/`, the one line removed, restored after, `cmp` equal):
    `0 counted failures, verdict 0, exit status 0`, `seat_bodies_check: FAIL, 2`. **The body count is a parsed
    result** wherever the gate is judged: `scripts/ci_godot.py` `seat_bodies_failures` requires exactly one
    `bodies N requested, M not built` line with N > 0 and M = 0 on every `--sit-points` run (`judge_probe(...,
    seat=True)`), else FAIL, whatever the summary line says; four self-test cases (all built PASS; one unbuilt FAIL
    though the summary passes; none requested FAIL; no count FAIL), `--self-test` passed. `ci_layer.py`'s stale
    comment ("reported SKIP") corrected. The CI lane was told its prepared `ci_seat3d.py` `judge()` still matched
    "SKIP ... no body"; it now requires the same (one bodies line, N > 0, M = 0, no `FAIL` line, no `FILTERED` line,
    one `all seat checks pass`, exit 0; 11 self-test cases; local commit on `ci/seat3d`).
    **Nits:** `seat-surfaces.json` `source_sha256` now carries `clients/3d-spike/assets/characters/sit_zones.json`
    (it shapes bench seats through `pieces.gd`'s zones); `sit_pose_check` PASS with it. Why the seat surfaces are
    unchanged, the algebra (`station/pieces.gd` `bench_row`, D = `SEAT_DEPTH` = 0.42 m): `ahead = min(D/2,
    seat_front)`, `seat_d = D/2 + ahead`, slat k at `seat_z + D/2 - seat_d (k + 0.5)/3`, width `seat_d/3 - 0.012`, and
    the leg end `min(leg.y, ahead - (D/2 - leg.y))`; with `seat_front` >= D/2 (measured 0.2429 >= 0.21) `ahead = D/2`,
    so `seat_d = D`, every slat and the leg end equal the unshortened bench's. The design body's CC-13 mentions of the
    sitting gate (§5.3's clavicle and hip-flexion rows, §15's first record) are annotated "renumbered CC-14"; later
    ledger mentions are historical. AC-34f-1's per-scene names: the item above. gdparse 169 scripts, 0 failed.
  - [x] **CI red at `ec19501e3` (run 47716606413), fixed; origin/main merged (#738).**
    - `fast` failed at `scripts/check_quit_paths.py` (#609, merged on main after this branch's last merge): 11
      direct `quit(...)` in this PR's checks and tools (`leave_rising_check`, `seat_bodies_check`,
      `seat_measure_check`, `stand_animates_check`, `fps_invariance.gd`, `sit_frames.gd`, `sit_gates.gd`) now
      `await SliceQuit.when_drained(self, <code>)`; the check passes (137 scripts), its self-test 31 cases. The log's
      "CAST CHECK FAILED (nobody perceived)" and "CONVERSATION CHECK FAILED (...)" lines are not that step's: they
      are the negative cases of the probe-verdict regression (`tools/test_probe_verdict.gd`), which ended "all
      verdict regression checks pass" in the same job.
    - The python layer failed at `ruff check tools/character_pipeline` (three lines over 110 in `pose_sheet.py`
      and `sit_gates.py`, from the main merge) and, behind it, `ruff format --check` (3 files) and `pyright`
      (82 errors, all in this session's code: `fps_invariance`'s untyped JSON records, two untyped
      `monkeypatch` parameters, one `dict.get` in `sit_gates.zero_failures`). The probe's record is now parsed at
      the boundary into typed `Sample` / `Record` dataclasses (`parse_record`; a missing or mistyped field is an
      error, never a default, with a test); `judge` and `table` take `Record`; the tests set `sys.path` through
      the typed `monkeypatch.setattr`. Local: ruff check and format clean, pyright 0 errors, pipeline tests
      287 passed, `ci_godot.py --self-test` passed.
    - Merged origin/main (#738, `fix/cast-ground-stand-animated`): no conflict. #738's accessor
      `Human.stand_clip_position()` is kept as merged (it reads both paths); `stand_animates_check` and
      `fps_invariance.gd` now read the Stand clip through it (one reader), Walk at its blend point. The S26-ac
      lane is told to drop main's old `parameters/Locomotion/...` path.
    - On the merged head (`_scratch/s34f/s14/merge738/`): gdparse 169, 0 failed; `stand_animates_check` PASS
      (Stand 1.00, Walk 1.39-1.40), `seat_bodies_check` PASS (gate 1 / 1 / 1), `leave_rising_check` PASS,
      `seat_measure_check` PASS, `fps-invariance` PASS (table unchanged); M2 again: `stand_animates_check`
      FAIL 4, `fps-invariance` FAIL 24; `human.gd` restored, `cmp` equal.
  - [x] **CI red at `afa5ac954` (run 47762706895), the client rules (CLAUDE.md §4 rules 3, 15), fixed in the code.**
    `tests/acceptance/tests/client_rules.rs` failed on every OS (#608's client scripts had not met it on a run
    since they were written). No rule is widened; each finding is fixed where it is, or admitted through the
    rule's own list where the file is the client's request builder, as the 2D client's is:
    - I-e-4, `slice/furnishings.gd` read the posture component `sit-points` itself: it now reads
      `MineWorldSitRule.disclosed_of(obs)`, the shared sit module (the place is the observer's, as before).
    - `slice/intents.gd`'s `walk-step`, `sit`, `stand`: the 3D client's one request builder, admitted in
      `ACTION_LITERALS` with the 2D `intents.gd`'s reasons (the shared chain's constants; one stride of a planned
      walk). Admissions 42 -> 44.
    - `human_seat.gd` (8 lines) and `stand_animates_check.gd` named the animation state `"move"`: the state is
      now `Human.MOVE_STATE`, named once in `human.gd` (admitted there, its reason updated); the stale
      `human.gd` `"sit"` admission (the AnimationNodeTransition input this PR's state machine replaced) is
      removed, so it no longer admits nothing.
    - `slice_probe_sit.gd`'s seat dictionary key `"stand"` (where the probe walks to) is `"approach"`.
    - Rule-named declarations that are measurements, not server rules: `clip_contact.gd` `REACH_M` ->
      `AROUND_M` (how far around a seat drawn triangles are taken), its local `reach` -> `rings` (grid cells
      searched); `human_seat.gd` `_seat_reach` -> `_take_seat_m` (the seat height a take reaches).
    - Local: `client_rules` 13/13; the `mineworld-acceptance` crate all pass; gdparse 169, 0 failed;
      `stand_animates_check`, `leave_rising_check`, `seat_bodies_check`, `seat_measure_check` PASS
      (`_scratch/s34f/s14/rules/`).
    - **Windows python 1/3, `test_play_sit_mcp.py::test_an_agent_sits_and_stands[lakeside]`: not this PR.** The
      server offered `sit` at long-table.2 `target_unavailable` while the view showed it free (seated points
      long-table.3 and long-table.1): an offer/view disagreement in the server and agent path. #608 changes no
      file that path reads (`git diff origin/main` over `systems`, `worlds`, `entities`, `cognition`,
      `clients/agent`, `tools/cli/src`, `crates`: only presentation files, the 3D client's cast manifests,
      depictions and two other worlds' sit-point depictions). The same case on Windows in the last 60 CI runs:
      PASSED in 7 runs on other branches (2026-12-06 23:27 to 2026-12-07 06:51, among them `ci/cache-trim`
      and `mvp0/pr-s33h` beside this run), FAILED only in this run; market-town and social-cafe passed in the same
      job. Recorded as a flake, for the CI lane; a re-run of the job is the check.
- Superseded: "Ready for item 4, alone" below; item 4 no longer needs the machine alone.
- **Ready for item 4**, alone (decision (d)): `_scratch/s34f/s14/run_item4.sh` (`CAST_PRIORITY=1`; the three worlds with
  `--slice-seat-clips=groups`, then the variant seeds 1 and 2). No item-4 run in this session. No server, contract,
  System or `clients/shared/sitting/` change. Remote CI: not consulted.

## 16. A loop that ends as it starts (item 39, #1058)

`DESIGN FROZEN (operator approved 2026-12-29, item 39)`

The operator's words: "全部同意", and "我看了 [the progress page] 方向基本都同意，但是要注意generic
不要hardcode". The item, as shown there: the recording of sitting on a chair may have the difference of about 6° between
its last and its first frame spread over the whole stretch, for this stretch only, and the licence notice says that it was
changed.

**The fault.** `SitIdle` of the chair's set starts over about every half second. Its two closest poses differ by 5.75° at
the head joint alone and by 9.7° at the drawn head, all in one frame. 45 stretches of the take were tried; none is still enough
to be played there and back, as the stool's is.

**What changes in earlier rulings.** "Every frame of sitting comes from a recorded take" and "a take is never edited" (I-34f-7,
§5.1): a spec may now ask for this one correction. No other edit of a recording becomes possible.

**The mechanism, for any clip.** An action of a clip spec (`tools/blender/clips/<name>.json`) may name `spread_step_deg`:

| Field | Type and unit | Default | Meaning |
| --- | --- | --- | --- |
| `spread_step_deg` | number, degrees, above 0 and below 180 | absent: nothing is spread | the largest turn of one joint that may be spread over this loop |

It stands only beside `loop: true` and not beside `there_and_back`, which already ends as it starts. For every joint the
builder takes the turn and the shift that lead from the last frame's pose to the first's, and gives frame *i* of *n* the share
*(i − 1)/(n − 1)* of it. The first frame stays as recorded, because the client reads a seat's reach there. A joint whose step is
larger than the named angle stops the build. The builder knows no clip, take or seat by name.

The chair's `SitIdle` asks for 6.0: what the operator approved, and what it needs (5.75°). **Approved for this clip only.** The
builder is general; another clip that asks for it needs the operator's yes.

**Consequences.** `sit_chair_lib.glb` is built again. The sitting gates and the zones are measured again on it, with no bound
changed. `KNOWN_DEG` of `head_lag_check.gd` goes, so the check holds the chair to the same limit as everything else.
`LICENSE.cmu-mocap.txt`, `DEP-166` and `docs/HUMANOID_PROFILE.md` say what was changed. No save, contract or client code changes.

**Acceptance.**
1. The method is tested on a made-up joint track that belongs to no clip of the library, with other step angles and lengths: the
   track ends as it starts, the first frame is unchanged, and no frame moves by more than the step. A step above the named angle,
   and a spec that asks for it wrongly, are refused.
2. Every committed library whose spec asks for a closed loop ends as it starts, found by reading the specs, not by naming clips.
3. The builder is run with a spec of another name on the other take, and does the same.
4. Over all committed specs, the only action that asks for `spread_step_deg` is the chair's `SitIdle`.
5. `head_lag_check` passes on chair and stool at 60, 90 and 144 frames per second without an exemption, and fails on the old clip.
6. The sitting gates pass on every body, with the bounds of today.
