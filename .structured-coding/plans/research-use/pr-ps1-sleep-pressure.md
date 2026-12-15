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

**Execution session:** 2026-12-13, worktree `/Users/yuema137/mineworld-worktrees/impl-ps1`, branch
`impl/ps1-sleep-pressure`, base `origin/main @ d1d535bc0`. Handoff: `handoff-ps1.md`. FR-1 C1/C2 are **not** on the
base (no `Wording` type in `sdk`, `kernel`, `systems`): D-PS1-6's second branch applies (no text composed; T-12 N/A).

### 6.1 Progress

| Commit | Implementation | Deterministic validation | LLM logic review |
| --- | --- | --- | --- |
| C1 three-process + felt sleepiness | see §6.3 | see §6.4 | see §6.5 |
| C2 `felt` on ARC-129's route | **STOPPED** at the D-PS1-3 stop condition (F-PS1-5); returned to the operator | — | — |
| C3 overcome by sleep | see §6.3 | see §6.4 | see §6.5 |
| C4 docs, ARC/DEP, goldens | not started (waits on the C2 ruling for MODULE_SPEC's `felt` text) | — | — |

### 6.2 Findings and bounded deviations

- **F-PS1-1 (parameters, N1).** FIPS 0.2.1's `TPM_make_pvec()` cites Ingre et al. 2014 (*PLoS ONE* 9(10):e108679) as
  its default source. That paper is open access (PMC4203690); its Methods "The model equations", eqs. 1.1–1.9, state
  la 2.4, ha 14.3, d −0.0353, g ≈ −0.3813, bl 12.2, Wc −5.72, Wd −1.51, Cm 0, Ca 2.5, p 16.8, Um −0.5, Ua 0.5, KSS
  10.6 / −0.6, attributing the main ones to Åkerstedt & Folkard (1990) and their publication to Åkerstedt et al. (2004,
  2007). **No parameter differs between the paper and FIPS**, so the stop condition does not apply. Limitation: the
  page-level location inside Åkerstedt, Folkard & Portin (2004) was not checked (not open access); SOURCE.md records the
  equation numbers in Ingre et al. 2014 instead. The model is written from the equations; FIPS's source was read only
  to learn its call conventions and cross-check the defaults.
- **F-PS1-2 (a sleep that starts above the break level).** FIPS computes the break time `(bl − S₀)/(g·(bl − ha))`
  even when it is negative and then evaluates the exponential from that negative instant, which makes S jump at sleep
  onset. The papers' equations do not define the case; `three_process::asleep` applies the exponential from the onset
  level (continuous). Neither committed curve contains the case (every onset is below bl), so parity is unaffected.
- **F-PS1-3 (`awake_since` derived, not stored).** Tiredness is folded only at genesis, `fell-asleep` and `woke` (a meal
  folds hunger alone), so an awake tiredness level's instant is the waking (or genesis) instant. `Needs::awake_since()`
  reads it; the stored `Needs` shape and schema stay as they were, so a linear world's state bytes are unchanged
  (I-PS1-1). Deviation from §1.3's "`Needs` gains `awake_since`"; same value, no new state.
- **F-PS1-4 (sleep inertia reaches the overcome limit; for the operator before PS-2).** The raw KSS includes W
  (D-PS1-2, as FIPS's KSS vector does). W is −5.72 at waking, worth +3.4 KSS. So (a) a person woken in the night after a
  short sleep reads well above 9.5 for the first minutes, and the watch overcomes them about a minute after any
  non-overcome waking at night (e.g. woken at 03:00 after 4 h: S + C + U + W ≈ 0.1, KSS ≈ 10.5); (b) at genesis
  `awake_since` is the genesis instant, so a person authored with a high tiredness (the section default is 700) is
  overcome at once: at 07:00 with T = 700, KSS ≈ 11.7. Both are the model taken literally (involuntary return to sleep
  while groggy is real), but they interact with every controller's wake decision. PS-1 ships no world that adopts it
  (I-PS1-1); PS-2 adoption must decide whether the overcome limit reads the KSS with or without W, and what genesis
  means for `awake_since`. Not changed here: either choice changes a frozen formula (D-PS1-2).
- **F-PS1-5 (D-PS1-3 stop condition: ARC-129's loader cannot serve `needs`).** Audit of
  `authoring/attributes/src/labels.rs` and `context.rs`: label files are decoded by the **attributes** pack's owner
  context (`AttributesContext`, `Labels::build(label_files, &catalogue)`), every key is a `QualifiedId` checked against
  the attribute catalogue (`UnknownAttribute` otherwise), the per-entry shape is attribute-specific (`label`, `phrase`,
  `flag`, `words` by value slug, `perceived_as`), and a provider reaches them only through
  `Labels::from_contexts`, which is `None` unless the world enables `attributes` (notices and employment use it because
  they own attributes). `needs` could use it only by declaring felt states as attributes (a different concept, and
  attributes becomes required) or by a second loader (forbidden). **C2 is stopped**; the smallest revision for the
  operator: move the generic part (`format: 1`, `locale` = stem, merge order world > packs, `DuplicateLabel`, the
  string bounds, `JoiningWords`) into `mineworld-authoring` as `LabelPack<K>` keyed by an owner-validated key, read
  from each owner's own `labels/` directory by its own context, with attributes' entries one instance; `needs` then
  declares `felt.<state>.<word>` keys. That is a cross-pack authoring change (ARC-129 amendment), so it needs the
  operator's ruling. C1 and C3 do not depend on it: the LM seat already reads `words` generically
  (`situation.py` `_feelings`), so a three-process `sleepiness` word reaches the `feeling` trigger today; the 2D HUD has
  no `.po` keys for the five sleepiness words, which matters only once a world adopts `three-process` (PS-2).
- **F-PS1-6 (test placement).** `mineworld-needs` has no dev-dependencies by design (its integration tests live in
  `systems/consumption/tests/needs_*.rs`, avoiding a crate cycle). T-3/T-4/T-5/T-6/T-7 therefore live there
  (`needs_sleepiness.rs`, `needs_linear_unchanged.rs`, `needs_overcome.rs`); T-1/T-2 are unit tests in
  `three_process.rs` reading `systems/needs/tests/fixtures/tpm-fips/` with `include_str!`, as designed.
- **F-PS1-7 (crate path).** `mineworld-needs-facts` is `systems/needs/facts`, listed as a workspace member, following the
  `systems/messages/postage` precedent (a nested vocabulary crate, outside the `systems/*` pack glob).
- **F-PS1-8 (`how` without a schema bump).** `how` is written only when `overcome` (`skip_serializing_if` chosen) on
  `fell-asleep`, `alarm-set` and `Asleep`, and decodes with a default, so every chosen sleep's facts and state are the
  bytes they were and no event or component schema changes. Deviation from D-PS1-5's "`FellAsleep` schema +1"; it keeps
  I-PS1-1 strictly (a schema bump would change every chosen `fell-asleep` envelope in every bundled world).
  `SleepSystem` 2 → 3 and `NeedsSystem` 3 → 4 as Q-PS-12 says (H-1a, not yet merged, re-numbers if it lands second).
- **F-PS1-9 (the watch's kernel idiom).** `reschedule_process(id, None)` parks a process (no expected end), and a
  later `reschedule_process(id, Some(t))` resumes it; a wake for a superseded end is ignored (`kernel/src/view.rs`).
  The stop condition "no reschedule/park idiom" does not apply. Which process watches a person is kept in a small owned
  component `overcome-watched`, written only in worlds that set the limit.
- **F-PS1-10 (the D-PS1-5 reaction's bounds).** The alarm is `clamp(rested_at, now + shortest_minutes, now +
  longest_minutes)` with the terms in force at the person's place; with the defaults (15 … 840) a recovery from ≈ 795
  takes ≈ 9.8 h and is not clamped.

### 6.3 Implementation

- `systems/needs/src/three_process.rs` (new, `#![deny(clippy::float_arithmetic)]`): `ThreeProcess` parameters in
  integers; `awake`, `asleep` (linear then exponential), `alertness_micro`, `kss_tenths` (raw, rounded half up),
  `disclosed_kss` (10 … 90); committed tables `HALVING` (2^(−i/64)·10⁹) and `COSINE` (96 points a day), both computed
  with R 4.6.2; `SleepinessWord` (five words, MineWorld's own).
- `level.rs`: `Rates.tiredness: Curve { Linear | ThreeProcess }`; `current` dispatches; the linear path is the
  unchanged code (M-9).
- `interactions.rs`: `tiredness_model`, `three_process`, `circadian_peak_minute` (actor-scoped), `sleepiness_thresholds`,
  `overcome_from_kss_tenths` (none by default), `overcome_wake_tiredness` 150, `overcome_refractory_minutes` 15;
  configured schema 3 → 4; `validate_authored` split into `hunger_fields` and `tiredness_fields`
  (`needs-tiredness-parameter-conflict`, `needs-overcome-needs-three-process`); `requires` adds `sleep` when overcome.
- `component.rs`: `Needs::awake_since`, `Needs::raw_kss_tenths`.
- `disclose.rs`: under three-process `words { hunger, sleepiness? }`, `sleepiness { kss_tenths, word }` awake only,
  `tiredness_model`, tiredness rates omitted; linear unchanged.
- `watch.rs` (new, float-denied): `OvercomeWatch`, `WatchState`, `Watched`, `predict` (5-min steps, minute refine,
  72 h horizon), `rested_at` (bisection), `watching`.
- `system.rs` (needs): version 4; starts the watch at `needs-assigned`; parks on `fell-asleep`; re-arms on `woke`
  (refractory after an early overcome waking); `wake` consults and states `overcome-by-sleep` to the holder.
- `systems/needs/facts` (new crate): `OvercomeBySleep`, `NEEDS`.
- `systems/sleep`: `How`; `fell-asleep`/`alarm-set`/`Asleep` carry it; reacts to `overcome-by-sleep` with no place
  rule; `may_wake` refuses `Unavailable` while overcome, and the offer asks `may_wake` (I-PS1-7); version 3.
- **F-PS1-11 (T-8b through the binary).** No hosted controller of `mineworld run` acts while asleep: the rule
  controller takes no stride and answers nothing asleep (`cognition/rule-controller/src/act.rs` `step`,
  `needs.rs` `asleep`, `ARC-286`), and scheduled acts cover only `publish-notice` / `send-message`. So the binary
  cannot produce "a controller sends `walk-to` while overcome-asleep". T-8b's claim (own act wakes, overcome again
  after exactly the refractory, I-PS1-6 bound over a night of walking every 5 minutes) is pinned in-process with the
  real packs by `needs_overcome.rs::a_walk_wakes_her_and_the_watch_waits_out_the_refractory`; the CLI test covers
  T-8 (kill/resume, replay identity). A binary T-8b would need a test controller kind, which is out of scope.
- **F-PS1-12 (T-5 M-5 seam).** The design's M-5 ("the watch fires without consulting") is not observable once
  `fell-asleep` parks the watch: a sleeper's watch never falls due. The catching test is therefore a person who goes
  to bed before the predicted minute (`going_to_bed_before_the_limit_is_never_overcome`), and the mutant removes both
  the park and the consult.

### 6.4 Validation (local; GitHub CI does not gate, operator 2026-12-13)

All runs on the working tree based on `d1d535bc0`, through `cast-slots/with-slot.sh`, one package per command, sccache
on; machine load 8–34 (other lanes).

| Claim | Command | Result |
| --- | --- | --- |
| T-1 FIPS parity (every 15-min sample, 72 h wake and 7 nights + 48 h; \|ΔT\| ≤ 2, \|ΔKSS\| ≤ 1 tenth) | `cargo test -p mineworld-needs --lib` | **PASS** (19 tests) |
| T-2 break point; 804 → 150 at FIPS's 586 min ± 3 | same | **PASS** |
| T-3 crossing minutes ± 3 (FIPS: drowsy 941, sleepy 1031, struggling 1154, fighting 2456 min after 07:00); nothing asleep; no tiredness word | `cargo test -p mineworld-consumption --test needs_sleepiness` | **PASS** |
| T-4 linear record byte-identical to the base build's (433 lines, written with the base sources stashed, `MINEWORLD_WRITE_NEEDS_GOLDEN=1`) | `--test needs_linear_unchanged` | **PASS** |
| T-5/T-6 overcome at the predicted minute (181 020 s = 07:00 + 2 597 min; FIPS 2 598), holder-only, cafe (not residential), alarm = `rested_at`, `wake` `Unavailable` at dispatch and offer, alarm wakes; walk wakes and re-overcome exactly 15 min later, bounded; normal sleeper none in 7 days; bed before the limit none | `--test needs_overcome` | **PASS** (5 tests) |
| T-7 configuration refusals and bounds | `--test needs_sleepiness` | **PASS** |
| existing needs/sleep/consumption suites | `cargo test --no-fail-fast -p mineworld-consumption`, `-p mineworld-sleep`, `-p mineworld-needs-facts` | **PASS** |
| clippy `-D warnings`, all targets, incl. `#![deny(clippy::float_arithmetic)]` in `three_process.rs` and `watch.rs` | `cargo clippy -p mineworld-needs -p mineworld-needs-facts -p mineworld-sleep -p mineworld-consumption --all-targets -- -D warnings` | **PASS** |
| generated reference | `cargo run -p mineworld-cli -- reference --out docs/reference` | regenerated: `interaction-list.md`, `schema/configure-needs.schema.json` |
| C1 alone (the commit's own tree, C3 stashed): needs lib, consumption `needs_sleepiness`, `needs_linear_unchanged`, `needs_lazy`, `needs_configuration`, clippy | as above | **PASS** |

### 6.5 LLM logic review (implementer's own; the red team reviews independently)

- **Ownership and cycles (C3).** `needs` → `sleep` (types) → `mineworld-needs-facts`; `needs` → `mineworld-needs-facts`;
  `sleep` never links `mineworld-needs` (I-PS1-4). `needs` writes only `Needs`, `Nourishment`, `Watched` and its own
  Process; `sleep` alone writes `Asleep` and decides being asleep. No kernel, contract or protocol file changed
  (I-PS1-5).
- **One verdict (I-PS1-7).** `offered` asks `may_wake` for the asleep `wake` offer; dispatch's `validate` and `resolve`
  ask the same function. M-8 pins it.
- **I-PS1-6.** Reschedules write no fact; per overcome: one `overcome-by-sleep`, one `fell-asleep`, one `alarm-set`,
  one `woke`; the refractory spaces re-overcomes (M-6). The watch's fallback re-arm at `now + refractory` (if no sleep
  followed) also respects the bound.
- **No cognition text (I-PS1-9).** No Python, GDScript or client file changed; nothing composes words for the new
  fact or refusal. FR-1's Wordings are not on the base (D-PS1-6 second branch); FR-1 C2's implementer adds
  `overcome-by-sleep` (owner `needs`) to the pending list.
- **Determinism (I-PS1-2, I-PS1-3).** Integer only, lint-enforced in both new modules; no draw; prediction is a pure
  function of stored state and parameters; the CLI test compares two runs and kill/resume byte for byte.
- **Size.** `three_process.rs` ≈ 700 lines, of which ≈ 165 are the two committed tables and ≈ 230 tests; the
  model functions are each under 40 lines. `needs/src/system.rs` grew to ≈ 560 lines (the watch's three reactions
  are small free functions; the pure prediction is in `watch.rs`). `interactions.rs` grew to ≈ 640 lines, mostly
  parameter declarations and their bounds; a later split of the tiredness parameters into their own module would be
  conceptual, not required now.
- **Technical debt recorded.** F-PS1-4 (inertia and the limit) is a model decision for PS-2, not code debt. The
  `OvercomeLimit` reference schema states the inner type's bounds (0 … 65 535) rather than 50 … 150; the parameter's
  description states the real bound and decode refuses outside it.

### 6.6 Planted mutants (each alone, then the file restored; `_scratch/ps1/scripts/mutate.py`)

| M | Mutation (exact edit) | Caught by | Result |
| --- | --- | --- | --- |
| M-1 | alertness `s + c + u + w` → `s + c + w` | `matches_fips_reference` | CAUGHT |
| M-2 | no break point (exponential from the start) | `recovery_breakpoint` | CAUGHT |
| M-3 | circadian peak fixed at 16:00 | `matches_fips_reference` | CAUGHT |
| M-4 | sleepiness word from tiredness / 10 | `a_seven_o_clock_riser_feels_each_word_at_the_fixtures_minute` | CAUGHT |
| M-5 | watch neither parked by `fell-asleep` nor consulting state or KSS | `going_to_bed_before_the_limit_is_never_overcome` (F-PS1-12) | CAUGHT |
| M-6 | no refractory after an early waking | `a_walk_wakes_her_and_the_watch_waits_out_the_refractory` | CAUGHT |
| M-7 | overcome reaction consults the place rule | `a_walk_wakes_…` (the walk leaves her in the flat/cafe) and T-5 | CAUGHT |
| M-8 | offer shows `wake` available while overcome | `ana_is_overcome_once_at_the_predicted_minute_of_night_two` | CAUGHT |
| M-9 | linear routed through the three-process curve | `a_linear_world_discloses_what_the_build_before_ps1_disclosed` | CAUGHT |
| M-11 | a float `exp` in `decay_nano` | `cargo clippy -p mineworld-needs -- -D warnings` (`float_arithmetic`) | CAUGHT |
| M-12 | an own arrival does not wake an overcome sleeper | `a_walk_wakes_…` | CAUGHT |
| M-14 | sleepiness disclosed while asleep | `asleep_no_sleepiness_and_never_a_tiredness_word` | CAUGHT |
| M-10, M-13 | `_feelings` / `felt` reader mutants | — | N/A: C2 stopped |

Each catch is a test failure (panicking assertion) or a lint error, not a compile error (logs in
`_scratch/ps1/mutant-logs/`).

### 6.7 Validation of the reached packages (C3 head)

| Claim | Command | Result |
| --- | --- | --- |
| T-8 real binary: Ann overcome once at 07:00 + 2 597 min (FIPS 2 598 ± 3), to her alone; `fell-asleep { how: overcome }` in the park; `woke { reason: alarm }` at the `alarm-set` instant; a second run byte-identical; `--days 2` stops mid-sleep (asserted) and `--days 3` continues byte-identical; SIGKILL after `day 2` and resume byte-identical (the kill landed: the "finished before the kill" branch did not print) | `cargo test -p mineworld-cli --test overcome` | **PASS** (first run FAIL: a one-part routine for Bob is refused by `schedule`; fixed in the test world) |
| reference regenerated and checked; `sleep-until` (pre-N2 save still refused by drift on sleep; two-day summary unchanged); sleep and needs sections; needs fixtures; food energy; interactions | `cargo test -p mineworld-cli --test reference --test sleep_until --test sleep_sections --test needs_sections --test needs_fixtures --test needs_rows_parity --test food_energy --test interactions` | **PASS** (Godot-only `needs_rows_parity` ignored: not run) |
| acceptance vocabulary and composability | `cargo test -p mineworld-acceptance --test configuration_vocabulary --test ac1_composability --test seam_vocabulary --test precursor_vocabulary` | **PASS** |
| bodies isolation (reads `systems/`) | `cargo test -p mineworld-bodies --test isolation` | **PASS** |
| server facts and headless | `cargo test -p mineworld-server --test facts --test headless` | **PASS** |
| 2D/3D HUD and MCP `felt` readers | — | **NOT RUN**: C2 stopped; no client or cognition file changed |
| `scripts/ci_impact.py` | `--base d1d535bc0 --head HEAD` | needs and sleep reach 31 dependent packages (≈ full suite); not run locally (R-LOAD-1); the remote PR CI is informational only (operator 2026-12-13) |

### 6.8 Operator rulings of 2026-12-13 ("两条都照建议", relayed by the coordinator) and their implementation

- **F-PS1-4 ruled:** the overcome watch reads the KSS without sleep inertia; the felt word keeps W; at genesis the
  waking instant derives from the routine. Implemented (`4747f14f5`): `three_process::overcome_kss_tenths` reads
  `S + C + U` (the ruling says "S and C"; C is read here as the circadian processes C and its 12-hour harmonic U,
  as FIPS's own default `alertness ~ s + c + u` does, so FIPS parity of the predicted minute stands; excluding U as
  well would be a one-line change); `waking.rs` derives `awake_since` at genesis from schedule's `Routine` and home's
  `home_of` (the latest part of the routine that leaves home, at or before genesis; else genesis); `Needs` carries an
  optional `genesis` marker, written only in a three-process world. Tests: `a_person_woken_at_night_is_not_overcome_for_grogginess`,
  `high_tiredness_at_genesis_overcomes_only_when_s_and_c_say_so` (consumption), Carol's `awake_since` = 06:00 (CLI).
- **F-PS1-5 ruled:** the generic label-pack rules moved into `mineworld-authoring` (`authoring/src/labels.rs`:
  `LabelMerge`, `LabelPack<K, V>`, `label_locale`, `LabelRefusal`); attributes now uses them (its `Merging` and locale
  check delegate; behaviour unchanged, its 47 + label tests pass); `needs` is a second owner (`systems/needs/src/felt.rs`,
  `labels/zh_Hans.yaml`). ARC-129 amended; ARC-395 records the PS-1 decision.
- **C2 done:** `felt` in the `needs` record (both models); readers: LM `_feelings` reads every own record's `felt` in
  the seat's locale, falling back to the `words` map for recordings made before PS-1; the agent's `NeedsLine.felt`;
  the protocol module's `MineWorldNeeds.row_text(row, locale)` used by the 2D panel and the 3D HUD; the client
  catalogs' nine need-word keys removed (`en.po`, `zh_Hans.po`, `messages.pot`), and the acceptance list of pack words
  now holds only employment's lateness levels.
- **F-PS1-13 (English words):** `felt`'s English is the pack's declaration and equals the slugs where the slug is a word
  (`ok`, not the catalog's former "fine"; state names lower case), so an LM seat's prompt in a linear world is
  byte-for-byte what it was. The visible cost: the English HUD row reads "hunger: ok" where the catalog said
  "Hunger: fine". A one-line change in `felt.rs` if the operator prefers the catalog's words (it changes LM prompts).
- **F-PS1-14 (recorded fixtures predate `felt`):** `tests/fixtures/observations/needs/*.json` were recorded before
  PS-1 and are not hand-edited (their SOURCE.md). Readers fall back to the slugs for them, so the hand-written row
  oracles `rows*.{en,zh_Hans}.txt` now show slugs for the need rows. A re-recording (a reviewed change with new hashes)
  would bring the server's words into those fixtures; follow-up.
- **DEP renumbered:** DEP-169 is LT-c's (#844, merged); the FIPS record is **DEP-170**.
- **ARC number:** ARC-394 is LT-a's (#851); main ends at ARC-390, RP-a holds 391 (#845), #852 holds 392, the CC-d lane
  393. The PS-1 record is **ARC-395**.

### 6.9 Validation of the C2 and rulings head (local)

| Claim | Command | Result |
| --- | --- | --- |
| generic label pack: world wins, packs collide, locale = stem, never English | `cargo test -p mineworld-authoring --lib labels` | **PASS** |
| attributes unchanged on the generic rules | `cargo test -p mineworld-attributes-model`; CLI `attributes_labels` | **PASS** |
| needs: shipped zh_Hans pack labels every state and word; unknown keys refused; half-labelled → English | `cargo test -p mineworld-needs` | **PASS** |
| `felt` mirrors `words` in both models, with en and zh_Hans texts; linear golden unchanged with `felt` removed | consumption `needs_sleepiness`, `needs_linear_unchanged` | **PASS** |
| ruling F-PS1-4: night waking not overcome for grogginess; genesis 700 not overcome, 990 at the first minute; all T-5/T-6 | consumption `needs_overcome` (7) | **PASS** |
| T-8 + Carol's routine waking 06:00; reference | CLI `overcome`, `reference` | **PASS** |
| T-9 LM `_feelings` (every own record, locale, other's record ignored, trigger, old recordings, no domain text) | `uv run pytest tests/test_felt.py tests/test_needs_prompt.py tests/test_needs_triggers.py` | **PASS** (22) |
| T-10 agent `felt` (own records only) | `uv run pytest tests/test_needs_view.py` | **PASS** (30) |
| T-10 GD reader: rows carry server words, locale selection, slug fallback | `godot --headless --path clients/protocol --script res://checks/needs_check.gd` (after `--import`) | **PASS** (0 failures); attributes check PASS |
| 2D and 3D scripts parse | `scripts/ci_gdparse.py` | **PASS** (75 + 170 scripts) |
| 3D needs rows equal the (updated) oracle in en and zh_Hans | `cargo test -p mineworld-cli --test needs_rows_parity -- --ignored` | **PASS** |
| catalogs: no unused or missing key | `cargo test -p mineworld-acceptance --test client_text` | **PASS** |
| clippy `-D warnings` | authoring, attributes-model, needs, sleep, consumption, all targets | **PASS** |

| M | Mutation | Caught by | Result |
| --- | --- | --- | --- |
| M-10 | `_feelings` reads only the `needs` record | `test_felt.py` (3 tests) | CAUGHT |
| M-13 | `felt` read from every entity's records | `test_a_felt_list_about_somebody_else_is_ignored` | CAUGHT |
| M-15 | the overcome limit reads the felt KSS (with W) again | `a_person_woken_at_night_…`, `high_tiredness_at_genesis_…` | CAUGHT |
| agent suite (all, 14 min) | `uv run pytest -q` in `clients/agent` | first run 2 FAIL: the golden tool list (`docs/reference/agent-tools.json`) and `test_every_string_outside_world_text_is_constrained` (felt texts were plain `str`); fixed: felt texts are `WorldText` labels, golden regenerated; `test_cli.py`, `test_world_text.py`, `test_needs_view.py` **PASS**, ruff and pyright clean |

### 6.10 Red-team review of #848 (PASS-WITH-NITS, `_reviews/848-20261213.md`) and its fixes

- **C1 (HUD generic):** `MineWorldNeeds.own_felt(obs)` walks every own record's `felt`; `feeling_rows(obs)` gives those
  rows with `needs`' extras (a level for a bar, the food-energy reserve) for its own states, and falls back to
  `own_needs` for recordings without `felt`. The 3D HUD shows `feeling_rows` once, at the first record carrying `felt`
  (or the needs record); the 2D panel lists any other own record's `felt` states in that record's panel. T-10:
  `needs_check.gd` `_felt_any_pack` (a fake `affect` pack's state reaches the rows, with no bar, and a `felt` in Bob's
  record is not mine). Mutant M-16: `own_felt` reads only the `needs` record.
- **C2 (English words):** the label-pack rule refuses an `en` file (English is the owner's declaration, ARC-129), so the
  natural wording is restored **in the declaration itself** (`felt.rs`): "Hunger", "Tiredness", "Sleepiness", `ok` →
  "fine", the other words as the former catalog had them. The LM seat and every HUD now read the same owner words
  (F-PS1-13 withdrawn). Linear-world prompts change from slugs to these words: no scripted cassette pins a needs
  prompt (searched every non-code test asset for `tiredness`: only the needs observation fixtures and row oracles),
  so the hand-written prompt tests are updated instead. The needs fixtures are re-recorded through their recorder
  (F-PS1-14 closed) and the slug row oracles are reverted.
- **ARC-395** records "C" = C and its 12-hour harmonic U.
- **N1:** `mineworld-needs` now links `mineworld-schedule` and `mineworld-home` (read-only: `Routine`, `home_of`, for
  the genesis waking). Neither depends back on `needs`: `systems/schedule/Cargo.toml` and `systems/home/Cargo.toml`
  name no needs crate in `[dependencies]` or `[dev-dependencies]`; cargo would refuse a cycle anyway.
- **N2:** PS-1 keeps ARC-395; #847 (initial relationships) takes ARC-396 (coordinator, 2026-12-13).
- **Fixtures (F-PS1-14) as re-recorded:** the recorder brought `felt` into `commute-late.json` (same must-contain
  items; new hash). It reached a different state for `market-town-food-energy.json` (kept as before), and its
  `market-town-night` and `commute-sleeper` recorders fail on today's worlds for reasons unrelated to PS-1 (named
  follow-up: repair those recorders). The row oracles are the originals for `commute-late` (natural words again)
  and slugs for the three older recordings; `needs_check.gd`'s commute-late claim now carries the texts.
- **Test adaptations:** `test_needs_prompt.py` reads the expected line from the file's `felt` English when present;
  `test_needs_triggers.py` strips `felt` to keep owning the `words` path; the LDL scripted policy
  (`tests/lockstep_daily.py`) reads the need words case-insensitively and takes "fine" as "ok", since the prompt now
  carries the owner's words. `docs/reference/cli.md` regenerated (it was stale against main's ARC-392 change).

### 6.11 Validation after the red-team fixes (merged `origin/main`)

| Claim | Command | Result |
| --- | --- | --- |
| needs, consumption `needs_sleepiness`/`needs_overcome`/`needs_linear_unchanged` | cargo test | **PASS** |
| CLI `overcome`, `attributes_labels`, `needs_sections`, `sleep_until`; `reference` (after regenerating `cli.md`) | cargo test | **PASS** |
| 3D needs rows parity (Godot) | `--test needs_rows_parity -- --ignored` | **PASS** |
| protocol `needs_check.gd` (incl. `_felt_any_pack`, commute-late re-recorded) | godot headless | **PASS** |
| GD parse 2D, 3D, protocol | `scripts/ci_gdparse.py` | **PASS** |
| M-16 `own_felt` reads only the `needs` record | `needs_check.gd` | **CAUGHT** |
| agent `test_needs_view`, `test_cli`, `test_world_text` | pytest | **PASS** (44) |
| cognition: `test_felt`, `test_needs_prompt`, `test_needs_triggers`, LDL `test_lockstep_daily_life`, `test_daily_render`/`_triggers`/`_seat`, `test_controller_seat`, `test_milestone_d_replay`, `test_cassette_roundtrip` | pytest | **PASS** (first run: 3 FAIL from the owner's words reaching recorded prompts and the LDL scripted policy; fixed as above; 63 + the LDL set pass); no scripted cassette needed re-recording (`test_cassette_roundtrip`, `test_milestone_d_replay` pass unchanged) |
