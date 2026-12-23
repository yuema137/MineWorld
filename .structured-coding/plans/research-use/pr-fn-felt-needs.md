# PR FN: a felt need swells and ebbs while it is unmet, and a missed meal is felt

## DRAFT: for the operator's rulings. Not frozen; nothing here is implemented.

**Audit base:** `origin/main @ 3402ec52d`. **Evidence date:** 2026-12-23. All behavioural figures are EXPLORATORY.
**Owners:** `needs` (hunger, energy), `motivation` (company). **Decision record:** `ARC-401`, proposed.
**Companion:** [`pr-da-words-and-act.md`](pr-da-words-and-act.md) (one decision with words and an act; own reasons; receiving
an item). The two documents share the experiment (§7) and the questions (§10) of this one. Either can be built alone.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 to E-9); `CORE_CONCEPTS.md` INV-4, INV-6, INV-11, INV-13; `ARC-28`, `ARC-86`,
`ARC-284`, `ARC-370`, `ARC-382`, `ARC-395`, `ARC-397`; [`motivation.md`](motivation.md) §4; [`health-affect.md`](health-affect.md).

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
- **F-FN-2. It is one defect in two packs.** `lonely` was reached 254 times and `famished` 110 times. People were at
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
| Natalucci et al. 2005, *Eur J Endocrinol* 152:845 | abstract | Six people fasting for 24 h: ghrelin rose and **fell again by itself at the customary meal times**; about 8 peaks a day; the level declined over the day | hunger swells and ebbs without food |
| Cummings et al. 2001, *Diabetes* 50:1714 | abstract | Ten people: ghrelin nearly doubled before each meal and reached its trough within 1 h after eating | shape |
| Cummings et al. 2004, *Am J Physiol Endocrinol Metab* | abstract | With no time or food cues, hunger scores and ghrelin followed similar courses; people asked for the next meal after 320 to 425 min | felt hunger follows the same course |
| Frecka & Mattes 2008, *Am J Physiol GI* 294:G699 | abstract | The peak came before **each group's own usual lunch time**: 2.5–3.5 h after breakfast in one group, 5.5–6.5 h in the other | the times belong to the person and are learned |
| Scheer, Morris & Shea 2013, *Obesity* 21:421 | full | 11 people: hunger has a body-clock rhythm, peak about 19:50, trough about 07:50, peak to trough 17 % of the mean, independent of meals and of time awake | a later refinement (G-FN-1) |
| Hofmann et al. 2012, *J Pers Soc Psychol* 102:1318 | full (results) | 205 adults, 10,558 answered signals, 7,827 desires: eating 28.1 %, sleep 10.3 %, drink 8.6 %, social contact 7.1 %. **The median desire lasted 16–20 min.** | needs are felt in episodes; how often |
| Tomova et al. 2020, *Nat Neurosci* 23:1597 | full (results) | 40 people, 10 h alone: loneliness and social craving rose; craving 66 (SD 25) of 100, against 80 (SD 19) for food after 10 h of fasting | company behaves like a need |
| Stijovic et al. 2023, *Psychol Sci* 34:537 | full (most) | 30 women, 8 h: loneliness and hunger rose over the hours. Without food: energy −1.27 (scale 4–20), fatigue +0.43, mood −1.4, calmness −0.85. Alone: energy −1.73, fatigue +0.37 | what a missed meal feels like |
| Bu, Bone & Fancourt 2025, *BMJ Ment Health* | abstract | 49,218 adults: loneliness varied **least** of all measures by time of day | company must not follow the clock |
| Swami et al. 2022, *PLoS ONE* 17:e0269629 | full | 64 people, 21 days: hungrier moments were angrier, more irritable, less pleasant. An association | mood, for `affect` |
| Lieberman et al. 2008, *Am J Clin Nutr* 88:667 | abstract | 27 people, 2 days near-fasting **without knowing it**: no detectable effect on thinking, activity, sleep or mood | a limit on what may be claimed |
| Lieberman et al. 2017, *J Nutr* | abstract | 23 people, 2 days near-fasting with exercise: more tension and fatigue; thinking unchanged | same |
| Bamberg & Moreau 2025, *Psychol Bull* 151(9) | abstract | 3,484 people, median fast 12 h: thinking unchanged, g = 0.02 [−0.05, 0.10]; modest loss at longer fasts | no penalty on work within a day |
| 24 h fast in CrossFit athletes 2023, *Nutrients* 15:4841 | full | 11 women: hunger 5.9 against 1.5 of 10; times, grip and jump not reliably different (low power) | no penalty on movement within a day |
| Thirst under water restriction 2020, *Nutrients* 12:2554 | full | 18 men: noticed thirst at −0.8 % body mass; after 24 h −2.1 %, rating 55 → 88 of 100, with no ebb reported | thirst (§3.4) |
| Wilhelmi de Toledo et al. 2019, *PLoS ONE* | abstract | 1,422 people fasting 4–21 days on 200–250 kcal: 93 % reported no hunger | the rule must not be trusted beyond about 3 days (G-FN-2) |

