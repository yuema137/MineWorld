# PR FN: hunger swells and ebbs while it is unmet, and a missed meal is felt

## DESIGN FROZEN (operator, 2026-12-23)

**Rulings**, relayed by the coordinator:

| Q | Ruling |
| --- | --- |
| Q-FN-1 | Yes: hunger swells around the person's own learned meal times. Off by default, free runs first. *Amended 2026-12-29 (54c): a run may give the times to begin with* |
| Q-FN-2 | The feeling only: after about two missed meals a person feels low on energy. No penalty on thinking, work or walking within days |
| Q-FN-4 | Yes: about US$11, hard stop US$13, with the energy word, and only after the free runs of §7.1 have passed |
| D-FN-5 | Yes: a changed feeling is told with the word before. Off by default |
| Q-FN-5 | Thirst: deferred by the coordinator, not ruled |

Frozen are the scope, the rules of §3, the acceptance of §§7 and 8 and the stops of §9. Nothing here is implemented yet. The definition of "food in reach" (§7.1) is accepted; the red team looked at it again on 2026-12-23, and two corrections followed (below).
Company ([`pr-fn2-company.md`](pr-fn2-company.md)) is not part of this freeze and stays a DRAFT. The decision record `ARC-401` is written with FN-1.

**Corrections after the freeze.** Made before any run, after the red team's reviews; accepted by the coordinator.

| Date | Where | Correction | Why |
| --- | --- | --- | --- |
| 2026-12-23 | §7.1, third criterion (R1) | More hours at an empty reserve count against a setting only if they are 10 % or more **and** at least 0.25 h a person-day more than with ebb 0. Before, 10 % alone was enough | `drive` people eat from `hungry`, hours before the reserve is empty, so the hours with ebb 0 may be close to none. Then one late meal would be more than 10 % and would fail a sound setting. The 0.25 h is chosen; it has no source |
| 2026-12-24 | §5, second row; §12.1 | **The `Needs` component and the disclosed record stay at schema 3.** Before, "component schema bump" | A record carries its component's number, and every reader refuses a number it does not know, so a bump would blind the clients, the agent, the LM seat, `rule` and `motivated` in every world with `needs`, though the feature is off. The new fields are absent by default. Accepted by the red team and the coordinator, on proof that every reader reads the new record |
| 2026-12-23 | §7.1 (R2) | The same hours are also reported without the "food in reach" filter, and the pairing of the arms is stated | What is in reach depends on stock and money, which the setting itself can change |

## Addition 54c: DESIGN FROZEN (operator approved 2026-12-29, item 54c)

The item: "开始时，程序在内部记一笔每个人平常几点吃饭？每组都一样，居民看不到。" (at the beginning the program notes, internally, when each person usually
eats; every group alike; the residents do not see it). The rulings: "全部同意", and for the whole list "我看了 … 方向基本都同意，但是要注意generic 不要hardcode".

It amends Q-FN-1 and D-FN-2 in one point, and `ARC-401` item 2 with them; each is marked in place. **A run may give people usual meal times to
begin with.** That any run of any world can do so with a file, and not only that experiment, is our generic form of the item. The rule, its
numbers and what a person is told stay as frozen. One fact is added, `usual-meals-given`, internal to `needs`. §12.4 is the contract.

**Audit base:** `origin/main @ 3402ec52d`. **Evidence date:** 2026-12-23. All behavioural figures are EXPLORATORY.
**Owner:** `needs`. **Decision record:** `ARC-401`.
**Not in this document:** company ([`pr-fn2-company.md`](pr-fn2-company.md), a separate freeze) and words with an act, own reasons and receiving an item
(`pr-da-words-and-act.md`, #891, which needs nothing from here). What a person remembers of their meals belongs to the memory design (`person-memory.md`, #885).
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 to E-9); `CORE_CONCEPTS.md` INV-6, INV-11, INV-13; `ARC-28`, `ARC-86`,
`ARC-284`, `ARC-370`, `ARC-382`, `ARC-395`, `ARC-397`; [`motivation.md`](motivation.md) §4; [`health-affect.md`](health-affect.md).

