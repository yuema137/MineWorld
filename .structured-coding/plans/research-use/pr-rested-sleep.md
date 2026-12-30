# PR RS: a rested body wakes by itself and does not fall asleep

## DESIGN FROZEN (operator approved 2026-12-29, item 11)

**Lifecycle:** the header above, relayed by the coordinator. The operator's words, in this order: "全部同意", and "我看了 … 方向基本都同意，但是要注意generic 不要hardcode". The page's recommendations 11a to 11d are Q1 to Q4 of §10, all "yes".
**The condition "generic, nothing hardcoded":** the four numbers of §5.4 are settings of `needs` with a default, a unit, a range and a source; a world states others in its `configure/needs.yaml`, and no rule holds one or names a person, a place or an hour; AC-14 (r4) proves it in a world that is not shipped.
**Earlier rulings this changes:** none. The published model of 2026-12-13 keeps every value. The alarm stays.
**RS-2 goes the preferred way, `Restrains`** (r4): the operator approved it the same evening (item 10e, #909). The fallback of §5.2 is not built. RS-1 and RS-3 do not wait for its code; RS-2 does.
r4, 2026-12-29. Nothing is implemented. r3 (2026-12-24): the body wakes nobody in the first hour of a sleep (§5.1). r2: a review of r1 changed RS-2 from one level to way H (§5.2), the claims about our sources, the order against paid runs, and the tests.
**Audit base:** `origin/main @ 70be0c839`. Open work read at: #871 (`drive`), #905 (what a sleeper perceives), #906 (own alarm), #909 (what a sleeper can do), #915 (felt needs), #935 §8 (where this began).
**Changes:** `systems/needs`, `systems/needs-facts`, `systems/sleep`. **Kernel:** nothing of its own; RS-2 uses `Restrains`, which #909 brings (§5.2).
**Relates to:** `pr-ps1-sleep-pressure.md` (frozen; not amended), `person-states.md`, #730. It needs a new ARC record; the number is taken when the code starts.
**Binding:** `ENGINEERING_RULES.md` §23; `CORE_CONCEPTS.md` INV-4, 13.

---

## 1. Problem and outcome

Healthy adults who may stay in bed 14 to 16 hours a day settle at about 8.6 to 8.9 hours of sleep [K21]. In two three-day sessions of the generated 30-person town, 20 of 60 language-model (LM) person-sessions slept more than 12 hours a day,
and the longest 18.6. In our world, whether a person falls asleep and when they wake does not depend on how rested they are.

**Outcome.** In a world that switches it on, a sleeper wakes when their body has slept enough, or by the alarm if that comes first. A person who is fully rested, or has only just slept enough, cannot fall asleep, and is told so. This is one rule for a player, an outside agent,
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

So the body decides about sleep only when it collapses. The authors of the published model that we use also describe a sleep generator: it falls asleep when S + C + U is below 8.38 and wakes above **11.38**, with two guards: no waking in the first hour, and no sleep within 2 hours of waking [I14]. PS-1 took over the curves and none of this.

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
| [I14] Ingre et al. 2014, *PLOS ONE* 9:e108679 | the model's sleep generator, 8.38 and 11.38; no waking in the first hour and no sleep within 2 hours of waking, "to prevent flip-flopping". Process W did not improve the fit in 136 aircrew: its default is "exaggerated", and inertia is "mainly in effect after forced awakening". This generator had been checked on one shift sequence and "otherwise not been validated"; the same paper finds a better one, S + C with individual phases, under 8 and over 13 | full text, through a reading tool |
| [K21] Klerman et al. 2021, *Front Physiol* 12:792942 | 14 h in bed a night for 28 nights: settles at 8.6 h. 12 h + 4 h by day: 8.9 h. "No individual consistently slept more than 10 h". With bed at 18:00 they lay awake for about 90 to 120 minutes. In the 12 h + 4 h study sleep by day increased | the same |
| [KD08] Klerman & Dijk 2008, *Curr Biol* 18:1118 | 16 h in bed: 8.9 h (95 % CI 8.1–9.7) in the young, 7.4 h (6.6–8.3) at 60 to 76 | the same |
| [B22] Borbély 2022, *J Sleep Res* | waking is where Process S meets a threshold moved by the time of day | the same |
| [S14] Skeldon, Dijk & Derks 2014, *PLOS ONE* | "Below the lower threshold, only wake can occur"; between the two, either | first two thirds, the same |
| [H19] Hilditch & McHill 2019, *Nat Sci Sleep* 11:155 | inertia is mostly gone in 30 minutes, fully after an hour or more; worse after sleep loss and at night | nine tenths, the same |
| [ÅG81] Åkerstedt & Gillberg 1981, *Sleep* 4:159 | after a night awake, sleep begun in the morning or at noon lasts 4 to 5 h, begun in the evening 8 to 10 h | abstract, as quoted by a search |
| [M23] review of 110 healthy groups, PubMed 37442016 | told to sleep by day in a dark room, healthy adults fall asleep in 11.7 minutes on average. **This speaks against any flat refusal by day**, ours included | abstract, as quoted by a search |
| [P09] Pew Research 2009, 1 488 asked | 34 % of US adults had napped in the past 24 h | page read |
| Åkerstedt & Folkard 1996, "Predicting sleep latency from the three-process model", and their 1997 paper, from which our model takes U and W | how long falling asleep takes: the basis of way F | **not read**; named by [I14] |
| Borbély 1982; Daan et al. 1984; Lavie 1986; Strogatz et al. 1987 | the original threshold model; hours at which sleep hardly comes; the original sleep lengths of our model | **not read** |

## 5. Design

### 5.1 RS-1 · A body that has slept enough wakes

- While a person sleeps, `needs` predicts the first minute at which S + C + U has reached `wakes_from` (11.38) **and at least `first_sleep_minutes` (60) have passed since falling asleep**. At that minute it states `slept-enough { person }` (system-internal, in `needs-facts`). `sleep` answers with `woke { reason: rested }`. That is the path of `overcome-by-sleep`, in the other direction.
- **The first hour** is the published generator's other guard [I14]. It holds only for this waking: an alarm, a voice and one's own act still wake at any time.
- **The alarm stays.** Whichever comes first ends the sleep. Nobody sleeps longer than they asked.
- It holds for every sleep, a collapse too. A collapse at 02:30 ends after 8.5 hours instead of 9.5, and one rule replaces two. `wake` during a collapse stays refused.
- The time of day is in the sum, so a night's sleep ends in the morning and a day sleep after a night awake is short, without a line about either.
- The watch is the one `needs` already keeps (`overcome-watch`). Asleep it is parked today; now it waits for this minute. A collapse that ends this way counts as slept out: the 15 minutes of grace after an early waking do not apply.

### 5.2 RS-2 · A rested person does not fall asleep

- **The rule (way H).** `sleep` and `sleep-until` are refused only
  - while S + C + U is `wakes_from` (11.38) or more: the level at which the body ends a sleep; or
  - within 2 hours of waking, while S + C + U is `just_woken_below` (10.0) or more: they have just slept.
- It applies in the offer and at dispatch, with a code of its own, `not-sleepy-enough`. The words, for everybody: **"I am not sleepy enough to fall asleep."** A client shows the closed act with this reason.
- Inertia is left out, as the collapse leaves it out: a groggy but rested person cannot go back to sleep.
- It needs no new state. `needs` already keeps when a person woke, because inertia needs it. At the start of a world it takes the person's routine waking, as inertia does.
- It ends with time alone, as `Restrains` demands. It can also **begin** with time alone, by day: after 5.5 hours of sleep the body passes 11.38 at about 14:11. If that happens between choosing and dispatch, the act is refused with the same words, and the refusal is no occasion to ask the person again at once.
- **What each part does.** The first condition alone (one level, 11.38) lets somebody who keeps trying fall asleep 18 times a day for minutes at a time. The published two hours prevent that, but they also refuse a tired person woken in the night. 10.0 does that one job: it lets such a person go back to sleep. The two hours have no exception for a short sleep or for waking by oneself: either one brings the 18 sleeps a day back.

**How `sleep` learns it.** `sleep` cannot read `needs` (`needs` depends on it). Two ways:

| | Way | Cost |
| --- | --- | --- |
| Preferred | `needs` refuses through `Restrains` (#909, AA-2) | waits for the code of #909's AA-2; **approved 2026-12-29 and chosen** |
| Fallback, had the operator refused `Restrains`; **not built** | `needs` states through `needs-facts` when falling asleep becomes impossible and when it becomes possible again, on the path of `overcome-by-sleep`. `sleep` keeps the last one and refuses in `may_sleep`, which serves the offer and the dispatch | a few internal facts per person and day; `sleep` owns the words and one stored value |

### 5.3 RS-3 · Just woken is not drowsy

When only inertia lifts sleepiness over the first cut, the word is `just-woken`, "still waking up", not `drowsy`. Where S + C + U alone would already say `drowsy` or more, the word stays as today. The number is unchanged, no occasion to think is added, and
one is saved where today's fading passes through two words, as for a rested person woken at 02:00. The word carries the severity of `alert`, so that #915 does not read it as getting worse.

W's size is *not* changed: PS-1 froze the published value. That [I14] calls it exaggerated is recorded as G-RS-3.

### 5.4 The numbers

```yaml
# configure/needs.yaml, three-process only; absent by default
rested: { wakes_from_milli: 11380, just_woken_below_milli: 10000, just_woken_minutes: 120, first_sleep_minutes: 60 }
```

The section switches the rule on; `rested: {}` is enough. A key that is left out has its default. Refused at load, naming the file and the key: a value outside its range, `just_woken_below_milli` above `wakes_from_milli`, an unknown key, and the section in a `linear` world.

| Key | Default | Unit | Range | Source of the default |
| --- | --- | --- | --- | --- |
| `wakes_from_milli` | 11 380 | thousandths of S + C + U | 5 000 … 14 300 (rested) | [I14] |
| `just_woken_below_milli` | 10 000 | the same | 0 … `wakes_from_milli` | ours (below) |
| `just_woken_minutes` | 120 | minutes awake | 0 … 1 440; 0 is off | [I14] |
| `first_sleep_minutes` | 60 | minutes asleep | 0 … 1 440; 0 is off | [I14] |

**11.38, the two hours and the first hour are published [I14] and were not fitted by us. 10.0 is ours**, chosen so that the laboratory's long nights come out, and not from anything our people did. The published level for falling asleep is 8.38: where sleep comes by itself.

Fourteen simulated days, the last seven (`onset_rule.py`); hours asleep a day:

| Rule for falling asleep | 14 h in bed a night [K21: 8.6] | 12 h + 4 h [K21, KD08: 8.9] | Tries all day | Sleeps a day, trying | Nap at 14:00 after 4.5 h of sleep |
| --- | --- | --- | --- | --- | --- |
| below 11.38, one level, no first hour | 9.7 | 8.9 | 9.7 | 18 | 36 min |
| below 10.0, one level, no first hour (r1) | 8.7 | 8.7 | 8.7 | 1 | refused |
| H without the first hour (r2) | 8.7 | 8.9 | 8.7 | 2 | 36 min |
| **H** | **8.8** | **8.9** | **8.8** | **2** | **60 min** |
| published: below 8.38, two hours, no waking in the first hour | 7.8 | 7.8 | 7.8 | 1 | refused |

**After a short night, H opens the day.** Up at 07:00:

| Slept | Falling asleep is possible | A nap at 14:00 |
| --- | --- | --- |
| 8 h | from 19:54 | refused |
| 7 h | from 19:39 | refused |
| 6 h | 09:00–12:27, from 19:09 | refused |
| 5.5 h | 09:00–14:11, from 18:41 | 60 min |
| 5 h | 09:00–16:05, from 17:37 | 60 min |
| 4.5 h | at any time | 60 min |

The nap ends then unless something else ends it sooner.

A night worker who slept 5.2 hours by day can sleep again from about 19:10 to 19:40, depending on the day before; under r1 from about 21:00 to 21:20.

**What H does not repair.** Its total for the long nights is right, and its course is not:
- With bed at 18:00 the person dozes from 19:39 to 20:39 and is then awake until 22:11: a night in two parts, where the laboratory's people slept in one. The first sleep comes after 99 minutes, inside [K21]'s 90 to 120.
- In the 12 h + 4 h study nobody sleeps between 13:00 and 17:00, under H as under every other rule in the table. In the laboratory they did.

Both come from having no time to fall asleep (way F, G-RS-4).

**How sensitive it is** (long nights / 12 h + 4 h): 11.38 moved by 0.5 gives 8.1 / 8.8 and 9.5 / 9.8 hours; 10.0 moved by 0.5 gives 8.5 / 8.9 and 9.1 / 8.9. So 11.38 is the sensitive number. It belongs to the S + C + U that we use; the better generator in [I14] uses another sum and other levels.

Checks of waking that were not used to choose:

| Bed at (up since 07:00) | 22:00 | 23:00 | 00:00 | 01:00 | 07:00, after a night awake |
| --- | --- | --- | --- | --- | --- |
| wakes by themselves | 06:05 | 06:27 | 06:53 | 07:25 | 12:02 |
| hours | 8.1 | 7.5 | 6.9 | 6.4 | 5.0 [ÅG81: 4 to 5] |

The last figure is weak support: the model's makers knew such data. With bed at 23:00, somebody woken at 04:00 can fall asleep again at once. Woken at 05:00 they cannot; they can from 07:00, for a short sleep.

**Replayed on the recorded sleeps** (`replay_rule.py`; arithmetic: same lying down, same alarm; awake longer, people would have chosen differently): in the generated town nobody passes 7.0 hours, and 96 of 273 sleeps do not begin. The mean falls from 9.2 to 4.4 hours, because
in the recording those people did not go to bed again later. In Market Town it falls from 4.9 to 4.3, with 12 of 125 refused. This is no forecast. It shows that long sleep came from the missing rule, and that short sleep has another cause. `drive`: 6.5 hours before and after, nothing refused.

### 5.5 Ways compared

| | Way | Why or why not |
| --- | --- | --- |
| **A** | **RS-1 to RS-3** | The body decides, for everybody. Waking at 11.38 is the published generator's; the rule for falling asleep is partly ours (way H) |
| B | A most of hours a day, or a shorter longest sleep | A cap. It ends the sleep of the exhausted too |
| C | Tell the person how long they have slept | Information, and lawful; but the world would still let a rested body sleep 14 hours |
| D | Only RS-3, or a smaller W | A person who lies down for another reason still sleeps to the alarm |
| E | RS-1 alone | A rested person falls asleep and wakes minutes later, again and again |
| F | Time to fall asleep: lying awake as a state of its own | **The honest form, for later.** The model's authors published how long falling asleep takes (two sources, §4, both unread). It needs a new state in the world, the clients and the words. It **replaces** H when it comes, and does not hold it up (G-RS-4) |
| H | RS-2 refuses at 11.38, and within two hours of waking at 10.0 | **Chosen for RS-2.** r1's one level of 10.0 shut out everybody who had slept six hours or more until about 21:00, almost like a clock, and gave no nap after a short night |
| G | The same for `linear` worlds | Linear tiredness knows no time of day. A rested person would wake at night. Not built |

### 5.6 Against §23

E-1: no behaviour is named and no hour is written. E-2: four parameters; three are published, and 10.0 is ours and says so. E-3: waking and the refusal both reach the person as plain words. E-4: no new occasion; waking is one today. E-5: no advice. E-8: one rule, judged by the server. E-7: without the section nothing changes.

## 6. How it meets the others

| | Meets it where | Consequence |
| --- | --- | --- |
| #905 | A sleeper learns their own `woke` | nothing to change. `slept-enough` opens no senses; `woke` does, as its D12 demands |
| #906 | One's own alarm, set as a clock time; the hint "480" goes | the alarm still wakes somebody who must be up early; the body only ever wakes earlier. Its count of shifts slept through changes for people who were rested |
| #909 | `Restrains` is what RS-2 needs; a collapse gets a second end | **RS-2 waits for the code of #909's AA-2** (approved 2026-12-29). RS-1 and RS-3 do not wait. The numbers on collapse lengths in #909 fall by about an hour |
| #915 | Changed words are what a person notices | `just-woken` carries no severity; its waking test gains one case |
| #871 | `drive` reads KSS with inertia; just woken at night it can feel an urge to sleep | RS-2 refuses while they are rested, and `drive` goes on with its list, because it takes only what is offered. Its three stored runs hardly change (§5.4) |
| #935 | §8 of it is this finding | done here; its slices a to d fill the day |
| #730 | `motivated` sleeps 9.6 to 9.8 h in `linear` | untouched |

## 7. Commits

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| RS-1 | [x] `needs`: the section, its refusal in `linear` and when `just_woken_below` is above `wakes_from`, the watch while asleep, `slept-enough`; `sleep`: `rested`; clients' and models' words for the reason; `MODULE_SPEC.md`; `ARC-428` | [x] AC-1, AC-3, AC-4, AC-9, AC-14 (RS-1's columns); [ ] **AC-2 open until RS-2**; [ ] AC-8 for a bundled world; §7.1 | [ ] |
| RS-3 | [x] the word, in both languages | [x] AC-6; §7.1 | [ ] |
| RS-2, after the code of #909 AA-2 | [ ] the restraint, its words, both clients' display | [ ] AC-5, AC-7, AC-10 to AC-13, AC-14 | [ ] |

`needs` and `sleep` raise their `VERSION`, so older saves of worlds with either are refused by name. This holds even where the rule is off. So **the merge itself**, and not only the switch, must not fall between two arms of a paid comparison. It lands in the common window for changes that refuse older saves (2026-12-29).

**RS-1 is not switched on in any world before RS-2,** because alone it gives way E. **RS-3 is merged before or with RS-2:** once inertia has its own word, `drowsy` begins at S + C + U of 8.5, below every refusal, so nobody reads `drowsy` and is refused.

**Paid runs.** Two paid comparisons are approved: speaking and acting together, own reasons and noticed items (about 14 dollars); and hunger in waves (about 11 dollars). The section stays off in both, and in the report made from them.

### 7.1 The build of RS-1 and RS-3 (2026-12-30)

- `systems/consumption/tests/needs_rested.rs`, 14 tests in the Ferry House, all PASS. Of the eight waking times of AC-1 and AC-14's night,
  seven are the minute worked out before the code and one is a minute earlier. The tests allow one minute, for the rounding on either side; the two of AC-1 and AC-14, and the
  five of AC-3, were chosen beforehand without a reason and are not needed.
- **AC-2 is not finished.** The world does not refuse yet (RS-2), so the test's own controller does not try to sleep while the refusal would hold. With it the hours are
  8.8 and 8.9, each within 0.2. To be repeated with the world's refusal.
- AC-8 is shown in the Ferry House: without the block no watch, no new fact, the alarm alone wakes, and the configured section has the same bytes. A bundled world against its base:
  still to be run.
- **A waking level is held against this world's own model** (red team, #1275 F1). §5.4 bounds `wakes_from_milli` by 14 300, "rested". That is `high_asymptote_milli` of the
  published model, and a world may state another. Above its own one the setting is refused at load, `needs-rested-out-of-reach`; before, it would have done nothing without saying so.
- **Planted faults, 10 of 10 caught** (on one machine, one after the other; a hosted run of all on the final head follows), after a control run: the time of day left out; the first hour left out; the level and the first hour taken from the defaults; the watch parked asleep; no
  watch without an overcome limit; a pause after a slept-out collapse; the word whenever inertia lifts it; the word in every world; the word's next change ignored. "Inertia counted"
  does not apply: the model has no inertia while asleep. The defaults of `just_woken_below_milli` and `just_woken_minutes` are read by nothing before RS-2.
- `just_woken_below_milli` and `just_woken_minutes` are declared, checked at load and written down now, so that RS-2 does not change the section's schema again.
- The reason `rested` stands last in the list, after `shoved` of #957, on which this is built.

### 7.2 RS-2 without `Restrains` (2026-12-30)

`Restrains` is designed (#909, AA-2) and not built. What does not need it is built on a branch of its own, `impl/rested-refusal`: the rule, as
`falling_asleep::not_sleepy_enough(world, person)`. It reads the person's needs, their waking and the world's values, and keeps nothing.

- **Still to do when the trait is on main:** `needs` declares its restraint and answers `not-sleepy-enough` for `sleep` and `sleep-until`; the words; both clients' display; the
  dispatch halves of AC-5 and AC-13; AC-7; AC-10.
- **The trait as designed is enough:** `WorldRead` carries the instant (`at`), so a restraint that depends on the time needs no other argument.
- `systems/consumption/tests/needs_falling_asleep.rs`, 9 tests in the Ferry House. The people there ask the rule before they lie down. AC-2 moved there from RS-1's tests and no longer
  holds a copy of the two levels.
- **One bar is wider than §8 says.** AC-14 allows two minutes. The minute of `just_woken_below_milli` alone, 04:29, comes out as 04:26. The pack stores tiredness in whole thousandths, and
  at that hour the level falls by 0.004 a minute. The published formulas, rounded the same way at bed and at waking, give 04:26 too. The test allows three minutes in this one column.
- **AC-14 had a hole.** In its table `wakes_from_milli` moves no minute of falling asleep, so the default written into this rule stayed green. One more column, from the same formulas: after
  5.5 hours of sleep the evening opens at 18:41, and at 19:36 with 10 900. The planted default is now caught. (The minute at which the afternoon closes was tried first and is no good test: there the
  level rises by 0.002 a minute, so the pack's rounding alone moves it by more than two minutes.)
- **Planted faults, 7 of 7 caught** after a control run: one level for both; the two hours without an end; each of the three values taken from the defaults; the comparison turned round; the rule in a world
  without the block.

## 8. Acceptance

| | What must hold | Mutant to catch |
| --- | --- | --- |
| AC-1 | Up since 07:00 and rested; bed at 22:00, 23:00, 00:00, no early alarm: `woke`, `rested`, at 06:05, 06:27, 06:53, each ± 2 min | time of day left out; inertia counted |
| AC-2 | A test controller in bed 18:00–08:00 for 14 days: 8.8 ± 0.2 h a day over the last 7. With 21:00–09:00 and 13:00–17:00: 8.9 ± 0.2 h | the pressure not recovering while asleep |
| AC-3 | Bed at 07:00 after 24 h awake: 5.0 h ± 5 min | |
| AC-4 | An alarm before that minute wakes as today; an alarm and a rested body in one second give one `woke` | two wakings; the alarm ignored |
| AC-5 | A test controller that asks to sleep at every consult for 14 days: 8.8 ± 0.2 h a day over the last 7, at most two sleeps a day, none over 9 h. After a full night, up at 07:00: refused at 07:04, 14:00 and 19:00 with the words of §5.2, accepted at 20:30. Bed at 23:00, woken at 03:00: accepted | one level for both; the two hours left out; inertia counted; **the first hour left out** (a sleep of two minutes) |
| AC-6 | Rested, woken at 07:00: `just-woken`, then `alert`, and never `drowsy`. Bed at 23:00 and woken at 00:00: `drowsy`, as today. The KSS number is unchanged | the word shown whenever inertia is there |
| AC-7 | A player in the 2D and in the 3D client, an MCP agent, `rule`, `drive` and a model with canned answers get the same refusal and the same waking. Skipping the night ends at `rested` | the rule in a client or controller |
| AC-8 | A world without the section: facts, saves and prompts byte-identical apart from the two version numbers | on by default |
| AC-9 | Restart in mid-sleep: the same waking second. A collapse ends by itself at the predicted minute | the watch lost |
| AC-11 | A nap at 14:00, up since 07:00: after 4.5 h of sleep accepted, and `rested` after 60 ± 1 min; after a full night refused | r1's one level of 10.0; the first hour left out |
| AC-12 | A night worker, awake since 07:00 the day before, in bed at 07:30, up after 5.2 h: refused at 18:00, accepted at 20:00 | the same |
| AC-13 | The refusal begins by day: after 5.5 h of sleep the offer is open at 14:00 and closed at 14:30. Chosen while open and dispatched after it closed: refused with the words of §5.2, and the person is not asked again at once | the offer and the dispatch judged by different rules; a loop of refusals |
| AC-10 | Free runs, Market Town with three-process, 3 seeds, 7 days, `drive`: 6.5 to 7.5 h a day for everybody with a home, no sleep begun between 08:00 and 20:00. `rule` and `motivated` are reported without a bar: they need new thresholds first | |

**AC-14 (r4), a world that is not shipped.** A made-up *Ferry House*, two people under other names and one sleeping place, states other values: `wakes_from_milli: 10900`, `just_woken_below_milli: 9600`, `just_woken_minutes: 60`, `first_sleep_minutes: 30`. The expected minutes, each ± 2, are worked out from
the published formulas before any code exists ([`ferry_house.py`](evidence/rested-sleep/ferry_house.py), [output](evidence/rested-sleep/ferry_house.txt)). A day before that is normal: S 14.0 at 07:00. RS-1 tests the first column and the last, RS-2 all.

| | Bed at 23:00: wakes at | Woken at 03:59: can sleep again from | Up at 07:00 after 5 h: can sleep from | Up at 07:00 after 4.5 h: a nap at 14:00 lasts |
| --- | --- | --- | --- | --- |
| defaults | 06:31 | 03:59 | 09:00 | 60 min |
| only `wakes_from_milli` changed | **05:47** | 03:59 | 09:00 | 60 min |
| only `just_woken_below_milli` | 06:31 | **04:29** | 09:00 | 60 min |
| only `just_woken_minutes` | 06:31 | 03:59 | **08:00** | 60 min |
| only `first_sleep_minutes` | 06:31 | 03:59 | 09:00 | **36 min** |
| Ferry House, all four | 05:47 | 04:29 | 08:00 | 30 min |

Each value alone moves one column and no other, so none of the four mutants (the default written into the code) can hide behind another.

**LM people:** no bar. In the first paid sessions that have it, report the spread of hours, how sleeps ended, and how often sleep was refused. Expected by construction: nobody over about 10 hours a day on average. Short sleep will show more, as in the replay, so **G-RS-1 has to come next**.

## 9. What it touches in report v2.3.1

- **Its sleep hours are true as recorded and stay.** "9.2 hours, close to the 9.0 of Americans" must not be read as realism: 20 of 60 slept over 12 hours and 19 under 6. Both "they never slept enough" and "a third slept over 12 hours" are true, of different people and mostly of different towns.
- **Not comparable** with a run that has this: hours of sleep, naps, the share of forced sleep, time awake and lonely, hunger while awake, shifts slept through, and the number of decisions (a rested person is awake longer, so sessions cost more).
- **Not touched:** prices, who cast a vote, and ratios inside one build.

## 10. Questions for the operator (all answered "yes" on 2026-12-29, items 11a to 11d)

*In two trials of the 30-person town, a third of the people slept more than 12 hours a day. Healthy adults do not keep that up: even with 14 to 16 hours a day in bed they settle at about nine. In our world nothing wakes somebody who has slept enough, and a rested person can fall asleep at any time.*

- **Q1. Should people wake by themselves once they have slept enough, or earlier by their alarm?**
  Recommended: yes. Nobody's sleep is capped: somebody exhausted still sleeps long. Cost: people are awake longer, so trials with language models cost more. We do not know yet how much.
- **Q2. Should people be unable to fall asleep while they are fully rested, or when they have only just slept enough? They would read "I am not sleepy enough to fall asleep". It holds for players too.**
  Recommended: yes. After a short night, five hours or less, an afternoon nap stays possible. Cost: after a full night nobody can nap in the afternoon, although about a third of Americans nap on a given day. A player cannot use the bed to skip the day. Later we can replace this with lying awake for a while, which is closer to real life.
- **Q3. Should somebody who has just woken read "still waking up" instead of "drowsy"?**
  Recommended: yes. Today even a fully rested person reads "drowsy" for about a quarter of an hour after waking at seven, and in the trials they often lay down again. No cost that we know of.
- **Q4. Which worlds should get this first?**
  Recommended: only the research worlds, and only after both paid comparisons you have approved (about 14 and 11 dollars). Cost: until then the long sleep stays in them. Later results on sleep cannot be compared with earlier ones.

## 11. Invariants

- **I-RS-1** No hour of the day, no most or least number of hours asleep and no behaviour is named. The two hours after waking and the first hour of a sleep are the published guards.
- **I-RS-2** `sleep` does not learn what tiredness is; `needs` never writes `Asleep`.
- **I-RS-3** The body can only end a sleep earlier than the alarm.
- **I-RS-4** The defaults 11.38, two hours and one hour stay what [I14] gives; a world may state others. 10.0 is ours and rests on the laboratory's long nights (§5.4). None of them is fitted to our runs.
- **I-RS-5** Integer arithmetic, the same second on every platform.

## 12. Gaps

- **G-RS-1** People who stay up: 67 of 115 without sleep in the first 24 hours, nearly all of them away from home at night. Causes are being looked into; it comes next.
- **G-RS-2** No afternoon nap after a full night, and hardly one after 5.5 hours of sleep: the model's dip after lunch is too small for one. [M23] and [P09] say that real people can.
- **G-RS-3** Inertia as large after a natural waking as after an alarm.
- **G-RS-4** Falling asleep takes no time, and nobody lies awake. Way F would repair this, and then it **replaces H**. It also carries the two faults of H's course in §5.4: a night in two parts with bed at 18:00, and no sleep in a 13:00–17:00 rest.
- **G-RS-5** One body for all. [KD08] gives older people 1.5 hours less; `circadian_peak_minute` is the only personal value today.
- **G-RS-6** `rule` and `motivated` have no thresholds for three-process tiredness.
- **G-RS-7** `linear` worlds keep today's sleep.
- **G-RS-8** The generator behind 11.38 had been checked on one shift sequence and "otherwise not been validated" [I14]. A better one in the same paper needs individual phases.
