# PR H-1 — Prolonged starvation has a recorded consequence: needs overrun + `health` with malnutrition

**Lifecycle:** `DRAFT` (2026-12-06). Not frozen; no implementation until an operator-approved `DESIGN FROZEN` header.
**Parent:** [`health-affect.md`](health-affect.md) r2, stage H-1 (§9), red-team review `_reviews/688-20261206.md`
("H-1 YES" once H1–H3 fixed, which r2 does).
**Audit base:** `origin/main @ b2d2323f1`. Branch `docs/plan-health-mood` (design); implementation gets its own branch
and worktree under `/Users/yuema137/mineworld-worktrees/`.
**Binding:** `CLAUDE.md` §4; INV-7, INV-11, INV-13, INV-15; `ARC-28`, `ARC-63`, `ARC-86`, `ARC-88`, `ARC-284`,
`ARC-370`, `ARC-375`; `health-affect.md` §§1.3, 2.1, 2.2, 2.4.

## 0. Goal, non-goals

**Goal.** In a world that opts in, a person whose food-energy reserve stays empty accrues an **overrun** (kcal
owed), and a new `health` pack states **malnutrition grade facts** at the exact world instants the overrun crosses each
grade, discloses the grade words and faculty values to the holder, and lowers grades in order as eating repays the
overrun. Every value replays and survives kill/resume.

**Non-goals (explicit).** No consumer of faculties (movement, employment, conversation, sleep, controllers, LM prompts,
HUDs: H-2). No death and no `mortality` (M-1). No other health condition kind, no generic condition catalog decoder
(H-3), no `course` progression, no incidence draws, no life stage, no `affect`. No unitless-hunger or tiredness
overrun. No reference world adopts `carry` or `health` (adoption is a content PR after N-i). No perceivable disclosure
to other observers (H-2).

**What H-1 needs from N-i.** Nothing in code: H-1 touches no controller and no pack N-i changes; its evidence uses a
test world without food. N-i is a prerequisite only for the later **content** PR that turns `carry` and `health` on in
Market Town (so residents walk to food before health declines). H-1 may merge before or after N-i.

## 1. Audit (facts the plan rests on)

| Fact | Where |
| --- | --- |
| Reserve stored as `numerator: u64` (kcal × 86 400) and `at`; `numerator_at` clamps `.max(0)`; `fed` caps at `C·86 400` | `systems/needs/src/food_energy.rs:36–110` |
| Hunger is a closed variant `Unitless(Level) \| FoodEnergy(Reserve)` | `systems/needs/src/component.rs:15–19` |
| Needs folds `items-consumed` and `portion-used` in `react`; decay writes no fact | `systems/needs/src/system.rs:91–130` |
| Parameters macro serializes **every field** of the full struct; only the partial twin skips `None` | `sdk/rust/src/interactions/section.rs:170–236` |
| The configured genesis fact encodes `Resolved`, whose `base.parameters` is that full struct | `sdk/rust/src/interactions/resolve.rs:22–33,152`; `systems/needs/src/interactions.rs` `encode` |
| `needs → sleep, inventory, presence` (types); `consumption → needs` | `systems/needs/Cargo.toml`; ARC-375 |
| `reschedule_process(id, Some(end))` ignores the old wake; `None` = no expected end | `kernel/src/view.rs:383–405` |
| Reduction and reaction run in registration order (BD-4); the installed list fixes it | `kernel/src/registry.rs:13`; `systems/installed/src/lib.rs` |
| A `Deferral` fires unconsulted and cannot be cancelled (so not used) | #687 F-6 |
| `core.mass` (kg, `evolving`, private) and `core.stature` (m, fixed) exist as attributes; no System-side typed read of an attribute value was found in `systems/attributes` | `entities/person-attributes/attributes/appearance.yaml`; `systems/attributes/src` |

**Bounded decision from the last row:** H-1 takes each person's reference mass and stature from `health`'s own
actor-scoped parameters (Interaction List `actor:` classes, `MODULE_SPEC.md` §4.2), default 70 000 g and 1 750 mm.
Reading `core.mass`/`core.stature` waits for a System-side attribute read (H-3). Recorded as D-H1-1.

## 2. Contracts

### 2.1 `needs` (additive; version unchanged)

`configure/needs.yaml` gains, base only, both **additive** (§2.4):

```text
carry                 off | on, off       legal only with hunger_model: food-energy (else needs-model-parameter-conflict)
overrun_limit_kcal    1 … 1 000 000, 200 000   legal only with carry: on
```