**What r2 changes** (red team, 2026-12-23): the whole felt value is read on one grid (F1); company is a separate document (F2); usual meal times are learned from the person's own meals, with no
authored hour (F3); the experiment gets margins fixed in advance (F4; its reminder arm is dropped again in r3); the sources are stated as narrowly as they are (F5); the threshold of the energy word is explained (F7).
**What r3 changes** (re-review, same day): the ebb is limited to 400 and `drive`'s later eating is stated (H1); any eating act starts the grid, only a meal of 200 kcal makes a habit (H2); five thoughts a day, not four (H3); the paid experiment asks only whether the rule helps at all (H4);
authored hours, short spells and whose habits they are are reported (H5 to H7); a changed feeling is told with what it was before (D-FN-5).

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
  same word may move people less than the first. §7.2 tests only whether the extra occasions help at all.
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
instant every value above is read at  e + ⌊(t − e) / 900 s⌋ × 900 s,  e = the person's last eating act of ANY size, or their arrival
```

- At a usual meal time a person feels the whole level. Between meal times the feeling eases by at most `ebb`. It never exceeds the level, so nobody becomes hungrier than today.
- `ebb: 0`, or a person without habits, gives today's words, read every 15 min.
- **One grid for the whole value.** Level, habit and swell are all read at the same instant, so a word can change only at a grid instant or when the person eats. A snack restarts the grid too, because it moves the level; it makes no habit (D-FN-2). A provider can name the next change exactly.
- **Why 15 minutes.** On a 60 s grid the slowly rising level and the falling swell can carry a word over its threshold and back within one minute, which would be three thoughts. In 120 random states the
  shortest spell was 60 s on a 60 s grid and 900 s on this one. The nearest measure of people is that a felt desire had lasted 16 to 20 min when they were asked (Hofmann). The grid counts from the person's own last bite, so people do not change words in step.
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

**What it is for a language-model person.** Their prompt shows a feeling as a word. At a swell it reads the same as a reminder at that moment would. So for them the swell works **as a reminder with a bodily cause**: its worth is one more occasion to think, at a time their own body sets. We say so, and do not claim that they
feel more. What separates it from a patch is where it comes from: a rule about bodies that holds for everybody, stops when the need is met and can be judged without them (§7).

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
hunger_ebb_permille: 300           # 0 … 400     authored; no source gives the size. More is refused: hunger-ebb-too-large
swell_minutes: 120                 # 10 … 360    authored: rise and fall each (the abstracts give no rise time)
meal_learning_permille: 140        # 0 … 1 000   authored: about two weeks to a strong habit
meal_match_minutes: 90             # 15 … 360    authored: how near a meal must be to count for a usual time
meal_counts_from_kcal: 200         # 1 … 100 000 authored: a snack makes no habit
```

**Why at most 400.** With an empty reserve and a strong habit the felt value between swells is 1,000 − ebb. At 400 that is 600, still `hungry`. At 401 it is `peckish` and at 700 `fine`: a starving person would feel nothing between meal times. If a world changes the word thresholds, the limit is 1,000 less its `hungry` threshold.

**Nobody starts with a usual time** (*amended 2026-12-29, 54c: unless the run gives one, §12.4*). World files cannot author one for a profile. `needs` stores up to 8 pairs of *time of day* and *strength* per Person:

| Event | Effect |
| --- | --- |
| A meal (200 kcal or more) within 90 min of a usual time | that time moves toward the meal by 14 % of the difference (on the 24 h circle), and its strength moves 14 % of the way to 1 |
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
- **`drive` people eat later between swells.** `drive` acts on food from `hungry`. Today that is 14.4 h after a full reserve. With the default ebb and a strong habit it is still 14.4 h near a usual meal time, but **20.6 h between them**, and 24 h at an ebb of 400 (each up to 15 min later on the grid). That is a change of behaviour, not only of feeling.
  With an empty reserve they act at any hour, at every permitted ebb.
