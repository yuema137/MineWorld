# PR MT-1: MBTI traits as continuous scores, and a motivation pack whose first need is company

## DESIGN FROZEN

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议，审过即定稿" ("all as
recommended; final once reviewed"). Q-MT-1 … Q-MT-13 were answered as recommended (`motivation.md` §10). The red team
passed r1 (head `e24e54115`) PASS-WITH-NITS (`/Users/yuema137/mineworld-worktrees/_reviews/849-20261213.md`). This
revision (r2) folds C1–C5, N1–N7 and the mutants M-A … M-C in (§0). The operator's further ruling of the same day on
when a Person thinks (`ENGINEERING_RULES.md` §23 E-4, amended in this PR) leaves MT-1's scope unchanged: MT-1 changes
no Controller and leaves the interim rhythm as it is (§1.4).
**Frozen scope:** §§1–6. Progress, evidence and bounded discoveries (§7) stay writable.
**Lifecycle:** `DESIGN FROZEN` r2 (2026-12-13). Implementation needs a fresh session, the filled execution contract
(§6), and PS-1 merged.
**Step:** [`motivation.md`](motivation.md), stage MT-1 (AGREED DIRECTION r2).

## 0. Red-team conditions and nits, and where each is folded in

| Item | Where |
| --- | --- |
| C1 `next_change_at` must not be in the Observation (E-9) | Removed from the `motives` record. It becomes the published pure function `next_band_change` (D-MT1-6), read only by hosts on MT-2's host-only scheduling channel. I-MT1-5 and I-MT1-6 rewritten; mutant M-A |
| C2 contact roles as data | `contact_from` declares the person paths per fact, checked against the owner's published fact schema at load (D-MT1-3); mutant M-B |
| C3, C4 | step plan §4.2–4.3 (MT-2, MT-3); MT-1 discloses bands so `utility` can read them |
| C5 sampler tolerance | stratified quantiles audited; T-3 tolerance from it (D-MT1-2, T-3) |
| N2 trademark | `traits-mbti` README and NOTICE (§1.3) |
| N3 T–F without sex | pooled fallback row (D-MT1-2) |
| N7 half-lives | "authored, informed by" in the schema (D-MT1-3) |
| M-C needs arithmetic duplicated | mutant M-C, T-12 under `food-energy` |
**Audit base:** `origin/main @ 8167836a2`. Worktree `/Users/yuema137/mineworld-worktrees/design-motivation`,
branch `docs/pr-design-motivation-traits`.
**Depends on:** PS-1 merged (`pr-ps1-sleep-pressure.md`, FROZEN; C1 on `impl/ps1-sleep-pressure @ ceb2c24af`).
MT-1 uses PS-1's `felt` convention and its generic LM, HUD and MCP readers. It uses sleepiness when a world runs
`three-process`. Without PS-1 merged, MT-1 does not start (§6 stop conditions).
**Binding:** `CLAUDE.md` §4; `ENGINEERING_RULES.md` §23 (E-2, E-3, E-6, E-7, E-8, E-9); `CORE_CONCEPTS.md` INV-4,
INV-11, INV-15, §4.5; `MODULE_SPEC.md` §4.1 (attributes, profiles); ARC-61/63 (configure), ARC-86 and ARC-284 (lazy
values), ARC-129 (labels), the PS-1 `felt` ARC.

---

## 1. Goal

### 1.1 Outcome

1. A Person can have four **MBTI axis scores**, continuous from −1 to +1, authored in a person file or sampled from a
   cited population profile. The 16-type label is a derived view.
2. A new System Pack **`motivation`** owns each Person's **social balance**, which rises toward wanting company while
   alone and falls toward having had enough while in contact, at rates set by the Person's E–I score. It derives
   **urges** for `company`, `solitude`, `food` and `sleep` on one 0 … 1 000 scale, from its own state and from
   `needs`' published values.
3. The Person **feels** them: the holder-only `motives` record carries intensities, bands and words, and a `felt`
   list that PS-1's generic readers render. An LM person reads "I notice how I feel: company: lonely" with no
   cognition edit.
4. The trait set is **swappable**: the pack names no MBTI axis in code; a configuration binding maps any attribute
   (MBTI, `core` Big Five, MatrAIx facets) to the parameters it modulates.

No Controller decides differently in MT-1 (MT-2 adds `drive`). No bundled world installs the pack.

### 1.2 Integration checkpoint (observable, real binary)

A test world `systems/motivation/tests/worlds/pair/` with two people, Ivy (`traits-mbti.ei: -0.8`) and Ed
(`+0.8`), each with a home and a shared café; scripted controllers (the existing scripted-intent test seat) that talk
at given instants.

`mineworld run` → 07:00 day 1 → both alone; at each hour, `mineworld observe` shows Ed's `company` urge ahead of
Ivy's and both match the closed-form reference to ±1 → at 13:00 they talk, the conversation opens
(`conversation-started`), and both balances fall, Ivy's faster → Ivy's word reaches `had-enough-company` before
Ed's → silence ends the conversation (`conversation-ended`) and both rise again → kill at 15:17 and resume → every
disclosed value and the published `next_band_change` equal the uninterrupted run's → the same world observed every 60, 300 and
900 s shows identical values at shared instants and an identical fact log. `run --cognition` with a recorded LM
cassette shows the `feeling` trigger firing at Ed's `lonely` crossing with the server-rendered words.

### 1.3 In scope

