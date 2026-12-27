# PR G20-A2 — `employment`'s `produce_permille` (a mechanism for T5)

**Status.** `DESIGN FROZEN (operator, 2026-12-09)`, relayed by the coordinator after red-team PASS at `ab6191f28`.
Decision: approved:
- the opt-in `omitted at default` SDK marker in `parameters!`;
- no version bump (employment stays 3);
- the recorded SD-IE-9 exception.

Scope, invariants and acceptance are frozen. Progress and evidence stay writable.

**Lifecycle.** PR design (frozen; see Status) under [`design-g20-mid-run-interventions.md`](design-g20-mid-run-interventions.md)
(DESIGN FROZEN, operator 2026-12-09, Q-G20-1b: approved, **under T5, not T6**). Its own freeze is the Status above. **Implemented by the GOV-a lane.**
**Base.** `origin/main @ 0d446145b`.

---

## 1. Outcome

An employer's output per shift can be scaled by configuration, also while a Provision is in force:

```yaml
# configure/employment.yaml
parameters:
  - { while: short-shifts, place: cafe, produce_permille: 500 }
```

T5 (scarcity and inequality) can then cut a shop's supply mid-run. That makes contention for food a manipulated
variable rather than a population side effect.

## 2. Change

- **New parameter** in employment's section: `produce_permille: u32 = 1000, 0 ..= 2000`, looked up with actor =
  employee and place = workplace, at the instant of `shift-ended`.
- **Computation.** At shift end, employment already computes each `produces` count prorated by time present. It then
  multiplies by `produce_permille / 1000` (integer arithmetic, rounded down). A kind whose result is 0 states no
  `items-produced` line, as today for a prorated 0.
- **Ownership (design N1).** `employment` only computes the count. The items are stated as `inventory`'s
  `items-produced` fact (through `produce`, ARC-26), and `inventory` owns the employer's stock. No other pack's
  state is written by employment.
- **Conditions.** `employment` already answers Provisions (`while:` on parameter entries, GOV-a), so no new
  machinery is needed.
