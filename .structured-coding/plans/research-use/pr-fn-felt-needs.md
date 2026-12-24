# PR FN: hunger swells and ebbs while it is unmet, and a missed meal is felt

## DRAFT r2: for the operator's rulings. Not frozen; nothing here is implemented.

**Audit base:** `origin/main @ 3402ec52d`. **Evidence date:** 2026-12-23. All behavioural figures are EXPLORATORY.
**Owner:** `needs`. **Decision record:** `ARC-401`, proposed.
**Not in this document:** company ([`pr-fn2-company.md`](pr-fn2-company.md), a separate freeze) and words with an act, own reasons and receiving an item
(`pr-da-words-and-act.md`, #891, which needs nothing from here). What a person remembers of their meals belongs to the memory design (`person-memory.md`, #885).
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 to E-9); `CORE_CONCEPTS.md` INV-6, INV-11, INV-13; `ARC-28`, `ARC-86`,
`ARC-284`, `ARC-370`, `ARC-382`, `ARC-395`, `ARC-397`; [`motivation.md`](motivation.md) §4; [`health-affect.md`](health-affect.md).

**What r2 changes** (red team, 2026-12-23): the whole felt value is read on one grid (F1); company is a separate document (F2); usual meal times are learned from the person's own meals, with no
authored hour (F3); the experiment has a matched reminder arm and strict margins fixed in advance (F4); the sources are stated as narrowly as they are (F5); the threshold of the energy word is explained (F7).

---

## 1. What was measured

Language-model people in five sessions of one build (Market Town, 11 people, 3 days each, 165 person-days). The count is the
model's own decisions, taken at a need's last word with a way to meet it at hand.

| Prompted by | Hunger (`famished`, food on offer): bought, ate or drank | Company (`lonely`, somebody to talk to, replies excluded): spoke |
| --- | --- | --- |
| the need itself | 34 of 58 (59 %) | 168 of 187 (90 %) |
| a line said to the person | 22 of 1,046 (2.1 %) | not counted (a reply is not an own start) |
| anything else | 26 of 1,255 (2.1 %) | 199 of 1,320 (15 %) |
| of the decisions not prompted by the need: 6 h or more after the word was reached | 34 of 1,789 | 157 of 1,093 |

- **F-FN-1. The need speaks once.** An LM seat raises a `feeling` trigger when a felt word changes
  (`controller/triggers.py`, `feeling_due`). `famished` and `lonely` are last words. After reaching one, the word cannot
  change again until the need is met, so nothing the person feels ever prompts another thought about it. MT-2's channel
  publishes the same word changes (`next_felt_change`, `next_band_change`), so MT-2 alone does not change this.
- **F-FN-2. It is one symptom in two packs, with different causes.** Company is treated in its own document. `lonely` was reached 254 times and `famished` 110 times. People were at
  the last word of hunger for 69 % of the logged time and at that of company for 68 %.
- **F-FN-3. Sleepiness does not stick in this way.** Its level has a daily rhythm (three-process model), so its word changes
  several times a day. It needs no new rule. It is the precedent for this one.
- **F-FN-4. The figures are associations.** A need's own decisions also fall at the moment the word is new. A repeat of the
  same word may move people less than the first. §7 is built to find that out.
- **F-FN-5. A correction.** The 2,359 decisions and 82 food acts come from these five sessions. The build's three
  sessions with a posted fine give 53 of 1,302, and its two in the larger town 50 of 742. All ten together: 185 of 4,403 (4.2 %). In every
  group the pattern is the same: hunger's own prompts led to food in 59 to 95 % of decisions, every other prompt in 2 to 5 %.
- **F-FN-6. Nothing gets worse.** An empty reserve has no felt effect except the word. H-1 (`ARC-382`) is frozen and not built.

## 2. What the sources say

"Full" means the paper's text was read; "abstract" means only its abstract was. A figure read only in an abstract is marked
`verify` in the schema until an implementer has read the paper.

