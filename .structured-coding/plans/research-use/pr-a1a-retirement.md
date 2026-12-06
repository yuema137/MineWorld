# PR A1-a — Kernel and contracts for retiring an entity mid-run (entry mark's shape fixed)

**Lifecycle:** `DRAFT` r3 (2026-12-06; red-team B1–B4 and A1–A3 folded in). Not frozen. **Pending Q-A1-9:** this design
implements option (iii) (§3.5, C2b); if the operator chooses (ii), §3.5, C2b, L-13, L-14 and M-16…M-19 are dropped and
the lifecycle builders join the plain declaration. Implementation needs the operator's `DESIGN FROZEN` on this document.
**Direction:** [`a1-person-entry-exit.md`](a1-person-entry-exit.md) (AGREED DIRECTION, operator 2026-12-06, R-5).
**Base audited:** `origin/main` `b2d2323f1`. **Branch (when frozen):** `kernel/a1a-retirement`, one worktree under
`/Users/yuema137/mineworld-worktrees/`. **Decision record:** `ARC-381` (§9).
**Changes public contracts:** `LifecycleState`, `EventEnvelope`, `RelationTypeDeclaration`, `Rejection`
(`mineworld-contracts`); `SystemDeclaration`, `System`, `WorldView`, `Emission`, `World` (`mineworld-kernel`); the
SDK's `Rejection` literal set. Nothing here enters an entity (A1-c) or changes any System Pack's behaviour (A1-b).

## 1. Goal and non-goals

**Goal.** A System that declares the right can retire an entity during `resolve`, `react`, `wake`, `interrupt` or
`lifecycle`. The retirement is a neutral mark on one of that call's own facts; it is applied when that fact is
recorded; declared observers are called in the same instant; a composition in which some System has no stance on a
retirable type is refused before the world runs; a retired actor's intents are rejected with a typed reason.

**Non-goals.** Entry (`enter`, `Entered` marks produced) — A1-c. Any pack's handler or stance — A1-b1/b2. The
`mortality` pack — #688 M-1. The save-fork recovery tool — A1-r. Seat closing (`PersonRetired`) — A1-b1. Client
depiction — A1-d. No change to genesis, persistence formats or journal kinds; persistence gains only the halt (C3b).

## 2. Audit (what the commits touch)

| Path | Today | Change |
| --- | --- | --- |
| `contracts/src/entity.rs:124–158` | `LifecycleState { Active, Dormant, Destroyed }` | rename `Destroyed` → `Retired`, `serde(alias = "destroyed")` |
| `contracts/src/event.rs:383–394, 510–540` | `EventEnvelope` and `EventEnvelopeFields` (deser via `try_from`) | `lifecycle: Vec<LifecycleMark>` in both, `serde(default, skip_serializing_if = "Vec::is_empty")` |
| `contracts/src/relation.rs:122–130` | `RelationTypeDeclaration` (6 fields) | `on_retire: RetirePolicy`, `serde(default, skip_serializing_if = "RetirePolicy::is_dissolve")` |
| `contracts/src/action.rs:215–244` | closed `Rejection` | `ActorNotActive` variant (`"actor_not_active"`) |
| `kernel/src/system.rs:103–245, 495–700` | `SystemDeclaration` builders; `System` trait | persisted builders `retiring`, `observing_lifecycle` (skipped when empty); a **non-persisted** `System::retirement_stance()` (B2) |
| `kernel/src/system.rs:276–335, 495–700` | `Emission`; `System`/`DynSystem` | `Emission::retiring`; `System::lifecycle` (default: no facts) |
| `kernel/src/view.rs:242–480` | `WorldView` | `retire(entity) -> Result<Retirement, KernelError>`; `relate` guard |
| `kernel/src/dispatch.rs` (749 lines) | `call`, `record`, `reduce`, `dispatch` | call-scoped pending retirements; mark check in `record`; observers in `reduce`; actor guard in `dispatch`; logic in a new `kernel/src/lifecycle.rs` so `dispatch.rs` does not grow past ~800 |
| `kernel/src/world.rs:288–297, 440–520, 572–610` | `run_at`, `restore`, `enable/disable`, `destroy_entity` | composition check at genesis/restore/first `run_at`/enable/disable; restore refuses a surviving `Dissolve` edge; **`destroy_entity` removed** |
| `kernel/src/relations.rs:205–235`, `relations/tests.rs:394`, `entities.rs:11,144`, `error.rs:165` | `remove_edges_of_destroyed_entity`; `Destroyed` in docs and code; `EntityNotDestroyed` | C1 renames mechanically (`EntityNotRetired`); C3 removes the function and the error |
| `persistence/src/world.rs:117, 288–330, 380–465` | a kernel fault is journaled and the world goes on; `refuse_if_ahead` refuses after a failed commit | halting faults: journal the fault, then refuse every later input by name, write no snapshot (C3b) |
| `kernel/src/error.rs` | `KernelError` | new variants (§3.6) |
| `server/src/protocol/fact.rs:120–135` | `wire_fact` serializes the whole envelope | drop `lifecycle` from the projection (M3) |
| `sdk/python/src/mineworld_sdk/wire/contract.py:122–131` | `Rejection` literals | add `"actor_not_active"` |
| `Destroyed` readers: `systems/economy/src/{money,offer,proposal,system}.rs`, `systems/bodies/src/{shove,genesis}.rs`, `systems/presence/src/{resolve,event}.rs`, `systems/conversation/src/system.rs` | read `!= Destroyed` / `== Active` | mechanical rename only |
| the **seven** `destroy_entity` call sites: `kernel/tests/world.rs:249, 268`, `kernel/tests/two_systems.rs:352`, `systems/presence/tests/presence.rs:1043, 1084`, `systems/conversation/tests/conversation_and_presence.rs:664`, `tests/acceptance/tests/arrival_resolvers.rs:196` | host-side destroy | kernel tests: a test retirer through the pipeline; pack tests: a retired record built by `WorldSnapshot` restore (§6 F-9) |

