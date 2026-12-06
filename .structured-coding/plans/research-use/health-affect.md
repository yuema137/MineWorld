# Health, mortality and affect: consequences of unmet needs, conditions, death, mood

**Lifecycle:** `DRAFT` (2026-12-06). Specification-level design; authorizes no code and edits no specification.
Each stage in §9 still needs its own frozen PR design.
**Audit base:** `origin/main @ b2d2323f1`. Branch `docs/plan-health-mood`.
**Research:** [`health-affect-research.md`](health-affect-research.md) (games §1, physiology and affect science §2).
**Parents:** [`social-framework.md`](social-framework.md) (branch `docs/plan-social-framework`, AGREED r2: six axes,
inner-state kind (iii) "fast states: needs, affect", TC-8 deferred to A-1); [`person-model.md`](person-model.md) (P-2
needs catalog; Q-PM-8 "affect: wait" — **overridden** by the operator, below); [`memory-architecture.md`](memory-architecture.md);
`theory-coverage.md` TC-8 (branch `docs/plan-theory-coverage`).
**Binding:** INV-4, INV-7, INV-10–INV-15; `ARC-28` (typed reading of others' facts), `ARC-61`/`ARC-63` (Interaction
List), `ARC-62` (extension catalogs), `ARC-86` (lazy decay), `ARC-120`–`ARC-126` (attributes), `ARC-173` (disclosure
draws), `ARC-284`/`ARC-286`/`ARC-370`/`ARC-375` (needs), `ARC-378` (one skeleton, two stacks).
**Depends on (explicit):** the **A-1 kernel review of Person entry and exit**, branch `docs/plan-a1-person-entry-exit`
(in progress, sibling lane). §5 states exactly what this design needs from it (A1-E1 … A1-E5).

## 0. Operator rulings recorded (2026-12-06, translated)

| ID | Ruling | Effect here |
| --- | --- | --- |
| R-HA-1 | "There has to be a health system … they'd have starved to death long ago. And mood … ours needs to be more complex than theirs." | `health` and `affect` designed now; Q-PM-8 ("wait") overridden |
| R-HA-2 | "Of course there must be death; otherwise the simulation is unrealistic." | death is **in scope**: full path in §5; the pre-A-1 "out of play" grade is an interim stage, not an alternative |
| R-HA-3 | "People must also be able to have children." | needs and conditions are declared over a **life stage**; pregnancy hooks (§3.6); birth/joy appraisals (§6); birth itself is A-1 + a later family pack |
| R-HA-4 | "These are social-simulation requirements; the game can have no death and no birth." | each layer opt-in by composition (§1.2); two profiles of the same packs (§8); no-install worlds byte-identical (AC-HA-1) |

## 1. Placement and ownership

### 1.1 In the six axes (`social-framework.md` §2)

| Concept | Axis | Kind | World-truth owner | Subjective counterpart |
| --- | --- | --- | --- | --- |
| need level, **overrun** (§2.1) | State | (iii) fast state | `needs` | felt words |
| **health condition**, its **grade**, **faculties** | State | (iii) fast state, discrete grades | `health` | felt words; others' perceived words |
| death (the Person **ended**) | Change (entry/exit, TC-8) | lifecycle fact | `mortality` (+ kernel effect A1-E1) | bereavement appraisals, memory |
| **mood** (valence, arousal), **appraisals** | State | (iii) fast state | `affect` | felt words |
| age, **life stage** | Who (identity) | derived from `core.birth` | `attributes` | — |

"affect" means a Person's mood only (`social-framework.md` §5: liking between persons is `regard`, owned by
`relationships`). Commitments, Provisions and Stances are untouched: health never holds an obligation, an
illness is not a Stance, and a Provision may change health parameters only through `health`'s own entries (§10).

### 1.2 Four packs, each opt-in (R-HA-4, `ARC-378`)

```text
needs (exists)  ──overrun──►  health  ──terminal grade──►  mortality  ──A1-E1──► kernel lifecycle
      │                          │                              │
      └──── facts, levels ───────┴────── facts, grades ─────────┴──► affect (reads all; owns mood only)
```

