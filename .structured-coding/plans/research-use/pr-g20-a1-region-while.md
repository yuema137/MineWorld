# PR G20-A1 — `while:` on region rule entries, and `conversation` answers Provisions

**Status.** `DESIGN FROZEN (operator, 2026-12-09)`, relayed by the coordinator after red-team PASS at `ab6191f28`.
Decision: **Q-A1-1 accepted, (a)–(d)**:
- (a) the conversation 4 → 5 save break;
- (b) the two refusal fixtures (pre-n2-market-town, pre-fe-save), with a stop if either changes the system it names;
- (c) the three `conversation v5` pins;
- (d) `sealed-300s` re-recorded in the four baseline worlds, with a reason line.

Scope, invariants and acceptance are frozen. Progress and evidence stay writable.

**Lifecycle.** PR design (frozen; see Status) under [`design-g20-mid-run-interventions.md`](design-g20-mid-run-interventions.md)
(DESIGN FROZEN, operator 2026-12-09, Q-G20-1 = (a), Q-G20-2). Its own freeze is the Status above. **Implemented by the GOV-a lane.** It **starts after #774** (employment's genesis in-force fix for
#769), because the answering code is copied with that fix.
**Base.** `origin/main @ 0d446145b`. The audit below is the GOV-a lane's code audit, relayed 2026-12-09.
**Author.** Delegated Claude subagent, lane `exp-social-1`.

---

## 1. Outcome

A world can forbid an action in a place **while a Provision is in force**:

```yaml
# configure/conversation.yaml
regions:
  cafe: { rules: [ { action: talk, effect: forbid, while: cafe-quiet } ] }
```

