# PR RB: `rule` and `motivated` people go to bed by the tiredness the world has

**Lifecycle:** `DRAFT r1` (2026-12-24). Not frozen, not reviewed, nothing is implemented. The operator's questions are in §9.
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
counted from the `fell-asleep` and `woke` facts of the saves. The two changed settings and the arithmetic are in
`evidence/ready-for-bed/`; the saves are not in the repository.

**An earlier ruling was not followed.** `person-states.md` (agreed direction, 2026-12-13) says for PS-2: "`rule` and
`motivated` read sleepiness when disclosed (no C double count)". Its question Q-PS-13, answered with yes, puts the adoption of
`three-process` "after `rule`/`motivated` read sleepiness". The research worlds adopted it first. The same document says
that each stage "still needs its own PR design and `DESIGN FROZEN` approval", so this note is that design and not a mere
correction of code.

## 3. The levels

The published three-process model has a sleep generator with two levels of alertness without sleep inertia, S + C + U: a
person falls asleep below **8.38** and wakes above **11.38** (Ingre et al. 2014, *PLOS ONE* 9:e108679, as read for #937). On
the KSS scale that the world discloses, `10.6 − 0.6 · (S + C + U)`, they are **5.57** and **3.77**.

| Question | Level in `three-process` | Source |
| --- | --- | --- |
| Ready for bed? | KSS without inertia of 5.6 or more | the published 8.38, rounded to the disclosed tenth |
| So tired that `rule` goes to bed at any hour? | KSS without inertia of 8.5 or more | the cut of the word `fighting-sleep`, which is the scale's own level 9; the counterpart of "fully exhausted" (Q-S35-OP1). A person collapses at 9.5 |
| When would I wake by myself? | S + C + U of 11.38 | published |

None of them was fitted to our runs. The first agrees with a frozen text: `person-states.md` §2.3 calls the felt `drowsy`,
from 5.5 at about 22:45, the start of the evening, and #937 lets a person fall asleep below 10.0, so somebody who is ready for
bed is never refused.

**Why without inertia.** For about half an hour after waking the disclosed KSS is high because the person has just woken. A
controller that reads it as "ready for bed" lies down again, and every waking starts it afresh. `needs` already leaves
inertia out when it decides on a collapse (`overcome_kss_tenths`).

## 4. The design

**D1. `needs` tells the person two more numbers about themselves, in `three-process` and awake only.** They stand in the existing
`sleepiness` entry of their own record:

- `settled_kss_tenths`: the KSS without inertia, by the function that already exists;
- `rested_after_minutes`: how long they would sleep if they fell asleep now, that is, until S + C + U is 11.38.

Both are for controllers. No word is added, so a model's prompt, the clients and the felt changes stay as they are. The
constants stay with the body, and no controller computes a daily wave of its own in `three-process`. If #937 is built, its waking
level and this one are the same function in `needs`.

**D2. One reader for both models.** `mineworld_rule_controller::needs` gets one function:

```rust
/// Tiredness points past "ready for bed" (60 points are an hour of an ordinary evening); 0 or more is ready.
pub fn past_ready(felt: &Felt, linear_level: i64) -> i64
```

- In `linear` it is `tiredness − linear_level`, exactly what each controller computes today: 600 for `rule`, the value of
  `sleep_from` at this minute for `motivated`.
- In `three-process` it is read from `settled_kss_tenths`, and `linear_level` is not used: 5.6 gives 0, 4.5 gives −100, 3.4 gives −300, on
  straight lines between them; below 3.4 it is −300, and above 5.6 each tenth is 9 points. These points keep the *hours* of the
  frozen `pressure` curve: 100 points are an hour and 40 minutes before bed, 300 are five hours. On an ordinary evening the
  body has a KSS of 4.48 and 3.19 at those times.

A sibling, `minutes_to_rested`, returns `rested_after_minutes` in `three-process` and today's formula in `linear`.

**D3. The controllers use it and hold no level of their own for `three-process`.**

- `rule`: in bed inside their night when `past_ready` is 0 or more; at any hour with `exhausted_from` in `linear`, or a KSS without
  inertia of 8.5 in `three-process`. The night, the bedtime offset, the wake offset, the alarm for work and the end of a night's sleep
  stay as they are.
- `motivated`: `pressure`, the door home and the appetite for company read `past_ready` through the same curve as today. The length is
  `minutes_to_rested`. In `three-process` `sleep_from` and `wake_at` are not read, and a decisions file that sets one of them there is
  not an error, because a decisions file does not know the world's model. `MODULE_SPEC` says so.
- `drive` stays: it reads the band of the sleep urge from `motivation`, which is already derived from the KSS.

**D4. Unknown stays safe.** A `three-process` record without the two numbers (a server of an older version) is read as today.

## 5. What it gives, by arithmetic

Computed from the published curves with a decision every 15 minutes, nobody disturbed (`evidence/ready-for-bed/sim.py`; no world was
run for this table):

| | First night | Last of 14 nights | Average |
| --- | --- | --- | --- |
| `rule`, no offsets | 23:15 to 06:00 | 22:45 to 06:00 | 7.3 h |
| `rule`, wakes 90 minutes later | 23:15 to 07:30 | 23:00 to 07:30 | 8.5 h |
| `rule`, wakes 180 minutes later (the most in Market Town) | 23:15 to 09:00 | 23:30 to 09:00 | 9.5 h |
| `rule`, alarm at 05:15 | 23:15 to 05:15 | 22:30 to 05:15 | 6.7 h |
| `motivated`, no alarm | 23:15 to 06:33 | 22:46 to 06:31 | 7.7 h |
| `motivated`, alarm at 05:15 | 23:15 to 05:15 | 22:30 to 05:15 | 6.8 h |

Everybody is ready at almost the same minute on the first evening, because everybody starts the world rested at 07:00. Later nights
spread by the wake offsets.

## 6. Ways compared

| | Way | Why or why not |
| --- | --- | --- |
| **A** | **The body tells, one reader** | One source for each level; a third tiredness model needs a change in one function |
| B | Settings only: `tired_from: 435` for `rule`, other curves for `motivated`, in each research world's decisions file | Possible today without code, and used for the test in §2. But every such file must know the world's model, a forgotten one fails silently as now, the wrong length formula stays, and `exhausted_from` has no right value |
| C | Rescale `tiredness` in `three-process` so that the old thresholds fit | One number cannot hold pressure and time of day; it would change what PS-1 froze and checked against the published model |
| D | Read the sleep urge of `motivation`, as `drive` does | Only worlds with that pack have it, and it contains inertia |
| E | Use the disclosed word `drowsy` | It contains inertia: somebody just woken lies down again |

Against `ENGINEERING_RULES` §23: no hour is written, no occasion to think is added, nobody is advised. The controllers read what the
person's own body tells them.

## 7. What moves

| | Effect |
| --- | --- |
| `rule` residents in a `linear` world (every bundled world) | nothing: the same decisions, byte for byte (AC-RB-1). The same holds for `motivated` |
| `rule` residents in a `three-process` world | they go to bed from the first evening, when their body is ready inside their night, and at any hour from a KSS without inertia of 8.5. They still get up by their wake offset or their alarm. So do model-controlled people while `rule` acts for them |
| `motivated` residents in a `three-process` world | as `rule`, but without fixed hours; they wake when the body wakes, or by their alarm. They go home, and lose their appetite for company, by the same reading |
| Goldens and baselines | none is expected to move: no recorded golden or baseline of this repository has a `three-process` world. The tests that use the model (`systems/consumption/tests/needs_*.rs`, `tools/cli/tests/overcome.rs` with `overcome-town`, `needs_check.gd`) see a record with two more fields |
| Saves | no change of format; no `VERSION` is raised, an older save goes on with the new decisions |
| Recorded model requests | the prompts do not change; a recorded *world* in `three-process` can, because `rule` people in it sleep |
| Stored free runs of `rule` and `motivated` in `three-process` | must be made again before anybody compares with them, among them the comparison with `drive` of #871 |
| Paid sessions so far | true as recorded; a person whose model did not answer was driven by a `rule` that hardly went to bed |

**It must not land between two arms of a paid comparison.** Either before the first arm or after the last. A report that uses `rule` or
`motivated` as its free side names the build.

**Order with other work.** #871 (`drive`) goes first, then #729 (hungry people go out for food), then this. #729 also changes
`cognition/motivated`: `options.rs` and `considerations.rs`, in other functions, and `needs.rs` of `rule`. It leaves the sleep rules
alone, but can move sleep a little, because people walk to food. This change takes main in after it and measures again. #937
changes the body, not the controllers; either may come first, and the second one measures again.

## 8. Commits and acceptance

| | Change | Owner |
| --- | --- | --- |
| C1 | D1, with `MODULE_SPEC` | `systems/needs` |
| C2 | D2, D3 for `rule`, D4 | `cognition/rule-controller` |
| C3 | D3 for `motivated`; the evidence runs made again | `cognition/motivated` |

| | What must hold | A mutant to catch |
| --- | --- | --- |
| AC-RB-1 | In `linear`, every decision and golden of both controllers is unchanged | the reader using the KSS table in `linear` |
| AC-RB-2 | Market Town with `three-process`, seeds 1, 2 and 3, 14 days, `rule` and `motivated`: everybody with a home sleeps in the first night | 600 left in place |
| AC-RB-3 | The same runs keep the sleep bounds of AC-S35-8: at 03:00 at least 850 of 1,000 asleep, at 14:00 at most 100, 7.0 to 9.5 hours a day on average | the length by the `linear` formula |
| AC-RB-4 | Rested and woken at 07:00: nobody of the two kinds lies down again before the evening; woken at 02:00 after three hours, they do | inertia left in |
| AC-RB-5 | After a night awake `rule` stays up by day below 8.5 and lies down at 8.5 | `exhausted_from` read in `three-process` |
| AC-RB-6 | `rested_after_minutes` equals the minute at which the world's own sleeper reaches 11.38, for 100 states over a day | the daily wave left out |
| AC-RB-7 | `rule` in `three-process` keeps the shifts of AC-LE2-1: 180 of 180 | |

If AC-RB-3 misses, the levels are not tuned: the numbers go to the operator.

## 9. Questions for the operator

| | Question | Recommendation |
| --- | --- | --- |
| Q1 | In the research worlds, residents driven by rules or needs hardly sleep, because they wait for a level of tiredness that was made for the simpler tiredness model. Should they go to bed when the body model says that sleep comes by itself, at the level its authors published? | **Yes.** By calculation they then sleep about 6.7 to 9.5 hours a night. Worlds with the simpler model do not change. Old free runs of such residents in the research worlds have to be made again |
| Q2 | When? | **Before the first or after the last run of a paid comparison, never in between** |

## 10. Limits

- Everybody has the same body; `circadian_peak_minute` is the only personal value.
- The levels are for sleep that comes by itself. A person who chooses to go to bed earlier can; these two kinds do not.
- `drive` still reads a KSS with inertia; #937 answers that in the world.

## 11. Ledger

| Item | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| Cause (§2) | N/A: text | [x] 12 runs of 14 days, 2026-12-24: PASS, 0 of 33 against 33 of 33 (§2) | [ ] |
| C1 to C3 | [ ] | [ ] | [ ] |