| Source | Read | Finding used | Bears on |
| --- | --- | --- | --- |
| Natalucci et al. 2005, *Eur J Endocrinol* 152:845 | abstract | Six people fasting for 24 h (a pilot): the hormone ghrelin rose and **fell again by itself at the customary meal times**, and declined over the day. The abstract reports no hunger ratings | an ebb without food, in the hormone |
| Cummings et al. 2001, *Diabetes* 50:1714 | abstract | Ten people: ghrelin nearly doubled before each meal and reached its trough within 1 h after eating | shape |
| Cummings et al. 2004, *Am J Physiol Endocrinol Metab* | abstract | With no time or food cues, hunger scores and ghrelin followed similar courses; people asked for the next meal after 320 to 425 min. These people ate; it was no fast | felt hunger and ghrelin run alike in people who eat |
| Frecka & Mattes 2008, *Am J Physiol GI* 294:G699 | abstract | The peak came before **each group's own usual lunch time**: 2.5–3.5 h after breakfast in one group, 5.5–6.5 h in the other. The link with hunger was **stronger when hunger came before ghrelin**, which the authors read as speaking against ghrelin causing hunger | the times belong to the person and are learned |
| Scheer, Morris & Shea 2013, *Obesity* 21:421 | full | 11 people: hunger has a body-clock rhythm, peak about 19:50, trough about 07:50, peak to trough 17 % of the mean, independent of meals and of time awake | left out (G-FN-2) |
| Hofmann et al. 2012, *J Pers Soc Psychol* 102:1318 | full (results) | 205 adults, 10,558 answered signals, 7,827 desires: eating 28.1 %, sleep 10.3 %, drink 8.6 %, social contact 7.1 %. When asked, people **had been feeling** the desire for a median of 16–20 min: time so far, not the length of an episode | the grid of D-FN-1; company |
| Tomova et al. 2020, *Nat Neurosci* 23:1597 | full (results) | 40 people, 10 h alone: loneliness and social craving rose; craving 66 (SD 25) of 100, against 80 (SD 19) for food after 10 h of fasting | company behaves like a need |
| Stijovic et al. 2023, *Psychol Sci* 34:537 | full (most) | 30 women, 8 h: loneliness and hunger rose over the hours. Without food: energy −1.27 (scale 4–20), fatigue +0.43, mood −1.4, calmness −0.85. Alone: energy −1.73, fatigue +0.37 | what a missed meal feels like |
| Bu, Bone & Fancourt 2025, *BMJ Ment Health* | abstract | 49,218 adults: loneliness was "relatively more stable" over the day than other measures | company must not follow the clock |
| Swami et al. 2022, *PLoS ONE* 17:e0269629 | full | 64 people, 21 days: hungrier moments were angrier, more irritable, less pleasant. An association | mood, for `affect` |
| Lieberman et al. 2008, *Am J Clin Nutr* 88:667 | abstract | 27 people, 2 days near-fasting **without knowing it**: no detectable effect on thinking, activity, sleep or mood | a limit on what may be claimed |
| Lieberman et al. 2017, *J Nutr* | abstract | 23 people, 2 days near-fasting with exercise: thinking unchanged; tension and fatigue up, vigour down | same |
| Bamberg & Moreau 2025, *Psychol Bull* 151(9) | abstract | 3,484 people, median fast 12 h: thinking unchanged, g = 0.02 [−0.05, 0.10]; modest losses at longer fasts and in younger people | no penalty on thinking within a day |
| 24 h fast in CrossFit athletes 2023, *Nutrients* 15:4841 | full | 11 women: hunger 5.9 against 1.5 of 10; times, grip and jump not reliably different, with too few people to exclude a loss | weak support for no penalty on movement |
| Thirst under water restriction 2020, *Nutrients* 12:2554 | full | 18 men: noticed thirst at −0.8 % body mass; after 24 h −2.1 %, rating 55 → 88 of 100, with no ebb reported | thirst (G-FN-5) |
| Wilhelmi de Toledo et al. 2019, *PLoS ONE* | abstract | 1,422 people fasting 4–21 days on 200–250 kcal: 93 % reported no hunger | the rule must not be trusted in long fasts (G-FN-1) |
| Cameron et al. 2014, *PLoS ONE* 9:e85970 | full (page) | 15 people, about 23 h without food, rated every hour: hunger was higher than on a fed day. The hourly course is not printed | no evidence for or against an ebb |
| Tinsley et al. 2018, *Physiol Behav* 188:221 | abstract | 11 people, two 24 h fasts, rated hourly from hour 16: a person's own hunger ratings agreed poorly between the two fasts (ICC 0.36) | felt hunger in a fast varies much |

