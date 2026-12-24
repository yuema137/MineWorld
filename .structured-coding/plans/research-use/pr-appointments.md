# PR AP: a person comes to an appointment by their own alarm and what they perceive

**Lifecycle:** `DRAFT r3` (2026-12-24): r2 took in the red team's five corrections; r3 adds the alarm for the first part
of the day (D7) and changes Q3. Not frozen, and nothing here is approved. The operator's questions are in §9.
**Base:** `origin/main` at `dc0273b48`. **Branch:** `docs/plan-appointments` (this note; no code).
**Carries out:** audit rows L-6, L-15 and L-19 of `audit-emergence.md` (Q-EM-3, approved in principle).
**Depends on:** #905 (what a sleeping person perceives), which is a draft. See §7.
**Proposed record:** `ARC-409`, to be checked again when the code starts.

## 1. The problem

A person who must be somewhere at a fixed time (`punctual`: a shift, today) is brought there by their controller, not by
anything in the world:

| Where | What it does | Why it is a patch (ENGINEERING_RULES §23) |
| --- | --- | --- |
| Model seats: `upcoming_due` in `triggers.py`, called by `_offer_upcoming` in `seat.py` and in `lockstep.py` | From 60 minutes before the start (`horizon_minutes`) it consults the person every 15 minutes (`reask_minutes`) until they walk or are there | A clock trigger (forms 1 and 2). E-4 allows a Commitment's own instant, "never a lead time or a repeated re-ask" |
| The same, asleep | Nothing in it looks at sleep. A sleeping person is asked, answers `go`, and that wakes them | They think while asleep, and the reason they wake exists nowhere in the world |
| Model seats: the plan line in `situation.py` | "…; I mean to be there when it begins." | Puts an intention in their mouth (form 4) |
| Model seats: the sleep hint in `prompt.py` | "(480 for a night)" | A suggested duration (form 4) |
| `rule` and `motivated` seats: rung 0, `asleep()` in `needs.rs` | A sleeper returns `wake` when their commute falls due | The same thinking while asleep. E-8 asks for one rule for every controller |

The question of this design: how does a person come to think of an appointment, awake and asleep, by a world rule and by
what they can perceive?

## 2. What exists already

- **Alarms are in the world.** `sleep {for: minutes}` and `sleep-until {at}` both store an alarm in `Asleep`. The world
  wakes the person at that instant (`woke`, reason `alarm`), and `alarm-set` tells the sleeper alone. The person chooses the
  time, inside the bounds the place discloses (`sleep-terms`, 15 to 840 minutes by default).
- **`sleep-until` is offered with one time only,** 07:00 the next morning (`morning_minute`). It fits no shift that starts
  before 07:00 or is a walk away at 07:00. Another length needs `sleep`, in minutes, so a model must do the subtraction.
- **Waking is an occasion to think.** The seat's `feeling` consult falls due when a person goes from asleep to awake.
- **At bedtime the person can read what they need.** The prompt gives the time now, the appointment's start and place, and
  the walk in minutes.
- **`agenda`** consults an awake person when a part of their day begins. That is the Commitment's own instant, so it is
  lawful, and for a part that needs a walk it is already too late to be on time.
- **`rule` and `motivated` already choose their alarm at bedtime.** `sleep_minutes_until` sleeps no longer than to the time
  they must leave for the next punctual part (`wake_for_commute`). Rung 0 is a second mechanism on top.
- **Consequences exist and are perceived.** `late-for-shift` reaches the employee as a complaint, a warning at the second
  and a final warning at the third within 7 days. Nobody is dismissed. Pay deductions are off by default.

## 3. What the recorded sessions show

`evidence/appointments/shifts.py` reads the 15 sessions of the v2.3 comparison (three days each, every resident driven by
a small language model). Its output is `evidence/appointments/v2.3-shifts.txt`. Market Town and the 30-person world are
kept apart, because in the second many walks take 50 to 95 minutes, longer than the 60-minute horizon.

| | Market Town, 13 sessions | 30 people, 2 sessions |
| --- | --- | --- |
| Shifts | 221 | 102 |
| On time / late / absent | 163 / 31 / 27 | 54 / 29 / 19 |
| **Asleep one hour before the start** | 100 | 40 |
| of them, woken by `upcoming` | 65 (58 on time) | 16 (4 on time) |
| of them, woken by their own alarm before the start | 8 (7 on time) | 0 |
| of them, still asleep at the start | 27 (22 "present", see point 5) | 28 (13 "present"; 4 had been woken by `upcoming` and slept again) |
| own alarm early enough for the walk | 18 of 100 | 1 of 40 |
| **Awake one hour before the start** | 121 | 62 |
| on time, and the walk was chosen at an `upcoming` consult | 25 | 10 |
| of them, with a consult of another kind in the hour before they had to leave | 25 | 5 |
| late or absent | 45 | 25 |

