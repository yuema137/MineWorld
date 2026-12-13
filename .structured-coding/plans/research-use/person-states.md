# Person internal states with consequences: sleep pressure, sleepiness, stress, mood (step plan)

**Lifecycle:** `AGREED DIRECTION (operator 2026-12-13)`, r2. The operator answered every question of §10 as
recommended ("全部照建议，审过即定稿", relayed by the coordinator), and the red team passed r1 (head `0ab36b405`) with nits
(`/Users/yuema137/mineworld-worktrees/_reviews/841-20261213.md`); C1–C3 and N1–N5 are folded in (r2). This is
direction: each later stage still needs its own PR design and `DESIGN FROZEN` approval. Its first PR is
[`pr-ps1-sleep-pressure.md`](pr-ps1-sleep-pressure.md), **`DESIGN FROZEN` 2026-12-13**.
**Audit base:** `origin/main @ 634db98df`. Worktree `/Users/yuema137/mineworld-worktrees/design-states`, branch
`docs/pr-design-person-states`.
**Operator direction (2026-12-13, translated):**
- R-PS-1: "They can see their own fatigue, stress, mood, hunger and the like" ("他们可以看到自己的疲劳度 压力 心情 饥饿度之类的").
  Bodily and affective feedback, not reminders, drives daily life. Unmet needs have real consequences.
- R-PS-2: "These should also be pluggable, tunable mechanisms. In the end we care about two kinds of mechanism: people's
  own motivation and behaviour mechanisms, and objective mechanisms such as social institutions. The two interact. We
  already reviewed a pile of sociology and economics theory."
- (LDL) The `night` and `meal` triggers of [`pr-lm-daily-life.md`](pr-lm-daily-life.md) D-LDL-4 are being removed by
  operator ruling; felt states must carry what those clock reminders carried.

**Parents, and what this plan does not re-decide.** This plan is the next staged work of three agreed documents. Where
they decide something, it is cited, not re-asked:

| Parent | Status | Decided there, used here |
| --- | --- | --- |
| [`person-model.md`](person-model.md) | AGREED DIRECTION 2026-12-06 | literature §2; inner state kinds §4 (fast states = needs, mood; world truth only through owners; every change a caused fact); motivation as pluggable packs §5 (needs catalog, no hierarchy, prepotency a controller parameter); institutions people can change §6 (Provisions declared by the owner) |
| [`social-framework.md`](social-framework.md) | AGREED r2, ruled 2026-12-06 | inner state §4 (kind (iii) fast states owned by `needs` and an affect pack); Institutions, ADICO and Provisions §6; coverage §10 |
| [`health-affect.md`](health-affect.md) + [`health-affect-research.md`](health-affect-research.md) | DRAFT r3 (direction); Q-HA-1, -11, -12, -16, -18 ruled | four opt-in packs `needs` / `health` / `mortality` / `affect` (§1.2); `health-facts` types-only crate (§1.3); faculties and their owners (§3.1); facts vs lazy values, one watch Process per crossing (§2.4); appraisal kinds and mood (§2.3, §6); two profiles (§8); staging H-0 … AF-2 (§9) |
| [`pr-h1-malnutrition.md`](pr-h1-malnutrition.md) | DESIGN FROZEN 2026-12-06 (H-1a, H-1b) | hunger overrun from the kcal reserve, needs version 4, `health` with malnutrition grades. **Not re-designed here; hunger's consequence path is H-1.** |
| [`pr-lm-daily-life.md`](pr-lm-daily-life.md) | DESIGN FROZEN 2026-12-12 | G-26 (involuntary sleep) recommended shape (§11); the `feeling` trigger fires on a disclosed word change (§2.2) |
| [`pr-lt-s-sleep-home.md`](pr-lt-s-sleep-home.md) | DESIGN FROZEN 2026-12-13 | where one may sleep (`own_home_only`); `sleep` version bump precedent |

**What is new here (the gaps those documents leave):**
1. The sleep-pressure model itself is not grounded in the world (§1.1). This plan grounds it (§2) and makes it a
   swappable model (§2.4).
2. Sleepiness is a perceivable state that nobody discloses (§1.1). This plan adds it, with published verbal anchors.
3. G-26's owner conflicts between LDL §11 (`needs` fact → `sleep`) and health-affect §3.1 (`health.sleep-deprivation`
   `severe` → `sleep`). This plan resolves it (§3, Q-PS-1).
4. A generic way for every state-owning pack to disclose plain felt words, so a new pack (affect) reaches every
   controller and client with no edit to them (§4).
5. **Stress** is not in health-affect (it has mood only). This plan adds it as a grounded construct inside `affect`
   (§5).
6. A crosswalk of these states to the social-science frameworks they must re-express (§7), and the person ↔ institution
   interaction only through facts, events and Observations (§6).

---

## 1. Audit (repository truth at `634db98df`)

### 1.1 Is today's tiredness grounded? Partly: the fall is, the rise and the circadian half are not