- With `carry: on`, the stored numerator is signed (`i64`; JSON of a non-negative value is the same bytes as `u64`),
  `N(t) = max(−L·86 400, N(at) − D·(t − at))`; `fed` adds as today, capped at `C·86 400`. With `carry: off` the
  arithmetic is today's, value for value.
- Published pure function `overrun_kcal(needs: &Needs, parameters: &NeedsParameters, t) -> Option<u32>` =
  `⌊max(0, −N(t)) / 86 400⌋`; `None` when not food-energy or `t < at`.
- Published pure function `overrun_reaches(needs, parameters, now, kcal) -> Option<WorldTime>`: the first instant at or
  after `now` when, with no meal, the overrun is ≥ `kcal` (ceiling to the clock's resolution), or `None` if the limit is
  below it.
- Holder record: `food_energy.overrun_kcal` present only when `carry: on` (`skip_serializing_if` absent), so the record's
  bytes are unchanged otherwise.

### 2.2 `mineworld-health-facts` (new, types only; depends on `mineworld-contracts`, `serde`)

```text
condition-began   { person, kind, grade, faculties }        schema 1
condition-graded  { person, kind, from, to, faculties }     schema 1
condition-ended   { person, kind, outcome: recovered, faculties }   schema 1
FacultyId   mobility | work | manipulation | speech | awareness     (closed)
Faculties   sorted map FacultyId → per-mille 0 … 1 000, every faculty present: the person's product over conditions
kind, grade: qualified ids (`health.malnutrition`, `health.malnutrition.thin`)
```

Audience: the person only (holder), not biographical by default (a world may turn biography on as a consequence knob).

### 2.3 `health` (new System Pack)

- **Component** `HealthConditions` (schema 1) on a person: per kind `{ grade, since }`; absent when none.
- **Process** `health-watch` (one per person and kind; H-1: one per food-energy person with needs): state
  `{ person, kind }`; expected end = the next **upward** crossing instant (`overrun_reaches` for the next grade's
  threshold), or none.
- **Section** `configure/health.yaml` (parameters; base, and actor-scoped where noted):

```text
malnutrition.effective_kcal_per_kg   1 … 100 000, 3 800      base   (effective; health-affect §2.2 caution)
malnutrition.underfed_from_kcal      1 … 1 000 000, 2 000    base
malnutrition.recover_margin_kcal     0 … 1 000 000, 2 000    base   (hysteresis for downward grades)
malnutrition.grades_bmi_centi        [1700, 1600, 1350, 1250] strictly decreasing; thin, wasted, critical, terminal
reference_mass_g                     2 000 … 300 000, 70 000  actor-scoped
reference_stature_mm                 500 … 2 500, 1 750      actor-scoped
```

  Per person, threshold `T_g` for grade `g` = `(mass_g − bmi_c·stature_mm² / 100 000) × k / 1 000` kcal (integers,
  `i128`); `underfed` at `underfed_from_kcal`. A grade whose threshold is ≤ `underfed_from` or ≤ the previous grade's is
  refused at genesis (`health-grade-order`, `InvalidGenesisContent`); a terminal threshold above `overrun_limit_kcal`
  is refused (`health-overrun-limit-below-terminal`).
- **Requires** `needs` with `hunger_model: food-energy` and `carry: on` (refused at load by name otherwise:
  `health-needs-carry-required`).
- **Grades and faculties** (data, defaults): underfed {all 1 000}; thin {work 900}; wasted {mobility 700, work 500};
  critical {mobility 300, work 0, awareness 600}; terminal {all 0}. Words to the holder: `underfed`, `thin from hunger`,
  `wasted`, `critically starved`, `dying of starvation`; advice `eat` (underfed … wasted), `care` (critical, terminal).
- **Reactions.**
  - `needs-assigned` (genesis): for each food-energy person, start `health-watch` with end = `overrun_reaches(underfed)`.
  - `items-consumed`, `portion-used` for a watched person (after `needs` has folded, registration order): compute the
    overrun now; if it is ≤ the current grade's threshold − margin, state `condition-graded` downward (or
    `condition-ended` when below `underfed_from − margin`, i.e. at most 0 with the defaults); then reschedule to the next
    upward crossing.
- **Wake.** Compute the overrun at the wake instant; if it has reached the next grade, state `condition-began` (from
  none) or `condition-graded` (up), citing the Process; reschedule to the next crossing (none after terminal).
- **Disclosure** (holder only, INV-13): record `health` { conditions: [ { kind, grade, words, advice, since } ], faculties }.
- **Terminal grade in H-1:** stated and disclosed; nothing consumes it (out of play arrives with H-2 consumers, death
  with M-1).