| Pack | Owns | Off means |
| --- | --- | --- |
| `needs` | levels; **new**: overrun beyond the felt maximum, opt-in per need (`carry`, default `off`) | no needs (as today) |
| `health` | health conditions, grades, faculties; onset and progression; disclosure | needs have no consequence (as today) |
| `mortality` | the `died` fact, cause and instant; the `Deceased` component; the age hazard; asks the kernel to end the Person | a terminal grade holds as "out of play" (§5.4); nobody dies |
| `affect` | appraisal entries, mood, mood words | nobody has a mood (as today) |

**Why `mortality` is its own pack, not a `health` parameter off by default.** (1) Death has causes outside health
(an accident pack, violence, old age as a hazard); one owner of "ended" lets every cause funnel through one fact.
(2) Its dependency on the A-1 kernel effect and every owner's reactions (§5.3) stays in one crate; `health` ships
before A-1. (3) A game omits death by not installing a pack — the composition rule — rather than by a flag whose
default every world must trust. (4) The ruling R-HA-2 ("health states the death as a fact with a cause") holds as: `health`
states the terminal grade fact; `mortality` states `died` **citing that fact as its cause** (INV-15). A world with
`mortality` and no `health` still has age hazard deaths.

**Life stage and age.** Age is owned by `attributes`: `core.birth` (identity, `fixed`) and `core.age-years`
(`derived`) exist today (`entities/person-attributes/attributes/background.yaml`). Proposed: one more derived attribute
`core.life-stage`, `level: [infant, child, adolescent, adult, older-adult]`, bands by age in data (default 0–1, 2–12,
13–17, 18–64, 65+; WHO/UN age conventions *(known text)*). Needs rates, health condition kinds, faculty effects and
mortality hazards are **selected by life stage** in their data. Because life stage changes during play and Interaction
List classes are fixed tags (`MODULE_SPEC.md` §4.2), this needs a selector over a derived attribute — a grammar change
needing its own ARC (Q-HA-7). Until then a person without `core.birth` is an `adult` everywhere, so today's worlds are
unchanged.

## 2. The generic data model (catalogs, `ARC-61`/`ARC-62` style)

All three catalogs are **pack data** in a world's `configure/` (or a System Pack's shipped defaults), decoded with
positioned refusals; ids are qualified `<namespace>.<slug>`. A world adds a kind without code wherever its progression
model is in the closed list below; a new progression model is an `ARC-62` extension catalog entry (code, reviewed).

### 2.1 Need kind (extends the P-2 needs catalog, `person-model.md` §5)

```yaml
needs:
  core.hunger:                     # the two built-in kinds keep today's numbers (byte-identical)
    model: food-energy | unitless  # ARC-370 variant, unchanged
    words: [ok, peckish, hungry, famished]
    carry: off | on                # NEW. on: the level keeps moving past the felt maximum (the overrun)
    overrun_limit: …               # unit of the model: kcal for food-energy, level-hours for unitless
    by_life_stage: { infant: { energy_kcal_per_day: … } }   # needs Q-HA-7; absent = adult values
```

**Overrun.** With `carry: on`, the level continues beyond the point the words saturate, lazily and in integers like
today: for food-energy the reserve `N` is signed, `N ∈ [−overrun_limit, C]`; eating adds to `N` as today (capped at
`C`), so a deficit is repaid by eating, slowly, as in refeeding (research §2.1). The words stay `famished` while `N ≤ 0`.
For a unitless need the overrun is the level above 1 000 in level-hours. `needs` remains the **single owner of energy
balance** (`ARC-370` rejected a second store); it publishes `overrun(world, person, need, t)` and discloses it to the
holder only. Decay still writes no fact and starts no Process.

### 2.2 Health condition kind (owned by `health`)