Persistence: a `KernelError` out of dispatch/advance is journaled as a `Fault` outcome; writes before it stand
(`persistence/src/world.rs:288–310`). Composition equality is checked on restore (`world.rs:498`).

## 3. Contract (exact)

### 3.1 Contracts crate

```text
enum LifecycleState { Active, Dormant, Retired }        serde snake_case; Retired has alias "destroyed"
  transitions unchanged: Active↔Dormant, Active→Retired, Dormant→Retired; Retired terminal

enum LifecycleMark                                       serde snake_case, externally tagged
  Retired { entity: EntityId, entity_type: EntityType, from: LifecycleState }
  Entered { entity: EntityId, key: EntityKey, entity_type: EntityType, tags: Tags }   — shape frozen here, produced from A1-c

EventEnvelope / EventEnvelopeFields
  + lifecycle: Vec<LifecycleMark>   #[serde(default, skip_serializing_if = "Vec::is_empty")]
  + fn lifecycle(&self) -> &[LifecycleMark]
  + fn with_lifecycle(self, Vec<LifecycleMark>) -> Self
  try_from additionally refuses a mark naming one entity twice (ContractError::LifecycleMarkRepeated)

enum RetirePolicy { Dissolve (default), Keep }           serde snake_case
RelationTypeDeclaration + on_retire: RetirePolicy        #[serde(default, skip_serializing_if = "RetirePolicy::is_dissolve")]
  + fn kept_on_retirement(self) -> Self ; + fn on_retire(&self) -> RetirePolicy

enum Rejection + ActorNotActive                          wire "actor_not_active"
```

### 3.2 Kernel crate

```text
SystemDeclaration
  + retiring(EntityTypeSet)            the types this System may retire
  + observing_lifecycle(EntityTypeSet) the types whose retirement this System is told of
  both persisted in InstalledSystemRecord only when non-empty (bytes unchanged for every existing System)

enum NonObservingStance { Unaffected, Retains }
System::retirement_stance(&self) -> Option<NonObservingStance>      default None
  Unaffected  holds no component on, and runs no Process with, a retired entity
  Retains     may hold components on a retired entity, kept unchanged as history; runs no Process with it
  a code property: held in the registry entry, NEVER serialized, NOT part of composition equality (B2);
  re-derived from the running build at every check, including restore

enum Retirement { Retiring, AlreadyRetired }   #[must_use]

struct LifecycleChange { entity, entity_type, from: LifecycleState, to: LifecycleState, fact: EventId }

WorldView::retire(&mut self, entity: EntityId) -> Result<Retirement, KernelError>
  Err(UnknownEntity) | Err(RetireNotDeclared{system, entity_type})
  Ok(AlreadyRetired) if the record is Retired, or already retired earlier in this call
  Ok(Retiring)       otherwise; the retirement is pending until a marked emission of this call is recorded

Emission::retiring(self, entity: EntityId) -> Self      names a pending retirement of this call

System::lifecycle(&self, world: &mut WorldView<Self>, change: &LifecycleChange) -> Result<Vec<Emission>, KernelError>
  default Ok(vec![]); called only for marks whose entity_type ∈ observing_lifecycle
```

### 3.3 Invariants

- **L-1** No identity is created or reused here; `next_id` is untouched.
- **L-2** At the end of a call: every pending retirement is named by exactly one emission of that call, and every
  `retiring(id)` names a pending retirement of that call; else `UnmarkedLifecycleChange` / `LifecycleMarkWithoutRetirement`.
  Only an `Ok` call is recorded; validation cannot retire (read-only).