### 2.4 SDK: additive parameters

`parameters!` gains an optional per-field marker, e.g. `carry: Carry = Carry::Off, EitherCarry, additive;`, which emits
`#[serde(default = …, skip_serializing_if = …)]` on that field of the full struct only. Existing fields are untouched, so
every existing section serializes to the same bytes and old saves decode (a missing additive field takes its default).

## 3. Commits

### C1 — SDK: additive parameter fields

1. **Goal.** Allow a pack to add a parameter without moving any world's configured genesis bytes (health-affect §2.1,
   M1). Separate because it is SDK-wide and reviewable alone.
2. **Scope.** `sdk/rust/src/interactions/section.rs` (macro), its docs and tests; `MODULE_SPEC.md` §4.2 one paragraph.
   Unchanged: every existing section's schema, encoding and defaults.
3. **Plan.**
   - [ ] Add the `additive` marker to `parameters!`; generate `default` + `skip_serializing_if` for marked fields.
   - [ ] Generated JSON Schema: an additive field is optional with its default.
   - [ ] Document the rule: only a field whose default reproduces the earlier behaviour may be additive.
4. **Validation.** Unit: a section with an additive field encodes without it at default, with it otherwise; decoding a
   payload lacking it yields the default. Parity: encode every installed pack's default `Resolved` before/after —
   byte-equal. Negative: a non-default additive value round-trips.
5. **Acceptance.** All existing goldens and `verify` byte-identical (CI impact set); the new tests pass.
6. **Edge cases.** A field marked additive whose type has no `PartialEq` default check → compile error, not runtime.
7. **Commands.** `cargo test -p mineworld-sdk`; impact-selected goldens on CI (R-LOAD-1: no local full workspace).
8. **Boundary.** SDK only; no pack uses the marker yet.

### C2 — needs: `carry` and the overrun

1. **Goal.** One owner of energy balance carries the deficit (Q-HA-2).
2. **Scope.** `systems/needs/src/{food_energy.rs, component.rs, interactions.rs, disclose.rs, system.rs, lib.rs}`;
   `docs/reference/schema/*needs*` regenerated; `MODULE_SPEC.md` §4.2 needs rows; pack README. Unchanged: every
   behaviour and byte with `carry: off`; unitless model; tiredness; versions.
3. **Plan.**
   - [ ] `carry`, `overrun_limit_kcal` as additive base-only parameters; refusals for unitless / limit without carry.
   - [ ] Signed numerator path when `carry: on`; today's clamp otherwise.
   - [ ] `overrun_kcal`, `overrun_reaches` published; holder record `overrun_kcal` when on.
