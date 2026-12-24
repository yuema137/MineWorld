# PR RS: a rested body wakes by itself and does not fall asleep

**Lifecycle:** `DRAFT` (r1, 2026-12-24). Not frozen, not reviewed. Nothing is implemented.
**Audit base:** `origin/main @ 70be0c839`. Open work read at: #871 (`drive`), #905 (what a sleeper perceives), #906 (own alarm), #909 (what a sleeper can do), #915 (felt needs), #935 §8 (where this began).
**Changes:** `systems/needs`, `systems/needs-facts`, `systems/sleep`. **Kernel:** nothing of its own; it uses `Restrains`, which #909 proposes.
**Relates to:** `pr-ps1-sleep-pressure.md` (frozen; not amended), `person-states.md`, #730. It needs a new ARC record; the number is taken when the code starts.
**Binding:** `ENGINEERING_RULES.md` §23; `CORE_CONCEPTS.md` INV-4, 13.

---

## 1. Problem and outcome

Healthy adults who may stay in bed 14 to 16 hours a day settle at about 8.6 to 8.9 hours of sleep [K21]. In two three-day sessions of the generated 30-person town, 20 of 60 language-model (LM) person-sessions slept more than 12 hours a day,
and the longest 18.6. In our world, whether a person falls asleep and when they wake does not depend on how rested they are.

**Outcome.** In a world that switches it on, a sleeper wakes when their body has slept enough, or by the alarm if that comes first. A person who is not tired enough cannot fall asleep, and is told so. This is one rule for a player, an outside agent,
`rule`, `motivated`, `drive` and a model. Nothing caps the hours and nothing advises anybody.

**Not promised.** That people then sleep like people. The opposite fault is as large and stays (§3.3): 67 of 115 LM person-sessions did not sleep at all in their first 24 hours.

## 2. What the model says today

| Question | Today | Whose number | Source |
| --- | --- | --- | --- |
| How does tiredness move? | Default `linear`: +60 an hour awake, exponential recovery with half-life 1 h 40 min. Research worlds use `three-process`: sleep pressure S (14.3 rested, 2.4 the floor), time of day C + U, inertia W after waking; sleepiness KSS = 10.6 − 0.6 (S + C + U + W) | linear: this project, form after Borbély (operator, 2026-10-20). Three-process: Åkerstedt, Folkard & Portin 2004, unchanged (operator, 2026-12-13) | `sleep/src/recovery.rs`; `needs/src/three_process.rs` |
| What does the person feel? | A word at KSS 5.5, 6.5, 7.5 and 8.5: drowsy, sleepy, struggling, fighting sleep. Inertia is included | the scale's own anchors; the cuts are this project's | `needs/src/disclose.rs` |
| What makes chosen sleep possible? | Being awake, a living person, not speaking, in a permitted place, an alarm 15 to 840 minutes ahead. **Neither tiredness nor time of day** | this project | `sleep/src/system.rs`, `may_sleep` |
| What ends it? | The alarm, one's own act, a line spoken to one. **Never being rested** | this project | same, `react`, `wake` |
| Collapse (KSS 9.5, inertia left out) | asleep on the spot until tiredness is back at 150 of 1 000, so *this* sleep does end with rest | 9.5: extended KSS; 150: this project | `needs/src/watch.rs` |

So the body decides about sleep only when it collapses. The published model that we use has the missing half. Its sleep generator falls asleep when S + C + U is below 8.38 and wakes above **11.38** [I14]. PS-1 took over the curves and not these two levels.

## 3. What the stored runs show

Read from saves of runs that exist; nothing was run. Three days each unless it says otherwise. Hours asleep per person and day. Scripts and outputs: [`evidence/rested-sleep/`](evidence/rested-sleep/).