- **L-3** The registry transition is applied when the marked emission is recorded — before any subscriber or observer
  of that fact runs — and the mark `Retired{entity, entity_type, from}` is written on the envelope.
- **L-4** Order within a generation, per recorded fact in recording order: its subscribers (`react`) in registration
  order, then, for each mark on it, observers of that type (`lifecycle`) in registration order. Observer facts are
  caused by `Event(fact)` and join the next generation. `CASCADE_DEPTH_LIMIT` applies unchanged.
- **L-5 (static, primary).** Checked by `World::check_lifecycle_composition` at `genesis`, `restore`, the first
  `run_at` of a world that had neither, and every `enable`/`disable`. If an enabled System declares `retiring(T)`:
  (i) every enabled System declares `observing_lifecycle(S)` with `T ∈ S` or has a `retirement_stance()`, the
  retirer included; (ii) no System both observes some type and has a non-observing stance;
  (iii) every relation type with `on_retire = Dissolve` whose `from_types` or `to_types` contains `T` is owned by a
  System observing `T`. Refusals name the System, the type and the relation type.
- **L-6 (runtime backstop, halting; B1).** After each dispatch or fired instant has fully reduced, no `Dissolve` edge
  touches an entity retired in that pass; else `EdgeSurvivedRetirement{relation_type, owner, entity}`. This is a
  **halting** fault: the kernel sets `World::halted` (`Halt { revision_cause, error }`), returns the error, and refuses
  every later `dispatch`/`advance_to` with `WorldHalted` without running anything; `snapshot` refuses while halted.
  `PersistentWorld` journals the faulting input's `Fault` outcome as today, then refuses every later input by name
  (`PersistError::Halted { revision, recovery: "mineworld save fork --before <revision>" }`) **without journaling
  it**; a resume replays to that revision, reproduces the fault, and comes up halted. So no history is written on a
  state restore would refuse, and `restore` still refuses a snapshot holding it (`PersistedEdgeSurvivedRetirement`).
  The halt is not persisted; it is re-derived by replay. **For a composition L-5 accepts and whose handlers are
  correct, a halt is unreachable.**
- **L-12 (stale stance, halting; B3).** In the same check: a component row on the retired entity owned by an
  `Unaffected` System, or a running or suspended Process listing it as a participant owned by an `Unaffected` or
  `Retains` System, is `StanceStale{system, component_type | process_type, entity}`, halting as L-6.
- **L-7** The kernel never removes a component or an edge, ends or edits a process, or cancels a deferral.
- **L-8** `dispatch` returns `Rejected(ActorNotActive)` when the intent's actor record exists and is not `Active`, after
  routing (an unprovided action stays `Unavailable`, INV-10) and before `validate`. An unknown actor is unchanged.
- **L-9** `relate` refuses a `Dissolve` edge with a `Retired` end (`RelateToRetired`); `Keep` edges are allowed.
- **L-10** Genesis facts and deferred emissions may not carry a retire mark (`LifecycleMarkAtGenesis`,
  `LifecycleMarkDeferred`): a retirement belongs to the call that decided it.
- **L-11** Inert: with no System declaring `retiring`, no code path above writes a byte or rejects a request that it
  does not today.

### 3.4 Determinism and replay

Retirement happens only in pipeline calls whose order is fixed by the journal and registration order; the mark is in
the fact bytes; journal re-execution reproduces the transition and the mark and the existing byte comparison checks
them. Snapshots already persist lifecycle states.

### 3.5 Lifecycle-conditional persistence (option iii, red-team A1–A3)

```text
struct LifecycleDeclaration                      held by SystemDeclaration, #[serde(skip)] there
  observing:          EntityTypeSet              (moved here from the plain declaration)
  emits_on_lifecycle: Vec<EventTypeId>           SystemDeclaration::emitting_on_lifecycle::<E>()
  subscribes_on_lifecycle: Vec<EventTypeId>      SystemDeclaration::subscribing_on_lifecycle::<E>()
  stance:             Option<NonObservingStance> from System::retirement_stance()
  version:            LifecycleVersion(u32)      SystemDeclaration::lifecycle_version(n), default 0
retiring (and, from A1-c, entering) stay in the plain declaration: a retirer is its own pack.

InstalledSystemRecord
  declaration: SystemDeclaration                 serialized exactly as today (lifecycle part skipped)
  enabled:     bool
  lifecycle:   Option<LifecycleDeclaration>      #[serde(default, skip_serializing_if = "Option::is_none")]

World::lifecycle_active() := some enabled System declares retiring (or entering)
World::composition():  lifecycle = Some(decl.lifecycle) for every System iff lifecycle_active(), else None
check_composition:     compares these projected records — so a no-retirer world compares exactly today's bytes
```

