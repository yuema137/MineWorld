# PR S36-P7: choose where a foot lands (presentation only)

**Lifecycle:** `DRAFT`. No implementation before a `DESIGN FROZEN` header from the operator and a filled execution
contract (§11).

**Issue:** #1002, option 3. **Builds on:** `pr-s36-p4-foot-grounding.md`, `pr-s36-p4b-colliders-jog.md`, `DEP-144`.
**Depends on:** the order repair (#1016) and the repaired course check, because both change the numbers in §2.
**Audit base:** `origin/main @ eec86c651`.

---

## 1. Goal

A person in the 3D client walks with a clip recorded on a flat floor. Nothing decides where a foot will land. A foot
therefore lands wherever the clip puts it, also half over a kerb.

Example. Vera walks toward a kerb 0.10 m to 0.15 m high. Her left foot lands with 2 to 11 mm of the toe over it.
`FootGrounding` takes the highest ground under any of nine points of the sole, so it lifts the whole foot to the
kerb's height: 103 mm above the road she really stands on.

After this PR her step is a little shorter or longer. The whole foot lands on the road or on the pavement, and on its
way there it goes over the kerb and not through it.

## 2. What is wrong today (measured)

| What | Where | Number |
| --- | --- | --- |
| Planted foot-frames past the bounds, foot within 0.35 m of a kerb or stair edge | Course, seed 1, 22 people | 50 of 126 |
| The same on plain floor | 24 m floor, 16,596 frames | 0 |
| A planted foot held up at a kerb | Hana, High Street | 150 to 208 mm for 7 frames |
| A swinging foot inside a kerb or a step | High Street | up to 180 mm |

No check judges the swinging foot (`mwcast/feet.py`: "a swinging foot is not judged").

**What the code does** (`clients/3d-spike/scripts/foot_grounding.gd`):

- `find_ground` casts nine rays per foot in every physics tick, from where the foot was last drawn. It knows the ground
  under the foot now, never the ground where the foot will land.
- A foot counts as planted when it drifts slowly. That is seen only after it has landed.
- Only a planted foot gets the IK. The swinging foot follows the flat clip, whatever is in its way.
- `GroundContact` sets the hips from the lower of the two grounds.

## 3. Scope

**In:** the walk and the jog of every drawn body, the people and the player alike: where each foot lands, how it
travels there, and the hips' height that goes with it. A check for the swinging foot.

**Out:**

- Stair and kerb clips (#1002's later step). They come after this PR, because a clip does not decide where a foot
  lands.
- The uneven patch (59 of the 126). Its bumps are smaller than a foot, and choosing another landing place does not
  remove them. Reported before and after, not promised.
- Sitting, standing up and shoves: the planner is off there, as in §5.6.
- Any change of a person's speed, path or position. The server is not touched.

## 4. What could be reused

| Candidate | What it gives | Verdict |
| --- | --- | --- |
| **Godot 4.7.2 (ours) and 4.8** | `TwoBoneIK3D` and other IK solvers, `LimitAngularVelocityModifier3D`, bone constraints. The 4.8 class list adds `BoneSpaceAdjuster3D`. No class there plans a footstep. | **Adopt** the solvers, as today. They move a leg to a target; they do not choose the target. |
| **Johansen 2009, chapter 7** ("Automated Semi-Procedural Animation for Character Locomotion") | A published method: predict each footprint, ground it by heel and toe, lead the swinging foot along a curve that clears the ground, set the hips from the feet. Works with ordinary clips. | **Adopt the method** (§5). |
| Its Unity implementation (Locomotion System, C#) | The same method as code for another engine | Read for understanding only. No licence has been checked and no code is copied. |
| **Option 4 of #1002:** a rule for how much of the sole must be supported | About 50 lines in `FootGrounding` | Rejected alone. The foot then goes through the edge instead of floating over it, and the share would be a number of our own. |
| **Option 5: motion matching** (`GuilhermeGSousa/godot-motion-matching`, MIT) | Picks recorded motion that fits the path | Rejected for this. It is a native extension for three platforms, it needs recordings with root motion, and by its description it does not choose footholds. It can be judged again with the stair clips. |
| `mrqasuka/godot-motion-matching` | Foot placement ported line by line from an Epic rig | Rejected: it needs Epic's content. |
| `SeaKrill/Godot-Foot-IK` (MIT) | A sample that puts a foot on the ground under it | Rejected: `FootGrounding` already does this. |
| Unreal's Foot Placement node | Plants and locks feet, moves the pelvis | Another engine. It confirms the split used here: a plan, then a pelvis height, then an IK solver. |

**Are we reinventing a wheel?** The solver, the rate limit, the rays and the clips stay Godot's. Only the choice of the
target is ours, because no add-on for Godot that does it was found (GitHub, the asset library and the web, searched
2026-12-27).

**Are we forcing a wheel that does not fit?** The method was made for one body moved by a game's own velocity. Ours
follows an authoritative position, so the root must never wait for a foot (§5.5).

A `DEP` record is written with the first commit. `DEP-144` stays in force.

## 5. Design

A new part, `scripts/foothold_planner.gd` (`FootholdPlanner`), owned by `FootGrounding`. It answers one question per
foot: where is this foot's next footprint, and where is the foot on its way there? `FootGrounding` keeps the IK, the
tilt and the hips.

### 5.1 What a clip says about its feet

For each body and for `Walk` and `Jog_Fwd`: when each foot is on the ground (a start and an end, as shares of the
cycle), and where it then stands relative to the body. The pipeline measures both offline with the body's own support
points and G-8's drift rule, as it already does for the arms (`cast.py arm-bake`). The result is a table beside the
body with a hash of its inputs, which `scripts/check_cast.py` verifies. Nothing is typed by hand for a body.

A body whose table is missing or stale has no planner. It keeps today's grounding and is named once in the log.

### 5.2 Where the foot would land

At the moment a foot leaves the ground, and again when the speed or the direction changes:

```text
time left  = until this foot's next contact, from the clip's position and rate
body then  = drawn position + drawn velocity x time left, turned as the body is turned
natural    = body then + the clip's stance place for this foot
```

The drawn velocity is the one the client already gives to `Human.set_gait`. A figure walks to a known goal and stands
there, so `body then` is never beyond that goal. The player has no goal, so his is only the velocity.

### 5.3 Where it lands

Rays go down through the sole's outline at `natural`. There are three cases.

1. **All on one surface** (no step higher than the check's `STEP_M`, 20 mm, between neighbouring points): it lands
   there.
2. **A step crosses the sole:** the nearest place where the whole sole is on one side. The search goes along the walking
   direction first, then sideways.
3. **No such place within the bound:** it lands at `natural`, as today. The course counts these frames.

**The bound is half a foot's length,** measured on the body. People who must avoid a spot choose the landing place that
moves the foot least, and that is less than half a foot's length (Patla and others, Experimental Brain Research 128:441
to 450, 1999; read from the abstract). Half a foot is also enough by geometry: an edge across the walking direction
cuts the sole in two, and the shorter part is at most half of it.

A footprint in reach is also one the leg can hold: a place more than `max_step_m` above or below the other foot's
ground is not chosen.

### 5.4 The way there

- **Along the ground,** the foot goes from its old footprint to the new one with the clip's own timing. On flat floor
  with no shift this is exactly the clip.
- **Upward,** the clip's own height is added to a curve over the ground between the two footprints: the lowest curve
  without a dip that stays above every sampled point (Johansen §7.3, after Chung and Hahn, 1999). The heel and the toe
  are both kept above it.
- The IK is on for the whole step, not only while the foot is planted. Its influence ramp goes away for these bodies.
- **A planted foot stays at its footprint** in the world, so it no longer slides.

### 5.5 The hips and the root

The hips' height comes from both feet: the height that keeps each leg as bent as in the clip, and never higher than the
lower leg can reach (Johansen §7.4.2). It replaces `GroundContact.lift_for` only while the planner acts. No horizontal
correction is made.

**The root never waits for a foot.** Neither the figure's nor the player's position, speed or facing changes. If the
body has moved so far that a planted foot is out of the leg's reach, that foot is released and takes a new step.

### 5.6 People and the player

Both are a `Human` with a `FootGrounding`, so both get the same planner by the same path. There is no branch for the
player. Two situations differ in practice:

- **The player turns or stops suddenly.** The swinging foot gets a new plan in that frame. The way starts at the foot's
  present position, so it never jumps.
- **A figure stops for a moment and walks on** (about once a second, #1016). The planner keeps the plan over a stop
  shorter than the step's remaining time.

The planner is off while a body sits, sits down, stands up, or is pushed, and beyond `ik_distance_m` (20 m). It starts
again from the feet as they are drawn.

### 5.7 The server does not know

Nothing here is sent, and nothing here is read by the simulation (I-S36-6). A headless world and the 2D client are not
affected. `test_foot_grounding_sends_nothing_and_writes_no_authoritative_state` is extended to the new file. Two clients
may draw the same person's foot at slightly different places; the person stands at the same place in both.

## 6. Cost

| | Per person and frame |
| --- | --- |
| Today's grounding, measured on a Mac | 0.07 to 0.27 ms |
| Johansen's method for one biped (C#, 2.4 GHz Core 2 Duo, 2009) | 0.25 ms |
| **Limit for this PR: grounding and planner together** | **0.27 ms, no more than today's highest** |

Today two feet cost 18 rays in every physics tick. A plan needs rays only once per step, and again on a change of
speed or direction: about nine for the footprint, up to nine more when it must move, and eight along the way. The rays
per tick for a walking person can then go. Whether that pays for the curve and the hips is **not known**; commit 2
measures it with 1, 5 and 22 people near the camera. If it is more than the limit, work stops and the operator gets the
numbers.

## 7. Invariants

- **I-P7-1.** The root, the speed and the facing are never changed by a foot.
- **I-P7-2.** Nothing is sent to the server and nothing there depends on it.
- **I-P7-3.** On flat floor at a steady speed the drawn legs are those of today, within 1 mm at each support point.
- **I-P7-4.** People and the player use the same code.
- **I-P7-5.** No number is set for a single body. Every tunable has its reason in `foot_grounding.json`.
- **I-P7-6.** No tolerance is loosened.

## 8. Commits

1. **The check first.** The course and the street judge the swinging foot: no support point, and no place where an edge
   crosses the shoe, is deeper than `floor.sink.foot`. Recorded, not yet a gate. It must fail on main's code.
2. **The table and the plan.** §5.1 to §5.3, drawn only as a debug view. The cost is measured here.
3. **The way and the hips.** §5.4 and §5.5, switched on for people and the player.
4. **Stops, turns and the hand-over** to and from sitting and shoves (§5.6).

## 9. Acceptance

- **AC-1.** Course, seeds 1 to 3, all people: 0 planted foot-frames past the bounds with an edge under the foot, except
  those of case 3 in §5.3, which are listed one by one.
- **AC-2.** Course and High Street: 0 swinging foot-frames deeper than `floor.sink.foot`.
- **AC-3.** Plain floor: still 0 failing frames, and I-P7-3 holds.
- **AC-4.** The uneven patch and the ramps have no more failing frames than before.
- **AC-5.** The player walks up and down a kerb and three stairs, turns on them and stops on them. The same checks.
- **AC-6.** The cost limit in §6.
- **AC-7.** Mutations, each caught by a named check: the search for a place switched off; the curve replaced by a
  straight line; the plan made with the old velocity; the planner left on while sitting.
- **AC-8.** Clips of a kerb and of stairs, before and after, for the operator. Numbers do not show whether a walk looks
  natural.

## 10. Risks

- **Stairs.** The course's treads are 0.30 m deep and a step on flat floor is about 0.7 m. The body does not slow down
  on stairs, so it takes two at a time. Feet will land well, and the walk can still look hurried. Only clips or a slower
  pace on stairs repair that. The pace belongs to the server and is not part of this PR.
- **Large feet.** A foot nearly as long as a tread leaves almost no place. These are case 3.
- **A shifted foot** makes the knee bend differently from the clip. `max_leg_deg_per_s` limits how fast.
- **Narrow ground,** such as a doorstep less deep than a foot, is case 3 too.

## 11. Execution contract

Filled at the freeze.

## 12. Questions for the operator

- **Q-P7-1. Build this?** Recommended: yes, before the stair clips.
- **Q-P7-2. The swinging foot becomes a judged check.** Recommended: yes, with the bound the planted foot already has.
- **Q-P7-3. When does the course become a gate?** `pr-s36-p4-foot-grounding.md` Q-S36-P4-3 says after the stair clips.
  Recommended: the kerb, stair and flat stretches become a gate with this PR if AC-1 to AC-3 pass. The uneven patch
  stays recorded.
- **Q-P7-4. The cost limit of 0.27 ms per person and frame.** Recommended: yes. With 22 people near the camera that is
  about 6 ms of a 16.7 ms frame, which is already today's worst case.

## 13. Ledger

| Commit | Implementation | Validation | Review |
| --- | --- | --- | --- |
| 1 | [ ] | [ ] | [ ] |
| 2 | [ ] | [ ] | [ ] |
| 3 | [ ] | [ ] | [ ] |
| 4 | [ ] | [ ] | [ ] |
