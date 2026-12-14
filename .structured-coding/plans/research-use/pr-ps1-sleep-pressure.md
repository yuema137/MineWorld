# PR PS-1: sleep pressure people feel, and falling asleep against one's will (G-26)

## DESIGN FROZEN

**Design revision:** r2. r1 is head `0ab36b405` (PR #841). The red team passed it with nits
(`/Users/yuema137/mineworld-worktrees/_reviews/841-20261213.md`: PASS-WITH-NITS, conditions C1–C3, nits N1–N5, three
extra mutants). All are folded in here (§0).

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议，审过即定稿" ("everything
as recommended; freeze once reviewed"). Every question in [`person-states.md`](person-states.md) §10 was answered as
recommended:

| Question | Ruling |
| --- | --- |
| Q-PS-1 | involuntary sleep owned by `needs` (states `overcome-by-sleep`) + `sleep` (reacts) via `mineworld-needs-facts`; `health` keeps faculty grades |
| Q-PS-2 | Three-Process Model of Alertness as `tiredness_model: three-process`, opt-in; `linear` stays default |
| Q-PS-3 | FIPS (AGPL-3) as an offline oracle only; one DEP record |
| Q-PS-4 | overcome limit KSS 9.5 (raw tenths 95) — evidence in §2 D-PS1-4 "Why 9.5" |
| Q-PS-5 | while overcome-asleep, `wake` refused `Unavailable` until the alarm; talk still wakes; 15 min refractory |
| Q-PS-6 | overcome sleep ignores place rules |
| Q-PS-7 | the `felt` list, read generically (one ARC) |
| Q-PS-8 | under `three-process` the felt word is sleepiness, not tiredness |
| Q-PS-9 | `overcome` requires `three-process` |
| Q-PS-10 … Q-PS-13 | as recommended (bind later stages; Q-PS-12 binds the version numbers here) |

**Scope, invariants and acceptance are frozen.** The execution contract (§4), progress, evidence, audit findings and
bounded corrections stay writable. Implementation starts in a fresh session.

**Parent:** [`person-states.md`](person-states.md) (step plan, AGREED DIRECTION 2026-12-13), stage PS-1.
Grand-parents: [`health-affect.md`](health-affect.md) §§1.3, 2.4, 3.1; [`person-model.md`](person-model.md) §§4–5;
[`pr-lm-daily-life.md`](pr-lm-daily-life.md) §11 G-26; [`pr-fr-worded-facts.md`](pr-fr-worded-facts.md) (FR-1, frozen:
`Wording`, the pending list, I-FR-1).
**Audit base:** `origin/main @ 634db98df`; r2 rechecked against `3b634a18d` (FR-1 design merged, not implemented).
**Binding:** CLAUDE.md §4 rules 1, 2, 5, 7, 9, 10, 12, 16; ENGINEERING_RULES §§4, 7–9, 23; INV-4, INV-11, INV-13,
INV-15; ARC-129 (presentation data, server-rendered locales, readers select); ARC-284 (lazy needs; **amended**: `needs`
may start one watch Process per person when `overcome` is on); ARC-286; ARC-370 (model selector precedent); ARC-373
(sleep version precedent); Q-Nc3-5 (`recovery.rs`); FR-1 I-FR-1, I-FR-2, I-FR-6.
**Decision records (numbers rechecked at implementation merge; next free ≥ ARC-391):** one ARC "sleep pressure as the
three-process model; overcome-by-sleep; the `felt` disclosure on ARC-129's rules"; one DEP "FIPS as an offline oracle"
(§2 D-PS1-1 "Provenance").

## 0. Red-team conditions and nits, and where each is folded in

| Item | Disposition |
| --- | --- |
| C1 restate what is refused; T-8b; G-PS-2 a prerequisite, or resolve it | §1.1 and person-states §3.2 restated: **only `wake` is refused; a sleeper's own act and talk still wake.** T-8b and M-12 pin it. G-PS-2 is **not** resolved inside PS-1: no clean rule exists without either teaching `movement`/`conversation` that sleep exists or extending the frozen H-1b faculty crate (analysis in D-PS1-5 "Why not a walk refusal here"). It is resolved in PS-4 by faculties, and it is a stated **prerequisite for any research world that relies on G-26** (I-PS1-8; person-states §8 PS-2) |
| C2 one localisation path; no Python domain text | D-PS1-3 (felt words on ARC-129's route; relation to `Wording`), D-PS1-6 (no cognition text; owners word the facts through FR's `Wording` or the kinds go on FR's pending list with a named owner). Recorded in both designs (FR §11 cross-reference) |
| C3 the 9.5 threshold needs a citation | D-PS1-4 "Why 9.5": the extended KSS's level 10 "extremely sleepy, can't keep awake / falls asleep all the time"; 9.5 is its boundary under the same .5 rounding as every other word. Driving evidence reviewed; reported to the coordinator |
| N1 equations from primary papers; provenance | D-PS1-1 "Sources" and "Provenance"; SOURCE.md and DEP contents specified |
| N2 minutes tolerance; structural M-11 | T-3 ±3 min; `#![deny(clippy::float_arithmetic)]` on the model modules, M-11 caught by clippy |
| N3 one tiredness row | D-PS1-2: under `three-process`, `words` and `felt` carry `sleepiness` and no `tiredness` word |
| N4 the watch at death | D-PS1-4 "Retirement"; person-states §8 (A-1 owner list) |
| N5 stressor magnitudes | person-states §5.2 note for AF-1 |
| extra mutants | M-12 (own act does not wake), M-13 (`felt` from another person's record), M-14 (sleepiness disclosed while asleep) |

---

## 1. Goal

### 1.1 Outcome

In a world that sets `tiredness_model: three-process`:
- every person feels **sleepiness** in KSS-anchored words that move with the hour of day and time awake, disclosed to
  them alone, in the same record, to every controller and client;
- with `overcome_from_kss_tenths` set, a person who stays awake until sleepiness reaches the limit **falls asleep where
  they are**. While overcome-asleep, **the act `wake` is refused** until the alarm (their recovery instant). **Being
  spoken to (under `woken_by_talk`) and their own acts (walking, speaking) still wake them**, as for any sleeper; until
  PS-4's faculties remove that path (G-PS-2), a person woken while still over the limit is overcome again after the
  refractory, so the consequence persists, bounded (I-PS1-6, T-8b). They are told in their own perceived facts that
  they fell asleep where they were.

A world that does not opt in behaves exactly as today.

### 1.2 Integration checkpoint (observable, real binary)

`create world` (test world `overcome-town`: `needs` three-process + overcome; `sleep` with `own_home_only: true`;
Ann has a home, a scripted controller that never sends `sleep`) `→ load → run from 07:00 day 1 → Ann's felt word goes
alert → drowsy ≈ 22:45 → sleepy ≈ 00:15 → … → at the predicted instant of night 2 (≈ 02:30) `overcome-by-sleep` then
`fell-asleep { how: overcome }` on the park bench where she stands (not home) → her `wake` is refused `Unavailable`
→ persist → SIGKILL mid-sleep → restart → still asleep, same alarm → alarm at the predicted recovery instant →
`woke { reason: alarm }` → facts byte-identical to an uninterrupted run`. A second checkpoint (T-8b): Bob, same
script but his controller sends `walk-to` while overcome-asleep → `woke { reason: acted }` → overcome again 15 min
later → fact count within I-PS1-6.

### 1.3 In scope

| Path | Change |
| --- | --- |
| `systems/needs/src/three_process.rs` (new, ≈ 300 lines, `#![deny(clippy::float_arithmetic)]`) | the integer TPM: wake rise, sleep recovery with breakpoint, C, U, W, KSS tenths; committed tables (exp at 1/64 steps as `recovery.rs`; cos at 96 points per day, interpolated) |
| `systems/needs/src/interactions.rs` | `tiredness_model: TirednessModel = Linear`; TPM parameters (base; `circadian_peak_minute` classed); `sleepiness_thresholds`; `overcome_from_kss_tenths: Option`; `overcome_wake_tiredness` 150; `overcome_refractory_minutes` 15; validation (overcome needs three-process) |
| `systems/needs/src/level.rs`, `component.rs` | the tiredness fold dispatches on the model; `Needs` gains `awake_since` (three-process only, for W) |
| `systems/needs/src/disclose.rs` | `sleepiness { kss_tenths, word }` (three-process, awake only); `words` per model (N3); the `felt` list (both models) |
| `systems/needs/labels/zh_Hans.yaml` (new) + `provider_in` | felt-word labels on ARC-129's route (D-PS1-3) |
| `systems/needs/src/watch.rs` (new, `#![deny(clippy::float_arithmetic)]`) | the `overcome-watch` Process: prediction, consulted wake, reschedule on `fell-asleep`/`woke` |
| `systems/needs-facts/` (new crate `mineworld-needs-facts`, types only: contracts + serde) | `OvercomeBySleep { person, kss_tenths, awake_since, rested_at }`; `NEEDS_SYSTEM_ID` |
| `systems/needs/src/system.rs` | version bump (Q-PS-12); install the watch; state the fact; its `Wording` if FR-1 C1 is on main (D-PS1-6) |
| `systems/sleep/src/system.rs`, `component.rs`, `event.rs`, `offer.rs`, `interactions.rs` | react to `overcome-by-sleep`; `Asleep.how`; `FellAsleep.how: chosen \| overcome`; `wake` refused `Unavailable` while overcome; offers mirror it; version bump; Wordings (D-PS1-6) |
| `cognition/lm-controller/.../situation.py`, `triggers.py`, `prompt.py` | `_feelings` reads every own record's `felt` (texts selected by locale as attribute labels are); **no domain text composed** |
| `clients/protocol` `MineWorldNeeds.own_needs`, `clients/2d/scripts/hud/readers.gd`, the 3D HUD reader (audited at C2), `clients/agent/src/mineworld_agent/models.py` | read `felt` and its server-rendered texts; the needs `word.*` client `.po` keys for need words are removed in the same commit (one route, no compatibility shim, CLAUDE.md §4 rule 12) |
| `tools/cli/tests/worlds/overcome-town/` (new test world), `tools/cli/tests/overcome.rs` | §1.2 scenarios (T-8, T-8b) |
| `systems/needs/tests/fixtures/tpm-fips/` | FIPS reference curves (CSV) + `SOURCE.md` (D-PS1-1 "Provenance") |
| docs | `MODULE_SPEC.md` (needs, sleep, the `felt` convention), `docs/reference/interaction-list.md`, generated configure schemas, both READMEs, ARC + DEP records; health-affect §3.1 and §5.3 amendment text (Q-PS-1; N4) |

### 1.4 Non-goals

- No bundled world adopts `three-process` or `overcome` (I-PS1-1). Adoption is PS-2, and a research world that relies
  on G-26 additionally waits for G-PS-2 (I-PS1-8).
- `rule` and `motivated` are unchanged; in a three-process world `motivated` would double count C, which is why no world
  adopts until PS-2.
- No health conditions or faculties (PS-3/PS-4); no stress or mood (AF-1); no change to hunger (H-1).
- No removal of LDL triggers (LDL owner, after PS-2).
- G-PS-2 / G-PS-5 (walking or speaking out of, or into, a sleep) stay open; resolved by PS-4.
- No `Wording` mechanism: FR-1 owns it; PS-1 only uses it (D-PS1-6).

### 1.5 Invariants

- **I-PS1-1** With `tiredness_model: linear` (default), every fact, value, word and Observation field that exists today
  is unchanged; the only additions are `felt` (equal to today's words, with server-rendered texts) and the configured
  facts' bytes (version bump).
- **I-PS1-2** Integer only in `three_process.rs` and `watch.rs`, enforced by `#![deny(clippy::float_arithmetic)]`; every
  table committed; same bits on macOS, Linux, Windows.
- **I-PS1-3** No draw: PS-1 consumes no randomness.
- **I-PS1-4** `needs` remains the single owner of tiredness and sleepiness; `sleep` the single owner of being asleep.
  `sleep` links only `mineworld-needs-facts`, never `mineworld-needs`.
- **I-PS1-5** The kernel, contracts and wire protocol are unchanged by PS-1 (a new fact type and record fields only;
  `Wording` comes from FR-1).
- **I-PS1-6** Bounded log: per person per night at most 1 `overcome-by-sleep` + 1 `fell-asleep` + 1 `alarm-set` + 1
  `woke` per `overcome_refractory_minutes`; Process reschedules write no fact.
- **I-PS1-7** The same verdict in affordances and dispatch: the `wake` refusal comes from `may_wake`, which both call.
- **I-PS1-8** A world that relies on G-26 for research claims (an experiment whose measure includes involuntary sleep)
  must not be run before G-PS-2 is closed (PS-4); PS-2 adoption records this as a precondition.
- **I-PS1-9** No cognition or client code composes domain text for these states or facts (FR I-FR-1): felt words come
  from `needs`' labels, fact sentences from the owners' Wordings.

---

## 2. Design

### D-PS1-1 · The three-process tiredness (in `needs`)

**Sources (N1).** The model is written from the primary literature; FIPS is not ported.
- Folkard, S. & Åkerstedt, T. (1992), "A three-process model of the regulation of alertness–sleepiness", in Broughton
  & Ogilvie (eds), *Sleep, Arousal and Performance*, Birkhäuser, 11–26: S, C and the sleep-recovery form.
- Åkerstedt, T. & Folkard, S. (1995), "Validation of the S and C components of the three-process model of alertness
  regulation", *Sleep* 18(1):1–6.
- Åkerstedt, T. & Folkard, S. (1997), "The three-process model of alertness and its extension to performance, sleep
  latency, and sleep length", *Chronobiology International* 14(2):115–123: U, W.
- Åkerstedt, T., Folkard, S. & Portin, C. (2004), "Predictions from the three-process model of alertness", *Aviation,
  Space, and Environmental Medicine* 75(3 Suppl):A75–A83: the parameter set and the KSS transformation used below.

C1's implementer checks every parameter against these papers' text and records, in `SOURCE.md`, the paper and page each
value is taken from; a value found only in FIPS is a bounded discovery reported in the ledger, not adopted silently.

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

In MineWorld units, `T = 1 000·(ha − S)/(ha − la)` in thousandths. With `T₀` stored at `at`:

```text
awake   T(t) = 1 000 − (1 000 − T₀)·e^{d·t}                                   never reaches 1 000
asleep  T(t) = T₀ − t·r_lin              while T > T_bl,  r_lin = 1 000·g·(bl − ha)/(ha − la) ≈ 67.3 /h
        T(t) = T_bl·e^{g·(t − t_bl)}     after,           T_bl = 1 000·(ha − bl)/(ha − la) ≈ 176
```

`e^{x}` for `x ≤ 0` uses a committed 2^(−i/64) table (as `recovery.rs`) with `e^{x} = 2^{x/ln2}`; parameters are integer
millionths per hour. Folds happen only at `fell-asleep` and `woke` (as today), so truncation is bounded per fold
(F-Nb-3). The `linear` model's fold is unchanged code.

**Provenance (N1; Q-PS-3).** `systems/needs/tests/fixtures/tpm-fips/SOURCE.md` and the DEP record state:
1. the integer implementation is written from the papers above; **no FIPS code is ported, translated or linked**;
2. FIPS (Wilson, Strickland & Ballard 2020, *JOSS* 5(51):2340; AGPL-3) is used only as the oracle that produced the
   committed CSV: its version, Git commit, R version, the exact R calls (`FIPS_simulate(…, modeltype = "TPM", pvec =
   TPM_make_pvec())` with the two sleep schedules), the date and the machine are recorded;
3. the CSV is program output (data), regenerable by anyone with FIPS; it is not FIPS code;
4. FIPS is never a build, test-time or runtime dependency; CI reads only the CSV.

### D-PS1-2 · Sleepiness, KSS and words

`alertness = S + C(τ) + U(τ) + W(t_awake)` (milli-units), `S = ha − T·(ha − la)/1 000`;
raw `kss_tenths = round(10·(10.6 − 0.6·alertness))`, kept unclamped (≥ 10) for the overcome limit; the **disclosed**
`kss_tenths` is clamped to 10 … 90, the standard scale. Asleep, no sleepiness is disclosed (KSS rates waking states;
M-14). Words from `sleepiness_thresholds` [55, 65, 75, 85] → `alert`, `drowsy`, `sleepy`, `struggling-to-stay-awake`,
`fighting-sleep`. They follow the KSS anchors' meaning (Åkerstedt & Gillberg 1990, *Int J Neurosci* 52:29–37) in
MineWorld's own short words; **the KSS instrument text itself is not reproduced** (it is © T. Åkerstedt 1990, reproduced
in Shahid et al. 2012, *STOP, THAT and One Hundred Other Sleep Scales*, ch. 47, with a no-adaptation notice), so no
disclosed string or label quotes it. `τ` = (instant mod 86 400) as local hour (calendar convention); `t_awake` = now −
`awake_since`.

**One tiredness row (N3).** Under `three-process`, `words` is `{ hunger, sleepiness }` and `felt` carries hunger and
sleepiness; there is no `tiredness` word anywhere in the record, so no reader sees both the linear `sleepy` (T ≥ 400)
and the KSS `sleepy`. The numeric `tiredness` level (Process S) stays disclosed for controllers that predict sleep
length. Under `linear`, `words` is unchanged and `felt` mirrors it.

### D-PS1-3 · The `felt` list, on ARC-129's route (C2a)

Added to the `needs` record in both models: `[{state, word, band, bands, texts}]` in a fixed order (hunger, then
sleepiness under three-process or tiredness under linear). `state` and `word` are slugs; `band` 0 … `bands − 1`;
`texts` are the server-rendered labels per offered locale, exactly as ARC-129 renders an attribute's words: English is
the declaration in `needs`' own code, other locales are label packs (`systems/needs/labels/<locale>.yaml`, zh_Hans in
this PR) held through `provider_in`, rendered by the one Rust renderer, never a fact, never in a digest. Readers (LM,
2D, 3D, MCP) select a locale as they do for attributes and never translate a slug themselves. The shape is specified
once in MODULE_SPEC §4.2 ("felt states"), so a later pack conforms by documentation, not by a shared type.

**Relation to FR-1's `Wording`.** Two presentation forms, one set of rules (ARC-129 as extended by FR-1 D-FR-2):
`felt` words describe a **state** the holder is in now (a level band); a `Wording` describes a **fact, offer or
refusal** (something that happened or can happen). Both are owner-authored presentation data, English as the
declaration, other locales through the owner's label packs, readers select. The client `.po` keys `word.ok`,
`word.peckish`, … for need words are removed in C2 (they were a second route for owner meaning); `.po` stays for UI
chrome only (ARC-70).

**Bounded discovery to check at C2.** If ARC-129's label loader (`authoring/attributes/src/labels.rs`) cannot be used
by `needs` without pulling attribute-specific types, C2 stops and returns the smallest revision (moving the generic
loader to the SDK) to the operator; it does not fork a second loader.

### D-PS1-4 · The overcome watch (in `needs`; ARC-284 amended)

- Present only when `overcome_from_kss_tenths` is set. One Process per person with needs, started at
  `needs-assigned`, expected end = the predicted instant.
- **Prediction** (pure): from now, step 5 minutes up to a 72 h horizon until raw KSS ≥ limit, then refine minute by
  minute inside the step; if none, end at the horizon and re-predict there. Deterministic, ≤ 900 + 5 evaluations.
- **Reschedule** (`reschedule_process`) on `fell-asleep` (parked: the implementer uses the kernel idiom the meal Process
  uses, recorded as a bounded discovery) and on `woke` (re-predict from `now + refractory` when the waking sleep was
  overcome and ended before its alarm, else from now).
- **Wake (consulted):** if the person is a living Person, awake, and raw KSS now ≥ limit, state `overcome-by-sleep {
  person, kss_tenths, awake_since, rested_at }`, where `rested_at` = the first minute T would recover to
  `overcome_wake_tiredness` asleep (pure, D-PS1-1). Otherwise re-predict. Holder-only.
- **Retirement (N4).** Until A-1 lands, a retired Person does not exist, and the consulted wake already states nothing
  for a non-living Person. When A-1 lands, `needs` declares `observing_lifecycle(Person)` and **ends the
  overcome-watch** at retirement; `needs` is already on A-1's owner list for lazy reads (health-affect §5.3), and the
  watch is added to that row (person-states §8).

**Why 9.5 (C3; Q-PS-4).**
- The standard KSS tops out at 9, "extremely sleepy, fighting sleep": the person is still awake, fighting. The **extended
  KSS** adds **10, "extremely sleepy, can't keep awake" / "falls asleep all the time"** (Shahid et al. 2012, ch. 47,
  Karolinska Sleepiness Scale, citing Åkerstedt & Gillberg 1990). Involuntary sleep is that level.
- Every other word boundary in D-PS1-2 is the scale's own .5 rounding (55, 65, 75, 85). **9.5 is the same rounding
  boundary into level 10.** So the limit is the scale's own anchor for "cannot keep awake", not an authored number.
- Driving and vigilance evidence agrees on direction but gives no lower involuntary threshold: Ingre et al. 2006
  (*J Sleep Res* 15:47–53) found blink duration and lateral-position variability rising steeply at high KSS, with no
  cut-off; Anund et al. 2013 (*PLoS ONE* 8(5):e64782) treat KSS 8–9 as "severe sleepiness" with physiological signs from
  7; a 16-driver simulator study (*European Transport Research Review*, May 2017) found KSS the best predictor of line
crossings, odds ratio 5.4 against a reference at KSS 5 (secondary: abstract only). **None of them reports
  sleep onset that subjects could not resist at 9.0**; 9 is where people still fight. The evidence therefore supports
  9.5 over 9.0, and the ruling stands.
- Caveat, stated in the ARC: TPM's KSS transformation was fitted on the standard 1–9 range, so 9.5 is an
  extrapolation of the model to the extended scale's anchor. FIPS parity (T-1) covers the model, not the anchor.

### D-PS1-5 · `sleep`'s reaction (owner of being asleep)

- On `overcome-by-sleep` for a living, located person who is not asleep: state `fell-asleep { how: overcome }` and
  `alarm-set { alarm }` with `alarm = clamp(rested_at, now + shortest_minutes, now + longest_minutes)`. **No place rule
  is consulted** (Q-PS-6). Not located or already asleep: nothing.
- `Asleep.how` stored; `wake` (asked) while `how == overcome` → `Rejection::Unavailable`; `may_wake` is the one function
  dispatch and `offered` share (I-PS1-7). The refusal's words come from `sleep`'s Wording (D-PS1-6), not a detail
  string any reader renders.
- **Talk (`addressed`, under `woken_by_talk`) and the sleeper's own acts (`acted`: their own `arrived`, their own
  `spoke`) wake them, exactly as for a chosen sleep.** The alarm wakes with `reason: alarm`. After an early waking the
  watch re-collapses them after the refractory while raw KSS ≥ limit (T-8b).
- `FellAsleep` schema +1 (`how`), `SleepSystem` version +1 (Q-PS-12).

**Why not a walk refusal here (C1).** "A body overcome by sleep cannot walk or speak" is a true world rule, but its
owners are `movement` (walk) and `conversation` (speech), and `sleep` cannot refuse their intents: dispatch asks only
the owning System, and no actor-level admission hook was found in the kernel (searched `kernel/src` and
`sdk/rust/src` for admission and `Busy`; `ProcessStart::uninterruptible` in `kernel/src/process.rs` concerns Process
interruption, not actor admission; the implementer re-confirms at C3). The clean placements are:
1. `movement` and `conversation` reduce a sleep fact — rejected: it teaches them that sleep exists, which `sleep`'s
   design forbids ("`movement` and `conversation` never learn that sleep exists", `systems/sleep/README.md`);
2. a kernel actor-admission hook — rejected: a kernel change for one domain rule (CLAUDE.md §4 rule 2);
3. **faculties** (health-affect §3.1: every owner reduces faculty values from `mineworld-health-facts` and `awareness 0`
   admits no act) — **chosen, in PS-4**: `sleep` will contribute `awareness 0` while a person is overcome-asleep, so
   every owner refuses every act by the rule they already reduce. It needs the H-1b crate (frozen, not implemented) and
   PS-4's consumers, so it cannot land in PS-1 without changing a frozen design.
Until then the residual path is pinned by T-8b and bounded by I-PS1-6, and I-PS1-8 keeps research worlds from relying
on it.

### D-PS1-6 · What the person perceives (C2b: no cognition text)

| Moment | Observation / stream | Text the LM seat sees, and its author |
| --- | --- | --- |
| felt word changes | `felt` | the existing generic `feeling` trigger, `I notice how I feel: ` + `state: word` from `felt` texts (state and word are `needs`' labels; the frame is the trigger's existing generic line) |
| overcome | `overcome-by-sleep` (holder), `fell-asleep { how: overcome }` (place audience) | nothing while asleep |
| waking | `woke`; the earlier facts in the stream | the existing generic `I notice that I am awake again.`; the facts' own Wordings |
| asking to get up while overcome | affordance `wake` refused `Unavailable` | the refusal's Wording |

**Who words the facts, and when (sequenced with FR-1; recorded in both designs).**
- **If FR-1 C1 (the `Wording` contract) and C2 (the pending-list gate) are on main at PS-1's implementation base
  (expected: FR-1 is frozen and ahead in the queue):** PS-1 C3 words its kinds through FR-1's hooks, as owners:
  `needs` `word_fact(overcome-by-sleep)` ("I could not keep my eyes open any longer." / no line for others: holder-only);
  `sleep` `word_fact(fell-asleep)` with `how` ("I fell asleep where I was." / "{0} fell asleep where they were.",
  and the chosen form) and `word_fact(woke)` (reason), and `word_refusal(wake, Unavailable)` ("I cannot get up yet: I
  am still overcome by sleep."). `fell-asleep` and `woke` then leave FR's pending list (owner row `sleep`, FR-2), which
  the gate allows (pending = frozen − worded). FR I-FR-6 makes this mandatory for the new kind `overcome-by-sleep`.
- **If PS-1 lands before FR-1 C2:** no text is composed anywhere for these kinds (I-PS1-9); the LM seat perceives the
  bare facts as every other unworded kind today. FR-1 C2's implementer adds `overcome-by-sleep` (owner `needs`, FR-2
  consumption/needs row) to the frozen pending list, and `fell-asleep`/`woke` stay on `sleep`'s FR-2 row. This
  cross-reference is recorded in `pr-fr-worded-facts.md` §11.

Others in the place perceive `fell-asleep` as today (the sleeper shown asleep); `how` is public (one can see somebody
collapse onto a bench).

---

## 3. Tests (integration first; no getter tests)

| ID | Test (crate / file) | Asserts |
| --- | --- | --- |
| T-1 | `needs` `three_process::tests::matches_fips_reference` (fixture) | every 15-min sample over 72 h continuous wake and over 7 days of 23:00–07:00 sleep: \|ΔKSS\| ≤ 1 tenth, \|ΔT\| ≤ 2 |
| T-2 | `needs` `three_process::tests::recovery_breakpoint` | linear segment slope ≈ 67.3/h above T_bl, exponential below; recovery from T = 804 reaches 150 at the FIPS minute ± 3 |
| T-3 | `needs` `tests/sleepiness_words.rs` (world built in code) | a 07:00 riser's words change at the fixture's crossing minutes **± 3 minutes** (alert → drowsy ≈ 22:45); **asleep: no sleepiness in the record** (M-14); under three-process no `tiredness` word anywhere (N3) |
| T-4 | `needs` `tests/linear_unchanged.rs` | `linear` world: every disclosed field equals the base build's for a 3-day script; `felt` equals `words` |
| T-5 | `needs` `tests/overcome_watch.rs` | a never-sleeping person gets exactly one `overcome-by-sleep` at the predicted minute (± 0, integer prediction) of night 2; a person who sleeps normally gets none in 7 days; refractory honoured after an early talk-wake |
| T-6 | `sleep` `tests/overcome.rs` | reaction ignores `own_home_only`; `wake` refused `Unavailable` at dispatch **and** in offers; talk wakes; alarm = clamped `rested_at` |
| T-7 | `needs`/`sleep` config tests | `overcome` with `linear` is a configuration error naming the parameter; bounds checked |
| T-8 | `tools/cli/tests/overcome.rs` (real binary, `overcome-town`) | §1.2 first checkpoint end to end, SIGKILL mid-sleep and resume, facts byte-identical to the uninterrupted run; two runs byte-identical |
| **T-8b** | `tools/cli/tests/overcome.rs` | §1.2 second checkpoint: a controller that sends `walk-to` (and, separately, `say`) while overcome-asleep is woken (`reason: acted`), is overcome again exactly `overcome_refractory_minutes` later while raw KSS ≥ limit, and over a whole night of such acts every 5 min stays within I-PS1-6 |
| T-9 | `cognition/lm-controller` `tests/test_felt.py` | `_feelings` reads `felt` from any record **about the observer**; a fake second pack's `felt` renders with no code change; a `felt` in a record about another person is ignored (M-13); `feeling_due` on `felt`; recorded renders for worlds without `felt` unchanged; no new literal domain string in cognition (grep test against the overcome wordings) |
| T-10 | clients: `clients/protocol/checks/needs_check.gd`, `clients/agent/tests/test_needs_view.py` | `felt` rows from server-rendered texts in en and zh_Hans; the removed `.po` need-word keys are not read |
| T-11 | goldens | Market Town and commute-town re-record only configured-fact bytes and `history` lines (the H-1a method, `pr-h1-malnutrition.md` header table); diff shown |
| T-12 | `systems/installed/tests/wordings.rs` (FR-1 C2's gate), only if FR-1 C2 is on main | `overcome-by-sleep`, `fell-asleep`, `woke` and the `wake` refusal are worded for the actor and one other perceiver |

Validation is crate-scoped (`cargo test -p mineworld-needs -p mineworld-sleep -p mineworld-needs-facts`, `cargo clippy`
on those crates with the float lint, the CLI tests by name, the Python and GDScript checks named above). CI on the exact
head is the gate (R-LOAD-1); no local full workspace.

### 3.1 Planted mutants (each must be caught)

| M | Mutation | Caught by |
| --- | --- | --- |
| M-1 | drop U (afternoon dip) from alertness | T-1 |
| M-2 | recovery exponential from the start (no breakpoint) | T-1, T-2 |
| M-3 | C peak at 16:00 instead of `p` 16.8 h | T-1, T-3 |
| M-4 | words read T instead of KSS under three-process | T-3 |
| M-5 | watch fires without consulting (states the fact at the predicted instant even if the person slept meanwhile) | T-5 |
| M-6 | no refractory | T-5, T-8b (fact count) |
| M-7 | `sleep` consults `allowed` for overcome sleep | T-6, T-8 |
| M-8 | offers show `wake` available while overcome (dispatch refuses) | T-6 |
| M-9 | `linear` path routed through the new fold | T-4, T-11 |
| M-10 | `_feelings` reads only the `needs` record | T-9 |
| M-11 | a float `exp` (`f64::exp`) in the fold | **`cargo clippy` with `#![deny(clippy::float_arithmetic)]`** (structural; N2) |
| M-12 | an own act while overcome-asleep does **not** wake (the sleeper stays asleep while walking) | T-8b |
| M-13 | `felt` read from another person's record (privacy) | T-9 |
| M-14 | sleepiness disclosed while asleep | T-3 |

---

## 4. Execution contract

| Commit | Implementation | Deterministic validation | LLM logic review |
| --- | --- | --- | --- |
| C1 `feat(needs): three-process sleep pressure and felt sleepiness` | D-PS1-1, D-PS1-2, parameters, `awake_since`, version bump, FIPS fixture + SOURCE.md (provenance), DEP | T-1 … T-4, T-7 (needs part); M-1 … M-4, M-9, M-11, M-14 | review against §2, the papers and the fixture; every parameter traced to a page |
| C2 `feat(needs,cognition,clients): the felt list on ARC-129's route` | D-PS1-3, label pack, cognition and client readers, `.po` need-word keys removed | T-4, T-9, T-10; M-10, M-13 | change-amplification check: a fake pack's `felt` reaches all readers; one localisation route |
| C3 `feat(needs,sleep): overcome by sleep (G-26)` | `mineworld-needs-facts`, D-PS1-4, D-PS1-5, D-PS1-6 (Wordings if FR-1 is on main, else pending-list note) | T-5, T-6, T-7, T-8, T-8b, T-12; M-5 … M-8, M-12 | ownership and cycle check (`cargo tree`), I-PS1-6 bound, no cognition text |
| C4 `docs: sleep pressure, overcome, felt; ARC and DEP; goldens` | MODULE_SPEC, interaction-list, READMEs, schemas, ARC (incl. the 9.5 caveat), health-affect §3.1 and §5.3 amendments, re-record | T-11; schema generator check | doc/code agreement review |

Each commit's three items (implementation, deterministic validation, LLM logic review) are tracked separately with
evidence; `[x]` requires the work and the evidence; an inapplicable item is `N/A` with its reason.

- **Base:** `origin/main` at the implementation session's start, recorded in the handoff. Prefer a base with FR-1 C1–C2
  merged (D-PS1-6). Coordinate the `needs` and `sleep` version numbers with H-1a and LT-s (Q-PS-12: whichever merges
  second takes the next number, one re-record each).
- **Owner:** one implementation session, one worktree under `/Users/yuema137/mineworld-worktrees/`, one branch.
- **Spending:** none (no model calls; FIPS runs locally once, in R, to produce the fixture).
- **Stop and return to the operator if:** the FIPS parity tolerance cannot be met in integers; a TPM parameter differs
  between the papers and FIPS; the kernel lacks a reschedule/park idiom for the watch; ARC-129's loader cannot serve
  `needs` without a fork (D-PS1-3); any bundled world's behaviour (not bytes) changes; a contract or kernel change
  appears necessary.

## 5. Acceptance

- **AC-PS1-1** (I-PS1-1) A world that does not opt in: identical facts, values, words and Observations; only the
  configured facts' bytes and the `felt` field are new; re-record diff shown.
- **AC-PS1-2** FIPS parity (T-1) on every platform in CI.
- **AC-PS1-3** The §1.2 scenarios pass on the real binary with kill/resume and replay byte identity (T-8, T-8b).
- **AC-PS1-4** A felt crossing is perceived identically by an LM seat (trigger line) and a rule seat (same `felt`
  record) at the same instant (T-3, T-9).
- **AC-PS1-5** Bounded facts (I-PS1-6) under a controller that is woken by talk, or acts, every 5 minutes all night
  (T-5, T-8b).
- **AC-PS1-6** No cognition or client code composes text for the new states or facts (I-PS1-9; T-9).

## 6. Ledger (live; empty until implementation)