| Who, where | People | least / quarter / middle / three quarters / most | over 12 h | under 6 h | Sleeps begun 08–20 h, per day | Finished sleeps ended by |
| --- | --- | --- | --- | --- | --- | --- |
| LM, generated town (2 seeds) | 60 | 1.6 / 4.5 / 8.0 / 13.5 / 18.6 | 20 | 19 | 0.42 | alarm 215, others 32 |
| LM, Market Town (5 seeds) | 55 | 1.4 / 3.2 / 4.6 / 5.8 / 12.3 | 1 | 42 | 0.02 | alarm 83, own act 27 |
| `drive`, Market Town (3 seeds) | 33 | 3.2 / 6.8 / 6.9 / 6.9 / 6.9 | 0 | 3 | 0 | alarm, all 93 |
| `rule`, Market Town, linear, 40 days (3 seeds) | 33 | 7.5 / 7.8 / 9.0 / 9.2 / 10.1 | 0 | 0 | 0 | alarm 930, asked 356, own act 62 |
| `rule`, Market Town, three-process | 33 | 2.8 / 3.2 / 3.5 / 3.9 / 4.7 | 0 | 33 | 0 | not comparable: thresholds made for the linear scale |
| `motivated`, Market Town, three-process | 33 | 2.3 / 2.5 / 2.6 / 2.7 / 2.9 | 0 | 33 | 0 | the same |
| `motivated`, Market Town, linear, 30 days | | 9.6 to 9.8 h a day (#730) | | | | |

`rule`, `motivated` and `drive` have never been run in the generated town with sleep counted. No stored run holds them.

### 3.1 Long sleep

- 141 of the 262 sleeps chosen in the generated town, more than half, began at a level where the published model would have the person *awake* (S + C + U of 11.38 or more). In Market Town 10 of 96.
- The 13 people who neither ate nor spoke slept about 16 hours a day. All 85 of their finished sleeps ended by the alarm.

### 3.2 Four causes; two are rules of ours

| | Cause | Repaired here? |
| --- | --- | --- |
| 1 | **Nothing in the world wakes a rested sleeper** | yes, RS-1 |
| 2 | **A rested person can fall asleep at any hour** | yes, RS-2 |
| 3 | A rested person reads `drowsy` for 18 minutes after waking at 07:00 and for 33 after waking at 02:00. The number comes from inertia, the word from us. After 24 of 27 such thoughts the 13 lay down again | yes, RS-3 |
| 4 | The prompt says "(480 for a night)", and an empty day offers nothing else | no: #906 removes the hint; #935 gives food, names, housemates |

### 3.3 Short sleep, a different fault

40 of 55 people in Market Town and 27 of 60 in the generated town did not sleep in their first 24 hours, and the 40 collapses of these seven sessions follow from staying up. A rested body that wakes by itself does nothing for them. They
feel `sleepy` from about midnight and choose something else. That needs a finding of its own and is **not** covered here (G-RS-1). It also means that repairing only the long sleepers *lowers* the average (§5.4).

## 4. Literature

| | What it supports | Read |
| --- | --- | --- |
| [I14] Ingre et al. 2014, *PLOS ONE* 9:e108679 | the model's sleep generator, 8.38 and 11.38; no waking in the first hour and no sleep within 2 hours of waking, "to prevent flip-flopping". Process W did not improve the fit in 136 aircrew: its default is "exaggerated", and inertia is "mainly in effect after forced awakening" | full text, through a reading tool |
| [K21] Klerman et al. 2021, *Front Physiol* 12:792942 | 14 h in bed a night for 28 nights: settles at 8.6 h. 12 h + 4 h by day: 8.9 h. "No individual consistently slept more than 10 h". Awake in bed for over an hour | the same |
| [KD08] Klerman & Dijk 2008, *Curr Biol* 18:1118 | 16 h in bed: 8.9 h (95 % CI 8.1–9.7) in the young, 7.4 h (6.6–8.3) at 60 to 76 | the same |
| [B22] Borbély 2022, *J Sleep Res* | waking is where Process S meets a threshold moved by the time of day | the same |
| [S14] Skeldon, Dijk & Derks 2014, *PLOS ONE* | "Below the lower threshold, only wake can occur"; between the two, either | first two thirds, the same |
| [H19] Hilditch & McHill 2019, *Nat Sci Sleep* 11:155 | inertia is mostly gone in 30 minutes, fully after an hour or more; worse after sleep loss and at night | nine tenths, the same |
| [ÅG81] Åkerstedt & Gillberg 1981, *Sleep* 4:159 | after a night awake, sleep begun in the morning or at noon lasts 4 to 5 h, begun in the evening 8 to 10 h | abstract, as quoted by a search |
| [M23] review of 110 healthy groups, PubMed 37442016 | told to sleep by day in a dark room, healthy adults fall asleep in 11.7 minutes on average | abstract, as quoted by a search |
| [P09] Pew Research 2009, 1 488 asked | 34 % of US adults had napped in the past 24 h | page read |
| Borbély 1982; Daan et al. 1984; Lavie 1986; Strogatz et al. 1987; Åkerstedt & Folkard 1996 | the original threshold model; hours at which sleep hardly comes; the original sleep lengths of our model | **not read** |

## 5. Design

### 5.1 RS-1 · A body that has slept enough wakes

- While a person sleeps, `needs` predicts the first minute at which S + C + U reaches `wakes_from`. At that minute it states `slept-enough { person }` (system-internal, in `needs-facts`). `sleep` answers with `woke { reason: rested }`. That is the path of `overcome-by-sleep`, in the other direction.
- **The alarm stays.** Whichever comes first ends the sleep. Nobody sleeps longer than they asked.
- It holds for every sleep, a collapse too. A collapse at 02:30 ends after 8.5 hours instead of 9.5, and one rule replaces two. `wake` during a collapse stays refused.
- The time of day is in the sum, so a night's sleep ends in the morning and a day sleep after a night awake is short, without a line about either.
- The watch is the one `needs` already keeps (`overcome-watch`). Asleep it is parked today; now it waits for this minute. A collapse that ends this way counts as slept out: the 15 minutes of grace after an early waking do not apply.

### 5.2 RS-2 · A person who is not tired enough does not fall asleep

- With S + C + U at or over `falls_asleep_below`, `needs` refuses `sleep` and `sleep-until` with a code of its own, `not-sleepy-enough`, in the offer and at dispatch, through `Restrains` (#909). The words, for everybody: **"I am not sleepy enough to fall asleep."** A client shows the closed act with this reason.
- Inertia is left out, as the collapse leaves it out: a groggy but rested person cannot go back to sleep.
- It ends with time alone, as `Restrains` demands.
- **Why not one level.** Between the two levels a person stays asleep but does not fall asleep. With 11.38 for both, somebody who keeps trying falls asleep 18 times a day for minutes at a time. The published generator prevents this by a rule of two hours, which would refuse a tired person woken in the night.

### 5.3 RS-3 · Just woken is not drowsy

When only inertia lifts sleepiness over the first cut, the word is `just-woken`, "still waking up", not `drowsy`. Where S + C + U alone would already say `drowsy` or more, the word stays as today. The number is unchanged, no occasion to think is added, and
one is saved where today's fading passes through two words, as for a rested person woken at 02:00. The word carries the severity of `alert`, so that #915 does not read it as getting worse.

W's size is *not* changed: PS-1 froze the published value. That [I14] calls it exaggerated is recorded as G-RS-3.

### 5.4 The two numbers

```yaml
# configure/needs.yaml, three-process only; absent by default
rested: { falls_asleep_below_milli: 10000, wakes_from_milli: 11380 }
```

**11.38 is the published default [I14] and was not fitted by us.** 10.0 is chosen so that the laboratory's long nights come out, and not from anything our people did. The published 8.38 is where sleep comes by itself; a person who *wants* to sleep falls asleep sooner [M23].

| Falls asleep below | 14 h in bed a night [K21: 8.6] | 12 h + 4 h [K21, KD08: 8.9] | Tries all day | After a full night, up at 07:00, sleep is possible from |
| --- | --- | --- | --- | --- |
| 11.38 (one level) | 9.7 | 8.9 | 9.7 h in 18 sleeps | 19:54 |
| 11.0 | 9.5 | 8.9 | 9.5 h in 1 | 20:23 |
| **10.0** | **8.7** | **8.7** | **8.7 h in 1** | **21:25** |
| 9.0 | 8.1 | 8.1 | 8.1 h in 1 | 22:20 |
| 8.38 | 7.8 | 7.8 | 7.8 h in 1 | 22:52 |

Checks that were not used to choose:

| Bed at (up since 07:00) | 22:00 | 23:00 | 00:00 | 01:00 | 07:00, after a night awake |
| --- | --- | --- | --- | --- | --- |
| wakes by themselves | 06:05 | 06:27 | 06:53 | 07:25 | 12:02 |
| hours | 8.1 | 7.5 | 6.9 | 6.4 | 5.0 [ÅG81: 4 to 5] |

The last figure is weak support: the model's makers knew such data. Woken by somebody at 04:00, a person can fall asleep again; at 05:00 they cannot.

**Replayed on the recorded sleeps** (arithmetic: same lying down, same alarm; awake longer, people would have chosen differently): in the generated town nobody passes 7.0 hours and 102 of 273 sleeps do not begin. The mean falls from 9.2 to 4.3 hours, because in the
recording those people did not go to bed again later. This is no forecast. It shows that long sleep came from the missing rule, and that short sleep has another cause. `drive`: 6.5 hours before and after.

### 5.5 Ways compared

| | Way | Why or why not |
| --- | --- | --- |
| **A** | **RS-1 to RS-3** | The body decides, for everybody; the published model's own missing half |
| B | A most of hours a day, or a shorter longest sleep | A cap. It ends the sleep of the exhausted too |
| C | Tell the person how long they have slept | Information, and lawful; but the world would still let a rested body sleep 14 hours |
| D | Only RS-3, or a smaller W | A person who lies down for another reason still sleeps to the alarm |
| E | RS-1 alone | A rested person falls asleep and wakes minutes later, again and again |
| F | Lying awake as a state of its own, with a time to fall asleep | Truer: [K21]'s people lay awake for over an hour. It needs a new state in the world, the clients and the words. Later (G-RS-4) |
| G | The same for `linear` worlds | Linear tiredness knows no time of day. A rested person would wake at night. Not built |

### 5.6 Against §23

E-1: no behaviour is named and no hour is written. E-2: two parameters with sources. E-3: waking and the refusal both reach the person as plain words. E-4: no new occasion; waking is one today. E-5: no advice. E-8: one rule, judged by the server. E-7: without the section nothing changes.

## 6. How it meets the others

| | Meets it where | Consequence |
| --- | --- | --- |
| #905 | A sleeper learns their own `woke` | nothing to change. `slept-enough` opens no senses; `woke` does, as its D12 demands |
| #906 | One's own alarm, set as a clock time; the hint "480" goes | the alarm still wakes somebody who must be up early; the body only ever wakes earlier. Its count of shifts slept through changes for people who were rested |
| #909 | `Restrains` is what RS-2 needs; a collapse gets a second end | **RS-2 waits for #909's AA-2.** If the operator refuses `Restrains`, RS-2 has to be designed again, because `sleep` cannot read `needs` (`needs` depends on it). RS-1 and RS-3 do not wait. The numbers on collapse lengths in #909 fall by about an hour |
| #915 | Changed words are what a person notices | `just-woken` carries no severity; its waking test gains one case |
| #871 | `drive` reads KSS with inertia; just woken at night it can feel an urge to sleep | RS-2 refuses, and `drive` goes on with its list. Its three stored runs hardly change (§5.4) |
| #935 | §8 of it is this finding | done here; its slices a to d fill the day |
| #730 | `motivated` sleeps 9.6 to 9.8 h in `linear` | untouched |

## 7. Commits

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| RS-1 | [ ] `needs`: the section, its refusal in `linear` and when the two levels are the wrong way round, the watch while asleep, `slept-enough`; `sleep`: `rested`; clients' and models' words for the reason; `MODULE_SPEC.md`; ARC | [ ] AC-1 to AC-4, AC-8, AC-9 | [ ] |
| RS-3 | [ ] the word, in both languages | [ ] AC-6 | [ ] |
| RS-2, after #909 AA-2 | [ ] the restraint, its words, both clients' display | [ ] AC-5, AC-7, AC-10 | [ ] |

`needs` and `sleep` raise their `VERSION`, so older saves of worlds with either are refused by name. That should happen together with #909's change and never between two arms of a comparison.

**RS-1 is not switched on in any world before RS-2,** because alone it gives way E.

## 8. Acceptance

| | What must hold | Mutant to catch |
| --- | --- | --- |
| AC-1 | Up since 07:00 and rested; bed at 22:00, 23:00, 00:00, no early alarm: `woke`, `rested`, at 06:05, 06:27, 06:53, each ± 2 min | time of day left out; inertia counted |
| AC-2 | A test controller in bed 18:00–08:00 for 14 days: 8.7 ± 0.2 h a day over the last 7. The same for 21:00–09:00 and 13:00–17:00 | the pressure not recovering while asleep |
| AC-3 | Bed at 07:00 after 24 h awake: 5.0 h ± 5 min | |
| AC-4 | An alarm before that minute wakes as today; an alarm and a rested body in one second give one `woke` | two wakings; the alarm ignored |
| AC-5 | A test controller that asks to sleep at every consult for 14 days: one sleep a day, no more than 9 h. Up after a full night: refused at 07:04, 14:00 and 21:00 with the words of §5.2, accepted at 21:30. Woken at 03:00: accepted | one level for both; inertia counted |
| AC-6 | Rested, woken at 07:00: `just-woken`, then `alert`, and never `drowsy`. Bed at 23:00 and woken at 00:00: `drowsy`, as today. The KSS number is unchanged | the word shown whenever inertia is there |
| AC-7 | A player in the 2D and in the 3D client, an MCP agent, `rule`, `drive` and a model with canned answers get the same refusal and the same waking. Skipping the night ends at `rested` | the rule in a client or controller |
| AC-8 | A world without the section: facts, saves and prompts byte-identical apart from the two version numbers | on by default |
| AC-9 | Restart in mid-sleep: the same waking second. A collapse ends by itself at the predicted minute | the watch lost |
| AC-10 | Free runs, Market Town with three-process, 3 seeds, 7 days, `drive`: 6.5 to 7.5 h a day for everybody with a home, no sleep begun between 08:00 and 20:00. `rule` and `motivated` are reported without a bar: they need new thresholds first | |

**LM people:** no bar. In the next paid sessions report the spread of hours, how sleeps ended, and how often sleep was refused. Expected by construction: nobody over about 10 hours a day on average. If more people then stay under 6 hours, that is G-RS-1 becoming visible.

## 9. What it touches in report v2.3.1

- **Its sleep hours are true as recorded and stay.** "9.2 hours, close to the 9.0 of Americans" must not be read as realism: 20 of 60 slept over 12 hours and 19 under 6. Both "they never slept enough" and "a third slept over 12 hours" are true, of different people and mostly of different towns.
- **Not comparable** with a run that has this: hours of sleep, naps, the share of forced sleep, time awake and lonely, hunger while awake, shifts slept through, and the number of decisions (a rested person is awake longer, so sessions cost more).
- **Not touched:** prices, who cast a vote, and ratios inside one build.

## 10. Questions for the operator

*In two trials of the 30-person town, a third of the people slept more than 12 hours a day. Healthy people cannot: even with 14 to 16 hours in bed they settle at about nine. In our world nothing wakes somebody who has slept enough, and a rested person can fall asleep at any time.*

| | Question | Recommendation and cost |
| --- | --- | --- |
| Q1 | Should people wake by themselves once they have slept enough, or earlier by their alarm? | **Yes.** Cost: people are awake longer, so a session with models costs more. How much is not known |
| Q2 | Should a rested person be unable to fall asleep, and read "I am not sleepy enough to fall asleep"? It holds for players too. | **Yes.** Cost: after a normal night nobody can take an afternoon nap, though about a third of Americans nap on a given day. A player cannot use the bed to skip the day |
| Q3 | Should somebody who has just woken read "still waking up" instead of "drowsy"? | **Yes.** Today a fully rested person reads "drowsy" for a quarter of an hour and often lies down again |
| Q4 | Which worlds get it first? | **Only the research worlds, after the approved paid comparison.** Cost: until then the long sleep stays in them |

## 11. Invariants

- **I-RS-1** No hour of the day, no number of hours and no behaviour is named.
- **I-RS-2** `sleep` does not learn what tiredness is; `needs` never writes `Asleep`.
- **I-RS-3** The body can only end a sleep earlier than the alarm.
- **I-RS-4** The two levels stay what §5.4 cites. They are not fitted to runs.
- **I-RS-5** Integer arithmetic, the same second on every platform.

## 12. Gaps

- **G-RS-1** People who stay up: 67 of 115 without sleep in the first 24 hours. A finding of its own.
- **G-RS-2** No afternoon nap after a normal night: the model's dip after lunch is too small for one. Even up at 07:00 after 4.5 hours of sleep, a person cannot fall asleep at 14:00.
- **G-RS-3** Inertia as large after a natural waking as after an alarm.
- **G-RS-4** Falling asleep takes no time, and nobody lies awake.
- **G-RS-5** One body for all. [KD08] gives older people 1.5 hours less; `circadian_peak_minute` is the only personal value today.
- **G-RS-6** `rule` and `motivated` have no thresholds for three-process tiredness.
- **G-RS-7** `linear` worlds keep today's sleep.