| Field | Meaning |
| --- | --- |
| `id`, `label`, `life_stages` | which persons can have it |
| `onset` | one of: `overrun { need, from }` (a need's overrun ≥ amount); `fact { type, role, chance‰ }` (another pack's fact, e.g. `family.conceived`, an injury); `incidence { per_year‰ by life stage }` (background, seeded); `condition { kind, grade }` (complication) |
| `progression` | closed list: **`tracks`** (severity is a pure function of a published quantity, e.g. overrun → severity; recovers when it falls); **`course`** (RimWorld-style race: severity rises at `r`, resolution at `i`, each modulated by declared factors `rest`, `care`, `nourished`, life stage; ends `recovered` when resolution reaches 1 000 first, at the terminal grade otherwise); **`fixed`** (grade set by facts only: chronic, permanent) |
| `grades` | ordered `{ id, from‰, words, perceived_as, visibility, faculties: { mobility: ‰, … }, advice: rest | care | eat | none, terminal: bool }` |
| `visibility` | per grade, the `ARC-120` vocabulary: `perceivable` (others see `perceived_as`), `learnable`, `private`, `hidden` |

**Severity** is an integer 0 … 1 000, lazy: a pure function of stored state, the published quantity and world time.
**Grades** are thresholds on severity. **Faculties** are a closed, `health`-declared vocabulary of per-mille factors:
`mobility`, `work`, `manipulation`, `speech`, `awareness` (1 000 = unimpaired; combined across a person's conditions by
product, floored at 0). The vocabulary is health's; what a faculty *means* is each owner's (§4).

**Built-in kinds shipped as data (defaults: simulation profile, §8):**

| Kind | Onset | Progression | Grades (severity ‰) and faculties |
| --- | --- | --- | --- |
| `health.malnutrition` | overrun of `core.hunger` | `tracks`: severity = body-mass lost ÷ mass lost at the survival floor; mass lost = overrun kcal ÷ 3 800 kcal/kg (research §2.1 calibration); floor BMI 12.5; reads `core.mass`, `core.stature` (genesis values) | `underfed` from 1 (≈ the first day of overrun; mobility 1 000), `thin` at BMI 17 (WHO mild; work 900), `wasted` at BMI 16 (WHO severe threshold; mobility 700, work 500), `critical` at BMI 13.5 (mobility 300, work 0, awareness 600, advice care), `terminal` at BMI 12.5 (all 0; `terminal: true`). Reference adult (70 kg, 1.75 m, 2 000 kcal/day drain): `thin` ≈ day 34, `wasted` ≈ day 40, `critical` ≈ day 54, `terminal` ≈ day 60 of total fast |
| `health.sleep-deprivation` | overrun of `core.tiredness` (hours awake at `exhausted`) | `tracks` | `impaired` at 8 h beyond (≈ 24 h awake at the default +60/h from a rested 35; Dawson & Reid: work 700, awareness 800), `severe` at 32 h beyond (≈ 48 h awake; work 300, mobility 700); **no terminal grade** (research §2.3); involuntary sleep is `sleep`'s reaction (§4) |
| `health.common-illness` | `incidence` 2 500 ‰/year adult (≈ 2.5 colds) | `course`: ~7-day resolution, low severity cap | `unwell` (work 800); no terminal grade |
| `health.influenza` | `incidence` 80 ‰/year | `course`, rest and care slow `r` | `unwell`, `bedridden` (mobility 200, work 0, advice rest), terminal only for `older-adult`/`infant` by life-stage data |

### 2.3 Appraisal kind (owned by `affect`)

| Field | Meaning |
| --- | --- |
| `id`, `label`, `life_stages` | |
| `cause` | **event**: `fact { type, role: actor | target | witness | related, filter }`; **situational**: `while { need word ≥ …, health grade ≥ …, condition of a related person … }` |
| `valence`, `arousal` | signed per-mille deltas on core affect (Russell 1980) |
| `duration`, `fade` | event appraisals only: lasts `duration`, `fade: step | linear` (hedonic adaptation as data) |
| `stack_limit`, `stack_factor‰` | RimWorld's discount for repeats |
| `weight_by` | for `related`: a declared product over the Relation's dimensions (`familiarity`, `regard`) and kin terms, each a curve (`social-framework.md` §5) |
| `modulated_by` | attribute curves, e.g. `core.neuroticism` scales negative valence (Dwarf Fortress lesson, research §1.4) |

