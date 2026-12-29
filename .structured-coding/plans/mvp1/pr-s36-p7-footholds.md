# PR S36-P7: feet and edges (presentation only)

**Lifecycle:** `DRAFT`, revision 3 (2026-12-27; the red team found revision 2 ready, with four edits, E1 to E4). No implementation before a
`DESIGN FROZEN` header from the operator and a filled execution contract (§12).

**Issue:** #1002, option 3. **Builds on:** `pr-s36-p4-foot-grounding.md`, `pr-s36-p4b-colliders-jog.md`, `DEP-144`.
**Depends on:** #1018 (the repaired course check) and #1019 (the gait blend). Every number in §2 is measured with both.

---

## 1. Goal

A person in the 3D client walks with a clip recorded on a flat floor. Nothing decides where a foot lands or how it gets
there. So two things go wrong at a kerb:

- **The swinging foot goes through it.** This is what a player sees most.
- **The foot lands half over it.** Vera's left foot lands with 2 to 11 mm of the toe over a kerb. `FootGrounding` takes
  the highest ground under any of nine points of the sole and lifts the whole foot, about 100 mm above the road.

After this PR a foot goes over a kerb or a door step and lands wholly on one side of it. Stairs improve in part (§5.3).

## 2. Measured

All people, the built course with seed 1, unless stated. "Crosses" means that a step of 20 mm or more runs under the
sole, read on the shoe's own mesh (`tools/foot_sole.gd`).

| What | Kerbs | Stairs |
| --- | --- | --- |
| **Planted foot-frames of walking people in which a step crosses the sole** | **92** | **211** |
| Of these, how many the present check passes | 85 | 173 |
| The hips' largest move in one frame (plain floor: 19 mm) | 242 mm | 339 mm |

On the course the body itself rises or falls by the step's height in one frame (116 and 164 mm). That is part of the last
row. In the client it is not: see below.

Seeds 2 and 3 give 87 and 89 at kerbs, 229 and 228 on stairs. There are 10,790 planted foot-frames in seed 1.

- **The present check cannot judge this.** It passes 258 of the 303. It measures the distance to the kerb, and Vera's
  hanging foot is close to the kerb.
- **The deepest values are not standing people.** Revision 1 and #1002 said so, after the October record. The rows show
  walking people (0.9 to 1.2 m/s). Felix's foot is 321 mm deep in the last frame before it lifts, inside the first two
  stairs: `FootGrounding` had given that foot up as out of reach (`max_step_m`), so nothing moved it. 15 more such
  foot-frames are listed as out of reach and are not judged at all.
- **People standing across an edge** are placed there by the course on purpose (2,124 foot-frames). They are counted
  apart and are not this PR's subject (§5.7).
- **A planted foot slides on plain floor:** 16 mm per step in the median person's median, 41 mm at worst.

