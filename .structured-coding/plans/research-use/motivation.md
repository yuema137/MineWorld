# Motivation: initiative and frequency emerge from a Person's needs and traits (step plan)

**Lifecycle:** `DRAFT` r1 (2026-12-13). This is a step plan for review. It authorizes no code. Its first PR is
[`pr-mt1-traits-social.md`](pr-mt1-traits-social.md) (DRAFT, not frozen). Each stage needs its own PR design and
its own `DESIGN FROZEN` approval.
**Audit base:** `origin/main @ 8167836a2` (2026-12-13). Worktree `/Users/yuema137/mineworld-worktrees/design-motivation`,
branch `docs/pr-design-motivation-traits`. In-flight branches read at their heads: `impl/rp-b1-cadence @ a3012f456`
(RP-b1 b1–b4), `impl/ps1-sleep-pressure @ ceb2c24af` (PS-1 C1), `impl/ldl-daily-life @ a98006e09` (LDL r4).
**Operator direction (2026-12-13, relayed by the coordinator):**
- R-MT-1: "主动和回应的频率 我觉得你还是不能按打补丁的思路啊 … 你想想怎么涌现出来 从人物底层的动机之类的 … 先用mbti作为简化版本吧"
  (how often people take initiative and respond must not be handled by patching; think how it emerges from a Person's
  underlying motivation; use MBTI as the simplified first version).
- R-MT-2 (approved direction): a **trait** layer holding MBTI's four axes as continuous scores (swappable for the Big
  Five; McCrae & Costa 1989 for the correspondence); a **motivation pack** that computes each Person's need
  intensities from body states (PS-1 `felt`), traits and situation; **rule and motivated controllers** that choose by
  comparing need intensities at each consult, so frequency follows from how fast states change and not from how often
  the Person thinks; LM people perceive the same feelings and decide for themselves; today's dice `rule` stays only as
  a declared random baseline, with no further tuning.
- R-MT-3 (operator, 2026-12-13, on "persona 8.3b"): it is MatrAIx, "Simulating the World with 8.3 Billion Persona
  Agents" (Li, Hao et al., arXiv 2608.04205). "我们还是先用mbti吧，因为这个大家比较熟悉" (MBTI first, because people know
  it). The trait set must be swappable so MatrAIx's schema (Big Five, values, attachment, risk) can be added later
  without changing the motivation pack; evaluate the MatrAIx 1M coreset as a population source and check its licence.