Examples (authored magnitudes; signs from research §2.5): `affect.bereaved` — cause `mortality.died`, role `related`,
valence −600 × weight(familiarity, regard, kin), duration 60 world days, linear fade, stack limit 5 × 750 ‰ (Lucas 2003:
large and slow; Bonanno 2004: most recover); `affect.new-child-in-family` — cause a family pack's `born`, `related`,
+400 × weight, 30 days; `affect.hungry` — situational, `core.hunger` word ≥ `hungry`; `affect.unwell` — situational,
any own condition grade ≥ declared; `affect.kind-words` / `affect.snubbed` — `relationships`' accepted / declined
invitation; `affect.good-company` — `group-activity-ended` (DRM: socialising high), `affect.long-shift` — `employment`'s
shift end (DRM: working low).

### 2.4 Facts versus lazy values (decided, for determinism and log volume)

| Thing | Representation | Why |
| --- | --- | --- |
| need level, overrun | lazy, no fact (as `ARC-284`) | changes every instant |
| condition severity | lazy | same |
| **condition onset, grade change, end** | **facts**: `condition-began { person, kind, cause, grade }`, `condition-graded { person, kind, from, to }`, `condition-ended { person, kind, outcome: recovered \| terminal }` | other owners react (employment, movement, mortality, affect); biography; at most a few per episode |
| a grade crossing driven by time alone | a deferred emission at the **predicted instant** (`WorldView::defer`) carrying a generation number; any fact that changes the prediction (a meal, a sleep, care) re-predicts; a stale emission writes nothing | INV-15: a time-only change is still a fact with a cause (the pack's own scheduled fact); exact, integer, replayable |
| background incidence | the next onset instant per person and kind is a seeded draw (world seed, person, kind, episode index), stored, never a per-tick roll | deterministic, O(1) per episode |
| **appraisal gained** | **no new fact**: `affect` reacts to the cause fact and stores an entry `{ kind, cause: EventId, at }` in its component | the cause fact is already in the log; a second fact per appraisal would multiply the log by the appraisal count; the entry cites the fact (INV-15) |
| appraisal expiry, mood, mood word | lazy; expired entries dropped at the next fold; no fact | expiry is a pure function of time |
| death | fact `died { person, cause: EventId, at }` + kernel effect | a lifecycle change everyone reacts to |

Volume estimate: a person starving to death writes 5 grade facts and 1 death fact over ~60 days; appraisals write 0.

## 3. Consequences, each through its owner

### 3.1 Reduced faculties

`health` publishes `faculty(world, person, faculty, t)` and discloses it to the holder. **Each owner declares, in its
own Interaction List section, what a faculty does to it** (as a Provision's effect is declared by its owner,
`social-framework.md` §6.2):

- `movement`: the speed bound scales by `mobility` (walking 1.34 m/s × ‰); at 0 `walk-to` is refused `TooWeak`-class
  rejection (`unable`).
- `employment`: `start-shift` is refused below a declared `work` floor; the shift Commitment records an **excused**
  absence citing the condition fact instead of `late-for-shift`.
- `conversation`: `speech` 0 refuses `talk`.
- `sleep`: reacts to `health.sleep-deprivation` grade `severe` with an involuntary `fell-asleep` (the coupling
  `ARC-284` deferred, now through a fact, not a read of `needs`).
- Every owner: an `awareness` of 0 (the `critical`/`terminal` grades) leaves the person no affordance except those the
  owner declares available (none by default): **out of play**.

### 3.2 Seeking care

A grade's `advice` (`eat`, `rest`, `care`) is disclosed with the words. Seeking care is a Controller decision (§4) over
places with a declared role tag (`care`; `CORE_CONCEPTS` §6.6). `course` progression reads `care` and `rest` factors from
facts of the packs that own them (a future `care` pack's `tended`; `sleep`'s asleep state); no care pack is designed here.

### 3.3 Others perceiving it (`ARC-173`, `ARC-120` visibility)

A grade's `perceived_as` words ("looks gaunt", "coughing", "lying still") are disclosed to observers who perceive the
holder, only for `perceivable` grades. Mood is disclosed the same way: `affect` declares the mood word `perceivable` with
a coarse `perceived_as` ("seems upset"), the value itself `private`. Clients draw a limp, a sickbed or a slumped posture
only from such a disclosure (`ARC-173`); no client infers illness from speed.

### 3.4 Life stage

Needs rates, condition kinds, grade thresholds and faculty effects are selected by `core.life-stage` (§1.2). An infant's
`work` faculty and needs come from data, not from adult values with a factor in code.

### 3.5 Death: §5.

### 3.6 Hooks for pregnancy and childbirth (a later family pack owns the Process)

`health` exposes, with no family-specific code: (1) **onset from another pack's fact** (`fact { type: family.conceived }`)
with a `course` or `fixed` progression keyed to that Process's own facts; (2) **faculty effects by grade** (late pregnancy:
mobility 800, work by data); (3) **complications** as `onset: condition { kind, grade }` and a terminal grade a world may
enable (maternal mortality is life-stage and world data); (4) `condition-ended { outcome }` that the family pack reads.