| Piece | Where | What it does | Grounded? |
| --- | --- | --- | --- |
| Rise while awake | `systems/needs/src/level.rs` `current`, `Rates::rate`; default `tiredness_per_hour: 60` (`interactions.rs:243`, step-35 §5.5 "1 000 over ~16.7 h awake") | **linear** +60/h, **clamped at 1 000** | **No.** Borbély's Process S rises *saturating-exponentially* toward an asymptote (Daan, Beersma & Borbély 1984, rise time constant 18.2 h). The clamp means a person 17 h, 24 h and 72 h awake all read `exhausted` 1 000: deprivation depth is not representable. health-affect §2.1 already notes the gap ("tiredness overrun … implemented with their first consumer (H-3)") |
| Fall while asleep | `systems/sleep/src/recovery.rs` (Q-Nc3-5, 2026-10-20) | exponential, half-life 1 h 40 min at `rest_per_hour` 125 (time constant 2.4 h) | **Yes in form** (Borbély 1982; Daan et al. 1984). The constant was chosen to match the old linear 125/h average, not the literature's ~4.2 h decay constant |
| Circadian Process C | `cognition/motivated/src/two_process.rs` only | two threshold curves `H(t)`, `L(t)` moved by one cosine, fitted to ATUS *Sleeping* (`fit_tests.rs`) | **Grounded, but in the wrong layer.** C is a property of the body, yet only one Controller kind has it. The world, `rule`, LM seats, MCP agents and human clients never feel the evening rise or the 04:00 trough |
| What the person feels | `systems/needs/src/disclose.rs` `Words { hunger, tiredness }` (`ok/sleepy/tired/exhausted` at 400/600/900) | the words of S alone | **No.** Felt sleepiness is S **and** C (Åkerstedt & Folkard's three-process model; the Karolinska Sleepiness Scale measures exactly this). A 07:00 riser reads `exhausted` at 22:00 on every day, whatever the hour's circadian phase (LDL §2.2 records this for Alice) |
| Consequence of extreme tiredness | none | an LM seat awake 48 h "suffers nothing and never falls asleep" (LDL G-26) | **No consequence** |
| Who decides sleep | `rule` (`needs.rs`: night window and thresholds), `motivated` (two-process thresholds), LM (D-LDL-4 `night` trigger, to be removed) | clock reminders and controller-side models | Not body-driven for `rule` and LM |

**Verdict.** The sleep half of Process S is grounded; the waking half (linear, clamped) and the circadian half (absent
from the world) are not. Felt sleepiness, the thing a person actually perceives and the thing that makes people fall
asleep against their will, is not modelled anywhere in the world.

### 1.2 Other states

| State | Owner today | Grounding | Consequence today | Planned |
| --- | --- | --- | --- | --- |
| hunger (food energy, kcal) | `needs` (`food_energy.rs`, ARC-370; FDA 2 000 kcal; 600 kcal meal, PHE 400-600-600) | grounded | words only; reserve floors at 0 | H-1a overrun, H-1b malnutrition grades (frozen) |
| tiredness | `needs` | §1.1 | none | this plan, PS-1 |
| sleepiness | — | — | — | this plan, PS-1 |
| health conditions, faculties | — | health-affect §2.2 | — | H-1b, H-2, H-3 |
| mood (valence, arousal) | — | health-affect §2.3, §6 (Russell 1980; appraisals, OCC) | — | AF-1 |
| stress | — | — | — | this plan, §5 (AF-1) |

### 1.3 How states reach controllers and clients today

- **Observation.** `needs` discloses one holder-only record (`disclose.rs`): levels, `words { hunger, tiredness }`,
  `asleep`, rates, nourishment, `food_energy`. Thresholds are not disclosed; the words are (F-Nb-4).
- **LM seat.** `cognition/lm-controller/src/mineworld_cognition/controller/situation.py` `_feelings` reads **only the
  `needs` component's `words` map**, generically by key; `prompt.py` `_needs` renders `How I feel: hunger: …;
  tiredness: …`; `triggers.py` `feeling_due` fires on any word change and on waking. A new state from another pack
  (affect) would need a cognition edit today: a change-amplification failure waiting to happen (CLAUDE.md §4 rule 5).
- **Rule and `motivated`.** Read `needs`' levels and rates directly (typed); `motivated` adds its own C.
- **Clients.** 2D `clients/2d/scripts/hud/readers.gd` panel `needs` reads `MineWorldNeeds.own_needs(observation)`;
  words are localised through `clients/shared/settings/locale/*.po` keys `word.<word>`.
- **MCP agent client.** `clients/agent/src/mineworld_agent/models.py` models the `needs` record.

### 1.4 Facts other packs already state that stress and mood can reduce

`employment`: `late-for-shift`, `wage-deduction-due` (the fine), `wage-due`, `shift-started`, `shift-ended`,
`provision-applied`, `provision-lifted`. `economy`: `wage-unpaid`, `deduction-unpaid`, `money-transferred`, `sold`.
`governance` (GOV-a, on main): `ballot-opened`, `voted`, `ballot-closed`, `provision-enacted`, `provision-repealed`.
`group-activity`: invitation facts (invited / accepted / declined), activity started/ended. `conversation`: `spoke`.
`sleep`: `fell-asleep`, `woke`. **Not facts:** a Rejection of an intent (it is a reply to the actor, never in the
log), so a plain refused act cannot cause an appraisal (G-PS-4).

---

## 2. Sleep pressure and sleepiness: the model

### 2.1 Reuse comparison (REUSE_POLICY: adopt → adapt → extend → build)

| Candidate | What it is | Licence / form | Fit | Decision |
| --- | --- | --- | --- | --- |
| Borbély two-process (S + C thresholds) | 1982/1984; already in `motivated` | equations | sleep *timing*; no subjective scale | keep for `linear` worlds and `motivated` |
| **Three-Process Model of Alertness (TPM)**, Åkerstedt & Folkard 1995/1997; parameters Åkerstedt, Folkard & Portin 2004 (*Aviat Space Environ Med* 75(3 Suppl):A75–A83) | S (homeostatic) + C (24 h) + U (12 h, afternoon dip) + W (sleep inertia); closed form; **maps alertness to the Karolinska Sleepiness Scale** | equations; reference implementation in FIPS | closed form → lazy evaluation at an instant, no ODE, integer-friendly; its output *is* a published perception scale | **adopt the model, adapt behind `needs`** |
| FIPS (Wilson, Strickland & Ballard 2020, *JOSS* 5(51):2340; github.com/humanfactors/FIPS) | R package implementing TPM and the Unified Model | **AGPL-3**, R | cannot be linked into a Rust kernel pack, and its data-frame simulation is not our lazy integer fold | **use as an offline oracle only**: generate committed reference curves; our integer implementation must match them (DEP record, Q-PS-3) |
| Unified Model (Ramakrishnan et al. 2016) | TPM-like, plus chronic sleep debt and caffeine | in FIPS | better for chronic restriction (Van Dongen 2003) | later option as a third `tiredness_model` value |
| SAFTE / FAST (Hursh et al. 2004) | fatigue risk model | proprietary | — | rejected (closed) |
| Phillips–Robinson (2007) | mutual-inhibition neuronal ODE | equations | needs numerical integration per step; overkill | rejected for now |
| Arcascope `circadian` (Forger99, Jewett99, Hannay19) | light-driven circadian oscillators | Python; licence not confirmed | needs light exposure history; a later chronobiology option once `calendar` light reaches people | deferred |

### 2.2 TPM as adopted

Equations and parameters are taken from the primary literature (Folkard & Åkerstedt 1992; Åkerstedt & Folkard 1995,
1997; Åkerstedt, Folkard & Portin 2004; full citations in PS-1 D-PS1-1). FIPS's `simulation_threeprocessmodel.R` and
`TPM_make_pvec` (read 2026-12-13) were used only to cross-check them; no FIPS code is ported (red team N1).

```text
awake:  S(t) = la + (S_wake − la)·e^{d·t}                                   t = hours awake
asleep: S(t) = S_sleep + t·g·(bl − ha)            until S reaches bl        (linear recovery)
        S(t) = ha − (ha − bl)·e^{g·(t − t_bl)}    after                     (exponential approach)
C(τ) = Cm + Ca·cos(2π/24 · (τ − p))          U(τ) = Um + Ua·cos(2π/12 · (τ − p − 3))     τ = hour of day
W(t) = Wc·e^{Wd·t}                           awake only
KSS  = 10.6 − 0.6·(S + C + U + W)
la 2.4  ha 14.3  d −0.0353/h  g = ln((14.3 − 14)/(14.3 − 7.96))/8 ≈ −0.3814/h  bl 12.2
Cm 0  Ca 2.5  p 16.8 h  Um −0.5  Ua 0.5  Wc −5.72  Wd −1.51/h
```

**In MineWorld units.** `needs` keeps one tiredness level 0 … 1 000 (Process S, so `motivated` and every existing
reader keep its meaning): `T = 1 000·(ha − S)/(ha − la)`. T = 0 is the rested asymptote; T never reaches 1 000 while
awake, so **no clamp and no overrun are needed**: depth of deprivation is the level itself. Sleepiness is a second,
derived value: `kss_tenths = round(10·KSS)`, computed lazily at an instant from T, the hour of day (instant mod
86 400 is local time: `calendar`'s and `schedule`'s convention, so no dependency) and the time since waking.

**Reference numbers** (a floating-point re-computation of the FIPS equations above, done for this plan; they are
illustrative to ±0.05 KSS, and PS-1 C1 pins the authoritative values with a fixture generated by FIPS itself):

| Situation (steady 23:00–07:00 sleeper) | S | T | KSS |
| --- | --- | --- | --- |
| 07:00 waking (inertia) | 13.82 | 40 | 7.0 → 4.3 by 08:00 |
| 12:00 – 18:00 | 12.0 – 10.2 | 195 – 349 | 3.1 – 3.4 (alert) |
| 22:00 | 9.13 | 434 | 5.0 |
| 23:00 (bedtime) | 8.89 | 454 | 5.7 |
| 02:00, still awake (19 h) | 8.24 | 509 | 7.4 |
| 07:00, 24 h awake | 7.29 | 588 | 7.5 |
| 16:00, 33 h awake (circadian lift) | 5.96 | 700 | 6.0 |
| 01:00, 42 h awake | 4.99 | 782 | 9.0 |
| 02:30, 43.5 h awake | — | ≈ 795 | 9.5 |
| 04:00, 45 h awake | 4.73 | 804 | 9.65 |
| recovery sleep from 45 h: 8 h / 10 h / 12 h | 11.1 / 12.7 / 13.5 | 265 / 136 / 63 | — |

The day-2 afternoon "second wind" (KSS 6.0 at 33 h) and the 02:00–06:00 collapse are the model's circadian gating and
match the time-of-day peak of sleep-related accidents (Horne & Reyner 1995, *BMJ* 310:565).

### 2.3 Felt sleepiness words: the KSS verbal anchors (Åkerstedt & Gillberg 1990, *Int J Neurosci* 52:29–37)

| Band (KSS tenths) | KSS anchor | MineWorld word (disclosed) |
| --- | --- | --- |
| < 55 | 1–5: extremely alert … neither alert nor sleepy | `alert` |
| 55 … 64 | 6: some signs of sleepiness | `drowsy` |
| 65 … 74 | 7: sleepy, but no effort to keep awake | `sleepy` |
| 75 … 84 | 8: sleepy, some effort to keep awake | `struggling-to-stay-awake` |
| ≥ 85 | 9: extremely sleepy, fighting sleep | `fighting-sleep` |

Thresholds are a world parameter (`sleepiness_thresholds: [55, 65, 75, 85]`), defaulting to the scale's own rounding.
The words are MineWorld's own short words for the anchors' meaning; the KSS instrument text is © T. Åkerstedt 1990
with a no-adaptation notice (Shahid et al. 2012, ch. 47), so no disclosed string quotes it. Under `three-process` no
`tiredness` word is disclosed at all (one tiredness-related row; red team N3).
With the defaults a 07:00 riser first feels `drowsy` at about 22:45 and `sleepy` at about 00:15 if still up: **that
crossing is the bedtime cue that replaces the LDL `night` clock trigger** (§4.2).

### 2.4 Pluggable, tunable, removable

- `needs` parameter `tiredness_model: linear | three-process` (base only), the `hunger_model` precedent (ARC-370).
  `linear` (default) is today's behaviour exactly; `three-process` takes the TPM parameters above, each a world
  parameter with its FIPS default; `circadian_peak_minute` (p) is per-person (classed), so chronotype is data
  (Roenneberg et al. 2003, *J Biol Rhythms* 18:80, MCTQ, for a later per-person distribution).
- Theory source (person-model §2 "Motivation and needs" and health-affect-research §2.3): two-process / TPM; KSS.
- Switched off: `linear` model, or no `needs` pack. Swapped: a later `unified` model value; or a world's own parameters.

---

## 3. Consequences, each through its owner

### 3.1 Resolution of the G-26 owner conflict (Q-PS-1)

health-affect §3.1 routes involuntary sleep through `health.sleep-deprivation` `severe` (H-3). LDL §11 routes it
through a `needs` fact. **Recommended:** involuntary sleep is **homeostatic, not a health condition**: it belongs to
the owner of sleep pressure (`needs` states that the pressure limit was reached) and the owner of being asleep
(`sleep` reacts). Reasons: (1) it must work in worlds without `health` (the game profile, §8 of health-affect); (2) it
fires at a circadian instant of felt sleepiness, which is `needs`' derived value, not a graded condition; (3) it
ships now, before `health` exists. `health.sleep-deprivation` (H-3, pulled forward as PS-3) keeps the **capability**
consequences: grades and faculties from T. health-affect §3.1's `sleep` bullet is amended when Q-PS-1 is ruled.

The dependency direction is solved as health-affect §1.3 solves it: a **types-only crate** `mineworld-needs-facts`
(the fact payload and `needs`' SystemId) that `sleep` links; `needs → sleep` stays as it is; no cycle.

### 3.2 The explicit consequence table (all stages)

| State and threshold (defaults) | Consequence (explicit rule) | Owner | Stage |
| --- | --- | --- | --- |
| sleepiness ≥ `overcome_from_kss_tenths` 95 (≈ 02:30 of the second night awake; the extended KSS's level 10 "can't keep awake" under .5 rounding) | **falls asleep where they are**, whatever the place rules; `fell-asleep { how: overcome }` | `needs` states `overcome-by-sleep`; `sleep` reacts | **PS-1** |
| asleep after being overcome | **only the act `wake` is refused** (`Unavailable`) until the alarm; the alarm is the instant T recovers to `overcome_wake_tiredness` 150 (≈ 10 h from 45 h awake), bounded by `longest_minutes`. **Talk (`woken_by_talk`) and the sleeper's own acts (walking, speaking) still wake them**, until PS-4 (G-PS-2) | `sleep` | **PS-1** |
| woken early while still over the limit | overcome again no sooner than `overcome_refractory_minutes` 15 later (pinned by PS-1 T-8b) | `needs` | **PS-1** |
| overcome-asleep (PS-4) | `sleep` contributes faculty `awareness 0` through `mineworld-health-facts`, so every owner refuses every act: a body overcome by sleep cannot walk or speak (closes G-PS-2) | `sleep` + every faculty consumer | PS-4 |
| T ≥ 588 (24 h awake) | `health.sleep-deprivation` `impaired`: work 700 ‰, awareness 800 ‰ | `health` | PS-3 (health-affect §2.2, H-3) |
| T ≥ 823 (48 h awake) | `severe`: work 300 ‰, mobility 700 ‰; no terminal grade (health-affect-research §2.3) | `health` | PS-3 |
| faculty `work` below the declared floor | `start-shift` refused; the shift records an excused absence | `employment` | PS-4 (= H-2) |
| faculty `mobility` | walking-speed bound × ‰; at 0 `walk-to` refused | `movement` (with RP's speed rule, #828) | PS-4 |
| faculty `speech` 0 / `awareness` 0 | `talk` refused / no act admitted (out of play) | `conversation` / every owner | PS-4 |
| hunger reserve below 0 (overrun) | malnutrition grades `underfed` … `terminal` | `needs` (H-1a), `health` (H-1b) | H-1 (frozen) |
| stress ≥ `very-stressed` | situational appraisal lowers mood valence | `affect` | AF-1 |
| stress ≥ `stressed` at sleep onset | sleep recovery slowed (Åkerstedt 2006, *Scand J Work Environ Health* 32(6):493) via a `needs` entry `while: affect.stress.stressed` | `needs` (owner of the rate) | AF-3 |

Every refusal is a typed `Rejection` in the affordance as well as at dispatch (the same function), so a client, `rule`,
an LM seat and an MCP agent all see it before acting (ENGINEERING_RULES §8).

---

## 4. Perception: every person feels their own states, the same for every controller

### 4.1 The `felt` disclosure (a convention, one ARC; Q-PS-7)

Every pack that owns a fast state adds to its **holder-only** record one list:

```json
"felt": [ { "state": "sleepiness", "word": "drowsy", "band": 1, "bands": 5 },
          { "state": "hunger", "word": "peckish", "band": 1, "bands": 4 } ]
```

- `state` and `word` are the pack's own slugs; `band` 0 … `bands − 1` lets a controller compare severity without
  knowing the words. No thresholds, no numbers that are not already disclosed. Each entry also carries `texts`:
  server-rendered labels per offered locale on **ARC-129's route** (English is the owner's declaration, other locales
  the owner's label packs, readers select). The client `.po` need-word keys are retired, so there is one localisation
  route (red team C2a).
- **`felt` and FR-1's `Wording` (C2a):** `felt` words describe a state one is in now; a `Wording`
  ([`pr-fr-worded-facts.md`](pr-fr-worded-facts.md) §4.1) describes a fact, offer or refusal. Both are owner-authored
  presentation data under the same ARC-129 rules. No cognition or client code composes domain text for either (FR
  I-FR-1).
- Controllers and clients read **every** own record's `felt` list generically. A new pack (affect, health) reaches the
  LM prompt, the `feeling` trigger, the HUD and the MCP agent with **no edit** to any of them (change-amplification
  test, CLAUDE.md §4 rule 5).
- `needs`' typed `words` stays for `rule`/`motivated`, which decide on needs specifically.
- Under `three-process`, `needs` puts `sleepiness` in `felt` and **not** `tiredness`: people feel sleepiness, not
  Process S (Q-PS-8). Under `linear`, `felt` carries `tiredness` as today's words.

### 4.2 A threshold crossing is perceivable feedback

- A word change is visible in the next Observation to every controller (LM: the existing `feeling` trigger, now over
  `felt`; `rule`/`motivated`: their next consult; a human: the HUD row changes). No fact is written for a word change:
  it is a lazy value (ARC-284), and a fact per crossing would add ~6–8 facts per person-day for no owner's use.
- **Consequential** crossings are facts, perceived by the holder: `overcome-by-sleep` and `fell-asleep { how: overcome }`
  (PS-1); `condition-graded` (H-1b, PS-3); a reserved low-volume `stress-graded` / `mood-graded` fact only when a
  mechanism must react to it (health-affect §2.4 "research export", AF-3).
- **The LDL `night` and `meal` triggers can then be removed** by the LDL owner's amendment: bedtime comes from the felt
  `drowsy` crossing (≈ 22:45 for a 07:00 riser under three-process), meals from the hunger words that already exist.
  That removal is the LDL ledger's change, sequenced after PS-2 (§8).

---

## 5. Stress and mood (AF-1, specification level; its own PR design later)

### 5.1 Placement (health-affect §1.2: `affect` owns mood; this plan adds stress to the same pack)

`affect` owns two independent fast states, each switchable and with its own catalog (Q-PS-10):

| State | Construct (source) | Representation | Driven by | Recovers by |
| --- | --- | --- | --- | --- |
| **mood** | core affect, valence × arousal (Russell 1980); PANAS PA/NA (Watson, Clark & Tellegen 1988) | as health-affect §2.3, §6: target = baseline + Σ active appraisals | appraisal catalog (OCC) | appraisals fade (hedonic adaptation as data) |
| **stress** | transactional stress (Lazarus & Folkman 1984: primary + secondary appraisal); stress process (Pearlin et al. 1981: stressors, mediators, outcomes) | one load 0 … 1 000, lazy, a **leaky integrator** of stressor appraisals | stressor catalog: cause fact + role + filter, `load` ‰, `controllable` factor (secondary appraisal; Karasek 1979 control), `buffered_by` (social support, Cohen & Wills 1985) | exponential decay with a half-life per recovery state: asleep, in a group activity or conversation (detachment, relaxation, social contact; Sonnentag & Fritz 2007; Meijman & Mulder 1998 effort-recovery), awake otherwise |

Each stressor entry is a reduction of an existing fact (health-affect §2.4 rule): no fact of its own; the entry cites
its cause EventId (INV-15).

### 5.2 Default stressors (authored magnitudes, signs and order from the sources; every number a parameter)

**Note for AF-1's own design (red team N5).** The magnitudes below are placeholders showing sign and order only (for
example SRRS gives 11 : 38 LCU = 0.29 for fine : financial change, the table 120 : 250 = 0.48). AF-1 derives them from
**one** cited scale, preferring the daily-hassles scale (Kanner et al. 1981) over SRRS life events for everyday events,
with a single calibration constant fitted to the ATUS Well-Being stress distribution (`tools-first-no-hand-tuning`).

| Cause fact (owner) | Role | Load | Anchor |
| --- | --- | --- | --- |
| `wage-deduction-due` (employment: the fine) | debtor | 120 | Holmes & Rahe SRRS "minor violations of the law" 11 LCU; Kanner et al. 1981 hassles (fines) |
| `wage-unpaid` (economy) | worker | 250 | SRRS "change in financial state" 38 LCU; Siegrist 1996 effort–reward imbalance |
| `late-for-shift` (employment) | late person | 60 | hassle: time pressure |
| invitation declined (group-activity) | inviter | 40 | OCC reproach / social rejection |
| `money-transferred` leaving the wallet below one day's food price | payer | 80 | Hobfoll 1989 conservation of resources (resource loss); Mullainathan & Shafir 2013 scarcity |
| `provision-enacted` that the person voted against | voter | 50 | Lazarus: uncontrollable outcome |
| situational: hunger `famished`, sleepiness ≥ `struggling-to-stay-awake` | self | 20 per hour | allostatic load (McEwen 1998), as a `while:` entry |

### 5.3 Perceived words and calibration

Stress bands are calibrated to the **ATUS Well-Being Module** stress item (0–6, BLS 2010/2012/2013), so a run's export
is comparable with survey data (Q-PS-11): `not-stressed` (0–1), `a-little-stressed` (2–3), `stressed` (4–5),
`very-stressed` (6). Mood words are health-affect §6's (`miserable`, `low`, `fine`, `content`, `cheerful`), calibrated
to the same module's happy and sad items. Both are in `felt` (§4.1). PSS (Cohen, Kamarck & Mermelstein 1983) is a
one-month retrospective questionnaire, so it anchors the *export* (a PSS-like monthly summary per person), not the
momentary word.

### 5.4 What stress and mood do (explicit)

- Mood and stress never refuse an act by themselves (a decision is the Controller's; "mental breaks are decisions",
  health-affect §4).
- They enter decisions as Controller inputs: `motivated` as a multiplier consideration (health-affect §4, Q-HA-6);
  `rule` as policy data (e.g. vote against the Provision that caused my current top stressor); LM seats as words.
- Couplings into other owners only by their own declared entries, never by a write: `needs`' sleep recovery under
  stress (AF-3); `relationships`' regard deltas under mood (Q-HA-9, later).

---

## 6. Person mechanisms and institution mechanisms interact only through facts, events and Observations

```text
governance   provision-enacted { lateness-fines }                                    (institution: collective choice)
  └─► employment  provision-applied (its own entry, while: provision.lateness-fines)  (owner of the rule, ADICO "or else")
        └─► employment  late-for-shift → wage-deduction-due { debtor: Bob }          (operational rule fires)
              ├─► economy  money-transferred (the deduction)                          (owner of money)
              └─► affect   reduces wage-deduction-due: Bob's stress + 120, mood − …    (person mechanism; no fact)
                    └─► Bob's Observation: felt { stress: stressed }, the fine's fact in his stream
                          └─► Bob's Controller (rule policy / motivated multiplier / LM words) submits
                                vote { ballot: repeal-lateness-fines, choice: yes }    (an ActionIntent)
                                └─► governance  voted → ballot-closed → provision-repealed
                                      └─► employment  provision-lifted                 (institution changes)
```

No pack reads or writes another's state; `affect` never names `governance`, `governance` never knows stress exists.
The reverse direction (institution → person mechanism) uses the same Provision hook: `affect` may declare
`while: provision.paid-leave, recovery_half_life_awake_hours: 24` (person-model §6 shape), so an institution can make
recovery faster without `governance` learning what recovery is. Each mechanism is a pack with parameters and a named
theory source; each is removed by not installing it, and the others still run (AC-2).

---

## 7. Crosswalk: frameworks these states can re-express (superstructure)

| Framework | Re-expressed as | Status |
| --- | --- | --- |
| Borbély two-process (1982); Daan et al. 1984 | `linear` recovery + `motivated` thresholds; or `three-process` S + C | exists / PS-1 |
| Åkerstedt–Folkard TPM; KSS | `tiredness_model: three-process`, sleepiness words | PS-1 |
| Unified fatigue model (chronic debt) | a third `tiredness_model` value | later |
| Sleep deprivation performance (Dawson & Reid 1997; Van Dongen 2003) | `health.sleep-deprivation` faculties from T | PS-3 |
| Maslow, SDT, DBO, TPB | needs catalog + controller parameters (person-model §5) | P-2 |
| Russell circumplex; PANAS; OCC appraisal; hedonic adaptation; DynAffect | `affect` mood catalog (health-affect §2.3, §6) | AF-1 |
| Lazarus & Folkman transactional stress | stressor `load` × `controllable` (secondary appraisal) | AF-1 |
| Pearlin stress process | stressors (facts) → mediators (`buffered_by`, recovery states) → outcomes (mood, sleep, votes) | AF-1, AF-3 |
| Holmes & Rahe SRRS; Kanner hassles | default stressor magnitudes | AF-1 |
| Karasek job demand–control | shift length (demand) and `controllable` (control) as stressor parameters | AF-1 |
| Siegrist effort–reward imbalance | `wage-unpaid`, deductions vs shift effort | AF-1 |
| Hobfoll conservation of resources; scarcity (Mullainathan & Shafir 2013); poverty and stress (Haushofer & Fehr 2014, *Science* 344:862) | resource-loss stressors; stress as a controller discount parameter | AF-1, AF-2 |
| Agnew general strain theory | strain (stress) → deviance as Controller policy over existing acts | AF-2 |
| Cohen & Wills stress buffering | `buffered_by` relation weights (familiarity, regard) | AF-1 |
| Ostrom ADICO "or else" | sanctions are owners' facts that become stressors | exists + AF-1 |
| ATUS Well-Being Module | calibration and export of stress and mood words | AF-1 |

---

## 8. Staged plan

| Stage | Content | Depends on | Size |
| --- | --- | --- | --- |
| PS-0 | this plan; rulings Q-PS-*; health-affect §3.1 amendment text | — | doc |
| **PS-1** | `three-process` model in `needs`, sleepiness and `felt`; `mineworld-needs-facts`; `overcome-by-sleep` and `sleep`'s involuntary sleep (G-26); LM and clients read `felt`. **No bundled world adopts.** Design: [`pr-ps1-sleep-pressure.md`](pr-ps1-sleep-pressure.md) | — (coordinates needs/sleep version numbers with H-1a and LT-s) | 4 commits, 1 PR |
| PS-2 | `rule` and `motivated` read sleepiness when disclosed (no C double count); research worlds and then Market Town adopt `three-process` + overcome; ATUS *Sleeping* re-check (the `motivated` fit test's row); LDL amendment removing `night`/`meal` triggers (LDL owner). **Precondition (red team C1c, PS-1 I-PS1-8):** a research world whose measures rely on involuntary sleep (G-26) is not run until G-PS-2 is closed by PS-4 | PS-1; for G-26-reliant research worlds also PS-4 | 2 PRs + content |
| H-1a, H-1b | hunger overrun; `health` with malnutrition (frozen, unchanged) | — | 2 PRs |
| PS-3 | `health.sleep-deprivation` grades from T (pulled forward from H-3) | H-1b, PS-1 | 1 PR |
| PS-4 (= H-2) | faculty consumers: movement, employment, conversation; LM/HUD words arrive via `felt` with no edit | PS-3 | 2–3 PRs |
| AF-1 | `affect`: mood + stress catalogs, `felt`, export table | PS-1 (`felt`) | 2 PRs |
| AF-2 | controllers read mood/stress; the fine → stress → vote scenario as a research world | AF-1, GOV-a (on main) | 1–2 PRs |
| AF-3 | couplings by owners' `while:` entries (stress → sleep recovery; Provision → recovery) | AF-1, `while:` over non-Provision conditions | 1 PR |

**Acceptance of the step:** AC-PS-1 a world that does not opt in behaves identically (facts, values, observations) at
every stage. AC-PS-2 an LM person who refuses sleep falls asleep where they are in the second night, at the predicted
minute, in every replay and after kill/resume. AC-PS-3 bedtime in an LM world with the `night` trigger removed comes
from a felt crossing (PS-2). AC-PS-4 (AF-2) a fine raises the fined person's felt stress and, under a declared
`rule` policy, changes their vote; with `affect` uninstalled the same world runs and the vote is unchanged.

---

## 9. Gaps recorded

| ID | Gap | Placement |
| --- | --- | --- |
| G-PS-1 | Chronic sleep restriction (6 h × 14 nights) is under-represented by TPM (fast recovery) | `unified` model value, later |
| G-PS-2 | An asleep person's own walk or speech wakes them (`acted`), so an adversarial controller can walk out of an involuntary sleep (re-collapsing after the refractory, bounded) | **PS-4**: `sleep` contributes `awareness 0` while overcome-asleep through `mineworld-health-facts`; every owner already refuses all acts at `awareness 0` (health-affect §3.1). Not in PS-1: the alternatives teach `movement`/`conversation` about sleep or add a kernel hook (PS-1 D-PS1-5). Prerequisite for G-26-reliant research worlds |
| G-PS-6 | A-1 retirement: `needs`' overcome-watch Process must end at retirement (red team N4) | `needs` declares `observing_lifecycle(Person)` with A-1; added to health-affect §5.3's `needs` row |
| G-PS-3 | Light (calendar) does not shift the circadian phase | Arcascope-style light model, later |
| G-PS-4 | Rejections are not facts, so a refused act cannot cause stress | deliberate (realism: the actor perceives the reply; memory holds it); revisit with AF-2 evidence |
| G-PS-5 | Falling asleep while walking: `movement` does not hear `fell-asleep`; the arrival wakes the sleeper | same as G-PS-2 |

---

## 10. Operator questions (only the gaps; recommendations first)

**Ruled 2026-12-13: every question as recommended** ("全部照建议，审过即定稿"). Q-PS-4's evidence, gathered after the
ruling at the red team's request (C3), is in PS-1 D-PS1-4 "Why 9.5": the extended KSS defines 10 as "extremely sleepy,
can't keep awake", and 9.5 is its .5-rounding boundary; the driving studies found steep rises at high KSS but no
irresistible-sleep threshold at 9.0. The evidence supports the ruled value.

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-PS-1 | Involuntary sleep owned by `needs` (states `overcome-by-sleep`) + `sleep` (reacts), via a types-only `mineworld-needs-facts`, instead of health-affect §3.1's `health.sleep-deprivation severe → sleep`; `health` keeps the faculty grades | **Yes** — works without `health`, ships now, homeostatic not illness |
| Q-PS-2 | Adopt the Three-Process Model of Alertness as `tiredness_model: three-process` (opt-in), linear stays default | **Yes** |
| Q-PS-3 | FIPS (AGPL-3) as an offline oracle only: commit its reference curves as a fixture and a generator note; never a build or runtime dependency | **Yes** (one DEP record) |
| Q-PS-4 | Overcome limit: KSS ≥ 9.5 (≈ 02:30 of the second night, 43.5 h awake). Alternatives: KSS ≥ 9.0 (≈ 01:00, 42 h); or ≥ 9.0 held 60 min (≈ 02:00) | **9.5**: one explicit number, past the scale's "fighting sleep" anchor, at the circadian nadir; a modelling choice labelled as such |
| Q-PS-5 | While overcome-asleep, `wake` refused `Unavailable` until the alarm (T ≤ 150, bounded by `longest_minutes`); talk still wakes; 15 min refractory | **Yes** |
| Q-PS-6 | Overcome sleep ignores place rules (`own_home_only`, `residential`) | **Yes**: nobody chooses where they collapse |
| Q-PS-7 | A `felt` list in every holder-only state record, read generically by LM, HUD and MCP clients (one ARC) | **Yes** |
| Q-PS-8 | Under `three-process` the felt word is sleepiness (KSS), not tiredness | **Yes** |
| Q-PS-9 | `overcome` requires `three-process` (a configuration error with `linear`) | **Yes**; the alternative (linear, at 1 000 for N hours) has no grounding |
| Q-PS-10 | Stress inside `affect` as a second, independently switchable catalog (not its own pack) | **Yes**; a separate pack only if a study needs to swap it alone |
| Q-PS-11 | Calibrate stress and mood words to the ATUS Well-Being Module 0–6 items | **Yes** |
| Q-PS-12 | Version numbers: whichever of H-1a / PS-1 merges second takes `needs` 5; PS-1 and LT-s likewise for `sleep`; one re-record each | **Yes** |
| Q-PS-13 | Adoption (PS-2): research worlds first, then Market Town, both after `rule`/`motivated` read sleepiness | **Yes** |
