# Health, mortality and affect: consequences of unmet needs, conditions, death, mood

**Lifecycle:** `DRAFT` r3 (2026-12-06) for the direction; specification-level, authorizes no code. **H-1 is `DESIGN
FROZEN 2026-12-06`** ([`pr-h1-malnutrition.md`](pr-h1-malnutrition.md); ARC-382). Ruled with that freeze (operator,
2026-12-06 evening, "我觉得这些可以都按建议", relayed by the coordinator): Q-HA-1, Q-HA-11, Q-HA-12, Q-HA-16, Q-HA-18 as
recommended. The other §11 questions remain open.
**Audit base:** `origin/main @ b2d2323f1`. Branch `docs/plan-health-mood`.
**Revisions:** r1 (7312bbea) first draft. r2: red-team review `_reviews/688-20261206.md` ("freezable after fixes;
direction YES, H-1 YES") — H1 crate cycle (§1.3), H2 grade crossings by a Process (§2.4), H3 death path aligned with
A-1 #687 option (a) (§5), M1 byte identity verified (§2.1), M2 appraisal rule (§2.4), M3 `while:` instead of a second
grammar (§1.2, Q-HA-7), M4 AC moved (§9), calibration caution (§2.2). r3: review `_reviews/688-20261206-b.md`
("H-1 freezable after C1–C3") and the coordinator's decisions — no SDK marker: ordinary parameters, needs version
bump, one re-record (§2.1, AC-HA-1, Q-HA-16); no registration-order coupling (§1.3); per-person mass and stature in H-1
(§2.2); H-1 as two PRs with a goldens merge order (`pr-h1-malnutrition.md` §5).
**Research:** [`health-affect-research.md`](health-affect-research.md) (games §1, physiology and affect science §2).
**Parents:** [`social-framework.md`](social-framework.md) (branch `docs/plan-social-framework`, AGREED r2: six axes,
inner-state kind (iii) "fast states: needs, affect", TC-8 deferred to A-1); [`person-model.md`](person-model.md) (P-2
needs catalog; Q-PM-8 "affect: wait" — **overridden**, R-HA-1); [`memory-architecture.md`](memory-architecture.md);
`theory-coverage.md` TC-8 (branch `docs/plan-theory-coverage`).
**Binding:** INV-4, INV-7, INV-10–INV-15; `ARC-28`, `ARC-61`/`ARC-63`, `ARC-62`, `ARC-86`, `ARC-88` (types-only fact
crate), `ARC-120`–`ARC-126`, `ARC-173`, `ARC-284`/`ARC-286`/`ARC-370`/`ARC-375`, `ARC-378`.
**Depends on (explicit):** A-1, PR #687 (`a1-person-entry-exit.md`, branch `docs/plan-a1-person-entry-exit`; option (a)
approved by the operator 2026-12-06; ARC-381 reserved). §5 uses its interface as designed there.

## 0. Operator rulings recorded (2026-12-06, translated)

| ID | Ruling | Effect here |
| --- | --- | --- |
| R-HA-1 | "There has to be a health system … they'd have starved to death long ago. And mood … ours needs to be more complex than theirs." | `health` and `affect` designed now; Q-PM-8 ("wait") overridden |
| R-HA-2 | "Of course there must be death; otherwise the simulation is unrealistic." | death is **in scope**: full path in §5; the pre-A-1 "out of play" grade is an interim stage, not an alternative |
| R-HA-3 | "People must also be able to have children." | needs and health conditions are declared over a **life stage**; pregnancy hooks (§3.6); birth/joy appraisals (§2.3); birth itself is A-1 (A1-c) + a later family pack |
| R-HA-4 | "These are social-simulation requirements; the game can have no death and no birth." | each layer opt-in by composition (§1.2); two profiles of the same packs (§8); worlds that do not opt in behave identically (AC-HA-1) |
| (A-1) | Option (a) of #687 approved: lifecycle marks on the causing System's fact, `observing_lifecycle` hook | §5 rewritten to it in r2 |
| (coord.) | Remains: A-1 wins — the retired Person leaves presence; perceivable remains are a later deathcare pack's entity | §5.3, Q-HA-12 (changed since the operator saw r1) |

## 1. Placement and ownership

### 1.1 In the six axes (`social-framework.md` §2)

