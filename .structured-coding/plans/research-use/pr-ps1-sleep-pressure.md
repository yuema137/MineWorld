# PR PS-1: sleep pressure people feel, and falling asleep against one's will (G-26)

**Lifecycle:** `DRAFT` r1 (2026-12-13). **Not frozen.** Implementation requires a user-approved `DESIGN FROZEN`
header and a fresh session.
**Parent:** [`person-states.md`](person-states.md) (step plan, DRAFT r1), stage PS-1. Grand-parents:
[`health-affect.md`](health-affect.md) §§1.3, 2.4, 3.1; [`person-model.md`](person-model.md) §§4–5;
[`pr-lm-daily-life.md`](pr-lm-daily-life.md) §11 G-26.
**Audit base:** `origin/main @ 634db98df`.
**Binding:** CLAUDE.md §4 rules 1, 2, 5, 7, 9, 10, 12, 16; ENGINEERING_RULES §§4, 7–9; INV-4, INV-11, INV-13, INV-15;
ARC-284 (lazy needs; **amended**: `needs` may start one watch Process per person when `overcome` is on), ARC-286,
ARC-370 (model selector precedent), ARC-373 (sleep version precedent), Q-Nc3-5 (`recovery.rs`).
**Decision records (numbers rechecked at implementation merge; next free ≥ ARC-391):** one ARC "sleep pressure as the
three-process model; overcome-by-sleep; the `felt` disclosure", one DEP "FIPS as an offline oracle (AGPL-3, not a
dependency)".

---

## 1. Goal

### 1.1 Outcome

In a world that sets `tiredness_model: three-process`:
- every person feels **sleepiness** in KSS-anchored words that move with the hour of day and time awake, disclosed to
  them alone in the same record to every controller and client;
- with `overcome_from_kss_tenths` set, a person who stays awake until sleepiness reaches the limit **falls asleep where
  they are**, cannot choose to get up until they have recovered, and is told so on waking.

A world that does not opt in behaves exactly as today.

### 1.2 Integration checkpoint (observable, real binary)

`create world` (test world `overcome-town`: `needs` three-process + overcome; `sleep` with `own_home_only: true`;
Ann has a home, a scripted controller that never sends `sleep`) `→ load → run from 07:00 day 1 → Ann's felt word goes
alert → drowsy ≈ 22:45 → sleepy ≈ 00:15 → … → at the predicted instant of night 2 (≈ 02:30) `overcome-by-sleep` then
`fell-asleep { how: overcome }` on the park bench where she stands (not home) → her `wake` is refused `Unavailable`
→ persist → SIGKILL mid-sleep → restart → still asleep, same alarm → alarm at the predicted recovery instant →
`woke { reason: alarm }` → she perceives "I had fallen asleep where I was" → facts byte-identical to an uninterrupted
run`.

### 1.3 In scope

| Path | Change |
| --- | --- |
| `systems/needs/src/three_process.rs` (new, ≈ 300 lines) | the integer TPM: wake rise, sleep recovery with breakpoint, C, U, W, KSS tenths; committed tables (exp at 1/64 steps as `recovery.rs`; cos at 96 points per day, interpolated) |
| `systems/needs/src/interactions.rs` | `tiredness_model: TirednessModel = Linear`; TPM parameters (base; `circadian_peak_minute` classed); `sleepiness_thresholds`; `overcome_from_kss_tenths: Option`; `overcome_wake_tiredness` 150; `overcome_refractory_minutes` 15; validation (overcome needs three-process) |
| `systems/needs/src/level.rs`, `component.rs` | the tiredness fold dispatches on the model; `Needs` gains `awake_since` (three-process only, for W) |
| `systems/needs/src/disclose.rs` | `sleepiness { kss_tenths, word }` (three-process only); `felt` list (both models) |
| `systems/needs/src/watch.rs` (new) | the `overcome-watch` Process: prediction, consulted wake, reschedule on `fell-asleep`/`woke` |
| `systems/needs-facts/` (new crate `mineworld-needs-facts`, types only: contracts + serde) | `OvercomeBySleep { person, kss_tenths, awake_since, rested_at }`; `NEEDS_SYSTEM_ID` |
| `systems/needs/src/system.rs` | version bump (Q-PS-12); install the watch; state the fact |
| `systems/sleep/src/system.rs`, `component.rs`, `event.rs`, `offer.rs`, `interactions.rs` | react to `overcome-by-sleep`; `Asleep.how`; `FellAsleep.how: chosen \| overcome`; `wake` refused `Unavailable` while overcome; offers mirror it; version bump |
| `cognition/lm-controller/.../situation.py`, `triggers.py`, `prompt.py` | `_feelings` reads every own record's `felt`; waking from an overcome sleep is told once |
| `clients/protocol` `MineWorldNeeds.own_needs`, `clients/2d/scripts/hud/readers.gd`, 3D HUD reader (audit at C2), `clients/agent/src/mineworld_agent/models.py`, `clients/shared/settings/locale/{en,zh_Hans}.po`, `messages.pot` | read `felt`; words `word.sleepiness`, `word.alert`, `word.drowsy`, `word.struggling-to-stay-awake`, `word.fighting-sleep`; the `fell-asleep` overcome line. No logic |
| `tools/cli/tests/worlds/overcome-town/` (new test world), `tools/cli/tests/overcome.rs` | the §1.2 scenario |
| `systems/needs/tests/fixtures/tpm-fips/` | FIPS reference curves (CSV) + `SOURCE.md` (FIPS version/commit, exact R call, date, licence note) |
| docs | `MODULE_SPEC.md` (needs, sleep, the `felt` convention), `docs/reference/interaction-list.md`, generated configure schemas, both READMEs, ARC + DEP records |

