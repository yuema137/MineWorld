# PR RB: `rule` and `motivated` people go to bed by the tiredness the world has

**Lifecycle:** `DESIGN FROZEN (operator approved 2026-12-29, item 16)`, relayed by the coordinator. The operator's words, in this order:
"全部同意" ("agree to all"), and, about the page that asks these questions with their recommendations, "方向基本都同意，但是要注意generic 不要hardcode"
("I agree with practically all the directions, but take care that it is generic, do not hardcode"). Every question below is therefore answered as
recommended, under one condition: no name of a person, place or world in the code, and every number that a world could want different is a named
setting with a default, a unit and a source. Scope, invariants and acceptance are frozen; progress and evidence stay writable.
**Earlier rulings changed:** Q-S35-OP1 (a), "outside the night only the fully exhausted go to bed", no longer holds for `rule` in a world whose body
discloses `settled_kss_tenths` (Q3). It stays in force in every `linear` world.
**r3 (2026-12-29), for the condition:** the level and the points of D2, which r2 wrote as fixed numbers, are settings with those numbers as defaults; the
reader asks for the disclosed number and not for the name of a model; AC-RB-10 proves both on a world of its own.
**r2** (2026-12-24), after a review of r1: the
body no longer tells a predicted length of sleep (D1); `rule` has one level at every hour (§3, D3), which changes an earlier ruling (Q3); the
limits of the source are stated; #937 is quoted from its r3; new runs with a prototype of this rule (§5). A second review passed the
design with changes of the text: what is set and what is found (§5), who was counted, `sleep_until: rested` (D3).
**Base:** `origin/main` at `77d9ea4c7`. **Branch:** `docs/plan-ready-for-bed` (this note and its evidence; no code).
**Carries out:** the controller part of stage PS-2 of `person-states.md` §8, and gap G-RS-6 of #937.
**Does not change:** what a body does (#937), the alarm (#906), `drive` (#871), or any `linear` world.
**Record:** a new `ARC` number is taken when the code starts.

## 1. The problem

`needs` has two models of tiredness. `linear` is the default. `three-process` is on in the research worlds. `rule` and
`motivated` people have thresholds that were made for `linear` only. In a `three-process` Market Town none of them slept on the
first night (0 of 33 each, three seeds, three days), and the middle person slept 3.5 and 2.6 hours a day (issue #946). `drive`
people slept (30 of 33 on the first night).

It matters beyond those two controllers: `rule` is what drives a model-controlled person when the model does not answer,
and `rule` and `motivated` are the free side of our comparisons.

## 2. The cause

Both models give a tiredness from 0 to 1,000, but the same number means something else.

- `linear` rises 60 an hour while awake and reaches 1,000 after 16.7 hours.
- In `three-process` the number is sleep pressure, `T = 1000 · (ha − S) / (ha − la)`. It rises ever more slowly and never
  reaches 1,000 while awake. After a usual day it is 454 at 23:00. How sleepy a person is depends on the time of day too,
  and that is a second number, the KSS, which neither controller reads.

| Threshold | Set for | Reached in `linear` after | Reached in `three-process` after |
| --- | --- | --- | --- |
| `rule`, `tired_from` 600, in the night | an evening | 10.0 h awake | 26.0 h |
| `rule`, `exhausted_from` 1,000, at any hour | a day without sleep | 16.7 h | 215 h: in effect never |
| `motivated`, `sleep_from`, 820 to 1,000 by the hour | 22:00 to 23:00 | about 16 h | 48.6 h at the earliest |

A person who is up from 07:00 and rested has 432 at 23:00 and 556 at 06:00. The first night is over before 600. They reach
600 at 09:00 the next day, stay up, sleep in the second night, and wake rested, so that the third night is lost again.
The recorded middle values by day are 0.0, 8.0 and 2.4 hours for `rule` and 0.0, 7.7 and 0.0 for `motivated`.

**Two more faults of the same kind.**

- **How long to sleep.** `motivated`, and `rule` with `sleep_until: rested`, predict the length with the formula of `linear`
  (`mineworld_sleep::recovery`) and with a default rate, because `three-process` discloses no rate. From 454 to 50 they
  expect 5.3 hours; the body needs 7.4.
- **The time of day counts twice.** `motivated`'s curves contain a daily wave. In `three-process` the body has one already.

**A run confirms it.** Market Town with `three-process` and collapse at 9.5, 14 days, seeds 1, 2 and 3, no language model, 2026-12-24. Two runs
used today's thresholds. The other two differ in settings only: `rule` with `tired_from: 435`, and `motivated` with `sleep_from` and
`wake_at` computed from the published levels of §3 for each hour. Nothing else was changed.

| | Slept in the first night | Middle hours on day 1, 2, 3, 7, 14 | Hours a day, average | Asleep at 03:00, of 1,000 | At 14:00 |
| --- | --- | --- | --- | --- | --- |
| `rule` today | 0 of 33 | 0.0, 8.0, 2.4, 3.3, 7.7 | 4.9 | 559 | 0 |
| `rule`, 435 | 33 of 33 | 7.7, 8.3, 8.3, 8.3, 8.3 | 8.0 | 997 | 0 |
| `motivated` today | 0 of 33 | 0.0, 7.7, 0.0, 0.0, 9.0 | 4.3 | 491 | 0 |
| `motivated`, published levels | 33 of 33 | 8.0, 8.2, 8.2, 8.2, 8.2 | 8.2 | 1,000 | 0 |

So the thresholds are the cause. The run does not test this design: 435 is a value of tiredness alone, chosen by hand to be reached at
about 23:00, and both controllers still used the wrong length formula. The build was #871's branch, which leaves `rule` and `motivated`'s
sleep rules as on `main`. The hours were
counted from the `fell-asleep` and `woke` facts of the saves. The two changed settings are in `evidence/ready-for-bed/`. §5 has the runs of
this design.

**An earlier ruling was not followed.** `person-states.md` (agreed direction, 2026-12-13) says for PS-2: "`rule` and
`motivated` read sleepiness when disclosed (no C double count)". Its question Q-PS-13, answered with yes, puts the adoption of
`three-process` "after `rule`/`motivated` read sleepiness". The research worlds adopted it first. The same document says
that each stage "still needs its own PR design and `DESIGN FROZEN` approval", so this note is that design and not a mere
correction of code.

## 3. The level

The published three-process model has a sleep generator with two levels of alertness without sleep inertia, S + C + U: a
person falls asleep below **8.38** and wakes above **11.38** (Ingre et al. 2014, *PLOS ONE* 9:e108679, as read for #937). On
the KSS scale that the world discloses, `10.6 − 0.6 · (S + C + U)`, they are **5.57** and **3.77**. This design uses the first:

> **Ready for bed: a KSS without inertia of 5.6 or more, at any hour.** It is the published 8.38, rounded to the disclosed tenth, and the default of
> the setting `ready_for_bed.from_kss_tenths` (D2).

It was not fitted to our runs. It agrees with a frozen text: `person-states.md` §2.3 calls the felt `drowsy`, from 5.5 at about 22:45, the
start of the evening. #937 (r3) refuses sleep at an S + C + U of 11.38 or more, and within two hours of waking at 10.0 or more. At a KSS of 5.6
the sum is at most about 8.4, so somebody who is ready for bed is never refused.

**What the source does not show.**

- 8.38 and 11.38 are the *default* of a generator that was made to fill in sleep that nobody recorded. The authors write that it predicted sleep
  "reasonably well in one specific compressed shift sequence" and "has otherwise not been validated". The same paper finds a better one: S + C
  below 8 and above 13, with a phase for each person. Our bodies have one phase for all, so it cannot be used yet.
- 8.38 is the level of *falling asleep*, not of going to bed. In our world the two are one act, so it is the right one of the two. Real people lie
  down somewhat earlier.
- The generator has two more rules, which are **not** taken over: no sleep within an hour of duty, and none in the first two hours after waking.
  The second is the body's matter, and #937 has a form of it.

**Why one level for `rule`, also by day.** In `linear`, `rule` goes to bed outside the night only at 1,000, "fully exhausted" (operator, Q-S35-OP1). r1 took
a KSS of 8.5 for its counterpart. By arithmetic that never works by day:

| | `linear`, 1,000 | `three-process`, 8.5 | `three-process`, 5.6 |
| --- | --- | --- | --- |
| Up since 07:00 | after 16.7 h, at 23:40 | after about 41 h, at about midnight of the second night | at 23:04 |
| Night worker, up since 14:00, off at 06:00 | 06:40: goes to bed | 00:47 the next night, at work | at once: the KSS is 6.8 at 06:00, 6.0 at 12:00 and 5.3 at 18:00 |

With 8.5 a night worker would not sleep on that day at all. With 5.6 at any hour they do, and it brings no naps to the others: after four hours
of sleep or more nobody is ready again before about 21:10. By day it works only after a night awake or after about three hours of sleep.

**Why without inertia.** For about half an hour after waking the disclosed KSS is high because the person has just woken. A
controller that reads it as "ready for bed" lies down again, and every waking starts it afresh. `needs` already leaves
inertia out when it decides on a collapse (`overcome_kss_tenths`).

## 4. The design

**D1. `needs` tells the person one more number about themselves, in `three-process` and awake only:** `settled_kss_tenths`, the KSS without
inertia, by the function that already exists. It stands in the `sleepiness` entry of their own record. It is a present state, "how sleepy I am
apart from having just woken", and no prediction: `ENGINEERING_RULES` §23 E-9 forbids a future minute in a person's own Observation, so the body
does not tell how long a sleep would last. No word is added. Model-controlled people do not see the number: their prompt is made from the words, and it stays as it is,
as do the clients. No controller computes a daily wave of its own in `three-process`.

**D2. One reader for both models.** `mineworld_rule_controller::needs` gets one function:

```rust
/// Tiredness points past "ready for bed" (60 points are an hour of an ordinary evening); 0 or more is ready.
pub fn past_ready(felt: &Felt, ready: &ReadyForBed, linear_level: i64) -> i64
```

The level and its approach are one block of settings, the same for both controllers. The whole block and each key may be left out:

```yaml
ready_for_bed:
  from_kss_tenths: 56            # tenths of a KSS without inertia, 10 to 90. Ingre et al. 2014: S + C + U = 8.38 (§3)
  before:                        # points under "ready", for so many tenths under the level; straight lines between
    - { tenths: 11, points: 100 }   # an hour and 40 minutes before bed on an ordinary evening
    - { tenths: 22, points: 300 }   # five hours before. Nothing falls below the last entry
  past_points_per_tenth: 9       # points for each tenth above the level
```

`before` is stated from the level, so a world that moves the level moves the evening with it. Entries must rise in both numbers; a block that does not is
refused with the key and the bound, as every other setting is.

- In `linear` it is `tiredness − linear_level`, exactly what each controller computes today: 600 for `rule`, the value of
  `sleep_from` at this minute for `motivated`.
- Where the record has `settled_kss_tenths` it is read from that and `ready_for_bed`, and `linear_level` is not used. The reader looks at the number and not
  at the name of the model, so another body model that discloses it is served without an edit. With the defaults 5.6 gives 0, 4.5 gives −100, 3.4 gives
  −300; below 3.4 it is −300, and above 5.6 each tenth is 9 points. These points keep the *hours* of the
  frozen `pressure` curve: 100 points are an hour and 40 minutes before bed, 300 are five hours. On an ordinary evening the
  body has a KSS of 4.48 and 3.19 at those times.

**D3. The controllers use it and hold no level of their own for `three-process`.**

- `rule`: to bed when `past_ready` is 0 or more, **at any hour**. A sleep begun in the night (22:00 to 06:00) runs to the night's end plus the wake
  offset, as today. A sleep begun outside it lasts `usual_sleep_minutes`, not until the next end of a night, which could be 14 hours. The alarm for work
  ends both. The bedtime offset has no work left in `three-process`, because the body says when. With `sleep_until: rested` a sleep lasts `usual_sleep_minutes` at
  every hour in `three-process`; the formula of `linear` is not used there (§2).
- `motivated`: it can choose sleep only when `past_ready` is 0 or more, and then the choice weighs as it does today at the level. The door home and the
  appetite for company read `past_ready` through the same curve as today, so people go home and grow quiet in the hours before. A sleep lasts
  `usual_sleep_minutes`, or until the alarm for work. *Why sleep needs the plain level:* today's curve already gives sleep a part of its weight 100 points early.
  In the first prototype that sent people to bed at about 20:45, and some of them, up at 04:00 or 05:00, went back to bed for another eight hours, because
  the body is least alert at that time (§5).
- **`usual_sleep_minutes`: 480** is a new setting of both, read in `three-process` only: how long this person means to sleep. It is a habit of the
  controller and no knowledge of the body. The number is the middle of the 7 to 9 hours recommended for adults (Hirshkowitz et al. 2015, *Sleep
  Health*; seen as quoted by a search, the full text could not be opened). When a world has #937, the body wakes its sleeper; whichever of the two is built second then sets this
  setting to the longest sleep allowed in those worlds, so that the body or the alarm ends every sleep.
- **What "in the night" means** is the existing setting `night` of `rule` (22:00 to 06:00 by default).
- **A setting that does nothing says so.** `tired_from`, `exhausted_from`, `bedtime_spread_minutes`, `sleep_from` and `wake_at` are not read in `three-process`, nor
  `usual_sleep_minutes` and `ready_for_bed` in `linear`. If a decisions file *writes* one that its world does not read, the program prints one line at start that
  names the model and the settings: at the place that knows both the world and the decision list (`seat_models` in `tools/cli`). It is no error, because one decisions file may serve several worlds. Each controller names
  its own settings; the program does not know them.
- `drive` stays: it reads the band of the sleep urge from `motivation`, which is already derived from the KSS.

**D4. Unknown stays safe.** A `three-process` record without the number (a server of an older version) is read as today.

## 5. What it gives

**Measured with a prototype.** `main` at `0130d6da2` with D1 to D3 put in by hand (`prototype.patch`, as it was after the repair below, not meant to be
merged; it has no new setting, no line at start, and leaves `sleep_until: rested` as it is). Market Town with `three-process` and collapse at 9.5, 14 days, seeds 1 to 6, no
language model, 2026-12-24. All rows ran from one program, with the change switched on or off. Market Town has no night
shift, so in this copy Grace works 22:00 to 06:00. Otto is not counted: no controller drives him, so he collapses every second night with or without this change.

**What is found and what is set.** The runs find *when* people go to bed, and that they do so from the first evening. *How long* they sleep is our setting and
no result: `motivated` sleeps the 480 minutes of its setting (624 of 792 finished sleeps, the others are shorter), and `rule` until its own time to get up (06:00 and up to
three hours of its own, from ATUS, older than this design) or its alarm. What speaks for the length is the arithmetic below: with #937 the body alone gives about
7.7 hours, without a number of ours.

| Goes to bed | One in ten before | Middle | Nine in ten before |
| --- | --- | --- | --- |
| `rule` today | 22:30 | 23:15 | 04:30; 702 finished sleeps in 840 nights, 292 of them under five hours |
| `rule` changed | 22:45 | 23:15 | 23:30 |
| `motivated` today | 21:15 | 22:00 | 00:00; 437 finished sleeps in 840 nights |
| `motivated` changed | 22:45 | 23:00 | 23:15 |

| The ten residents with a controller and no night work, six seeds each | Slept in the first night | Middle hours on day 1, 2, 3, 7, 14 | Hours a day: least, average, most | Asleep at 03:00, of 1,000 | At 14:00 |
| --- | --- | --- | --- | --- | --- |
| `rule` today | 0 of 60 | 0.0, 8.0, 3.0, 3.3, 7.5 | 4.5, 4.9, 5.2 | 639 | 0 |
| `rule` changed | 60 of 60 | 7.5, 8.2, 8.2, 8.2, 8.4 | 6.6, 8.1, 9.3 | 1,000 | 0 |
| `motivated` today | 0 of 60 | 0.0, 7.7, 0.0, 0.0, 9.0 | 3.7, 4.3, 4.5 | 560 | 0 |
| `motivated` changed | 60 of 60 | 7.7, 8.2, 8.0, 8.0, 8.0 | 6.5, 7.8, 8.0 | 1,000 | 0 |

With the change nobody of them begins a sleep between 08:00 and 20:00, and nobody collapses. The one with the least is Alice, whose work begins at 05:30.

| The night worker, six seeds | In bed | Hours a day | Collapses in 14 days |
| --- | --- | --- | --- |
| `rule` today | collapses at about 02:40, every second night, at work | 4.2 to 4.3 | 7 |
| `rule` changed | between 06:30 and 07:45, for eight hours | 7.4 to 7.5 | 0 |
| `motivated` today | as `rule` today | 4.3 | 7 |
| `motivated` changed | at 06:15, for eight hours | 7.5 | 0 |

*Beside ATUS "Sleeping"* (Table A-3, 2025), the share asleep in each hour of the day is off by 90 of 1,000 on average for `rule` (151 today) and by 97 for
`motivated` (174 today). The table's own sum is 8.8 hours a day; ours on days 2 to 14 are 8.1 and 7.8. The share is too high at 02:00 (1,000 against 944) and too low at 22:00 (69 and 61 against 471) and at 09:00 (0 against 136): everybody has the same body, so
almost everybody goes to bed within an hour. This repairs that people do not sleep; it does not give a town the spread of real bedtimes.

*A first prototype showed a fault of this design,* now repaired in D3: `motivated` weighed sleep by today's gradual curve, went to bed at about 20:45, slept 8.5 hours a
day on average, and in its three runs 39 sleeps began between 05:00 and 20:00, most of them eight hours long after a full night. That was on seeds 1 to 3.
The repaired version was then run on seeds 4 to 6 too, which it had not seen, and gives the same: 30 of 30 in the first night, the middle one to bed at 23:15 and 23:00,
8.1 and 7.8 hours.

`count.py` counts and `count.txt` is its output; the saves are not in the repository.

**By arithmetic**, from the published curves with a decision every 15 minutes and nobody disturbed (`sim.py`):

| | As proposed: first night, last of 14, hours a day | With #937, where the body wakes them if that is earlier |
| --- | --- | --- |
| `rule`, up at 06:00 | 23:15 to 06:00, 22:45 to 06:00, 7.3 | the same |
| `rule`, up 90 minutes later | 23:15 to 07:30, 23:00 to 07:30, 8.5 | 23:15 to 06:33, 22:46 to 06:31, 7.7 |
| `rule`, up 180 minutes later (the most in Market Town) | 23:15 to 09:00, 23:30 to 09:00, 9.5 | as the row above, 7.7 |
| `rule`, alarm at 05:15 | 23:15 to 05:15, 22:30 to 05:15, 6.8 | the same |
| `rule`, works 22:00 to 06:00 | 06:00 to 14:00 every day, 7.8 | 06:00 to 11:06, 06:05 to 11:35, 5.4 |
| `motivated`, no alarm | 23:15 to 07:15, 23:00 to 07:00, 8.0 | 23:15 to 06:33, 22:46 to 06:31, 7.7 |
| `motivated`, alarm at 05:15 | 23:15 to 05:15, 22:30 to 05:15, 6.8 | the same |
| `motivated`, works 22:00 to 06:00 | 06:00 to 14:00 every day, 7.8 | 06:00 to 11:06, 06:05 to 11:35, 5.4 |

With #937 everybody without an alarm sleeps about 7.7 hours, and the night worker 5.4, because the time of day wakes a body before noon.

## 6. Ways compared

| | Way | Why or why not |
| --- | --- | --- |
| **A** | **The body tells, one reader** | One source for each level; a third tiredness model needs a change in one function |
| B | Settings only: `tired_from: 435` for `rule`, other curves for `motivated`, in each research world's decisions file | Possible today without code, and used for the first test in §2. But every such file must know the world's model, a forgotten one fails silently as now, the wrong length formula stays, and `exhausted_from` has no right value |
| C | Rescale `tiredness` in `three-process` so that the old thresholds fit | One number cannot hold pressure and time of day; it would change what PS-1 froze and checked against the published model |
| D | Read the sleep urge of `motivation`, as `drive` does | Only worlds with that pack have it, and it contains inertia |
| E | Use the disclosed word `drowsy` | It contains inertia: somebody just woken lies down again |
| F | No new number: the KSS of today, 5.6 or more, while the felt word is not `just-woken` (RS-3 of #937) | **The same rule for bedtime within a tenth**, and one field less. But it exists only after #937 is built, and `motivated` also reads the hours *before* bed (4.5 and 3.4), where a morning's inertia would count as evening. If the operator wants no new number, this is the way, and this design then waits for #937 |
| G | The body also tells how long a sleep would last (r1) | A future minute in a person's own Observation: forbidden by §23 E-9 and once already taken out (`motivation.md` C1) |
| H | A second, higher level for `rule` by day (r1: 8.5) | It is never reached by day (§3) |

Against `ENGINEERING_RULES` §23: no occasion to think is added, nobody is advised, and nothing about the future is told. The one hour in use is
`rule`'s night, which it has today and which now decides only how long a sleep is meant to last. The controllers read what the person's own body tells them.

## 7. What moves

| | Effect |
| --- | --- |
| `rule` residents in a `linear` world (every bundled world) | nothing: the same decisions, byte for byte (AC-RB-1). The same holds for `motivated` |
| `rule` residents in a `three-process` world | they go to bed when their body is ready, from the first evening and at any hour. After a sleep in the night they still get up by their wake offset or their alarm. So do model-controlled people while `rule` acts for them |
| `motivated` residents in a `three-process` world | as `rule`, but without fixed hours; they sleep 480 minutes or until their alarm. They go home, and lose their appetite for company, by the same reading |
| Goldens and baselines | none is expected to move: no recorded golden or baseline of this repository has a `three-process` world. The tests that use the model (`systems/consumption/tests/needs_*.rs`, `tools/cli/tests/overcome.rs` with `overcome-town`, `needs_check.gd`) see a record with one more field |
| Saves | no change of format; no `VERSION` is raised, an older save goes on with the new decisions |
| Recorded model requests | the prompts do not change; a recorded *world* in `three-process` can, because `rule` people in it sleep |
| Stored free runs of `rule` and `motivated` in `three-process` | must be made again before anybody compares with them, among them the comparison with `drive` of #871 |
| Paid sessions so far | true as recorded; a person whose model did not answer was driven by a `rule` that hardly went to bed |

**It must not land between two arms of a paid comparison.** Either before the first arm or after the last. The paid comparisons now run on a pinned copy
of the program, so this change cannot reach a run in progress, and neither waits for the other. A report that uses `rule` or
`motivated` as its free side names the build.

**Order with other work.** #871 (`drive`) is on main. #729 (hungry people go out for food) may come before or after; the second one measures again. #729 also changes
`cognition/motivated`: `options.rs` and `considerations.rs`, in other functions, and `needs.rs` of `rule`. It leaves the sleep rules
alone, but can move sleep a little, because people walk to food. #937
changes the body, not the controllers; either may come first, and the second one sets `usual_sleep_minutes` (D3) and measures again.

## 8. Commits and acceptance

| | Change | Owner |
| --- | --- | --- |
| C1 | D1, with `MODULE_SPEC` | `systems/needs` |
| C2 | D2, D3 for `rule`, D4 | `cognition/rule-controller` |
| C3 | D3 for `motivated`; the line at start; the evidence runs made again, with the ATUS table | `cognition/motivated`, `tools/cli` |

| | What must hold | A mutant to catch |
| --- | --- | --- |
| AC-RB-1 | In `linear`, every decision and golden of both controllers is unchanged | the reader using the KSS table in `linear` |
| AC-RB-2 | Market Town with `three-process`, seeds 1 to 6, 14 days, `rule` and `motivated`: everybody whom a controller drives sleeps in the first night | 600 left in place |
| AC-RB-3 | The same runs keep the sleep bounds of AC-S35-8: at 03:00 at least 850 of 1,000 asleep, at 14:00 at most 100, 7.0 to 9.5 hours a day on average; the middle one goes to bed between 22:30 and 23:45. For `motivated` the hours are met almost by the setting alone, so the other three are the test | the length by the `linear` formula; `sleep_until: rested` left on it |
| AC-RB-4 | Rested and woken at 07:00: nobody of the two kinds lies down again before the evening. In bed at 23:00 and woken at 01:00 after two hours: they do, at their next decision | inertia left in; the curve of `pressure` for sleep in place of the level |
| AC-RB-5 | A `rule` night worker in a small world of the test's own, at work 22:00 to 06:00: in bed before 08:00, for no more than 480 minutes, on each of five days. Market Town has no night shift | 8.5 by day; the length to the next end of the night |
| AC-RB-6 | A decisions file that writes `tired_from` for a `three-process` world gives one line that names it; the same file in a `linear` world, and a file without it, give none | the line for defaults that nobody wrote |
| AC-RB-7 | The `needs` record of a person has no field about a future minute, and a model's prompt is byte for byte the same with and without `settled_kss_tenths` | r1's predicted length |
| AC-RB-8 | `rule` in `three-process` keeps the shifts of AC-LE2-1: 180 of 180 | |
| AC-RB-10 | A small `three-process` world of the test's own, no bundled one, with its own people and places: with `from_kss_tenths: 50` they go to bed earlier than with the default by the time their own `settled_kss_tenths` took from 5.0 to 5.6, and with `usual_sleep_minutes: 420` they sleep 420 minutes. `rule` and `motivated` alike. A `ready_for_bed` whose entries do not rise is refused | 56, 480 or a point of the curve written into the code; one controller reading its own copy |
| AC-RB-9 | Share asleep by hour beside ATUS *Sleeping* (Table A-3, 2025), the check that PS-2 asks for: reported with the mean distance, without a bar | |

If AC-RB-3 misses, the levels are not tuned: the numbers go to the operator.

## 9. Questions for the operator, answered

**Answered 2026-12-29 as recommended (item 16a, 16b and 16c of the page): Q1 yes, Q2 before the first or after the last run, Q3 yes, in the research worlds.**

- **Q1. In the research worlds, residents driven by rules or needs hardly sleep, because they wait for a level of tiredness made for the simpler
  tiredness model. Should they go to bed at the level at which the published body model falls asleep?**
  Recommended: yes. In test runs of 14 days they then went to bed at about 23:00 from the first evening on; today none of them sleeps in the first
  night. How long they sleep is our setting, not a result: until each one's own time to get up between 06:00 and 09:00, or for eight hours, or until
  the alarm for work. The same holds for a model-controlled person whenever the model does not answer and rules act for them. Cost: the level is the
  published default, but its authors tested it little; old free runs of such residents in these worlds must be made again. Worlds with the simpler
  model do not change.
- **Q2. When?**
  Recommended: before the first or after the last run of a paid comparison, never in between.
- **Q3. Should residents driven by rules also go to bed by day when they are that tired, for example after a night shift? You decided earlier that
  outside the night only the fully exhausted do.**
  Recommended: yes, in the research worlds. In this body model full exhaustion comes only in the second night, so a night worker would not sleep at
  all after the shift. After four hours of sleep or more nobody goes to bed by day because of this. Cost: somebody who slept only about three
  hours may lie down again in the morning.

## 10. Limits

- Everybody has the same body; `circadian_peak_minute` is the only personal value.
- The level is for sleep that comes by itself. A person who chooses to go to bed earlier can; these two kinds do not.
- A person kept awake for long sleeps the usual length and no longer, until the body itself wakes its sleeper (#937).
- One phase for all: bedtimes are much closer together than those of real people (§5).
- What wakes a sleeper is not changed here. Alice, who goes to bed first, was woken four times on three nights in seed 1 and once in seed 2: other `rule`
  residents, who were still up, chose the act `shove` on her, and the world recorded that she woke because she "acted" (#957).
- A `rule` person whose shift ends inside the night, at 05:00 for example, sleeps until the night's end and their own time to get up, and may then lie down
  again for a usual sleep, because D3 lets a sleep begun in the night end with it.
- `drive` still reads a KSS with inertia; #937 answers that in the world.

## 11. Ledger

| Item | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| Cause (§2) | N/A: text | [x] 12 runs of 14 days, 2026-12-24: PASS, 0 of 33 against 33 of 33 (§2) | [x] red team, 2026-12-24: the cause holds |
| Prototype of D1 to D3 (§5) | N/A: throwaway, kept as `prototype.patch` | [x] 24 runs of 14 days, seeds 1 to 6, 2026-12-24: PASS for the marks of AC-RB-2 and AC-RB-3; the night worker as AC-RB-5 asks. The other criteria: NOT RUN | [x] red team, 2026-12-24: PASS with changes of the text, made here |
| Answers and the condition "generic, not hardcoded" (r3) | [x] D2's numbers are settings; AC-RB-10 added | N/A: text | [ ] red team |
| Answers, their condition: review of r3 | N/A | N/A | [x] coordinator, 2026-12-29: agreed, with the two additions below |
| C1 to C3 | [x] `04be04d2a` (as one commit: the reader, its two users and the disclosed number only compile together), `42885b56c`, `5a0d7363b` | [x] clippy and the tests of `needs`, `rule-controller`, `motivated`, `decision`, `consumption` and seven binaries of `mineworld-cli` (hosted 52687500326), `ready_for_bed` and `reference` after their repair, and the free runs (hosted 52692821595): PASS | [x] red team, 2026-12-29, #1260 at cc3d24383: PASS, given green CI; its two remarks are in §10 and `ARC-425` |

**Criteria, on the built program.** The free runs are in `evidence/ready-for-bed/count-built.txt`.

| | Result |
| --- | --- |
| AC-RB-1 | PASS: the goldens and decision tests of both controllers are untouched and green |
| AC-RB-2 | PASS: 60 of 60 in the first night for `rule` and for `motivated`; 0 of 60 before |
| AC-RB-3 | PASS: at 03:00 1,000 of 1,000 asleep, at 14:00 none; 8.1 and 7.8 hours a day; the middle one to bed at 23:15 and 23:00 |
| AC-RB-4 | PASS: `ready_tests.rs`, `needs_tests.rs` of `motivated`, `needs_sleepiness.rs` |
| AC-RB-5, 6, 10 | PASS: `tools/cli/tests/ready_for_bed.rs` in Lantern Quay, a world of the test's own |
| AC-RB-7 | PASS: `needs_sleepiness.rs`; `test_felt.py` |
| AC-RB-8 | PASS: 270 of 270 shifts, seeds 1, 7 and 42, 30 days |
| AC-RB-9 | reported: off by 90 of 1,000 on average for `rule` (150 before), 97 for `motivated` (172 before) |

**Added at the review of r3.** Every tenth under the level is under "ready", also on a gentle curve (`{tenths: 11, points: 5}`), because the share is rounded
away from it; an empty `before` is refused; both have a test. At `from_kss_tenths` it is said that a person sent to bed far under the default lies down before
their body would fall asleep, which a world with #937 would refuse.

**Bounded deviation.** D3's line at start names a setting that "a list wrote". The reader sees values and not whether they were written, so it names a setting that
differs from its default. Somebody who writes the default out is told nothing, and nothing else would happen to them either.