**The inference, stated plainly.** *Ghrelin* ebbs at a missed meal, at the person's own usual times. *Felt hunger* runs alongside ghrelin in people who eat, more closely when hunger comes first. From these two
we infer that felt hunger also ebbs at a missed meal. A search found no study that shows it: two rated hunger hourly through a fast, but one does not print the course and of the other we read only the abstract. The size of the ebb, how fast a habit forms and how fast it fades are authored.

## 3. Design

### D-FN-1 · The felt level

`needs` already computes hunger's **level**, 0 to 1,000 (how empty the reserve is). This PR adds the **felt level**, from which the word is read:

```text
felt = level × (1 − ebb × (habit − swell))        integers, per mille
habit   the strength of the person's strongest usual meal time, 0 … 1; 0 for somebody with no usual times
swell   0 … habit: how close the nearest usual meal time is, times its strength (D-FN-2)
instant every value above is read at  m + ⌊(t − m) / 900 s⌋ × 900 s,  m = the person's last meal, or their arrival
```

- At a usual meal time a person feels the whole level. Between meal times the feeling eases by at most `ebb`. It never exceeds the level, so nobody becomes hungrier than today.
- `ebb: 0`, or a person without habits, gives today's words, read every 15 min.
- **One grid for the whole value.** Level, habit and swell are all read at the same instant, so a word can change only at a grid instant or at a meal. A provider can name the next change exactly.
- **Why 15 minutes.** On a 60 s grid the slowly rising level and the falling swell can carry a word over its threshold and back within one minute, which would be three thoughts. In 120 random states the
  shortest spell was 60 s on a 60 s grid and 900 s on this one. The nearest measure of people is that a felt desire had lasted 16 to 20 min when they were asked (Hofmann). The grid counts from the person's own last meal, so people do not change words in step.
- The rule is a pure function in `needs`. There is no shared crate: hunger is its only user.
- The level keeps its meaning for the body: the reserve, `eat`, malnutrition (H-1) and the food-energy line are unchanged.

**Why this is a world rule and not a reminder** (§23.5):

| Test | Answer |
| --- | --- |
| Who decides? | `needs` evaluates it for every Person, whoever drives them. It changes what is felt, never what is chosen |
| Same perception, mechanism changed? | The felt word itself changes, and every reader sees that. No consult is fired that a word change did not cause |
| Another Controller? | `drive`, LM seats, agents and the players' screens read the same `felt` record |
| Does it name a behaviour? | No. It has no list of acts, and no hour is written anywhere |
| When does it stop? | When the person eats |

Whether it *works* only as a reminder would is an empirical question. Arm 1y of §7 asks it directly.

| Alternative | Why not |
| --- | --- |
| B. Consult again every *n* hours while a word stays at its last value | A reminder: it asks without anything having changed for the person (§23.2 (c) 1, 2) |
| C. More words above `famished` | Runs out again, one day later |
| D. Put the elapsed time in the prompt ("famished for 9 hours") | True, and useful once a person is thinking, but it prompts nothing |

**Recommended:** the felt level.

### D-FN-2 · Usual meal times are learned from the person's own meals