| Path | Change |
| --- | --- |
| `entities/traits-mbti/` (new Entity Pack) | `pack.yaml`; `attributes/mbti.yaml` (four `quantity` axes and the derived `type`); `populations/us-adults-mbti.yaml`; `labels/zh_Hans.yaml`; `README.md` (human orientation, with the trademark line, N2); `NOTICE` (the same line); `SOURCE.md` (the population sources read, with pages) |
| `authoring/attributes/src/{config.rs, profile/…, sample/…}` | `profile:` accepts one id or a list; profiles must cover disjoint attributes (`ProfileOverlap`); the sampler resolves each attribute from the profile that covers it, with the one population seed (Q-MT-4) |
| `systems/motivation/` (new System Pack) | `Cargo.toml`; `src/{lib.rs, catalog.rs, interactions.rs, social.rs, derived.rs, binding.rs, half_life.rs, component.rs, disclose.rs, next_change.rs, system.rs, codec.rs}`; `labels/zh_Hans.yaml`; `tests/` (§4) and `tests/worlds/pair/` |
| `systems/needs/src/{level.rs, lib.rs}` | **only** making already-existing pure functions `pub` if they are not, so that `motivation` reads hunger and sleepiness through needs' own arithmetic (health-affect §1.3 precedent). No behaviour change, no version change |
| `systems/installed/` | register `motivation` (installed, inert unless a world lists it) |
| docs | `MODULE_SPEC.md` (§4.1 profile lists; a new `motivation` pack section; the `motives` record in the felt-states section); `docs/reference/interaction-list.md`; the generated configure schema; one ARC; one DEP; `docs/decisions/INDEX.md`; `systems/README.md` row |

### 1.4 Non-goals

- No Controller change (`rule`, `motivated`, LM decision logic, `drive`): MT-2, MT-3.
- No host consult on `next_band_change` or on perceived facts, and no host-only scheduling channel: MT-2. MT-1 only
  publishes the pure function.