**Binding:** [`CLAUDE.md`](../../../CLAUDE.md); [`ENGINEERING_RULES.md`](../../../docs/ENGINEERING_RULES.md) §23
(E-1 … E-9, families M and I); [`CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) INV-4, INV-11, INV-13, INV-15,
§4.5 (attributes); [`MODULE_SPEC.md`](../../../docs/MODULE_SPEC.md) §4.1 (attributes, profiles), §4.2 (felt states, once
PS-1 lands); `REUSE_POLICY.md`.

**Parents, and what this plan does not re-decide:**

| Parent | Status | Used here |
| --- | --- | --- |
| [`person-model.md`](person-model.md) | AGREED DIRECTION 2026-12-06 | §2 literature (motivation and needs); §4 four kinds of inner state, world truth only through owners; §5 motivation as pluggable packs, no built-in hierarchy, prepotency a Controller parameter |
| [`social-framework.md`](social-framework.md) | AGREED r2 | §4 kinds (i) traits, (ii) dispositions, (iii) fast states; TC-10 deterministic Controller state |
| [`health-affect.md`](health-affect.md) | DRAFT r3 (direction) | §1.3 types-only fact crates and no cycles; §2.3 appraisals; §4 how controllers read states; §6 mood baseline from `core.extraversion` / `core.neuroticism` |
| [`person-states.md`](person-states.md), [`pr-ps1-sleep-pressure.md`](pr-ps1-sleep-pressure.md) | AGREED; PS-1 FROZEN | TPM sleepiness, KSS words; the `felt` list read generically (Q-PS-7); stress in `affect` (AF-1); facts vs lazy values |
| [`audit-emergence.md`](audit-emergence.md) | FROZEN 2026-12-13 | R-1 … R-8 (rule's fixed rates), V-1 (ATUS curves), V-3 … V-5 (social tuned as base weights, loneliness inside the Controller, reply floor), V-6 (process C in the Controller), §7.1 rhythm, §7.3 clock as body and institution; Q-EM-6, Q-EM-7, Q-EM-8 |
| [`pr-research-parity.md`](pr-research-parity.md) | RP-a, RP-b1 FROZEN; RP-b2 not frozen | `Consult::elapsed`; initiative classes; reply consults; the motivated λ_init gate; RP-b2's ATUS social calibration |

---

## 1. Audit (repository truth at `8167836a2`)

### 1.1 Where "how often" comes from today

| Controller | Mechanism | Evidence | What sets the frequency |
| --- | --- | --- | --- |
| `rule` | fixed per-consult chances: answer 75 %, greet/approach/door/wander bands, invite/join 10/18 %, accept 70 %, follow agenda 90 %, offered 20 % | `cognition/rule-controller/src/paced.rs:103-122`, `social.rs:36-44`, `agenda.rs:26`, `offered.rs:38` (audit R-2 … R-8) | the chance and the consult period. RP-b1 (in flight, `impl/rp-b1-cadence` b2) turns each into `p = min(1, λ·Δt)` with `λ = p₀ / 900 s`: the count per hour becomes cadence-free in expectation, but λ is still a literal |
| `motivated` | utility scores (Infinite Axis compensation) multiplied by ATUS A-3 hour curves; `greet`/`invite` base weights 600 "so social choices beat idling"; `loneliness` curve over hours since contact (`social_need_hours = 3`); `reply_floor = 250`; a seeded weighted draw in the top 10 % band | `cognition/motivated/src/settings.rs:208-232` (bases), `:303-321` (curves), `considerations.rs:107-115, 270-365`, `score.rs:22-97`, `model.rs:71-130` | the ATUS population curve (V-1), the base weights (V-3), a need kept inside the Controller (V-4), and, after RP-b1 b3, an initiative gate `p = λ_init·Δt` whose λ_init is measured to reproduce today's 900 s behaviour |
| LM | one rhythm (60 world min, LDL r4) plus perceived change | `impl/ldl-daily-life` `936f91f8c` | the model's judgement over what it perceives; today it perceives only hunger and tiredness words |

**Finding F-MT-1.** No mechanism anywhere makes a Person *want* company, rest, food or work in a way that rises and
falls with what happens to them, except hunger and tiredness in `needs`. Social initiative in both baselines is a rate
(rule) or a population curve times a tuned weight (motivated). Converting it to a world-time rate (RP-b1) makes it
cadence-free but still hard-coded (E-6 form 5).

**Finding F-MT-2.** `motivated`'s decision is per-consult random: `Draw::salted(MOTIVATED_SALT, seed, observation)`
(`model.rs:84`) keys the draw on the Observation, whose instant is the consult's. Two cadences therefore draw
differently even in the same state. Cadence invariance can only hold in expectation, and only via an explicit
Δt-scaled gate.

**Finding F-MT-3.** Traits exist but drive almost nothing. `entities/person-attributes/attributes/psychology.yaml`
declares the Big Five as five-step `level` attributes (`core.extraversion` …, `facets: [decision, prompt]`,
`mutability: evolving`). Only `motivated`'s authored `Attribute(i)` table (`considerations.rs:142-166`, default
empty) and LM prompts read them. No population profile samples them (`entities/populations-us/populations/
san-diego-county.yaml` covers sex, age, ancestry and appearance only).

**Finding F-MT-4 (MatrAIx is already in tree).** `entities/attributes-matraix` imports the MatrAIx Persona-8B
schema (MIT, upstream commit `3633d8da`, `NOTICE`): 1 290 upstream dimensions, of which the MIT-licensed subset is
loaded. It includes 30 IPIP-NEO-style Big Five facets (`personality-big-five.yaml`: `big5_gregariousness`,
`big5_activity_level`, …), 34 character traits, 46 values and motivation dimensions, `mbti_type` as a **16-value
category** with `mutability: fixed`, and `lstyle_social_battery` (`strong-introvert` … `strong-extrovert`). Its
mapping sends `core.extraversion` ← `big5_gregariousness`. Its population priors are the synthesis graph's node
priors, and **`mbti_type`'s prior is uniform, 0.0625 for each type** (`populations/matraix-world-priors.yaml:2394`).
It is not population data.

**Finding F-MT-5 (MatrAIx 1M coreset licence, checked 2026-12-13).** The coreset `MatrAIx2026/MatrAIx_Persona_1M`
on Hugging Face (999 847 personas, 10 Parquet shards, 1 290 attributes packed in 645 bytes per row) is licensed
`matraix-research-only`: "non-commercial research use only". Use "in a commercial product or paid hosted service is
not permitted", subsets "inherit these terms", and several upstream sources carry their own terms (CC BY-SA 4.0,
ODbL, NORC GSS terms, CC BY-NC 4.0). MineWorld is MIT (`LICENSE`, `Cargo.toml` `license = "MIT"`). **The coreset
cannot be vendored, nor can figures derived from it be committed as a population profile, without breaking the
licence of anything a user builds on MineWorld.** The schema, already imported, is MIT and stays usable (§5, Q-MT-3).

**Finding F-MT-6.** Body states needed as inputs exist or are frozen: hunger (unitless or kcal reserve, `needs`,
ARC-370), tiredness and, under PS-1's `three-process`, KSS sleepiness (frozen; C1 committed on `impl/ps1-sleep-pressure`).
Stress is specified (AF-1, `person-states.md` §5) but not built.

**Finding F-MT-7.** Population profiles are one per world (`authoring/attributes/src/config.rs:16-19`,
`profile: Option<String>`). A world that samples appearance from `san-diego-county` cannot also sample trait scores
from another pack's profile without copying it (§5.2, Q-MT-4).

### 1.2 What the operator's direction changes in the frozen and agreed documents

| Document | Item | Change proposed here | Owner of the amendment |
| --- | --- | --- | --- |
| `audit-emergence.md` Q-EM-8 (approved) | "loneliness … into world packs (needs catalog `social`)" | Q-EM-8's intent holds (out of the Controller, perceived by every Controller kind). Its placement changes: psychological needs are owned by `motivation`, physiological ones stay in `needs` (§3.1, Q-MT-1) | this plan, on the operator's ruling |
| `person-model.md` §5 | "needs becomes a catalog … a world can add `social`, `esteem`, `autonomy`, `competence`" | Physiological needs stay in `needs`. SDT/belonging needs go to `motivation`'s catalog (§3) | same |
| `pr-research-parity.md` §5.4 RP-b2 (not frozen) | social λ calibrated to ATUS 0.58 h via Little's law | **Withdrawn** (Q-MT-7). ATUS socialising becomes a held-out evaluation target for motive-driven people (E-6), never a calibration target for `rule`'s dice | RP owner, on the ruling |
| `pr-research-parity.md` §5.3 RP-b1 (frozen, in flight) | motivated's λ_init gate | Kept for the legacy choice rule only. Under the motive choice rule there is no gate (§4.3) | MT-3 |
| `audit-emergence.md` V-1, Q-EM-7 | ATUS curves an optional "habit prior", off in research arms after a circadian body pack exists | PS-1's `three-process` is that body pack for sleep. MT-3 turns the curves off by default under the motive choice rule | MT-3 |

## 2. Literature and open implementations (what each teaches; reuse comparison)

Marked *(known text, not re-read)* where the author relied on the published work without re-reading it this session,
and *(secondary)* where only an abstract or a review was read. The PR designs re-read the load-bearing ones and pin
pages.

### 2.1 Need dynamics

| Source | What it gives us | Used for |
| --- | --- | --- |
| Hull 1943, *Principles of Behavior*; Keramati & Gutkin 2014, *eLife* 3:e04811 (homeostatic reinforcement learning) *(known text)* | Drive is the distance of an internal state from its setpoint. An act's value is the drive reduction it causes. Deficits rise with time and fall with consumption | the common form of every motive: a state relaxing toward a setpoint, an urge that is a function of the deviation |
| Cabanac 1992, *J Theor Biol* 155:173 ("pleasure, the common currency"); Levy & Glimcher 2012, *Curr Opin Neurobiol* 22:1027 *(known text)* | Different needs are compared on one internal scale | intensities on one 0 … 1 000 scale, so a Controller can compare hunger with loneliness |
| Baumeister & Leary 1995, *Psych Bull* 117(3):497 (the need to belong) *(known text)* | Belonging is a need with deprivation effects, satiation and substitution: frequent, pleasant contact satisfies it with diminishing returns | the social motive is a deficit that contact reduces, with satiation |
| Cacioppo & Hawkley 2009, *Trends Cogn Sci* 13(10):447; Cacioppo & Cacioppo 2018, *Adv Exp Soc Psychol* 58:127 (evolutionary theory of loneliness) *(known text)* | Loneliness is an aversive signal, like hunger, that motivates reconnection | the felt word "lonely" as a perceived state, not a trait |
| Tomova et al. 2020, *Nat Neurosci* 23:1597 ("acute social isolation evokes midbrain craving responses similar to hunger") *(known text)* | 10 h of isolation produced craving for social contact comparable to the craving for food after 10 h of fasting | the default rise time of the social deficit, on the same scale and order as hunger |
| Altman 1975, *The Environment and Social Behavior* (privacy regulation) *(known text)* | People regulate contact toward a desired level: too little and too much contact are both aversive (a dialectic, homeostatic boundary process) | one **signed** social balance: below the setpoint wants company, above it wants solitude |
| Hall 2018, *J Soc Pers Relat* 36(5):1472 (communicate bond belong theory) *(known text)*; Hall & Merolla 2020, *J Soc Pers Relat* 37(6):1799 | Social energy is a homeostatic resource: interaction both satisfies belonging and spends energy, and time alone restores it | contact moves the balance toward "enough"; time alone moves it back |
| Leikas & Ilmarinen 2017, *J Pers* 85(5):727 ("Happy now, tired later?") *(known text)* | Extraverted behaviour raises mood at once and fatigue about three hours later, for introverts and extraverts alike | the default time to "had enough company" (≈ 3 h of contact for a midpoint person) |
| Eysenck 1967, *The Biological Basis of Personality*; Srivastava, Angelo & Vallereux 2008, *J Res Pers* 42:1613; Lucas, Le & Dyrenforth 2008, *J Pers* 76(3):385 *(known text)* | Introverts are more easily over-stimulated. Extraverts spend somewhat more time socialising (small to moderate effects) | E–I modulates the two time constants (alone rise, contact fall); the size is authored and later calibrated (§3.4) |
| Ryan & Deci 2000, *Am Psych* 55(1):68 (SDT) *(known text)* | Autonomy, competence and relatedness, unordered | relatedness = the social motive; competence and autonomy are later catalog entries |
| Steel & König 2006, *Acad Manage Rev* 31(4):889 (temporal motivation theory); Steel 2007, *Psych Bull* 133(1):65 *(known text)* | Motivation = expectancy × value / (1 + impulsiveness × delay). Conscientiousness correlates about −0.6 with procrastination | the commitment motive (work, appointments): urgency rises as the deadline nears, value includes the sanction a Person has perceived (MT-4) |
| Berlyne 1960, *Conflict, Arousal and Curiosity*; Bench & Lench 2013, *Behav Sci* 3(3):459 (the function of boredom) *(known text)* | Curiosity and boredom drive exploration when the environment is familiar | the novelty motive (MT-5) |
| Schachter 1959, *The Psychology of Affiliation*; Taylor et al. 2000, *Psych Rev* 107(3):411 (tend and befriend) *(known text)* | Anxiety and stress raise the desire for affiliation | how stress (AF-1) shifts the social motive (§6) |

### 2.2 Drive and urge architectures for agents (reuse comparison, REUSE_POLICY)

| Candidate | What it is | Licence / form | Fit | Decision |
| --- | --- | --- | --- | --- |
| **PSI theory** (Dörner 1999, *Bauplan für eine Seele*) and **MicroPsi** (Bach 2009, *Principles of Synthetic Intelligence*, OUP) | Demands as tanks with leakage (fuel, water, intactness, affiliation, certainty, competence). An urge is the deviation from the target. A motive is chosen by urgency × expected satisfaction, with a **selection threshold** (hysteresis) so the current motive is kept unless another clearly exceeds it | MicroPsi2: Python, **MIT** ("All parts of MicroPsi2 are under MIT license", `license.txt`, read 2026-12-13); a node-net runtime | The concepts fit exactly. The runtime is a Python node-net simulator with its own scheduler: adopting it would put MineWorld inside its execution model (CLAUDE.md §4 rule 16) | **adapt the model, not the code**: demand-as-relaxing-state, urge, selection threshold. No dependency |
| **The Sims motives** (Wright; GDC talks) *(known text)* | Motive bars decaying over time, objects "advertising" motive gains, an attenuation curve per motive | proprietary game; design documented publicly | The advertisement table is the right shape for "which act serves which motive" | **adopt the pattern** as Controller data (`serves`, §4.2) |
| **Utility AI / Infinite Axis** (Dill & Mark, GDC 2010–2015) | already `motivated` | design pattern | in use | **keep** as the `utility` choice rule |
| **Concordia** (Google DeepMind) and D2A (Wang et al., arXiv 2412.06435) | LM-agent framework; D2A is desire-driven activity choice | Apache-2.0, Python (licence read 2026-12-13) | LM-side and prompt-based; desires live in the agent, not in the world | **rejected** as a world mechanism (E-8: needs must be world state every Controller perceives). D2A's desire set informs the catalog |
| Humanoid Agents (Wang et al., arXiv 2310.05418) | basic needs, emotion, closeness for LM agents | Python | needs updated by LM judgement, not by explicit rules | rejected (E-2); a catalog reference |
| AgentSociety (Piao et al., arXiv 2502.08691) | Maslow-ordered needs, reprioritised by events | Python | a fixed hierarchy (person-model §5 rejects it) | rejected; prepotency stays Controller data |
| BDI (Rao & Georgeff 1995) | beliefs, desires, intentions | pattern | an intention is Controller-side state; not needed for the first stages | later (M5 prospective memory) |

**Conclusion.** No library gives us lazy, integer, fact-reduced need states inside a server-authoritative world. The
models are adopted (homeostatic relaxation, PSI urges and selection threshold, Sims advertisements, TMT for
deadlines). The code is our own, a small System Pack and decision models, because each candidate either owns the
execution model or keeps needs inside the agent. One DEP record states this rejection (REUSE_POLICY).

### 2.3 MBTI as a trait set, and its correspondence to the Big Five

- **Continuous, not 16 types.** MBTI preference scores are continuous and unimodal, not bimodal (Bess & Harvey 2002,
  *J Pers Assess* 78(1):176 *(known text)*). Type dichotomisation is unreliable near the midpoint: about half of
  people change at least one letter on retest within weeks (Pittenger 1993, *Rev Educ Res* 63(4):467; Pittenger 2005,
  *Consult Psychol J* 57(3):210 *(known text)*). Four signed scores keep the information and drop the artefact. A
  16-type label is a derived view (the signs), never stored.
- **McCrae & Costa 1989**, *J Pers* 57(1):17 ("Reinterpreting the Myers-Briggs Type Indicator from the perspective
  of the five-factor model") *(known text, not re-read; correlations to be re-read and pinned by MT-1 C1)*, in a
  sample of 267 men and 201 women: E–I with NEO Extraversion |r| ≈ 0.74 (men) / 0.69 (women); S–N with Openness
  ≈ 0.72 / 0.69; T–F with Agreeableness ≈ 0.44 / 0.46; J–P with Conscientiousness ≈ 0.49 / 0.46; no index captured
  Neuroticism. Furnham 1996, *Pers Individ Dif* 21(2):303, replicated the pattern *(secondary)*.

**Crosswalk (the trait binding's reference, §5.3).** Signs are stated with MineWorld's axis convention (§5.1:
positive = E, N, F, P).

| MBTI axis (MineWorld id) | Big Five (McCrae & Costa 1989) | `core` attribute today | MatrAIx dimensions (in tree, MIT schema) | Motive it modulates (stage) |
| --- | --- | --- | --- | --- |
| `traits-mbti.ei` (+ = Extraversion) | Extraversion, r ≈ +0.7 | `core.extraversion` (level) | `big5_gregariousness`, `big5_activity_level`, `big5_assertiveness`, `big5_cheerfulness`, `big5_friendliness`, `big5_excitement_seeking`; `lstyle_social_battery`; the E/I letter of `mbti_type` | social balance: alone rise and contact fall time constants (MT-1) |
| `traits-mbti.sn` (+ = Intuition) | Openness, r ≈ +0.7 | `core.openness` | `big5_imagination`, `big5_intellect`, `big5_artistic_interest`, `big5_adventurousness`, `big5_liberalism`, `big5_emotionality`; the S/N letter | novelty motive rise (MT-5) |
| `traits-mbti.tf` (+ = Feeling) | Agreeableness, r ≈ +0.45 | `core.agreeableness` | `big5_sympathy`, `big5_cooperation`, `big5_altruism`, `big5_trust`, `big5_modesty`, `big5_morality`; the T/F letter | partner choice weight on regard (a Controller curve, MT-3) |
| `traits-mbti.jp` (+ = Perceiving) | Conscientiousness, r ≈ −0.5 | `core.conscientiousness` | `big5_orderliness`, `big5_self_discipline`, `big5_dutifulness`, `big5_achievement_striving`, `big5_cautiousness`, `big5_self_efficacy`; the J/P letter | commitment motive: TMT impulsiveness (MT-4) |
| — (no MBTI axis) | Neuroticism | `core.neuroticism` | `big5_anxiety`, `big5_anger`, `big5_depression`, `big5_self_consciousness`, `big5_immoderation`, `big5_vulnerability`; attachment anxiety and avoidance (MatrAIx Relationships group) | stress reactivity (AF-1, `affect`), mood baseline (health-affect §6) |
| — | — | — | values (46), worldview (67), risk and decision (7: risk tolerance, decision style, need for closure) | later motives and Stances; no binding proposed |

## 3. The motivation model

### 3.1 Ownership: who owns which state

```text
traits (kind i/ii)       attributes         traits-mbti.{ei, sn, tf, jp}  (Entity Pack declarations, owner attributes)
body states (kind iii)   needs              hunger, tiredness / sleepiness (PS-1)          — physiology
                         affect (AF-1)      stress, mood                                   — affect
psychological needs      motivation (new)   social balance (MT-1); novelty (MT-5); competence, autonomy (later)
urges (derived)          motivation         one intensity per motive, 0 … 1 000, lazy, never stored
choice                   Controller         compares urges by its declared choice rule (data)
```

- `motivation` **owns** only the psychological needs nobody else owns (the social balance first) and the
  **derivation** of urges. It never writes another pack's state. It reads hunger and sleepiness through `needs`'
  published pure functions (health-affect §1.3's pattern: `health` reads `Needs` and calls needs' own `overrun_at`),
  traits through `attributes`' published read handle, and stress through `affect`'s published value once AF-1 exists.
- An **urge** is not a second copy of hunger. It is the motivation pack's *declared mapping* from an owner's state to
  the common 0 … 1 000 scale (Cabanac 1992), computed when read. Changing the mapping changes no owner's state.
- Physiology stays in `needs` because its rules are bodily (kcal, Process S). Belonging, novelty, competence and
  autonomy are psychological: their rises and falls are reductions of social and situational facts and depend on
  traits. Putting them in `needs` would make the body pack depend on `conversation`, `group-activity` and
  `attributes`. This is a change to Q-EM-8's placement, not to its intent (Q-MT-1).

### 3.2 The motive catalog (data, `configure/motivation.yaml`)

Every motive is a declared entry. Two forms exist:

| Form | State | Rule | Example |
| --- | --- | --- | --- |
| **owned** | a level the pack folds from facts and time | relaxes toward a target that depends on the Person's situation, with a time constant that depends on traits | `social` (MT-1), `novelty` (MT-5) |
| **derived** | none of its own | `urge = curve(input)`, the input an owner's published value | `food` ← `needs` hunger (MT-1); `sleep` ← `needs` sleepiness (three-process) or tiredness (linear) (MT-1); `commitment` ← the Person's own next Commitment and walk time, with TMT (MT-4) |

Each entry declares its id, form, inputs, parameters with defaults, bounds and sources, the band thresholds that make
its felt words, and its words (ARC-129 labels). A world removes a motive by leaving its entry out; it removes all of
them by not installing the pack. No motive is named in Rust code outside its own reducer module, so a new motive is a
new catalog entry plus, for an owned form, one reducer (CLAUDE.md §4 rule 5).

### 3.3 Dynamics of an owned motive: exponential relaxation

Between two facts that concern the Person, an owned level `x` relaxes toward a target `x*` set by the situation:

```text
x(t) = x* + (x(t₀) − x*) · 2^(−(t − t₀) / h)        h = half-life, seconds, from traits and situation
```

This is the homeostatic form of §2.1 (Hull; Keramati & Gutkin) and the same law as `sleep`'s recovery
(`systems/sleep/src/recovery.rs`, integer half-life table). It is closed form, so a level at any instant is a pure
function of the last fact's state and the elapsed time: **nothing is integrated per tick, per observation or per
consult**. Its inverse (the first instant a level reaches a value) is found exactly by integer bisection over the
monotone forward function, because between facts the level is monotone.

### 3.4 The social balance (MT-1)

One signed level `b ∈ [−1 000, +1 000]` per Person (Altman 1975; Hall 2018):

| Situation (from facts) | Target `b*` | Half-life | Default (midpoint person, `ei = 0`) | Source |
| --- | --- | --- | --- | --- |
| alone (no contact episode open) | +1 000 (wanting company) | `h_alone(ei)` | 6.3 h: from 0, `b` reaches the `lonely` band (+600) after ≈ 8.3 h alone | Tomova et al. 2020 (craving after 10 h comparable to hunger after 10 h fasting); the hunger analogy places "lonely" at a day's waking stretch without contact |
| in contact (a contact episode open) | −1 000 (had enough) | `h_contact(ei)` | 1.5 h: from +600, `b` reaches the `had-enough` band (−600) after ≈ 3.0 h of contact | Leikas & Ilmarinen 2017 (fatigue ≈ 3 h after extraverted behaviour) |

**Trait modulation (declared binding, §5.3).** `h_alone = h₀_alone · 2^(−k_alone · ei)` and
`h_contact = h₀_contact · 2^(+k_contact · ei)`, `ei ∈ [−1, +1]`. A strong extravert gets lonely faster and tires of
company more slowly; a strong introvert the reverse (Eysenck 1967; Srivastava et al. 2008). Defaults `k_alone =
k_contact = 1` (a factor of 2 each way at the poles) are **authored** and labelled as such. They are calibrated later
against the time-use socialising share by extraversion (Lucas et al. 2008 report effects in the small-to-moderate
range), with calibration and evaluation targets disjoint and pre-registered (E-6).

**Contact episodes (facts only).** The Person is in contact while `conversation` holds a conversation of theirs open
(`conversation-started { speaker, listener }` … `conversation-ended`, whose silence, farewell and length closings are
`conversation`'s own world rules, CC-a) or while they are a member of a group activity (`joined-group-activity` /
`group-activity-started` … `left-group-activity` / `group-activity-ended`). `motivation` reduces these facts; it
invents no "linger" of its own. Co-presence without talk is not contact in MT-1 (Q-MT-12).

**Urges.** `company = max(0, b)` and `solitude = max(0, −b)`: two urges from one state. `solitude` is what makes an
introvert end a conversation or leave a gathering; `company` is what makes anyone seek one. Neither rate nor time of
day is a literal for a behaviour: how often a Person seeks company and how long they stay follows from `ei`, from what
happened (who talked to them) and from the other motives competing (E-6).

**Felt words (bands, owner parameters):** `company` reads `content` (< 300), `wanting-company` (300 … 599), `lonely`
(≥ 600); `solitude` reads `content`, `had-enough-company`, `craving-solitude` at the same thresholds on `−b`. Momentary loneliness is measured
by single experience-sampling items such as "right now I feel lonely" (e.g. van Roekel et al. 2015, *J Res Adolesc*
25(4):594 *(secondary)*); no validated momentary scale for the solitude side exists, so the thresholds are authored.

### 3.5 Derived urges from body states (MT-1)

| Motive | Input (owner) | Curve default | Anchor |
| --- | --- | --- | --- |
| `food` | `needs` hunger level, or reserve deficit `1 − N/C` under `food-energy` | 0 → 0, `hungry` word threshold → 500, `famished` → 900 | needs' own word thresholds (step-35 §5.5), so the felt word and the urge agree |
| `sleep` | `needs` KSS tenths (three-process) or tiredness (linear) | KSS 50 → 0, 65 (`sleepy`) → 500, 85 (`fighting-sleep`) → 900; linear: needs' tiredness words likewise | KSS anchors (Åkerstedt & Gillberg 1990), PS-1 §2.3 |

The curves are motivation's data. Under `three-process`, the circadian rise in the evening arrives through sleepiness,
so no Controller needs an hour curve (V-1, V-6, §7.3 of the audit).

## 4. How Controllers choose: the choice rule is data

### 4.1 One Observation for every Controller

`motivation` discloses one holder-only record, `motives` (MT-1, D-MT1-5): for each motive its intensity, band, word
and the server-rendered `felt` entry (PS-1's convention). `rule`, `drive`, `motivated`, LM seats, MCP agents and the
HUD read the same record. The LM prompt renders the `felt` words through PS-1's generic reader with no cognition edit.
Intensities are in the record for every Controller kind. The LM's rendering shows words, as for hunger.

### 4.2 The choice rule (decision-list data, `models: { drive: …, motivated: … }`)

```yaml
choice:
  rule: drive                 # drive | utility | legacy
  act_from_band: 3            # a motive drives an act only from this band up (0-based; bands are the owner's)
  precedence: [sleep, food, commitment, solitude, company, novelty]   # ties within a band (prepotency, data)
  keep_margin_bands: 1        # PSI selection threshold: an engaged act continues unless another motive is this many bands higher
  serves:                     # the Sims-style advertisement: which offered acts serve which motive
    company:  [talk, greet, approach, invite, join, door: { tags: [cafe, outdoor] }]
    solitude: [end-conversation, leave, door: { tags: [residential] }]
    food:     [eat, buy: { nourishes: true }, door: { tags: [cafe, shop] }]
    sleep:    [sleep, door: { tags: [residential] }]
    commitment: [commute, agenda]
```

- **`drive`** (the needs-comparing rule Controller; new model id, Q-MT-5): pick the motive with the highest band at or
  above `act_from_band`, ties by `precedence`; do the first offered act that `serves` it, ties by a time-free seeded
  hash of `(seed, person, offer id)`. If an engaged act (an own Process or open conversation that `serves` a motive)
  is under way, keep it unless the top motive's band exceeds the engaged one's by `keep_margin_bands`. **No dice.**
- **`utility`** (`motivated` under motives, MT-3): each option's considerations are `curve(urge)` for the motives it
  `serves`, multiplied by its existing perceived-input curves (familiarity, regard, weather); ATUS curves are off;
  selection is the highest score, ties as above. **No initiative gate and no per-consult draw** (F-MT-2).
- **`legacy`**: today's `motivated` (ATUS curves, λ_init gate) and today's `rule`: the declared baselines.

### 4.3 Cadence invariance by construction

**Construction.**

1. Every motive's band is a function of facts and time that changes only at instants the owner can compute:
   at a fact that concerns the Person, or at the next band crossing of a closed-form level. `motivation` discloses
   `next_change_at`, the earliest instant after `now` at which any band changes if no further fact occurs. A derived
   input that is not monotone between facts (KSS has circadian terms) is evaluated on a declared grid of world
   instants (default every 60 s from the epoch), so its band, too, changes only at instants that can be found
   exactly (MT-1 D-MT1-6).
2. A `drive` or `utility` decision is a function `D'(V(o))` of a **decision view** `V`: motive bands, the engaged
   act, the offered acts and their availability, the Person's place and the people present, and unanswered lines
   addressed to the Person. `V` contains no clock and no continuous quantity, and no draw keyed on the instant.
   A fact at instant `h` enters `V` from `h + 1` (one world second of perception latency, the latency RP-b1 already
   gives a reply), so a lattice consult that falls on `h` itself still sees the view before the fact.
3. Hosts consult a seat (a) on its lattice, (b) one world second after every fact the Person perceives (RP-b1's reply
   consult, generalised from addressed facts to perceived facts), and (c) at `next_change_at`. Consults of one seat at
   one instant merge into one; seats at one instant are ordered by roster (RP-b1 §5.2).
4. Every request the world accepts appends at least one fact (an accepted ActionIntent is recorded, INV-11).
5. Every change of what is offered to the Person is caused by a fact the Person perceives, or happens at an instant
   its owner discloses (for example `schedule`'s `agenda-changed` is a fact; a shift that becomes startable at its
   time must disclose that time). MT-2 audits every installed owner for availability that changes by time alone
   without either, and lists each as a bounded fix or as an explicit exception to the claim.

**Claim.** For any two lattice periods P₁ and P₂ (60, 300 and 900 s are tested), a world with only `drive` or
`utility` seats produces the same fact log.

**Proof.** Sort the instants of kinds (b) and (c). Between two consecutive such instants, no fact concerning the
Person enters `V`, no band changes and no offer changes (1, 2, 5), so `V` is constant. (Instants disclosed under 5
are consulted like (c).) Every lattice consult inside that open interval returns
`D'(V)`, the same request as the (b) or (c) consult that opened the interval. A request the world accepts yields a
fact, which is a new (b) instant. A request the world refuses yields no fact; the offered acts carry the same
availability that dispatch applies (ENGINEERING_RULES §8), so `D'` only picks available acts, and a re-submission
in the same `V` would be the same request with the same outcome. Hence the lattice adds no request that (b) and (c)
did not already make, at the same instant. By induction over the sorted instants, the logs are equal. ∎

**What is exact and what is not.** The fact log is exact. Latency from a band crossing to the act is 0 with (c)
(compared with up to one lattice period without it). The residual bias that RP-b1 §5.1 records for stateless seats
(a higher rung takes the consult) does not arise, because there is no per-consult exposure to lose. LM seats are not
covered by the claim: their consults are the 60-minute rhythm plus perceived change (Q-EM-1), and a band crossing is
a perceived change (the `feeling` trigger), so an LM Person's opportunities to act on a need are the same at every
rhythm. The 30/60/120 sweep of Q-EM-1 measures the rest.

**Frequency emerges.** For one isolated pair of midpoint people with nothing else to do, the time between
conversations is `T_alone(+300 → band 3) + T_contact + linger`, a closed form in `h_alone`, `h_contact` and the
bands; MT-2's acceptance compares the measured intervals with it. Change `ei` and the interval changes; change the
lattice and it does not.

### 4.4 LM people

They perceive the same `felt` words (PS-1 reader) and decide for themselves (E-5: described, not instructed). Nothing
in the prompt says what a word should make them do. A `lonely` crossing is a perceived change under E-4.

## 5. Traits: authoring and assignment

### 5.1 The trait pack is an Entity Pack: `entities/traits-mbti`

Four `quantity` attribute declarations (owner `attributes`, MODULE_SPEC §4.1), `unit: ratio, scale: 3, min: -1.000,
max: 1.000`, `visibility: learnable`, `mutability: evolving` (kind (ii): a development pack may later propose changes,
person-model §4):

| Id | + pole | − pole |
| --- | --- | --- |
| `traits-mbti.ei` | Extraversion | Introversion |
| `traits-mbti.sn` | Intuition | Sensing |
| `traits-mbti.tf` | Feeling | Thinking |
| `traits-mbti.jp` | Perceiving | Judging |

Each has a `perceived_as` band rendering ("outgoing", "reserved"), so others learn only words. The 16-type label is
a `derived` `band` attribute over the four signs (`traits-mbti.type`, for prompts and reports), never stored.

### 5.2 How values are assigned

1. **By the world spec (authored):** a person file's `attributes:` gives a value (`traits-mbti.ei: 0.6`) or a
   restriction (`{ between: [0.3, 1.0] }`), as for any attribute. An authored value is never re-drawn.
2. **By the generator (sampled):** the world's profile carries `normal` distributions for the four ids; the sampler
   draws them with the population seed (MODULE_SPEC §4.1), so the same world gives the same people under every run
   seed. LT-c's town generator (#844) already calls the sampler through its CLI, so a generated town gets traits with
   no generator change once its profile includes them.
3. **Population data.** The shipped profile is `traits-mbti/populations/us-adults-mbti.yaml`:
   - **Dichotomy shares** from the MBTI Manual's US national representative sample (Myers, McCaulley, Quenk &
     Hammer 1998, *MBTI Manual*, 3rd ed., CPP; n ≈ 3 009, 1996), as reproduced by CAPT: E 49.3 %, S 73.3 %,
     F 59.8 % (T by sex: men 56.5 % T, women 75.5 % F), J 54.1 %. **Status `verify`** until MT-1 C2 reads the
     table and pins it. A release refuses a reference world on a `verify` figure (MODULE_SPEC §4.1), so research
     worlds may use it and the reference worlds wait for the pin.
   - **Continuous form.** Each axis is `normal` with mean `μ = σ · Φ⁻¹(share of the + pole)` so that the share of
     positive scores equals the dichotomy share, and `σ = 0.4` (authored: about 1.2 % of draws beyond ±1 before
     clipping; Bess & Harvey 2002 support unimodality, not a value for σ). The T–F mean is given by sex.
   - **Not from MatrAIx.** MatrAIx's MBTI prior is uniform (F-MT-4), and its coreset cannot be committed (F-MT-5).