### 1.4 Non-goals

- No bundled world adopts `three-process` or `overcome` (I-PS1-1). Adoption is PS-2.
- `rule` and `motivated` are unchanged; in a three-process world `motivated` would double count C, which is why no world
  adopts until PS-2.
- No health conditions or faculties (PS-3/PS-4); no stress or mood (AF-1); no change to hunger (H-1).
- No removal of LDL triggers (LDL owner, after PS-2).
- G-PS-2 / G-PS-5 (walking out of, or into, a sleep) stay open.

### 1.5 Invariants

- **I-PS1-1** With `tiredness_model: linear` (default), every fact, value, word and Observation field that exists today
  is unchanged; the only additions are `felt` (equal to today's words) and the configured facts' bytes (version bump).
- **I-PS1-2** Integer only; every table committed; no float in the fold; same bits on macOS, Linux, Windows.
- **I-PS1-3** No draw: PS-1 consumes no randomness.
- **I-PS1-4** `needs` remains the single owner of tiredness and sleepiness; `sleep` the single owner of being asleep.
  `sleep` links only `mineworld-needs-facts`, never `mineworld-needs`.
- **I-PS1-5** The kernel, contracts and wire protocol are unchanged (a new fact type and record fields only).
- **I-PS1-6** Bounded log: per person per night at most 1 `overcome-by-sleep` + 1 `fell-asleep` + 1 `alarm-set` per
  `overcome_refractory_minutes`; Process reschedules write no fact.
- **I-PS1-7** The same verdict in affordances and dispatch: `wake` refusal comes from one function both call.

---

## 2. Design

### D-PS1-1 · The three-process tiredness (in `needs`)

`T = 1 000·(ha − S)/(ha − la)` in thousandths. With `T₀` stored at `at`:

```text
awake   T(t) = 1 000 − (1 000 − T₀)·e^{d·t}                                   never reaches 1 000
asleep  T(t) = T₀ − t·r_lin              while T > T_bl,  r_lin = 1 000·g·(bl − ha)/(ha − la) ≈ 67.3 /h
        T(t) = T_bl·e^{g·(t − t_bl)}     after,           T_bl = 1 000·(ha − bl)/(ha − la) ≈ 176
```

`e^{x}` for `x ≤ 0` uses a committed 2^(−i/64) table (as `recovery.rs`) with `e^{x} = 2^{x/ln2}`; parameters are integer
millionths per hour. Folds happen only at `fell-asleep` and `woke` (as today), so truncation is bounded per fold
(F-Nb-3). The `linear` model's fold is unchanged code.

### D-PS1-2 · Sleepiness, KSS and words

`alertness = S + C(τ) + U(τ) + W(t_awake)` (milli-units), `S = ha − T·(ha − la)/1 000`;
`kss_tenths = clamp(round(10·(10.6 − 0.6·alertness)), 10, 99)` (the raw value above 90 is kept for the limit, the
disclosed `kss_tenths` is capped at 90, the scale's top). Asleep, no sleepiness is disclosed (KSS measures waking
states). Words from `sleepiness_thresholds` [55, 65, 75, 85] → `alert`, `drowsy`, `sleepy`,
`struggling-to-stay-awake`, `fighting-sleep` (KSS anchors, Åkerstedt & Gillberg 1990). `τ` = (instant mod 86 400) as
local hour (calendar convention); `t_awake` = now − `awake_since`.

### D-PS1-3 · The `felt` list

Added to the `needs` record in both models: `[{state, word, band, bands}]` in a fixed order (hunger, then sleepiness
under three-process or tiredness under linear). The shape is specified once in MODULE_SPEC §4.2 ("felt states"), so a
later pack conforms by documentation, not by a shared type that would couple packs. Cognition and clients read `felt`
from **every** component record about the observer that carries it.

### D-PS1-4 · The overcome watch (in `needs`; ARC-284 amended)

- Present only when `overcome_from_kss_tenths` is set. One Process per person with needs, started at genesis (or at
  `needs-assigned`), expected end = the predicted instant.
- **Prediction** (pure): from now, step 5 minutes up to a 72 h horizon until raw KSS ≥ limit, then refine minute by
  minute inside the step; if none, end at the horizon and re-predict there. Deterministic, ≤ 900 + 5 evaluations.
- **Reschedule** (`reschedule_process`) on `fell-asleep` (the Process is parked: expected end = far future, or ended
  and restarted on `woke`; the implementer picks the existing kernel idiom the meal Process uses, recorded as a bounded
  discovery) and on `woke` (re-predict from `max(now, now + refractory)` when the waking sleep was overcome and ended
  before its alarm, else from now).
- **Wake (consulted):** if the person is awake and raw KSS now ≥ limit, state `overcome-by-sleep { person, kss_tenths,
  awake_since, rested_at }`, where `rested_at` = the first minute T would recover to `overcome_wake_tiredness` asleep
  (pure, D-PS1-1). Otherwise re-predict. The fact is perceived by the holder only.

### D-PS1-5 · `sleep`'s reaction (owner of being asleep)

- On `overcome-by-sleep` for a living, located person who is not asleep: state `fell-asleep { how: overcome }` and
  `alarm-set { alarm }` with `alarm = clamp(rested_at, now + shortest_minutes, now + longest_minutes)`. **No place rule
  is consulted** (Q-PS-6). Not located or already asleep: nothing.
- `Asleep.how` stored; `wake` (asked) while `how == overcome` → `Rejection::Unavailable` with detail
  `"overcome by sleep"`; `may_wake` is the one function dispatch and `offered` share (I-PS1-7).
- Talk (`addressed`, under `woken_by_talk`) and own acts (`acted`, G-PS-2) wake as today; the alarm wakes with
  `reason: alarm`.
- `FellAsleep` schema +1 (`how`), `SleepSystem` version +1 (Q-PS-12).

### D-PS1-6 · What the person perceives

| Moment | Observation / stream | LM line (rendered from disclosure, no new trigger kind) |
| --- | --- | --- |
| felt word changes | `felt` | `I notice how I feel: sleepiness: drowsy.` (existing `feeling` trigger over `felt`) |
| overcome | `overcome-by-sleep` (holder), `fell-asleep { how: overcome }` (place audience) | none while asleep |
| waking from an overcome sleep | `woke`; the earlier facts | `I notice that I am awake again; I had fallen asleep where I was.` |
| asking to get up while overcome | affordance `wake` refused `Unavailable` | the refused affordance is listed as today |

Others in the place perceive `fell-asleep` as today (the sleeper shown asleep); the `how` is public (one can see
somebody collapse onto a bench).

---

## 3. Tests (integration first; no getter tests)

| ID | Test (crate / file) | Asserts |
| --- | --- | --- |
| T-1 | `needs` `three_process::tests::matches_fips_reference` (fixture) | every 15-min sample over 72 h continuous wake and over 7 days of 23:00–07:00 sleep: \|ΔKSS\| ≤ 1 tenth, \|ΔT\| ≤ 2 |
| T-2 | `needs` `three_process::tests::recovery_breakpoint` | linear segment slope ≈ 67.3/h above T_bl, exponential below; recovery from T = 804 reaches 150 at the FIPS minute ± 1 |
| T-3 | `needs` `tests/sleepiness_words.rs` (world built in code) | a 07:00 riser's words change at the fixture's minutes (alert → drowsy ≈ 22:45); asleep: no sleepiness disclosed |
| T-4 | `needs` `tests/linear_unchanged.rs` | `linear` world: every disclosed field equals the base build's for a 3-day script; `felt` equals `words` |
| T-5 | `needs` `tests/overcome_watch.rs` | a never-sleeping person gets exactly one `overcome-by-sleep` at the predicted minute of night 2; a person who sleeps normally gets none in 7 days; refractory honoured after an early talk-wake |
| T-6 | `sleep` `tests/overcome.rs` | reaction ignores `own_home_only`; `wake` refused `Unavailable` at dispatch **and** in offers; talk wakes; alarm = clamped `rested_at` |
| T-7 | `needs`/`sleep` config tests | `overcome` with `linear` is a configuration error naming the parameter; bounds checked |
| T-8 | `tools/cli/tests/overcome.rs` (real binary, `overcome-town`) | §1.2 end to end, SIGKILL mid-sleep and resume, facts byte-identical to the uninterrupted run; two runs byte-identical |
| T-9 | `cognition/lm-controller` `tests/test_felt.py` | `_feelings` reads `felt` from any record; a fake second pack's `felt` renders with no code change; `feeling_due` on `felt`; overcome waking line; recorded renders for worlds without `felt` unchanged |
| T-10 | clients: `clients/protocol/checks/needs_check.gd`, `clients/agent/tests/test_needs_view.py` | `felt` rows, localised words present in en and zh_Hans |
| T-11 | goldens | Market Town and commute-town re-record only configured-fact bytes and `history` lines (the H-1a method, `pr-h1-malnutrition.md` header table); diff shown |

Validation is crate-scoped (`cargo test -p mineworld-needs -p mineworld-sleep -p mineworld-needs-facts`, the CLI test by
name, the Python and GDScript checks named above). CI on the exact head is the gate (R-LOAD-1); no local full workspace.

### 3.1 Planted mutants (each must be caught)

| M | Mutation | Caught by |
| --- | --- | --- |
| M-1 | drop U (afternoon dip) from alertness | T-1 |
| M-2 | recovery exponential from the start (no breakpoint) | T-1, T-2 |
| M-3 | C peak at 16:00 instead of `p` 16.8 h | T-1, T-3 |
| M-4 | words read T instead of KSS under three-process | T-3 |
| M-5 | watch fires without consulting (state the fact at the predicted instant even if the person slept meanwhile) | T-5 |
| M-6 | no refractory | T-5 (fact count) |
| M-7 | `sleep` consults `allowed` for overcome sleep | T-6, T-8 |
| M-8 | offers show `wake` available while overcome (dispatch refuses) | T-6 |
| M-9 | `linear` path routed through the new fold | T-4, T-11 |
| M-10 | `_feelings` reads only the `needs` record | T-9 |
| M-11 | float `exp` in the fold | T-1 cross-platform CI matrix (bit equality), code review |

---

## 4. Execution contract (filled when frozen)

| Commit | Implementation | Deterministic validation | LLM logic review |
| --- | --- | --- | --- |
| C1 `feat(needs): three-process sleep pressure and felt sleepiness` | D-PS1-1, D-PS1-2, parameters, `awake_since`, version bump, FIPS fixture + SOURCE.md, DEP | T-1 … T-4, T-7 (needs part); M-1 … M-4, M-9 | review against §2 and the FIPS source |
| C2 `feat(needs,cognition,clients): the felt list` | D-PS1-3, cognition and client readers, locale | T-4, T-9, T-10; M-10 | change-amplification check: a fake pack's `felt` reaches all readers |
| C3 `feat(needs,sleep): overcome by sleep (G-26)` | `mineworld-needs-facts`, D-PS1-4, D-PS1-5, D-PS1-6 | T-5, T-6, T-7, T-8; M-5 … M-8 | ownership and cycle check (`cargo tree`), I-PS1-6 bound |
| C4 `docs: sleep pressure, overcome, felt; ARC and DEP; goldens` | MODULE_SPEC, interaction-list, READMEs, schemas, ARC, health-affect §3.1 amendment (after Q-PS-1), re-record | T-11; schema generator check | doc/code agreement review |

- **Base:** `origin/main` at the implementation session's start, recorded in the handoff; coordinate the `needs` and
  `sleep` version numbers with H-1a and LT-s (Q-PS-12).
- **Owner:** one implementation session, one worktree under `/Users/yuema137/mineworld-worktrees/`, one branch.
- **Spending:** none (no model calls; FIPS runs locally once, in R, to produce the fixture).
- **Stop and return to the operator if:** the FIPS parity tolerance cannot be met in integers; the kernel lacks a
  reschedule/park idiom for the watch; any bundled world's behaviour (not bytes) changes; a contract or kernel change
  appears necessary.

## 5. Acceptance

- **AC-PS1-1** (I-PS1-1) A world that does not opt in: identical facts, values, words and Observations; only the
  configured facts' bytes and the `felt` field are new; re-record diff shown.
- **AC-PS1-2** FIPS parity (T-1) on every platform in CI.
- **AC-PS1-3** The §1.2 scenario passes on the real binary with kill/resume and replay byte identity (T-8).
- **AC-PS1-4** A felt crossing is perceived identically by an LM seat (trigger line) and a rule seat (same `felt`
  record) at the same instant (T-3, T-9).
- **AC-PS1-5** Bounded facts (I-PS1-6) under a controller that is woken by talk every 5 minutes all night (T-5).

## 6. Operator questions

All are in [`person-states.md`](person-states.md) §10; PS-1 needs rulings on **Q-PS-1 … Q-PS-9 and Q-PS-12**. The rest
(Q-PS-10, -11, -13) bind later stages.
