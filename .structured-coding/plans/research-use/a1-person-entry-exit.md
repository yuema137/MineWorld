# A-1 — Persons entering and leaving a world mid-run: architecture review and recommended design

**Lifecycle:** `DRAFT` (2026-12-06). Not frozen. **This changes the kernel and its public contracts**
(`mineworld-contracts` `EventEnvelope`, `LifecycleState` semantics, `SystemDeclaration`, `RelationTypeDeclaration`;
`mineworld-kernel` dispatch and `WorldView`). No code may be written until the operator approves it, a decision
record is accepted, and a PR design carries a `DESIGN FROZEN` header (CLAUDE.md §2.2, §3.1).

**Origin.** Gap A-1 (`overall.md` on `docs/plan-research-use`, §5 and gap table), TC-8 (`theory-coverage.md`, rows
55, 69–73), Q-23 of `social-framework.md` (approved "after GOV-a"). Pulled forward by the operator rulings below.
**Base:** `origin/main` at `b2d2323f1`. Every code claim below was checked at that revision.

## 0. Operator rulings recorded here (2026-12-06, translated by the coordinator)

| # | Ruling | Consequence in this design |
| --- | --- | --- |
| R-1 | "Of course there must be death; otherwise the simulation is unrealistic." | Exit is required; it unblocks the health/affect plan (`docs/plan-health-mood`). |
| R-2 | "And people must also be able to have children." | Birth is in scope. Entry and exit are designed **once**, as one capability; PRs are staged exit first (§8). |
| R-3 | "Population control goes through fertility policy, and the childbearing age can be given as a range." | Requirements on the future family pack (§6.3); nothing in the kernel. |
| R-4 | "These are all social-simulation requirements; the game doesn't necessarily need them. The game can have no death and no birth." | Opt-in per world by composition; the capability is inert unless a pack uses it; worlds that do not opt in are byte-identical (AC-A1-1). Follows `ARC-378` (shared skeleton, mechanisms chosen per world). |

---

## 1. Audit: the entity lifecycle today

### 1.1 What exists

- `LifecycleState { Active, Dormant, Destroyed }` (`contracts/src/entity.rs:124`). Transitions: Active↔Dormant,
  Active→Destroyed, Dormant→Destroyed; `Destroyed` is terminal; self-transitions refused. Serialized `snake_case`.
- `EntityRegistry` (`kernel/src/entities.rs`): a monotonic `next_id` counter starting at 1, never reused; records
  are never removed; `transition` is the only lifecycle writer. The snapshot persists `next_id` and every record,
  destroyed ones included, and refuses a counter that would reuse an id. **So a tombstone already exists**: a
  `Destroyed` record keeps id, key, type, tags and metadata, and every `EventId` that names it stays resolvable.