4. **Validation.** Unit (in `food_energy.rs`): drain below zero to the limit; a meal repays; cap at `C` unchanged;
   `overrun_reaches` exact at second resolution and `None` past the limit; split-equals-unsplit folding with carry.
   Integration (`systems/consumption/tests/needs_*.rs`, where needs' integration tests live, ARC-375): eat through
   consumption with carry on; kill/resume reproduces the overrun. Negative: `carry: on` in unitless, a limit without
   carry, a limit out of bounds — each refused with its code. Parity: every existing needs test unchanged; Market Town,
   Social Cafe, Lakeside genesis bytes unchanged.
5. **Acceptance.** AC-HA-1 for needs worlds: no existing golden moves. With carry on, a person fed nothing for 3 world
   days has overrun = `3·D − reserve at start` kcal exactly.
6. **Edge cases.** Time before `at` → `None` (as today). Overrun at the limit → drain stops at the limit (documented).
   Old saves of needs worlds load (C1).
7. **Commands.** `cargo test -p mineworld-needs -p mineworld-consumption`; CI impact set.
8. **Boundary.** needs only; no health code.

### C3 — `mineworld-health-facts`

1. **Goal.** The dependency-free types consumers will reduce from (Q-HA-17, review H1).
2. **Scope.** New crate `systems/health-facts/` (contracts, serde); workspace member. No System.
3. **Plan.**
   - [ ] Event payload types with `EVENT_TYPE` and schema 1; `FacultyId`, `Faculties` (all five present, sorted), ids.
   - [ ] Decoders with refusals (unknown faculty, value > 1 000, missing faculty).
4. **Validation.** Round-trip and refusal tests on payloads (behavioural: a consumer-shaped decode of a stated fact).
   `cargo tree -p mineworld-health-facts` shows no `systems/` crate.
5. **Acceptance.** The crate builds with only contracts and serde; decoding a malformed payload is refused by name.
6. **Edge cases.** Unknown future faculty in a payload → refused (closed vocabulary; adding one is a version bump).
7. **Commands.** `cargo test -p mineworld-health-facts`; `cargo tree -p mineworld-health-facts`.
8. **Boundary.** Types only.

### C4 — `health` pack: malnutrition

1. **Goal.** Grade facts at predicted instants; holder disclosure.
2. **Scope.** New `systems/health/` (system, process, component, section, disclose, README); `systems/installed`
   (one line, after `Needs`/`Consumption`); a test world `systems/health/tests/starving_world/` (dev-dependency on
   consumption to eat; no cycle: consumption does not depend on health). Unchanged: every existing world (none enables
   `health`).
3. **Plan.**
   - [ ] Section and refusals (§2.3), per-person thresholds at genesis, `InvalidGenesisContent` on bad order or limit.
   - [ ] `health-watch` ProcessKind; start on `needs-assigned`; reschedule on meals; consulted wake.
   - [ ] Facts via `mineworld-health-facts`; `HealthConditions` component; holder record.
   - [ ] Composition check: `health` registered after `needs` (refused otherwise, `health-needs-order`).
4. **Validation.**
   - Integration (AC-HA-2): starving world, one person with no food: `condition-began underfed` and each
     `condition-graded` at the instants computed from §2.3 (reference adult: thin day ≈ 34 after the reserve empties
     … terminal ≈ 60), asserted to the second; kill at a random instant between grades and resume: same facts and
     instants; `mineworld replay` of the save reproduces the log byte-for-byte.
   - Integration (AC-HA-3): at `wasted`, feed 3 000 kcal/day; the next upward crossing moves later; grades fall in
     order `wasted → thin → underfed → ended` only after each threshold − margin; no flapping within one meal cycle.
   - Negative: health without needs, with unitless, with carry off, grades out of order, terminal above the limit —
     each refused by name; a person without needs gets no Process.
   - Parity (AC-HA-1): worlds without `health` byte-identical (CI goldens).
   - Volume: the starving run writes exactly 5 health facts; reschedules write none.
5. **Acceptance.** The listed instants match to the second; restart and replay identity hold; the holder's record
   shows the words and faculties; another person's observation of the starving person contains no health record.
6. **Edge cases.** Meal and wake at the same instant: order is the kernel's (deterministic); the wake re-reads and states
   only a real crossing. A wake after terminal: none scheduled. A person whose reference mass is already below a grade's
   BMI: that grade's threshold clamps to `underfed_from` + 1 kcal × rank (documented, D-H1-2) rather than refusing.
   Retirement: not possible before A-1; `observing_lifecycle` added in M-1's handler set.
7. **Commands.** `cargo test -p mineworld-health -p mineworld-health-facts`; CI impact set; one headless run of the
   starving world with `mineworld run` + `mineworld verify`.
8. **Boundary.** No consumer, no controller, no client.

### C5 — Records and documents

- [ ] ARC (next free number at merge) "health conditions as facts at predicted instants by a watch Process; needs
  overrun; types-only health facts"; amend ARC-284 "motivation only" and ARC-370 "revisit when … a consequence of an
  empty reserve" with dated notes.
- [ ] `MODULE_SPEC.md` §4.2 rows for `health`; CORE_CONCEPTS terms land with the Q-22 documentation PR (not here).
- [ ] Pack READMEs (human, concise); CHANGELOG.
- Validation: docs-only check of links (`scripts` doc lint if present). Boundary: documents only.

## 4. Invariants (to freeze)

- I-H1-1 A world that does not set `carry: on` or enable `health` is byte-identical (genesis, goldens, saves).
- I-H1-2 `needs` alone owns energy balance; `health` never stores kcal it did not read from `needs`.
- I-H1-3 Every health fact cites its cause (a meal fact or the watch Process); no unconsulted deferral.
- I-H1-4 Integer arithmetic only; no random draw in H-1.
- I-H1-5 Disclosure to the holder only.

## 5. Decisions and questions

| ID | Item | Status |
| --- | --- | --- |
| D-H1-1 | Reference mass/stature from health's actor-scoped parameters, not `core.mass`/`core.stature` | bounded, recorded |
| D-H1-2 | A grade already below a person's reference BMI clamps rather than refusing | bounded, recorded |
| Q-H1-1 | H-1 as two PRs (C1–C2 SDK+needs; C3–C5 health) or one? | **Two**: the SDK/needs change is reviewable and useful alone |
| Q-H1-2 | Health facts biographical by default? | **No**; a world turns it on as a consequence knob |