## 4. How controllers read these

- **Inert when absent** (`ARC-286` 1): every new band and consideration takes no draw when `health`/`affect` disclose
  nothing; worlds without the packs decide as before.
- **`rule` precedence** becomes: asleep → **out of play** (no request) → **advice `eat` and food reachable** (the N-i
  errand) → due commute **unless the employer excuses** → eat held food → fetch → **advice `rest`/`care`** (go home / to a
  `care` place, policy data) → social. Mood enters `rule` only as policy data on the social band (e.g. initiation chance
  per mood word).
- **`motivated`:** (a) conditions: a consideration `able` per option = the faculty the option needs (a walk needs
  `mobility`), and `unwell` raising rest, home and care options; (b) **mood is a multiplier consideration, not a need**:
  a curve over valence on social and leisure options. It is not a need because nothing "restores" mood directly, and
  `affect`'s situational appraisals already reflect needs; treating it as a need would count hunger twice. Prepotency
  stays a Controller parameter (`person-model.md` §5).
- **LM seats:** words, never numbers, within the byte budget: "I am famished; I feel weak from hunger (wasted); I am in
  low spirits." The `feeling` trigger (`ARC-286` note Q-Ne-1) fires on a change of need word, **grade**, or mood word —
  never on a severity number — so consult volume is bounded (MA-3, §10).
- **Mood ↔ relationships:** relationship facts cause appraisals (§2.3). The reverse — mood at the moment of an exchange
  modulating the `regard` delta — is a `relationships` parameter reading `affect`'s published mood, declared by that owner,
  later (Q-HA-9). Mood never writes `regard`.
- **Mental breaks** (RimWorld, CK3) are not a pack rule: a breakdown is a decision. A Controller may weight disruptive
  options by mood; a pack makes a break a fact only when a mechanism needs one.

## 5. Death (R-HA-2) and the A-1 dependency

### 5.1 The path

```text
health: condition-graded { kind, to: terminal }  ──►  mortality reacts: died { person, cause: <that EventId>, at }
  (or mortality's own age hazard, or another pack's lethal fact)          │
                                                                          ▼
                     A1-E1: kernel ends the Person (lifecycle terminal, identity and history kept)
                                                                          │
                     A1-E2: domain-neutral notice to every owner ─────────┴──► each owner states its own facts (§5.3)
```

