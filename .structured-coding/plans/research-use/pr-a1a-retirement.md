# PR A1-a — Kernel and contracts for retiring an entity mid-run (entry mark's shape fixed)

**Lifecycle:** `DRAFT` (2026-12-06). Not frozen. Implementation needs the operator's `DESIGN FROZEN` on this document.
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
depiction — A1-d. No change to genesis, persistence formats or journal kinds.

## 2. Audit (what the commits touch)

| Path | Today | Change |
| --- | --- | --- |
| `contracts/src/entity.rs:124–158` | `LifecycleState { Active, Dormant, Destroyed }` | rename `Destroyed` → `Retired`, `serde(alias = "destroyed")` |
| `contracts/src/event.rs:383–394, 510–540` | `EventEnvelope` and `EventEnvelopeFields` (deser via `try_from`) | `lifecycle: Vec<LifecycleMark>` in both, `serde(default, skip_serializing_if = "Vec::is_empty")` |
| `contracts/src/relation.rs:122–130` | `RelationTypeDeclaration` (6 fields) | `on_retire: RetirePolicy`, `serde(default, skip_serializing_if = "RetirePolicy::is_dissolve")` |
| `contracts/src/action.rs:215–244` | closed `Rejection` | `ActorNotActive` variant (`"actor_not_active"`) |
| `kernel/src/system.rs:103–245` | `SystemDeclaration` builders | `retiring`, `observing_lifecycle`, `unaffected_by_retirement`; each field skipped when empty/false |
| `kernel/src/system.rs:276–335, 495–700` | `Emission`; `System`/`DynSystem` | `Emission::retiring`; `System::lifecycle` (default: no facts) |
| `kernel/src/view.rs:242–480` | `WorldView` | `retire(entity) -> Result<Retirement, KernelError>`; `relate` guard |
| `kernel/src/dispatch.rs` (749 lines) | `call`, `record`, `reduce`, `dispatch` | call-scoped pending retirements; mark check in `record`; observers in `reduce`; actor guard in `dispatch`; logic in a new `kernel/src/lifecycle.rs` so `dispatch.rs` does not grow past ~800 |
| `kernel/src/world.rs:288–297, 440–520, 572–610` | `run_at`, `restore`, `enable/disable`, `destroy_entity` | composition check at genesis/restore/first `run_at`/enable/disable; restore refuses a surviving `Dissolve` edge; **`destroy_entity` removed** |
| `kernel/src/relations.rs:205–235` | `remove_edges_of_destroyed_entity` | removed |
| `kernel/src/error.rs` | `KernelError` | new variants (§3.5) |
| `server/src/protocol/fact.rs:120–135` | `wire_fact` serializes the whole envelope | drop `lifecycle` from the projection (M3) |
| `sdk/python/src/mineworld_sdk/wire/contract.py:122–131` | `Rejection` literals | add `"actor_not_active"` |
| `Destroyed` readers: `systems/economy/src/{money,offer,proposal,system}.rs`, `systems/bodies/src/{shove,genesis}.rs`, `systems/presence/src/{resolve,event}.rs`, `systems/conversation/src/system.rs` | read `!= Destroyed` / `== Active` | mechanical rename only |
| `destroy_entity` test callers: `kernel/tests/{world,two_systems}.rs`, `systems/presence/tests/presence.rs`, `systems/conversation/tests/conversation_and_presence.rs`, `tests/acceptance/tests/arrival_resolvers.rs` | host-side destroy | kernel tests: a test retirer through the pipeline; pack tests: a retired record built by `WorldSnapshot` restore (§6 F-9) |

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
  + unaffected_by_retirement()         a stance: holds no per-entity state any retirement must change
  all three serialized only when non-empty/true (InstalledSystemRecord bytes unchanged for every existing System)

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
  (i) every enabled System declares `observing_lifecycle(S)` with `T ∈ S`, or `unaffected_by_retirement()`, or is
  itself the retirer of `T` *and* observes `T`; (ii) no System declares both observing and unaffected;
  (iii) every relation type with `on_retire = Dissolve` whose `from_types` or `to_types` contains `T` is owned by a
  System observing `T`. Refusals name the System, the type and the relation type.
- **L-6 (runtime backstop).** After each dispatch or fired instant has fully reduced, no `Dissolve` edge touches an
  entity retired in that pass; else `EdgeSurvivedRetirement{relation_type, owner, entity}` (journaled `Fault`).
  `restore` refuses the same state (`PersistedEdgeSurvivedRetirement`).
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

### 3.5 New `KernelError` variants

`RetireNotDeclared`, `UnmarkedLifecycleChange`, `LifecycleMarkWithoutRetirement`, `LifecycleMarkAtGenesis`,
`LifecycleMarkDeferred`, `RetirementStanceMissing{retiring, system, entity_type}`,
`RetirementStanceContradictory{system}`, `DissolveEdgeOwnerNotObserving{relation_type, owner, entity_type}`,
`EdgeSurvivedRetirement{relation_type, owner, entity}`, `PersistedEdgeSurvivedRetirement{relation_type, entity}`,
`RelateToRetired{relation_type, entity}`. Removed: `EntityNotDestroyed`.