- **L-13 (lifecycle-only emission is sound).** An emission whose type is in the emitter's `emits_on_lifecycle` (and
  not in its plain `emits`) is recorded only from a `lifecycle` call (`LifecycleEventOutsideLifecycle` otherwise), and
  may not be deferred (`LifecycleEventDeferred`). A plain `emits` and an `emits_on_lifecycle` entry for one type are
  refused at install. A `subscribing_on_lifecycle::<E>()` is accepted at the composition check only if `E` is
  lifecycle-only for its owner or owned by a System declaring `retiring`; a plain `subscribing_to` of a lifecycle-only
  type is refused. Since the `lifecycle` hook runs only for marks and marks exist only in a lifecycle-active
  composition, no lifecycle-only fact can be recorded, and no lifecycle-only subscription can fire, in a world whose
  persisted composition omits them: the persisted declaration describes every fact the world can produce.
- **L-14 (no switching).** Enabling or disabling a System that declares `retiring`/`entering` after the world has run
  is refused (`LifecycleActivityChangedWhileRunning`). Resuming a save under a composition whose lifecycle activity
  differs is refused by the existing `RestoredCompositionDiffers`.
- **Byte-identity proof (AC-A1-1′).** In a no-retirer world: (1) `SystemDeclaration` serializes with its lifecycle part
  skipped, so every record's `declaration` bytes equal today's whatever lifecycle parts the code declares; (2)
  `lifecycle` is `None` and skipped, so `InstalledSystemRecord` bytes equal today's; (3) the genesis journal row embeds
  that composition, so it, the sealed blocks over it, snapshots and composition-printing summaries are unchanged;
  (4) by L-13 no lifecycle-only fact or reaction occurs and by L-11 no other path changes, so facts are unchanged;
  (5) `check_composition` compares the same projection, so every existing save resumes. The precondition — A1-b adds
  no plain declaration and no `SystemVersion` bump — is the review convention below, and the shipped worlds' existing
  journal and sealed goldens fail if it is broken.
- **Versioning (A2, A3).** A change to a lifecycle handler, stance or `LifecycleDeclaration` bumps `lifecycle_version`,
  never `SystemVersion`. Until the first retirer pack ships in any build the hook is unreachable and no bump is needed;
  from then on every such change bumps (A2). A handler that adds a plain `emitting`/`subscribing_to` type is a plain
  declaration change and bumps `SystemVersion` (A3).
- **Proposed review convention** (added to `.structured-coding/standards.md` in C0, as a proposal for the operator):
  "A System Pack bumps `SystemVersion` when its persisted plain declaration or its reachable non-lifecycle behaviour
  changes, and bumps its `lifecycle_version` when a lifecycle handler, stance or lifecycle-only declaration changes
  once any retirer pack has shipped; a lifecycle cleanup declares its types `_on_lifecycle` and adds nothing to the
  plain declaration."

### 3.6 New `KernelError` variants

`RetireNotDeclared`, `UnmarkedLifecycleChange`, `LifecycleMarkWithoutRetirement`, `LifecycleMarkAtGenesis`,
`LifecycleMarkDeferred`, `RetirementStanceMissing{retiring, system, entity_type}`,
`RetirementStanceContradictory{system}`, `DissolveEdgeOwnerNotObserving{relation_type, owner, entity_type}`,
`EdgeSurvivedRetirement{relation_type, owner, entity}`, `StanceStale{system, held, entity}`, `WorldHalted{cause}`,
`PersistedEdgeSurvivedRetirement{relation_type, entity}`, `RelateToRetired{relation_type, entity}`; under (iii)
`LifecycleEventOutsideLifecycle{system, event_type}`, `LifecycleEventDeferred`, `LifecycleTypeDeclaredTwice`,
`LifecycleSubscriptionInvalid{system, event_type}`, `LifecycleActivityChangedWhileRunning{system}`. Removed in C3:
`EntityNotDestroyed` (renamed `EntityNotRetired` in C1). Persistence: `PersistError::Halted{revision, recovery}`.

## 4. Commit plan

### C0 — docs: ARC-381 and the specifications it amends
- **Goal:** the record and spec text exist before the code (CLAUDE.md §2.2).
- **Scope:** `docs/decisions/ARC-381.md`, `docs/decisions/INDEX.md`, `docs/CORE_CONCEPTS.md` §3 (lifecycle:
  `active, dormant, retired`; retirement via the pipeline), `docs/MODULE_SPEC.md` (declaration builders, stance rule),
  `server/PROTOCOL.md` §5.4 (`actor_not_active`).