**What no source gives:** the size of the ebb of *felt* hunger in a fast; how fast a usual meal time is relearned; how often an
unmet wish for company returns. Those defaults are authored, are marked so, and are swept or tested (§7).

## 3. Design

### D-FN-1 · One rule for how a need is felt

Each owner already computes a need's **level**, 0 to 1,000 (how empty, how long alone). This PR adds the **felt level**, from which
the word is read:

```text
felt(t) = level(t) × (1 − ebb × (1 − swell(t)))        integers, per mille; swell 0 … 1 (0 … 1 000 per mille)
```

- At the top of a swell a person feels the whole level. Between swells the feeling eases by `ebb`. It never exceeds the
  level, so nobody becomes hungrier than today, and a met need (level near 0) stays quiet whatever the swell does.
- `ebb: 0` gives today's words exactly. That is how the mechanism is removed.
- `swell(t)` is the need's own shape (D-FN-2, D-FN-3). It is evaluated on the world-second grid that `ARC-397` already declares
  for sleepiness (every 60 s from the epoch) and holds between grid instants, so every word change has an exact instant.
- The arithmetic lives once, in a small crate of pure functions, `mineworld-felt` (`systems/needs/felt`), with no component,
  fact or System. `needs` and `motivation` each call it for the state they own. Neither reads the other's state for it.
- The level keeps its meaning for the body: the reserve, `eat`, malnutrition (H-1) and the food-energy line are unchanged.

**Why this is a world rule and not a reminder** (§23.5):

| Test | Answer |
| --- | --- |
| Who decides? | The owner evaluates it for every Person, whoever drives them. It changes what is felt, never what is chosen |
| Same perception, mechanism changed? | The felt word itself changes, and every reader sees that. No consult is fired that a word change did not cause |
| Another Controller? | `drive`, LM seats, agents and the players' screens read the same `felt` record |
| Does it name a behaviour? | No. It has no list of acts. A fed person at a usual meal time gets no more thoughts than today: four world days at three meals a day give the same word changes with ebb 0, 300 and 400 (§6) |
| When does it stop? | When the level falls: by eating, or by company. A reminder stops when it has been obeyed or has expired |

A reviewer could still object that an ebb with a period is a hidden rhythm. For hunger the shape is measured. For company the
period is authored, and the objection is fair; the matched-rhythm arm of §7 exists to test it, and Q-FN-2 lets the operator leave it out.

| Alternative | Why not |
| --- | --- |
| B. Consult again every *n* hours while a word stays at its last value | A reminder: it asks without anything having changed for the person (§23.2 (c) 1, 2) |
| C. More words above `famished` | Runs out again, one day later |
| D. Put the elapsed time in the prompt ("famished for 9 hours") | True, and useful once a person is thinking, but it changes no word and so prompts nothing. A part of it is in D-FN-4 |
| E. A new pack that owns all feelings | Two owners for one state; `needs` would no longer word its own hunger |