```yaml
# configure/needs.yaml (food-energy model only; refused elsewhere with needs-model-parameter-conflict)
hunger_feeling: level              # level | meal-swells;  `level` is the default and is exactly today's behaviour
hunger_ebb_permille: 300           # 0 … 1 000   authored; no source gives the size
swell_minutes: 120                 # 10 … 360    authored: rise and fall each (the abstracts give no rise time)
meal_learning_permille: 140        # 0 … 1 000   authored: about two weeks to a strong habit
meal_match_minutes: 90             # 15 … 360    authored: how near a meal must be to count for a usual time
meal_counts_from_kcal: 200         # 1 … 100 000 authored: a snack makes no habit
```

**Nobody starts with a usual time.** World files cannot author one for a profile. `needs` stores up to 8 pairs of *time of day* and *strength* per Person:

| Event | Effect |
| --- | --- |
| A meal within 90 min of a usual time | that time moves toward the meal by 14 % of the difference (on the 24 h circle), and its strength moves 14 % of the way to 1 |
| A meal near none | a new usual time at that instant, strength 0.14; past 8, the weakest is dropped |
| A usual time passes without a meal near it | its strength falls by 14 %; below 0.05 it disappears |
| Eating acts within 60 min of each other | one meal, at the first act |

- The last two rows need no fact and no timer: they are computed when the value is read, and written at the next meal.
- A person who eats at 07:30, 12:30 and 18:30 (each day up to 30 min off) has three times of strength 0.88 after 14 days. A night worker's times are at night. If they then stop eating, the
  strength is 0.48 after four days, and the swells fade.
- **A person with no habits keeps today's silence.** Somebody who has never eaten in this world feels the bare level. That is a limit of the rule, not a feature (G-FN-1). A research world therefore
  starts from habits formed in a free run without a model (§7), and its report says so.
- The learning speed, the ebb and the match window have no measured value. They are marked authored and are varied in the free runs.

| Alternative | Why not |
| --- | --- |
| B. Start everybody at 08:00, 12:30 and 18:30 | The design would then be judged by the meal hours it was given (E-6) |
| C. The body-clock rhythm alone (Scheer) | Well measured, but one rise a day, and 17 % is less than one word |

**Recommended:** learned times.

### D-FN-3 · What a missed meal feels like, and what gets worse

| After | What sources support | What the world does |
| --- | --- | --- |
| 8 h without food | less energy, more fatigue, lower mood (30 women); thinking unchanged | hunger's words, as today |
| 14 h, or two missed meals | the same direction | a new felt state, **Energy: `fine`, `low`** |
| a day | hungrier; thinking still unchanged | Energy stays `low`; hunger swells at the person's usual times |
| about two days | thinking unchanged; more tension and fatigue, less vigour in one trial that added exercise; no change in mood in the blinded one | with H-1: `underfed` begins 2,000 kcal beyond the empty reserve |
| weeks | loss of work capacity, then of movement | H-1's `thin`, `wasted` … with their faculties |

- `low` begins at level `energy_low_from: 600`, which is 14.4 h after a full reserve. It is later than the 8 h of the study on purpose: an ordinary night without food is 12 to 13 h, and nobody should wake up `low` every day. Authored.
- It reads the level, not the felt level.
- **No penalty on wages, work, walking or thinking within days.** For *thinking* this rests on good evidence up to about two days. For *work and movement* the only source is one small study of 11 women
  over 24 h that could have missed a real loss. Leaving a penalty out is the smaller claim; it is not a proven absence. Work first suffers at H-1's `thin`, after about 34 days for the reference adult.