- `rule` and `motivated` keep reading the level. They are declared baselines (Q-MC-3), and reports say so.
- LM seats, the players' screens and the agent adapter read `felt` generically. The prompt's `How I feel` line is cut at 160 bytes: FN-3 tests that one more state still fits.
- Usual meal times are disclosed to nobody. A person knows only what they feel.

### D-FN-5 · A changed feeling is told with what it was before

Today an LM seat reads "I notice how I feel: Hunger: hungry." whether hunger has just grown from `peckish` or just eased from `famished`. With swells a person who does not eat meets the second case three times a day, and the line reads like new hunger. The line becomes:

> I notice how I feel: Hunger: hungry (before: famished).

- **"Before" is the word in the seat's previous observation**, not the word the person was last told. If a spoken line takes the place of a feeling prompt, the two differ, and the observation counts. The seat already keeps those words to notice a change, and a lockstep run saves them, so nothing new is stored.
- **A feeling that was not shown before has no "before"** and its line reads as today: Energy on the first day it is disclosed, or any feeling after a restart that kept no words or a change of Controller.
- It holds for every felt state, in both directions, and names no act.
- It is wording in the LM seat only. `drive` compares bands, a player sees the word change, and an agent holds both records.
- `[controller] feeling_change = false | true`, default `false`, because it changes the prompt.

**Should it say "hungry *again*"? Assessed, and not adopted.**

| Question | Answer |
| --- | --- |
| Is it true to the sources? | Only in part. That a felt desire starts and ends is well supported, and people can say how long they have had it (Hofmann). That somebody who missed lunch notices their hunger *coming back* is reported by none of the sources. It would rest on the same inference as the ebb itself, and add a claim about what people notice |
| Can the world say it honestly? | "Again" needs a memory of the earlier spell. That is a recollection and belongs to #885. The word before needs none |
| Would it make the comparison with a reminder meaningful? | **No.** A reminder could not truthfully say "before: hungry", so the two prompts would differ. But a difference in result could then come from the sentence, the hour or the feeling, and could not be told apart. It would show that a model answers to a stated change more than to a stated state. That says nothing about bodies. A reminder with the same sentence would have to tell the person something false |

**Recommended:** the word before, for clarity, in every arm of §7 alike. It is not evidence for the swell.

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
| `needs`' component stores usual times, strengths, the last eating act's instant and the open meal (its start and kcal) | component schema unchanged at 3 (corrected 2026-12-24); no new fact; replay rebuilds them from the meals |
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

The measured build made 40 consults and 66 calls a person-day, at US$0.021. A person who eats nothing gets **5 more thoughts a day** (2 rises, 3 falls). People stood at hunger's last word for 69 % of the time, so if they went on eating as little, the average is about 3.5 more consults:
**about 6 more calls a person-day, +9 %, US$0.002**. A falling word also prompts a thought (E-4 counts a band crossed either way); that is more than half of the cost.

Short spells still occur: with 500 kcal a day one word lasted 15 min, which can mean three thoughts in half an hour. The free runs report how often. No further rule is added for it now.

## 7. How it is judged

**Two judgements, made separately and in this order.**

### 7.1 Is it a fair model of a body? Sources and free runs decide

`drive` people live 14 days in the town, five seeds, with ebb 0, 200, 300 and 400 and learning at 70, 140 and 280. No model is called and nothing is spent. **This alone decides whether the rule is adopted.**

**Which setting is adopted is fixed now: the defaults, ebb 300 and learning 140, if they pass.** If they fail, the work stops and is reported to the operator, even if another setting passes. The other settings only show how much the result depends on two authored numbers; none is picked because it looks best.

Fixed before the runs, each of these counts against a setting:

- a word changes at an instant the provider did not name (this counts against the rule itself);
- more than one spell of 15 min or less a person-day on average;
- people **with food in reach** spend more hours a person-day at an empty reserve than with ebb 0: by 10 % or more **and** by at least 0.25 h (corrected 2026-12-23; the 0.25 h is chosen, without a source). Food is in reach at an instant when the person is awake and either holds an item with food energy, or a Place they can walk to (or stand in) has one for sale then, in stock, at a price they can pay. The harness reads this from the world; it does not ask whether the person knows it;
- after 14 days fewer than half of the people who eat daily have a usual time of strength 0.5 or more.

**How the settings are compared** (added 2026-12-23). They are paired by seed: a setting and ebb 0 run the same five seeds, and the criterion reads the mean of the five differences, in hours and as a share of ebb 0's mean. The report also gives the same hours for everybody, **without** the food-in-reach filter,
because stock and money, which decide what is in reach, can themselves move with the setting. The unfiltered hours are reported and decide nothing.

**Meal hours** are compared with the American Time Use Survey and no parameter is changed afterwards to come closer. The rule itself is given no hour. The world is: work parts and shop hours are authored and shape when `drive` can eat. The report lists every authored hour beside the meal hours, and claims no more than the part they do not explain.

### 7.2 Does it help language-model people at all, and at what cost? Two or three paid arms

The model sees the same prompt at a swell as at a reminder, so an arm that compares the two is almost decided before it runs: the likely result is no difference. **We do not pay for it.** We state it (D-FN-1), and ask only whether the extra occasions help.

| Arm | Change |
| --- | --- |
| 0 | the build after MT-2 with D-FN-5's line; no swells, no energy word |
| 1h | hunger swells, nothing else |
| 5 (optional, Q-FN-4) | the energy word, nothing else |

**Set-up.** All arms run on **one build**, with #886, DA (#891) and #892 either all in or all out; the registration names the commit and which. One session is Market Town, 11 LM people, 3 days, one seed; the same five seeds in every arm, paired by seed. Every arm of a seed starts from the same person file: the usual times and strengths learned in that seed's free run. **These are habits from another Controller's life:** the bodies ate as `drive` ate. The report says so, and draws nothing from
the hours at which LM people eat. The file is the only way to give a person a usual time from outside, and a run that uses it records it.

**Measure:** hours a person-day at an empty reserve (200 kcal or less), asleep and awake. It means the same in every arm; the words do not. Baseline in §1's sessions: about 16 h.

| Result | Reading, fixed before the first run |
| --- | --- |
| 1h at least 10 % below arm 0 in the paired mean, and below it in at least 4 of 5 seeds | a sign that it helps. Reported with its price in calls and dollars for each meal gained |
| anything less | no sign that it helps LM people. **It stays off for language-model people.** It stays available for others on 7.1 alone |
| arm 5, the same two bars on days 2 and 3 | the same readings for the energy word |

"4 of 5 seeds" alone comes out by chance in 19 % of cases, so neither arm passes on it alone. Five pairs can show only a large effect: a pass is a sign, not a result, and no arm has a target rate.

**Also reported:** the needs-prompting report, cut by the level of the reserve; conversations a day; involuntary sleep; budget hits; and in arm 5 the thoughts that the word Energy itself prompted. A drop in conversations of 10 % or more in 4 of 5 seeds is reported as a harm beside the result.

**Cost.** Sessions averaged US$0.69 (five sessions, US$3.46). Arms 0 and 1h: **about US$7, hard stop US$9**. With arm 5: **about US$11, hard stop US$13**. #891 starts from the town's ordinary start, so it cannot share arm 0. Nothing is spent before Q-FN-4 is answered and 7.1 is passed.

## 8. Tests and planted mutants