**Recommended:** the felt level.

### D-FN-2 · Hunger swells around the person's own usual meal times

```yaml
# configure/needs.yaml (food-energy model only; refused elsewhere with needs-model-parameter-conflict)
hunger_feeling: meal-swells        # level | meal-swells;  `level` is the default and is today's behaviour
hunger_ebb_permille: 300           # 0 … 1 000   authored (direction: Natalucci 2005)
swell_rise_minutes: 120            # 10 … 360    authored (Cummings 2001, 2004; the abstracts give no rise time)
swell_fall_minutes: 120            # 10 … 360    authored; after a meal the level itself falls at once
usual_meals: ["08:00", "12:30", "18:30"]   # 0 … 8 times, by person; authored starting habit, to be pinned in C1
meal_learning_permille: 140        # 0 … 1 000   authored: about a week to move most of the way
meal_counts_from_kcal: 200         # 1 … 100 000 authored: a snack does not move a habit
```

- `swell(t)` is the highest of the person's triangular swells, one per usual meal time.
- **The times are the person's.** They start from the world's profile or from the person file. Each meal of
  `meal_counts_from_kcal` or more moves the nearest usual time by `meal_learning_permille` of the difference (on the 24 h
  circle, integer seconds). A night worker who eats at 02:00 comes to feel hungry before 02:00. `needs` stores the times in its
  own component when it folds `items-consumed` or `portion-used`; it states no new fact.
- §23.2 (c) forbids a consult at a meal hour because eating is expected then. Here no hour is written into a Controller, the
  times follow what the person did, and nothing happens at those times to a person who is not hungry.
- With the reserve empty, felt hunger is 700 (`hungry`) between swells and rises to 1,000 (`famished`) at the top. The word
  `famished` begins 40 min before a usual meal time and ends 40 min after it if nothing is eaten.

| Alternative | Why not |
| --- | --- |
| B. Fixed times for everybody | Simpler, but it is one outcome written as a number (E-6), and wrong for night workers |
| C. The body-clock rhythm alone (Scheer) | Well measured, but it gives one rise a day and 17 % is less than one word |

**Recommended:** learned times. `meal_learning_permille: 0` gives option B.

### D-FN-3 · Company returns in episodes, counted from the last contact

```yaml
# configure/motivation.yaml
company_feeling: episodes          # level | episodes;  `level` is the default and is today's behaviour
company_ebb_permille: 500          # 0 … 1 000   authored
company_every_minutes: 240         # 30 … 1 440  authored; see below; swept at 120, 240, 480
company_swell_minutes: 40          # 5 … 240     authored: rise and fall each; the top 20 min match Hofmann's median episode
```

- Swells repeat every `company_every_minutes` from the end of the person's last contact, or from their arrival if they had none.
  `motivation` stores that instant. So the timing follows the person's own day. It does not follow the clock (Bu 2025), and
  two people who parted at different times are not lonely in step. No swell is counted while a person sleeps or is in contact.
- **Where 240 comes from.** 7.1 % of 7,827 desires over 10,558 signals means a wish for contact at about 5.3 % of signals. A signal
  caught a desire that was present or had passed within 30 min; with an 18-min episode that is a 48-min window, so about
  0.066 episodes an hour, or 1 in 15 waking hours for the average adult. Eating, computed the same way, gives about one in 4 h.
  People who lack company must be above their average, and no source says by how much. 240 min puts an unmet wish for company level with
  eating. **This is the weakest number in the design.**
- Solitude's words were almost never reached in the measured sessions. It keeps its level rule.

| Alternative | Why not |
| --- | --- |
| B. Being among people eases loneliness, being alone brings it back | Plausible, and it makes the return follow events. But 1,320 of the decisions above were made with somebody within reach, where it would never return. Recorded as G-FN-3 |
| C. Leave company as it is | Honest about the evidence, and it leaves the larger half of the defect in place |