- **"I last ate at …"** is a memory. The memory design (#885) gives every Controller that row, so this PR adds none.
- **Mood belongs to `affect`** (AF-1). **Sleep:** no coupling; the blinded trial found no effect.
- `energy_feeling: off | on`, default `off`. A new word is also a new occasion to think, so §7 reports its thoughts apart from the rest.

| Alternative | Why not |
| --- | --- |
| B. Wait for H-1 and AF-1 | Nothing would be felt until about two days in, and AF-1 is not scheduled |
| C. Hunger slows work or walking at once | No source supports a size |

**Recommended:** the energy word, off by default, with its own arm.

### D-FN-4 · What each reader sees

- `needs`' record keeps `hunger` (the level) and adds `felt_hunger`. The `felt` list and its words use the felt level.
- `motivation`'s `food` urge is computed from `needs`' felt hunger, by `needs`' own function (one author, as today). `drive` therefore feels the ebb with no code change.
  Its `act_from` for food is `hungry`, and an empty reserve is `hungry` between swells, so it still eats at any hour once it is starving.
- `rule` and `motivated` keep reading the level. They are declared baselines (Q-MC-3), and reports say so.
- LM seats, the players' screens and the agent adapter read `felt` generically. The prompt's `How I feel` line is cut at 160 bytes: FN-3 tests that one more state still fits.
- Usual meal times are disclosed to nobody. A person knows only what they feel.

## 4. How this composes with MT-2

There is one mechanism for *when a person thinks*: MT-2's occasions. This PR adds none. It changes what `next_felt_change` returns, and MT-2's host consults at that instant.

- `next_felt_change` and the food part of `next_band_change` assume today that hunger only rises between facts, and find the change by bisection. That is false for a felt
  level. Both step along the 15-minute grid instead. **A provider that still bisects would answer too late**, which MT-2 calls a defect.
- MT-2's exactness claim holds: a word changes only at a fact or at an instant the owner can name.
- `drive` keeps an act it has begun unless another motive outranks it by a margin, so a walk toward food is not dropped when the feeling eases on the way.
- An LM seat's waiting place keeps a line and drops a newer `feeling`. A swell during a conversation can be lost. The person still sees the word in the next prompt. The run report splits `superseded_triggers` by kind.

## 5. Persistence, drift and golden files

| Change | Consequence |
| --- | --- |
| `needs` gains parameters | Every world with `needs` gets a new genesis fact and new digests, as H-1a found. Saves made before are refused by version. `needs` is **already at version 4** (PS-1), so H-1a's frozen "version 4" must become 5 |
| `needs`' component stores usual times, strengths and the last meal's instant | component schema bump; no new fact; replay rebuilds them from the meals |
| `level` / `off` defaults | No day, request or activity line of any bundled world changes: only the configured fact, the digests and the `history` lines |

**Recommendation: H-1a and FN-1 share one re-record**, as two commits of one version (5), so that Market Town's files move once. If H-1a is not started first, FN-1 takes version 5 and H-1a takes 6.

## 6. What it costs in model calls

From [`evidence/felt-needs/ebb_model.py`](evidence/felt-needs/ebb_model.py) (arithmetic only), waking hours 07:00–23:00, a person with 14 days of three meals behind them:

| Case | Word changes a day, ebb 0 | ebb 300 |
| --- | --- | --- |
| three full meals | 1 rise, 2 falls | the same or fewer |
| nothing eaten, second day on | 0 | 2 rises, 3 falls |
| only 500 kcal at 12:30 | 1 rise, 1 fall | up to 3 rises, 3 falls |
| nothing eaten, no habits | 0 | 0 |

The measured build made 40 consults and 66 calls a person-day, at US$0.021. People stood at hunger's last word for 69 % of the time. If they went on eating as little, that is at most
about 4 more consults: **about 7 more calls a person-day, +10 %, US$0.002**. A falling word also prompts a thought (E-4 counts a band crossed either way); that is half of the cost.

## 7. The experiment

**Two separate judgements, made separately.**
1. *Is it a fair model of a body?* Judged by the sources and by free runs of `drive` people. How much LM people eat does not enter.
2. *Does it do more for LM people than asking them would?* Judged by the paid arms.

**Start state.** One free run per seed: `drive` people live 14 days in the town with swells on. Their usual meal times and strengths are written to a person file that every arm of that seed starts from. No hour in it was
authored. It is the only way to give a person a usual time from outside, and a run that uses it records it.

**Unit.** One session: Market Town, 11 LM people, 3 days, one seed. Five seeds, the same in every arm, results paired by seed. With five pairs the smallest possible two-sided sign-test p is
0.06: **this can show a consistent direction, not significance**.

| Arm | Change | Question |
| --- | --- | --- |
| 0 | the build after MT-2, nothing turned on | — |
| 1h | hunger swells, nothing else | does a returning hunger lead to food? |
| 1y | arm 0 plus a **matched reminder** | is it the feeling, or being asked again? |
| 1r | arm 0 plus the declared interim rhythm at the calls of 1h | what do the same calls buy when spread evenly? |
| 5 | the energy word | does feeling worse matter? |

**The matched reminder (1y).** For each person and day it gives as many extra thoughts as the same person's swells gave in 1h on that seed, with the very sentence 1h uses ("I notice how I feel: Hunger: famished."). They come only while the reserve is
at or below 200 kcal and the person is awake, at seeded random instants, with no change of the felt word. If the need is met sooner, the rest are not given, and the report says how many. It lives in the experiment's own harness and never in the Controller.

**Primary measure.** Among thoughts prompted by hunger after the first of an unmet spell, with food on offer: the share that bought, ate or drank. All rules are fixed before the first run:

| Result | Reading |
| --- | --- |
| 1h beats 1y by 10 points or more in the paired mean, and in at least 4 of 5 seeds | the feeling does more than asking |
| anything less | **the swell acts as a reminder would.** It is not adopted as a remedy for LM people, whatever its margin over arm 0. It may stay as an option on judgement 1 alone |
| in 1h, later swells reach less than half the share of first ones (59 % in §1) | the feeling wears off; reported as a failure of the mechanism |
| 1r does as well per call as 1h | the calls matter, not their timing |
| arm 5 no better than arm 0 on days 2 and 3 in at least 4 of 5 seeds | the energy word is not adopted |

**Reported for every arm:** the needs-prompting report, hours at an empty reserve, calls and dollars a person-day, conversations a day, involuntary sleep, budget hits. Arm 5 cuts out the thoughts that Energy itself prompted.
The tool needs one free change first: it must cut every table by the **level** (reserve at or below 200 kcal), which means the same in every arm. In 1h the last word marks the top of a swell, and 1h would look better by definition.

**Meal hours are evidence only in the free runs**, where nothing was told an hour. There they are compared with the American Time Use Survey, and no parameter is changed afterwards to come closer. In the LM arms, hours come from the start state and count for nothing.

**Cost.** Sessions averaged US$0.69 (five sessions, US$3.46). Five arms of five sessions, with 10 % more calls in three of them: **about US$19, hard stop US$22**. The arms of company and of #891 are costed in their own documents. #891 starts from the town's ordinary start, so it cannot share arm 0. Nothing is spent before Q-FN-4 is answered.

## 8. Tests and planted mutants

| ID | Proves | Mutant it must catch |
| --- | --- | --- |
| T-1 | felt level: at the top of a full-strength swell it equals the level; never above it; `ebb: 0` and no habits equal the level read on the grid; `hunger_feeling: level` equals today at every second | the ebb added instead of taken away |
| T-2 | both providers: a scan of **every second** over 72 h for 200 seeded states finds no word change before or off the instant named | only the swell on the grid; bisection kept |
| T-3 | no word changes twice within 900 s unless the person ate, in the same states and in states built to sit on a threshold | the 60 s grid |
| T-4 | usual times: a shifted lunch moves the nearest time only; a meal far from all makes a new one; an unused one fades and disappears; midnight; a snack does nothing; two acts within the hour are one meal | the average taken on a line; no fading |
| T-5 | kill and resume between a meal and the next swell, and across a missed usual time: the same word changes | the fading counted from the restart |
| T-6 | every bundled world's facts are unchanged but for the configured fact | a non-zero default |
| T-7 | `drive`'s fact log is identical at every lattice (MT-2's T-1) with swells on | the food urge computed from the level |
| T-8 | nobody but the holder sees `felt_hunger` or `energy`; nobody at all sees a usual time or a coming swell | the next instant put in the record |

