# PR S36-P8: recorded motion for stairs and kerbs (presentation only)

**Lifecycle:** `DRAFT`, revision 1 (2026-12-29). A plan and a comparison of sources; nothing is implemented. No implementation before a
`DESIGN FROZEN` header from the operator and a filled execution contract.

**Issue:** #1002, its "first step" and its last option. **Comes after:** #1135 (leg limit, a foot rises for a step) and #1017
(`pr-s36-p7-footholds.md`, where a foot lands), both open. **Ruling it answers to:** Q-S36-P4-3 (2026-10-20): the foot course stays
record-only until a follow-up brings stair and kerb step clips, and that follow-up makes the course a gate.

---

## 1. The finding in short

- **Usable recordings of a stair exist** in the database our sitting clips come from, under terms the operator has accepted
  (`DEP-166`).
- **They would not repair what is wrong today.** No world we ship draws a stair that anybody walks on; stairs exist only on the test
  course. What our worlds have is single steps of 0.12 to 0.15 m: kerbs and door steps.
- **They would not fit our walk.** The recorded people climb one stair in about a second. Our people cross the course's stairs at
  1.04 m/s, which is three and a half stairs a second, and they take two at a time. A clip can only be used where the walk slows
  down, and the walk's speed belongs to the server.
- **Recommended:** no stair clips now. Kerbs and door steps are repaired by #1135 and #1017. Stair clips are built together with the
  first world that has a stair to walk on, with a walking pace for stairs in the same plan (§6, §7).

## 2. Where people meet a step

| Where | Height | Source |
| --- | --- | --- |
| Kerbs, Social Café and Market Town | 0.14 m | `tools/presentation/social_cafe/builders/street.gd`, `KERB_H` |
| Kerb of Lakeside's lane | 0.15 m | `presentation/mineworld-default/3D/depictions/lakeside.yaml`, `lane-kerb` |
| Door steps of the café and the shops | 0.15 m, 0.12 m | `cafe.gd`, `shop_interior.gd`, `FLOOR_Y` |
| Stairs somebody walks on | **none in any shipped world** | Lakeside's boathouse stair and the stair in Market Town's Flats hall are solid blocks. In `worlds/_specs/larkfield.yaml` a stair is a doorway between two floors; nobody is drawn on it |
| The test course, seed 1 | kerb 0.116 m, three stairs of 0.164 m, 0.30 m deep | `clients/3d-spike/tools/feet_course.gd` |

## 3. What fails today, by stretch

The course with seed 1, 22 bodies, on #1135 at `74d456938` (the list is ac4ee's, made for that PR):

| Stretch | Failing foot-frames | As on `main` |
| --- | --- | --- |
| Uneven patch | 60 | not separated here |
| **Stairs** | **28** (14 over the ground, 14 in it) | 27, to within 1 mm |
| Kerb down | 14 | 11 |
| Kerb up | 2 | 1 |
| Ramps | 9 | not separated here |
| Flat | 2 | not separated here |

**Two numbers that are easy to mix up.** A "failing foot-frame" is one foot that is wrong in one picture.

- **28** are on the stairs. This is the number of the question in §10, which is about stairs only.
- **44** are on stairs and kerbs together (28 + 14 + 2). This is the most that clips for stairs *and* kerbs could change.

Both are out of about 28,800 pictures of the whole course, and the 28 are part of the 44.

- A clip for steps could change at most the 44 frames at stairs and kerbs. **How many of them come from the flat clip is not known.**
  Others come from the grounding's own rules, and from the body rising by a whole step in one picture (#1164). The course can draw
  the walk with the leg correction off (`cast.py feet --no-ik`); that run is commit 1 of any implementation (§8).
- The four deepest (162 to 327 mm) are single frames in which `FootGrounding` had given the foot up as out of reach. A clip alone
  does not decide that.

## 4. The sources