- **Encoding: the parameter is written only when set (red-team A2-R1).** The facts come from audit F-G20-1
  (`pr-g20-a1-region-while.md` §4.1), the same audit A1 and B cite:
  - **A parameter declaration is not in the composition** (F-G20-1 item 4). `SystemDeclaration` has no parameter
    field, so adding one changes neither the composition nor `sealed-300s`. A1 moves the composition because
    conversation's *subscriptions and emissions* change, not because of any section field. A2 changes no
    declaration, and the two designs are consistent.
  - **A parameter does enter the configured fact and the per-Place component**, and today's `parameters!` writes
    the base struct **in full** (F-G20-1 item 4). Declared like the existing fields, `produce_permille: 1000` would
    be added to the base (and every region's) `parameters` of every world that configures employment, and the drift
    check (item 5) would refuse every earlier save of such a world.
  - **Who that would hit (item 7).** No shipped world configures employment: market-town enables it without a
    `configure/employment.yaml`, so no shipped world's bytes or baseline keys move under either encoding. The
    red-team premise that every shipped town configures employment does not hold. Configured employment does
    exist in:
    - `tools/cli/tests/worlds/commute-town` (its `configure:` lists economy and employment);
    - the committed earlier-build fixture `tools/cli/tests/fixtures/pre-fe-save/`, a commute-town copy. Its drift
      is asserted to name `needs` first (`food_energy.rs:499`). Commute-town's `configure:` order is economy,
      employment, needs, so a moved employment payload would make it name `employment` first, which is the A1 (b)
      class;
    - the `governed()` variant in `tools/cli/tests/variants/mod.rs` (built in-test);
    - the evidence variants mt-jobs-ballot, mt-jobs-ballot-advocate, mt-jobs-ballot-cut,
      mt-jobs-ballot-advocate-cut and mt-jobs-resp;
    - any user world that writes the file.
  - **Therefore** `parameters!` gains a per-field marker, `omitted at default`, used only by fields added after a
    pack's configured fact is in saves:

    ```text
    produce_permille: u32 = 1000, 0 ..= 2000, omitted at default;
    ```

    - In the full struct the field is `#[serde(default = <default>, skip_serializing_if = <equals default>)]`.
    - In the `Partial` twin it is unchanged: already omitted when unset.
    - Every existing field of every pack keeps today's encoding. The marker is opt-in, so no existing byte moves.
    - The schema and the bound check are unchanged.

    This is an SDK touch (`sdk/rust/src/interactions/section.rs`), part of this PR's freeze, and recorded in the
    ARC that documents the parameter.
  - **Version.** Employment stays at **3**. The composition is unchanged (no declaration change). The configured
    fact and component bytes of every world that does not set the field are unchanged. A world that sets it is new,
    and no existing save holds it. This is a recorded exception to the SD-IE-9 / D-FGA-9 practice, which bumped
    the version because a new field grew *every* configured payload. Here no existing payload grows. The record
    goes in the ARC.
  - **Save compatibility.** Saves of worlds that do not set `produce_permille` keep loading and replaying (no
    drift, no composition difference). There is no save break.

## 3. Acceptance

1. **Default identity.**
   - **Section bytes.** For commute-town and for the `governed()` variant, the `employment-interactions-configured`
     payload and every `employment-interactions` component row are byte-identical to the base build's. The test
     compares with bytes captured from `0d446145b` and committed beside it with their source.
   - **Unit pin.** Encoding the default `Resolved<EmploymentSystem>` gives exactly the base build's literal, with no
     `produce_permille` key in it. With the field set to 500 the key is present, and decoding gives 500 back.
   - **Earlier saves still load.** The committed `pre-fe-save` fixture is still refused by drift naming `needs`
     first (not `employment`). A commute-town save written by the base build (a new committed fixture, made as
     `pre-fe-save`'s `SOURCE.md` describes) resumes and replays byte for byte under the new build.
   - **Shipped worlds.** Every key in `scripts/baselines.txt` is unchanged, and so is employment's printed version
     (`employment v3`).
2. **Static.** With `{ place: cafe, produce_permille: 500 }`, the café's `items-produced` per full shift is half
   (rounded down) of the unscaled count, and the store's is unchanged.
3. **Conditional.** With `{ while: short-shifts, place: cafe, produce_permille: 500 }` and the Provision enacted on
   day 2, output halves from the first shift ending after enactment, and is unchanged before.
4. **Bounds.** 2 001, or a negative value, is refused at load with line and column. 0 gives no production.
5. **Replay.** Byte for byte.

## 4. Commit plan

- **C1.** The SDK `omitted at default` marker with its encode and decode unit tests: an existing field's encoding
  is unchanged, and a marked field is absent at default and present when set.
- **C2.** The parameter, the computation, the bounds tests and the base-build fixtures.
- **C3.** Acceptance tests 1–5, the ARC (the marker and the SD-IE-9 exception), the docs (`employment` section reference), and the T5 note in
  `research-plan-social-sim.md`.

## 5. Not in scope

- Price responses to scarcity (economy).
- Price-aware buyers (G-11).
- Any T6 use (ruling: T5 only).

---

## 6. Execution ledger (writable; GOV-a lane, 2026-12-09)

**Branch** `research/pr-g20-a2-produce-permille`, stacked on G20-B (which is stacked on G20-A1, #796); merged with
main once those land. **ARC** `ARC-386`.

### C1 — the SDK marker (`feat(sdk): …`)
- [x] Implementation: `parameters!` takes an optional final `@omitted at default { … }` group. The full struct's
  `Serialize` is written by hand: existing fields in order, as the derive wrote them; marked fields only when they
  differ from their default. `Deserialize` defaults absent fields. Schema, bound check (`__parameter_decode!`) and
  twin are shared. The `@` is needed because `omitted` would otherwise be ambiguous with a field name.
- [x] Validation: `sdk/rust/tests/omitted.rs`, 2 pass. The default encodes as `{"gap":300}`, equal to the unmarked
  block's and to a plain derive's. Set to 500 it is present and round-trips; absent, it decodes as the default.
  The full SDK suite passes.
- [x] Mutant: writing marked fields always fails `a_marked_field_is_absent_at_its_default_and_present_when_set`.

### C2 + C3 — the parameter, the computation, acceptance (`feat(employment): …`, `test(employment): …`)
- [x] Implementation: `produce_permille: u32 = 1_000, 0 ..= 2_000` in the marked group. `ended` reads it through
  `parameters` (employee, workplace, in-force set) and returns `Result`, so an unreadable in-force set is an
  error, as the lateness path already does. It scales each prorated count, rounding down and dropping zeros.
- [x] Validation:
  - `systems/employment/tests/provisions.rs`, 12 pass, including:
    - §3.2 static: 4 + 2 / 2 + 1 / 1 → 2 + 1 / 1 at 500, and nothing at 0;
    - §3.3 conditional: the day-0 shift is whole, and the day-1 shifts after an enactment at 13:15 are halved;
    - §3.4 bounds: 2001 is refused with "'produce_permille' is 0 … 2000, not 2001" at line 1, and -1 is refused
      at line 1.
  - `tools/cli/tests/produce_permille.rs`, 3 pass:
    - §3.1 section bytes: `employment-interactions-configured` seeded by this build for Commute Town equals the
      committed base-build save's (`fixtures/pre-a2-commute-town`, new, `SOURCE.md`). The `governed()` variant's
      equals the G20-B fixture's (written by A1's build). Neither contains `produce_permille`.
    - §3.1 earlier saves: the base-build Commute Town save resumes for a day and replays.
    - §3.3 + §3.5: two three-day arms of the governed Market Town, `{ while: lateness-fines, produce_permille: 500 }`.
      With a scheduled enact at day 1, 07:00, every `items-produced` after it equals `count / 2` (zeros dropped)
      of the never-enacted arm's, and every one before it is equal. Both saves replay.
  - `food_energy` 7 pass: `pre-fe-save` is still refused by drift naming `needs`. `governance_vote` 9 pass.
  - Mutant: the computation ignoring `produce_permille` fails 2 crate tests.
  - Baselines: employment's version is unchanged (3), no declaration changes, and no shipped world configures
    employment, so no key moves. Not re-recorded.
- [x] Docs: ARC-386 + INDEX, the regenerated reference (`interaction-list.md`, employment's schema), employment's
  section doc table, and the T5 note in `research-plan-social-sim.md`.

### Bounded discoveries
- **D-A2-1 (fixture builds).** The base-build bytes come from A1's head build (`94488cea5`), not from `0d446145b`.
  The composition of these worlds differs only where A1 and B change other packs, and the compared payload is
  employment's alone. The governed variant's base bytes are the G20-B fixture's, so a second governed fixture is not
  needed.
- **D-A2-2 (the unit pin).** §3.1's "unit pin" literal is carried by the SDK test (the default encodes with no
  marked key, equal to the unmarked encoding) together with the CLI byte comparison against the committed base
  build. That is stronger than a hand-copied literal.
- **D-A2-3 (the conditional CLI arm).** It compares against a never-enacted arm, not "half the largest before",
  because day 0's shifts are partial (genesis at 07:00) and so not comparable to whole shifts.

### Not run locally
The full workspace suite. CI is the gate.

### C4 — brought onto main (2026-12-24)

The three commits were applied to `impl/g20-b-on-main` (G20-B on today's main), as the branch `impl/g20-a2-on-main`.
Two places conflicted, both because two sides added lines: employment's parameter block (FR-1 added
`announce_topic`; the marked group now follows it) and the end of `systems/employment/tests/provisions.rs`.

What no longer fits:

- [x] **Employment is at version 4** (`ARC-396`), not 3. The ruling was that A2 bumps nothing, and it still does not.
- [x] **Both earlier-build fixtures were stale**, twice, by new versions of other packs. They are removed (2026-12-27). Kept
  instead are the two configured payloads as main `c6f63234a` wrote them (`fixtures/pre-a2-employment`), which is what
  §3.1 compares. That an earlier save resumes is shown with a save of this build, in a world with only what `employment`
  needs, after checking that it holds those bytes. How §3.1 is shown changes, not what it claims.
  `announce_topic` is written into every configured payload since FR-1,
  so the bytes of the first recording (`94488cea5`) no longer fit either.
- [x] **ENGINEERING_RULES §23.** Nobody was told in words that output changed. `items-produced` reaches only the holder,
  an organization, and the staff notice (`src/terms.rs`) compared only the terms of lateness. A Person reads that the
  provision is in force, by its title, and can notice emptier shelves. Decided 2026-12-24: the staff
  notice will say what the rule is, never what to do, in a small PR of its own after BT-a. This PR stays a draft
  until that sentence exists, so that no run uses a silent rule. Written 2026-12-26 (`ARC-386` note).
- [x] **PR BT-a** (`ARC-412`) names every parameter in one place. A change of output stands under what the ballot does
  not describe, for every job that makes goods, a manager's too (`Bound::output_changes`).

Validation on this base: see the pull request. The results of C1 to C3 above are from 2026-12-09.