**Recommended:** episodes, off by default, turned on in research worlds together with the sweep.

### 3.4 Sleepiness and thirst

- **Sleepiness: no change.** The three-process model already rises and falls while sleep is owed.
- **Thirst: not in this PR.** There is no thirst in the world. The data say it climbs without ebbing: noticed at −0.8 %
  of body mass and −2.1 % after 24 h, so (assuming a steady loss) about 9 h after the last drink. If it is added later it is a level with
  more words, and it uses D-FN-1 with `ebb: 0`. Adding it also needs water at home and in the shops (Q-FN-7).

### D-FN-4 · What a missed meal feels like, and what gets worse

| After | What sources support | What the world does |
| --- | --- | --- |
| one missed meal (about 8 h without food) | less energy, more fatigue, lower mood; thinking and work unchanged | a new felt state, **Energy: `fine`, `low`** |
| a day without food | hungrier; still no reliable loss of thinking, strength or speed | Energy `low`; hunger swells at every usual meal time; the record says when I last ate |
| about two days | tension and fatigue in one trial, nothing in the blinded one | with H-1: `underfed` begins 2,000 kcal beyond the empty reserve |
| weeks | loss of work capacity, then of movement | H-1's `thin`, `wasted` … with their faculties |

- `needs` adds `energy` to its `felt` list: `low` from level `energy_low_from: 600` (about 14 h after a full reserve; authored,
  between the 8 h and 24 h studies). It reads the level, not the felt level: fatigue is not known to ebb with meal times.
- `needs` adds `last_ate` to the holder's record (instant and item kind of the last nourishing act). Readers show one line: "I last ate at 08:10
  yesterday (Croissant)." FR-2 owns the wording. No line when the person has not eaten in this world.
- **No penalty on wages, work, walking or thinking within days.** The best trials find none, and inventing one to make people
  eat would be a patch. Work first suffers at H-1's `thin`, after about 34 days for the reference adult.
- **Mood belongs to `affect`** (AF-1): hunger becomes one of its appraisals, using Swami and Stijovic. This PR adds no mood.
- **Sleep:** no coupling. The blinded trial found no effect on sleep or activity.

| Alternative | Why not |
| --- | --- |
| B. Wait for H-1 and AF-1 | Nothing would be felt until about two days in, and AF-1 is not scheduled |
| C. Hunger slows work or walking at once | Contradicted by the sources above |

**Recommended:** the energy word and the last meal now; H-1 as frozen; mood with AF-1. The blinded 2008 trial is evidence against the energy word
(the fatigue may come from knowing one has not eaten), so it has its own arm and its own switch, `energy_feeling: off | on`, off by default.

### D-FN-5 · What each reader sees

- `needs`' record keeps `hunger` (the level) and adds `felt_hunger`. The `felt` list and its words use the felt level.
- `motivation`'s `food` urge is computed from `needs`' felt hunger, by `needs`' own function (one author, as today). `company` uses its own felt level.
- `drive` therefore feels the ebb as everybody does, with no code change. Its `act_from` for food is `hungry`, and an empty reserve
  is `hungry` between swells, so it still eats at any hour once it is starving. An almost empty one may wait for the next usual meal.
- `rule` and `motivated` keep reading the level. They are declared baselines (Q-MC-3), and reports say so.
- LM seats, the players' screens and the agent adapter read `felt` generically. No code change is needed for the words. The prompt's
  `How I feel` line is cut at 160 bytes: C3 tests that a fifth state still fits.

## 4. How this composes with MT-2

There is one mechanism for *when a person thinks*: MT-2's occasions. This PR adds none. It changes what `next_felt_change` and `next_band_change` compute,
and MT-2's host consults at the instants they return.

- Both functions assume today that hunger and company only rise between facts, and find the change by bisection. That is false for a felt
  level. They switch to the grid scan that sleepiness uses, with its skip-ahead. **A provider that still bisects would answer too late**, which MT-2 calls a defect.