What follows from it:

1. **Asleep, the trigger does the work that an alarm does in life.** Of the 65 people it woke in Market Town, 11 had an
   alarm early enough. For 20 the alarm was 1 to 20 minutes too late. For 34 it was later than that.
2. **They had the facts, and set the alarm badly.** In both worlds, all 155 accepted `sleep` acts with a shift in the
   next 12 hours were chosen from a prompt that gave the shift's start. 82 of the 155 set an alarm after that start. Why
   is not known. The prompt suggests 480 minutes, and 314 of all 487 accepted `sleep` acts were exactly that. The hint may be
   one reason, but the two worlds disagree and 33 of the 82 late alarms had another length:

   | Alarm after the start | exactly 480 minutes | another length |
   | --- | --- | --- |
   | Market Town | 24 of 50 (48 %) | 20 of 32 (62 %) |
   | 30 people | 25 of 33 (76 %) | 13 of 40 (32 %) |

3. **15 of those 65 had chosen no alarm at all.** They had fallen asleep from exhaustion (`overcome-by-sleep`), where the
   world wakes a person when they are rested. They got up by choosing `walk-to`. The world refuses the act `wake` to such a
   sleeper and accepts `walk-to` from them. That inconsistency is #908.
4. **Awake, the picture is mixed.** All 45 awake people in Market Town who were late or absent had been asked by `upcoming`
   at least once, as had 23 of the 25 in the other world. So the trigger does not always make people come. But without it, some
   would have had no occasion to think in time. In the hour before they had to leave, 32 of 121 awake people in Market Town
   and 39 of 62 in the other world had no consult of another kind (some of them had already left). Of those who left at an
   `upcoming` consult, all 25 in Market Town had another one in that hour, but only 5 of 10 in the other world. Occasions to
   think come in bursts: without `upcoming`, 54 % and 47 % of all awake time lies in gaps of more than two hours.
