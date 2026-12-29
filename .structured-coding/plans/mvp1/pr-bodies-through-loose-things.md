# PR: when no way leads round a loose thing, people walk through it and push it aside (#972)

```text
Design revision:   3 (2026-12-29), after the red team's findings F1 to F6
Lifecycle:         DRAFT, not frozen; waits for #1105's last form, the counts taken again on it, and the operator's
                   answers (§8)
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

**Steps 3 and 5 are tried only when the question names nobody to avoid** (F6). After a stop, `movement` asks twice: first
round the person who stopped the walker, and, when that finds no way, once more without them (`ARC-330` R3), because a
person who is not walking steps aside. If bodies answered the first question with a way through a carton, the second would
never be asked, and the walker would push the carton where today a bystander makes room. So the first question gets
today's answers only, and the carton's turn comes with the second. A sitter who stopped the walker is still planned round
there, like every sitter near the line. No contract changes.

**Squeezing past a person comes before pushing.** #1105 may get a further attempt: a wide way round people first, and the
narrowest the resolver allows (510 mm between two centres) only when there is no other. All its attempts come before
steps 3 and 5, because nothing is moved. This is to be measured on #1105's last form.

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

## 3. Trials

Both ran on Linux, on #1105's head `10eacd650` with an environment switch for the rule (thrown away, never merged), 30 days
a run, 0 faults in every run. They are to be taken again on #1105's last form.

**Second trial, the rule as it stands in §2** (hosted run 52572475302, 204 runs). Walks that ended `stalled`; the difference
is the mean per run, with its standard error:

| World | Runs | Today, with #1105 | Without F6's condition | **The rule** | The rule minus today, a run |
| --- | --- | --- | --- | --- | --- |
| Market Town, carton at (6600, 3650), which shuts the way | 16 | 653 | 102 | **92** | -35.1 ± 3.7 |
| Market Town, carton where the world puts it | 40 | 275 | 186 | **182** | -2.3 ± 1.5 |
| Social Café | 12 | 114 | 69 | **70** | -3.7 ± 2.8 |

Seeds: 1 to 15 and 42 with the way shut; 1 to 39 and 42 as the world is; 1 to 11 and 42 in the café.

- **With the way shut, six of seven stalled walks are gone**, and every one of the 16 seeds is better.
- **In Market Town as it is, nothing shows that the rule does harm.** The first trial's 25 and 35 were chance. Of 40 seeds
  11 are worse, 9 better, 20 equal. The gain comes from three seeds (15, 27 and 28) in which a way was shut by itself: 118
  stalled walks there today, 16 with the rule. The other 37 seeds have 157 and 166: no difference that can be told from
  chance.
- **The Social Café** shows the same: the gain comes from two seeds (1 and 7), the others are equal but for a few walks.
- **People do not start to shove things about.** In Market Town as it is 83 pushes in 40 runs, about two a month; today 8.
  With the way shut 40 in 16 runs, in the café 39 in 12 (today 5 and 4).
- **F6 was right.** Without its condition 34 of 128 pushes in Market Town, and 14 of 54 with the way shut, came in step 5
  just after somebody had stopped the walker. With it none does.
- **Which step.** The rule's pushes in Market Town: 43 on ways of step 3, 34 on ways of step 5, 6 by chance, as today.
- **Walks to a person** (§2, the exception) are few: 14 of 218 plans through a thing in Market Town, 40 of 632 with the way
  shut, 1 of 117 in the café. Choosing the carton although another end point had a free way happened once, in the café.
- **Walks that ended `no-route`** barely change (666 and 713; 252 and 257; 343 and 335).

**First trial** (hosted run 52565708076, 66 runs, without F6's condition). It compared step 5 alone with steps 3 and 5:

| World | Seeds | Today, with #1105 | Step 5 only | Steps 3 and 5 |
| --- | --- | --- | --- | --- |
| Market Town, the way shut | 7, 1, 42, 2 to 6 | 346 | 241 | 57 |
| Market Town as it is | the same | 25 | 38 | 35 |
| Social Café | 7, 1, 42 | 67 | 13 | 20 |
| Bodies Yard | 7, 1, 42 | 0 | 0 | 0 |

- **Step 3 is needed.** Without it most stalled walks stay: a sitter and the carton shut the way together. On the same eight
  seeds the rule as it stands leaves 52.
- **It happens without our help.** In the Social Café the carton starts where the world puts it. In seed 1 somebody threw
  it to (6577, 3656), the very spot that shuts the way, and 41 walks stalled; with the rule 12 do.
- Worst day: 11 stalled walks with the way shut today, 5 with steps 3 and 5. In Bodies Yard, 22 pushes today and 30 with
  the rule.

An earlier trial on main at `babb88081`, before #1105, had 850 stalled walks with the way shut (run 52555755887). More than
half of the gain since then belongs to #1105.

**What the trials do not show:** the motivated or model controllers, the planning time, why the remaining walks stall, the
worst day under the rule as it stands (not counted), and whether squeezing past at 510 mm changes any of this.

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

Unchanged: SD-N9 (plan round the person who stopped you), `ARC-330` R3 (ask a second time without them; see §2), a
blocked stride plans again (`ARC-75`).

## 5. Not in this PR

- **An act to move a thing aside**, or to pick up a carton and put it elsewhere. It would let people tidy up on purpose.
  It is a new action and needs its own design.
- **Telling the person in words that they pushed something.** The event names them and everybody there receives it, but no
  pack words it (#1156). Wording for the one who pushed: "You pushed a cardboard box aside as you walked." For the others:
  "Bob pushed a cardboard box aside as he walked." With this rule it becomes an ordinary event, so #1156 lands with this PR
  or before it.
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
| AC-5 | Market Town, 16 seeds, 30 days, carton at (6600, 3650): stalled walks in all, and on the worst day, within the limits below. At the end of each run no loose thing lies so that a doorway of its place cannot be reached | hosted run, the numbers in the PR |
| AC-6 | Market Town as it is, 40 seeds: stalled walks within the limits below; Social Café, 30 days, twelve seeds: the same; Bodies Yard, seeds 7, 1 and 42: none | hosted run |
| AC-7 | A run saved and resumed in the middle ends as the unbroken run does, with a push before and after the break | persistence test |
| AC-8 | The planning time of a walk step in Market Town, middle and slowest of a hundred, before and after | measured, no bound |
| AC-9 | A carton pushed onto a door point: a second person can still go out through that door, and another can come in | scenario test |

**How the limits are computed.** The numbers are filled in from the last trial, on #1105's last form, by this rule and no
other: the trial's sum, plus twice the spread between its seeds (standard deviation) times the root of their number,
rounded up to the next ten. The worst day: twice the trial's. Market Town as it is has a second condition: over at least 40
seeds, the mean difference per run, this PR minus the main it lands on, is not above twice its standard error.

**Commits:** C1 the planner's order with AC-1 to AC-4 and AC-9, and the notes on
`ARC-75` and `ARC-39`; C2 AC-5 to AC-8 with the numbers. About 30
lines of production code in `route.rs`, whose 613 lines already pass the 500-line review mark: the attempts move into a
file of their own, `route/attempts.rs`.

## 8. Questions for the operator

- **Q1.** 没有别的路时，人能不能边走边把地上的东西（例如纸箱）推开？以前定的是：走路一律绕开地上的东西。*建议：可以。*
  好处：纸箱挡住路时，走不下去的情况少了大约八成半（试跑 16 次，每次 30 天：从 653 次降到 92 次）。
  代价：东西会离开原来的位置，也可能卡在角落里；旧存档不能继续用。平时没有纸箱挡路时，看不出变好或变差（试跑 40 次）。
  不会撞到人，也不会穿过人。
  (When no other way is free, may people push a loose thing on the floor aside as they walk? Until now walks always go
  round. Recommended: yes. Gain: with a carton in the way, about 85 percent fewer walks get stuck: 653 before, 92 now, in 16
  runs of 30 days. Price: things move, one can get stuck in a corner, and older saves cannot be continued. When nothing
  shuts the way, no difference can be seen in 40 runs. Nobody is hit or walked through.)
- **Q2.** 路被坐着的人和纸箱一起挡住时，先推纸箱，还是先试着从坐着的人那里挤过去？以前定的是后一种。
  *建议：先推纸箱，*因为坐着的人不会让开。
  试跑（8 次，每次 30 天，纸箱挡住路）：加上另一个还没合并的改动后，走不通的有 346 次；先试坐着的人，还剩 241 次；
  先推纸箱，剩 52 次。
  (When a sitter and a carton shut the way together: push the carton first, or try to get past the sitter first, as was
  decided before? Recommended: the carton first, because a sitter does not make room. Trial, eight runs of 30 days, the way
  shut: 346 stalled walks with another change that is not merged yet, 241 with the sitter first, 52 with the carton first.)
- **Q3.** 以后要不要单独设计一个“把东西搬开”的动作？*建议：要。*卡在角落里的纸箱，靠走路推不出来。
  (Should an act to move a thing aside on purpose come later, with its own design? Recommended: yes. Walking cannot get a
  carton out of a corner.)