- No change to when anyone thinks: the interim rhythm (LDL's `cadence_minutes`, the in-process lattice) keeps its
  current default in MT-1. Under the operator's E-4 ruling it goes off by default in MT-2, which delivers the
  felt-crossing and activity/Commitment occasions to every Controller kind (`motivation.md` §4.5).
- No `commitment` or `novelty` motive and no stress modulator: MT-4, MT-5.
- No bundled world adopts `motivation` or `traits-mbti`; no golden changes.
- No MatrAIx coreset data (F-MT-5). The binding to MatrAIx facets is shown in a test fixture only.
- No kernel change; no new `CORE_CONCEPTS` term ("motive" and "urge" are this pack's vocabulary, defined in its
  MODULE_SPEC section, as `provision` is governance's).

### 1.5 Invariants

- **I-MT1-1 (removal).** A world that does not list `motivation` behaves and encodes byte-identically to the base
  build: every fact, value and Observation. A world that lists `traits-mbti` without `motivation` gains only the
  attribute values.
- **I-MT1-2 (single ownership).** `motivation` writes only its own component. It reads `needs`' `Needs`, `attributes`'
  `Traits` and the conversation and group-activity facts; it emits no fact while running, only its configured genesis
  fact (`motivation-interactions-configured`).
- **I-MT1-3 (lazy, closed form).** Every disclosed value at instant `t` is a pure function of the configured catalog,
  the component as last reduced, the Person's traits, the owners' published values and `t`. Nothing is integrated per
  tick, observation or consult. Observing never writes.
- **I-MT1-4 (integers).** No float in the pack (`#![deny(clippy::float_arithmetic)]`, as `motivated`).
- **I-MT1-5 (perceivable, E-3, E-9).** The record is holder-only. It contains the Person's own present states only:
  no other Person's motive and **no prediction** of any kind.
- **I-MT1-6 (`next_band_change` is host-only).** `motivation` publishes the pure function
  `next_band_change(view, person, at) -> Option<WorldTime>`: the first instant after `at` at which one of the
  Person's bands changes absent new facts, or `None` within the horizon (48 h). It is never disclosed and never
  part of any record, Observation, render or label. MT-2's host-only scheduling channel calls it, and MT-2's lint
  covers every decision model and adapter.
- **I-MT1-7 (no trait in code).** No MBTI, Big Five or MatrAIx identifier appears in `systems/motivation/src`. Traits
  enter only through the binding (§2, D-MT1-4).
- **I-MT1-8 (restart).** Kill and resume at any instant gives the uninterrupted run's disclosures.

## 2. Design

### D-MT1-1 · The trait pack `traits-mbti`

```yaml
# entities/traits-mbti/attributes/mbti.yaml
format: 1
attributes:
  ei:
    group: psychology
    facets: [decision, prompt, motivation]
    prompt_rank: 300
    kind: { quantity: { unit: ratio, scale: 3, min: -1.000, max: 1.000 } }
    visibility: learnable
    mutability: evolving
    label: Extraversion–Introversion
    phrase: "{value} on extraversion (−1 introverted … +1 extraverted)"
    perceived_as: { bands: [ { below: -0.5, words: reserved }, { below: 0.5, words: even-tempered in company },
                             { words: outgoing } ] }
    since: 1.0.0
  sn: …   # + Intuition, − Sensing;   perceived_as: practical / — / imaginative
  tf: …   # + Feeling,   − Thinking;  perceived_as: matter-of-fact / — / warm
  jp: …   # + Perceiving, − Judging;  perceived_as: orderly / — / spontaneous
  type:
    group: psychology
    facets: [prompt]
    kind: { category: [intj, intp, entj, entp, infj, infp, enfj, enfp, istj, isfj, estj, esfj, istp, isfp, estp, esfp] }
    visibility: learnable
    mutability: derived
    derive: { projection: signs }   # see below
    label: MBTI type
    since: 1.0.0
```

- **Signs to type.** `derive:` today offers `age`, `band` and `projection` (owner code). `type` is a function of four
  attributes, which `band` cannot express. Two options: (a) `projection` owned by `attributes` with a small, general
  derive form `signs { of: [a, b, c, d], letters: [[I, E], [S, N], [T, F], [J, P]] }` (a value of zero takes the
  first letter); (b) omit `type` from MT-1. **Chosen: (a)**, if it is ≤ 80 lines in the model crate with its tests;
  otherwise (b), recorded as a bounded deviation. `type` has no consumer in MT-1 but prompts and reports.
- **Why `learnable`, not `perceivable`.** Others learn a coarse word by acquaintance (`perceived_as`), as for the
  Big Five today (`psychology.yaml`).
- **No `core` change.** `core.extraversion` etc. stay as they are. A world uses MBTI, Big Five or both; the binding
  chooses which one modulates motives.

### D-MT1-2 · The population profile and profile lists

`entities/traits-mbti/populations/us-adults-mbti.yaml`, `covers: adults`:

```yaml
sources:
  mbti-manual-1998:
    cite: "Myers, McCaulley, Quenk & Hammer 1998, MBTI Manual, 3rd ed., CPP; US national representative sample (1996), Table 4.1"
    status: verify          # C2 reads the table and pins every share with its page; until then `verify`
  bess-harvey-2002:
    cite: "Bess & Harvey 2002, J Pers Assess 78(1):176-186: MBTI preference scores are unimodal"
    status: read-when-pinned
distributions:                          # the existing normal form { mean, p5, p95 }, p5/p95 = μ ∓ 1.645σ, σ = 0.400
  traits-mbti.ei: { normal: { mean: -0.007, p5: -0.665, p95: 0.651 }, clip_sd: 3, source: mbti-manual-1998 }   # E 49.3 %
  traits-mbti.sn: { normal: { mean: -0.249, p5: -0.907, p95: 0.409 }, clip_sd: 3, source: mbti-manual-1998 }   # N 26.7 %
  traits-mbti.tf:                                                                                            # F 75.5 % / 43.5 %; pooled 59.8 %
    given: [core.natal-sex]
    normal: { by: { female: { mean: 0.276, p5: -0.382, p95: 0.934 }, male: { mean: -0.066, p5: -0.724, p95: 0.592 } } }
    clip_sd: 3
    source: mbti-manual-1998
  traits-mbti.jp: { normal: { mean: -0.041, p5: -0.699, p95: 0.617 }, clip_sd: 3, source: mbti-manual-1998 }   # P 45.9 %
```

- **Means** are `σ · Φ⁻¹(share of the + pole)`, computed offline by the C2 generator note in `SOURCE.md` (exact
  integers written, the formula and inputs shown), so that the share of positive draws equals the cited dichotomy
  share. **σ = 0.4 is authored** and stated as such. The figures are illustrative until C2 pins the table.
- **Sampler forms (C5, audited).** The sampler's `normal` takes `{ mean, p5, p95 }` per stratum with `clip_sd` 1 … 3
  (`authoring/attributes/src/profile/mod.rs` `Shape::Normal`, `NormalParams`); there is no `{mean, sd}` form and no
  `clip` interval, so the profile is written in the existing form, and values beyond the declared `min`/`max`
  (±1.000; ≈ 1.2 % of draws at 2.5σ) are clamped by the declaration's bounds. C2 confirms the clamp happens in
  `numeric_value` and, if it refuses instead, uses `clip_sd: 2` (≈ 4.6 % clipped at ±0.8 + μ), recorded as a bounded
  discovery. **No sampler change is made.**
- **Stratified draws and the tolerance (C5).** With `stratify` (the default), `numeric_group`
  (`sample/resolve.rs`) gives the `u` unfixed members of a stratum the quantiles `(2·slot + 1)/2u` in the order of
  the per-attribute word, so each stratum's share of positive scores is within one person of its target (plus the
  `normal_table.rs` interpolation error at steps of 1/1 000). T-3's tolerances follow from that.
- **T–F without sex (N3).** A `by:` row keyed `_` (or the sampler's existing fallback form, audited in C2) carries
  the pooled F share 59.8 % (μ = +0.099, p5 −0.559, p95 +0.757) for a world that does not sample `core.natal-sex`. If
  the sampler has no fallback row, `traits-mbti` ships a second profile `us-adults-mbti-pooled`, and a world names
  whichever applies.
- **Trademark (N2).** `traits-mbti/README.md` and `NOTICE`: "MBTI and Myers-Briggs are trademarks of The
  Myers-Briggs Company. MineWorld uses the names descriptively; it does not administer, reproduce or score the
  instrument, and these four scores are a model of its preference axes."
- **Profile lists (Q-MT-4).** `configure/attributes.yaml` `profile: [san-diego-county, us-adults-mbti]`. Each attribute
  is covered by at most one listed profile (`ProfileOverlap { attribute, profiles }` at load otherwise). A `given:`
  may name an attribute of an earlier listed profile (T–F given sex), resolved in list order; a `given:` on a later
  profile's attribute is refused (`ProfileOrder`). One population seed; the per-attribute draw keys are unchanged, so
  adding a second profile changes no value the first resolves (T-3). A single id keeps today's meaning and bytes.
- **If Q-MT-4 is ruled otherwise:** the profile list is dropped from C2; research worlds copy the four distributions
  into their own profile, and `us-adults-mbti` is still shipped as the cited source.

### D-MT1-3 · The motivation pack's catalog (configuration)

```yaml
# configure/motivation.yaml (a world's; defaults shown)
format: 1
motives:
  social:
    form: owned
    model: balance                       # the only owned model in MT-1
    start: 0                             # every Person's balance at genesis, or on arrival (A-1)
    alone:   { target: 1000,  half_life_minutes: 378 }   # 6.3 h; lonely (+600) ≈ 8.3 h after content (0)
    contact: { target: -1000, half_life_minutes: 90 }    # 1.5 h; +600 → −600 in ≈ 3.0 h
    contact_from:                        # which facts open and close contact, and where each names its persons (C2)
      open:
        - { fact: conversation-started,   persons: [speaker, listener], episode: pair }
        - { fact: group-activity-started, persons: [members],           episode: activity }
        - { fact: joined-group-activity,  persons: [person],            episode: activity }
      close:
        - { fact: conversation-ended,     persons: [speaker, listener], episode: pair }
        - { fact: group-activity-ended,   persons: [members],           episode: activity }
        - { fact: left-group-activity,    persons: [person],            episode: activity }
    urges:
      company:  { from: positive }
      solitude: { from: negative }
  food:
    form: derived
    input: needs.hunger                  # needs' published value: unitless level, or 1 000 × (1 − N/C)
    curve: [[0, 0], [400, 200], [600, 500], [900, 900], [1000, 1000]]
  sleep:
    form: derived
    input: needs.sleepiness              # KSS tenths under three-process; absent under linear
    fallback: needs.tiredness            # under linear
    curve: [[50, 0], [65, 500], [75, 700], [85, 900], [95, 1000]]
    tiredness_curve: [[0, 0], [600, 500], [900, 900], [1000, 1000]]
    grid_seconds: 60                     # D-MT1-6: non-monotone input evaluated on a grid
bands:                                   # per urge: thresholds on 0 … 1 000, and the felt words
  company:  { thresholds: [300, 600], words: [content, wanting-company, lonely] }
  solitude: { thresholds: [300, 600], words: [content, had-enough-company, craving-solitude] }
  food:     { thresholds: [200, 500, 900], words: [not-hungry, peckish, hungry, famished] }
  sleep:    { thresholds: [500, 700, 900], words: [alert, sleepy, struggling-to-stay-awake, fighting-sleep] }
traits:                                  # the binding, D-MT1-4
  social.alone.half_life:   { attribute: traits-mbti.ei, quantity: { exponent_per_unit: -1000 } }
  social.contact.half_life: { attribute: traits-mbti.ei, quantity: { exponent_per_unit: 1000 } }
```

- **Contact role paths (C2).** Each entry names a fact type and the payload fields that hold the persons it concerns
  (a `PersonId` field or a list of them), and how the episode is keyed (`pair`: the other person(s) named; `activity`:
  the fact's `activity` process id). At load, `motivation` checks every path against the owner's published fact
  schema (the generated JSON schemas of `conversation` and `group-activity`) and refuses an unknown fact or path
  (`UnknownFactPath { fact, path }`, file/line/column). At reduction, the fact is decoded generically by those paths,
  so `motivation` depends on no `conversation` or `group-activity` crate and hard-codes no payload. A fact that names
  other persons is never reduced into a bystander (M-B). The field names above are today's
  (`systems/conversation/src/event.rs` `ConversationStarted { speaker, listener }`, `ConversationEnded`;
  `systems/group-activity/src/event.rs` `members`, `person`, `activity`).
- **Sources** (stated in the generated schema's descriptions and in MODULE_SPEC): the half-lives are **authored,
  informed by** Tomova et al. 2020 (`alone`) and Leikas & Ilmarinen 2017 (`contact`); neither paper gives a half-life
  (N7). The balance form is from Altman 1975 and Hall 2018, the exponential form from Hull 1943 and Keramati & Gutkin
  2014. The `food` and `sleep` curves are anchored on `needs`' word thresholds and the KSS anchors (PS-1 §2.3).
  `start`, the band thresholds of `company`/`solitude` and the trait exponents are **authored**, and the schema says
  so.
- **Bounds.** Half-lives 1 … 10 080 min; targets −1 000 … 1 000; curves monotone non-decreasing with 2 … 16 points;
  thresholds strictly increasing; words one more than thresholds. Refused at load with file, line, column (ARC-63).
- **Removal of one motive.** Leaving `food` out removes the urge and its record entry; nothing else changes.
- **Felt and needs' words.** `food` and `sleep` here are *urges*, worded by `motivation`. `needs` keeps its own felt
  `hunger` and `sleepiness` words. To avoid a Person perceiving one body state twice, `motivation`'s `felt` list carries
  only **owned** motives (`company`, `solitude`); derived urges appear in the typed record for Controllers, not in
  `felt`. (Rejected alternative: both in `felt`. It would double the LM's hunger line.)
- **Governed parameters.** The section accepts the GOV-a `while: provision.<id>` entry form for any parameter above
  (person-model §6), with no entry by default; MT-1 tests one entry in a fixture (T-9). No institution writes state.

### D-MT1-4 · The trait binding (swappable dimension set)

A binding entry names a **modulated parameter** (a path into the catalog), an **attribute id**, and a map to a
per-mille exponent `e` of 2: the parameter becomes `value × 2^(e/1 000)`.

| Attribute kind | Map form | Example |
| --- | --- | --- |
| `quantity` | `exponent_per_unit: k` (per-mille), so `e = k × score` | `traits-mbti.ei` (+0.800) with `k = −1 000` → `e = −800` → alone half-life × 0.574 |
| `level` / `category` | `table: { <slug>: e, … }` | `core.extraversion`: `{ very-low: 1000, low: 500, moderate: 0, high: -500, very-high: -1000 }` |
| `flag` | `table: { true: e, false: e }` | — |

- Absent attribute or unbound parameter: `e = 0`. Several entries on one parameter add their exponents (bounded to
  ±4 000, i.e. ×1/16 … ×16, refused at load beyond).
- `2^(e/1 000)` is computed in integers with a 1 024-entry table of `2^(i/1 024)` in parts per 2³⁰ plus integer shifts
  (`binding.rs`); the table is generated by a test from exact rational bounds, not typed in.
- `motivation` reads `attributes`' `Traits` component (owner `attributes`, readable by Systems, CORE_CONCEPTS §3.1)
  by `QualifiedId` through `mineworld-attributes`' published reader. A trait the Person's `Traits` lacks is absent.
- **Evolving traits.** A later `trait-changed` takes effect at the next reduction (the binding is read when a level
  is folded, and the fold boundary is the fact). T-8 checks this with the existing proposal path in a fixture.
- **Swapping.** A MatrAIx world writes `attribute: attributes-matraix.big5_gregariousness` with a level table; a Big
  Five world writes `core.extraversion`. T-6 runs all three with no code difference.

### D-MT1-5 · State, reduction and disclosure

**Component** `Motivation` on a Person (owner `motivation`), created on the first fact that concerns them; absent
means "the configured `start`, at genesis or at the Person's arrival instant":

```text
Motivation {
  social: { level: i16 (−1 000 … 1 000), at: WorldTime, contact: ContactSet },
}
ContactSet { conversations: BTreeSet<PersonId> (≤ 32), activities: BTreeSet<ActivityId> (≤ 4) }
```

- **Reduction.** On a `contact_from.open` or `.close` fact whose declared `persons` paths name the Person (C2), the
  pack folds `level` to the fact's instant under the old situation (closed form, D-MT1-6), stores `(level, at)`, and
  updates the set. In contact means the set is non-empty. Bounds: a 33rd open conversation is ignored for state
  (contact holds anyway) and counted in the pack's diagnostics (I-MT1-2: no fact).
- **Disclosure.** Holder-only record `motives`:

```json
{ "motives": [
    { "id": "company",  "intensity": 612, "band": 2, "bands": 3, "word": "lonely" },
    { "id": "solitude", "intensity": 0,   "band": 0, "bands": 3, "word": "content" },
    { "id": "food",     "intensity": 140, "band": 0, "bands": 4, "word": "not-hungry" },
    { "id": "sleep",    "intensity": 0,   "band": 0, "bands": 4, "word": "alert" } ],
  "in_contact": false,
  "felt": [ { "state": "company", "word": "lonely", "band": 2, "bands": 3, "texts": { "en": "lonely", "zh_Hans": "孤单" } } ] }
```

  `felt` follows PS-1 D-PS1-3 exactly: owner-authored words on ARC-129's route, read generically. The record is
  disclosed to its holder only; a perceiver in the same place receives nothing from `motivation` (M-A). **It carries
  no future instant (C1).**

### D-MT1-6 · Closed form and exact `next_band_change`

- **Owned balance.** `x(t) = x* + (x₀ − x*) · 2^(−(t − t₀)/h)`, `h` in seconds after the binding. Integer evaluation:
  `half_life.rs` splits `Δt/h` into whole halvings (shifts) and a remainder looked up in the same 1 024-entry table
  (as `systems/sleep/src/recovery.rs` does with its 64-entry table; the method is the same, the code is not shared
  until a third user, G-MT-6). Rounding is toward the target, so the level never overshoots it.
- **Band crossings of an owned motive.** Between facts the level is monotone toward `x*`, so the first instant it
  reaches a threshold is found by integer bisection on `[now, now + 48 h]` over the forward function: exact to the
  world second (≤ 18 evaluations).
- **Derived `food`.** `needs`' hunger is monotone non-decreasing between facts: bisection on needs' own function.
- **Derived `sleep`.** KSS is not monotone (circadian terms). Its urge is defined at **grid instants** `g·k` (`g =
  grid_seconds`, from the epoch) and held constant between them, so it changes only on the grid. `next_band_change` for
  it is found by scanning grid instants forward, skipping by a bound: if the urge is `d` points from the nearest
  threshold and the curve's steepest slope times needs' declared maximum KSS slope is `s` points per grid step, the
  scan jumps `max(1, ⌊d/s⌋)` steps (`s` is computed from the parameters at configure time, bounded, tested). This is
  exact on the grid, and the grid is a declared property of the pack, not of any consult.
- `next_band_change(view, person, at)` is the minimum over motives; `None` if beyond 48 h. It is a `pub fn` of the
  crate, the same shape as `needs`' published `portions(world, item)`, with no caller in MT-1 but its tests. MT-2's
  host-only scheduling channel (an SDK trait) wraps it; until then nothing outside the pack's tests calls it.
- **Needs' arithmetic has one author (M-C).** `food` and `sleep` read hunger and KSS only by calling `needs`'
  published pure functions on `needs`' component; `motivation` never recomputes them from `Needs` fields.

### D-MT1-7 · Records

- **ARC** (next free number at implementation): "Psychological needs and urges are owned by `motivation`; traits
  modulate them through a declared binding; urges are lazy, closed-form and on one scale; `next_band_change` is a published
  pure function for hosts, never disclosed (E-9)." It amends audit Q-EM-8's placement (Q-MT-1) and cites
  `motivation.md`.
- **DEP**: "Motivation models adopted, runtimes not: MicroPsi2 (MIT), Concordia (Apache-2.0), Humanoid Agents and
  AgentSociety compared; none adopted as a dependency (each owns the execution model or keeps needs inside the
  agent). MatrAIx Persona 1M coreset (`matraix-research-only`) not vendored and no derived figure committed."
- **ARC note on `attributes`** for profile lists, amending ARC-123.

## 3. What each Controller sees in MT-1

| Reader | Change in MT-1 |
| --- | --- |
| LM seat | none in code. PS-1's `_feelings` renders `company`/`solitude` from `felt`; the `feeling` trigger fires on their word change |
| 2D/3D HUD, MCP agent | none in code: PS-1's generic `felt` rows |
| `rule`, `motivated` | none: they do not read `motives` until MT-2/MT-3 |

## 4. Tests (integration first; no getter tests)

| ID | Where | What it proves |
| --- | --- | --- |
| T-1 | `systems/motivation/tests/balance.rs` (real kernel, the pair world) | Alone from `start`, Ivy's and Ed's `company` intensities at 1, 4, 8, 12 h equal a committed reference table (computed with exact rationals by a Python generator in `tests/reference/`, its script and output committed) to ±1 |
| T-2 | same, with a third Person (Bo) present in the café | A conversation opens and closes by `conversation`'s facts; the balance falls toward −1 000 at `h_contact(ei)` and then rises; Ivy reaches `had-enough-company` before Ed by the predicted margin; a group-activity membership does the same; **Bo's balance is untouched by Ivy and Ed's facts** (M-B); an unknown `persons` path is refused at load (`UnknownFactPath`) |
| T-3 | `authoring/attributes/tests/profile_list.rs` | Profile lists: 1 000 synthetic adults, stratified (the default): each axis's positive share within 0.5 pp of its target pooled, and within one person of its target in every stratum (T–F by sex); the pooled T–F fallback when sex is not sampled; one `stratify: false` run reported with its error against the 3σ ≈ 4.7 pp bound (not asserted tighter, C5); adding `us-adults-mbti` after `san-diego-county` leaves every `san-diego-county` value unchanged; overlap and order are refused by name |
| T-4 | `systems/motivation/tests/cadence.rs` | **Cadence invariance of state:** the pair world under the same scripted intents, observed every 60, 300 and 900 s: the fact logs are byte-identical and every disclosed value at every common instant is identical |
| T-5 | `systems/motivation/tests/restart.rs` | Kill and resume at a fact's instant, one second after, and mid-contact: disclosures and the published `next_band_change` equal the uninterrupted run's (I-MT1-8) |
| T-6 | `systems/motivation/tests/binding.rs` | The same pair with traits as `traits-mbti.ei`, as `core.extraversion` (level), and as `attributes-matraix.big5_gregariousness` (fixture), and with no trait: intensities follow the declared maps; no code differs (I-MT1-7 also checked by a grep test over `src/` for `mbti`, `big5`, `extraversion`) |
| T-7 | `systems/motivation/tests/next_change.rs` | For 500 seeded states and instants across owned, `food` and `sleep` (three-process and linear): the band at `next_band_change` differs from the band at `next_band_change − 1` (owned, food) or at the previous grid instant (sleep), and no band changes in `[now, next_band_change)` (checked by exhaustive evaluation over the interval) |
| T-8 | `systems/motivation/tests/evolving.rs` | A `trait-changed` on `traits-mbti.ei` (via the fixture proposer) changes the half-life from the next fold, not retroactively |
| T-9 | `systems/motivation/tests/governed.rs` | A `while: provision.<id>` entry on `social.alone.half_life` applies while the provision is in force (GOV-a facts in the fixture) and is lifted after; `motivation` emits only its own configured fact |
| T-10 | `systems/motivation/tests/removal.rs` and the base goldens | I-MT1-1: every bundled world's goldens unchanged; the pair world without `motivation` listed runs and has no `motives` record |
| T-11 | `cognition/lm-controller/tests/test_felt.py` (PS-1's test, extended by a fixture only) | The `company` word reaches the prompt and fires `feeling` with no cognition code change; no literal "lonely" in cognition (grep) |
| T-12 | `systems/motivation/tests/derived.rs` | `food` and `sleep` urges equal the curve of needs' own published value at 200 seeded instants, under unitless, food-energy (where a field-level recomputation diverges from needs' function, M-C), linear and three-process; `motivation` never writes `Needs` (component digest unchanged by its reactions) |
| T-13 | `systems/motivation/tests/disclosure.rs` | The `motives` record reaches only its holder (a co-present perceiver's Observation has none, M-A); no record, Observation or rendered `felt` text contains a future instant: serialised Observations across the pair run contain no field from `next_band_change` and no value equal to its result (C1) |

### 4.1 Planted mutants (each must be caught; the reviewer plants at least one more)

| ID | Mutation | Caught by |
| --- | --- | --- |
| M-1 | integrate the balance per observation (`level += rate × Δobs`) instead of the closed form | T-4, T-1 |
| M-2 | ignore the binding (constant half-life) | T-1, T-6 |
| M-3 | the binding's sign reversed for `contact` | T-2 |
| M-4 | `conversation-ended` not closing contact | T-2 |
| M-5 | `next_band_change` returned one second late | T-7 |
| M-6 | the sleep grid anchored on the observation instant instead of the epoch | T-4, T-7 |
| M-7 | contact set not persisted (rebuilt empty on resume) | T-5 |
| M-8 | a fact emitted on each band crossing | T-4 (log), I-MT1-2 check in T-9 |
| M-9 | a hard-coded `traits-mbti.ei` read in `social.rs` | T-6 (grep and the `core` arm) |
| M-10 | profile list re-seeding the first profile's draws | T-3 |
| M-11 | derived urges added to `felt` | T-11 (duplicate hunger line), T-12 |
| M-12 | rounding away from the target (overshoot past −1 000) | T-1 bounds, a property check in T-2 |
| M-A | the `motives` record (or the band-change instant) disclosed to a non-holder or put into the record | T-13 |
| M-B | a contact fact between two other Persons reduced into a bystander's balance | T-2 (Bo) |
| M-C | `motivation` recomputes hunger from `Needs` fields instead of calling needs' published function | T-12 under `food-energy` |
| M-D | (MT-2) a decision model or adapter reads the band-change instant | MT-2's lint; recorded here so MT-2's design inherits it |

## 5. Acceptance

- **AC-MT1-1** The integration checkpoint (§1.2) passes on the real binary, with evidence logs committed under
  `evidence/mt-1/`.
- **AC-MT1-2** T-1 … T-13 pass locally (pack-scoped) and on CI on the exact head; every mutant M-1 … M-12, M-A …
  M-C and the reviewer's planted one is caught.
- **AC-MT1-3** I-MT1-1: bundled worlds' goldens unchanged.
- **AC-MT1-4** Every parameter in `configure/motivation.yaml`'s schema names its source or says `authored`.
- **AC-MT1-5** The MBTI shares are pinned with page numbers, or the profile ships `verify` and the PR says so.

## 6. Execution contract

| Commit | Implementation | Deterministic validation | LLM logic review |
| --- | --- | --- | --- |
| C1 `docs: motivation pack and traits-mbti; ARC, DEP, ARC-123 note` | MODULE_SPEC sections, interaction-list reference, ARC, DEP, INDEX, `systems/README.md` row; McCrae & Costa 1989 and the §2.1 sources re-read and pinned with pages in `motivation.md` | `mineworld docs check` (or the repository's doc link check), schema generator dry run | doc/design agreement; every cited number traced to a page or marked `authored` / `known text` |
| C2 `feat(attributes,traits-mbti): continuous MBTI axes, US profile, profile lists` | D-MT1-1, D-MT1-2; `SOURCE.md` with the Manual's table read | T-3, M-10; `mineworld attributes check` on the pair world | ownership (owner `attributes`); sampler draw keys unchanged; the `signs` derive ≤ 80 lines or deferred |
| C3 `feat(motivation): the social balance, derived urges, the trait binding, the motives record` | D-MT1-3 … D-MT1-6 | T-1, T-2, T-5 … T-9, T-12, T-13; M-1 … M-9, M-11, M-12, M-A … M-C | single ownership (`cargo tree`: no cycle, no dependency of `needs` on `motivation`); integer-only; no trait id in `src/`; function and file sizes (§4 thresholds) |
| C4 `test(motivation): pair world, cadence, removal, LM felt; evidence` | the pair world, the LM fixture, evidence | T-4, T-10, T-11; the integration checkpoint run | E-3/E-9 review of the record (holder-only, no other's state); E-5 (no instruction in any word) |

Each commit's three items are tracked separately below with evidence; `[x]` needs the work and the evidence; an
inapplicable item is `N/A` with its reason.

- **Base:** `origin/main` with PS-1 merged, recorded in the handoff.
- **Owner:** one implementation session, one worktree under `/Users/yuema137/mineworld-worktrees/`, one branch.
- **Validation scope:** pack-scoped `cargo test -p mineworld-motivation -p mineworld-attributes-model` and the LM
  felt test locally; CI runs the impact-selected suite (`scripts/ci_impact.py`); no local full-workspace run
  (R-LOAD-1).
- **Spending:** none. No live model call (T-11 uses a recorded cassette or the fake backend).
- **Stop and return to the operator if:** PS-1 is not merged; the sampler cannot take a second profile without
  changing the first profile's draws; `needs` would need a behaviour change (not only `pub` exposure); a kernel or
  `conversation`/`group-activity` contract change appears necessary; any bundled world's goldens move; the owners'
  generated fact schemas are not available to check `persons` paths at load (then fall back to option (a) of the red
  team's C2, types-only fact crates, and return with the dependency diff); the sampler neither clamps nor allows a
  fallback row (D-MT1-2).

## 7. Ledger (live)

Implementation session: worktree `/Users/yuema137/mineworld-worktrees/impl-mt1`, branch `impl/mt1-traits-social`,
base `origin/main @ ed429d7a5` (PS-1 #848 merged). Handoff: [`handoff-mt1.md`](handoff-mt1.md).

| Commit | Implementation | Validation | Review | Evidence |
| --- | --- | --- | --- | --- |
| C1 docs | [x] MODULE_SPEC (§4.1 profile lists + refusal rows; the `motivation` section after `needs`), ARC-397, DEP-171, ARC-123 note, INDEX, `systems/README.md` row, pack READMEs; generated reference regenerated | [x] reference regenerated by the CLI (§7.3) | [x] doc/design agreement; every default names its source or `authored`; the MBTI shares are `verify` (AC-MT1-5) | §7.3 |
| C2 attributes, traits-mbti | [x] `ProfileChoice` (one id or a list) in `config.rs`; `combine` in `profile/rules.rs` (`ProfileOverlap`, `ProfileOrder`, `ProfileCovers`); `entities/traits-mbti` (pack, `mbti.yaml`, two profiles, labels, README, NOTICE, SOURCE.md, `tools/means.py`) | [x] T-3 5/5 PASS; M-10 (§7.2) | [x] owner `attributes`; draw keys unchanged (per attribute, `Words`); `signs` derive deferred (D2) | §7.3 |
| C3 motivation | [x] `systems/motivation/src/{lib, binding, codec, component, contact, derived, disclose, felt, half_life, interactions, next_change, provisions, system}.rs`, `labels/zh_Hans.yaml`; registered in `systems/installed` | [x] unit 6/6; T-1, T-2, T-5 … T-9, T-12, T-13 PASS; mutants §7.2 | [x] single ownership (writes only `motives`; `needs` fields private so M-C is unrepresentable); no float (`deny(clippy::float_arithmetic)`); no trait id in `src/` (T-6 grep); sizes: largest file `felt.rs` ≈ 390 lines, longest fn < 60 lines | §7.3 |
| C4 tests, LM fixture | [x] `tests/{balance, binding, cadence, derived, evolving, governed, removal, restart}.rs`, `tests/support`, `tests/reference/balance.{py,csv}`; T-11 in `cognition/lm-controller/tests/test_felt.py` | [x] T-4, T-10, T-11 PASS; real-binary checkpoint: see D6 | [x] E-3/E-9: the record is holder-only, carries no other Person's state and no instant (T-13); E-5: the words describe, no instruction | §7.3 |

### 7.1 Bounded deviations and discoveries

- **D1 = F-MT1-1 (C2 fallback, accepted by the coordinator 2026-12-14).** Previous assumption: the owners publish
  generated fact schemas to check `contact_from` paths against. Audit: `docs/reference/schema/` holds configure and
  section schemas only; no conversation or group-activity event derives `JsonSchema`. Corrected: `mineworld-motivation`
  depends types-only on `mineworld-conversation` and `mineworld-group-activity` (no cycle: neither depends on
  motivation); the load check reads each fact's field names from the owner's own `Deserialize` declaration
  (`contact.rs` `fields_of`, a probing deserializer), nothing typed in. Facts are still reduced generically by the
  declared paths. Consequence: `contact_from` can name only those two owners' six facts until owners publish schemas.
  Validation: `contact::tests`, T-2 `an_unknown_person_field_is_refused_at_load`.
- **D2 `type` deferred (D-MT1-1 option (b)).** A `signs` derive needs a new `Derive` variant, its decoding, catalogue
  checks and `derive::value`, across the exhaustive matches of the model crate: more than the 80-line budget. `type`
  is not declared; nothing consumes it in MT-1.
- **D3 Provisions without facts (accepted by the coordinator 2026-12-14).** `conversation`/`employment` answer a
  provision with their own `<pack>-provision-applied/-lifted` facts; I-MT1-2 forbids facts, so `motivation` keeps the
  in-force set in its `motivation-provisions` Process and folds governance's `provision-enacted/-repealed` directly
  (fold everyone under the old rates, change the set, re-read the rates). T-9 PASS.
- **D4 The configure file is the pack's Interaction List section.** D-MT1-3 sketched `format/motives/bands/traits`.
  The repository's configure mechanism for a System Pack is the ARC-63 section (`parameters:` entries, scoping,
  `while:`), so the catalog is a `parameters!` block: flat fields (`alone_half_life_minutes`, `company_thresholds`,
  `food_curve` …) instead of nested maps, the binding's parameter names `alone_half_life` / `contact_half_life`, and the
  band words fixed in `felt.rs` (as `needs` does) with thresholds configurable. Same parameters, defaults and bounds.
- **D5 No default binding in code.** D-MT1-3 showed the `traits-mbti.ei` binding among "defaults"; I-MT1-7 forbids a
  trait id in `src/`. The compiled default binding is empty; a world (and the pair world) writes it.
- **D6 Rates stored in the component.** The component keeps the rates in force since the last fold (not only level,
  instant and contact), and a `traits-stated`/`trait-changed` is read with the fact's values before the stored
  traits. Reason: subscriber order is registration order (`kernel/src/registry.rs`), so `attributes` may reduce
  `trait-changed` before or after `motivation`; storing the rates makes "from the next fold, never retroactively" hold
  either way. T-8 PASS.
- **D7 `next_band_change` sleep scan without skip-ahead.** It visits every grid instant up to 48 h (≤ 2 880 reads).
  Exact on the grid; the skip of D-MT1-6 only saves evaluations. MT-2 adds it if a host consults often.
- **D8 T-7 interval check.** "Exhaustive" is every second for the first two hours of each interval and every grid
  step (60 s) after, plus the exact second (or grid instant) before the change; 500 checks would otherwise take
  hours. Recorded as the validation's actual resolution.
- **D9 MBTI shares unread.** The 1998 Manual is a paid print publication not available to the session; the profiles
  ship `verify` (AC-MT1-5). The T–F male row is −0.065/−0.723/+0.592 from `tools/means.py` (the design's −0.066 was
  illustrative).
- **D10 Real-binary checkpoint, split.** `mineworld` has no `observe` command, so §1.2's per-hour observations
  cannot be made through the binary. The binary test `tools/cli/tests/motivation.rs` (world
  `tools/cli/tests/worlds/motivation-pair`, rule seats) pins on the real binary: motivation states only its configured
  fact (I-MT1-2), every Person's `motives` component is in the save's snapshot, a run stopped after day 1 and continued
  equals the uninterrupted two days byte for byte (facts and journal, I-MT1-8), and the same world without
  `motivation` has the same facts minus the configured one (I-MT1-1). The per-hour values against the closed form,
  Ivy-before-Ed, 60/300/900 s cadence, kill-and-resume of every disclosure and `next_band_change`, and the felt line
  are pinned in-process on the real kernel with SQLite saves (T-1, T-2, T-4, T-5) and by T-11's fixture (no live LM
  cassette is recorded: spending $0).

### 7.2 Mutants

Applied one at a time by a session script (exact string replacement, one test target, file restored after; working
tree clean afterwards). All 14 CAUGHT.

| Mutant | Mutation applied | Caught by |
| --- | --- | --- |
| M-2 | binding exponent × 0 | T-1 (`alone_the_company_urges_follow_the_reference`), T-2 |
| M-3 | contact half-life bound to the alone parameter (sign reversed) | T-2 (Ivy first / predicted instants) |
| M-4 | closing a conversation removes nobody | T-2 (rise again after silence) |
| M-5 | `next_band_change` one second late | T-7 |
| M-6 | sleep grid read at the instant instead of the epoch grid | T-7 |
| M-7 | contact set `#[serde(skip)]` | T-5 — **survived first**: resume re-executed the journal, rebuilding the set from facts; the support now snapshots every revision (`snapshot_every(1)`) so a resume reads stored components; then CAUGHT |
| M-8 | a fact emitted on `conversation-started` | T-4 (log) |
| M-9 | a trait id in `src/` | T-6 grep |
| M-10 | the first listed profile's draws changed (stratify flipped) | T-3 (`adding_the_second_profile_changes_no_value_of_the_first`) |
| M-11 | derived urges felt | T-12 (felt = company, solitude) |
| M-12 | the deviation rounded away from the target (+1) | T-1 bounds |
| M-A | the record disclosed to any observer | T-13 |
| M-B | a contact fact applied to every Person with a balance | T-2 (Bo, group activity) — a first, equivalent mutant (`let _ = person`) survived and was replaced |
| M-1 | per-observation integration | not planted: observing cannot write (`PerceptionProvider` gets `&WorldRead`); T-4 pins cadence invariance of values and log |
| M-C | hunger recomputed from `Needs` fields | not plantable: `Needs`' fields are private to `mineworld-needs`; only its published functions are reachable |

### 7.3 Validation evidence

All local, through `cast-slots/with-slot.sh`, one package per command, sccache on, 2026-12-14, macOS:

- `cargo test -p mineworld-motivation`: unit 6/6; balance 4/4 (T-1, T-2 ×2, C2 refusal); binding 2/2 (T-6); cadence
  2/2 (T-4, T-13); derived 3/3 (T-7, T-12); evolving 1/1 (T-8); governed 1/1 (T-9); removal 1/1 (T-10); restart 1/1
  (T-5). PASS.
- `cargo test -p mineworld-attributes-model --test profile_list`: 5/5 (T-3). PASS. The independent-draw run printed
  `ei: 501 of 1000 positive, error 8 ‰ (3σ ≈ 47 ‰)`.
- `uv run --frozen pytest cognition/lm-controller/tests/test_felt.py`: 8/8 (PS-1's six and T-11's two). PASS.
- `cargo clippy -p mineworld-motivation --all-targets -D warnings`: clean. `cargo fmt`: applied.
- T-1's reference: `tests/reference/balance.py` (50-digit decimals, independent of the Rust code) → `balance.csv`;
  every hourly value within one point. T-2's predicted crossings (Ivy 2 822.7 s, Ed 11 900.6 s after 13:00) matched
  within two minutes.
- Not run locally: the full workspace (R-LOAD-1); the bundled worlds' goldens (no world lists `motivation` or
  `traits-mbti`; CI's impact selection runs the reference and installed-set checks).
- **Correction 2026-12-22 (in #859): T-6's third trait set is a fixture of the tests' own.** T-6 read
  `attributes-matraix`'s file for its facet, so the motivation tests could not run without that optional pack, and
  `scripts/check_optional_packs.py scan` failed `fast` on `main`. The rule is right: an optional pack stays removable.
  The third set is now `trait-facets.gregariousness`, declared in `tests/support/mod.rs` with the same five-step
  level kind. The claim (three trait sets, one behaviour, no code difference) and its numbers are unchanged, and the
  pack's allow-list is not extended. The README no longer names the pack.