4. **A world may also use the Big Five or MatrAIx instead.** Only the trait binding (§5.3) changes.
5. **Profiles compose (MT-1, Q-MT-4).** `configure/attributes.yaml`'s `profile:` accepts a list. Profiles must cover
   disjoint attributes (`ProfileOverlap` otherwise), so a world samples appearance from `san-diego-county` and traits
   from `us-adults-mbti` with one population seed.

### 5.3 Swappable dimension sets: the trait binding

`motivation` never names a trait. Its configuration binds each **modulated parameter** to any attribute through a
declared mapping:

```yaml
# configure/motivation.yaml (excerpt)
traits:
  social.alone_half_life:   { attribute: traits-mbti.ei, map: { quantity: { exponent_per_unit: -1000 } } }
  social.contact_half_life: { attribute: traits-mbti.ei, map: { quantity: { exponent_per_unit: 1000 } } }
# a Big Five world instead:
#  social.alone_half_life:  { attribute: core.extraversion,
#                             map: { level: { very-low: 1000, low: 500, moderate: 0, high: -500, very-high: -1000 } } }
# a MatrAIx world: attribute: attributes-matraix.big5_gregariousness, same level map
```

`map` turns a `quantity` linearly, or a `level`/`category` by a table, into a per-mille exponent of 2 on the
parameter. An absent attribute gives exponent 0 (the midpoint person). Swapping MBTI for the Big Five or MatrAIx is
a configuration change; adding a new modulated parameter is a catalog change. Neither edits the pack's code
(Q-MT-10).

