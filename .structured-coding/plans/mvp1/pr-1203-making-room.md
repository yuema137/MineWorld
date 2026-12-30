# PR plan: whoever asks for room waits for it

## DESIGN FROZEN (operator approved 2026-12-29, item 55)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds item 55:
  "方向基本都同意，但是要注意generic 不要hardcode" (I agree with the direction of basically all of it, but mind that it is
  generic, do not hardcode).
- **What follows from the second sentence:** revision 6 turns the one second of waiting and the limit of 20 waits from
  constants into settings a world can state. See "Settings". The mechanism is the one the red team read.
- **Earlier rulings it changes, seven:** ARC-330 rule 2 with its note of 2026-12-06; step 11's SD-B7 with I-11; step 11's SD-B6;
  ARC-39; ARC-333 rule 1; ARC-333 rule 2; ARC-391 rule 3. The table "Rulings it changes" says how.

**Lifecycle:** `DESIGN FROZEN`, revision 6 (2026-12-29). Nothing is implemented. Revision 5 passed the red team; revision 6 added this
header, the settings and the execution contract and passed too, with three corrections. Revision 7 has them: a wait of 0, whom one second fits, the list of files.

**Issue:** #1203. **Comes after:** #1105.

**Problem.** A walker's way is blocked by somebody standing there. In that one second the person is moved aside and the
walker goes the whole stride through the place they are leaving. Both are drawn at the same time, so one walks through
the other. Counted in Market Town with #1105 (8 seeds, 30 days, centres nearer than 490 mm, people drawn at the client's
pace, turning not yet counted):

| Cause | A day | Share |
| --- | --- | --- |
| Somebody without a walk makes room (up to 1.2 m aside) | 47 | 66 % |
| Somebody without a walk is nudged (up to 0.26 m) | 18 | 25 % |
| A walker of lower rank makes room or is nudged | 3 | 5 % |
| Two people who each make their own stride | 2 | 3 % |
| Somebody moved aside by a third person | under 1 | 1 % |

`main` is the same within a few per cent (72 a day instead of 71).