5. **"On time" is flattered.** 22 and 14 of the people counted present were asleep at their workplace when the shift began:
   `employment` asks only where they are. That is a separate finding (#907) and is not
   changed here.

Method and limits: a person counts as woken by `upcoming` when such a consult, logged asleep, chose an act at most 60
seconds before the `woke`. Consults that chose nothing are not counted. One model, one prompt, two worlds.

## 4. The ways compared

The last column takes Market Town's 163 on-time shifts of 221 (74 %) and removes what each way removes, **as if nobody
behaved differently**. It is arithmetic on old sessions, not a forecast.

| Way | By a world rule or perceivable? | Asleep | Awake | On time, if nobody adapts |
| --- | --- | --- | --- | --- |
| **W0** Keep `upcoming` | No | woken by the controller | asked four times | 163 (74 %) |
| **W1** Silence it only while asleep | Half: the awake trigger stays a patch | own alarm only | as today | about 114 (52 %) |
| **W2** Drop it, nothing in its place, hint and offer unchanged | Yes | own alarm only, set in minutes, with "480" suggested | other occasions only | between 89 and 114 (40 to 52 %) |
| **W3** Drop it, and let the person set the alarm **as a clock time**, with no suggested length | Yes: the alarm is an act of the person and a fact of the world | the time they chose wakes them | as W2 | W2's range, plus at most 36 of the 49 lost sleepers, those who chose their sleep (the other 13 fell asleep from exhaustion). Nobody knows yet whether alarms get better |
| **W4** The clock as something perceived awake: a uniform rhythm (`think_every_minutes`) | Yes, as the declared interim of `motivation.md` | nothing | a thought every N minutes, about anything | not measurable here: it was 0 in all 15 sessions |
| **W5** An alarm that can also be set while awake, for any time | Yes: a world object, like a phone's alarm | as W3 | it rings, and the person thinks | not measurable: no such act exists |
| **W6** A felt state, "I must leave soon", from the `commitment` motive (MT-4) | Yes: occasion 2 of E-4, for every controller | nothing, a sleeper does not feel it | the change of the state is the occasion | not measurable: MT-4 is not built |

How the numbers are made: 58 on-time people were woken by `upcoming`, 9 of them with an early enough alarm, so 49 are lost
(163 − 49 = 114). If the 25 who left at an awake `upcoming` consult were all lost too, 89 remain. For 18 of the 49 the
alarm was at most 18 minutes too late, so they would come late rather than stay away. In the 30-person world the same
arithmetic takes 54 of 102 on time (53 %) to between 40 and 50 (39 to 49 %).

- **W1 is rejected.** It removes the larger half of the defect and keeps a lead-time trigger that E-4 names and forbids.
- **W4 is rejected as the answer.** The rhythm stays available as a declared setting. An earlier comparison with a
  60-minute rhythm doubled the calls and did not improve sleep (`pr-mt2-drive-occasions.md`).
- **W5 is lawful and realistic.** It is also a new act, a new component and a new fact. The gaps of §3, point 4 are the
  case for it, mostly from the 30-person world. MT-4 may close the same gaps without a new object, so W5 is kept for later
  (Q4).
- **W6 is the agreed answer** if lateness turns out too high (Q-EM-3, `audit-emergence.md` §7.1). It is already planned as
  MT-4 and is not built a second time here.

**Recommendation: W3 now, W6 when MT-4 comes.**

Research, for plausibility and not as a parameter. People who must do something at a set time do better when they check a
clock often and shortly before it (Joly-Burra et al. 2022, *Psychology and Aging*, doi 10.1037/pag0000693): awake, coming in
time depends on noticing the time. Waking at a chosen time without external help is the exception: 125 of 715 participants in
17 studies called themselves self-awakeners (Verga et al. 2023, *PLOS ONE*, doi 10.1371/journal.pone.0283221), and 5 % of 362
students did so consistently over five years (Ikeda and Hayashi 2012, *Nature and Science of Sleep*, doi
10.2147/nss.s33861). So the world does not wake people for their shift by itself. Abstracts were read, not the full papers.

## 5. Design

**D1. `upcoming` is removed.** `upcoming_due`, both `_offer_upcoming` callers, its place in `Pending`, its prompt line, and
the settings `horizon_minutes` and `reask_minutes` (global and per seat) go. A `cognition.toml` that still names one of them
is refused with a sentence that says it was removed and why. Decision logs of old runs keep the kind, and their readers
still accept it.

**D2. The plan line states facts only:** "My work at The Daily Bean starts at 05:30. Walking there takes about 4 minutes."

**D3. A model-driven person sets the time they want to wake.** The answer key `minutes` of the `sleep` act becomes
`until`, a clock time `HH:MM`: the next such time after now. The seat turns it into the existing parametric `sleep {for}`,
with whole minutes rounded down. Rounding never makes a person wake after the time they chose, apart from the delay before
the act is applied. The world still judges the length by `sleep-terms` and refuses in the usual way; the seat does not
clamp it. No action, fact or component of the `sleep` pack changes. The hint becomes: 'You may also use "sleep" with
"until" set to the time your alarm wakes you, "HH:MM"; you then lie down here. One sleep here lasts from 15 minutes to 14
hours. The world decides whether you may sleep here.' The two lengths are read from the person's own `sleep-terms` record,
which the seat receives today and does not use. They say what the act accepts (E-5). The hint names no usual length, no
usual hour and no appointment, which is what audit row L-19 asks for. An `until` that is not `HH:MM` is an unusable
answer, so the model is asked again, as for any other malformed answer. It is not a refusal by the world.

**D4. `sleep-until` stays as offered.** Making its time free would change a public offer for every client, and D3 does not
need it. MCP agents and human players keep `sleep` with minutes; both perceive the clock and the appointment. The MCP tool
may take `until` later (§8).

**D5. `rule` and `motivated` sleepers no longer decide in their sleep.** Rung 0 of `needs.rs` returns nothing for a sleeper.
`wake_for_commute` keeps its documented meaning, "sleep no longer than the departure for a punctual next part allows",
applied at bedtime only; D7 widens it for the night.

- **The alarm is set one decision period before the time to leave.** Waking is not leaving: the person leaves at their
  next consult. The length is the pace the host already passes to the controller. It is the controller's own reaction
  delay, not a fact of the world, and it is never a setting. One period is enough: with the alarm at leave-by less one
  pace, a consult falls between the alarm and leave-by, and the due test holds at the last consult before leave-by. Rung 0
  needed two, because its `wake` used up a consult and an alarm uses none. This is
  reasoning from the code. AC-AP-1 checks the outcome and AC-AP-10 the instant.
- **`drive` (#871) uses zero,** because its facts must not depend on a pace. It does not go to work before MT-4, which owns
  when it leaves.
- **Too little time for a sleep means no sleep.** Today a result below the shortest sleep (15 minutes) is raised to it, so
  the alarm of a nap just before leaving can fall after the time to leave, and rung 0 repairs that. From now on, when less
  than the shortest sleep remains until that alarm, `sleep_minutes_until` gives none, and neither `rule` nor `motivated`
  lies down.
- **A shift after another part of the day is covered.** `next_part` in `commute.rs` returns the disclosed shift even when
  another, non-punctual part comes first.
- **Known limit:** a punctual part that is not a shift, with another part between it and bedtime, is not seen at bedtime,
  because `schedule` discloses one part ahead. Seeing further would change a public disclosure, so it is not done here.
  The shipped towns have no such case: Felix's 08:00 part, in Market Town and Social Café, follows his part at home
  directly.
- **Nothing changes for somebody who fell asleep from exhaustion.** The world already refuses them `wake` (`may_wake` in
  `systems/sleep`), so rung 0 never woke them.

**D6. Nothing takes the trigger's place while awake.** An awake person thinks of the appointment when something else makes
them think (a perceived change, a felt change, the end of what they do), because its time stands in every prompt, or when
the part begins (`agenda`). `rule` and `motivated` keep their awake commute: they decide at their own uniform pace from the
clock, the agenda and the ways they perceive, and no consult is added for it.

**D7. At night, `rule` and `motivated` people also set the alarm for a plan of their own that is not work.** Today the
alarm looks only at the next punctual part, so people sleep into a morning run or a coffee. Measured on `main` at
`a66b44637` (Market Town, seed 1, 7 days, a consult every 120 s): 41 of 236 journeys begin while the person is asleep.
Dev sleeps 138 minutes into his 05:30 run, Grace 101 minutes into her 07:00 coffee: her alarm rings at 08:41 for work at
11:00. At the default 900 s, seed 7, 30 days, it is 143 of 1,011 journeys. The numbers were the same before #845 and
before #852.

- **The rule.** For a sleep begun in the night, the alarm is set for the next disclosed part of the day if it takes place
  somewhere else than where the person sleeps, punctual or not: one decision period before the time to leave for it. A
  part at the place of sleep sets no alarm. A nap in the day still looks at punctual parts only.
- **The time to leave** for a part that is not punctual is its start: both controllers set out for it when it begins, and
  nothing about that changes.
- **A shift does not hide it.** `next_part` returns the disclosed shift even when another part comes first, which is why
  Grace sleeps through her coffee. The night alarm looks at both, the agenda's next part and the shift, and takes the
  earlier time.
- **Known limit,** as in D5: `schedule` discloses one part ahead. A part at home between bedtime and the first part
  elsewhere hides the latter, so the person wakes as today.
- **It costs sleep:** up to 138 minutes a night for Dev. That can move the daily rhythm and the tiredness, so both are
  measured (AC-AP-11).
- **Model-driven people** choose their own time (D3). Nothing here applies to them.

**May a very tired person sleep through such a plan? That already follows from the code in two cases, and nothing is
built for it.** Somebody who fell asleep from exhaustion set no alarm and sleeps until rested. And an alarm only wakes:
a `rule` person who is still at least as tired as `tired_from` (600 of 1,000) lies down again once the part has begun,
as long as the night is not over (06:00 by default), because bed comes before the agenda in their order of decisions. A
`motivated` person weighs sleep against the plan. For most people neither happens: after a night of usual length they
are well below 600. Somebody woken by the alarm and rested enough gets up.

### What a person without a fitting alarm experiences

They oversleep. Their own alarm, or being rested, wakes them. They then think, read the time and that the shift has begun,
and decide what to do. The complaint reaches them as an ordinary fact, the second one as a warning, so the next bedtime
prompt can carry a reason to choose an earlier time. Nothing tells them to. A model-driven person who fell
asleep from exhaustion chose no alarm, so they sleep until they are rested. Today `upcoming` gets them up. For `rule` and
`motivated` people that is already so.

## 6. Effect on lateness in the default towns

| Who drives the residents | Expected | Bound |
| --- | --- | --- |
| `rule`, Market Town and Social Café | No change for shifts: the alarm is chosen at bedtime (D5), and D7 only ever makes it earlier | AC-LE2-1 unchanged: 30 days, seeds 1, 7 and 42, 180 of 180 shifts present, no `late-for-shift` |
| `motivated` | No change for shifts: the same bedtime alarm | AC-LE2-4 unchanged: at least 900 ‰ on time |
| Language model | More people late or absent than today, also those who fell asleep from exhaustion. §4 gives the ranges if nobody adapts | **None exists.** LE sets a bound for scripted models only, so "within LE's numbers" (Q-EM-3) cannot be applied to a real model. See Q1 |

Lakeside has no employment and does not change. With deductions off, lateness costs an employee warnings and no money. In a
world with a lateness fine it costs money, so results from before and after this change must not be compared.

If `rule` misses its bound, D5 is wrong and the work stops there. The bound is not loosened.

## 7. Order of work

1. **After #905.** Without it a sleeper is still consulted by what happens around them. Removing `upcoming` first would
leave waking to chance noise, and the count in AC-AP-2 could not reach its value. #905's own measure sets aside three
kinds of consult while asleep (`complaint`, `spoken_to`, `upcoming`); this PR takes `upcoming` off that list.
2. **After #871 (MT-2) if it is close to main,** so that recordings are made once. If this PR lands first, #871 passes
zero for `drive` (D5). This PR does not need #871: model seats already have `agenda`, and `rule` and `motivated` keep
their pace. It does not wait.
3. **Never between the arms of a comparison.** The prompt, the answer schema and the decisions change.
4. MT-4 comes later and is not needed for this PR.

## 8. Changes, tests, and what is left out

One PR from main. Commits, each with its tests:

| | Change | Owner |
| --- | --- | --- |
| C1 | D5: alarm at bedtime one pace early; no sleep when less than the shortest remains; rung 0 returns nothing | `cognition/rule-controller`, used by `cognition/motivated` |
| C1b | D7: the night alarm for the first part elsewhere, in its own commit, so that its effect on sleep is measured alone | `cognition/rule-controller`, used by `cognition/motivated` |
| C2 | D3: `until` in the answer schema, validation, mapping and hint | `cognition/lm-controller` |
| C3 | D1 and D2; `cognition-toml` reference and schema regenerated; the scripted driver `lockstep_daily.py`, which today leaves at the `upcoming` line, sets an alarm and leaves on waking | `cognition/lm-controller` |
| C4 | LE §0.4 items 1 and 2 and AC-LE2-5 amended; audit rows L-6, L-15 and L-19 closed; `MODULE_SPEC` row and reference text of `wake_for_commute`, which today says "for a punctual next part"; the record | documents |

No saved world changes: no component, fact or action differs. Recorded model requests change with the prompt and schema and
are made again. Runs with sleeping `rule` or `motivated` people may change their event logs (alarm times, and `woke` with
reason `alarm` instead of `asked`), so golden logs with such nights are made again and named in the PR.

Acceptance:

| | What must hold |
| --- | --- |
| AC-AP-1 | `rule`: 180 of 180 as in §6. `motivated`: at least 900 ‰ on time |
| AC-AP-2 | No decision log has a consult of kind `upcoming`. Consults while asleep of any kind other than `complaint` and `spoken_to` = 0 |
| AC-AP-3 | In a run of `rule` and `motivated` people only, no `woke` has the reason `asked` (the `wake` act) |
| AC-AP-4 | A scripted model that answers `until` 05:00 is woken by `alarm` in the minute before 05:00, is consulted, answers `go`, and is present at 05:30, on 7 days and across a restart in the night |
| AC-AP-5 | The same script with `until` 07:00 sleeps through the start, is not consulted between bedtime and 07:00, is recorded late, and its next prompt has the complaint |
| AC-AP-6 | Prompts contain neither "I mean to be there" nor a suggested sleep length |
| AC-AP-7 | An `until` that gives less than the shortest or more than the longest sleep is refused by the world, not changed by the seat. One that is not `HH:MM` is asked again |
| AC-AP-8 | The hint gives the shortest and longest sleep of the place, and other numbers in a world with other bounds |
| AC-AP-9 | A tired `rule` or `motivated` person with 14 minutes left until the alarm would ring does not lie down; with 15 they do, and leave in time |
| AC-AP-10 | The alarm set at bedtime is leave-by less one pace, rounded down to whole minutes. The test reads the alarm's instant and uses a commute with `margin_minutes: 0` and `slack: 0`: the default lead keeps at least 5 minutes in hand and would hide an error of a pace of 5 minutes or less |
| AC-AP-11 | Sleep per night and tiredness on waking of each person, before and after C1b: Market Town, 30 days, seeds 1, 7 and 42, for `rule` and for `motivated`. The table is in the PR. No bound: a large change goes to the operator before the merge |
| AC-AP-12 | In the same runs no journey begins while its person is asleep, except after falling asleep from exhaustion. Somebody who was woken, was still at least `tired_from` tired and lay down again is counted and named separately |
| AC-AP-13 | A part at the place of sleep sets no alarm; a nap in the day ignores a part that is not punctual; with a coffee at 07:00 and a shift at 11:00 the alarm is for the coffee |

Mutants that a test must catch: rung 0 restored; the shift hiding an earlier part (AC-AP-13); the night rule applied to
naps; the alarm set at leave-by itself (zero paces) for a controller with a pace (AC-AP-10); a nap raised to the
shortest sleep again; the bounds in the hint written as fixed numbers; `until` read as today when that time has passed;
the seat clamping `until`; `upcoming` still offered in one of the two hosts; the old clause restored.

Reported with the next language-model comparison, with no bound: shifts on time, late and absent; alarms early enough for
the walk; distribution of sleep lengths; and all of these split by chosen sleep and sleep from exhaustion. `shifts.py`
counts all of it but the full distribution of sleep lengths, which C4 adds. This PR needs no paid run.

Left out:

- Being asleep at the workplace counts as present (§3, point 5). It belongs to `employment`: #907.
- `wake` refused and `walk-to` accepted from somebody who fell asleep from exhaustion (§3, point 3): #908.
- `complaint` and `spoken_to` while asleep: #905 and its next step.
- An alarm for use while awake (W5), and `until` in the MCP tool.
- Whether a person who falls asleep from exhaustion had set a standing alarm, as many people do with a phone.
- Appointments other than shifts and punctual agenda parts, such as an accepted group activity. They come through the same
  plan line once their owner discloses them as Commitments.

## 9. Questions for the operator

| | Question | Recommendation |
| --- | --- | --- |
| Q1 | Today the program itself prompts a model-driven resident before their shift, even while they sleep. You agreed to remove that if lateness stays within a set limit, but no limit was ever set for real language models. Lateness will rise: in Market Town 74 % came on time, and it would have been 40 to 52 % if nobody had changed their behaviour; in the 30-person world 53 %, and 39 to 49 %. Remove it anyway, and report lateness as a result? | **Yes.** The old numbers were partly made by the prompting. If too many come late, the answer is the feeling "I must leave soon" (already planned), not the prompting |
| Q2 | May model-driven residents choose at bedtime the clock time their alarm wakes them, for example "05:00", instead of a number of minutes? The already approved removal of the hint "480 for a night" comes with it. | **Yes.** People think of an alarm as a time. The hint goes because it suggests a length. Of 155 alarms set before a shift, in both worlds, 82 were later than its start; nobody knows yet whether this change makes them better |
| Q3 | Residents driven by rules or needs also wake themselves in their sleep when it is time to leave. Stop that too, so that only the alarm they set at bedtime wakes them? At night they would then also set it for the first thing they plan elsewhere, such as a morning run or a coffee, and not only for work. | **Yes,** the same rule for everyone. Today nobody gets up for such a plan: Dev sleeps 138 minutes into his morning run. The price is less sleep, which is measured before the merge. The rule-driven town must still be on time for all 180 shifts. With too little time left for a nap, they do not lie down |
| Q4 | Should people also be able to set an alarm while awake, like on a phone, for example to leave for an afternoon shift? | **Not now.** In Market Town those who left at a prompt had other moments to think of it. In the 30-person world half of them did not, so this may be needed. Decide after the next comparison |

## 10. Ledger

| Item | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| Measurement (`shifts.py`) | [x] | [x] run over the 15 sessions; output committed; every number of §3 and §4 is in it | [x] red team: output reproduced; five corrections taken in (r2) |
| r3: D7, AC-AP-11 to AC-AP-13, Q3 | N/A: text | the figures come from the lane of #920; the order of decisions was read in `paced.rs` and `model.rs` | [ ] |
| C1 to C4 | [ ] | [ ] | [ ] |
