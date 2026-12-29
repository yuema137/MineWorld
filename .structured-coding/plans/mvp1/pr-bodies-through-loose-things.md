# PR: when no way leads round a loose thing, people walk through it and push it aside (#972)

```text
Design revision:   1 (2026-12-29)
Lifecycle:         DRAFT, not frozen; waits for a red-team review and the operator's answers (§8)
Origin:            issue #972, found while looking for the cause of #943
Owner:             bodies (the route planner). Movement, presence and every controller stay as they are
Record:            a dated note on ARC-75; no new id
```

## 1. The problem

A carton that somebody kicked beside a café table can shut a way for days. Three facts together cause it:

- **The planner takes every loose thing for a wall**, in every one of its attempts (`systems/bodies/src/route.rs`).
- **A walk can push a thing lying on the floor** (step-11 SD-O8 to SD-O10), but no planned route ever leads into one, so
  this happens almost only by chance.
- **When people sit in the other way, the last attempt leaves the sitters out**, not the carton. The walker is sent
  through a person who will not move, and the walk ends `stalled`, again and again.

## 2. The rule

The planner tries in this order and takes the first route it finds. Step 3 and step 5 are new.

```text
1  round the people near me, the sitters and every loose thing      as today, only after somebody stopped me
2  round the sitters and every loose thing                          as today
3  round the sitters, through things lying on the floor             NEW, only when somebody sits near the line
4  round every loose thing, the sitters left out                    as today, today's last attempt
5  through things lying on the floor, the sitters left out          NEW, only when 4 finds no way
```

The person who has just stopped the walker is planned round in every step, as today.

- **"Through" means that the plan leaves the thing out.** The walk itself is unchanged: a stride that ends on the thing
  pushes it straight away from the walker, if there is room.
- **Only things that rest on the floor are left out.** One on a table or a counter stays an obstacle, as its table does.
- **A wedged thing still stops the walker.** The resolver then takes it as solid (SD-O9), the walk makes no progress and
  ends `stalled`, as today. Nobody ends inside a thing, and no wall, table or person is ever left out by steps 3 and 5
  that is not left out today.
- **Where a way round exists, nothing changes:** steps 1 and 2 come first.
- **Step 3 comes before step 4** because a carton can move and a sitter does not. §3 has the measurement.

**What stays strict.** A person who is moved by somebody else, or who enters a place, must still be able to walk away
round every loose thing (`Starts`, `arrival_spot`). Nobody is put down in a pocket on the ground that they could push
their way out.

## 3. Trial

A throwaway build of main at `babb88081` with an environment switch, on a hosted Linux runner: Market Town, 30 days, seeds
7, 1, 42, 2, 3, 4, 5 and 6. "Step 5 only" is the rule without step 3. All 48 runs ended with 0 faults. The rows "today"
give the same counts as the table in #972.

Walks that ended `stalled`:

| Carton | Rule | Each seed | Sum |
| --- | --- | --- | --- |
| where the world puts it, (7300, 2200) | today | 10, 7, 12, 10, 5, 2, 8, 6 | 60 |
| | step 5 only | 8, 10, 9, 30, 2, 8, 8, 5 | 80 |
| | **steps 3 and 5** | 8, 10, 9, 8, 2, 2, 8, 5 | **52** |
| at (6600, 3650), which shuts the way | today | 84, 133, 97, 112, 115, 114, 119, 76 | 850 |
| | step 5 only | 30, 32, 11, 10, 33, 9, 12, 18 | 155 |
| | **steps 3 and 5** | 12, 10, 13, 5, 5, 5, 8, 6 | **64** |

- **With the way shut, stalled walks fall from 850 to 64.** #972 counted 65 with no carton in the café at all.
- **People do not start to shove things about.** With steps 3 and 5 there were 19 and 28 pushes in 240 days, over some
  70,000 walks; today there are 2 and 1.
- **Walks that ended `no-route`** fall from 136 to 116, and from 145 to 126. The rest has other causes, not looked into.
- **The worst day** with the way shut has 5 stalled walks instead of 22.

**What the trial does not show:** other worlds, the motivated or model controllers, the planning time, and why the 64
remaining walks stall. The differences in the first three rows (60, 80, 52) are small; a changed walk changes everything
that follows in a run, so only the large difference is evidence.

## 4. Consequences

- **Every world with loose things can take another course** from the first walk that uses step 3 or 5. In the bundled
  worlds these are Social Café, Market Town and Bodies Yard. No save format, action, event or wire field changes; an
  old save goes on under the new rule.
- **A walk that was refused `no-route` may now start** and end `stalled` if the thing is wedged. The person has then
  walked up to it instead of standing still.
- **A thing can be pushed ahead of the walker**, also in front of a door or a seat. The same rule then pushes it on. The
  trial shows no run in which this went wrong, but it did not look for one; AC-5 does.
- **Cost:** at most two more plans, and only where today's attempts fail or lead through a sitter.

## 5. Not in this PR

- **An act to move a thing aside**, or to pick up a carton and put it elsewhere. It would let people tidy up on purpose.
  It is a new action and needs its own design.
- **People noticing that a thing is in the way.** They are not told; the walk just works.
- **The café's table** (#943). That layout is better with or without this rule.
- **Choosing the thing that is easiest to push** when several stand in the way. The shortest route wins.

## 6. Reuse

No new dependency. The planner (`DEP-34`) and the push (SD-O8) exist; this PR only changes the order in which the planner
is asked.

## 7. Acceptance

| | Criterion | How |
| --- | --- | --- |
| AC-1 | A way round is always taken when there is one: a room with a carton and a free way gives the same route as before | route test |
| AC-2 | The carton shuts the only way: the walker arrives, and the carton lies elsewhere | scenario test with real strides |
| AC-3 | A sitter shuts one way and the carton the other: the walker goes the carton's way and arrives. Fails when step 3 is taken out | scenario test |
| AC-4 | The carton is wedged: the walk ends `stalled`, nobody overlaps anything, and the thing lies where it lay. A thing on a table is never planned through | scenario tests |
| AC-5 | Market Town, eight seeds, 30 days, carton at (6600, 3650): at most 130 stalled walks in all, and at most 10 on any day. At the end of each run no loose thing lies so that a doorway of its place cannot be reached | hosted run, the numbers in the PR |
| AC-6 | Market Town as it is, the same seeds: at most 80 stalled walks in all; Social Café and Bodies Yard, 30 days, seeds 7, 1 and 42: not more than on main by over a third | hosted run |
| AC-7 | A run saved and resumed in the middle ends as the unbroken run does, with a push before and after the break | persistence test |
| AC-8 | The planning time of a walk step in Market Town, middle and slowest of a hundred, before and after | measured, no bound |

AC-5's 130 is twice the count without a carton (65), and AC-6's 80 is a third above today's 60: room for chance, far below
850. They are proposals, not measured spreads.

**Commits:** C1 the planner's order with AC-1 to AC-4 and the note on `ARC-75`; C2 AC-5 to AC-8 with the numbers. About 30
lines of production code in `route.rs`, whose 613 lines already pass the 500-line review mark: the attempts move into a
file of their own, `route/attempts.rs`.

## 8. Questions for the operator

- **Q1.** May people push a light thing aside by walking when no other way is free? *Recommended: yes.* Otherwise a
  carton can hold people up for days.
- **Q2.** Should they push past the carton before they try to get past somebody who is sitting? *Recommended: yes.*
  The trial has 64 stalled walks with it and 155 without.
- **Q3.** Should an act to tidy things away on purpose come later, with its own design? *Recommended: yes, later.*