- MT-2's exactness claim holds: a word still changes only at a fact or at an instant the owner can name.
- A walk toward food is not dropped when the feeling ebbs on the way: `drive` keeps an engaged act unless another motive outranks it by a margin.
- An LM seat's pending slot keeps a waiting line and drops a newer `feeling`. A swell that arrives while somebody is speaking to the person can
  be lost. The person still sees the word in the next prompt. The run report already counts `superseded_triggers`; C5 splits the count by kind.
- The interim rhythm stays off. It appears only in the control arm of §7.

## 5. Persistence, drift and golden files

| Change | Consequence |
| --- | --- |
| `needs` gains parameters | Every world with `needs` gets a new genesis fact and new digests, as H-1a found. Saves made before are refused by version. `needs` is **already at version 4** (PS-1), so H-1a's frozen "version 4" must become 5 |
| `needs`' component stores the usual meal times and the last meal | component schema bump; no new fact; replay rebuilds both from the meals |
| `motivation` gains parameters and stores the end of the last contact | version 2 and component schema 2. No bundled world installs it, so only its test worlds and research worlds move |
| `level` / `off` defaults | No day, request or activity line of any bundled world changes: only the configured fact, the digests and the `history` lines |

**Recommendation: H-1a and FN-1 share one re-record.** Their `needs` changes are written as two commits of one version (5), so that
Market Town's files move once. If H-1a is not started first, FN-1 takes version 5 alone and H-1a takes 6. The files named in H-1a's table are the ones that move.

## 6. What it costs in model calls

From [`evidence/felt-needs/ebb_model.py`](evidence/felt-needs/ebb_model.py) (arithmetic only), waking hours 07:00–23:00:

| Case | Word changes a day, ebb 0 | with the defaults |
| --- | --- | --- |
| three full meals | 1 rise, 2 falls | the same |
| nothing eaten, third day on | 0 | 3 rises, 3 falls |
| only a 500 kcal lunch | 1 rise, 1 fall | 4 rises, 4 falls |
| alone and lonely all day | 0 | 4 rises, 4 falls (every 2 h: 8 and 8; every 8 h: 2 and 2) |

The measured build made 40 consults and 66 calls a person-day, at US$0.021. If people went on eating and talking as little as they did, the
shares of time in F-FN-2 give at most about 4 more consults for hunger and 5 for company: **about 16 more calls a person-day, +24 %, US$0.005**.
Swells that lead to a meal cost less, because the level falls. A falling word also prompts a thought (E-4 says a band is crossed either way); that is half of the cost.

## 7. The experiment (both documents)

**Unit and design.** One session: Market Town, 11 LM people, 3 days, one seed. Five seeds, the same in every arm. Each arm changes one mechanism
against arm 0. Within a session people influence each other, so the session is the unit, and results are paired by seed. With five pairs the smallest possible
two-sided sign-test p is 0.06: **the experiment can show a consistent direction, not significance**. It is pre-registered, and its measures are fixed before the first run.

| Arm | Change | Question | Counts against the mechanism |
| --- | --- | --- | --- |
| 0 | the build after MT-2, nothing turned on | — | — |
| 1 | hunger and company swells | does a returning need lead to acts? | the share acting on the second and later swells falls to the other-prompt share, or arm 1 is no better than arm 1r |
| 1r | arm 0 plus the declared interim rhythm, period chosen so that calls match arm 1 | is it the feeling, or only being asked more often? | (control) if 1r does as well per thought as 1, the swell is a costly rhythm and is not adopted |
| 2 | words and act in one decision | does talking crowd out acting? | food and drink acts no higher than arm 0, or more refused answers |
| 3 | own reason remembered | is purpose lost on the way? | arrivals with a stated reason end in nothing or talk as often as in arm 0 (74 of 88) |
| 4 | receiving an item prompts a thought | is the bought item forgotten? | food bought while famished is still not eaten within 30 min (1 of 31) |
| 5 | energy word and last meal | does feeling worse matter? | no difference from arm 0 on days 2 and 3 |
| 6 | all together | do they add up, and at what cost? | total no better than the best single arm |