When `cafe-quiet` is enacted (by ballot, or by B's schedule), `talk` in the café is refused and not offered. When it
is repealed, talk returns. Worlds without `while:` on rules decide exactly as before.

## 2. Contract change (an amendment to frozen GOV-a)

- **Grammar.** `MODULE_SPEC.md` §4.2 and `pr-gov-a-provisions.md` §3.2:
  - `while:` becomes accepted on **region rule entries** of packs that declare `CONDITIONS = true`.
  - **World-level rules stay refused**, as do consequences.
  - A `while:` on a rule of a pack that does not answer conditions is refused at load, at its line and column, as
    for parameters today.
- **ARC.** The next free id at or after `ARC-384` records the amendment, citing `ARC-380`.
- **SDK** (`sdk/rust/src/interactions/`):
  - `RuleEntry` gains an optional `condition: Option<Condition>`, omitted from the encoding when absent, so existing
    configured-section bytes are unchanged.
  - The resolution key becomes **(action, selectors, condition)**.
  - New functions: `rule_effect_while`, `permits_while` and `ruling_while`. Each takes the set of conditions that
    hold, as `parameters_while` does. The existing `permits` and `rule_effect` are `…_while` with the empty set.
  - **Precedence.** Specificity first, unchanged. At equal specificity, a **held** conditional rule beats an
    unconditional one. Among held conditional rules of equal specificity that disagree, **forbid wins**. A
    conditional rule whose condition does not hold is ignored.
  - **The level take-back** (a region narrowing the world) treats conditional rules the same way it treats
    conditional parameter entries: only held ones take part.
  - `schema.rs` emits `while` on region rule entries only where `CONDITIONS` is true.

## 3. `conversation` answers Provisions (ruling Q-G20-2: copied, not extracted)

- `CONDITIONS = true` in conversation's `InteractionSection`.
- A **types-only** link to `mineworld-governance`, for `GovernanceConfigured`, `ProvisionEnacted` and
  `ProvisionRepealed`. There is no system dependency (the `economy` ← `happenings` pattern, `ARC-88`).
- **Requirement.** When any region rule carries `while:`, the section requires `governance` enabled, refused by name
  otherwise (the §4.2 "a section may require systems" rule).
- **Copied answering code**: a new `systems/conversation/src/provisions.rs`, copied from
  `systems/employment/src/provisions.rs` **after #774**, with these parts:
  - hear the three governance facts;
  - state conversation's own `provision-applied` / `provision-lifted` (SystemInternal), caused by them;
  - keep one `conversation-provisions` Process holding the conditions in force;
  - apply a Provision in force at genesis (#774's fix);
  - refuse undeclared `while:` ids at genesis by name (as GOV-a §3.3).
- **Validation and offers.** `talk` validates and is offered through `permits_while`, with the conversation's
  in-force set at that instant. The refusal is `PermissionDenied` with the place, as a region rule refusal is today.
- **Which in-force set judges a request (red-team A1-N1).** A request at instant t is judged with conversation's
  in-force set **after every fact earlier in (WorldTime, Sequence)**, including facts at t itself.
  - Governance's `provision-repealed` and conversation's `provision-lifted` are in the same dispatch cascade, so no
    request can fall between them.
  - An offer made before a repeal (or an enactment) and acted on after it is judged at the request's instant, as any
    stale offer is.
- **Extraction** waits for the third user (ruling Q-G20-2), and never goes into the public SDK.

## 4. Compatibility effect and the operator question (Q-A1-1)

### 4.1 Audit F-G20-1: what a save carries, and what is compared at load (2026-12-09, this lane, on `0d446145b`)

A1, A2 and B all cite this one audit. Every claim below is read from the code at the cited place.

1. **The composition.** `World::composition()` (`kernel/src/world.rs:415`) is the list of `InstalledSystemRecord`
   (`kernel/src/snapshot.rs:45`): each system's `SystemDeclaration` and whether it is enabled. A
   `SystemDeclaration` (`kernel/src/system.rs:103`) holds exactly: `system`, `version`, `depends_on`, `owns`
   (component type, owner, component schema version), `provides`, `emits`, `emits_owned_by_others` and `subscribes`.
   Event types appear by id only; an event's schema version is not in it.
2. **Where the composition goes.** Every snapshot (`WorldSnapshot.composition`), the save manifest
   (`persistence/src/format.rs:47`) and so the genesis journal row, which since SR-b lies in sealed block 1. Of the
   baseline keys in `scripts/baselines.txt`, it is digested by `sealed-300s`. The precedents moved only that key:
   #605 (bodies v10), #692 (bodies v11), #620 (inventory v2), and GOV-a #706 (employment v3; market-town only).
3. **The composition check.** `check_composition` (`persistence/src/replay.rs:127`, called by
   `PersistentWorld::resume`, `persistence/src/world.rs:207`, and by `verify`) refuses any difference. The same
   system at another version is `PersistedSystemOutdated` / `PersistedSystemTooNew`; anything else is
   `CompositionDiffers`. Nothing in a declaration is exempt.
4. **A parameter declaration is not in the composition.** Parameters are `InteractionSection::Parameters`
   (`sdk/rust/src/interactions/mod.rs:64`), never part of `SystemDeclaration`. A parameter enters a save only
   through the pack's configuration:
   - the configured fact `<pack>-interactions-configured`, seeded at genesis **only for packs the world lists under
     `configure:`** (`worldpack/src/configure.rs:462`, `seed`, in `configure:` order);
   - the per-Place component `<pack>-interactions` (`sdk/rust/src/interactions/lookup.rs:47`), reduced from it.

   Both encode `Resolved` / `Resolution` (`sdk/rust/src/interactions/resolve.rs:23`). Its base `parameters` is
   the **full** parameter struct, every field serialized with no skip (`parameters!`,
   `sdk/rust/src/interactions/section.rs:188`; F-FGA-7). Scoped and conditional entries are `Partial` structs
   whose unset fields are omitted (`section.rs:241`). `conditional` is omitted when empty (`resolve.rs:39`).
5. **The drift check.** `WorldPack::check_configuration` (`worldpack/src/configure.rs:581`) compares, in order,
   the save's genesis configuration facts with the ones the pack seeds now, **by event type, payload bytes and
   visibility** (`compare`, `:531`). A changed payload is `ConfigurationDrift`, naming the first differing system.
6. **Order at load.** Every resuming host runs the drift check **before** the composition check:
   `tools/cli/src/run.rs:480` (then `PersistentWorld::resume`), `tools/cli/src/main.rs:938` (`replay`, then
   `verify`) and `tools/cli/src/serve.rs:515`. `inspect` (`tools/cli/src/inspect.rs:3`) and the history export
   (`tools/cli/src/history.rs`) open a save without resuming, and check neither.
7. **Who configures what (shipped worlds, `worlds/*/world.yaml`).** All four baseline worlds (bodies-yard,
   lakeside, market-town, social-cafe) enable `conversation`; none configures it. Only market-town enables
   `employment`, and it does not configure it (`configure:` lists calendar, weather, happenings, economy, sleep and
   needs). No shipped world enables `governance`.

### 4.2 What A1 moves

A1 changes conversation's declaration: it subscribes to governance's three facts and emits `provision-applied` and
`provision-lifted`. Under item 3 that changes the composition whatever the version says. Following the ARC-25 /
SD-IE-9 practice (GOV-a bumped employment 2 → 3 for the same change), **conversation goes from version 4 to 5**.
`RuleEntry.condition` is omitted when absent and `conditional` when empty, so no configured-section bytes move
(item 4).

- **(a) Save break.** Every existing save of a world that composes `conversation` stops loading. That is all four
  shipped worlds, every user save of them, and every evidence save under
  `_evidence/exp-social-1` and `_evidence/exp-social-2` (all of those variants compose conversation). `run`,
  `replay` and `serve` refuse them by name with `PersistedSystemOutdated` (conversation saved 4, running 5), and
  leave them unchanged. `inspect` and the history export still read them (item 6). The evidence saves stay
  replayable with the build they record (`BUILD_COMMIT` in `run_one.sh`). This is the same class of break as
  bodies v11 / v12.
- **(b) Refusal fixtures.** The drift check runs first (item 6), so a fixture refused by drift keeps its first-named
  system unless conversation contributes a configuration fact. Neither committed earlier-build fixture configures
  conversation:
  - `tools/cli/tests/fixtures/pre-n2-market-town/` (a market-town save; item 7): `sleep_until.rs`
    `a_market_town_save_from_before_n2_is_refused_by_drift_on_sleep_and_left_as_it_was`;
  - `tools/cli/tests/fixtures/pre-fe-save/` (a commute-town copy configuring economy, employment and needs, and not
    enabling conversation; its `SOURCE.md`): `food_energy.rs` (`:383`, `:499`), drift named `needs` first.

  So both are expected to keep naming `sleep` and `needs`. C3 re-runs both. If either names `conversation`, or
  reports a composition refusal instead of drift, that is a stop and is reported, not re-pinned silently. The
  persistence format fixtures (`persistence/tests/fixtures/format-2`, `format-3`) are refused by format, which is
  checked before composition (`persistence/src/world.rs:199`). The in-build drift test `interaction_runs.rs` ib8
  writes and resumes in one build, so it is unaffected.
- **(c) Version pins.** The printed composition `conversation v4` becomes `v5` in `tools/cli/tests/inspect.rs:56`
  and `tools/cli/tests/social_composition.rs:464` and `:504`. No other test or tool pins it (`grep -rn
  'conversation v4'` outside `target/` and the plans: these files and `scripts/baselines.txt` reason lines only).
- **(d) Baseline keys.** Under item 2, `sealed-300s` moves in all four worlds, as in the precedents.
  `summary-300`, `summary-1000`, `summary-300s`, `facts-300s` and `journal-300s` must not move: governance-free worlds
  state no new fact, because the provisions Process is created only from `governance-configured`.

### 4.3 Q-A1-1 (to the operator via the coordinator)

**Answered 2026-12-09: accepted, (a)–(d)** (operator, relayed by the coordinator).

Accept all four effects of conversation 4 → 5:

- (a) the documented save break for every save of a world composing `conversation`;
- (b) the two refusal fixtures re-run unchanged, with a stop if their first-named system changes;
- (c) the three version pins updated;
- (d) `sealed-300s` re-recorded in the four baseline worlds, with a reason line.

**Recommendation: yes,** under the D-GA-5, #605 and #692 precedents. The guards:

- the PR shows, per baseline world and seed, that every summary, `facts-300s` and `journal-300s` equal `main`'s,
  and only `sealed-300s` moves;
- any other moved key, any re-pinned refusal fixture, or any configured-section byte change in a world without
  `while:` on a rule stops the PR.

No variant of A1 avoids the break, because adding subscriptions changes the composition (item 3).

## 5. Acceptance

1. **Grammar.**
   - `while:` on a region rule of conversation is accepted.
   - On a world-level rule, or in a pack without `CONDITIONS`, it is refused at load with line and column.
   - A section with `while:` but no `governance` enabled is refused by name.
2. **Precedence**, each case pinned by a test:
   - an unconditional permit against a held conditional forbid of equal specificity: forbid;
   - a held conditional permit against an unconditional forbid: permit;
   - two held conditionals disagreeing: forbid;
   - a more specific unconditional entry beats a less specific held conditional;
   - a non-held conditional is ignored.
3. **Behaviour.** In Market Town with the café rule under `cafe-quiet` and a ballot that passes at day 2, 07:00:
   - 0 `spoke` in the café between enactment and a later repeal;
   - talk elsewhere is unchanged;
   - `talk` is not offered in the café while the condition holds;
   - the save replays byte for byte;
   - with the ballot failing, the fact log equals that of the same world without the `while:` entry.
4. **Genesis in force.** With `in_force: true` at genesis (after #774), talk in the café is refused from the first
   instant.
5. **No-use identity.** Shipped worlds' fact logs, summaries, `facts-300s` and `journal-300s` are byte-identical to
   `main`. Only `sealed-300s` moves, as ruled under Q-A1-1. The version pins of §4.2 (c) read `conversation v5`.
6. **Unknown ids.** An undeclared `while:` id is refused at genesis by name, with no save created.
7. **Same-instant repeal (A1-N1).** A `talk` request at the repeal's instant, sequenced after `provision-lifted`, is
   admitted. One sequenced at the enactment's instant after `provision-applied` is refused.
8. **Save break, pinned.** A save of a `conversation` world written by the base build is refused by `run` and
   `replay` with `PersistedSystemOutdated` naming `conversation`, and its rows are unchanged. The two refusal
   fixtures of §4.2 (b) still name `sleep` and `needs`.

## 6. Commit plan (each with implementation, deterministic validation and LLM review as separate items)

- **C1.** SDK: `RuleEntry.condition`, the resolution key, the `…_while` lookups, precedence and the level
  take-back; schema; the ARC; the MODULE_SPEC §4.2 text.
- **C2.** `conversation`: `CONDITIONS`, the types link, the requirement, copied `provisions.rs`, talk validation
  and offers via `permits_while`, and `SystemVersion` 4 → 5 with its doc line.
- **C3.** Acceptance tests 1–8, the version pins of §4.2 (c), `sealed-300s` re-recorded under Q-A1-1, and the docs.

## 7. Not in scope

- `while:` on world-level rules or consequences.
- Extraction of the shared code.
- Scheduling, which is B.
- Production, which is A2.

---

## 8. Execution ledger (writable; GOV-a lane, 2026-12-09)

**Branch** `research/pr-g20-a1-region-while`, from main 63b0d0235, with #774's commits merged so that the copied
answering code carries its genesis fix. **ARC** `ARC-384`: the next free id at or after 384, checked against main
and every open PR at commit time.

### C1 — SDK: `while:` on region rule entries (`feat(sdk): …`)
- [x] Implementation:
  - `RuleEntry.condition`, skipped when none.
  - `rule_condition` decode: refused on a world rule and for a pack without `CONDITIONS`, at line and column.
  - Resolution key (action, selectors, condition). A higher level's unconditional rule replaces a lower level's
    conditional one.
  - `rule_effect_while`, `permits_while`, `ruling_while`, with rank (specificity, conditional) and forbid among
    equals.
  - `Resolved::conditions` and `interactions::conditions` list rule conditions too.
  - `schema.rs` adds `while` to the region rules of opted packs.
  - Docs: ARC-384, MODULE_SPEC §4.2 ("Conditional region rules", refusal list, opt-in), the GOV-a §3.2
    amendment note.
- [x] Validation: `sdk/rust/tests/conditions.rs` 12 pass.
  - Region-rule acceptance: `while` on a region rule accepted; refused on a world rule and for `Silent`, at
    line 2 and line 1.
  - The five precedence cases of §5.2.
  - With nothing held, the old lookup and the old encoding.
  - Mutants: dropping the conditional rank, and ignoring the held set, each fail the precedence test.
- [x] Review: with no conditional rule, every rank is (s, false), so the lookup is the old one; the take-back only
  removes conditional rules.

### C2 — conversation answers Provisions (`feat(conversation): …`)
- [x] Implementation:
  - `CONDITIONS = true`; `requires` governance when any region rule or parameter entry names `while:`.
  - `provisions.rs` copied from employment's (with #769), generated by a recorded script
    (`_evidence/gov-a/a1_conv.py`).
  - `talk_terms` uses `permits_while` and `parameters_while`, and so do the `gap` and `remembered` lookups and
    `kept_for`. An unreadable in-force record refuses `PreconditionFailed`; a perception shows every line.
  - Version 5 → 6.
  - Pins: `inspect.rs`, `social_composition.rs` ×2 and the crate's version test.
- [x] Validation: `systems/conversation/tests/provisions.rs` 4 pass.
  - Enact refuses with `PermissionDenied` and withdraws the café offer; the park is unaffected; repeal
    restores.
  - Same-instant judging (A1-N1).
  - Genesis in force, in both orders, and after a restart.
  - No use means no change; `requires`; an undeclared id refused at genesis.
  - Mutants: the held set ignored (3 fail), the genesis set ignored (1 fails).
- [x] Review: governance-free worlds have no `conversation-provisions` Process, so every lookup is the old one.

### C3 — acceptance, fixtures, baselines (`test(g20-a1): …`, `test(baselines): …`)
- [x] Implementation:
  - `tools/cli/tests/region_while.rs`.
  - `variants::quiet_cafe`.
  - Regenerated reference: conversation's and employment's section schemas gain `while` on region rules.
- [x] Validation:
  - CLI `region_while`, 2 pass.
    - The ballot (open 4 h from day 2, 07:00) passes.
    - 0 `spoke` at the café after `conversation-provision-applied`, against 47 before it, and 207 elsewhere in the
      same window.
    - `replay` verifies.
    - With the ballot failing, the fact log equals the same world's with `regions: {}`, but for the configured fact.
  - Re-run unchanged: `sleep_until` 7 (pre-n2 fixture still refused by drift on `sleep`), `food_energy` 7 (pre-fe
    fixture still drift on `needs`), `inspect` 4, `social_composition` 7, `social_sections` 2, `social_interactions`
    5, `governance_vote` 3, `posture_life` 9.
  - Baselines:
    - Long record of b319c212c, through the slot, 2 646 s.
    - `sealed-300s` moved in all four worlds (bodies-yard, lakeside, market-town, social-cafe); every summary,
      `facts-300s` and `journal-300s` unchanged.
    - Spliced with `_evidence/gov-a/splice_all.py` (refuses any other moved key), one reason line per world.
    - `baseline check` PASS for all four worlds.
- [x] Review: the acceptance runs `rule` seats only. `motivated` and LM seats see the same refusal and offer, from
  the same lookups.

### Bounded discoveries and corrections
- **D-A1-1 (conditions from every place).**
  - The defect: `interactions::conditions` read only the first place's component. A region rule's condition lives
    only in its place's component, so the café rule was silently inert unless the café came first.
  - Not live on main: before ARC-384 no region carried a condition, and every place's base holds every world-level
    one.
  - Fixed in C3. The crate test creates the park first, and fails when `conditions` is limited to one place.
- **D-A1-2 (version renumbering).** This design was written on a base where conversation was v4. AD-a (#683) took
  main to v5 since, so A1 takes it 5 → 6. It is the same save break, under Q-A1-1. The pins read
  `conversation v6`. A bounded correction recorded with the coordinator's agreement, 2026-12-09.
- **D-A1-3 (fact names).** An event type has one owner, and `employment` owns `provision-applied`. Conversation's
  facts are therefore `conversation-provision-applied` and `conversation-provision-lifted`; the semantics are the
  design's.
- **D-A1-4 (parameters honour `while:` too).** Opting in admits `while:` on conversation's parameter entries as
  well. They are honoured (`parameters_while`), not left silently inert.
- **D-A1-5 (repeal in the CLI arm).** A `rule` stance votes no on a repeal after voting the enactment through
  (the stance is inverted on `repeal`). The CLI arm therefore enacts only, and the repeal is pinned by the crate
  test.
- **Save break, §5.8.** It is pinned by the composition pins (`conversation v6`) and by persistence's existing
  `PersistedSystemOutdated` path. No base-build save is committed. The two earlier-build fixtures still name `sleep`
  and `needs`.

### Review round 1 (red team `_reviews/796-20261209.md`, PASS with nits)
- [x] **N1, a parameter under `while:`.**
  - Test: `systems/conversation/tests/provisions.rs::a_parameter_under_while_applies_only_while_the_provision_holds`.
    `{ while: cafe-quiet, range: 500 }` makes Alice and Bob (900 mm apart) `TooFarAway` while the provision holds;
    the default range is back once it is lifted. 5 tests pass.
  - Mutant: `talk_terms` reading `range` through `parameters` instead of `parameters_while` fails it.
- [x] **N2, employment's id check.** The D-A1-1 fix (`interactions::conditions` reads every place) also tightens
  `employment`'s undeclared-id check: it now sees region-held conditions too. That is harmless today, because
  employment's region parameter entries cannot carry `while:` and employment declares no regional action under a
  conditional rule. It would matter if employment later wrote a region rule under `while:`.
- [x] **N3, exact commands and heads.**
  - Long record, on head `b319c212c`, through the slot, 2 646 s, Darwin/arm64:
    `cast-slots/with-slot.sh python3.12 scripts/ci_parity.py record --binary
    _target-g20/debug/mineworld --profile long --out _evidence/gov-a/a1-long.txt`.
  - Before the splice:
    `python3.12 scripts/ci_parity.py baseline check _evidence/gov-a/a1-long.txt scripts/baselines.txt`.
    FAIL: `sealed-300s` in the four worlds only.
  - The splice:
    `python3.12 scripts/ci_parity.py baseline write _evidence/gov-a/a1-long.txt _evidence/gov-a/a1-scratch.txt`
    (a copy of `scripts/baselines.txt`), then
    `python3.12 _evidence/gov-a/splice_all.py _evidence/gov-a/a1-scratch.txt scripts/baselines.txt "<reason>"`.
    It printed `moved: ['sealed-300s']` for each world.
  - After the splice: the same `baseline check`, PASS for all four worlds. Committed as `94488cea5`. The merge with
    main `f2d554485` brought in only #774 and CI changes, so nothing touching baseline worlds.
  - Fixtures, on the C3 working tree of head `000835740`, plus the `conditions` fix later committed in `b319c212c`:
    `cargo test -p mineworld-cli --test sleep_until --test food_energy --test inspect --test social_composition
    --test social_sections --test social_interactions --test governance_vote --test posture_life`
    (log `_evidence/gov-a/a1-cli.log`).
    - `sleep_until` 7 pass, including
      `a_market_town_save_from_before_n2_is_refused_by_drift_on_sleep_and_left_as_it_was`.
    - `food_energy` 7 pass: the pre-fe fixture is still drift on `needs`.

### Not run locally
The full workspace suite, LM tests and Godot. CI is the gate.