## 9. Change amplification, and the pull requests

**The test.** Everything is in `needs`, plus the one function in `motivation` that reads its hunger. No kernel, contract, `Person`, Controller, client or host edit. Both clients show words and need no change, and no rule lives in a client.

| Order | PR | Content | Waits for | Golden files |
| --- | --- | --- | --- | --- |
| 1 | **FN-1** | the felt level, learned times, the grid providers; the energy word's parameters, inert | #845, #861, #871 merged; decide with H-1a (§5) | every world with `needs`, once |
| 2 | **FN-3** | the energy word | FN-1; FR-2 for the wording, or a plain line until then | none |
| 3 | **FN-4** | the tool change, the harness for 1y and 1r, the registration, the free runs, then the paid arms | FN-1, FN-3; Q-FN-4 | none |

(FN-2 is company, in its own document.) DA-1 waits for none of these. Each PR is one session and one worktree, under about 600 changed lines apart from recorded files.

**Stop and return to the operator if:** a provider cannot name an exact instant; a bundled world changes beyond the configured fact; the MT-2 exactness test fails with swells on; or any source, once read in full, contradicts §2.

## 10. Questions for the operator

| Q | In plain words | Recommendation | Cost |
| --- | --- | --- | --- |
| Q-FN-1 | Hungry people feel hungrier around the times they usually eat, and a little less between. The times come only from their own past meals. That a hunger *hormone* does this during a fast is measured. That the *feeling* does is our inference; we found no study that followed it. Build it? | **Yes**, switched off until the experiment is read | At most 4 more thoughts a day for a starving person; none for one who eats. Old saves of worlds with needs stop loading, which H-1 costs anyway |
| Q-FN-2 | After about two missed meals people feel low on energy. They do not think, work or walk worse until weeks in. For thinking, good studies support this for about two days. For work and walking we have only one small study. Is that enough consequence? | **Yes.** Any penalty we added now would have an invented size | A small PR; and H-1, already approved, turned on in the research world |
| Q-FN-3 | If the experiment shows that a returning hunger does no more than simply asking again, may we say so and leave it off for language-model people? | **Yes** | None |
| Q-FN-4 | May we spend on the five arms? | **Yes**, after the free runs | About US$19, hard stop US$22 |
| Q-FN-5 | Add thirst? | **Not now.** Homes have no water, so nobody could meet it well | Nothing now; later one PR and content |

## 11. Gaps

| ID | Gap |
| --- | --- |
| G-FN-1 | A person with no meal habits has no swells, so their hunger still speaks once. Somebody who starves for weeks loses their habits and falls silent; in long fasts people do report little hunger, but that is no proof of this rule |
| G-FN-2 | The body-clock rhythm of hunger (17 %, peak in the evening) is left out: it is less than one word |
| G-FN-3 | Ghrelin also fell over the fasting day (Natalucci). The rule returns to the full level at every usual time |
| G-FN-4 | Smelling or seeing food raises hunger. Not modelled |
| G-FN-5 | Thirst climbs without an ebb in the one study read: noticed at −0.8 % of body mass, −2.1 % after 24 h. If it is added it needs more words, not this rule |
| G-FN-6 | In 861 decisions at hunger's last word there was no food on offer. This document does not change what is on offer |

## 12. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [ ] r1 reviewed 2026-12-23, not ready; r2 awaits re-review |
| Operator rulings (§10) | [ ] open |
| Freeze | [ ] not frozen |