## 6. Institutions: fines raise stress, and stress shifts needs

All couplings run through facts, published values and Observations (ENGINEERING_RULES §23.3, Coleman's boat).

```text
governance  provision-enacted { lateness-fines }                                    (I: collective choice)
  └► employment  provision-applied; late-for-shift → wage-deduction-due { debtor: Bob }   (I: operational rule)
        ├► economy     money-transferred                                             (owner of money)
        ├► affect      stressor: wage-deduction-due → Bob's stress + load                 (AF-1; kind iii)
        │     └► motivation reads affect's published stress:                         (M: MT-4)
        │           social.alone_half_life ×  2^(−k_stress · stress)   (Schachter 1959: anxiety → affiliation)
        │           sleep urge input unchanged; needs' own AF-3 entry slows recovery     (owner: needs)
        └► motivation  commitment: TMT value += the perceived sanction                (M: MT-4)
              (a reduction of the wage-deduction-due fact in Bob's own stream, decaying with a declared half-life)
Bob's Observation: felt { stress: stressed, social: wanting-company, commitment: … }
  └► Bob's Controller: drive / utility / LM chooses (leave earlier for work; seek company; vote to repeal)
        └► governance  voted → provision-repealed …                                  (I)
```

- `motivation` never names `employment`, `governance` or fines in code: the commitment motive's value input is a
  catalog entry `{ fact: employment.wage-deduction-due, role: debtor, value_from: amount }`, and the stress input is
  `affect`'s published value, bound like a trait.
- An institution can act on motivation's parameters only through `motivation`'s own declared `while: provision.<id>`
  entries (person-model §6), e.g. paid leave changing the commitment value. No institution writes motive state.
- With `affect` uninstalled the stress modulator reads absent (exponent 0); with `motivation` uninstalled every other
  pack runs unchanged (E-7).

## 7. What RP-b1's rule-baseline work becomes (Q-MT-7)

| RP piece | Status | Becomes |
| --- | --- | --- |
| RP-b1 b1 `Consult::elapsed`, `PerHour`, `chance_ppm`, the Δt bound | in flight | **kept**: the `legacy` baselines need them, and `elapsed` stays the answer window |
| RP-b1 b2 `rule`'s chances as world-time rates (`λ = p₀/900 s`) | in flight | **kept as the declared random baseline** (E-6 null model, Q-EM-6). Its rates are inputs, named in every report. **No further tuning** |
| RP-b1 b3 `motivated`'s λ_init gate | in flight | **kept under `choice.rule: legacy` only.** Under `utility` the gate is not applied (§4.2) |
| RP-b1 b4 reply consults at fact + 1 s | in flight | **kept and generalised** by MT-2 to every perceived fact for `drive`/`utility` seats, plus `next_change_at` consults (§4.3 (b), (c)) |
| RP-b1's invariance evidence scripts (`evidence/research-parity/invariance.sh`) | in flight | reused by MT-2 at 60/300/900 s, with the stronger claim (equal fact logs, not equal expectations) |
| RP-b2 social λ calibrated to ATUS 0.58 h | designed, not frozen | **withdrawn.** ATUS socialising (0.58 h/person-day; 1.92 h among those who did) becomes a pre-registered **held-out evaluation** of motive-driven people (E-6), never a calibration target for dice. RP-b2's Little's-law decomposition `S = Λ·D̄` is reused as the analysis in MT-2's report |

## 8. Staged plan

| Stage | Content | Depends on | Size |
| --- | --- | --- | --- |
| MT-0 | this plan; operator rulings Q-MT-* | — | doc |
| **MT-1** | `entities/traits-mbti` (four axes, US profile `verify`); profile lists in `attributes`; `systems/motivation` with the catalog, the social balance (owned), `food` and `sleep` (derived), the trait binding, the `motives` record with `felt` and `next_change_at`. LM people feel it through PS-1's reader. **No Controller change; no bundled world adopts.** Design: [`pr-mt1-traits-social.md`](pr-mt1-traits-social.md) | PS-1 merged (`felt`) | 4 commits, 1 PR |
| MT-2 | the `drive` decision model; the choice rule as data; hosts consult on perceived facts and on `next_change_at`; cadence invariance 60/300/900 (equal logs); the pair-interval closed-form check | MT-1, RP-b1 merged | 1 PR |
| MT-3 | `motivated` under `choice.rule: utility`: motive considerations, ATUS curves off by default, no gate, no per-consult draw; V-3, V-4, V-5 removed from the utility rule; `legacy` kept as baseline | MT-2 | 1 PR |
| MT-4 | `commitment` motive (TMT, J–P binding, perceived sanctions); stress modulators (with AF-1) | MT-2; AF-1 for stress | 1–2 PRs |
| MT-5 | `novelty` motive (S–N binding); research worlds adopt `drive`/`utility`; pre-registered evaluation against ATUS (social share, sleep and meal hours) held out | MT-3 | 1 PR + content |
| MT-6 | MatrAIx binding as a composition (Big Five facets → the same parameters), and an optional, local, user-supplied MatrAIx coreset import for research use under its own licence (no committed figures) | MT-1; operator ruling Q-MT-3 | 1 PR |

**Step acceptance.** AC-MT-1 a world without `motivation` behaves identically at every stage. AC-MT-2 with `drive`
seats, the fact log is byte-identical at lattice 60, 300 and 900 s (MT-2). AC-MT-3 social contact frequency and
episode length differ by `ei` as the closed form predicts, with no rate literal in any Controller (MT-2). AC-MT-4 an LM
person perceives `lonely` and `had-enough-company` with no cognition edit (MT-1). AC-MT-5 swapping the trait binding
from MBTI to `core.extraversion` changes no code (MT-1). AC-MT-6 a fine raises stress and the commitment value, and
under `drive` the fined Person sets out earlier the next day; with `affect` and `motivation` uninstalled the world runs
(MT-4).

## 9. Gaps recorded

| ID | Gap | Placement |
| --- | --- | --- |
| G-MT-1 | Co-presence without talk (weak-tie contact, Sandstrom & Dunn 2014) is not contact | Q-MT-12; later catalog parameter |
| G-MT-2 | Partner choice (whom to seek) is Controller data over familiarity and regard; no "attachment" motive | MT-3; MatrAIx attachment dimensions later |
| G-MT-3 | The trait-modulation magnitudes `k` are authored until the calibration study | MT-5 pre-registration |
| G-MT-4 | MBTI population shares are `verify` until C2 reads the Manual; reference worlds wait | MT-1 C2 |
| G-MT-5 | A rejection is not a fact (G-PS-4), so a refused act does not change `V`; covered by offers carrying availability | §4.3 proof |
| G-MT-6 | The exponential half-life table is a second copy of `sleep`'s method | extract a shared helper only at the third user (CLAUDE.md §4 rule 11) |

## 10. Operator questions (recommendations first)

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-MT-1 | Psychological needs (social first) owned by a new `motivation` System Pack, physiology staying in `needs`, instead of Q-EM-8's "needs catalog `social`"? | **Yes.** Q-EM-8's intent (out of the Controller, perceived by all) holds. `needs` stays a body pack without dependencies on `conversation` and `attributes` |
| Q-MT-2 | MBTI as four continuous signed scores (`quantity ratio`, −1 … +1) in an Entity Pack `traits-mbti`, owned by `attributes`; the 16-type label derived, never stored? | **Yes** (Bess & Harvey 2002; Pittenger 2005) |
| Q-MT-3 | Population source: the MBTI Manual 1998 national sample shares (`verify` until read) with an authored σ; **do not** vendor the MatrAIx 1M coreset (`matraix-research-only`, non-commercial) nor commit figures from it; offer an optional local import for research only (MT-6) with a DEP record of the decision | **Yes.** The coreset's terms are incompatible with MIT distribution. MatrAIx's in-tree MBTI prior is uniform and not usable as data |
| Q-MT-4 | `configure/attributes.yaml` `profile:` accepts a list of disjoint profiles (MT-1)? | **Yes**: smallest change that lets generated towns sample traits beside appearance. Alternative: each world copies the MBTI block into its own profile (duplicated figures) |
| Q-MT-5 | The needs-comparing rule Controller is a **new model id `drive`** beside the dice `rule`, rather than a mode of `rule`? | **Yes**: `rule` stays the declared random baseline untouched (Q-EM-6); a reader never confuses the two in a report |
| Q-MT-6 | For `drive`/`utility` seats, hosts consult one world second after every perceived fact and at `next_change_at` (generalising RP-b1's reply consults)? | **Yes** (MT-2): it is what makes cadence invariance exact, and it is E-4's perceived change applied to every Controller kind |
| Q-MT-7 | Withdraw RP-b2's ATUS social calibration of the dice; ATUS socialising becomes a held-out evaluation target of motive-driven people? | **Yes**, per the operator's "no more tuning effort" into dice |
| Q-MT-8 | `motivated` under `utility`: ATUS curves off by default, no λ_init gate, no per-consult draw; today's behaviour kept as `legacy` | **Yes** (MT-3) |
| Q-MT-9 | One signed social balance (Altman 1975), giving `company` and `solitude` urges, rather than two independent states (loneliness, social fatigue)? | **Yes**: one state, one set of facts, and conversation length and frequency both follow from it |
| Q-MT-10 | MatrAIx ("persona 8.3b") dimensions are added later as a trait binding (Big Five facets, attachment, risk), with no change to the motivation pack? | **Yes**: the binding is designed for it (§5.3, crosswalk §2.3) |
| Q-MT-11 | The LM prompt renders motives as `felt` words only, not intensities, as for hunger? | **Yes** (E-5; same Observation for all, rendering is interface) |
| Q-MT-12 | MT-1 counts only talk and group activity as contact, not mere co-presence? | **Yes**; co-presence as a later parameter with a citation |
| Q-MT-13 | Default half-lives: alone 6.3 h (lonely after ≈ 8.3 h), contact 1.5 h (had enough after ≈ 3 h), trait factor 2× at the poles (authored, to be calibrated)? | **Yes**, labelled authored where not cited |