- `World::create_entity` / `create_authored_entity` (`kernel/src/world.rs:572, 581`) and `World::destroy_entity`
  (`:602`) take `&mut World`. `destroy_entity` transitions to `Destroyed`, then
  `RelationStore::remove_edges_of_destroyed_entity` (`relations.rs:217`) deletes every touching edge **without any
  fact** and returns the edges to the caller. Components are deliberately left (they are owners' state).
- `WorldView` (what a System holds) exposes component writes, `relate`/`unrelate`, `defer`, process control and
  interrupts. **No entity creation or lifecycle change is reachable from a System** (`kernel/src/view.rs`).

### 1.2 Corrections to the gap list's claims

- The only **production** caller of entity creation is World Pack assembly (`worldpack/src/load.rs:259–288`,
  `create_authored_entity`, before genesis). `server/src/runtime/advance/town.rs` is `#[cfg(test)]`
  (`server/src/runtime/advance.rs:369–371`); the other `create_entity` callers are tests or `#[cfg(test)]` modules.
- `destroy_entity` has **no production caller**; its one caller is `tests/acceptance/tests/arrival_resolvers.rs:196`.

### 1.3 What "destroyed" does not do (findings)

| # | Finding | Evidence |
| --- | --- | --- |
| F-1 | Destruction is not in the pipeline: no fact, no causation. A host calling it mid-run is an un-journaled mutation; persistence replays `WorldInput::{Genesis, Dispatch, Advance}` only, so a resumed or verified world would not reproduce it (INV-11, INV-15). | `persistence/src/input.rs:46`; `persistence/src/lib.rs` header |
| F-2 | The kernel deletes edges that belong to `knows` (relationships), `present-in` (presence) and `employed-by` (employment) without their owners' facts; owners' components (e.g. `Presence`, `Acquaintances`, `Employment`) then disagree with the edge store. | `relations.rs:205–235`; owners in `systems/*/src/system.rs` |
| F-3 | Deleting **every** edge contradicts kinship: TC-8 row 73 says `parent-of` is "formed at birth, never dissolved". | `theory-coverage.md` row 73 |
| F-4 | Dispatch does not check the actor's lifecycle: a `Destroyed` Person's intent is routed and validated like anyone's. | no lifecycle read in `kernel/src/dispatch.rs` |
| F-5 | `WorldView::relate` checks only that both ends exist (`require`), so a new edge to a `Destroyed` entity is accepted; component `insert` does not check the entity at all at runtime (restore does). | `view.rs:305–317`; `components.rs:136–148` |
| F-6 | A `Deferral` fires as its emitter's fact without consulting the emitter, and an emitter cannot cancel one. A deferred fact about a Person who has since left will still be recorded. | `system.rs:392–420`; `schedule.rs` (no cancel) |
| F-7 | `Dormant` is defined and tested but no code produces it, and no store or dispatch path treats it differently from `Active`. | grep of `LifecycleState` (contracts tests only) |
| F-8 | Only `economy` (`money.rs:26`, `offer.rs:18`, `proposal.rs:331`, `system.rs:324, 539`) and `bodies` (`shove.rs:44`, `genesis.rs`) read `lifecycle() != Destroyed`. Every other pack assumes every Person is alive forever. | grep |

### 1.4 What the newcomers path (ARC-123, ARC-128, S30-j) shows

Newcomers are **not** kernel entry. They are Persons created at assembly and `Active` from the start; only their
`attributes` facts are deferred (`newcomers: { later: [...] }`). Admission is the **checked-owner request pattern**: a
creator System declares `uses: { admits: true }`, records its own cause fact, and `attributes` reacts with
`newcomer-admitted`, `traits-stated` and `attributes-handed`, all in one journal revision; replay re-executes the
admission and compares bytes. ARC-128 states explicitly that it "does not grant Systems runtime entity creation" and
defers that to QPL-11 (`step-18-physics-list.md` §G-PL-9, the same kernel question for items: shards, crafting).

What it proves and what we reuse: (i) a deterministic sampler keyed by `(seed, salt, attribute, person key)` that
never mixes in an `EventId`; (ii) the owner-rechecks-a-request pattern; (iii) "deferred" Persons coexisting with every
other pack. What it does not give: a Person whose number was not fixed at genesis, and any exit.

### 1.5 Server, cognition and clients

- **Seats** (`server/src/seats.rs`, `host.rs:191`): `SeatRoster` is a fixed `BTreeSet<EntityKey>` given at host
  construction; bindings (`free/hosted/connected/held`) are host state, never journaled (`ARC-40`). There is no
  roster change after start and no `ClosingReason` for "your Person is gone" (`protocol/connection.rs:76`).
- **Headless run** refuses a pack with `stride` or more seats (`ARC-341`), so the hard seat bound is `stride − 1`.
- **Memory home** (`cognition/lm-controller/.../memory/home/home.py`): one SQLite file per instance, sections per
  seat key, rebuilt deterministically from the perceived stream.
- **Clients**: the observation delta already carries `entities.upsert` and `entities.remove`
  (`clients/2d/mineworld/delta.gd`, `PROTOCOL.md` §5.3); perceived entities are derived from presence's `present-in`
  edges (`systems/presence/src/observe.rs`). A Person leaving or appearing in view **is already a normal event** for a
  client (walking out of a Place, a newcomer arriving).

---

## 2. Requirements for the capability

- **RQ-1 Replay**: entry and exit happen inside `resolve`/`react`/`wake`, so journal re-execution reproduces them.
- **RQ-2 History**: the fact log alone says who entered and left, when and why (INV-11); records are never removed.
- **RQ-3 Restart**: a transition lands in the same revision as its causing fact; snapshots carry it.
- **RQ-4 Facts, not deletion**: other Systems learn through the pipeline and clean up state they own (INV-7).
- **RQ-5 Permission**: only a System that declared the right may enter or retire an entity type; data cannot grant it.
- **RQ-6 Kernel ignorance**: the kernel knows lifecycle (already its vocabulary), never death, birth or migration.
- **RQ-7 Opt-in, inert, byte-identical** (R-4).
- **RQ-8 One design for entry and exit**, also serving Items/Organizations (QPL-11 shards, households).

## 3. Options

| | (a) Lifecycle effects declared in the manifest | (b) A `lifecycle` System Pack others request | (c) No destruction: an "inactive" state only |
| --- | --- | --- | --- |
| Shape | `SystemDeclaration` gains `entering(types)` / `retiring(types)`; `WorldView` gains allocate/retire; the causing fact carries a kernel-neutral lifecycle mark; observers get a kernel-delivered lifecycle call. | A pack owns `entity-entered`/`entity-retired` vocabulary and the only kernel right; mortality, family, migration request it by events; cleanup packs subscribe to it. | Reuse `Dormant` (or a new `Inactive`) for leaving; dispatch and perception skip it; never `Destroyed`. Entry still unsolved. |
| Kernel change | Small: one declaration pair, two view calls, an optional envelope field, one hook, two checks. | The same kernel right (a) needs, plus a pack; the kernel change does not shrink. | Small for exit; **none for entry**, so entry still needs (a). |
| Non-negotiables | Ownership kept: each owner cleans its own state (INV-7); kernel neutral (INV-12); traceable (INV-15). | Kernel neutral, but every cleanup pack (economy, presence, …) must **depend on** the lifecycle pack to subscribe (`ARC-26`), so a world without births/deaths must still install it. | Kernel neutral; but "inactive forever" and "absent for a while" become one state, and a dead Person's edges/components remain live state with no terminal fact. |
| Change amplification | New mortality/migration/family pack: one declaration + its own facts. Existing packs: one lifecycle handler each, once. | Every new cause needs a request event in the lifecycle pack's vocabulary or a generic request; two hops per exit. | Every consumer must learn to filter inactive entities in every query (amplification across all packs, forever). |
| Opt-in / byte-identical | Yes: no declaration → no mark, no hook call, no check fires. | Weaker: the lifecycle pack becomes an always-installed dependency of other packs. | Yes for exit. |
| 3D embodiment gate | Yes: an entity appearing/leaving reaches clients as observation upsert/remove; depiction is per-world. | Same. | Same. |
| 2D/3D parity gate | Yes: rules on the server; clients only observe. | Same. | Same. |
| Verdict | **Recommended.** | Rejected: same kernel change plus a mandatory dependency hub (§30 symptom "one module the default place for new logic"). | Rejected as the whole answer; kept as a separate, later use of `Dormant` (absence/emigration with return, Q-A1-4). |

A fourth option, **(d) host-side lifecycle** (the host calls `World::destroy_entity` and journals a new `WorldInput`),
is rejected: it moves a domain decision (who dies) into the host, violates "controllers and hosts only submit intents",
and gives no causing fact to subscribe to.

## 4. Recommendation (option a, "lifecycle marks")

1. **Retire, never delete.** Exit is the existing terminal `Destroyed` state (spoken of as *retired*), reached only
   through the pipeline. The record, id, key and every historical reference stay forever. (Rename: Q-A1-2.)
2. **Enter allocates in the pipeline.** A declared System allocates an entity during `resolve`, `react` or `wake`; the
   registry counter makes the id deterministic; the System then writes its own components in the same call.
3. **The fact carries the mark.** Every allocation or retirement in a call must be named by exactly one emission of
   that call (`Emission::entering(id)` / `Emission::retiring(id)`). The recorded `EventEnvelope` carries an optional
   `lifecycle: Vec<LifecycleMark>`; omitted when empty, so existing bytes do not move.
4. **The cause is domain, the mark is neutral.** `health` emits *its* `died` fact with a retire mark; `family` emits
   *its* `born` fact with an enter mark; a migration pack *its* `emigrated`. The kernel sees only the mark.
5. **Owners learn from a kernel-delivered lifecycle call**, not from the causing pack's vocabulary: a System that
   declared `observing_lifecycle(types)` receives `lifecycle(world, change)` for each mark, in registration order, in
   the same generation as the causing fact's subscribers, with causation `Event(<causing fact>)`. So economy never
   depends on health, and a migration pack added later needs no edit anywhere else.
6. **Edges declare their fate.** `RelationTypeDeclaration` gains `on_retire: Dissolve | Keep` (default `Dissolve`).
   `parent-of` is `Keep`; `present-in`, `employed-by`, `knows` are `Dissolve` (owners may choose otherwise). The kernel
   no longer deletes edges; the **owner** unrelates in its lifecycle call, and the kernel refuses, at the end of the
   instant, any `Dissolve` edge still touching a retired entity (a missed cleanup is a named system bug, not a leak).
7. **Two neutral guards**: dispatch refuses an intent whose actor is not `Active` (rejection `actor-not-active`), and
   `relate` refuses a `Dissolve` edge to a retired entity (a posthumous `parent-of` stays possible).
8. **Permission**: `entering`/`retiring` are code declarations of a System (checked at install, like `owning`); World
   or Entity Pack data cannot grant them (as ARC-128's `admits`). Several Systems may retire Persons (death,
   emigration); a retire of a non-`Active`/`Dormant` entity is a `KernelError` (the System must read lifecycle first).
9. **Inert by default**: no System declares the rights in any shipped world today, so no mark, hook or check fires.

## 5. Kernel contract sketch (types and invariants, not code)

```text
contracts
  LifecycleMark            Entered { entity, key, entity_type, tags } | Retired { entity, from: LifecycleState }
  EventEnvelope.lifecycle  Vec<LifecycleMark>, serde default, skipped when empty            (AC-A1-1)
  LifecycleChange          { entity, entity_type, from, to, fact: EventId }  — what an observer is handed
  RelationTypeDeclaration  + on_retire: RetirePolicy { Dissolve (default) | Keep }, skipped when default
  Rejection code           "actor-not-active"
kernel
  SystemDeclaration        + entering(EntityTypeSet) + retiring(EntityTypeSet) + observing_lifecycle(EntityTypeSet)
                           (serialized only when non-empty, so InstalledSystemRecord bytes do not move)
  WorldView                + enter(key: EntityKey, type, tags) -> EntityId     only if declared entering(type)
                           + retire(entity) -> ()                               only if declared retiring(type)
  Emission                 + entering(EntityId) + retiring(EntityId)
  System                   + fn lifecycle(&self, world, change: &LifecycleChange) -> Result<Vec<Emission>> (default: none)
  World::destroy_entity    removed (no production caller); tests move to the pipeline
```

Invariants:

- **L-1** Ids come from the one registry counter, in pipeline order; never reused; never random.
- **L-2** A call that enters or retires returns ≥1 emission, and every allocated/retired id is marked on exactly one
  of its emissions; otherwise `KernelError::UnmarkedLifecycleChange` (system bug, world stops).
- **L-3** The transition is applied when the marked fact is recorded, before any subscriber or observer runs, so all
  of them read the new state; entry is applied at allocation (the entering System must write its components).
- **L-4** Entered keys are unique (existing `EntityKeyAlreadyUsed`) and supplied by the entering System, derived from
  deterministic state (Q-A1-3); the kernel never invents a key.
- **L-5** At the end of each instant's cascade, no `Dissolve` edge touches a `Destroyed` entity
  (`KernelError::EdgeSurvivedRetirement { relation_type, owner }`); restore checks the same.
- **L-6** Dispatch refuses an actor that is not `Active`; validation of other packs is unchanged.
- **L-7** The kernel never removes a component, ends a process or cancels a deferral of another System.
- **L-8** Lifecycle observers run in registration order; their facts are caused by the marked fact; the cascade depth
  limit (16) applies unchanged.

## 6. Entry (birth, immigration) and life stages

### 6.1 Entry mechanics

- **Identity**: `WorldView::enter` allocates `next_id` (deterministic under replay and resume, because the counter is
  in the snapshot and the call order is the journal's). "Seeded ids" are unnecessary: ids are ordinal, not random.
- **Key**: supplied by the entering pack from deterministic data (e.g. `<mother-key>.child-<n>`, or
  `<pack>-<ordinal>`); it is the key the sampler and the seat roster use.
- **Authored state**: the entering pack writes only its own components. Attributes are `attributes`' state: it answers
  the lifecycle call for an `Entered` Person by sampling (ARC-128's integer sampler, keyed by seed, salt, attribute and
  the new key) or **inheriting** from parents named in the causing fact — an extension of ARC-128 (new decision
  record). Persona, appearance (`Look`), naming and bodies answer the same way, each from its own data.
- **Kinship in the same fact**: the `born` fact's owner relates `parent-of` (declared `Keep`) in the same call, so
  kinship and entry share one revision.
- **Game-stack consequence (flagged, not designed)**: a 3D client needs a depiction for a Person that did not exist at
  build time. Only worlds that opt into births must supply one (appearance pack data + client fallback). See §7.

### 6.2 Life stages: kernel versus packs

The kernel needs **nothing** for stages. Age or life stage is a pack-owned attribute (e.g. `attributes` birth instant
plus a derived `stage`, or a `demography` component). Packs gate on it in `validate` (a newborn cannot `work`, `walk`
or hold a job); the Interaction List selects entries by stage (the `while:` grammar of Q-17); controllers are chosen
per stage by the world (a newborn has no controller or a rule controller). Dependency on a carer is a Commitment
(`social-framework.md`), owned by the family pack. Seats: a Person below a stage is not seatable — a host roster rule
(§7), not a kernel rule.

### 6.3 Requirements from the future `demography`/`family` pack (not designed here)

The pack (pregnancy as a Process, birth, households as Organizations, inheritance rules) needs from the kernel exactly:
`entering({Person, Organization})`, `retiring({Organization})` (a household dissolves), `observing_lifecycle(Person)`,
`parent-of` with `Keep`, deterministic keys, and attributes inheritance (ARC-128 extension). Per R-3:

- Birth is governed by **pack data**: a fertility policy (who may have children, how many, spacing, probability or
  intent) and a childbearing-age **range**, as Interaction List parameters of the owning pack, overridable per world.
- These are exactly what a **Provision** changes (GOV-a, `pr-gov-a-provisions.md`, frozen): an in-world vote enacts a
  declared Provision and the owner applies a pre-declared parameter entry — the same mechanism as the lateness-fine
  vote. "Fertility policy" is therefore an institution's rule. Nothing in this kernel design touches Interaction Lists
  or Provisions, so nothing blocks it.
- Population bounds are the pack's rule, not a kernel limit. Hard technical limits a world should declare: the
  headless seat bound `stride − 1` (`ARC-341`) if newborns are seatable; memory-home growth per seat; registry and
  component growth (records are never removed, so a long run grows monotonically — a performance budget, Q-A1-6).

## 7. Per-pack and host obligations when a Person leaves (and enters)

"Today" = does it already tolerate it? Most do not (F-8). Obligations are each owner's lifecycle handler.

| Owner | State it owns (from code) | On retire | On enter | Today |
| --- | --- | --- | --- | --- |
| presence | `Presence`, `present-in` | remove `Presence`, unrelate `present-in`, fact `left-world` (Place-visible) — drives client `remove` | place the newborn (with carer) | no |
| bodies | `BodyShape`, loose objects | remove body; release occupied space | body from data | partly (`shove` skips Destroyed) |
| posture | `Posture`, `SitPoints` | free the sit point | default posture | no |
| movement | `Walking` | stop walking | — | no |
| sleep | `Asleep`, `SleepProcess` | end the process | stage-gated | no |
| needs | `Needs`, `Nourishment` | stop decay (keep values as last state) | initial needs | no |
| schedule | `Agenda`, `Routine`, `RoutineProcess` | end routine process, clear agenda | stage-gated routine | no |
| employment | `Employment`, `employed-by`, `ShiftProcess` | end shift, unrelate, fact `employment-ended { reason: retired }`; vacancy follows | none (stage) | no |
| economy | `Wallet`, `Wealth`, `Proposals`, `Asks`, `Shop*` | freeze the wallet as the **estate** (no new proposals); withdraw open asks/proposals; settlement is inheritance (later) | empty wallet | partly (refuses Destroyed parties) |
| inventory / item-transfer | `Holdings`, `OpenedUnits` | holdings become estate, frozen; transfers to/from refused | empty | no |
| relationships | `Acquaintances`, `knows` | unrelate `knows` (live tie); keep acquaintance record for memory; counterparts get a fact | — | no |
| conversation | `ConversationHistory` | end open conversations with the Person | — | no |
| group-activity | `Invitations`, `Participation`, `GroupActivity` | withdraw invitations; leave the activity (process participants) | — | no |
| notices | `Subscriptions` | drop subscriptions | — | no |
| attributes | `Traits`, newcomer arrived set | keep traits (history, cohorts) | sample/inherit (ARC-128 ext.) | n/a |
| persona, naming, appearance | `PersonaComponent`, `DisplayName`, `Look` | keep (biography, labels in history) | from data/inheritance | n/a |
| happenings, calendar, weather, price-survey, consumption, item | no per-Person live state found that needs ending; audit in PR | — | — | — |
| **any pack with a `Deferral`** about a Person | — | its reducer must tolerate a retired subject (F-6) | — | no |
| server seats | `SeatRoster`, bindings (host state) | close binding with new `ClosingReason::PersonRetired`; roster on resume = declared seats minus retired | roster rule for entered Persons (Q-A1-5) | no |
| cognition | memory home section per seat; budgets | detach controller, stop ingest, **keep** the section (history); free LM budget | lazily open a section for a new key | n/a |
| clients 2D/3D | observation | tolerate `entities.remove` of a Person forever (already in protocol) and a seat-closed reason | tolerate `upsert` of an unseen id; 3D needs a depiction (opt-in worlds only) | protocol yes; depiction no |

## 8. Determinism, replay and restart argument

- Allocation and transitions occur only inside `resolve`/`react`/`wake`/`lifecycle`, whose order is fixed by the
  journal and registration order; the registry counter is the only id source (L-1). Re-executing the journal therefore
  reproduces ids, keys, marks and facts byte for byte, and the existing replay comparison checks them.
- Marks are in the facts, so a fact-log-only reader (biography, exports, `mineworld replay`) reconstructs the
  population without re-execution (RQ-2). Snapshots already store `Destroyed` records and `next_id`; restore adds L-5.
- A revision commits the causing fact, its mark, observers' cleanup facts and the registry change together, so a
  restart sees all or none. Genesis is unchanged: assembly entities still come from `create_authored_entity`.
- Sampling for entrants uses ARC-128's rule: words keyed by seed, salt, attribute and key; no `EventId`, wall clock
  or run seed outside that rule.

## 9. Acceptance criteria for the kernel PR

- **AC-A1-1 (R-4)**: with no System declaring `entering`/`retiring`, every existing golden, save, snapshot and
  `verify` run is byte-identical; no client change is required.
- **AC-A1-2**: a test-only mortality System retires a Person mid-run; the save is killed and resumed; `verify` from
  genesis reproduces every byte; the Person stays resolvable in old facts.
- **AC-A1-3**: an undeclared System calling `retire`/`enter` is refused at install or call by name; a World Pack
  cannot grant the right.
- **AC-A1-4**: a missed `Dissolve` edge stops the world naming the owner; a `Keep` edge survives.
- **AC-A1-5**: an intent from a retired actor is `actor-not-active`.

## 10. Staged PR plan

| PR | Content | Depends |
| --- | --- | --- |
| A1-0 | This review → decision record + `CORE_CONCEPTS.md` §3 lifecycle text + `MODULE_SPEC.md` (documents only) | operator approval |
| A1-a | Kernel/contracts: declarations, `retire`, marks, lifecycle hook, `on_retire`, guards L-5/L-6; `destroy_entity` removed; contract sketch for `Entered` fixed now so A1-c is additive | A1-0 frozen |
| A1-b1 | Owners' exit handlers: presence, bodies, posture, movement, sleep, needs, schedule; server `PersonRetired` + roster on resume | A1-a |
| A1-b2 | Owners' exit handlers: employment, economy, inventory/item-transfer (estate frozen), relationships, conversation, group-activity, notices | A1-a |
| A1-c | Kernel `enter`; attributes entrant sampling + inheritance (ARC-128 extension); cognition lazy section; roster rule | A1-a |
| A1-d | Clients: tolerance tests (2D remove/upsert of Persons, seat-closed reason); 3D fallback depiction — game stack, only for opt-in worlds | A1-b1, A1-c |
| later (other owners) | health-mortality (sibling, consumes A1-a/b), demography/family pack (§6.3), inheritance/estate settlement, migration (`Dormant` absence), households | — |

Unblocking health: A1-a + A1-b1 are enough for a `died` fact to take a Person out of the world cleanly.

## 11. Decision records needed

- **ARC-A1** (new): entity entry and exit happen in the pipeline as lifecycle marks on a declared System's fact;
  options (b), (c), (d) rejected; supersedes `World::destroy_entity`; answers QPL-11 for Items too. Reuse question:
  no external library applies (kernel-internal identity), recorded as such.
- **ARC-128 extension**: entrant sampling and inheritance from parents.
- Server/protocol record for `ClosingReason::PersonRetired` and the dynamic roster rule.

## 12. Open questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-A1-1 | Adopt option (a), lifecycle marks with owner cleanup, for both entry and exit? | **Yes.** |
| Q-A1-2 | Rename `Destroyed` to `Retired` in contracts (serialized `"destroyed"` → `"retired"`)? | **Yes, in A1-a**: no production path can produce it today, so no save contains it; "destroyed" reads wrong for a Person. |
| Q-A1-3 | Who names an entrant: the entering pack (deterministic key from its data) or the kernel (`e<id>`)? | **The pack**, validated by the kernel; the key is what sampling and seats use. |
| Q-A1-4 | Emigration with possible return: `Dormant` (absent, same identity) rather than retire? | **Yes, later**, in the migration pack's design; A1 keeps `Dormant` semantics untouched. |
| Q-A1-5 | May an entered Person become seatable (human/LM controller) mid-run? | **Yes, by a world-declared roster rule** (e.g. stage ≥ adult), bounded by `stride − 1` in headless runs; newborns unseated by default. |
| Q-A1-6 | Accept that records are never removed, so registry size grows with every birth? | **Yes**; measure in A1-c and set a world-declared population budget if needed (performance, not semantics). |
| Q-A1-7 | Kernel end-of-instant check L-5 (missed `Dissolve` edge stops the world) rather than silent kernel deletion? | **Yes**: it keeps ownership and makes a missed cleanup a named bug. |
| Q-A1-8 | Dispatch refuses intents from a non-`Active` actor (L-6), including `Dormant`? | **Yes**: no shipped world has a non-`Active` entity, so nothing changes today. |