| Concept | Axis | Kind | World-truth owner | Subjective counterpart |
| --- | --- | --- | --- | --- |
| need level, **overrun** (§2.1) | State | (iii) fast state | `needs` | felt words |
| **health condition**, its **grade**, **faculties** | State | (iii) fast state, discrete grades | `health` | felt words; others' perceived words |
| death (the Person **retired**, A-1) | Change (entry/exit, TC-8) | lifecycle mark on `died` | `mortality` | bereavement appraisals, memory |
| **mood** (valence, arousal), **appraisals** | State | (iii) fast state | `affect` | felt words |
| age, **life stage** | Who (identity) | derived from `core.birth` | `attributes` | — |

"affect" means a Person's mood only (`social-framework.md` §5: liking between persons is `regard`, owned by
`relationships`). Commitments, Provisions and Stances are untouched: health holds no obligation, an illness is not a
Stance, and a Provision changes health parameters only through `health`'s own `while:` entries (§10).

### 1.2 Four packs, each opt-in (R-HA-4, `ARC-378`)

| Pack | Owns | Off means |
| --- | --- | --- |
| `needs` | levels; **new**: overrun beyond the felt maximum, opt-in per need (`carry`, default off) | no needs (as today) |
| `health` | health conditions, grades, faculties; onset and progression; disclosure | needs have no consequence (as today) |
| `mortality` | the `died` fact (with A-1's retire mark), cause and instant; the age hazard | a terminal grade holds as "out of play" (§5.4); nobody dies |
| `affect` | appraisal entries, mood, mood words | nobody has a mood (as today) |

**Why `mortality` is its own pack, not a `health` flag.** (1) Death has causes outside health (old age as a hazard,
later accidents); one retirer (`retiring({Person})`, #687 §4) funnels them into one fact. (2) A-1's static composition
check refuses any world enabling a retirer whose Systems lack a lifecycle stance (#687 §10); that burden belongs to
the pack that retires, so `health` ships before A-1. (3) A game omits death by not installing a pack. (4) R-HA-2
("health states the death as a fact with a cause") holds as: `health` states the terminal-grade fact; `mortality`
states `died` **citing it** (INV-15).

**Life stage and age.** Age is owned by `attributes`: `core.birth` (identity, `fixed`) and `core.age-years`
(`derived`) exist (`entities/person-attributes/attributes/background.yaml`). Proposed: one derived attribute
`core.life-stage`, `level: [infant, child, adolescent, adult, older-adult]`, bands by age in data (default 0–1, 2–12,
13–17, 18–64, 65+). **No second grammar** (r2, M3): packs select life-stage values with GOV-a's Interaction List
`while: <condition>` (social-framework Q-17), and `attributes` answers the condition `life-stage.<value>` per Person
(as #687 §6.2 also assumes). Read at the act's instant; replay reads the same birth fact and clock. Until `attributes`
answers it, a person is `adult` everywhere, so today's worlds are unchanged.

### 1.3 Crate graph (r2, H1: no cycle)

Today: `needs → sleep, inventory, presence` (types; `systems/needs/Cargo.toml`); `consumption → needs` (`portions`,
ARC-375). Health's facts and the faculty vocabulary live in a **dependency-free types-only crate**, as `happenings`'
types are linked by `economy` (ARC-88). Consumers **reduce `condition-graded` into their own state** (each fact carries
the person's resulting faculty values) and never call a health function.

```text
mineworld-health-facts   (contracts, serde only: event payloads, FacultyId, GradeId, codec)
        ▲        ▲          ▲            ▲             ▲
        │        │          │            │             │
     health   movement   employment   conversation   sleep      (consumers: H-2/H-3, each its own PR)
        │
        ├──► needs  (types + the pure published `overrun_at(component, parameters, t)`)
        │      └──► sleep, inventory, presence      (unchanged)
        └──► inventory (types: items-consumed, portion-used), attributes (types: core.mass, core.stature handles)

mortality ──► health-facts, kernel (A-1 retire)        affect ──► health-facts, relationships/… fact types
```

`sleep → health-facts` and `needs → sleep` and `health → needs` form no cycle because `health-facts` depends on
nothing in `systems/`. `health` reads needs' `Needs` component (readable broadly, `CORE_CONCEPTS` §3.1) and computes
the overrun with needs' own published pure function, so the arithmetic has one author (ARC-370). **No reaction-order
coupling (r3):** `health`'s reaction to `items-consumed` / `portion-used` only reschedules its watch Process to `now`; the
wake fires after the instant's cascade (due work fires before any later dispatch, `ScheduledWorkDue`), reads needs'
folded reserve and re-predicts. The installed-list order of `needs` and `health` carries no meaning.

## 2. The generic data model (catalogs, `ARC-61`/`ARC-62` style)

All three catalogs are **pack data** (level S now; a generic decoder at level C only when a second kind exists —
`CLAUDE.md` §4 rule 11 — so H-1 implements malnutrition's parameters directly and H-3 extracts the catalog).

### 2.1 Need kind (extends the P-2 needs catalog, `person-model.md` §5)

```yaml
parameters:
  - carry: off | on                 # NEW, base only. on: the hunger reserve may go below zero (the overrun)
    overrun_limit_kcal: 200000      # NEW, base only, legal only with carry: on
```

**Overrun.** With `carry: on` (food-energy model), the reserve `N` is signed, `N ∈ [−overrun_limit, C]`; eating adds
to `N` as today (capped at `C`), so a deficit is repaid slowly by eating. The words stay `famished` while `N ≤ 0`;
`available_kcal` stays `max(0, N)`; the holder record gains `overrun_kcal` only when `carry` is on. `needs` remains the
single owner of energy balance (ARC-370). Decay still writes no fact and starts no Process. Unitless hunger and
tiredness overrun (level-hours above 1 000) are the same idea, specified here and implemented with their first consumer
(H-3).

**Byte identity (r3, M1 verified; decided by review b C1 and the coordinator).** `mineworld_sdk::parameters!` derives
`Serialize` for the full parameters struct with every field (`sdk/rust/src/interactions/section.rs:181`), and the
configured genesis fact encodes it (`resolve.rs:22–33`), so new parameters move the genesis bytes of every needs world.
r2's skip-when-default SDK marker was byte-neutral backward but **unsafe forward**: a `carry: on` save read by an older
binary would silently ignore `carry` (no `deny_unknown_fields`, no version change) and resume without the overrun.
**Chosen:** `carry` and `overrun_limit_kcal` are ordinary parameters; `NeedsSystem` and its configured fact go to version
4, so an old binary refuses such a save by version; every needs world's goldens are re-recorded once, with reason lines
(the FE-a / FE-d precedent). The claim "byte-identical for needs worlds" is **withdrawn**: a needs world that does not opt
in behaves identically (facts, values, observations) and its bytes change once, by that re-record. An additive-parameter
SDK form, with its own ARC note, a `deny_unknown_fields` guard and a forward-compatibility test, is a possible later SDK
PR when a second pack needs it (Q-H1-3).

### 2.2 Health condition kind (owned by `health`)

| Field | Meaning |
| --- | --- |
| `id`, `label`, `life_stages` (via `while:`) | which persons can have it |
| `onset` | `overrun { need, from }`; `fact { type, role, chance‰ }` (another pack's fact, e.g. `family.conceived`); `incidence { per_year‰ }` (seeded); `condition { kind, grade }` (complication) |
| `progression` | closed list: **`tracks`** (severity a pure function of a published quantity, e.g. overrun); **`course`** (RimWorld race: severity rises at `r`, resolution at `i`, modulated by declared factors `rest`, `care`, `nourished`; ends `recovered` if resolution reaches 1 000 first, at the terminal grade otherwise); **`fixed`** (grade set by facts only) |
| `grades` | ordered `{ id, from, words, perceived_as, visibility, faculties: { mobility: ‰, … }, advice: rest \| care \| eat \| none, terminal: bool }` |
| `recover_margin` | hysteresis: a grade falls only when the quantity is a margin below its threshold (no flapping between meals) |

**Severity** is an integer 0 … 1 000, lazy. **Grades** are thresholds. **Faculties**: a closed vocabulary in
`mineworld-health-facts` — `mobility`, `work`, `manipulation`, `speech`, `awareness` — per-mille, combined across a
person's health conditions by product; what a faculty *means* is each owner's (§3.1).

**Built-in kinds (simulation profile, §8):**

| Kind | Onset | Progression | Grades and faculties |
| --- | --- | --- | --- |
| `health.malnutrition` | overrun of `core.hunger` ≥ 2 000 kcal (one day's use) | `tracks`: current mass = the person's own `core.mass` (read through ARC-120's view rule; pack-parameter fallback only for a person without one) − overrun ÷ 3 800 kcal/kg (**effective**, research §2.1); BMI (per-mille integers) from the person's `core.stature` | `underfed` (overrun ≥ 2 000 kcal), `thin` BMI < 17 (work 900), `wasted` < 16 (mobility 700, work 500), `critical` < 13.5 (mobility 300, work 0, awareness 600, advice care), `terminal` ≤ 12.5 (all 0). Reference adult (70 kg, 1.75 m, 2 000 kcal/day): thin ≈ day 34, wasted ≈ 40, critical ≈ 54, terminal ≈ 60 of total fast |
| `health.sleep-deprivation` | tiredness overrun | `tracks` | `impaired` at 8 h beyond (≈ 24 h awake at +60/h from a rested 35; work 700, awareness 800), `severe` at 32 h beyond (≈ 48 h awake; work 300, mobility 700); **no terminal grade** (research §2.3) |
| `health.common-illness` | `incidence` 2 500 ‰/year adult | `course`, ~7 days | `unwell` (work 800); no terminal |
| `health.influenza` | `incidence` 80 ‰/year | `course`, rest and care slow `r` | `unwell`, `bedridden` (mobility 200, work 0, advice rest); terminal only for `older-adult`/`infant` by data |

**Calibration caution (r2).** 3 800 kcal/kg is an *effective* constant: it absorbs the missing metabolic adaptation and
lean-tissue loss and the fact that the 2 000 kcal/day drain is a label value, not a fasting expenditure (~1 600 kcal RMR
for the reference). It calibrates time-to-grade under a fixed drain only. It must **not** be reused for refeeding
dynamics or for writing mass back to `core.mass` (Q-HA-8) without recomputing from a model that has adaptation.

### 2.3 Appraisal kind (owned by `affect`)

| Field | Meaning |
| --- | --- |
| `id`, `label`, life stage via `while:` | |
| `cause` | **event**: `fact { type, role: actor \| target \| witness \| related, filter }`; **situational**: `while { need word ≥ …, health grade ≥ …, … }` |
| `valence`, `arousal` | signed per-mille deltas on core affect (Russell 1980) |
| `duration`, `fade` | event appraisals: `step` or `linear` (hedonic adaptation as data) |
| `stack_limit`, `stack_factor‰` | RimWorld's discount for repeats |
| `weight_by` | for `related`: curves over the Relation's dimensions (`familiarity`, `regard`) and kin terms |
| `modulated_by` | attribute curves, e.g. `core.neuroticism` scales negative valence |

Examples (authored magnitudes, signs from research §2.5): `affect.bereaved` — cause `mortality.died`, role `related`,
valence −600 × weight(familiarity, regard, kin), 60 world days, linear fade, stack 5 × 750 ‰; `affect.new-child-in-family`
— a family pack's `born`, `related`, +400 × weight, 30 days; `affect.hungry`, `affect.unwell` — situational;
`affect.kind-words` / `affect.snubbed` — accepted / declined invitations; `affect.good-company` — `group-activity-ended`
(DRM high); `affect.long-shift` — shift end (DRM low).

### 2.4 Facts versus lazy values (decided; r2 H2 and M2)

| Thing | Representation | Why |
| --- | --- | --- |
| need level, overrun | lazy, no fact (ARC-284) | changes every instant |
| health condition severity | lazy | same |
| **onset, grade change, end** | **facts**: `condition-began { person, kind, grade, faculties }`, `condition-graded { person, kind, from, to, faculties }`, `condition-ended { person, kind, outcome: recovered }` (cause = the fact or Process wake) | owners reduce them; biography |
| a grade crossing driven by time alone | **one Process per (person, health condition kind)**, `health-watch`, owned by `health`: expected end = the next predicted crossing; every fact that changes the prediction (a meal, a sleep, care) calls `reschedule_process` (an old wake is ignored, `kernel/src/view.rs:383–405`); `wake` consults state and states the fact only if the crossing is real, then reschedules | the meal (#682) and conversation (#683) pattern; a `Deferral` would fire unconsulted and cannot be cancelled (#687 F-6); persists across restart; exact integer instants |
| background incidence | next onset instant per person and kind is a seeded draw (world seed, person, kind, episode), stored in the watch state | deterministic, no per-tick roll |
| **appraisal gained** | **no fact of its own**: an entry `{ kind, cause: EventId, at }` in `affect`'s component | **rule:** an appraisal entry is a *reduction of an existing fact* by a catalog, as `relationships` reduces `spoke` into `Acquaintances`; INV-11 holds because the cause is in the log, INV-15 because the entry cites it |
| appraisal expiry, mood, mood word | lazy; expired entries dropped at the next fold | a pure function of time |
| death | `died { person, cause }` carrying A-1's retire mark | §5 |

**Log volume.** A person starving to death writes one fact per grade crossed (5 with the default table) and 1 `died`; a recovered episode writes ≤ 2 per grade
crossed, bounded by the hysteresis margin; Process reschedules write no fact. Appraisals write 0.

**Research export (M2).** A fact-log-only export (RU-3) cannot see moods directly. Mood at any instant is derivable by
re-running `affect`'s reducer over the log with the world's catalog (the same code replay runs); `affect` also offers an
export table (per person per world hour: valence, arousal, word, dominant appraisal). A low-volume `mood-word-changed`
fact is reserved for a mechanism that must react to mood (a later question), not for export.

## 3. Consequences, each through its owner

### 3.1 Reduced faculties

Each owner reduces `condition-began/graded/ended` into its own state and declares, in its own Interaction List section,
what a faculty does to it (as a Provision's effect is declared by its owner, `social-framework.md` §6.2):

- `movement`: the speed bound scales by `mobility` (1.34 m/s × ‰); at 0 `walk-to` is refused (`unable`).
- `employment`: `start-shift` refused below a declared `work` floor; the shift Commitment records an **excused**
  absence citing the grade fact instead of `late-for-shift`.
- `conversation`: `speech` 0 refuses `talk`.
- `sleep`: ~~`health.sleep-deprivation` grade `severe` → an involuntary `fell-asleep`~~ **Amended by PS-1 (Q-PS-1,
  ARC-395):** involuntary sleep is homeostatic, not a health condition: `needs` states `overcome-by-sleep`
  (`mineworld-needs-facts`) at the overcome limit and `sleep` reacts. `health.sleep-deprivation` keeps the capability
  consequences (grades, faculties) only. In PS-4, `sleep` contributes `awareness 0` while a person is overcome-asleep.
- Every owner: `awareness` 0 (critical/terminal) admits no act: **out of play**.

### 3.2 Seeking care

A grade's `advice` (`eat`, `rest`, `care`) is disclosed with the words. Seeking care is a Controller decision (§4) over
places with a declared role tag (`care`). `course` progression reads `rest` and `care` from their owners' facts (a future
`care` pack's `tended`; `sleep`'s asleep state).

### 3.3 Others perceiving it (`ARC-173`, `ARC-120` visibility)

A grade's `perceived_as` words ("looks gaunt", "coughing") are disclosed to observers who perceive the holder, only for
`perceivable` grades. `affect` declares the mood word `perceivable` with coarse `perceived_as` ("seems upset"), the
value `private`. Clients draw a limp or a sickbed only from such a disclosure; no client infers illness from speed.

### 3.4 Life stage

Needs rates, health condition kinds, thresholds and faculty effects are selected by life stage through `while:` (§1.2).

### 3.5 Death: §5.

### 3.6 Hooks for pregnancy and childbirth (a later family pack owns the Process)

`health` exposes: (1) onset from another pack's fact (`fact { type: family.conceived }`) with `course` or `fixed`
progression keyed to that Process's facts; (2) faculty effects by grade (late pregnancy: mobility 800); (3)
complications as `onset: condition { kind, grade }` with an optional terminal grade (maternal mortality is data); (4)
`condition-ended { outcome }` that the family pack reads through `health-facts`.

## 4. How controllers read these

- **Inert when absent** (ARC-286 1).
- **`rule` precedence:** asleep → out of play (no request) → advice `eat` and food reachable (the N-i errand) → due
  commute unless excused → eat held food → fetch → advice `rest`/`care` (go home / to a `care` place, policy data) →
  social. Mood enters `rule` only as policy data on the social band.
- **`motivated`:** a consideration `able` per option = the faculty it needs; `unwell` raises rest, home and care options;
  **mood is a multiplier consideration, not a need** (nothing restores mood directly, and situational appraisals already
  reflect needs: a need would count hunger twice). Prepotency stays a Controller parameter.
- **LM seats:** words only ("I feel weak from hunger (wasted); I am in low spirits"). The `feeling` trigger fires on a
  change of need word, grade or mood word only, so consults stay bounded (MA-3).
- **Mood ↔ relationships:** relationship facts cause appraisals; mood modulating `regard` deltas is a later
  `relationships` parameter (Q-HA-9). `affect` never writes `regard`.
- **Mental breaks** are decisions, not a pack rule.

## 5. Death (R-HA-2) on A-1's option (a) (#687)

### 5.1 The path

```text
health: condition-graded { malnutrition, to: terminal }   (or mortality's age hazard)
   └─► mortality (declares retiring({Person})) reacts: WorldView::retire(person); states
       died { person, cause: <EventId> } carrying the Retired mark            [#687 §4 items 1–5]
          └─► kernel calls System::lifecycle on every System declaring observing_lifecycle(Person),
              in registration order, same generation; each states its own facts caused by `died`
          └─► dispatch answers later intents by the Person Rejected(actor-not-active)   [#687 J-2]
          └─► server closes the seat: ClosingReason::PersonRetired (A1-b1)
```

There is **no kernel-stated `entity-ended` fact** (#687 J-1): the mark rides on `died`; a pack that wants a subscribable
fact subscribes to `died`. `health` itself declares `observing_lifecycle(Person)`: it ends the person's `health-watch`
Processes; its components stay as history.

**Age hazard** (M-2, off by default): a seeded year of death from a life table as data, stored at genesis or entry,
`died { cause: age-hazard }` at that instant if the person is active. The death fires as a **wake of a `mortality`
Process** whose expected end is that instant (consulted, so a person already retired gets nothing), **never a Deferral**
(#687 L-10: a Deferral fires unconsulted and cannot be cancelled).

### 5.2 What this design takes from A-1 (r1's A1-E1 … E5, as #687 §6.4 answered)

| r1 need | #687 answer used here |
| --- | --- |
| E1 System-reachable end | `retiring({Person})` declaration + `WorldView::retire`, marked on `died` |
| E2 identity and history kept | `Destroyed` renamed `Retired`, terminal; record and components kept (INV-11) |
| E3 typed refusal, seat notice | `Rejected(actor-not-active)`; seat close `ClosingReason::PersonRetired` (server, A1-b1) |
| E4 neutral notice | the mark + `observing_lifecycle` call (no kernel event) |
| E5 same-instant reactions | observers called in the marked fact's generation; one cascade, one revision |

### 5.3 What every other owner does (from #687 §7; each in its own pack, by its own facts)

| Owner | Reaction |
| --- | --- |
| `presence`, `bodies`, `posture`, `movement` | remove the retired Person from every Place (`present-in` dissolved), free space and sit point, stop walking; clients see `entities.remove` |
| `relationships` | `knows` unrelated both ways with `dissolved { cause }`; values kept in history |
| `employment` | shift ends `ended-by-exit`; `employed-by` unrelated; vacancy fact |
| `inventory`, `item-transfer`, `economy` | **estate frozen**: holdings and wallet stay with the retired holder, transfers refused, open asks/proposals withdrawn, until an inheritance owner exists (TC-8) |
| `schedule`, Commitments | routine ended; Commitments where debtor/creditor end `ended-by-exit` |
| `sleep`, `consumption`, `conversation`, `group-activity` | end their Processes with their own end facts; invitations withdrawn |
| governance (GOV-a) | cast votes stand; quorum counts Active Persons; Offices vacated when Offices exist |
| `needs`, `health`, `affect`, `attributes`, `notices`, `price-survey` | lazy reads stop at the retirement instant; values kept; no new entries about the retired; `needs` also ends the person's `overcome-watch` Process (PS-1 N4, ARC-395) |
| server, cognition | seat closed (`PersonRetired`); memory home section **archived**, never deleted; LM budget freed |
| `affect` (others) | `affect.bereaved` for each related person, weighted by the relation (§2.3) |
| **remains (gap)** | **none in this design.** A-1 J-3: the Person leaves presence; nothing lies "still". Perceivable remains are a later **deathcare** pack's own entity (e.g. an Item it enters at that Place), FR-1 of #687. Changed since r1 (Q-HA-12). |

### 5.4 Staging, stated honestly (#687 H2)

A-1's static check refuses any world enabling `mortality` unless **every** enabled System declares
`observing_lifecycle(Person)` or `unaffected_by_retirement()`. So M-1 ships `mortality` with a test world of observers
only; **no reference world installs it until every Dissolve-edge and participant-Process owner in that world has its
handler** (A1-b1: presence, bodies, posture, movement, sleep, needs, schedule, consumption; A1-b2: conversation,
relationships, employment, economy, inventory/item-transfer, group-activity, notices, price-survey, attributes; plus
`health` and `affect` themselves). For Market Town that is all of A1-b1 and A1-b2.

**Interim (before that, never an alternative):** `health` alone holds a terminal grade as **out of play** — every
faculty 0, owners that consume faculties admit no act, the grade is perceivable ("unconscious"), nothing is deleted.
Awareness 0 forbids eating, so a terminal grade does not recover by itself.

## 6. Affect in detail

- **Mood** = `(valence, arousal)` in −1 000 … 1 000. Target = baseline + Σ active appraisals (faded, stack-discounted).
  Baseline = curves over `core.extraversion` and `core.neuroticism` (Costa & McCrae 1980), default 0. MVP: mood =
  target; approach-to-target at bounded rates (RimWorld +12/−8 per hour; ALMA; DynAffect) is a later `ARC-62` entry.
- **Words:** owner-owned bands (`miserable`, `low`, `fine`, `content`, `cheerful`) and a dominant-appraisal phrase.
- **Component:** at most Σ `stack_limit` entries per person; expired entries dropped at each fold.
- **Vicarious appraisals** (bereavement, birth joy, a friend's illness): `role: related`, weighted by familiarity,
  regard and kin terms — OCC's fortunes-of-others.

## 7. Beyond the games, and what is deliberately not modelled

**More than the games:** per person, not per coverage field; every grade change and death is a fact citing its cause and
every appraisal entry cites an EventId, so "why is Alice low / ill / dead" is answerable from the log; byte-for-byte
replay (no hidden per-pawn random rates; seeded, stored draws); physiological units with cited, labelled calibration;
life-stage data; disclosure by perception; Controller-independent; every number is data.

**Not modelled:** anatomy, wounds, pain; contagion (a later `infection` pack); pharmacology beyond a `care` factor;
psychiatric diagnoses; discrete emotions as state; metabolic adaptation (absorbed in the effective constant); mass
write-back (Q-HA-8); remains and deathcare (gap, §5.3); violence and accidents; psychological validity (S-3).

## 8. Dual use: two profiles of the same packs (R-HA-4, `ARC-378`)

| Parameter | Simulation (physiological) | Game (gentle, no death) |
| --- | --- | --- |
| packs | `needs` (carry on), `health`, `mortality`, `affect` | `needs` (carry on), `health`, `affect`; no `mortality` |
| malnutrition | §2.2 | same kind; effective kcal/kg ×0.1 (consequences in days); top grade `weak` (mobility 600, work 0), no terminal |
| sleep deprivation | §2.2 | same; involuntary sleep on |
| illness | research §2.4 incidence | lower incidence; `course` always resolves |
| age hazard | life table | off |
| affect | §6 | same kinds, shorter durations |

Both are data over identical rules.

## 9. Staged plan (small PRs)

| Stage | Content | Needs | Size |
| --- | --- | --- | --- |
| H-0 | this design; rulings; one ARC; CORE_CONCEPTS terms via the Q-22 documentation PR | — | doc |
| **H-1** | H-1a: `needs` `carry` + overrun, needs version 4, one re-record. H-1b: `health-facts` + `health` with malnutrition only (per-person thresholds, `health-watch` Process, grade facts, holder disclosure of words and faculties). **No consumer, no death.** Design: [`pr-h1-malnutrition.md`](pr-h1-malnutrition.md) | — (N-i only for adoption; goldens order there §5) | 4 commits, 2 PRs |
| H-2 | consumers: `movement` (mobility), `employment` (excused absence), `rule`/`motivated`, LM words and trigger, HUD rows, perceivable grades | H-1 | 2–3 PRs |
| H-3 | `course` + seeded incidence; sleep deprivation + `sleep`'s involuntary sleep; the generic condition catalog; `attributes` answering `life-stage.*` under `while:` (needs GOV-a's `while:`); out-of-play terminal | H-2; GOV-a | 3 PRs |
| A-1 | #687: A1-a, A1-b1, A1-b2 (sibling lane) | — | its PRs |
| M-1 | `mortality` (`retiring({Person})`, `died`); observer test world only | A1-a, H-3 | 1 PR |
| M-1′ | first reference world installs `mortality` | every A1-b1/b2 handler for that world + `health`/`affect` observers | content PR |
| M-2 | age hazard | M-1 | 1 PR |
| AF-1 | `affect` pack | H-2 | 2 PRs |
| AF-2 | controllers read mood; bereavement after M-1 | AF-1 | 1–2 PRs |

**Acceptance:** AC-HA-1 (H-1, r3) a world that does not opt in behaves identically; its genesis bytes and goldens are
re-recorded once for the needs version bump, with reason lines; worlds without `needs` are byte-identical;
AC-HA-2 (H-1) in a test world without food, grades cross at the predicted world instants, and kill/resume and replay
reproduce every fact, with thresholds per person (two bodies, two timelines); AC-HA-3 (H-1) a meal moves the next crossing later and refeeding lowers grades in order with the
hysteresis margin; **AC-HA-4 (H-2, moved in r2)** a `wasted` resident walks slower, on a second world with no code change.

## 10. Interaction with work in flight

- **N-i (food errand):** no code dependency in H-1 (§ H-1 design §1). Adopting `carry` in Market Town waits for N-i, so
  residents seek food before health declines; H-1's evidence comes from a test world without food.
- **MA-3:** grade and mood-word triggers count against per-world-day budgets.
- **GOV-a:** `while:` is the life-stage selector and the Provision hook; Offices vacated on death.
- **Goldens:** needs worlds re-record once in H-1a (needs 4), merged after #682, #683 and, if ready, N-i
  (`pr-h1-malnutrition.md` §5); otherwise they move only in the content PR that adopts the packs.
- **P-2 needs catalog:** `carry`/overrun become catalog fields; H-1 does not block P-2.

## 11. Open questions for the operator

"r2" marks a question new or changed after the red-team fixes.

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-HA-1 | `mortality` as its own pack (health states the terminal grade; `died` cites it)? | **Yes.** |
| Q-HA-2 | Starvation deficit in `needs` as an opt-in signed reserve (overrun)? | **Yes.** |
| Q-HA-3 | Pack defaults = simulation profile; playable Market Town uses the game profile until M-1′? | **Yes.** |
| Q-HA-4 (r2) | Severity lazy; grade changes as facts; time-driven crossings by one `health-watch` Process per (person, kind) with reschedule and consulted wake? | **Yes** (Deferral is unconsulted, #687 F-6). |
| Q-HA-5 (r2) | Appraisal entries as reductions of existing facts, with no fact of their own; moods exported by replaying the reducer or an export table? | **Yes.** |
| Q-HA-6 | Mood as a `motivated` multiplier, not a need? | **Yes.** |
| Q-HA-7 (r2) | Life stage through GOV-a's `while:` answered by `attributes` (`core.life-stage`), not a new selector grammar? | **Yes**, in H-3 after GOV-a; adults-only until then. |
| Q-HA-8 | Write mass loss back to `core.mass`? | **Later**, with a recomputed (non-effective) constant. |
| Q-HA-9 | Mood modulating `regard` deltas? | **Later**, as a `relationships` parameter. |
| Q-HA-10 | Age-hazard deaths in M-2, off by default? | **Yes.** |
| Q-HA-11 | Estates frozen until an inheritance owner exists? | **Yes.** |
| Q-HA-12 (r2, **changed**) | Remains: the retired Person leaves presence (A-1 J-3); perceivable remains are a later deathcare pack's own entity, out of scope (r1 proposed "the body stays where it was")? | **Yes**, the coordinator's interim decision; operator to confirm. |
| Q-HA-13 (r2, **changed**) | r1 asked for a kernel `entity-ended` notice; withdrawn — use #687's mark on `died` + `observing_lifecycle`? | **Yes.** |
| Q-HA-14 | H-1 next, in parallel with GOV-a (disjoint packs)? | **Yes.** |
| Q-HA-15 | Terms: *health condition*, *grade*, *faculty*, *overrun*, *life stage*, *appraisal*, *mood*? | **Yes.** |
| Q-HA-16 (r3, **changed**) | How new needs parameters land: r2 proposed a skip-when-default SDK form; now ordinary parameters, needs version 4, one re-record of needs worlds' goldens? | **Ordinary parameters + version bump + one re-record**; the SDK form is a later PR (Q-H1-3). |
| Q-HA-17 (r2) | `mineworld-health-facts` as a types-only crate consumers reduce from (ARC-88 pattern)? | **Yes.** |
| Q-HA-18 (r2) | No reference world installs `mortality` until every owner in it has its A-1 handler (M-1′)? | **Yes** (A-1's static check enforces it). |