| Source | Licence | What it has | Verdict |
| --- | --- | --- | --- |
| **CMU Graphics Lab database**, "climb 3 steps": 13_35 to 13_38, 14_21 to 14_23 | CMU's terms, accepted by the operator for our sitting clips (`DEP-166`, reading A) | Whole body, two people, seven takes, up and down. Measured in §5 | **The candidate.** It needs a DEP record of its own before a clip enters the repository |
| Camargo and others 2021, Georgia Tech ([data](https://data.mendeley.com/datasets/fcgm3chfff/2)) | CC BY 4.0 on the data's page | 22 people. Stairs of 0.102, 0.127, 0.152 and 0.178 m, and the change from level ground to stairs | **Second.** Its heights are ours. By its title it is about the legs; whether trunk and arms were recorded is not known. Its files are not BVH, so it needs a new conversion |
| Gait120, 2025 ([article](https://pmc.ncbi.nlm.nih.gov/articles/PMC12177048/)) | The article is CC BY 4.0; the data's own page not read | 120 men, 39 markers, one stair height of 0.10 m, 15.4 GB | Only for a low kerb. Markers, not a skeleton |
| KIT Whole-Body Human Motion Database | **Not read:** its pages answered with an error on 2026-12-29 | Many stair walks up and down, with and without a rail | Open. Not to be used before its terms are read |
| ACCAD, Ohio State | CC BY 3.0 | Walks, runs, dances. A search found no stairs; its full list was not read | Nothing for us |
| 100STYLE (our standing loop) | CC BY 4.0 | Flat floor | Nothing for us |
| Quaternius UAL 1 (our walk) | CC0 | Of the free part, we ship a walk and a jog; authored, not recorded | Nothing for us |
| Mixamo, LaFAN1, Bandai Namco, the AMASS family, HDM05 | refused before (`DEP-8`, `DEP-146`, `DEP-166`) | | Refused again |

Motion matching (`GuilhermeGSousa/godot-motion-matching`) stays refused, as in #1017 §4: it is a native extension, and it plays
recordings; it is not a source of them.

## 5. The seven CMU takes, measured

Read with forward kinematics over the BVH files at the scale of `DEP-166` (0.056444 m per unit), 120 frames a second. A stance is a
toe joint that moves slower than 0.12 m/s for at least 0.08 s. Heights are of the toe joint, over its lowest point in the take. The
files are outside the repository.

| | The recordings | Our course and worlds |
| --- | --- | --- |
| Height of one step | **0.19 to 0.24 m** (toes at 0.02 to 0.03 m on the floor, then at about 0.23, 0.43 and 0.66 m) | kerbs and door steps 0.12 to 0.15 m, course stairs 0.15 to 0.178 m |
| Depth of one step | 0.24 to 0.31 m between the toe marks on step 1 and step 2 | 0.30 m on the course |
| Time from one step to the next, going up | 0.8 to 1.6 s | 0.29 s if every stair were used (1.04 m/s) |
| Speed over the ground on the steps | 0.24 to 0.36 m/s up, 0.25 to 0.52 m/s down | 0.88 to 1.16 m/s on the course; 1.34 m/s is the worlds' walk |
| Way of climbing | one foot on each step | two stairs at a time |
| Rail | none is held: no hand comes to rest while the person climbs | none drawn |
| Going down | **yes, in all seven,** facing forward | needed |
| Beginning and end | from standing in front of the steps; on top they turn round in place, 2 to 4 s; standing at the end | from a walk into a walk |

What they still lack:

- **For a full flight:** a loop. There are only three steps, so each foot meets the steps once or twice, and there is one whole cycle
  (the left foot from step 1 to step 3) in each direction. A cycle can be cut from it, but its two ends were recorded while the person
  sets off and slows down. A flight of eight or more stairs at an even pace is not in these takes.
- **For a kerb:** somebody who walks up to one step, takes it and walks on. The nearest are the last step up (0.23 m, then the person
  stops) and the last step down (about 0.2 m, from a slow pace). Both are higher than any kerb we have, and three to five times slower than our
  walk.
- **For any use:** the height. A clip of a 0.22 m step on a 0.14 m kerb lifts the foot about 8 cm too high; the leg would have to be led to
  the real height, which is what #1017 does without a clip.

Not measured: joint ranges, whether the clips pass our joint-limit gates, and what they look like on our bodies.

## 6. What could be done

| | What people see | Cost | Verdict |
| --- | --- | --- | --- |
| **A. No clips now;** #1135 and #1017 repair kerbs and door steps; stair clips with the first world that has a stair | Kerbs and door steps get better. The course's stairs stay as they are, and nobody sees those | None beyond #1017 | **Recommended** |
| B. Stair clips from CMU now, client only | On the course, legs that climb three and a half stairs a second, or feet that slide | One new record, a conversion, a rule for when the clip plays | Refused: the pace is wrong, and there is no place to see it |
| C. A kerb clip from the takes' first and last steps | A slow, high step played three to five times faster, at every kerb | As B | Refused: it lifts the foot higher than the kerb, and the pace is wrong |
| D. The people slow down on stairs (server), and clips from CMU or Georgia Tech | A person who climbs as people do | A world rule, a stair as a drawn thing with its height and depth, and the clips | **The way to do stairs,** once a world wants one |

## 7. What D needs, when it comes

This is a list of what its own plan must settle, not a design.

1. **The world knows the stair.** Today a stair is a solid block or a doorway. A flight would be a passage or a part of a place, with
   its own height and depth, and with a pace. For the pace the repository already cites about 0.5 s for each riser
   (`worlds/_specs/larkfield.yaml`, after Fruin 1971; not read again there or here): with 0.30 m deep stairs that is 0.6 m/s.
2. **The clips.** Up, down, and the steps from the floor onto the stair and off it. First look at Georgia Tech's data: its heights are
   ours, and it recorded the change from level ground. If trunk and arms are missing, the legs from there and the upper body from our walk.
   CMU's takes are the fallback. A DEP record for whatever is taken.
3. **The client chooses the clip by what is drawn ahead,** in the same place that blends standing, walking and jogging, and sends
   nothing (I-S36-6). Speed, path and position stay the server's.
4. **The foot still goes where #1017 says.** The clip gives the motion, #1017 the place.
5. **No tuned number for a single body, and no limit is loosened.**

## 8. Commits, if the operator wants clips anyway (B, C or D)

1. The course drawn with the leg correction off, and for each of the 44 frames of §3 the cause: clip, grounding, or the body's rise in
   one picture. **If fewer than half come from the clip, work stops and the operator hears it.**
2. The record in `docs/decisions/`, and the clips converted with `clip_from_bvh.py`, on all 22 bodies, through the joint-limit gates.
3. The choice of the clip in the client, with its check in both orders of drawing (#1016, #1019).
4. The course's kerb and stair stretches become a gate, if they have no failing frame (Q-S36-P4-3, or Q-P7-2 if it is answered first).
5. Clips for the operator, before and after.

## 9. What this changes in earlier rulings

Q-S36-P4-3 ties the gate to "stair and kerb step clips". With A there are no such clips for now, so without a new answer the course
would stay without a gate for good. #1017 asks for the same change for level ground and kerbs (its Q-P7-2: each a gate as soon as it has
no errors). This plan adds nothing for kerbs and asks only about the stairs.

## 10. Question for the operator

**Q-P8-1. Shall we leave recorded stair walks until a world has a stair to walk on?**
Today no world has one; stairs are only on our test course. People there climb three and a half stairs a second, so a recording of a
real person does not fit. Kerbs and door steps are repaired separately (#1135, #1017).

*Price:* on the test course, a foot on the **stairs** is wrong 28 times in about 28,800 pictures (the 16 more at kerbs are not part of this
question), and that stretch does not stop a merge. If you
want a stair in a world later, people must also learn to walk slower on it.

*Recommended: yes, leave it.*

## 11. Ledger

| Item | State |
| --- | --- |
| Sources compared, licences read | Done for CMU, ACCAD, 100STYLE. Camargo: licence read, contents from its description. Gait120: the article only. KIT: not reached |
| CMU takes measured | Done, §5 |
| The 44 frames by cause | Not done, §8 commit 1 |
| Review | Not yet |
