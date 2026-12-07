# Health and affect: how games do it, and real-world grounding for defaults

**Lifecycle:** `RESEARCH` (input to [`health-affect.md`](health-affect.md), DRAFT). It authorizes no code and edits no
specification.
**Audit base:** `origin/main @ b2d2323f1`. Branch `docs/plan-health-mood`.
**Operator direction (2026-12-06, translated):** "There has to be a health system. Going this long without eating,
they'd have starved to death long ago. And mood and so on. Look at how Cities: Skylines, The Sims and the like do
it. Ours needs to be more complex than theirs, because our simulation precision is higher."
**Observed defect it answers:** in 30-day runs some residents stay `famished` for up to ~700 h with no consequence
(`ARC-286` amendment Q-S35-OP1; finding F-600-1, `social-framework.md` §9). `needs` is "motivation only" by
`ARC-284` ("a famished or exhausted person suffers no forced consequence in MVP-0").

**Source key** (as `theory-coverage.md`). A link means the page was opened for this review. *(known text)* means a
canonical book or paper cited from the standard account, not re-read for this review. *(secondary)* means a community
wiki, fan guide, news report or search summary; such numbers are illustrations of a mechanism, never defaults.

---

## 1. How games do it

### 1.1 The Sims 1–4 (Maxis)

- **Motives / needs.** Sims 1 has eight motives (Hunger, Comfort, Hygiene, Bladder, Energy, Fun, Social, Room), each a
  scalar that decays at its own rate and is restored by object interactions *(secondary, community wikis)*.
- **Smart objects and advertised utility.** Objects, not the Sim, carry the behaviour: each object *advertises* how
  much each motive it would restore; the Sim scores each advertisement through a per-motive attenuation curve (a low
  motive makes the same advertisement worth more) and picks among the best with some randomness. Forbus & Wright,
  "Some notes on programming objects in The Sims", Northwestern University course notes, 2001 *(known text)*;
  Zubek, "Needs-based AI", *Game Programming Gems 8*, 2010 *(known text)*, generalises it: needs × advertisements →
  utility → action selection.