**As the 3D client draws it**, with the real bodies, people told once a second, turning before they step aside (sample of 2,668
passings with #1105, the rules of `figures.gd` repeated in a script):

| What happens | Drawn bodies touch, a day | Of these more than 100 mm deep |
| --- | --- | --- |
| somebody who stands makes room | 47 | 35 |
| somebody who stands is nudged | 21 | 11 |
| a walker makes room or is nudged | 3 | 3 |
| two people who each make their own stride | 3 | 1 |
| moved aside by a third person | 1 | 1 |
| walks past somebody who stands or sits | 20 | 4 |
| **together** | **96** (`main`: 98) | **55** (`main`: 53) |

Three in four of all contacts are somebody being moved aside. The last row is another matter: arms that stick out (#1207).

## Rulings it changes

| Ruling | Today | With this plan |
| --- | --- | --- |
| ARC-330 rule 2 (making room), with its note of 2026-12-06 (up to two neighbours move as well) | the person steps aside and the walker takes the whole stride in the same second | the walker stands for that second; the way aside keeps clear of them |
| Step 11, SD-B7 and I-11 (nudging) | the walker goes on and pushes the person aside in the same second | the walker stands for that second |
| Step 11, SD-B6 (one stride: verify, then shorten) | a stride is shortened only for where people stand | also for the ways gone in this second, in the order of point 3 |
| ARC-39 (what a resolver may answer) | `Resolution` says where the arrival ends, who is displaced and who stopped it | it also says "waits", and `stopped-short` carries it |
| ARC-333 rule 1 (who goes first) | rank of the two walks | the same rank; new is that the later one also yields to the way the first has just gone |
| ARC-333 rule 2 (waiting is no stall) | only behind a walker of higher rank | also while somebody makes room, and when the other's walk has ended |
| ARC-391 rule 3 (order within a second) | each stride looks at where the others stand | same order; it also looks at the ways already gone in this second |

Kept as they are: coming in through a door (SD-B8 and ARC-39 item 3 (a)), no crowd library (ARC-330), who has to make room for whom, keep right when head-on (SD-B10), 510 mm.

## What the world does

1. **Whoever asks for room waits for it.** In the second in which somebody is moved aside for a walker, by a nudge or by
   making room, the walker stands, for the world's `make_room_wait_s` (default: that one second). Then they ask for the same stride again. It is
   normally free; if not, they wait again, up to the world's `waits_max` in a row (default 20). If they went
   up to the person first, the next stride would reach further than the room that was made, and the same person could be
   pushed along. Going up to the person is measured beside it.
2. **The way aside keeps clear of the walker.** The free spot stays clear of the whole stride the walker asked for, as
   now; in addition the way to it keeps clear of where the walker waits. Order of the search: off every doorway and clear
   way; off every doorway; clear way; any, as today. So the search blocks no walk that it does not block today, and
   nobody ends up in a doorway to spare one second. The ways of the up to two neighbours who move as well (`make_room`) get the same
   test. A nudge has no search: it goes straight away from the walker, who stands, and is only counted.
   **Nobody is put into a waiting walker's way:** somebody already moved aside in this second is not moved again into the
   stride of the one who waits for them. Whoever wants that waits too. Otherwise two walkers could push a third person
   back and forth until both reach the limit of waits.
3. **Two strides of their own in one second:** the later one (ARC-333's lower rank) yields to the way the first has
   gone. First that is clear: whole stride, turned right if head-on, half, quarter, eighth, stand.
4. **How near:** never nearer than two person radii and the gap (`PERSON_RADIUS`, `GAP`: 510 mm today), or than they already are at the start of the second if that is less.
5. **What is tested is what is drawn:** a person walks at their own speed and then stands. In that second each pair is one
   or two straight pieces of relative motion. Nobody's walk looks different and no client changes.
6. Every result that `stride()` accepts goes through this test: clear, turned, swept, nudged, shortened, made room. (One exception, only in a
   world that states a wait of 0: see "Settings".) A
   shorter piece of a clear stride is clear of the room; a shorter piece of a swept one is swept again.
7. **Standing still is the last resort, not a promise.** It is counted by cause.
8. **Whoever steers step by step is not held by this rule; whoever says `walk-to` waits like everybody else.** This goes by
   the action, not by who sends it: a direct `move` is never held, and its way counts for those who stride after it.
9. **Two exceptions, accepted and counted.** A `move`, and a `shove`, still push somebody aside in the same second; the person
   shoved also nudges those behind them. Either can put somebody into a waiting walker's way. That walker then waits again.
10. **Coming in through a door stays as it is.** Whoever stands on the entry point is nudged in the same second (SD-B8, E2),
   and an arrival has to end in the place it enters (ARC-39 item 3 (a)), so the one who comes in cannot wait. This is a
   known remaining cause, about once a day (1.1). It is not contained in the 96 or 98 contacts above, which only count two people who
   are in the same place when the second begins. #1215 has it.

## Waiting costs nothing (`movement` changes too)

Today such a second would count as a stall, or use up one of the 8 new plans, whenever the other has no walk (any more).
Proposed: bodies says why the stride ended early. `Resolution` and `stopped-short` in presence carry "waits", and
movement then counts neither a stall nor a plan and keeps the route. Only the limit of waits in a row holds (`waits_max`).
Declined: movement works it out from `arrived`. It would guess another system's rule, and case 3 would stay uncovered.

## Amendment 1 (2026-12-29): PROPOSED, not approved. Built and measured on the branch; it lands only after the operator has seen it with its numbers

**Why.** Built as designed, the target was met (18,280 moments nearer than 490 mm became 2,469), but 398 walks in 240 days ended stalled instead of 43, and 372 of
them because they had waited 20 times in a row. Of 14 such walks in a traced run, 13 were one loop. Two people at one door, the first ranks higher:

| | the first | the second |
| --- | --- | --- |
| the second begins | stands at (1548, 1406), wants the door at (2000, 400) | stands at the door |
| the first asks for room | waits | steps aside to (800, 400) |
| the second's own turn, in the same second | waits | walks back to the door |
| the next second | asks again | the same again, until the first gives up |

Before this item the first walked in the second in which room was made, so nobody could get back before them.

**What is added to point 2:** *Nor does anybody of lower rank walk there: a stride of their own that would end in the stride a higher-ranked walker is waiting to
take is turned or shortened like any other that comes too near, and if nothing fits they stand for that second.*

- No new number, setting or contract. Ranks are those of `ARC-333`. Only the lower rank yields, so no two people wait for each other.
- Walking across that stride and out of it stays allowed: whoever waits for it stands in that second.
- Declined: "whoever makes room does not walk in that second". It is simpler, but in a world that states a longer wait they would walk back while the other still waits, and it
  holds people who walk off in another direction.

**Bar, set before measuring:** over the same eight seeds at most 65 stalled walks, and 468 with the carton (`main`: 43 and 360, plus twice the spread between seeds); the moments nearer than 490 mm still at least 80 %
fewer. Reported beside it: new plans per walk by cause, the longest row of seconds in which one person yields, and how many walks end stalled as the lower-ranked one.

**Measured (2026-12-30), eight seeds, 30 days, `main` / now.** Both bars are met.

| | Market Town: main | now | with the carton in the café: main | now | bar |
| --- | --- | --- | --- | --- | --- |
| walks that end `stalled` | 43 | 25 | 360 | 252 | 65 / 468 |
| moments nearer than 490 mm | 18,280 | 2,290 (−87 %) | 18,295 | 2,271 (−88 %) | −80 % |
| new plans per walk | 0.41 | 0.44 | 0.44 | 0.46 | reported |
| longest row of seconds one person yields to a way | | 8 | | 9 | reported |
| walks that ended because the waits ran out | | 1 | | 1 | reported |

Of the new plans 1,785 (1,869 with the carton) follow a stride turned or cut short for a way, a cause `main` does not have. With the carton, seeds 1, 3 and 7 have more stalled walks than `main` (93 → 152 together), the other five fewer.

**Tests:** two at one door with a wait of one second and of three; two whose ways meet at every angle and at different speeds; three in a chain and in a ring; two doorways side by side;
the same at a door in the world made for this item, with other names and a wait of two seconds.

**The time of one second.** 100 people who all walk, release build, 120 seconds, a hosted Linux machine (run 52739466678), `main` / now:

| room | median | 95th | longest |
| --- | --- | --- | --- |
| 40 × 40 m | 3.3 / 7.7 ms | 4.0 / 10.1 ms | 4.5 / 11.6 ms |
| 20 × 20 m | 7.5 / 17.9 ms | 8.9 / 25.0 ms | 10.2 / 32.6 ms |

## Found in review (2026-12-30)

- **A wait ends with its walk.** The saved wait names the walk that asked for room, by when it began. Without that, a world with a wait of three seconds or more held the next walk
  until the old wait was over, and from two seconds on others kept out of the old walk's stride. The measured towns wait one second and are not touched by it.
- **Left as it is:** a stride turned to the right makes progress, so it starts the count of waits again, and the new plan after it is not one of the walk's eight. Somebody who
  paces to and fro in front of a walker can hold them up without a limit; before this item eight plans were the limit.

## Settings

| Setting | Where | Default, unit, bounds | Source of the default |
| --- | --- | --- | --- |
| `make_room_wait_s` | `configure/bodies.yaml`, new, owned by `bodies` | 1 world second, 0 to 5 | Somebody makes room by going at most 1,200 mm (`GIVE_WAY_MAX`). At the default walking speed of 1,340 mm/s (Weidmann 1993, `ARC-391`) that takes 0.9 s; strides are whole seconds |
| `waits_max` | `configure/movement.yaml`, beside `walking_speed_mm_s` | 20 waiting strides in a row, 10 to 600 | `ARC-333` R2: a queue of four or five gets through a single door |

- Both are named types that refuse a value out of bounds and name the bounds, like `WalkingSpeed`. A world that states nothing gets
  the defaults. `walking_speed_mm_s` is a required key of `configure/movement.yaml` today; it becomes optional, so that a file may state one of
  the two settings without the other. They reach the world as `movement`'s
  speed does: a genesis fact, then a settings process. So a saved world keeps the values it was made with.
- **The setting does not follow anybody's `gait`.** One second fits somebody without a walk, whose step aside the 3D client draws in about a
  second whatever their gait. A walker of lower rank who makes room is drawn at their own speed, and at 300 mm/s 1,200 mm take 4 s. A world
  with slow people states more.
- **`0` is the behaviour of today for making room and nudging:** the walker goes in the same second. The people who were moved for this very
  stride are then left out of the test of point 6, or the stride would fail against the room it has just been given and the walker would
  stand after all. Everybody else's way still counts, and the rule for two strides of their own (point 3) holds with every value.
- With a value over 1 the walker stands until that many seconds have passed since room was made. Every one of these seconds counts as a
  wait. The bounds do not overlap (5 < 10), so no world can state a wait that by itself ends the walk, and neither pack has
  to read the other's setting.
- **Not a setting here:** the stride of one world second is the step of the simulation (`ARC-391`). `PERSON_RADIUS`, `GAP`, `GIVE_WAY_MAX` and
  `STALLS_MAX` are, like `REPLANS_MAX`, older constants which the route planner, the resolver and `shove` share. The new code uses them by name and writes no
  number of its own; making them a world's choice is a change to those rules and not part of this item.
- The rule knows people, walks and strides. It names no person, place or world.

## Ready-made parts

| Way | Licence | Same result every time | Integer grid | Cost at 100 people | Verdict |
| --- | --- | --- | --- | --- | --- |
| Own test: `segment_clear_of` on the relative motion, at most two pieces | ours | exact, but for one rounding to 1 mm where a stride ends | yes | up to 9,900 pairs a second per try; to be measured | **proposed** |
| parry `cast_shapes`, both bodies moving | Apache-2.0, already here | with `enhanced-determinism` | f32 | more per pair | the right tool once bodies are no longer round |
| ORCA (RVO2, `dodgy_2d`) | Apache-2.0; MIT or Apache-2.0 | no statement found | f32 | built for crowds | no: ARC-330's reasons hold, and it does not move somebody who stands |
| Reservation table (WHCA*) | method | yes in integers | cells and time slots | shared table | no: ARC-333's reason holds |

## Who owns what

- **bodies:** the rule, and a small component per person `{ at, from, to, waits_until }`: the first `from` and the last `to` of the
  second, ignored when `at` is not now, and the second until which this walker stands because room is being made for them; and `make_room_wait_s`. **movement:** counting the waits; and `waits_max`. **presence:** passes the reason on. **Clients:** nothing.
- Compared and not proposed: clients stretch a short stride over the second. Every corner and every end of a walk would
  become a creep, and a film would have to be judged.

## Saves, measuring, target

- `bodies`, `movement` and `presence` each get a new version; older saves are refused by name; histories and baselines
  are written again. After #1105, in one window with another version step if there is one.
- **Reach, without turning (#1170):** in 86 % of the moments it is enough that the walker stands while the other makes
  room; two own strides add 2 %. In 11 % the way aside passes the waiting walker too closely; point 2 is for those, and
  nobody has measured it yet.
- **Target:** at least 80 % fewer moments in this same count, without turning. The count as the client draws it, turning
  included, is 96 contacts a day today, 72 of them somebody being moved aside. It is reported beside it and by cause. It gets no
  target: how much the turning leaves has not been tried.
- **May not get worse than #1105:** stalled walks (25, with the carton 346) beyond the spread between seeds, walks
  that end by the limit of waits, punctuality tests, new plans per walk; waits and `stopped-short` counted,
  and how often the same two people meet again within 5 seconds. The price: at least about 105 waits of one second
  a day in the whole town, for 293 walks. That is every time somebody is moved aside for a walker, also when the two never come nearer
  than 490 mm.
- Not solved here: a person turns before they step aside (up to 1.4 s, #1170), so the walker may come while they still
  turn. The count as the client draws it will show how much that leaves.
- Tests: makes room, nudge, blocked spot, crossing, head-on, first walk ends in that second, start at 500 mm side by side
  and apart, a one-metre door, two walkers
  from both sides of that door with somebody idle in it, a walker
  of lower rank who is asked aside while waiting for somebody else, a player's move, restart. Each must fail without its rule.
- **Proof that nothing is hardcoded:** one test in a small world made for it, not one of the bundled ones, with other names, people who walk
  at another speed, `make_room_wait_s: 2` and `waits_max: 12`. It checks how long the walker stands, and after how many waits a blocked walk
  ends. It fails if either value is written into the code. A value out of bounds is refused by name.
- **A wait of 0:** in a world that states it, a walker for whom somebody makes room, and one who nudges somebody, take their stride in the same
  second as today, and still yield to the way of a third person. It fails if the people just moved are not left out, and if everybody is.

## Execution contract

- **Base:** `main` with #1105 merged; a fresh branch. The base commit is `1e2a0cd5b`.
- **Paths:** `systems/bodies`, `systems/movement`, `systems/presence`, their tests, `docs/decisions` (a new record, and a note in each record
  named above), `docs/MODULE_SPEC.md` and `docs/reference` for the two settings (`configure.md`, `schema/configure-movement.schema.json`, a new
  `schema/configure-bodies.schema.json`), what registers and tests a file under `configure/` (`worldpack/tests/configuration.rs`,
  `tools/cli/tests/configure.rs`), step 11's plan, recorded histories and saves. No client, no kernel, no controller.
- **Commits:** (1) the settings with their refusals, defaults unchanged in effect; (2) "waits" in `Resolution` and `stopped-short`, and movement's
  count; (3) the walker waits, and the way aside stays clear of them; (4) two strides of their own; (5) the test of the other world,
  versions, histories. Each with its tests.
- **Accepted when** every point under "What the world does" has a test that fails without it, the proof above passes, the target and the
  "may not get worse" list are measured on eight seeds of 30 days and reported by cause, and the time one second takes with
  100 people is measured before and after.
- **Stop and ask** when the target is missed, when something on the "may not get worse" list gets worse, or when a contract other than `Resolution` and
  `stopped-short` would have to change.
- **Lands** in the shared window for changes that break saves. No model calls and no spending.
