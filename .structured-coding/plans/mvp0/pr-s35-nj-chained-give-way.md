# PR S35 N-j: an idle person hemmed in by idle people still gives way (F-Ni-4)

```text
STATUS        IMPLEMENTATION AUTHORIZED. Approved by the coordinator in the primary session, 2026-12-06:
              "Go: implement the chained give-way ... no contract change". This is a bounded amendment of
              ARC-330 R2 (bodies' own decision record), so it needs no operator freeze.
step          35 (needs and sleep), step-35-needs-and-sleep.md. This amends PR N-f (pr-s35-nf-doorways.md, R2).
branch        fix/giveway-sleeper
base          origin/main @ a7559b9d
owns          bodies (doorway.rs give_way; SystemVersion 11 -> 12)
touches no    kernel, contracts, movement, controllers, clients, world content
records       docs/decisions/ARC-330.md, note "2026-12-06, F-Ni-4"
```

## 1. The defect

**Found by the N-i lane** (#729); issue #732. Market Town, all seats `motivated`, seed 7. On day 16 Alice is 56 min late on
main (101 min on #729, day 25 05:00).

**Reproduced on main with no controller.** `systems/bodies/tests/walkers.rs`
`a_sleeper_hemmed_in_by_sleepers_still_gives_way` builds the apartments as the world draws them and puts the twelve
residents where they slept at 05:00. Alice then walks to the street.

**Causal chain:**
1. Erin went to sleep at (800, 400). That is her R1 arrival spot, exactly `THRESHOLD_CLEAR` (1 200 mm) from the
   doorway at (2 000, 400). It lies on the line from Alice's corner bed (300, 250) to the door.
2. Alice's first stride is the route's start snap (step-11 §21.15 M-3), a 112 mm step to (350, 350). It *nudges* Erin
   (SD-B7, not R2) radially by 58 mm to (858, 407), still on Alice's way.
3. Alice's next stride, (354, 349) → (1 693, 390), is blocked by Erin. R2 asks Erin to give way, and `give_way`
   returns `None`. Every 50 mm lattice point within `GIVE_WAY_MAX` of Erin was classified by the first R2 check it
   fails:

   ```text
   free_at (two radii and a gap from everyone)   669
   off the walker's corridor                     190
   object footprint, solid sweep, Starts (#693),
   doorway threshold                               0
   ```

   The corridor runs along the south wall. The band north of it is full of sleepers (Grace 700,950; Carol 1 200,1 300;
   Hana 1 700,1 100; Bob 250,1 200; Ivan 700,1 500). The east half of the room is empty, but out of reach.
4. The re-plan cannot route round Erin, because everyone within 3 m is planned round. It falls back to the plain plan
   (R3), the stride is blocked, and the walk ends. The next consult repeats this, until somebody wakes and leaves.

**What it is not.**
- Not V1–V4.
- Not the `Starts` landing rule of #693.
- Not a sleeper refusing to yield a second time: `yields` is true throughout.

**Why `rule` seats do not hit it.** `rule`'s `NeedsPolicy::to_bed` (`cognition/rule-controller/src/needs.rs`,
`bed_clear_of_doors_mm` 1 500) walks a tired person standing near a doorway to one of eight seeded floor spots before
sleeping. That spreads sleepers away from the door's approach. `motivated`, LM seats and human players have no such
step.

## 2. The rule (amendment of ARC-330 R2)

When the person in the walker's corridor has no R2 point, R2 may **make room**:
- The person takes the nearest point (entry's E3 order from where they stand: distance, then y, then x) that R2
  allows apart from other people:
  - within `GIVE_WAY_MAX`;
  - a radius inside the floor and from every solid;
  - out of the corridor;
  - a radius from every object;
  - reached by a segment that crosses no solid;
  - a `Starts` landing.
- At most `MAKE_ROOM_MAX` = 2 other people may stand nearer to that point than two radii and a gap.
- Each of those neighbours must:
  - yield;
  - not already have moved in this give-way;
  - have an R2 point of their own (`Aside::spot`, the unchanged R2 predicate, with its threshold preference), with
    the first person already at the chosen point.
- Neighbours are taken in index order (the resolver's `others` order). Each is placed with those before them already
  moved.
- The answer is the chain: the person in the way first, then the neighbours.
- It counts towards `GIVE_WAY_PEOPLE` (8). The whole candidate is verified V1–V4 by the caller, like every give-way.

This is ARC-330's adopted model ("moving units push idle units aside", RTS) carried one generation further, the way
nudges chain (`CHAIN_MAX`). It reads no place, person or world. No kernel, contract or controller changes.

**Termination, no cycles.**
- A neighbour moves only by `Aside::spot`, never by making room in turn: one generation.
- A person already moved in this give-way is never a neighbour (the `moved` list), and the outer loop refuses to move
  anybody twice.
- So every person moves at most once per stride resolution.
- The searches are bounded by the 50 mm lattice within `GIVE_WAY_MAX`.

**Determinism.**
- Candidate points come in E3 order (distance², y, x), neighbours in index order, and each neighbour's point in E3
  order from where they stand.
- Integers only, no hash map.
- Pinned by `doorway/tests.rs` `making_room_is_deterministic` and by the byte-identical restart in
  `tools/cli/tests/give_way_restart.rs`.

## 3. What still cannot be guaranteed

R2 is local: 1.2 m, at most 8 people, one extra generation. A crowd dense enough around a doorway defeats any local
rule, and then the stride is blocked at contact and the walker's existing fallbacks apply (re-plan, R3, `stalled`).
`doorway/tests.rs` `when_no_neighbour_can_step_aside_nobody_gives_way` pins that case.

## 4. Open question for the operator (recorded, not decided)

A *resting-placement* rule would guarantee more: a person settling at rest keeps off the approach lanes to doorways,
for every controller. It would need an at-rest seam beside `Anchoring` so that `sleep` can tell bodies a person is at
rest. That is a contract change and needs its own design.

This case does not argue for "settle `THRESHOLD_CLEAR` from doorways": Erin was already exactly that far from the door
by R1. Her position on other residents' line to the door was the problem.

**`rule`'s `to_bed`.** It is a controller-side workaround for a world rule (CLAUDE.md §4 rules 1, 3, 15).
- After this PR it is no longer needed for this failure: a hemmed-in sleeper now gives way.
- It still lowers the number of give-ways and wakes by passers-by.
- Removing it changes every `rule` world's history, so it is its own decision (#735). It is **not** removed here. The world-content side (twelve residents on one open apartment floor) is #734.

## 5. Acceptance and evidence

| Check | Evidence |
| --- | --- |
| Regression at the exact scene | `walkers.rs` `a_sleeper_hemmed_in_by_sleepers_still_gives_way`: arrives in 4 strides; red on main |
| A chain of exactly two | `doorway/tests.rs` `a_blocked_in_person_takes_a_point_two_neighbours_make_room_for` |
| A neighbour who cannot step aside | `when_no_neighbour_can_step_aside_nobody_gives_way` (`None`) |
| The bound of 2 | `no_more_than_two_neighbours_make_room` (passes over a three-neighbour point) |
| Determinism | `making_room_is_deterministic`; tie-break as in §2 |
| Through the binary, and a crash mid-walk | `tools/cli/tests/give_way_restart.rs` on the fixture `tools/cli/tests/worlds/give-way-apartments` (the apartments at 05:00, only Alice a seat, a routine to the street; no controller history, about 1.5 s). The scene is found by its facts: at one instant one walker's stride moves a person who stood in its corridor and a neighbour who did not; none fails the test as INCONCLUSIVE (it does so on main). The walk ends `arrived` with no `stopped-short`. The save cut at the walker's last stride before that instant (the committed prefix a crash mid-walk leaves) resumes in a new process to a byte-identical history. The Market Town run of round 1 is dropped: it depended on 16 days of `motivated` history reproducing one morning, which #729 changes |
| A neighbour who does not yield | `a_neighbour_who_does_not_yield_is_never_moved_to_make_room` (the point is passed over); through the stride's own yield rule, `a_seated_neighbour_is_never_moved_to_make_room` (anchored) and `a_neighbour_walking_with_a_higher_rank_is_never_moved_to_make_room` (`ARC-333` rank) |
| Nobody moves twice | `nobody_moves_twice_in_one_give_way`: two people in the corridor; the second's nearest make-room point needs the first, already moved, as a neighbour, and is passed over. The already-moved check covers any moved person, a neighbour shared by two chains included; in these scenes the case that arises is the first person |
| The cap of eight | `a_give_way_that_would_move_more_than_eight_people_is_refused` (three hemmed-in people would move nine) |
| Mutations | seven, each turning at least one test red (§7) |
| Market Town all-`motivated` | seeds 1 / 7 / 42, 30 days: 0 late (main: 0 / 1 / 0); and with #729 merged locally (§7) |
| Version | bodies 12; pins in `rapier_pin.rs`, `tools/cli/tests/inspect.rs`, `social_composition.rs` |
| Saves | every save of a world composing bodies stops loading (version bump), as with v11 |

**Goldens.** Recorded by their writers, never by hand, after #601 and #683 are on main (coordinator's order: #601,
#683, then this PR, then #729, then H-1a).
- `scripts/baselines.txt`: every Market Town key, and `sealed-300s` for every world with bodies.
- `posture_life/*-seed-7-3-days.txt`.
- The needs observation fixtures.
- The `decisions.rs` golden.
- `lateness.rs` and `punctuality.rs` counts.
- Re-checked, expected not to move: `lakeside/doorways-only-30d-seed7.txt`, `sleep_until`, `food_energy`.

For each world whose summary moves, the PR states which lines moved and why.

## 6. Commit plan

1. `fix(bodies)`: make room in R2; the tests; bodies v12 and its pins; the ARC-330 note; CHANGELOG; this design.
   - [x] implementation
   - [x] deterministic validation: bodies tests; `give_way_restart`
   - [ ] LLM logic review: red team, on PR open
2. `chore(goldens)`: re-record by the writers after #601 and #683.
   - [ ] implementation
   - [ ] validation: the pinned CLI tests; the long record
   - [ ] review

## 7. Evidence log

- 2026-12-06, main a7559b9d: reproduction and classification as in §1. Prototype runs, Market Town 30 days:

  | Seats | late (main → this PR) | `gave-way` facts, seeds 1 / 7 / 42 (main → this PR) |
  | --- | --- | --- |
  | `motivated` | 0 / 1 / 0 → 0 / 0 / 0 | 2515 → 2528, 2624 → 2605, 2544 → 2557 |
  | `rule` | 0 → 0 | 3364 → 3309, 3247 → 3244, 3142 → 3109 |

- Mutations, each run with `cargo test -p mineworld-bodies` (red-team round 1 added A, B and D, and their tests):

  | Mutation | What it changes | Tests that turn red |
  | --- | --- | --- |
  | chain removed | `give_way` returns `None` where `make_room` would be asked | regression, `two`, `three` |
  | neighbour's step-aside skipped | a neighbour "steps" to where it stands (`Some(after[n])` instead of `spot`); it removes the step-aside requirement, not the yield or already-moved checks (those are B and A) | regression, `two`, `three`, `full` |
  | bound lifted | `MAKE_ROOM_MAX` = `usize::MAX` | `three` |
  | A: moved filter dropped | a person already moved may be a neighbour | `nobody_moves_twice_in_one_give_way` |
  | B: yield filter dropped | a neighbour who does not yield may be moved | `a_neighbour_who_does_not_yield_is_never_moved_to_make_room`, `a_seated_neighbour_is_never_moved_to_make_room`, `a_neighbour_walking_with_a_higher_rank_is_never_moved_to_make_room` |
  | C: neighbour placed against `positions`, not `after` | ignores the person already placed at the point | regression and all six scene tests |
  | D: chain cap check removed | `moved + steps > GIVE_WAY_PEOPLE` never refuses | `a_give_way_that_would_move_more_than_eight_people_is_refused` |

- 2026-12-09, goldens after #601 and #683 (merge with main `cf9beafd`). Main's own default record equals
  `scripts/baselines.txt` in every world, so every move below is #733's.

  | World | First difference from main | First chained give-way | 300-day `gave-way` | 300-day `stopped-short` |
  | --- | --- | --- | --- | --- |
  | bodies-yard | after day 300 (summary-1000; sealed-300s for the version) | after day 300 | unchanged | unchanged |
  | Lakeside | day-48 line | day 49 01:00:35 | 36947 → 36945 | 10974 → 10967 |
  | Market Town | day 2 | day 2 15:02:08 (café) | 33585 → 33095 | 10711 → 10897 |
  | Social Café | day 12 | day 12 09:46:30 (café) | 63223 → 62225 | 15219 → 14318 |

  Every world moves only after its first chained give-way; lateness lines are unchanged.
  - Re-recorded: `scripts/baselines.txt` (long record of `b6f549d9`); `decisions.rs` golden (this build's
    own run); `pre-n2-market-town/run-seed-7-days-2.txt` (withheld-offer method).
  - Unmoved, checked: `posture_life` (3-day no-posture summaries), `lateness.rs`, `punctuality.rs`,
    `lakeside_bodies` (doorways-only 30 days), `food_energy`.
  - Recorders only, not run (their consumers read stored observations): `needs_fixtures`.