| ID | Proves | Mutant it must catch |
| --- | --- | --- |
| T-1 | felt level: at the top of a full-strength swell it equals the level; never above it; `ebb: 0` and no habits equal the level read on the grid; `hunger_feeling: level` equals today at every second | the ebb added instead of taken away |
| T-2 | both providers: a scan of **every second** over 72 h for 200 seeded states, each with a snack of 50 kcal at a random second, finds no word change before or off the instant named | only the swell on the grid; bisection kept; the grid counted from the last *usual* meal |
| T-3 | no word changes twice within 900 s unless the person ate, in the same states and in states built to sit on a threshold | the 60 s grid |
| T-4 | usual times: a shifted lunch moves the nearest time only; a meal far from all makes a new one; an unused one fades and disappears; midnight; a snack does nothing; two acts within the hour are one meal | the average taken on a line; no fading |
| T-5 | kill and resume between a meal and the next swell, and across a missed usual time: the same word changes | the fading counted from the restart |
| T-6 | every bundled world's facts are unchanged but for the configured fact | a non-zero default |
| T-7 | `drive`'s fact log is identical at every lattice (MT-2's T-1) with swells on | the food urge computed from the level |
| T-8 | nobody but the holder sees `felt_hunger` or `energy`; nobody at all sees a usual time or a coming swell | the next instant put in the record |
| T-9 | an ebb of 401 is refused by name; at 400 a starving person is `hungry` between swells and `drive` acts | the limit left at 1,000 |
| T-10 | a rise and a fall to the same word read differently; the first observation, waking, and Energy on the first day it is shown read as today; after a line displaced a feeling prompt, "before" is the previous observation's word; `feeling_change = false` gives today's bytes | the present word given as the word before; the word last told given as the word before |

## 9. Change amplification, and the pull requests

**The test.** The rule is all in `needs`, plus the one function in `motivation` that reads its hunger. D-FN-5 is one line of text in the LM seat. No kernel, contract, `Person`, client or host edit, and no Controller edit for the rule. Both clients show words and need no change, and no rule lives in a client.

| Order | PR | Content | Waits for | Golden files |
| --- | --- | --- | --- | --- |
| 1 | **FN-1** | the felt level, learned times, the grid providers; the energy word's parameters, inert | #845, #861, #871 merged; decide with H-1a (§5) | every world with `needs`, once |
| 2 | **FN-4** | the free runs and their report (7.1) | FN-1 | none |
| 3 | **FN-5** | the word before, in the LM seat (D-FN-5) | #861 | none while off |
| 4 | **FN-3** | the energy word | FN-1; FR-2 for the wording, or a plain line until then | none |
| 5 | **FN-6** | the tool change, the registration, the paid arms (7.2) | FN-4 passed; FN-5; Q-FN-4 | none |