**High Street, the running client, 300 s** (one run, with #1019 as it stands after its second review):

| What | Foot-frames or frames |
| --- | --- |
| Swinging foot more than 20 mm in the ground, beside or across a step | 206 |
| The same on level ground with no step near | 0 |
| Planted foot with a step under the sole, person walking | 440 of 8,086 (Erin 272, Hana 98, Carol 70) |
| **The hips fall or rise by the whole height of a kerb or door step (110 to 144 mm) in one frame**, while the body's own height does not change | **9** |

The last row is a fault that revision 1 did not name. It happens where people cross a kerb or a door step, six times
while no foot counts as planted, and three times while a person sets off or stops. A frame was 7 ms long in this run.
Revision 2 gave 311, 413 and 11. The 311 came from another run than the other two, and all three from a version of #1019
in which people who had stopped at a step kept a foot in it. Two runs of the same code gave
231 and 206 in the first row, so a small difference between runs means nothing.

## 3. Scope

**In**, for every drawn body, the player included:

1. The swinging foot of a walk **and of a jog** goes over an edge.
2. The landing place of a **walk** at kerbs and door steps, and on stairs where a place exists.
3. The hips' height during such a step.
4. The checks for all three.

**Out:**

- The jog's landing place and any pinning of the jog's foot. The operator ruled that the jog's clip is repaired first and
  foot locking is the last choice (Q-S36-P4-5, Q-S36-P4b-1).
- The uneven patch (59 of the 109 failing foot-frames). Its bumps are smaller than a foot.
- Stair and kerb clips (#1002's later step).
- Sitting, standing up and shoves.
- Any change of a person's speed, path or position. The server is not touched.

## 4. What could be built or reused

| Candidate | Repairs the swinging foot | Repairs the landing | Verdict |
| --- | --- | --- | --- |
| **A. Only lead the swinging foot over edges**, with the leg solver we have | Yes | No: Vera still hangs from the kerb | **First delivery** (commits 1 and 2). Worth merging alone. |
| **B. A, and choose the landing place** (Johansen 2009, chapter 7) | Yes | Kerbs: yes. Stairs: about two thirds | **Second delivery** (commits 3 to 5), if the operator wants it after the clips of A. |
| Option 4 of #1002: a rule for how much of the sole must be supported | No | No: the foot goes through the edge instead of floating over it | Rejected |
| Option 5: motion matching (`GuilhermeGSousa/godot-motion-matching`, MIT) | Only as far as a recording fits | Its description names no footholds | Rejected here. It is a native extension for three platforms and needs recordings. It can be judged again with the stair clips. |

**A against B in numbers.** High Street has 206 swinging foot-frames in or beside an edge in 300 s. It also has
440 planted foot-frames with a step under the sole, and 9 sudden falls or rises of the hips. A repairs the first and the last; only B repairs the
second. A needs to know the landing place only roughly, to end its curve there. B adds the search, the change of the step and the
hips, and carries most of the risk (§11).

**Sources looked at:**

| Source | Finding |
| --- | --- |
| Godot 4.7.2 (ours) | `TwoBoneIK3D` and `LimitAngularVelocityModifier3D` stay in use. They move a leg to a target and do not choose it. |
| Godot 4.8, class list | No class whose name suggests footsteps. |
| Johansen's thesis, "Automated Semi-Procedural Animation for Character Locomotion" (2009) | The method: predict the footprint, ground it by heel and toe, lead the foot over the ground between two footprints, set the hips from the legs. |
| His Unity code, `runevision/LocomotionSystem` | **MPL-2.0.** Read for its rule at an edge (§5.3). **No code is copied.** We write from the thesis and from a description in our own words. If a file were ever ported, it would stay MPL-2.0 and need a record in `docs/decisions/` first. |
| `SeaKrill/Godot-Foot-IK` (MIT), `Star2578/godot-foot-ik` | By their descriptions they put a foot on the ground under it. `FootGrounding` does that. |
| `mrqasuka/godot-motion-matching` | Needs Epic's content. Rejected. |

No Godot add-on that plans a footstep was found, by us or by the red team (2026-12-27).

## 5. Design

A new part, `scripts/foothold_planner.gd` (`FootholdPlanner`), owned by `FootGrounding`. It answers: where will this
foot stand next, and where is it on its way? `FootGrounding` keeps the solver, the tilt and the hips.

### 5.1 What a clip says about its feet

For each body, and for `Walk` and `Jog_Fwd`: when each foot is on the ground (as shares of the cycle), and where it then
stands relative to the body. A tool measures both from the body's own support points, as `cast.py arm-bake` does for the
arms. The table lies beside the body, with a hash of its inputs that `scripts/check_cast.py` verifies.

- **Slower than a walk** the client mixes `Stand` and `Walk`. The two share one clock, so the times are the walk's. The
  stance place is mixed with the same weights (`Human.clip_weights`). Commit 2 compares this with the drawn feet at half
  speed, and says so if it is wrong.
- **Bodies without a table.** 22 people of the pack have an arm table today. The town figure has none, and people from
  other packs may have none. The tool must therefore also make the table for the town figure. Any other body without a
  table is measured once when it is first built, by the same code. If that fails, the body keeps today's feet and is
  named in the log. The check lists such bodies, and for the shipped packs the list must be empty.

### 5.2 Where the foot would land

When a foot leaves the ground, and again when the speed or direction changes:

```text
time left  = until this foot's next contact, from the clip's position and rate
body then  = drawn position + drawn velocity x time left, turned as the body turns
natural    = body then + the clip's stance place for this foot
```

A figure walks to a known goal, so `body then` is never beyond it. The player has no goal.

### 5.3 Where it lands (delivery B, walk only)

**The author's own rule is tried first.** It looks at the ground under the heel and under the toe. If the two heights
differ by more than a quarter of the foot's length, the foot is moved by half its length toward the higher one, so that
its middle stands where the higher end was. It has no search and does not ask whether the leg reaches.

**The rule was counted on paper:** the recorded steps of all 22 people on a plain floor, laid over a kerb and over three
stairs of 0.30 m, at 70 positions each. Up and down give nearly the same.

| Of the landings that cross an edge | Kerb | Stairs |
| --- | --- | --- |
| Still cross after the author's rule | 50 % | 77 % |
| **Search:** nearest place with the whole sole on one side, within half a shoe | | |
| no place, if any leg could reach | 0 % | 24 % |
| no place **the leg reaches** | 14 % | **34 %** |

So his rule alone is not enough, and the search is used. It has these parts, in this order:

1. Along the walking direction, the place that moves the foot least. At equal distance a longer step comes before a
   shorter one. Then sideways, inward before outward. (Patla and others, Experimental Brain Research 128:441 to 450,
   1999, read from the abstract: least movement, less than half a foot.)
2. **Within reach:** a longer step counts only if the leg reaches it with the hips at the clip's height. The room at
   landing is 35 to 143 mm, by person.
3. **At a kerb or a single door step, if nothing is found,** a shorter step without the half-shoe limit. **For an edge
   crossed at a right angle** it always exists. In the count it was needed for 14 % of the crossings and shortened the
   step by up to 220 mm.
4. **On stairs, if nothing is found,** the foot lands where the clip puts it, as today, and the frame is counted.

**Slanting crossings are not in this count, and they are common.** On High Street most of the planted feet over an edge
are Erin's (272 of 440), who walks at about 15 to 20 degrees to the kerb line. At that angle a shorter step can need more than half a
metre along the walking direction, so part 3 does not help. A place to the side usually exists, up to about 90 mm away.
That is an estimate with a typical shoe, and nobody has checked it against the other leg. **Commit 3 therefore begins
with a count, before anything is built:** the same steps laid over a kerb at slants from 10 to 90 degrees, with the
sideways search and with the other leg in the way. If the count leaves crossings without a place, work stops and the
operator hears it (AC-4, AC-5).

**What stairs will look like.** For about two of three landings that cross an edge, a place exists. For the third there
is none, and 7 of the 22 shoes are longer than the tread. People really let the heel or the toe hang over on stairs, so
"the whole sole" is also not the right goal there. Stairs are therefore promised only as "better in part". People will
also still take two stairs at a time, because the body does not slow down.

### 5.4 The way there (delivery A)

- **Upward,** the clip's own foot height is added to a curve over the ground between the last and the next footprint: the
  lowest curve without a dip that stays above every sampled point (Johansen §7.3, after Chung and Hahn, 1999). Heel and
  toe are both kept above it.
- **Along the ground,** in delivery A the foot follows the clip. In delivery B the shift of §5.3 is added gradually over
  the swing.
- **The solver acts on a swinging foot only while an edge lies in its way.** On level ground, nothing changes.
- **The jog** gets this part too. Its landing place is only read, never changed.

### 5.5 Pinning

Only a **walking** foot whose landing was moved for an edge is held at its place until it lifts. All other planted feet
slide as today (§2), because holding them would change every step on flat floor by up to 41 mm. A jogging foot is never
held.

### 5.6 The hips

Today the hips settle on the lower of the two grounds, also when that is the ground under a *swinging* foot. When a foot
swings out over the road, the hips drop with it in one frame.

- **Delivery A:** the ground under a swinging foot no longer counts for the hips. They follow the standing foot's ground
  and move to the next footprint's ground over the step. **When no foot counts as standing,** as in six of the
  nine cases of §2, they keep to the ground of the foot that stood last, until the next foot lands.
  The other three happen while a person sets off or stops and both feet are held (#1019): the same rule applies.
- **Delivery B:** the hips' height keeps each leg as bent as in the clip, and never higher than the lower leg reaches
  (Johansen §7.4.2).

### 5.7 Standing still across an edge

Somebody who stops with a foot over an edge stays as today. A person who stands does not shuffle. Those frames are
counted apart. The planner never plans a landing beyond a figure's goal, so a stop at a kerb gets a whole-sole place
where §5.3 finds one.

### 5.8 People and the player

Both use the same planner by the same path. Two things differ, and both are tested:

- The player's gait is set in the physics step, the figures' in the drawing step. Every test runs in both orders.
- The player can turn or stop suddenly. The swinging foot then gets a new plan, starting at its present position.

**The root never waits for a foot.** If a held foot goes out of the leg's reach, it is let go.

### 5.9 When it is off

- While a body sits, sits down, stands up or is pushed, and beyond `ik_distance_m` (20 m).
- **In sped-up time, when a step has fewer than six drawn frames.** At 12 times speed a step lasts about 0.05 s, three
  frames at 60 a second. Nobody can see a foot's way in three frames, and every step would cast its rays. The limit of
  six is a first value; commit 2 shows the picture at 2, 4 and 12 times and records the reason in `foot_grounding.json`.

### 5.10 The server does not know

Nothing is sent, and the simulation reads nothing from here (I-S36-6). The existing static test is extended to the new
file.

## 6. Cost

- **Measured as a difference:** planner on against planner off, in the same run on the same machine, with 1, 5 and 22
  walking people near the camera, at 1 and at 12 times speed.
- **Measured twice:** after commit 2 (delivery A) and after commit 5 (delivery B, with the curve and the hips).
- **The limit is the operator's rule of 16.7 ms for a frame.** The frame check runs with the people walking. Recorded
  views that are already at the limit may not get slower than the machine's own noise between two runs with the planner
  off. If they do, work stops and the operator hears it.
- Today's grounding costs 0.27 ms per person and frame in the course's self-test on a Mac (20 people). A plan casts rays
  once per step instead of 18 in every physics tick. Whether that pays for the rest is not known.

## 7. Invariants

- **I-P7-1.** The root, the speed and the facing are never changed by a foot.
- **I-P7-2.** Nothing is sent to the server and nothing there depends on it.
- **I-P7-3.** Where no edge lies in a foot's way, the drawn legs are those of today, within 1 mm at each support point.
- **I-P7-4.** People and the player use the same code, and no shipped body is left out silently.
- **I-P7-5.** No number is set for a single body. Every tunable has its reason in `foot_grounding.json`.
- **I-P7-6.** No tolerance is loosened.

## 8. What this changes in the frozen S36-P4

| Frozen point | What P7 changes | Delivery |
| --- | --- | --- |
| P4 §4, commit 2: only a planted foot is moved, with the ramp `influence_per_s` | The solver also acts on a swinging foot while an edge lies in its way | A |
| P4: the hips settle on the lower ground (`lift_for`) | A swinging foot's ground no longer counts; in B the hips follow both legs | A, B |
| `DEP-144`: the solver "corrects millimetres, never centimetres" | It lifts a swinging foot over a kerb and moves a landing by up to 220 mm. `DEP-144` gets a dated note with the reason. | A, B |
| **Q-S36-P4-5** (operator: no foot locking for the jog; repair its speed first) | Kept. The jog's landing is not moved or held. | none |
| **Q-S36-P4b-1** (operator: repair the jog clip's timing first; foot locking last) | Kept, for the same reason | none |
| **Q-S36-P4-3** (operator: the course becomes a gate after a follow-up with stair and kerb clips, **or with a placement that steps the body**) | Not changed: this is such a placement. Which stretches become a gate, and when, is §13, question 2 | after B |
| **Q-S36-P4b-2** (operator: the street's straddles become a gate together with the courses) | The same | after B |

## 9. Commits

Work can stop after commit 2. That is delivery A, a merge of its own.

1. **The checks first**, recorded and not yet a gate, each with main's number: planted frames in which a step crosses the
   sole; swinging feet in the ground, by stretch; the hips' move in a frame. Foot-frames given up as out of reach are
   counted, not hidden.
2. **The swinging foot and the hips under it** (§5.1, §5.2, §5.4, §5.6 A, §5.9). Cost. Clips for the operator.
   **Stop: the operator sees the clips and decides on B.**
3. **First the count of slanting crossings (§5.3); it can stop the work. Then the landing place** for the walk at kerbs
   and door steps (§5.3, §5.5).
4. **Stairs**, where a place exists.
5. **The hips from both legs, stops and turns** (§5.6 B, §5.8). Cost again. Clips again.

## 10. Acceptance

**Delivery A**

- **AC-1.** Swinging foot-frames deeper than `floor.sink.foot`: 0 on the course's flat, kerb and ramp stretches and at
  High Street's kerbs and door steps. Stairs are counted. The uneven patch must not get worse.
- **AC-2.** The hips at a kerb move at most as far in a frame as on plain floor, after the root's own step is taken out.
- **AC-3.** I-P7-3 on plain floor, and still 0 failing frames there.

**Delivery B**

- **AC-4.** At kerbs and door steps, on the course (seeds 1 to 3) **and at High Street's**, two counts of planted
  foot-frames of walking people are **both 0**: a step crosses the sole (440 on High Street and 92 on the course
  today), and today's check, which measures how far the foot hangs from the ground. The first alone misses Vera's frame
  110: her toes have just left the kerb, no step crosses the sole any more, and the foot hangs 103 mm up. **"No errors" in
  §13, question 2, means these two counts.** If 0 does not hold on High Street, work stops and the operator hears it.
- **AC-5.** Landings, not frames. "No place found": **0 at kerbs and door steps**, on the course and on High Street. On
  stairs, of the landings that cross an edge, at most 34 % find no place, listed one by one; every other landing on
  stairs has the whole sole on one stair. Foot-frames given up as out of reach (`max_step_m`): not more than today (15 in
  seed 1).
- **AC-6.** Vera's kerb: in none of the frames 106 to 110 does her foot hang beside it. A picture, not only a number.
- **AC-7.** The player goes up and down a kerb and three stairs, turns there and stops there. The same checks.

**Both**

- **AC-8.** The cost rule of §6.
- **AC-9.** Mutants, each caught by a named check and in both orders of §5.8: the curve replaced by a straight line; a
  plan with the old velocity; the planner left on while sitting; the swinging foot's ground counted for the hips again;
  for B also the search switched off, and the reach ignored.
- **AC-10.** Clips of a kerb, a door step and stairs, before and after. Numbers do not show whether a walk looks natural.

## 11. Risks

- **A shorter step** of up to 220 mm at about one crossing landing in seven may look like a stutter. The clips decide.
- **Shifting one step** moves the time in which the body stands over it. At 1.34 m/s, 133 mm (19 of 20 shifts are
  smaller) are a tenth of a second.
- **The count in §5.3 is on paper:** one dimension, straight edges crossed at a right angle, each step alone. Slanting
  crossings are counted at the start of commit 3. Corners are in neither count.
- **Stairs** can still look hurried. Only clips or a slower pace repair that, and the pace belongs to the server.

## 12. Execution contract

Filled at the freeze.

## 13. Questions for the operator

**Q-P7-1. Should people's feet go over kerbs and door steps, and not through them?**
Today a foot swings through the kerb, and sometimes a person stands on it by the toes with the rest of the foot in the
air. We would build this in two parts:

1. The foot is lifted over the edge, and the body no longer drops suddenly there.
2. The step is made a little shorter or longer, so that the whole foot lands on one side.

After part 1 you see clips, and we decide with you whether part 2 is worth it. Where people are and how fast they walk
does not change.

*Price:*

- Two rounds of work, and some computing time for each picture. How much is not known yet. If it breaks your 16.7 ms
  limit, we stop and tell you.
- In part 2, about one in seven of the steps that would land on a kerb's edge gets clearly shorter, by up to 22 cm. That
  may look like a small stutter.
- Stairs get better only in part: for about one in three steps that land on a stair's edge there is no good place, and
  people still look hurried.
- Bumpy ground, and people who stand still across an edge, stay as today. Running feet are lifted over edges but may
  still land on them.

*Recommended: yes, before we look for recorded stair walks.*

**Q-P7-2. Where may bad feet stop a change from being merged, and from when?**
You decided in October: after a follow-up that either records stair walks or places the feet on the steps. This work is the
second of the two. We propose level ground and kerbs only, each as soon as it has no errors. Kerbs will get there only
with part 2. Stairs and bumpy ground are still only recorded.

*Price:* a change that makes feet worse there has to wait until it is repaired. If you say no, such a change can be
merged and we only see it in the report.

*Recommended: yes.*

**Decided by us, not questions:** the swinging foot is judged, with the limit the planted foot already has; the cost is
measured as in §6.

## 14. Ledger

| Commit | Implementation | Validation | Review |
| --- | --- | --- | --- |
| 1 | [ ] | [ ] | [ ] |
| 2 | [ ] | [ ] | [ ] |
| 3 | [ ] | [ ] | [ ] |
| 4 | [ ] | [ ] | [ ] |
| 5 | [ ] | [ ] | [ ] |
