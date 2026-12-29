# PR: when no way leads round a loose thing, people walk through it and push it aside (#972)

```text
Design revision:   2 (2026-12-29), after the red team's findings F1 to F5
Lifecycle:         DRAFT, not frozen; waits for #1105 on main and the operator's answers (§8)
Origin:            issue #972, found while looking for the cause of #943
Order:             after #1105, which changes how a person is planned round in the same file
Owner:             bodies (the route planner). Movement, presence and every controller stay as they are
Record:            dated notes on ARC-75 and ARC-39 (note 5); no new id. §4 names what they change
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
- **Where a way round exists, a walk to a place or a point does not change:** steps 1 and 2 come first.
- **A walk to a person is the exception.** For it `movement` asks for up to 17 end points round that person, each on its
  own, and takes the shortest answer (`walk.rs`, `stand`). An end point that is reached only through a carton can win
  over one with a free way that is a little longer. Today the same happens with a way through a sitter. Telling the two
  kinds of answer apart would change movement's contract (`RouteAnswer`) for both cases; this PR leaves it. The trial's
  counts in §3 include these walks.
- **Step 3 comes before step 4** because a carton can move and a sitter does not. §3 has the measurement.

**What stays strict.** A person who is moved by somebody else, or who enters a place, must still be able to walk away
round every loose thing (`Starts`, `arrival_spot`). Nobody is put down in a pocket on the ground that they could push
their way out.

## 3. Trial

Hosted run 52565708076 (Linux): commit `71a2e6209`, which is #1105's head `10eacd650` with an environment switch for the
rule (`2914e11ce`; thrown away, never merged). 30 days, 66 runs, 0 faults in all. Market Town with seeds 7, 1, 42, 2, 3, 4,
5 and 6; the two other worlds with seeds 7, 1 and 42. "Step 5 only" is the rule without step 3. The two rows "today" of
Market Town give the same counts as #1105's own run.

Walks that ended `stalled`:

| World | Rule | Each seed | Sum | Worst day |
| --- | --- | --- | --- | --- |
| Market Town, carton where the world puts it | today, with #1105 | 1, 5, 2, 0, 4, 5, 6, 2 | 25 | 4 |
| | step 5 only | 3, 5, 11, 0, 4, 5, 8, 2 | 38 | 4 |
| | **steps 3 and 5** | 3, 5, 8, 0, 4, 5, 8, 2 | **35** | 4 |
| Market Town, carton at (6600, 3650), which shuts the way | today, with #1105 | 35, 52, 29, 50, 42, 66, 30, 42 | 346 | 11 |
| | step 5 only | 36, 29, 8, 33, 36, 33, 30, 36 | 241 | 10 |
| | **steps 3 and 5** | 4, 4, 2, 3, 11, 19, 6, 8 | **57** | 5 |
| Social Café | today, with #1105 | 25, 41, 1 | 67 | 12 |
| | step 5 only | 7, 5, 1 | 13 | 2 |
| | **steps 3 and 5** | 7, 12, 1 | **20** | 7 |
| Bodies Yard | all three | 0, 0, 0 | 0 | 0 |

- **With the way shut, stalled walks fall from 346 to 57**, in every seed. Without step 3 most of them stay (241): a sitter
  and the carton shut the way together.
- **It happens without our help.** In the Social Café the carton starts where the world puts it. In seed 1 somebody threw
  it to (6577, 3656), the very spot that shuts the way, and 41 walks stalled; with the rule 12 do.
- **In Market Town as it is there are ten more, not fewer** (25, then 35, in 240 days and 70,000 walks). Three seeds are
  worse, none is better. A changed walk changes everything that follows in a run, so this may be chance; it may also be the
  price of a carton that moves.
- **People do not start to shove things about.** With steps 3 and 5: 33, 26 and 11 pushes in Market Town, Market Town with
  the way shut, and the Social Café; today 1, 2 and 0.
- **Walks that ended `no-route`** barely change (122 and 130; 124 and 143; 86 and 88).

An earlier trial on main at `babb88081`, before #1105, had 850, 155 and 64 with the way shut and 60, 80 and 52 as the world
is (run 52555755887). More than half of that gain belongs to #1105.

**What the trial does not show:** the motivated or model controllers, the planning time, and why the 35 and 57 remaining
walks stall.

## 4. Consequences

- **Older saves are refused, by name.** A save is checked by running it again (`ARC-25`), and another route gives other
  facts. `BodiesSystem` takes the version after #1105's 14, and `rapier_pin.rs` moves with it. Worlds that were running
  before cannot be continued.
- **Every world with loose things can take another course** from the first walk that uses step 3 or 5. In the bundled
  worlds these are Social Café, Market Town and Bodies Yard. No action, event or
  wire field changes.
- **A walk that was refused `no-route` may now start** and end `stalled` if the thing is wedged. The person has then
  walked up to it instead of standing still.
- **One walk can push a thing about 2.3 m straight ahead, then it ends `stalled`.** A stride goes at most 250 mm past the
  first touch, so it ends short and costs a new plan, and a walk has eight (`REPLANS_MAX`). The next walk pushes on from
  there. Off the middle line a thing slides aside sooner. This is accepted: a walk that never gives up could push a
  thing through the whole place. AC-2 measures it.
- **A thing pushed into a corner or a gap can stay there for good.** Walking cannot pull it out; only a kick or a throw
  can. Every walk that needs that way then walks up to it and stalls.
- **A thing never leaves its place by being pushed**, and nobody is hit: a push that would touch a person, sitting or
  standing, makes the thing solid for that stride (SD-O9). The rule that nothing passes through anything else is
  unchanged.
- **Nobody is asked whose thing it is.** Loose things have no owner in any world today. A thing that belongs to somebody
  would need a rule of its own.
- **A thing can be pushed ahead of the walker**, also in front of a door or a seat. The same rule then pushes it on. The
  trial shows no run in which this went wrong, but it did not look for one; AC-5 and AC-9 do.
- **Cost:** at most two more plans, and only where today's attempts fail or lead through a sitter.

**Earlier answers this changes**

| Earlier answer | What changes |
| --- | --- |
| Step 11, SD-N4, and `ARC-39` note 5: a route goes round every loose thing | still first; when no way leads round, the plan leaves things on the floor out |
| `S34-b` amendment A1, item 1 (the operator, 2026-11-27): no way round the sitters, then plan without them | step 3 comes in between |
| `ARC-75`, and #1105's note on it: what is tried, and in which order, stays as it is | the order gets steps 3 and 5; what a person takes up (#1105) is unchanged |

Unchanged: SD-N9 (plan round the person who stopped you), a blocked stride plans again (`ARC-75`).

## 5. Not in this PR

- **An act to move a thing aside**, or to pick up a carton and put it elsewhere. It would let people tidy up on purpose.
  It is a new action and needs its own design.
- **Telling the person in words that they pushed something.** The event names them and everybody there receives it, but no
  pack words it (#1156). Wording for the one who pushed: "You pushed a cardboard box aside as you walked." For the others:
  "Bob pushed a cardboard box aside as he walked." With this rule it becomes an ordinary event, so #1156 should land soon
  after this PR.
- **The café's table** (#943). That layout is better with or without this rule.
- **Choosing the thing that is easiest to push** when several stand in the way. The shortest route wins.

## 6. Reuse

No new dependency. The planner (`DEP-34`) and the push (SD-O8) exist; this PR only changes the order in which the planner
is asked.

## 7. Acceptance

| | Criterion | How |
| --- | --- | --- |
| AC-1 | A way round is always taken when there is one: a room with a carton and a free way gives the same route as before. A second case walks to a person, with one end point behind the carton and another with a longer free way: it pins what happens, as §2 states it | route test, scenario test |
| AC-2 | The carton shuts the only way: the walker arrives, and the carton lies elsewhere. And a straight passage of 3 m, just wide enough for a person, the carton on its middle line: the first walk pushes it at least 2 m and ends `stalled`; asked again, the walker gets through | scenario tests with real strides |
| AC-3 | A sitter shuts one way and the carton the other: the walker goes the carton's way and arrives. Fails when step 3 is taken out | scenario test |
| AC-4 | The carton is wedged: the walk ends `stalled`, nobody overlaps anything, and the thing lies where it lay. A thing on a table is never planned through | scenario tests |
| AC-5 | Market Town, eight seeds, 30 days, carton at (6600, 3650): at most 90 stalled walks in all, and at most 10 on any day. At the end of each run no loose thing lies so that a doorway of its place cannot be reached | hosted run, the numbers in the PR |
| AC-6 | Market Town as it is, the same seeds: at most 50 stalled walks in all; Social Café, 30 days, seeds 7, 1 and 42: at most 40; Bodies Yard, the same seeds: none | hosted run |
| AC-7 | A run saved and resumed in the middle ends as the unbroken run does, with a push before and after the break | persistence test |
| AC-8 | The planning time of a walk step in Market Town, middle and slowest of a hundred, before and after | measured, no bound |
| AC-9 | A carton pushed onto a door point: a second person can still go out through that door, and another can come in | scenario test |

The limits leave room for chance above the trial's 57, 35 and 20, and lie far below what the fault costs today (346 and
67). They are proposals, not measured spreads.

**Commits:** C1 the planner's order with AC-1 to AC-4 and AC-9, and the notes on
`ARC-75` and `ARC-39`; C2 AC-5 to AC-8 with the numbers. About 30
lines of production code in `route.rs`, whose 613 lines already pass the 500-line review mark: the attempts move into a
file of their own, `route/attempts.rs`.

## 8. Questions for the operator

- **Q1.** 没有别的路时，人能不能边走边把地上的东西（例如纸箱）推开？以前定的是：走路一律绕开地上的东西。*建议：可以。*
  代价：东西会离开原来的位置，也可能被推进角落卡住；旧存档不能继续用。不会撞到人，也不会穿过人。
  (When no other way is free, may people push a loose thing on the floor aside as they walk? Until now walks always go
  round. Recommended: yes. Price: things move, one can get stuck in a corner, and older saves cannot be continued. Nobody
  is hit or walked through.)
- **Q2.** 路被坐着的人和纸箱一起挡住时，先推纸箱，还是先试着从坐着的人那里挤过去？以前定的是后一种（S34-b）。
  *建议：先推纸箱，*因为坐着的人不会让开。
  试跑（八个种子，各 30 天，纸箱挡住路）：现在走不通的有 346 次；先试坐着的人，还剩 241 次；先推纸箱，剩 57 次。
  (When a sitter and a carton shut the way together: push the carton first, or try to get past the sitter first, as
  S34-b has it? Recommended: the carton first, because a sitter does not make room. Trial, eight seeds of 30 days, the
  way shut: 346 stalled walks today, 241 with the sitter first, 57 with the carton first.)
- **Q3.** 以后要不要单独设计一个“把东西搬开”的动作？*建议：要。*卡在角落里的纸箱，靠走路推不出来。
  (Should an act to move a thing aside on purpose come later, with its own design? Recommended: yes. Walking cannot get a
  carton out of a corner.)