(FN-2 is company, in its own document.) **DA-1 (#891) is built first:** it needs none of these and repairs a measured loss, while this rule gives LM people only more occasions. Each PR is one session and one worktree, under about 600 changed lines apart from recorded files.

**Stop and return to the operator if:** a provider cannot name an exact instant; a bundled world changes beyond the configured fact; the MT-2 exactness test fails with swells on; or any source, once read in full, contradicts §2.

## 10. Questions for the operator (ruled 2026-12-23, except thirst)

| Q | In plain words | Recommendation | Cost |
| --- | --- | --- | --- |
| Q-FN-1 | Hungry people feel hungrier around the times they usually eat, and a little less between. The times come only from their own past meals (*amended 2026-12-29, 54c: or from the run, at the beginning*). That a hunger *hormone* does this during a fast is measured. That the *feeling* does is our inference; we found no study that followed it. For language-model people it will probably work like a reminder that the body sets. Build it? | **RULED 2026-12-23: yes**, off by default, free runs first | At most 5 more thoughts a day for a starving person, none for one who eats. Rule-driven (`drive`) people eat later between meal times. Old saves of worlds with needs stop loading, which H-1 costs anyway |
| Q-FN-2 | After about two missed meals people feel low on energy. They do not think, work or walk worse until weeks in. For thinking, good studies support this for about two days. For work and walking we have only one small study. Is that enough consequence? | **RULED 2026-12-23: the feeling only.** Any penalty we added now would have an invented size | A small PR; and H-1, already approved, turned on in the research world |
| Q-FN-3 | Withdrawn. It asked what to do if the rule does no more than a reminder. That is the likely result, and Q-FN-1 now says so | — | — |
| Q-FN-4 | May we spend on testing whether it helps language-model people eat at all? If it does not help, it stays off for language-model people. Five pairs of runs can show only a large effect | **RULED 2026-12-23: yes, with the energy word**, after the free runs pass | About US$11, hard stop US$13. Without the energy word US$7, hard stop US$9 |
| Q-FN-5 | Add thirst? | **Deferred by the coordinator, 2026-12-23.** Homes have no water, so nobody could meet it well | Nothing now; later one PR and content |

**D-FN-5** changes one line of the LM prompt and is off by default. The red team passed it as plain feedback, and the operator ruled yes, both on 2026-12-23.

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
| Red-team review | [x] r2: the rule can be frozen after H1 to H3 (2026-12-23); r3: "freeze, after three lines", which are made here (2026-12-23) |
| Operator rulings (§10) | [x] Q-FN-1, Q-FN-2, Q-FN-4 and D-FN-5, 2026-12-23; Q-FN-5 deferred |
| Freeze | [x] 2026-12-23; corrections R1 and R2 the same day, before any run |
| FN-1 | [x] implementation, but for the open items of §12.1 · [ ] validation: part, see §12.2 · [ ] logic review |
| FN-4 (free runs) | [x] "food in reach" reviewed 2026-12-23 (R1, R2) · [ ] run · [ ] read |
| 54c | [x] implementation, `--usual-meals`, §12.4 · [x] validation, 2026-12-29: Market Town, Social Café and two research worlds equal fact by fact to main `1e2a0cd5b` without the option; `needs_usual_meals_given` 8, `usual_meals` 3, `needs` 38, `posture_life`, `punctuality`, `food_energy`, `sleep_until`, `client_3d_undrawn` pass · [x] logic review (red team PASS); nine planted faults, each caught by at least one test |
| FN-5 | [x] implementation, `[controller] feeling_change` · [x] validation, §12.3 · [ ] logic review |
| FN-3 | [ ] implementation · [ ] validation · [ ] logic review |
| FN-6 (paid arms) | [ ] registered · [ ] run · [ ] read |

### 12.1 FN-1: deviations and readings

| ID | What | State |
| --- | --- | --- |
| DV-FN1-1 | **Deviation from §5: the `Needs` component stays at schema 3**, and with it the disclosed record, which carries its component's number. §5 says "component schema bump"; §9 says no client edit. Both cannot hold: `clients/protocol/mineworld/needs.gd` (2D and 3D), the agent (`NEEDS_SCHEMAS`), the LM seat's reserve line (`NEEDS_SCHEMAS`) and `rule` (`NEEDS_SCHEMAS`, which `motivated` shares) read schemas 1 to 3 at most and show or decide nothing on another. The new stored field and `felt_hunger` are optional and absent under `level`, as PS-1's `genesis` and `sleepiness` were. `NeedsSystem` 5 refuses older saves | accepted by the coordinator 2026-12-24, on the condition that each reader is shown to read the new record; accepted by the red team the same day. `drive` joins the readers when #871 lands |
| | Shown with one recording, `tests/fixtures/observations/needs/felt-hunger.json`, disclosed by the real packs with swells on (level 950, felt 650, `hungry`) and held to the world by `the_recorded_observation_is_what_the_world_discloses`. Readers: 2D `needs_rows.gd` against `rows.*.txt`; 3D `needs_rows_parity`; the shared module `needs_check.gd`; the agent `test_a_felt_hunger_record_is_read_in_the_feeling_s_word`; the LM seat `test_a_felt_hunger_record_is_told_in_the_feeling_s_word`; `rule` `a_record_with_a_felt_hunger_reads_and_rule_acts_on_the_level`; `motivated` `eating_is_scored_by_the_level_of_a_record_with_a_felt_hunger`. As D-FN-4 says, these two Controllers act on the level (950); the System Pack `motivation`, whose urge `drive` reads, follows the feeling (650) | see §12.2 |
| RD-FN1-1 | "Within 60 min of each other" counts from the meal's first act, so that grazing is not one endless meal | accepted 2026-12-24 |
| RD-FN1-2 | All eight parameters are base only | accepted 2026-12-24 |
| RD-FN1-3 | `energy_feeling: on` is accepted and does nothing until FN-3; the reference says so | accepted 2026-12-24 |
| OI-FN1-1 | Open until #871 is on main. (a) `systems/needs/src/occasion.rs` finds hunger's next change by bisection, wrong once hunger can fall, and merges without a conflict. Its `bisect` reads hunger and linear tiredness as one pair: split them; hunger calls `felt_hunger::next_change`, tiredness keeps the bisection; the header says so. (b) `motivation/src/next_change.rs` calls the same function and keeps #871's skip-ahead for KSS. (c) A test in which hunger falls between two facts and the occasion comes at the right second. (d) #871's MODULE_SPEC text and the `needs` row of `ARC-398`'s owner audit. (e) T-7 **Done 2026-12-24 on the merge with #871: (a) and (b) as said; (c) `hunger_that_falls_between_two_facts_is_an_occasion_at_that_second`, 13:30 by hand; (d); (e) `how_often_a_drive_seat_is_asked_changes_no_fact_when_hunger_comes_and_goes`, three days, lattice off and every 60, 300 and 900 s** | [x] |
| OI-FN1-3 | The Market Town save under `tools/cli/tests/fixtures/visitor-in-flats/` holds `needs` version 4 and is refused. Recorded again once, after #871 has recorded it for `group-activity` 4; then T-1 of `client_3d_undrawn`, which no CI list runs, by hand **Done 2026-12-24: recorded, and all three tests of `client_3d_undrawn` pass by hand (`SOURCE.md` beside the save)** | [x] |
| OI-FN1-4 | For FN-4 to count: `drive` keeps its walk to food through a swell, but food below `hungry` is no candidate on arrival, so somebody may arrive and not buy for a while Also for FN-4: until #962 is repaired, a person on `drive` with full hands or too little money can walk between two food shops without end, so every run quotes its moves per person | [ ] |
| OI-FN1-2 | Open until `drive` is on main: the half of T-9 in which `drive` acts **Done 2026-12-24: `drive_has_a_starving_person_eat_between_two_swells`, at the largest ebb, urge two bands of three** | [x] |

### 12.2 FN-1: evidence

Run locally on 2026-12-24 before the last rebase and before one private method was renamed; the head of the pull request is left to CI.

| Check | Result |
| --- | --- |
| `cargo test` of `mineworld-needs` / `-consumption` / `-motivation` / `-rule-controller` / `-motivated` | PASS: 38 / 61 (1 ignored) / 21 / 115 / 71 |
| The recording compared without writing | PASS |
| Agent view and model prompt readers | PASS: 40 tests; pyright 0 errors |
| `needs_check.gd`; the 3D rows; the 2D row of the new recording | PASS |
| The four older 2D rows | FAIL, not from this change: the client prints "home at place 1", the hand-written lines say "home at 1". No automated test compares the 2D rows, so it went unseen. Left for its own correction |
| `cargo clippy -D warnings` | FAIL once, on a method name, since renamed; not run again locally |
| Other packages that depend on `needs`, bundled worlds (T-6), goldens | not run locally |

Planted faults, each caught by at least one test and then taken out again:

| Fault | A test that fails |
| --- | --- |
| T-1 the ebb added instead of taken away | `the_whole_level_is_felt_at_a_usual_meal_and_never_more` |
| T-2 only the swell on the grid | `no_ebb_and_no_habit_are_the_level_on_the_grid` |
| T-2 bisection kept | `the_next_change_is_exact_at_every_second` |
| T-2 the grid counted from midnight (in place of §8's "from the last usual meal") | `the_next_change_is_exact_at_every_second` |
| T-3 a 60 s grid | `a_feeling_on_a_threshold_does_not_flicker` |
| T-4 the average taken on a line | `midnight_is_not_a_wall` |
| T-4 no fading | `an_unused_time_fades_and_disappears` |
| T-5 the settled instant lost over a restart | `a_resumed_world_feels_what_the_uninterrupted_one_feels` |
| T-7's fault, in `motivation`: the food urge from the level | `the_food_urge_follows_the_feeling_and_its_changes_are_named` |
| T-8 the next instant put in the record | `the_recorded_observation_is_what_the_world_discloses` |
| T-9 the ebb's limit left at 1 000 | `an_ebb_that_silences_a_starving_person_is_refused` |
| The word, and separately the `felt` entry, taken from the level | `the_recorded_observation_is_what_the_world_discloses` |

### 12.3 FN-5: evidence (2026-12-29)

The line is `feeling_due`'s in the LM seat; `Felt` already kept the words of the previous observation, and a lockstep run saves them, so nothing new is stored. The setting can also be given for one seat (`[seats.<key>]`), as every other setting of the seat.

| Check | Result |
| --- | --- |
| T-10: a rise and a fall to the same word read differently; the first observation, waking and a state not shown before read as today; after a displaced feeling prompt "before" is the previous observation's word; off gives today's line | PASS: `test_needs_triggers.py`, `test_feeling_change.py`, the latter through a whole seat, lockstep and hosted |
| Generic: the states in those tests (`thirst`, `mood`, `energy`) belong to no pack of this repository, and the seat holds no name of a state or a word | PASS |

| Planted fault | Tests that fail |
| --- | --- |
| the present word given as the word before | 4 |
| the word last told given as the word before | `test_the_word_before_is_the_previous_observations_though_i_was_never_told_it` |
| on without being asked for | 3 |

### 12.4 Addition 54c: a run gives its people usual meal times (2026-12-29)

**Why.** By the numbers of §3 a habit needs about a week of meals. A paid run of three days would therefore measure a rule that has not begun to act. The
people of such a run begin with habits learned in a free world of the same kind.

**Contract.**

| | |
| --- | --- |
| Given by | `mineworld run … --save DIR --usual-meals FILE`. The file's form and its checks belong to `needs` (`GivenMeals`); the host reads the file and states the facts with the rest of genesis |
| The file | `{ "from": text?, "people": { KEY: [["hh:mm" or "hh:mm:ss", strength], …] } }`. At most 8 times a person, strength 50 … 1 000, no time twice, no unknown field. An empty list says "no habit". Every seat's Person must be named |
| The fact | `usual-meals-given { person, times }`, schema 1, owner and only hearer `needs`, `SystemInternal`, after all other facts of genesis |
| What it does | sets the person's usual meal times as if their last meal had counted at the world's first instant. From then on they are learned and lost like any others |
| Refused | an unknown key or no person's; a person whose hunger is no reserve of kcal (`needs-usual-meals-no-reserve`, when genesis is reduced); a save begun with other times, or without any. The same command on the same save goes on, and so does a resume without the option |
| Under `level` | the times are kept, and nothing reads or teaches them, so every other fact of the world is the same. A world nobody gives times to keeps none, as today |
| Who is told | nobody (§3, D-FN-4) |
| Saves | `NeedsSystem` is version 6: it states and hears one more fact, so saves of earlier builds with `needs` are refused. It lands first in the common window for such changes, alone, and brings Market Town's visitor save recorded again (`tools/cli/tests/fixtures/visitor-in-flats/`) |

**Generic.** No person, place, food or hour is in the code. The limits of the file are the rule's own (`MOST_TIMES`, `FADED_BELOW`), and the tests run on two worlds that are not
shipped, with other people, other hours, other learning speeds and another daily use.

**Not included.** A server cannot be given a file. A world file still cannot author a usual meal time: whether a World Pack should is a question of its own.