- **Mood.** Sims 1–2: mood is a weighted sum of motives. Sims 3: **moodlets**, each a signed effect with a duration
  ("Hungry" while a condition holds; event moodlets lasting hours or days), summed into mood *(secondary)*. Sims 4:
  **emotions** — each moodlet carries an emotion and an intensity; the emotion with the highest summed intensity
  wins ("+4 Happy beats +2 Angry"), "Fine" is the default when none applies, and higher totals give "Very …"
  ([carls-sims-4-guide.com/emotions](https://carls-sims-4-guide.com/emotions), *(secondary)*).
- **Death and aging.** Life stages with fixed lengths; death types include old age, starvation (hunger empty past a
  grace period), drowning, fire, electrocution and, in Sims 4, emotional deaths (laughter, anger, embarrassment)
  *(secondary)*. Starvation is a single threshold timer, not a body model.
- **Lesson.** Advertisements and attenuation are what MineWorld's affordances + `motivated` considerations already
  do. Moodlets with durations and a "highest emotion wins" label are a cheap, legible mood model. Nothing is
  causal or replayable beyond the save.

### 1.2 Cities: Skylines 1 and 2 (Colossal Order)

- **CS2 citizen model** ([official feature page](https://www.paradoxinteractive.com/games/cities-skylines-ii/features/citizen-simulation-lifepath)):
  four life stages (child, teen, adult, senior); **Health** (pollution, sewage, garbage, healthcare access; children
  and teens get a boost, seniors' health slowly decreases) and **Well-being** (utilities, safety, housing, goods);
  **Happiness** is the combination of the two and affects behaviour and ability to work; low values produce
  conditions "Unwell" and "Weak". Lower health raises the chance of a cold; a sick citizen's health "decreases
  greatly", goes to the nearest facility or is picked up by ambulance; sick or injured citizens have a chance of dying
  that rises as health falls; happy citizens "grow old and die of old age". Five education levels.
- **Deathcare** is a city service (hearses, cemeteries, crematoria). CS1's well-known "death waves" come from
  cohorts that moved in together aging together *(secondary)*.
- **Lesson.** Aggregate-leaning: health and wellbeing are scalars driven by **coverage fields** (is the home within a
  service radius), not by what this person did today. Useful as the *outcome* vocabulary for a city view and as the
  reminder that death creates logistics (remains, deathcare). MineWorld simulates the cause per person instead.

### 1.3 RimWorld (Ludeon) — the closest per-person precedent

Mechanism source: the game's XML `Defs` (Core/Defs/HediffDefs, ThoughtDefs, NeedDefs) are primary; the numbers below
are from the community wiki *(secondary)*.

- **Needs:** food, rest, recreation, beauty, comfort, outdoors, chemical, and mood itself, each 0–100 %.
- **Malnutrition** ([wiki](https://rimworldwiki.com/wiki/Malnutrition)): when food saturation reaches 0, a
  `Malnutrition` hediff rises 1.51–2.27 % per hour (a fixed per-pawn rate; ~36–54 % per day) and falls at the same
  rate once fed. Stages: trivial 0–0.19, minor 0.2–0.39, moderate 0.4–0.59, severe 0.6–0.79, extreme 0.8–0.99;
  consciousness falls (to a maximum of 10 % at extreme), hunger rate rises ×1.5 … ×3, mood −20 … −44, social-fight
  chance up. **Death at severity 1.** So total starvation kills in roughly 2–3 days after the stomach is empty — a
  game compression of a ~2-month physiology.
- **Disease** ([Flu](https://rimworldwiki.com/wiki/Flu)): a race between **severity** and **immunity**. Flu severity
  +0.2488/day untreated; immunity +0.2388/day while sick; tending slows severity by up to 0.0773/day (every 12 h);
  once immune severity falls 0.4947/day; stages minor/major/extreme reduce consciousness, manipulation, breathing,
  with vomiting at higher stages; death at severity 1. Untreated flu can kill in ~4 days, good care stretches it to
  ~5.8 days; bed rest is assumed.
- **Health model:** a body-part tree with hit points; hediffs (injuries, diseases, implants, addictions) attach to
  parts; **capacities** (consciousness, moving, manipulation, talking, eating, sight, hearing, breathing, blood
  filtration, blood pumping, metabolism) are computed from hediffs; pain lowers consciousness, and pain shock
  incapacitates *(secondary)*.
- **Mood and thoughts** ([Mood](https://rimworldwiki.com/wiki/Mood), [Thoughts](https://rimworldwiki.com/wiki/Thoughts)):
  target mood = base mood + net thoughts. **Memory thoughts** expire (ate without table −3 for 1 day; my friend died
  −10 for 20 days; broken up with −15 for 25 days); **situational thoughts** last while their condition holds. Each
  memory thought has a **stack limit** and a **stacked-effect multiplier** ("my friend died": limit 5, ×0.75;
  "insulted": −5 for 2 days, limit 10, ×0.9). The death thought scales with the relationship. The mood bar moves toward
  the target at most +12/h rising and −8/h falling and is frozen while asleep. **Mental-break thresholds**: minor < 35 %,
  major < 20 %, extreme < 5 %, shifted by traits; breaks need the pawn awake and mobile.
- **Lesson.** Three things to keep: (1) **condition = severity with named stages and capacity effects**, terminal at
  the top; (2) **disease as a deterministic race of two rates**, which is exactly computable lazily; (3) **thoughts as
  declared, expiring, stack-limited, discounted entries caused by events**, with a social thought weighted by the
  relation. Things not to copy: hidden per-pawn random rates, mental breaks as a pack rule (a break is a decision),
  and anatomy at body-part depth (out of scope, §5 of the design).

### 1.4 Dwarf Fortress (Bay 12)

- ~30 **needs** whose set and weight come from personality facets and values (pray, drink alcohol, be with family,
  craft …); an unmet need lowers **focus** and adds stress *(secondary, DF wiki)*.
- Events produce **thoughts with emotions** whose kind and strength depend on personality facets (e.g. anxiety
  propensity); these move a hidden **stress** counter; high stress → tantrums, depression, obliviousness, breakdown;
  strong memories can be relived and can, over years, change personality *(secondary)*.
- **Lesson.** Personality modulates *appraisal*, not just a baseline: the same fact moves different people differently.
  And slow trait change from repeated experience is the `development` pack of `person-model.md` P-3, not affect.

### 1.5 Briefly

- **Project Zomboid:** **moodles** — status icons in up to four levels (hungry, thirsty, tired, panic, stressed,
  unhappy, bored, sick, injured …); hunger works through a weight/nutrition system over weeks *(secondary)*. Lesson:
  graded words are the interface, and they are what the player sees — the same as `needs`' owner-owned words.
- **Crusader Kings III:** a **stress** meter; acting against one's personality traits adds stress; crossing stress
  levels triggers mental-break events that grant coping traits *(secondary)*. Lesson: trait-congruence as an
  appraisal input.
- **Academic action selection / utility AI:** Maes 1989 (spreading activation) and Tyrrell 1993 (thesis) on
  motivational action selection *(known text)*; Mark, *Behavioral Mathematics for Game AI*, 2009, and Mark & Dill,
  GDC 2010, "Improving AI decision modeling through utility theory" — response curves per consideration, multiplied
  *(known text)*; this is `motivated`'s design. Agent affect architectures: OCC-based FAtiMA (Dias & Paiva 2005),
  EMA (Marsella & Gratch 2009), **ALMA** (Gebhard 2005, AAMAS: emotions push a PAD mood that decays toward a
  personality-defined default mood) *(known text)*; Dörner's Psi / Bach's MicroPsi (needs as urges with
  pleasure/displeasure signals) *(known text)*; Humanoid Agents (Wang et al. 2023, [arXiv 2310.05418](https://arxiv.org/abs/2310.05418),
  already cited by `person-model.md`): hunger, health, energy, emotion, closeness.

### 1.6 What the games contribute, in one table

| Source | Keep | Do not keep |
| --- | --- | --- |
| The Sims | advertisements × attenuation (already `motivated`); moodlets with durations; a dominant-label mood word | single-timer starvation; emotional death |
| Cities: Skylines | outcome vocabulary (health, well-being), life stages, deathcare logistics | coverage-field causation |
| RimWorld | condition severity with named stages and capacity effects; severity–immunity race; expiring, stack-limited, discounted thoughts weighted by relation; target-and-approach mood | hidden random rates; mental break as a pack rule; anatomy |
| Dwarf Fortress | personality-dependent appraisal | opaque hidden stress |
| Zomboid / CK3 | graded words as the interface; trait-congruence as an appraisal input | — |
| ALMA / OCC / utility AI | mood decays to a personality baseline; appraisal from events; curves multiplied | — |

---

## 2. Real-world grounding for defaults

Every number below enters a pack as **data** a world can override; the platform claims expressiveness, not
validity (`overall.md` S-3). "Reference adult" = 35-year-old man, 70 kg, 1.75 m, unless stated.

### 2.1 Energy, starvation, refeeding

| Quantity | Value | Source |
| --- | --- | --- |
| Daily use (existing default) | 2 000 kcal | FDA Daily Value, 21 CFR 101.9(c)(9) (`ARC-370`) |
| Resting metabolic rate | men 10·W + 6.25·H − 5·A + 5; women … − 161 (kcal/day; kg, cm, y). Reference adult: 1 624 kcal/day | Mifflin, St Jeor et al., *Am J Clin Nutr* 51(2):241–247, 1990 *(known text)* |
| Total use = RMR × PAL | PAL 1.40–1.69 sedentary/light, 1.70–1.99 active | FAO/WHO/UNU, *Human energy requirements*, 2004 *(known text)* |
| Energy per kg of adipose tissue lost | ~7 700 kcal/kg (3 500 kcal/lb) | Wishnofsky, *Am J Clin Nutr* 6:542, 1958 *(known text)*; Hall, *Int J Obes* 32:573, 2008: the static rule overstates loss and ignores adaptation and lean-tissue loss *(known text)* |
| Total fast, death | 46–73 days in the 1981 Northern Ireland hunger strike (10 deaths) | Leiter & Marliss, *JAMA* 248:2306, 1982 ([abstract](https://jamanetwork.com/journals/jama/fullarticle/vol/248/pg/2306)); figures via [Scientific American](https://www.scientificamerican.com/article/how-long-can-a-person-sur/) *(secondary)* |
| Survival floor | BMI ≈ 12 mean lower limit (James et al. 1988); ≈ 13 men, ≈ 11 women (Henry 1990/2001); survivors below 10 with care (Collins 1995) | [ENN summary](https://ennonline.net/fex/15/limits) *(secondary)*; Collins, *Nat Med* 1:810, 1995 ([link](https://www.nature.com/articles/nm0895-810)) |
| Adult thinness grades | BMI 17.0–18.49 mild, 16.0–16.99 moderate, < 16 severe | WHO Technical Report Series 854, 1995 *(known text)* |
| Semi-starvation | ~1 570 kcal/day for 24 weeks → ~25 % weight loss; weakness, fatigue, apathy, irritability, food preoccupation, oedema; slow recovery | Keys et al., *The Biology of Human Starvation*, 1950 *(known text)*; Kalm & Semba, *J Nutr* 135:1347, 2005 ([PubMed 15930436](https://pubmed.ncbi.nlm.nih.gov/15930436/)) |
| Refeeding risk | high risk after negligible intake > 5–10 days or BMI < 16; start ≤ 10 kcal/kg/day, increase over 4–7 days | NICE CG32, *Nutrition support for adults*, 2006 *(known text)* |

**Derived calibration for a model without metabolic adaptation.** The reference adult at BMI 22.9 reaches BMI 12.5 at
38.3 kg, a loss of 31.7 kg. With the drain fixed at 2 000 kcal/day (as `ARC-370`), the hunger-strike midpoint (~60 days,
120 000 kcal) implies an **effective 3 800 kcal per kg lost**. Wishnofsky's 7 700 would give ~122 days, because this
model has no adaptive fall in expenditure and no lean-tissue loss. The design uses the effective value and says so.

### 2.2 Water

- Survival without water: commonly ~3 days, range ~3–7, up to ~10 at rest in a cool room; no reliable predictor
  ([Live Science](https://www.livescience.com/32320-how-long-can-a-person-survive-without-water.html),
  [Discover](https://www.discovermagazine.com/how-dehydration-can-kill-you-in-a-matter-of-days-42297), *(secondary)*).
- Severity by body-mass loss as water: ~2 % impairs cognition and performance; ~10 % severe; ~11–12 % treated as
  incompatible with life (same sources *(secondary)*; Popkin, D'Anci & Rosenberg, "Water, hydration and health",
  *Nutr Rev* 68(8):439–458, 2010 *(known text)*). Thirst is not a need today (`ARC-284`: MVP-1).

### 2.3 Sleep deprivation

- 17 h awake ≈ 0.05 % blood alcohol in performance; 24 h ≈ 0.10 % (Dawson & Reid, *Nature* 388:235, 1997 *(known text)*).
- 6 h/night for 14 days ≈ the deficits of 1–2 nights of total deprivation, with little subjective awareness (Van Dongen
  et al., *Sleep* 26(2):117–126, 2003 *(known text)*).
- Death from sleep loss alone is not established in humans; rats die after ~2–3 weeks of total deprivation
  (Rechtschaffen et al., *Sleep* 12(1):68, 1989 *(known text)*). So the physiological default for sleep deprivation is
  **capacity loss and involuntary sleep, not death**.

### 2.4 Illness incidence (coarse)

- Adults: ~2–3 common colds a year (CDC, "Common colds" *(known text)*).
- Influenza: ~8 % of the US population symptomatic per season (Tokars, Olsen & Reed, *Clin Infect Dis* 66(10):1511, 2018
  *(known text)*).
- Norovirus: ~1 in 15 US residents a year (CDC *(known text)*). These set a background incidence parameter per life
  stage; contagion between persons is out of the first design.

### 2.5 Affect science

- **Core affect** is two dimensions, valence and arousal (Russell, *JPSP* 39(6):1161, 1980, circumplex *(known text)*).
  **PANAS** measures positive and negative affect as partly independent (Watson, Clark & Tellegen, *JPSP* 54(6):1063,
  1988 *(known text)*).
- **Mood vs emotion:** an emotion has an object and is brief and intense; a mood is diffuse, longer and lower in
  intensity (Beedie, Terry & Lane, *Cognition & Emotion* 19(6):847, 2005 *(known text)*). The design's "affect" is the
  mood level; appraisals stand for the emotion-causing events.
- **Appraisal** (Ortony, Clore & Collins, *The Cognitive Structure of Emotions*, 1988 *(known text)*): reactions to
  events (desirable for me / for another), to agents' actions (praise, reproach), to objects (liking). The fortunes-of-
  others branch (happy-for, sorry-for) is the vicarious appraisal weighted by the relation.
- **Hedonic adaptation and set points:** Brickman & Campbell 1971; Brickman, Coates & Janoff-Bulman, *JPSP* 36(8):917,
  1978; adaptation is real but partial and differs by event (Lucas, *Curr Dir Psychol Sci* 16(2):75, 2007; Diener,
  Lucas & Scollon, *Am Psychol* 61(4):305, 2006); widowhood shows a large drop and slow, incomplete return (Lucas et
  al., *JPSP* 84(3):527, 2003); most bereaved people follow a resilient trajectory (Bonanno, *Am Psychol* 59(1):20,
  2004) *(all known text)*. Baseline well-being is partly heritable and trait-linked (Lykken & Tellegen, *Psychol Sci*
  7(3):186, 1996; extraversion raises and neuroticism lowers it: Costa & McCrae, *JPSP* 38(4):668, 1980 *(known
  text)*). **Affect dynamics:** a person's core affect fluctuates around a "home base" with an attractor strength
  (Kuppens, Oravecz & Tuerlinckx, *JPSP* 99(6):1042, 2010, DynAffect *(known text)*).
- **Activities and contact:** the Day Reconstruction Method ranks intimate relations, socialising and relaxing highest
  and commuting and working lowest in net affect (Kahneman et al., *Science* 306:1776, 2004 *(known text)*); the BLS
  ATUS Well-Being Module (2010, 2012, 2013) rates happy, tired, sad, stressed and pain 0–6 for sampled activities
  *(known text)*. These give the sign and rough order of default activity appraisals; magnitudes are authored.

### 2.6 Mortality (pointer only)

- Period life tables (e.g. Arias & Xu, *United States Life Tables*, NVSS, annual *(known text)*) give q(x), the
  probability of death within a year at age x; adult mortality is close to Gompertz (1825), doubling roughly every
  8 years of age *(known text)*. A later `demography` step uses a life table as data; this design only reserves the
  hook (an age hazard in `mortality`).