**Age hazard** (mortality's own, simulation profile): a per-person seeded draw of the year of death from a life table
as data (research §2.6); stored as one instant at genesis/entry; a `died { cause: age-hazard }` at that instant if the
person is alive. Off by default; Q-HA-10.

### 5.2 What this design needs from A-1 (expected interface; the sibling review decides the shapes)

| ID | Need | Reason |
| --- | --- | --- |
| A1-E1 | A **System-reachable** effect to end a Person, citing a cause EventId. Today only the host can (`World::destroy_entity`, `kernel/src/world.rs:602`; `WorldView` has no lifecycle call — verified at `b2d2323f1`) | `mortality` must end a person mid-run |
| A1-E2 | "Ended" keeps the **identity, the entity record and every component readable** (INV-11; `destroy_entity` already keeps the record and returns edges rather than dropping them) and is terminal; whether it is `Destroyed` or a new state (e.g. `Ended`) is A-1's choice | biography, memory and replay must still name the dead |
| A1-E3 | After the end: the kernel answers any intent **by** the ended Person `ActionUnavailable`-class with a typed reason, and its seat's Observation stream ends with a final notice | INV-10; a Controller must learn it, not hang |
| A1-E4 | A **domain-neutral notice** to all owners (e.g. `entity-ended { entity, cause }` stated by the kernel, or edges returned to their declaring Systems as today) so `employment` need not depend on `mortality`'s types | change amplification (`CLAUDE.md` §4 rule 5): emigration must reuse it |
| A1-E5 | Ordering: every owner's reaction to the notice reduces in the same instant, before any later intent | no shift started by a dead worker |

### 5.3 What every other owner does on a death (each in its own pack, by its own facts)

| Owner | Reaction |
| --- | --- |
| `relationships` | the dead person's edges stop decaying and close with `dissolved { cause: died }` (values kept in history); others' `knows` toward the dead is closed, not deleted; memory of the dead remains subjective (INV-4) |
| `employment` | `employed-by` dissolved; the open shift Commitment ends `ended by exit` (a new ending, distinct from default); the employer Organization's vacancy is a fact |
| `inventory`, `economy` | **estate**: holdings and money stay with the dead as holder, **frozen** (no transfer admitted) until an inheritance owner (later family / estate pack, TC-8) moves them by its own facts; Q-HA-11 |
| `schedule`, Commitments | agenda ended; every Commitment where the dead is debtor or creditor ends `ended by exit`; accepted invitations withdrawn (`group-activity`) |
| governance (GOV-a) | Offices held are vacated; ballots not cast |
| seat / Controller | the seat is released (INV-1: the Person is not the Controller); an LM seat stops consulting; a human player's client shows an ended state (game: spectate or new character — a client/product choice, R-HA-4) |
| memory home | frozen and archived, never deleted; the biography gains its last chapter (`CORE_CONCEPTS` §5.4) |
| `presence`, `bodies` | the body **stays where it was**, as the ended Person entity with its last location, `perceivable` as "lying still" through `mortality`'s disclosure (ARC-173), until a later deathcare owner moves it; Q-HA-12 |
| `notices`, perception | people present perceive `died` by its audience (place); others learn by speech/Assertion; an optional death notice is content |
| `affect` | `affect.bereaved` for each related person, weighted by the relation (§2.3) |
| `needs`, `health`, `affect` | their state of the dead stays as history; lazy reads stop at the death instant |

### 5.4 Before A-1 lands (interim stage, not an alternative)

`health` alone (stages H-1 … H-3) holds a terminal grade as **out of play**: every faculty 0, the person lies where they
are, owners admit no act by them, the grade is `perceivable` ("unconscious"), and the Person is never deleted. Eating is
not possible at awareness 0, so a terminal grade does not recover by itself. A world with `mortality` before A-1 is
refused at load by name (`mortality-needs-entity-end`), so no half-death ships.

## 6. Affect in detail

- **Mood** = `(valence, arousal)` in −1 000 … 1 000. **Target** = personal baseline + Σ active appraisals, each faded and
  stack-discounted. **Baseline** = declared curves over `core.extraversion` and `core.neuroticism` (Costa & McCrae 1980;
  set-point literature, research §2.5), default 0 when absent. MVP: mood = target (no lag). Approach-to-target at
  bounded rates (RimWorld +12/−8 per hour; ALMA; DynAffect attractor strength) is a later `ARC-62` progression entry,
  closed-form between folds.
- **Words:** owner-owned bands over valence (`miserable`, `low`, `fine`, `content`, `cheerful`) and a "dominant
  appraisal" phrase (Sims 4's highest-sum emotion) for prompts and HUDs.
- **Component:** at most `Σ stack_limit` entries per person, bounded by data; expired entries dropped at each fold.
- **Vicarious appraisals** (bereavement, birth joy, a friend's illness): `role: related`, weighted by the Relation's
  dimensions (familiarity, regard) and kin terms when a kinship pack exists — the OCC fortunes-of-others branch.

## 7. Beyond the games, and what is deliberately not modelled

**More than the games:** per person, not per coverage field (Cities: Skylines); every grade change and death is a fact
citing its cause, every appraisal entry cites an EventId, so "why is Alice low / ill / dead" is answerable from the log
(INV-15); runs replay byte-for-byte (no hidden per-pawn random rates, unlike RimWorld; draws are seeded and stored);
physiological units (kcal, kg, BMI, hours awake) with cited calibration; life-stage-specific data; disclosure by
perception (others see "looks gaunt", not a number); Controller-independent (rule, motivated, LM, MCP, human read the
same disclosure, INV-1); every number is data a world overrides.

**Not modelled:** anatomy and body parts, wounds and pain (RimWorld hediffs); contagion between persons (a later
`infection` pack over co-presence facts); pharmacology and treatment quality beyond a `care` factor; psychiatric
diagnoses; discrete emotion categories as state (only derived words); hormones, metabolism adaptation (absorbed in the
calibration, research §2.1); mass change written back to `core.mass` (Q-HA-8); suicide, violence, accidents (other
packs may state a lethal fact later); psychological validity of any default (S-3).

## 8. Dual use: two profiles of the same packs (R-HA-4, `ARC-378`)

| Parameter | Simulation (physiological) | Game (gentle, no death) |
| --- | --- | --- |
| packs installed | `needs` (carry on), `health`, `mortality`, `affect` | `needs` (carry on), `health`, `affect`; **no `mortality`** |
| malnutrition grades | BMI-calibrated (§2.2), terminal at BMI 12.5 | same kinds; overrun scaled ×0.1 (consequences in days, not weeks); top grade `weak` (mobility 600, work 0), no terminal grade; recovers on eating |
| sleep deprivation | as §2.2 | same, involuntary sleep on |
| illness | incidence from research §2.4 | lower incidence, `course` always resolves |
| age hazard | life table | off |
| affect | as §6 | same kinds, shorter durations |

Both are data files over identical rules; no rule forks. A player sees an NPC "looks unwell" and later recovered; a
researcher exports grades, deaths and mood as outcome variables (RU-3 ODD export).

## 9. Staged plan (small PRs)

| Stage | Content | Needs | Size |
| --- | --- | --- | --- |
| **H-0** | this design; operator rulings; one ARC; CORE_CONCEPTS terms (health condition, grade, faculty, overrun, life stage, appraisal, mood) via the Q-22 documentation PR | — | doc |
| **H-1** — the smallest "starvation has consequences" | `needs`: `carry` for food-energy hunger (default off, byte-identical) + published `overrun`; new `health` pack: catalog decoder, `health.malnutrition` only (`tracks`), grade facts with predicted-instant deferral, holder disclosure (words + faculties), `movement` honours `mobility`. No death, no other consumer | N-i merged (people seek food first) | 2 PRs (needs; health) |
| H-2 | consumers: `employment` excused absence; `rule`/`motivated` bands and considerations; LM words and `feeling` trigger; HUD rows in 2D/3D; `perceivable` grades to observers | H-1 | 2–3 PRs |
| H-3 | `course` progression and seeded incidence (`common-illness`, `influenza`); `sleep-deprivation` + `sleep`'s involuntary sleep; `core.life-stage` attribute and the derived-attribute selector (ARC); out-of-play terminal grade (§5.4) | H-2; Q-HA-7 | 3 PRs |
| A-1 | kernel review (sibling lane): A1-E1 … E5 | — | review + PRs |
| M-1 | `mortality`: `died`, `Deceased`, A1-E1 call; every owner's reaction (§5.3) in its own small PR | A-1, H-3 | 1 + ~6 PRs |
| M-2 | age hazard from a life table | M-1 | 1 PR |
| AF-1 | `affect`: appraisal catalog, situational and event appraisals, mood and words, holder and perceived disclosure | H-2 (for `unwell`); independent of M-1 | 2 PRs |
| AF-2 | controllers read mood (`motivated` multiplier, `rule` policy data, LM words); bereavement after M-1 | AF-1 | 1–2 PRs |

**H-1 acceptance sketch:** AC-HA-1 a world installing none of the new packs or `carry` is byte-identical (goldens);
AC-HA-2 a test world without food: a resident's malnutrition grades cross at the predicted world instants, kill/resume
and replay reproduce every fact; AC-HA-3 eating moves the next grade instant later and refeeding recovers grades in
order; AC-HA-4 a `wasted` resident walks slower (movement), proven on a second world with no code change.

## 10. Interaction with work in flight

- **N-i (food errand, frozen):** lands first. With people walking to food, Market Town should rarely reach overrun;
  H-1's starvation evidence comes from a test world without food. Health adds `advice: eat` to the same band.
- **MA-3 (world-day budgets):** new `feeling` triggers (grade, mood word) add consults; they fire on word changes only and
  count against the per-world-day budget; AF-2 measures consults per seat per day before and after.
- **Governance (GOV-a):** `health` and `affect` declare their parameters `while:`-capable (Q-17), so a Provision (free
  clinic, rationing) changes care factors or incidence without code; Offices are vacated on death (§5.3).
- **Goldens:** any world that adopts `carry`/`health`/`affect` re-records its goldens and #670's checklist numbers in the
  adopting content PR; framework PRs keep every existing world byte-identical.
- **P-2 needs catalog:** `carry`/`overrun` become catalog fields; H-1 implements them only for hunger and does not block
  P-2's generic form.

## 11. Open questions for the operator

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-HA-1 | `mortality` as its own pack (health states the terminal grade; mortality states `died` citing it) rather than a `health` flag? | **Yes** (§1.2). |
| Q-HA-2 | The starvation deficit lives in `needs` as a signed reserve (overrun, opt-in `carry`), not in `health`? | **Yes**: one owner of energy balance (`ARC-370`). |
| Q-HA-3 | Pack defaults are the simulation (physiological) profile; the playable Market Town adopts the game profile until M-1? | **Yes.** Two data profiles, one rule set. |
| Q-HA-4 | Severity lazy, grade changes as facts, time-driven crossings by predicted-instant deferral? | **Yes** (§2.4). |
| Q-HA-5 | Appraisals as component entries citing their cause, with no fact of their own? | **Yes**: log volume; the cause is already a fact. |
| Q-HA-6 | Mood as a `motivated` multiplier, not a need? | **Yes** (§4). |
| Q-HA-7 | `core.life-stage` as a derived core attribute, and an Interaction List selector over derived attributes (ARC)? | **Yes**, in H-3; adults-only until then. |
| Q-HA-8 | Write mass loss back to `core.mass` (a view of `needs`' reserve)? | **Later**; H-1 reads genesis mass. |
| Q-HA-9 | Mood modulating `regard` deltas? | **Later**, as a `relationships` parameter; never a write by `affect`. |
| Q-HA-10 | Age hazard deaths in M-2, off by default? | **Yes**. |
| Q-HA-11 | Estates frozen with the dead until an inheritance owner exists? | **Yes**: no silent transfer. |
| Q-HA-12 | The body stays as the ended Person at its place until a deathcare owner exists (game may hide it by data)? | **Yes**. |
| Q-HA-13 | A1-E4 as a kernel-stated domain-neutral `entity-ended` notice (input to the A-1 review)? | **Yes**: emigration reuses it. |
| Q-HA-14 | Order: H-1 right after N-i, in parallel with GOV-a (disjoint packs)? | **Yes**. |
| Q-HA-15 | Terms: *health condition* (never bare "condition": ADICO Condition and `while: <condition>` exist), *grade*, *faculty* (not "capacity": `capacity_kcal`; not "capability": an attribute group), *overrun*, *life stage*, *appraisal*, *mood*? | **Yes**. |
