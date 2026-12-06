# PR H-1 — Prolonged starvation has a recorded consequence: needs overrun + `health` with malnutrition

**Lifecycle:** `DESIGN FROZEN 2026-12-06` — **H-1a** (C1: needs version 4 with one re-record) and **H-1b** (C2–C4:
`health-facts`, `health` with malnutrition only, records). Operator ruling, 2026-12-06 evening, relayed by the primary
coordinator, on the list put to them ("the H-1 freeze for #688, H-1a needs v4 with one re-record and H-1b health with
malnutrition only"): **"我觉得这些可以都按建议"** ("I think these can all go as recommended"). Confirmed with it:
- `mortality` is its own pack (Q-HA-1);
- remains leave the scene with the retired Person; perceivable remains are a later deathcare pack's (Q-HA-12);
- needs worlds re-record once for needs 4 (Q-HA-16, D-H1-3);
- estates are frozen until an inheritance owner exists (Q-HA-11);
- no world installs `mortality` until every owner in it handles retirement (Q-HA-18).
Red-team reviews `_reviews/688-20261206-b.md` and `-c.md` (H-1a freezable; H-1b freezable after F1, fixed at e46bc385).
Decision record: **ARC-382** (next free at this commit; ARC-380 is GOV-a's, ARC-381 reserved for A-1; recheck at
implementation merge). Scope, invariants and acceptance are frozen; the execution contract, progress, evidence and
bounded discoveries stay writable. Implementation starts in a fresh session, H-1a first.

**Opt-in and byte identity (stated at freeze; corrected per review c, a correction to evidence and re-record scope,
not to frozen scope).** Everything here is opt-in per world. A world that enables neither `needs` nor `health` is
byte-identical in facts, printed summaries, composition digests and saves. H-1a changes `needs`' declaration
(`NeedsSystem` 4) and the schema of its configured fact, so in **every world that enables `needs`** the genesis
`needs-interactions-configured` fact changes, and with it the composition digest, every later event's position-dependent
digest (facts, journal, sealed blocks) and the printed summary's `history … fingerprint` line. **With `carry` off, nothing
else moves:** no day, consult, request, activity or count line of any printed summary. That is an acceptance check of C1
(AC-H1a-1): the re-record's diff is shown and contains only the configured fact's bytes, digests and `history` lines.

**What re-records (named now, from a grep of `tools/cli/tests/fixtures/` and the tests for pinned Market Town or
commute-town fingerprints):**

| Artifact | Why it moves | Action |
| --- | --- | --- |
| `scripts/baselines.txt` `[world market-town]`: `summary-300`, `summary-1000`, `summary-300s`, `facts-300s`, `journal-300s`, `sealed-300s` | configured fact and `history` line | re-record once, one `reason` line ("needs 4 …") |
| `tools/cli/tests/fixtures/posture_life/market-town-seed-7-3-days.txt` | pins `history … fingerprint` (line 89) | re-record that line only; diff shown; `SOURCE.md` updated |
| `tools/cli/tests/fixtures/pre-n2-market-town/run-seed-7-days-2.txt` | its SOURCE.md removes the `history` line, so it is expected **not** to move | verify unchanged; re-record only if it moves, with the diff explained |
| `tools/cli/tests/worlds/commute-town` (enables `needs`) and tests that pin its output | configured fact | re-record whatever pins it (none pinned by hash found; its tests compare runs) |
| `systems/consumption/tests/needs_world/` (built in code, `mod.rs`) | version labels in asserted records, if any | update assertions, no pinned bytes found |
| `tools/cli/tests/closed_stdout.rs`, `third_party.rs` | compare two runs' fingerprints, not a pinned value | no change expected |

**The two older saves (fixtures that exist to test a refusal; they are never regenerated):**
- `tools/cli/tests/fixtures/pre-n2-market-town/world.sqlite` (written at `bdb83457`): `sleep_until.rs` asserts it is
  refused by "the world's configuration differs from the save's", "system 'sleep'", `sleep-interactions-configured`.
  Under needs 4 the save's `needs` configured fact drifts as it already does today; the first applicable error is
  unchanged (sleep), so the test and the fixture stay as they are. C1 runs it; if needs were reported first, the
  assertion — not the fixture — is restated to the first applicable error, with the reason.
- `tools/cli/tests/fixtures/pre-fe-save/world.sqlite` (written at `d252338e`, needs v1): `food_energy.rs` asserts it is
  refused by configuration drift on `needs` (`needs-interactions-configured`). Under needs 4 it is still refused by the
  same drift; unchanged. Both fixtures' bytes stay untouched and both refusals keep passing (AC-H1a-2).
- Saves made by the current build (needs 3) of any needs world are refused the same way after H-1a (CHANGELOG).

**Consequence for players and researchers (stated plainly):** saves made by the current build of any world that
enables `needs` — Market Town — stop loading at H-1a, with no migration; such a save plays only in the build that made it.

**Parent:** [`health-affect.md`](health-affect.md) r3, stage H-1 (§9).
**Reviews:** `_reviews/688-20261206.md` (r1 → r2 of the parent); `_reviews/688-20261206-b.md` ("H-1 freezable after
C1–C3"). r2 of this document: C1 no SDK marker — ordinary parameters, needs version bump, one re-record; C2 no
registration-order coupling — the eat reaction reschedules the watch to `now`; C3 per-person `core.mass`/`core.stature`
read through ARC-120's view rule; BMI in per-mille, rounding stated, "one fact per grade crossed", ARC id at commit.
**Audit base:** `origin/main @ b2d2323f1`. Branch `docs/plan-health-mood` (design); implementation gets its own branch
and worktree under `/Users/yuema137/mineworld-worktrees/`.
**Binding:** `CLAUDE.md` §4; INV-7, INV-11, INV-13, INV-15; `ARC-28`, `ARC-63`, `ARC-86`, `ARC-88`, `ARC-120`,
`ARC-284`, `ARC-370`, `ARC-375`; `health-affect.md` §§1.3, 2.1, 2.2, 2.4.

## 0. Goal, non-goals

**Goal.** In a world that opts in, a person whose food-energy reserve stays empty accrues an **overrun** (kcal owed),
and a new `health` pack states **malnutrition grade facts** at the exact world instants the overrun crosses each
grade — thresholds computed **per person** from that person's mass and stature — discloses the grade words and faculty
values to the holder, and lowers grades in order as eating repays the overrun. Every value replays and survives
kill/resume.

**Non-goals.** No consumer of faculties (movement, employment, conversation, sleep, controllers, LM prompts, HUDs: H-2).
No death and no `mortality` (M-1). No other health condition kind, no generic catalog decoder (H-3), no `course`, no
incidence draws, no life stage, no `affect`. No unitless-hunger or tiredness overrun. No reference world turns `carry`
or `health` on (a content PR after N-i). No disclosure to other observers (H-2). **No SDK change** (an additive-parameter
marker is a possible later SDK PR, §6).

**What H-1 needs from N-i.** Nothing in code: H-1 touches no controller and no pack N-i changes; its evidence uses a test
world without food. N-i is a prerequisite only for the **content** PR that turns `carry`/`health` on in Market Town. The
needs re-record does interact with N-i's goldens; the merge order is §5.

## 1. Audit

| Fact | Where |
| --- | --- |
| Reserve stored as `numerator: u64` (kcal × 86 400) and `at`; `numerator_at` clamps `.max(0)`; `fed` caps at `C·86 400` | `systems/needs/src/food_energy.rs:36–110` |
| Hunger is a closed variant `Unitless(Level) \| FoodEnergy(Reserve)` | `systems/needs/src/component.rs:15–19` |
| Needs folds `items-consumed` and `portion-used` in `react`; decay writes no fact | `systems/needs/src/system.rs:91–130` |
| `NeedsSystem::VERSION` = 3 | `systems/needs/src/system.rs:58` |
| The parameters macro serializes every field of the full struct, and the configured genesis fact encodes it; the SDK uses no `deny_unknown_fields` on that decode | `sdk/rust/src/interactions/section.rs:170–236`, `resolve.rs:22–33`; review b C1 |
| `reschedule_process(id, Some(end))` ignores the old wake; due work must fire before any later dispatch (`ScheduledWorkDue`) | `kernel/src/view.rs:383–405`; `kernel/src/error.rs:463` |
| `attributes` holds traits in its `Traits` component; `mineworld_attributes_model::traits::read(world, person, &Handle<K>)` returns a stored or derived value, `None` when absent or when `attributes` is not enabled; a handle is a constant the reading pack declares in its shipped `uses:` | `authoring/attributes/src/traits.rs:32–38, 94–175`; `systems/attributes/src/system.rs` |
| Owner packs link the model crate, never the `attributes` pack (employment) | `systems/employment/Cargo.toml:26–27`; ARC-120 |
| `core.mass` kg scale 1 (`evolving`, private); `core.stature` m scale 3 (`fixed`) | `entities/person-attributes/attributes/appearance.yaml` |
| A `Deferral` fires unconsulted and cannot be cancelled (so not used) | #687 F-6 |

## 2. Contracts

### 2.1 `needs` — `NeedsSystem` 4

`configure/needs.yaml` gains two **ordinary** parameters, base only:

```text
carry                 off | on, off              legal only with hunger_model: food-energy (else needs-model-parameter-conflict)
overrun_limit_kcal    1 … 1 000 000, 200 000     legal only with carry: on (else needs-model-parameter-conflict)
```

- **Version.** `NeedsSystem` 4, and `needs-interactions-configured` / `needs-interactions` schema 4: an old binary
  refuses a save made by the new one by version, so a `carry: on` save can never be resumed without the overrun (review
  b C1). Saves of needs worlds made by an earlier build are refused with the existing explicit error (the FE-a /
  FE-d precedent, ARC-370 C-FE-2, ARC-375 Q-FEd-4); no migration (`CLAUDE.md` §4 rule 12).
- **Arithmetic.** With `carry: on` the stored numerator is signed (`i64`), `N(t) = max(−L·86 400, N(at) − D·(t − at))`;
  `fed` adds as today, capped at `C·86 400`. With `carry: off` the arithmetic is today's, value for value.
- **Published pure functions.** `overrun_kcal(needs, parameters, t) -> Option<u32>` = `⌊max(0, −N(t)) / 86 400⌋`
  (`None` when not food-energy or `t < at`). `overrun_reaches(needs, parameters, now, kcal) -> Option<WorldTime>`: the
  **first whole second** `t ≥ now` at which `overrun_kcal(t) ≥ kcal`, i.e. `t = at + ⌈(N(at) + kcal·86 400) / D⌉`
  seconds when that is ≥ `now` (ceiling division; `now` if already reached; `None` when `kcal > L`).
- **Holder record.** `food_energy.overrun_kcal` when `carry: on`; record schema 4.

### 2.2 `mineworld-health-facts` (new, types only; `mineworld-contracts`, `serde`)

```text
condition-began   { person, kind, grade, faculties }                   schema 1
condition-graded  { person, kind, from, to, faculties }                schema 1
condition-ended   { person, kind, outcome: recovered, faculties }      schema 1
FacultyId   mobility | work | manipulation | speech | awareness        (closed)
Faculties   sorted map FacultyId → per-mille 0 … 1 000, all five present: the person's product over health conditions
kind, grade: qualified ids (`health.malnutrition`, `health.malnutrition.thin`)
```

Audience: the person only; not biographical by default (Q-H1-2).

### 2.3 `health` (new System Pack)

- **Component** `HealthConditions` (schema 1) on a person: per kind `{ grade, since }`; absent when none.
- **Process** `health-watch`, one per food-energy person with needs (H-1 has one kind). State `{ person, kind,
  thresholds_kcal: [underfed, thin, wasted, critical, terminal] }`, the person's thresholds fixed at start (D-H1-1).
  Expected end = the next upward crossing (`overrun_reaches`), or none after terminal.
- **Per-person thresholds (review b C3).** At start, read `core.mass` and `core.stature` with typed handles through
  `mineworld_attributes_model::traits::read` (health links the model crate, never the `attributes` pack, and declares both
  ids in its shipped `uses:`; ARC-120's view rule). A person with neither value, or a world without `attributes`, takes
  `reference_mass_g` / `reference_stature_mm` from health's actor-scoped parameters (default 70 000 g, 1 750 mm). With
  `m` in grams, `h` in mm and `b` the grade's BMI in **per-mille** (17.0 → 17 000):

  ```text
  floor_mass_g(b) = b · h² / 1 000 000               (integer, i128, truncating; 17 000 · 1 750² / 10⁶ = 52 062.5 → 52 062 g)
  T(b)            = (m − floor_mass_g(b)) · k / 1 000  kcal, k = effective_kcal_per_kg
  ```

  `T` truncates too. The reference adult (70 000 g, 1 750 mm, k 3 800): floors 52 062 / 49 000 / 41 343 / 38 281 g;
  thin 68 164 kcal (≈ 34.1 days of overrun at 2 000 kcal/day), wasted 79 800 (≈ 39.9), critical 108 896 (≈ 54.4),
  terminal 120 532 (≈ 60.3). A different body gives a different timeline — the point of the operator's
  per-person precision.
- **Section** `configure/health.yaml`:

```text
malnutrition.effective_kcal_per_kg   1 … 100 000, 3 800         base   (effective; health-affect §2.2 caution)
malnutrition.underfed_from_kcal      1 … 1 000 000, 2 000       base
malnutrition.recover_margin_kcal     0 … 1 000 000, 2 000       base   (hysteresis for downward grades)
malnutrition.grades_bmi_permille     [17 000, 16 000, 13 500, 12 500]   strictly decreasing; thin, wasted, critical, terminal
reference_mass_g                     2 000 … 300 000, 70 000    actor-scoped (fallback only)
reference_stature_mm                 500 … 2 500, 1 750         actor-scoped (fallback only)
```

- **Requires** `needs` with `hunger_model: food-energy` and `carry: on` (refused at load by name:
  `health-needs-carry-required`).
- **Grades and faculties** (defaults): underfed {all 1 000}; thin {work 900}; wasted {mobility 700, work 500}; critical
  {mobility 300, work 0, awareness 600}; terminal {all 0}. Words to the holder: `underfed`, `thin from hunger`, `wasted`,
  `critically starved`, `dying of starvation`; advice `eat` (underfed … wasted), `care` (critical, terminal).
- **Reactions (review b C2: no order coupling).**
  - `needs-assigned` (genesis): start `health-watch` for each food-energy person, end = `overrun_reaches(underfed)`.
  - `items-consumed`, `portion-used` by a watched person: **only** `reschedule_process(watch, now)`. Nothing is read
    from `needs` in the reaction, so the order of `needs` and `health` in the installed list does not matter.
- **Wake** (after the instant's cascade, so `needs` has folded every meal of that instant). Read the overrun now:
  - upward: if the next grade's threshold is reached, state `condition-began` (from none) or `condition-graded` (up),
    one fact per grade crossed (a long gap between wakes cannot happen: each wake is scheduled at the next crossing);
  - downward: while the overrun is ≤ current threshold − margin, state `condition-graded` down, or `condition-ended`
    below `underfed_from − margin`;
  - reschedule to the next upward crossing (none after terminal).
- **Disclosure** (holder only, INV-13): record `health` { conditions: [ { kind, grade, words, advice, since } ], faculties }.
- **Terminal in H-1:** stated and disclosed only; consumers (out of play) arrive in H-2, death in M-1.

## 3. Commits

### C1 — needs: `carry`, overrun, version 4, one re-record

1. **Goal.** One owner of energy balance carries the deficit (Q-HA-2); the version bump makes `carry` forward-safe.
2. **Scope.** `systems/needs/src/{food_energy.rs, component.rs, interactions.rs, disclose.rs, system.rs, lib.rs}`;
   `docs/reference/schema/*needs*` regenerated; `MODULE_SPEC.md` §4.2 needs rows; pack README; the goldens and fixtures of
   every world and test world that enables `needs` (enumerated at C0 of implementation: Market Town, the needs test
   worlds under `systems/consumption/tests/`, `tools/cli` needs fixtures, any other), each with a reason line
   ("needs 4: carry/overrun parameters; no behaviour change with carry off"). Unchanged: every *behaviour* with carry off.
3. **Plan.**
   - [ ] `carry`, `overrun_limit_kcal` as ordinary base-only parameters; refusals.
   - [ ] Signed numerator path when on; today's clamp when off.
   - [ ] `overrun_kcal`, `overrun_reaches` (ceiling) published; holder record field; versions to 4.
   - [ ] Re-record needs goldens; verify the diff is only version labels and the two new configured fields.
4. **Validation.** Unit (`food_energy.rs`): drain below zero to the limit; a meal repays; cap at `C` unchanged;
   **off-by-one:** `overrun_reaches` returns `t` with `overrun_kcal(t) ≥ kcal` and `overrun_kcal(t − 1 s) < kcal`, for a
   value that divides exactly and one that does not; `None` above the limit; split-equals-unsplit with carry.
   Integration (`systems/consumption/tests/needs_*.rs`): eat through consumption with carry on; kill/resume reproduces
   the overrun. Negative: carry in unitless; a limit without carry; out of bounds — each refused with its code; an
   earlier-build save refused by version. Parity: with carry off, every existing needs test's **values and facts** are
   unchanged (the re-recorded goldens differ only in version labels and the configured fact's two default fields).
5. **Acceptance.** AC-HA-1 (revised): a world that does not opt in behaves identically — same facts, values and
   observations except version labels — and its genesis bytes and goldens are re-recorded once, with reason lines.
   AC-H1a-1: the re-record diff touches only the genesis configured fact, digests and `history … fingerprint` lines (no
   day, consult, request or activity line), shown in the PR. AC-H1a-2: `sleep_until.rs`'s and `food_energy.rs`'s
   refusals of the two older saves pass with both fixtures byte-untouched.
6. **Edge cases.** `t < at` → `None` (as today); overrun at the limit → drain stops at the limit (documented); old save
   → explicit version refusal (stop, not fallback).
7. **Commands.** `cargo test -p mineworld-needs -p mineworld-consumption`; the impact-selected CI set for needs worlds
   (R-LOAD-1: no local full workspace).
8. **Boundary.** needs and its goldens only.

### C2 — `mineworld-health-facts`

1. **Goal.** Dependency-free types consumers reduce from (Q-HA-17).
2. **Scope.** New `systems/health-facts/`; workspace member.
3. **Plan.** [ ] payload types, schema 1, `FacultyId`, `Faculties`, ids; [ ] decoders with refusals.
4. **Validation.** Round-trip and refusal tests (unknown faculty, value > 1 000, missing faculty); `cargo tree -p
   mineworld-health-facts` shows no `systems/` crate.
5. **Acceptance.** Builds with contracts and serde only; malformed payloads refused by name.
6. **Edge cases.** An unknown faculty is refused (closed vocabulary; adding one is a version bump).
7. **Commands.** `cargo test -p mineworld-health-facts`; `cargo tree -p mineworld-health-facts`.
8. **Boundary.** Types only.

### C3 — `health` pack: malnutrition

1. **Goal.** Per-person grade facts at predicted instants; holder disclosure.
2. **Scope.** New `systems/health/` (system, process, component, section, disclose, README, shipped `uses:` for
   `core.mass`, `core.stature`); `systems/installed` (one line); test world `systems/health/tests/starving_world/`
   (dev-dependency on consumption; no cycle). No existing world enables `health`, so no golden moves.
3. **Plan.**
   - [ ] Section and refusals; per-person thresholds at watch start (attributes read, parameter fallback).
   - [ ] `health-watch` ProcessKind; start on `needs-assigned`; meals reschedule to `now`; consulted wake.
   - [ ] Facts via `mineworld-health-facts`; `HealthConditions`; holder record.
4. **Validation.**
   - Unit (formula pin, review c F1): for 70 000 g / 1 750 mm / k 3 800, `floor_mass_g` = 52 062, 49 000, 41 343,
     38 281 g and `T` = 68 164, 79 800, 108 896, 120 532 kcal for 17 000 / 16 000 / 13 500 / 12 500 ‰; plus one
     inexact body (e.g. 58 300 g, 1 620 mm) checked against a hand-computed table in the test's comment.
   - AC-HA-2: starving world with **two people of different mass and stature** and no food: each person's
     `condition-began` / `condition-graded` at the instants computed from §2.3 for that person, asserted to the second
     (and not at the second before); kill between grades and resume: same facts and instants; `mineworld replay`
     reproduces the log byte-for-byte.
   - AC-HA-3: at `wasted`, feed above daily use; the next upward crossing moves later; grades fall in order only past
     each threshold − margin; no flapping within one meal cycle; a meal at the same instant as a due wake gives the same
     facts as the meal a second earlier.
   - Fallback: a person without `core.mass` uses the parameters; a world without `attributes` likewise.
   - Negative: health without needs, with unitless, with carry off, grades not strictly decreasing, terminal threshold
     above `overrun_limit_kcal` (`InvalidGenesisContent`, `health-overrun-limit-below-terminal`) — each refused by name.
   - Volume: the starving run writes **one fact per grade crossed** (derived from the grade table); reschedules write none.
   - Parity: worlds without `health` unchanged beyond C1.
5. **Acceptance.** The above instants match per person; restart and replay identity hold; another person's observation
   of the starving person contains no health record.
6. **Edge cases.** Reference mass already below a grade's floor → that threshold clamps to `underfed_from + rank` kcal
   (D-H1-2). `core.mass` changing during play: thresholds stay those fixed at start (D-H1-1). Retirement: impossible before
   A-1; `observing_lifecycle` lands with M-1's handler set.
7. **Commands.** `cargo test -p mineworld-health -p mineworld-health-facts`; CI impact set; one `mineworld run` +
   `mineworld verify` of the starving world.
8. **Boundary.** No consumer, controller or client.

### C4 — Records and documents

- [ ] ARC-**382** exists from the freeze commit (`docs/decisions/ARC-382.md`); C4 adds its dated "implemented" note
  (recheck the id at merge) and dated notes on ARC-284 ("motivation only") and ARC-370 ("revisit when … a consequence
  of an empty reserve").
- [ ] `MODULE_SPEC.md` §4.2 rows for `health`; READMEs; CHANGELOG (needs 4: earlier needs saves refused).
- Boundary: documents only.

## 4. Invariants (to freeze)

- I-H1-1 A world that does not set `carry: on` or enable `health` behaves identically (facts, values, observations);
  its bytes change only by C1's one re-record.
- I-H1-2 `needs` alone owns energy balance; `health` stores no kcal it did not read from `needs`.
- I-H1-3 Every health fact is stated by a consulted wake of the watch Process; no Deferral; no read of `needs` in a reaction.
- I-H1-4 Integer arithmetic only; predicted instants by ceiling division; no random draw.
- I-H1-5 Disclosure to the holder only.
- I-H1-6 Thresholds are per person whenever the person has `core.mass` and `core.stature`.

## 5. Delivery and goldens merge order

**Q-H1-1 (re-decided): two PRs.** H-1a = C1 (needs 4 + the one re-record); H-1b = C2–C4 (no golden moves). Keeping the
re-record alone makes its diff reviewable as "labels and two default fields only" and lets it be rebased cheaply.

The needs re-record touches Market Town's goldens, which other open PRs also move. Order:

1. **#682** (AD-b, meal Process in consumption) and **#683** (AD-a, conversation Process) — re-record Market Town;
   merge first (#682 merged or not, H-1a waits for both).
2. **N-i** (food errand) — re-records Market Town and #670's numbers; merges before H-1a.
3. **#601** (S33-h, Lakeside 2D parity) — open and ready; merge before H-1a (review c), so H-1a re-records on top of it
   whether or not its fixtures touch `needs` (checked at H-1a's C0).
4. **H-1a** re-records **last**, after #601, #683 and N-i (operator relay, 2026-12-06): rebase onto the then-current main and re-record once, on its final head.
5. **H-1b** any time after H-1a.

## 6. Decisions and questions

| ID | Item | Status |
| --- | --- | --- |
| D-H1-1 | Per-person thresholds read once at watch start from `core.mass`/`core.stature` (ARC-120 view rule); parameter fallback only for a person without them | bounded (r2: replaces "70 kg for everyone") |
| D-H1-2 | A grade already below a person's floor clamps rather than refusing | bounded |
| D-H1-3 | No SDK change; ordinary parameters + needs 4 + one re-record | review b C1 (r2) |
| Q-H1-1 (r2, changed) | One PR or two? | **Two**: H-1a needs 4 + re-record; H-1b health. |
| Q-H1-2 | Health facts biographical by default? | **No**; a world turns it on as a consequence knob. |
| Q-H1-3 (r2, new) | A later SDK PR for additive parameters (own ARC note, `deny_unknown_fields` guard on the configured decode, forward-compatibility test), only when a second pack needs it? | **Yes, later.** |