**Measures.** The needs-prompting report (acts at a need's last word by what prompted them; arrivals; bought and eaten; refused and lost answers) and calls and dollars per person-day.
Two changes to that tool are needed first, and are free:

1. In arm 1 the last word no longer means "unmet": it now marks the top of a swell. Every table is also cut by the **level** (reserve at or
   below 200 kcal; social balance at or above 600), which is the same in every arm. Otherwise arm 1 would look better by definition.
2. It stops on an unknown trigger kind; it must learn the one that arm 4 adds.

**Held out, never tuned to:** eating time and meal hours against the American Time Use Survey. No parameter is changed after a run to come closer to it, and no arm has a target rate.
**Also reported:** hours at an empty reserve, conversations a day (an arm that feeds people by silencing them is a finding), involuntary sleep, budget hits by seat.

**Free first.** `drive` people in the same town, arms 0 and 1, seeds 1–5, no model calls: that shows whether the rule itself gives plausible meal hours, and it can stop the paid arms.

**Cost.** A session costs US$0.69 on average (five sessions, US$3.46). Stage 1 (arms 0, 1, 1r, 2): 20 sessions, about US$15. Stage 2 (arms 3 to 6): 20 sessions, about US$16. The company
sweep at 120 and 480 min: 10 more, about US$9, only if arm 1 beats arm 1r. Hard stops: US$18, US$19 and US$11. Nothing is spent before Q-FN-6 is answered.

## 8. Tests and planted mutants

| ID | Proves | Mutant it must catch |
| --- | --- | --- |
| T-1 | felt level: at the top it equals the level; `ebb: 0` equals today for every level and instant; never above the level | the ebb added instead of taken away |
| T-2 | both providers: against a brute-force scan of every grid instant over 72 h for 200 seeded states, no word changes before the instant named | bisection kept; one grid step late |
| T-3 | a person who eats three meals has the same word changes at ebb 0, 300 and 400 | the swell applied to the threshold, not the level |
| T-4 | usual times: a shifted lunch moves the nearest time and no other; it crosses midnight correctly; a snack moves nothing | the average taken on a line, not a circle |
| T-5 | kill and resume between a meal and the next swell: the same facts and word changes | times or last contact rebuilt from defaults |
| T-6 | parity: every bundled world's facts are unchanged but for the configured fact | a non-zero default |
| T-7 | `drive` and a scripted LM seat in one world are consulted at the same instants; `drive`'s fact log is identical at every lattice (MT-2's T-1, with swells on) | the food urge computed from the level |
| T-8 | no swell while asleep or in contact; two people parted at different times differ | the phase taken from the clock |
| T-9 | nobody but the holder sees `felt_hunger`, `energy` or `last_ate`; no Observation carries a coming swell (MT-2's lint covers the new functions) | the next instant put in the record |

## 9. Change amplification, and the pull requests

**The test.** A new felt need with a rhythm adds: its level in its owner, its shape in that owner's configuration, and tests. It does not touch the kernel, the contracts, `Person`,
any Controller, a client or the host. The two questions of `ENGINEERING_RULES.md` §12: the 3D and 2D clients need no change (they show words), and no rule lives in a client.

| Order | PR | Content | Waits for | Golden files |
| --- | --- | --- | --- | --- |
| 1 | **FN-1** | `mineworld-felt`; hunger swells; learned times; the provider's grid scan | #845, #861 and #871 merged; decide with H-1a (§5) | every world with `needs`, once |
| 2 | **DA-1** | words and act in one LM answer | #861, #878 | the prompt and schema goldens |
| 3 | **FN-2** | company episodes; the food urge from felt hunger | FN-1 | `motivation` test worlds only |
| 4 | **DA-3** | the holdings trigger | DA-1 | none in worlds |
| 5 | **DA-2** | own reasons | DA-1 | the prompt and schema goldens |
| 6 | **FN-3** | energy word, last meal | FN-1; FR-2 for the wording, or a plain line until then | none, if its parameters are declared in FN-1 |
| 7 | **DA-4**, only if MC-2 shows the need | an in-process model returns words and an act | MC-2 | none (`rule` and `motivated` return one) |
| 8 | **FN-4** | the tool changes, pre-registration, free `drive` arms, then the paid arms | all but DA-4; Q-FN-6 | none |

FN-3's parameters are declared and tested as inert in FN-1, so that `needs` worlds re-record once and not twice. #878 changes `triggers.py`, `hold.py` and `seat.py`, and #861
changes `prompt.py` and `consult.py`: no DA PR starts before both are on `main`. Each PR is one session and one worktree, and is under about 600 changed lines apart from recorded files.

**Stop and return to the operator if:** a provider cannot name an exact instant; a bundled world changes beyond the configured fact; the MT-2 exactness test fails with swells on; or any source, once read in full, contradicts §2.

## 10. Questions for the operator (both documents)

| Q | In plain words | Recommendation | Cost |
| --- | --- | --- | --- |
| Q-FN-1 | Hunger grows before a person's own usual meal times and eases if they do not eat. Do you accept this as how the body works, and not as a reminder? | **Yes.** Fasting studies measured it. The times are learned from when the person eats | At most +4 thoughts a day for a starving person; none for one who eats. Old saves of needs worlds stop loading, which H-1 costs anyway |
| Q-FN-2 | Loneliness comes back every few hours after the last contact while it is unmet. No study gives the interval; 4 hours is our guess. Use it in research worlds, or leave company out for now? | **Use it**, marked as a guess, tried at 2, 4 and 8 hours, and dropped if it does no better than simply asking people more often | At most +5 thoughts a day for a lonely person; about US$9 for the sweep |
| Q-FN-3 | After missed meals people feel low on energy and know when they last ate. They do not work, walk or think worse until weeks in. Is that enough consequence? | **Yes.** The best studies find no loss of ability within two days. A penalty would be invented to make people eat | A small PR; and H-1, already approved, turned on in the research world |
| Q-DA-1 | May one decision both say something and do something ("I'll have the soup", and buying it)? | **Yes.** Players and outside agents can already do both. Only language-model people cannot | A changed answer format: earlier LM runs are no longer directly comparable |
| Q-DA-2 | May we ask a language-model person for an optional short reason when they act, and show it back to them later, in their own words, to nobody else? | **Yes.** It is private memory, never a fact of the world | About 15 more words per act |
| Q-DA-3 | Should getting any item (bought, given, picked up) make a person think again? | **Yes, for every item alike**, not only food | About half an extra thought a person-day for purchases; gifts and pick-ups, not counted yet, add to it |
| Q-FN-6 | May we spend on the experiment? | **Yes, in two stages**, with free runs first | About US$31 (stops at US$18 and US$19), plus US$9 for the sweep |
| Q-FN-7 | Add thirst? | **Not now.** It would be a third need nobody can meet well yet, since homes have no water | Nothing now; later one PR and content |

## 11. Gaps

| ID | Gap |
| --- | --- |
| G-FN-1 | The body-clock rhythm of hunger (17 %, peak in the evening) is left out: it is less than one word. It can multiply the swell later |
| G-FN-2 | In fasts longer than about three days hunger fades in the sources. The rule keeps swelling. No run is that long; a longer one must say so |
| G-FN-3 | Being among people without talking may ease loneliness. Not modelled |
| G-FN-4 | Smelling or seeing food raises hunger. Not modelled |
| G-FN-5 | People at the last word of a need had no way to meet it in 861 (hunger) and 1,329 (company) decisions. Neither document changes what is on offer |

## 12. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [ ] not started |
| Operator rulings (§10) | [ ] open |
| Freeze | [ ] not frozen |