- [ ] write ARC-381 (§9) and the index row (recheck that `ARC-380` is GOV-a's and 381 still free)
- [ ] add the §3.5 versioning convention to `.structured-coding/standards.md` `review.conventions` (proposal, marked
  for operator approval in the PR)
- [ ] amend the three specs; no Chinese mirror introduces anything
- **Validation:** `scripts/` markdown link check if present; reviewer reads against §3. **Acceptance:** every rule of
  §3 is stated in a spec, not only here.

### C1 — contracts: retired state, marks, `on_retire`, `ActorNotActive`; wire stays unchanged
- **Scope:** §3.1; `server/src/protocol/fact.rs` (`wire_fact` drops `lifecycle`); SDK literal; the mechanical rename
  **everywhere it is referenced, so C1 is green alone (B4)**: kernel `entities.rs:11,144`, `relations.rs:210,221`,
  `relations/tests.rs:394`, `world.rs:604`, `error.rs:165` (`EntityNotDestroyed` → `EntityNotRetired`); the four packs;
  `contracts/tests/entity.rs`, `contracts/tests/compile_fail/entity_lifecycle_cannot_be_assigned.rs`. No deprecated
  alias constant (pre-1.0, CLAUDE.md §4 rule 12).
- [ ] rename + alias; [ ] `LifecycleMark`; [ ] envelope + fields + accessor + builder + repeat refusal
- [ ] `RetirePolicy` + builder; [ ] `Rejection::ActorNotActive`; [ ] `wire_fact` strip; [ ] SDK literal
- **Validation:** an existing envelope serializes byte-identically; JSON without `lifecycle` deserializes; a marked
  envelope round-trips; `"destroyed"` deserializes to `Retired`; a relation declaration without `on_retire` round-trips
  byte-identically; `wire_fact` of a marked and an unmarked envelope are equal; SDK parses
  `{"rejected":"actor_not_active"}`; `persistence/tests/fixtures/format-{2,3}` and `tools/cli/tests/fixtures/*` load.
- **Acceptance:** `cargo check --workspace` green; `cargo test -p mineworld-contracts -p mineworld-kernel
  -p mineworld-server` and the four packs' tests, SDK `pytest` wire tests pass; no fixture file changes.

### C2 — kernel: declarations and the static composition check
- **Scope:** `system.rs` builders; new `kernel/src/lifecycle.rs` (`check_lifecycle_composition`); `world.rs` call
  sites (genesis path in `dispatch.rs:371`, `restore`, `run_at`, `enable`, `disable`); `error.rs`.
- [ ] builders + skip-serialization; [ ] `retirement_stance()` held outside the persisted declaration
- [ ] check (i)–(iii); [ ] call sites; [ ] errors
- **Validation (kernel/tests/lifecycle_composition.rs):** a retirer with an observer and an unaffected System
  assembles; a System with no stance is refused naming it; observing+unaffected refused; a `Dissolve` relation owned by
  a non-observer refused; a `Keep` relation owned by a non-observer accepted when the owner is unaffected; disabling an
  observer after genesis refused; a world with no retirer and Systems with no stance assembles (inert);
  `InstalledSystemRecord` bytes of a System without the new builders are unchanged; a System with a
  `retirement_stance()` serializes byte-identically to the same System without one, and a save written by one restores
  into the other (stance not in composition equality).
- **Acceptance:** each refusal names system/type/relation as §3.6; `cargo test -p mineworld-kernel`.

### C2b — kernel: lifecycle-conditional persistence (option iii only)
- **Scope:** `system.rs` (`LifecycleDeclaration`, `emitting_on_lifecycle`, `subscribing_on_lifecycle`,
  `lifecycle_version`; `observing_lifecycle` moved into it), `snapshot.rs` (`InstalledSystemRecord.lifecycle`),
  `world.rs` (`lifecycle_active`, projected `composition`, `check_composition`, L-14 in `enable`/`disable`),
  `registry.rs` (L-13 install checks), `lifecycle.rs` (subscription check).
- [ ] sub-declaration + builders; [ ] projection; [ ] equality on projection; [ ] L-13 install/composition checks;
  [ ] L-14
- **Validation (kernel/tests/lifecycle_persistence.rs):** a System declaring every lifecycle builder, in a world with no
  retirer, produces a snapshot and composition byte-identical to the same System without them; a save of that world
  restores into a build with or without the lifecycle builders; the same System in a world with a retirer writes
  `lifecycle`; changing `lifecycle_version` refuses an opt-in save by name and does not affect a no-retirer save;
  enabling a retirer after `run_at` refused; restoring a no-retirer save under a composition with a retirer refused.
- **Acceptance:** byte-equality assertions on serialized records, `cargo test -p mineworld-kernel`.

### C3 — kernel: retire, marks, observers, guards, backstop; `destroy_entity` removed
- **Scope:** `view.rs` (`retire`, `relate` guard), `system.rs` (`Emission::retiring`, `System::lifecycle`,
  `DynSystem`), `dispatch.rs` (`call` collects pending; `record` checks L-2/L-10 and applies L-3; `reduce` runs L-4;
  `dispatch` L-8; backstop L-6 after reduce and after `fire_instant`), `advance.rs`, `world.rs`
  (`destroy_entity` removed; restore L-6; `halted`), `relations.rs` (remove `remove_edges_of_destroyed_entity`); and
  all **seven** call sites in the same commit: `kernel/tests/world.rs:249, 268` and `kernel/tests/two_systems.rs:352`
  (a test retirer through the pipeline), `systems/presence/tests/presence.rs:1043, 1084`,
  `systems/conversation/tests/conversation_and_presence.rs:664`, `tests/acceptance/tests/arrival_resolvers.rs:196`
  (a retired record built by `WorldSnapshot` restore).
- [ ] pending set per call; [ ] `Retirement` result; [ ] mark check + application; [ ] observer calls
- [ ] actor guard; [ ] relate guard; [ ] backstops L-6 and L-12, halting; [ ] restore check; [ ] genesis/deferral refusals
- [ ] migrate `kernel/tests/{world,two_systems}.rs` to a test retirer; pack tests build the retired record via
  snapshot restore
- **Validation (kernel/tests/retirement.rs):** retire in `resolve`, `react`, `wake`, `interrupt`, `lifecycle`;
  subscribers and observers see `Retired` (L-3); order of calls is subscribers then observers (L-4); two observers
  retiring one Organization: the second gets `AlreadyRetired`, no error; unmarked retire → error; mark without retire →
  error; undeclared type → `RetireNotDeclared`; a retired actor → `Rejected(ActorNotActive)` and no fact; a `Dormant`
  actor likewise; an unprovided action by a retired actor → `Unavailable`; relate `Dissolve` to retired refused, `Keep`
  allowed; an observer that leaves its `Dissolve` edge → `EdgeSurvivedRetirement`, then the next dispatch and advance
  → `WorldHalted` and `snapshot` refused; an `Unaffected` System holding a component on the retired → `StanceStale`;
  a `Retains` System holding a component → accepted; a `Retains` System with a running Process listing the retired →
  `StanceStale`; a deferral carrying a mark refused; restore of a snapshot with a surviving `Dissolve` edge refused.
- **Acceptance:** `cargo test -p mineworld-kernel` and the migrated pack/acceptance tests; no `destroy_entity` in tree.

### C3b — persistence: halting faults are honoured
- **Goal:** B1 at the save level. **Scope:** `persistence/src/world.rs` (`dispatch`, `advance_to`, `snapshot`
  writing, resume), `persistence/src/error.rs`; the server host maps `PersistError::Halted` to stopping the world with
  the existing `ClosingReason::WorldStopped` and logs the recovery command; `mineworld run` prints it.
- [ ] journal the halting fault; [ ] refuse later inputs unjournaled; [ ] no snapshot while halted; [ ] resume → halted
- **Validation (persistence/tests/halt.rs):** a test world whose observer leaves an edge: the faulting input is
  journaled with its `Fault`; the next input returns `Halted` naming the revision and the recovery and adds no journal
  row; the save's row counts are unchanged by it; reopening the save replays to the fault and refuses the next input
  identically; `verify` passes on the save as it stands.
- **Acceptance:** `cargo test -p mineworld-persistence -p mineworld-server`.

### C4 — acceptance: the tiny retirement world, replayed and resumed; byte-identity
- **Scope:** `tests/acceptance/tests/retirement_world.rs` (or `persistence/tests/retirement_resume.rs`, reusing
  `persistence/tests/support`). The world: three Persons, one Place; test Systems `reaper` (`retiring({Person})`,
  observes Person; an action `reap` and a scheduled `reap-at`), `ties` (owns a `Dissolve` relation `tied-to` over
  Persons, a per-Person component and a Process with Person participants; observes Person; on retire: unrelate, end
  process, fact `untied`), `lamp` (`Unaffected`), `badge` (`Retains`; a per-Person component).
- [ ] world + scripts; [ ] kill-and-resume around the retiring revision (control / victim / survivor, as IC-1)
- [ ] `verify` from genesis; [ ] fact-log-only reconstruction of who is retired
- **Validation:** survivor's facts, journal and snapshots byte-equal the control's; `verify` passes; the retired
  Person's old facts still resolve; `reap` again → `AlreadyRetired` path emits a refusal fact of `reaper`'s own; intent
  by the retired → `actor_not_active` on the wire through `server` `wire` result frame test.
- **AC-A1-1 (A1-a: byte identity, no client change; the b-stage cost is AC-A1-1′ in the review §9 and is not
  incurred here):** the full suite runs (a kernel change has undecidable reach,
  `ci_impact.py`): every existing test, fixture save (`format-2`, `format-3`, `pre-fe-save`, `pre-n2-market-town`)
  loads and verifies unchanged, `clients/agent/tests/golden` and `cognition/.../tests/golden` unchanged, and no file
  under `clients/` changes. Local runs follow R-LOAD-1 (crate-scoped locally; CI on the exact head is the gate).

## 5. Mutations (each must be caught by a named test)

| # | Mutation | Caught by |
| --- | --- | --- |
| M-1 | drop `serde(default)` on `EventEnvelopeFields.lifecycle` | C1 fixture-save load |
| M-2 | serialize `lifecycle` when empty | C1 byte-identity test; C4 fixtures |
| M-3 | `wire_fact` keeps `lifecycle` | C1 projection equality |
| M-4 | skip L-5 (i) | C2 no-stance refusal |
| M-5 | skip L-5 (iii) | C2 dissolve-owner refusal |
| M-6 | apply the transition after subscribers | C3 L-3 test |
| M-7 | `AlreadyRetired` returned as an error | C3 two-observer household test |
| M-8 | remove the actor guard | C3 retired-actor test |
| M-9 | guard before routing (unprovided → rejected) | C3 `Unavailable` test |
| M-10 | remove the backstop | C3 surviving-edge test |
| M-11 | accept a mark on a deferral | C3 deferral test |
| M-12 | composition check skipped on restore | C2/C4 restore test |
| M-13 | `ties` declares `Unaffected` instead of observing (and its relation is `Keep`, so L-5 passes) | C4: `StanceStale` halts at the first `reap` (B3) |
| M-14 | a halted world accepts the next input | C3/C3b halt tests |
| M-15 | `retirement_stance()` serialized into the composition | C2 byte-equality of declarations |
| M-16 | project `lifecycle` even without a retirer | C2b no-retirer byte-equality |
| M-17 | a lifecycle-only type emitted from `react` is recorded | C3 test: `ties` emits `untied` from `react` → `LifecycleEventOutsideLifecycle` |
| M-18 | a lifecycle-only type deferred | C3 deferral test |
| M-19 | a retirer enabled after the world ran | C2b L-14 test |

## 6. Failure and edge cases

F-1 retire inside `validate`: impossible (read-only type). F-2 call returns `Err` after `retire`: journaled fault, no
mark, registry unchanged (pending discarded). F-3 two retires of one entity in one call: second `AlreadyRetired`.
F-4 retire of `Dormant`: allowed (`from: Dormant`). F-5 retire of an entity type not declared: error, not a
rejection (system bug). F-6 observer retires another entity: allowed, its own declaration applies, next generation.
F-7 cascade loop through retire/observe: bounded by the depth limit. F-8 a Process whose participants include the
retired: its owner's duty (L-7); the static check guarantees the owner has a stance. F-9 pack tests needing a retired
record: build it in a `WorldSnapshot` (public shapes) and `restore`; no test-only kernel door. F-10 an old save
containing `"destroyed"`: none can exist (no production path), alias covers test fixtures. F-11 a halting fault:
journaled, then the world refuses every input by name until the operator forks the save (C3b); unreachable for a
correct composition. F-12 a pack's stance goes stale after a later code change: `StanceStale` at its first retirement,
halting, never silent.

## 7. Verification commands (to fill with counts and wall time)

`cargo fmt --check`; `cargo clippy -p mineworld-contracts -p mineworld-kernel -p mineworld-server -- -D warnings`;
`cargo test -p mineworld-contracts -p mineworld-kernel -p mineworld-persistence`; the migrated pack crates;
`uv run pytest sdk/python -k wire`; CI full suite on the exact head.

## 8. Commit boundaries

C0 docs only; C1 contracts + projection + SDK literal + rename (compiles alone, behaviour unchanged); C2 declarations
and check (inert without retirers); C3 behaviour; C4 tests only. No pack gains a stance here.

## 9. ARC-381 (text to commit in C0)

> **ARC-381 — Entities leave and enter a running world through the pipeline, as lifecycle marks on a declared
> System's fact.** **Date** 2026-12-06 · **Status** accepted direction (operator 2026-12-06, "嗯好的 我们就按照这些"),
> implementation per `pr-a1a-retirement.md` once frozen · **Relates to** INV-7, INV-11, INV-12, INV-15, `ARC-25`,
> `ARC-26`, `ARC-40`, `ARC-123`, `ARC-128`, `ARC-341`, `ARC-378`, QPL-11, TC-8.
>
> **Problem.** No System can retire or create an entity mid-run; `World::destroy_entity` mutated outside the pipeline,
> deleted other owners' edges without facts and could not be replayed. Death and birth are required for simulation
> worlds (operator 2026-12-06) and must be absent from worlds that do not opt in.
>
> **Options.** (a) lifecycle marks declared by a System — adopted; (b) a lifecycle System Pack every owner depends on —
> rejected (mandatory hub, same kernel change); (c) an inactive state only — rejected (no entry; a filter in every
> query); (d) host-side destruction — rejected (domain decision in the host, unjournaled).
>
> **Choice.** A System declaring `retiring(T)` retires in a pipeline call and marks one of that call's facts; the
> transition (`Retired`, renamed from `Destroyed`) applies when that fact is recorded; Systems declaring
> `observing_lifecycle(T)` are called in the same instant; relation types declare `on_retire: Dissolve | Keep`; owners
> clean their own state; the kernel removes nothing. A composition in which some enabled System has no stance on a
> retirable type, or a non-observer owns a `Dissolve` relation over it, is refused before the world runs. Stances other
> than observing are code properties, never persisted. A surviving edge or a stale stance at runtime is a halting
> backstop fault: journaled, then every later input is refused until the operator forks the save before that revision. A non-`Active` actor's
> intent is `Rejected(ActorNotActive)`. Marks are not projected to clients. Entry uses the same mechanism
> (`entering(T)`, `Entered` marks; shape fixed now, built in A1-c) and covers Items and Organizations.
>
> **Persistence and versioning (option iii, subject to Q-A1-9).** A System's lifecycle-only declarations
> (`observing_lifecycle`, `emitting_on_lifecycle`, `subscribing_on_lifecycle`, stance, `lifecycle_version`) are
> persisted and compared only when the composition contains a retirer; lifecycle-only types are emitted only from the
> lifecycle hook. Lifecycle changes bump `lifecycle_version` once any retirer pack has shipped; plain declaration
> changes bump `SystemVersion`. Adding a retirer to an existing world is a composition change (a new world).
>
> **Consequences.** Worlds without a retirer are byte-identical after A1-a. When a pack becomes an observer (A1-b),
> under (iii) nothing persisted changes in a world without a retirer, and every existing save resumes; under (ii) its
> persisted declaration changes, existing saves are refused once as drift and baselines re-record
> (`a1-person-entry-exit.md` §9, Q-A1-9). `World::destroy_entity`
> is removed. Packs gain a
> stance and handlers in A1-b; a world may install `mortality` exactly when the static check accepts its composition.

## 10. Open questions (A1-a)

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-A1a-1 | Typed reason for a retired actor: a new closed `Rejection::ActorNotActive` (SDK literal added here) rather than `Rejection::System{code}`? | **New variant**: it is the kernel's reason, not a System's; adding a literal changes nothing for existing worlds. |
| Q-A1a-2 | Run the static check at genesis, restore, first `run_at` and enable/disable (not per `install`, which is incremental)? | **Yes.** |
| Q-A1a-3 | Per fact: subscribers first, then lifecycle observers (L-4)? | **Yes**: a System reacting to `died` and observing retirement sees its own reaction first, deterministically. |
| Q-A1a-4 | Ship `LifecycleMark::Entered` in contracts now, unproduced until A1-c? | **Yes**: the shape is the frozen part; a test pins its serialization. |
| Q-A1a-5 | Non-observing stances (`Unaffected`, `Retains`) are one per System, not per type, and are never persisted? | **Yes**: per-type observation is where precision is needed; "unaffected" is a whole-System statement. |
| Q-A1a-6 | Pack tests build retired records by snapshot restore instead of a test-only kernel API? | **Yes**: no back door into lifecycle survives in the kernel. |
| Q-A1a-7 | Refuse retire marks at genesis (no authored dead ancestors in A1-a)? | **Yes**; deceased ancestors for kinship are a family-pack question with entry (A1-c). |
| Q-A1a-10 | Under (iii), `observing_lifecycle` moves into the conditional `LifecycleDeclaration` while `retiring` stays plain (a retirer is its own pack)? | **Yes**: `retiring` defines lifecycle activity, so it must be visible in every composition that has it. |
| Q-A1a-9 | Halting is a kernel `World` state (re-derived by replay, never persisted) that persistence honours without journaling refused inputs? | **Yes** (B1): it holds for persisted and unpersisted hosts alike. |
| Q-A1a-8 | Put the C4 world in `tests/acceptance` (subprocess kill/resume via `persistence/tests/support`) rather than extending IC-1's `kill_and_resume.rs`? | **Yes**: IC-1 stays as is; the new scenario is self-contained. |