## 4. Commit plan

### C0 — docs: ARC-381 and the specifications it amends
- **Goal:** the record and spec text exist before the code (CLAUDE.md §2.2).
- **Scope:** `docs/decisions/ARC-381.md`, `docs/decisions/INDEX.md`, `docs/CORE_CONCEPTS.md` §3 (lifecycle:
  `active, dormant, retired`; retirement via the pipeline), `docs/MODULE_SPEC.md` (declaration builders, stance rule),
  `server/PROTOCOL.md` §5.4 (`actor_not_active`).
- [ ] write ARC-381 (§9) and the index row (recheck that `ARC-380` is GOV-a's and 381 still free)
- [ ] amend the three specs; no Chinese mirror introduces anything
- **Validation:** `scripts/` markdown link check if present; reviewer reads against §3. **Acceptance:** every rule of
  §3 is stated in a spec, not only here.

### C1 — contracts: retired state, marks, `on_retire`, `ActorNotActive`; wire stays unchanged
- **Scope:** §3.1; `server/src/protocol/fact.rs` (`wire_fact` drops `lifecycle`); SDK literal; mechanical rename in
  the four packs; `contracts/tests/entity.rs`, `contracts/tests/compile_fail/entity_lifecycle_cannot_be_assigned.rs`.
- [ ] rename + alias; [ ] `LifecycleMark`; [ ] envelope + fields + accessor + builder + repeat refusal
- [ ] `RetirePolicy` + builder; [ ] `Rejection::ActorNotActive`; [ ] `wire_fact` strip; [ ] SDK literal
- **Validation:** an existing envelope serializes byte-identically; JSON without `lifecycle` deserializes; a marked
  envelope round-trips; `"destroyed"` deserializes to `Retired`; a relation declaration without `on_retire` round-trips
  byte-identically; `wire_fact` of a marked and an unmarked envelope are equal; SDK parses
  `{"rejected":"actor_not_active"}`; `persistence/tests/fixtures/format-{2,3}` and `tools/cli/tests/fixtures/*` load.
- **Acceptance:** `cargo test -p mineworld-contracts -p mineworld-server`, SDK `pytest` wire tests pass; no fixture
  file changes.

### C2 — kernel: declarations and the static composition check
- **Scope:** `system.rs` builders; new `kernel/src/lifecycle.rs` (`check_lifecycle_composition`); `world.rs` call
  sites (genesis path in `dispatch.rs:371`, `restore`, `run_at`, `enable`, `disable`); `error.rs`.
- [ ] builders + skip-serialization; [ ] check (i)–(iii); [ ] call sites; [ ] errors
- **Validation (kernel/tests/lifecycle_composition.rs):** a retirer with an observer and an unaffected System
  assembles; a System with no stance is refused naming it; observing+unaffected refused; a `Dissolve` relation owned by
  a non-observer refused; a `Keep` relation owned by a non-observer accepted when the owner is unaffected; disabling an
  observer after genesis refused; a world with no retirer and Systems with no stance assembles (inert);
  `InstalledSystemRecord` bytes of a System without the new builders are unchanged.
- **Acceptance:** each refusal names system/type/relation as §3.5; `cargo test -p mineworld-kernel`.

### C3 — kernel: retire, marks, observers, guards, backstop; `destroy_entity` removed
- **Scope:** `view.rs` (`retire`, `relate` guard), `system.rs` (`Emission::retiring`, `System::lifecycle`,
  `DynSystem`), `dispatch.rs` (`call` collects pending; `record` checks L-2/L-10 and applies L-3; `reduce` runs L-4;
  `dispatch` L-8; backstop L-6 after reduce and after `fire_instant`), `advance.rs`, `world.rs`
  (`destroy_entity` removed; restore L-6), `relations.rs` (remove `remove_edges_of_destroyed_entity`); test migration.
- [ ] pending set per call; [ ] `Retirement` result; [ ] mark check + application; [ ] observer calls
- [ ] actor guard; [ ] relate guard; [ ] backstop + restore check; [ ] genesis/deferral refusals
- [ ] migrate `kernel/tests/{world,two_systems}.rs` to a test retirer; pack tests build the retired record via
  snapshot restore
- **Validation (kernel/tests/retirement.rs):** retire in `resolve`, `react`, `wake`, `interrupt`, `lifecycle`;
  subscribers and observers see `Retired` (L-3); order of calls is subscribers then observers (L-4); two observers
  retiring one Organization: the second gets `AlreadyRetired`, no error; unmarked retire → error; mark without retire →
  error; undeclared type → `RetireNotDeclared`; a retired actor → `Rejected(ActorNotActive)` and no fact; a `Dormant`
  actor likewise; an unprovided action by a retired actor → `Unavailable`; relate `Dissolve` to retired refused, `Keep`
  allowed; an observer that leaves its `Dissolve` edge → `EdgeSurvivedRetirement`; a deferral carrying a mark refused;
  restore of a snapshot with a surviving `Dissolve` edge refused.
- **Acceptance:** `cargo test -p mineworld-kernel` and the migrated pack/acceptance tests; no `destroy_entity` in tree.

### C4 — acceptance: the tiny retirement world, replayed and resumed; byte-identity
- **Scope:** `tests/acceptance/tests/retirement_world.rs` (or `persistence/tests/retirement_resume.rs`, reusing
  `persistence/tests/support`). The world: three Persons, one Place; test Systems `reaper` (`retiring({Person})`,
  observes Person; an action `reap` and a scheduled `reap-at`), `ties` (owns a `Dissolve` relation `tied-to` over
  Persons, a per-Person component and a Process with Person participants; observes Person; on retire: unrelate, end
  process, fact `untied`), `lamp` (unaffected).
- [ ] world + scripts; [ ] kill-and-resume around the retiring revision (control / victim / survivor, as IC-1)
- [ ] `verify` from genesis; [ ] fact-log-only reconstruction of who is retired
- **Validation:** survivor's facts, journal and snapshots byte-equal the control's; `verify` passes; the retired
  Person's old facts still resolve; `reap` again → `AlreadyRetired` path emits a refusal fact of `reaper`'s own; intent
  by the retired → `actor_not_active` on the wire through `server` `wire` result frame test.
- **AC-A1-1 (byte identity, no client change):** the full suite runs (a kernel change has undecidable reach,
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

## 6. Failure and edge cases

F-1 retire inside `validate`: impossible (read-only type). F-2 call returns `Err` after `retire`: journaled fault, no
mark, registry unchanged (pending discarded). F-3 two retires of one entity in one call: second `AlreadyRetired`.
F-4 retire of `Dormant`: allowed (`from: Dormant`). F-5 retire of an entity type not declared: error, not a
rejection (system bug). F-6 observer retires another entity: allowed, its own declaration applies, next generation.
F-7 cascade loop through retire/observe: bounded by the depth limit. F-8 a Process whose participants include the
retired: its owner's duty (L-7); the static check guarantees the owner has a stance. F-9 pack tests needing a retired
record: build it in a `WorldSnapshot` (public shapes) and `restore`; no test-only kernel door. F-10 an old save
containing `"destroyed"`: none can exist (no production path), alias covers test fixtures.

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
> retirable type, or a non-observer owns a `Dissolve` relation over it, is refused before the world runs; a surviving
> edge at runtime is a backstop fault, recovered by forking the save before that revision. A non-`Active` actor's
> intent is `Rejected(ActorNotActive)`. Marks are not projected to clients. Entry uses the same mechanism
> (`entering(T)`, `Entered` marks; shape fixed now, built in A1-c) and covers Items and Organizations.
>
> **Consequences.** Worlds without a retirer are byte-identical. `World::destroy_entity` is removed. Packs gain a
> stance and handlers in A1-b; a world may install `mortality` exactly when the static check accepts its composition.

## 10. Open questions (A1-a)

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-A1a-1 | Typed reason for a retired actor: a new closed `Rejection::ActorNotActive` (SDK literal added here) rather than `Rejection::System{code}`? | **New variant**: it is the kernel's reason, not a System's; adding a literal changes nothing for existing worlds. |
| Q-A1a-2 | Run the static check at genesis, restore, first `run_at` and enable/disable (not per `install`, which is incremental)? | **Yes.** |
| Q-A1a-3 | Per fact: subscribers first, then lifecycle observers (L-4)? | **Yes**: a System reacting to `died` and observing retirement sees its own reaction first, deterministically. |
| Q-A1a-4 | Ship `LifecycleMark::Entered` in contracts now, unproduced until A1-c? | **Yes**: the shape is the frozen part; a test pins its serialization. |
| Q-A1a-5 | `unaffected_by_retirement()` is one global stance per System, not per type? | **Yes**: per-type observation is where precision is needed; "unaffected" is a whole-System statement. |
| Q-A1a-6 | Pack tests build retired records by snapshot restore instead of a test-only kernel API? | **Yes**: no back door into lifecycle survives in the kernel. |
| Q-A1a-7 | Refuse retire marks at genesis (no authored dead ancestors in A1-a)? | **Yes**; deceased ancestors for kinship are a family-pack question with entry (A1-c). |
| Q-A1a-8 | Put the C4 world in `tests/acceptance` (subprocess kill/resume via `persistence/tests/support`) rather than extending IC-1's `kill_and_resume.rs`? | **Yes**: IC-1 stays as is; the new scenario is self-contained. |
