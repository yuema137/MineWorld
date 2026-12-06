# A-1 — Persons entering and leaving a world mid-run: architecture review and recommended design

**Lifecycle:** `AGREED DIRECTION (operator 2026-12-06); kernel PR designs still need their own freeze.`
This changes the kernel and its public contracts (`mineworld-contracts` `EventEnvelope`, `LifecycleState`,
`RelationTypeDeclaration`; `mineworld-kernel` `SystemDeclaration`, `WorldView`, dispatch). No code may be written until
the relevant PR design (first: [`pr-a1a-retirement.md`](pr-a1a-retirement.md)) carries a `DESIGN FROZEN` header.

**Origin.** Gap A-1 (`overall.md` §5, `docs/plan-research-use`), TC-8 (`theory-coverage.md` rows 55, 69–73), Q-23 of
`social-framework.md`. **Base:** `origin/main` `b2d2323f1`; branches `mvp0/pr-ad-a-conversation` (#683),
`mvp0/pr-ad-b-meal` (#682), `docs/plan-social-framework` (#679, GOV-a), `docs/plan-health-mood` (#688) were read too.
**Revision r4 (2026-12-06):** red-team `_reviews/687-20261206-c.md` (A1–A3) and the coordinator's direction:
Q-A1-9 restated as option (iii) (lifecycle-conditional persistence, §9) versus option (ii) (batched save break).
**Revision r3 (2026-12-06):** red-team second review `_reviews/687-20261206-b.md` (B1–B4) folded in: halting faults,
non-persisted stances, a stale-stance check, the exact save cost of A1-b. **Revision r2 (2026-12-06):** red-team review `_reviews/687-20261206.md` (H1, H2, M1–M3, nits) and the health-affect
cross-check (§6.4) folded in; operator ruling R-5 recorded.

## 0. Operator rulings (2026-12-06, translated by the coordinator)

| # | Ruling | Consequence |
| --- | --- | --- |
| R-1 | "Of course there must be death; otherwise the simulation is unrealistic." | Exit required; consumed by `mortality` (#688). |
| R-2 | "And people must also be able to have children." | Entry and exit designed once; PRs staged exit first (§10). |
| R-3 | "Population control goes through fertility policy, and the childbearing age can be given as a range." | Requirements on the future family pack (§6.3); nothing in the kernel. |
| R-4 | "These are all social-simulation requirements … The game can have no death and no birth." | Opt-in per world by composition, inert otherwise (`ARC-378`: shared skeleton, mechanisms chosen per world). |
| R-5 | "嗯好的 我们就按照这些" ("OK, let's go with these"), after seeing the recommendation and Q-A1-1 … Q-A1-8 | **Option (a) adopted; Q-A1-1 … Q-A1-8 answered as recommended.** The red team's refinement of Q-A1-7 — *static composition check first; the runtime fail-stop is a backstop with a documented recovery* — is accepted by the coordinator within the ruling's intent. No other ruled answer changes. |

---

## 1. Audit: the entity lifecycle today

### 1.1 What exists

- `LifecycleState { Active, Dormant, Destroyed }` (`contracts/src/entity.rs:124`): Active↔Dormant, →Destroyed from
  either; `Destroyed` terminal. It appears in no wire, protocol or SDK type.
- `EntityRegistry` (`kernel/src/entities.rs`): monotonic `next_id` from 1, never reused; records never removed;
  `transition` is the only lifecycle writer; the snapshot persists `next_id` and every record. **A tombstone already
  exists**: a `Destroyed` record keeps id, key, type, tags and metadata, so every `EventId` naming it stays resolvable.
- `World::create_entity`/`create_authored_entity` (`world.rs:572, 581`) and `World::destroy_entity` (`:602`) take
  `&mut World`. `destroy_entity` transitions to `Destroyed` and deletes every touching edge
  (`relations.rs:217`) **without a fact**, returning them to the caller; components are left.
- `WorldView` exposes component writes, `relate`/`unrelate`, `defer`, process control and interrupts; **no entity
  creation or lifecycle change is reachable from a System** (`view.rs`).
- A `KernelError` out of a dispatch is journaled as that input's `Fault` outcome and the world goes on; writes made
  before the error stand, and replay reproduces the fault byte for byte (A-1 adds *halting* faults, §4.8) (`persistence/src/world.rs:288–310`).
- There is no tool to rewind or fork a save before a revision (no `truncate`/`rewind` in `persistence/` or
  `tools/cli/`).

### 1.2 Corrections to the gap list

- The only **production** creator is World Pack assembly (`worldpack/src/load.rs:259–288`, before genesis).
  `server/src/runtime/advance/town.rs` is `#[cfg(test)]` (`advance.rs:369–371`).
- `destroy_entity` has **no production caller**. Its callers are tests: `kernel/tests/world.rs`,
  `kernel/tests/two_systems.rs`, `systems/presence/tests/presence.rs`,
  `systems/conversation/tests/conversation_and_presence.rs`, `tests/acceptance/tests/arrival_resolvers.rs`.

### 1.3 Findings

| # | Finding | Evidence |
| --- | --- | --- |
| F-1 | Destruction is outside the pipeline: no fact, no causation; a host-side call mid-run is un-journaled (`WorldInput` is only Genesis/Dispatch/Advance) and lost on replay. | `persistence/src/input.rs:46` |
| F-2 | The kernel deletes `knows` (relationships), `present-in` (presence), `employed-by` (employment) edges without their owners' facts; owners' components then disagree with the edge store. | `relations.rs:205–235` |
| F-3 | Deleting every edge contradicts kinship (`parent-of` "never dissolved", TC-8 row 73). | `theory-coverage.md` |
| F-4 | Dispatch never reads the actor's lifecycle. | `dispatch.rs:450–495` |
| F-5 | `relate` checks only existence; component `insert` does not check the entity at runtime. | `view.rs:305`; `components.rs:136` |
| F-6 | A `Deferral` fires as its emitter's fact without consulting the emitter and cannot be cancelled. | `system.rs:392`; `schedule.rs` |
| F-7 | `Dormant` is never produced and treated nowhere differently. | grep |
| F-8 | Only `economy` (`money.rs:26`, `offer.rs:18`, `proposal.rs:331`, `system.rs:324, 539`), `bodies` (`shove.rs:44`, `genesis.rs`), `presence` (`resolve.rs:346`, `event.rs:195`) and `conversation` (`system.rs:134, 301`: a departed listener is unavailable, tested) read the lifecycle. | grep |
| F-9 | `start_process` takes any `ProcessKind`; process kinds are not part of `SystemDeclaration`, so a composition check cannot see them. | `system.rs:103–118`; `view.rs:350` |

### 1.4 Newcomers (ARC-123, ARC-128) are not kernel entry

Newcomers are Persons created at assembly and `Active` from the start; only their `attributes` facts are deferred
(`newcomers: { later: [...] }`), admitted by the **checked-owner request pattern** (creator declares
`uses: { admits: true }`, records its cause; `attributes` states `newcomer-admitted`, `traits-stated`,
`attributes-handed` in one revision; replay compares bytes). ARC-128 explicitly does not grant runtime creation and
defers it to QPL-11 (the same question for items). Reused here: the integer sampler keyed by
`(seed, salt, attribute, person key)` that never mixes in an `EventId`, and the request pattern.

### 1.5 Server, cognition, clients

- `SeatRoster` (`server/src/host.rs:191`) is a fixed `BTreeSet<EntityKey>`; bindings are host state, never journaled
  (`ARC-40`); no `ClosingReason` for "your Person ended" (`protocol/connection.rs:76`). Headless seat bound
  `stride − 1` (`ARC-341`).
- Memory home: one SQLite file per instance, a section per seat key, rebuilt from the perceived stream.
- Observation deltas already carry `entities.upsert`/`entities.remove` (`clients/2d/mineworld/delta.gd`,
  `PROTOCOL.md` §5.3); perceived entities follow presence's `present-in` edges (`systems/presence/src/observe.rs`).
- The SDK's `WireModel` is `extra="forbid"` (`sdk` `mineworld_sdk/wire/contract.py:50–53`): any new field in a
  projected fact breaks every Python client (M3).

---

## 2. Requirements

RQ-1 replay reproduces entry/exit · RQ-2 the fact log alone says who entered and left (INV-11) · RQ-3 a transition
commits with its causing fact · RQ-4 owners clean their own state (INV-7) · RQ-5 only a declared System may enter or
retire a type; data cannot grant it · RQ-6 kernel ignorance (INV-12) · RQ-7 opt-in, inert, byte-identical (R-4) ·
RQ-8 one design for entry and exit, also serving Items/Organizations (QPL-11, households) · **RQ-9 a missing cleanup is
refused before the world runs, not discovered at the first death (H1).**

## 3. Options

| | (a) Lifecycle marks declared by a System | (b) A `lifecycle` System Pack | (c) Inactive state only | (d) Host-side |
| --- | --- | --- | --- | --- |
| Shape | declarations `entering/retiring`; `WorldView` calls; a neutral mark on the causing fact; a kernel-delivered lifecycle call to declared observers | a pack owns `entity-entered/retired`; causes request it; owners subscribe | `Dormant`/`Inactive` for leaving; filtered everywhere | host calls `destroy_entity`, journals a new input |
| Kernel change | small | the same as (a), plus a pack | exit only; entry unsolved | new input kind |
| Non-negotiables | ownership kept, kernel neutral, traceable | kept, but every owner must **depend on** the hub (`ARC-26`) | dead state stays live; no terminal fact | domain decision in the host |
| Amplification | one handler per pack, once | two hops per exit; a mandatory hub | a filter in every query forever | — |
| Opt-in, byte-identical | yes | weak (hub always installed) | yes | — |
| 3D / 2D-3D gates | pass (server rules; clients observe) | pass | pass | — |
| Verdict | **Adopted (R-5)** | rejected | rejected; `Dormant` kept for emigration-with-return | rejected |

## 4. Design (option a)

1. **Retire, never delete.** Exit is the terminal state, renamed `Retired` (Q-A1-2, ruled), reached only through the
   pipeline. Record, id, key, components and history stay readable.
2. **Enter allocates in the pipeline** (A1-c): a declared System allocates during `resolve`/`react`/`wake`/`lifecycle`;
   the registry counter makes the id deterministic; the System writes its own components in the same call.
3. **The causing fact carries the mark.** Each retirement/entry in a call is named on exactly one emission of that call
   (`Emission::retiring(id)` / `entering(id)`); the envelope carries `lifecycle: Vec<LifecycleMark>`, omitted when
   empty (also in `EventEnvelopeFields`, `serde(default)`).
4. **The cause is domain, the mark neutral.** `mortality` states `died` with a retire mark; a family pack `born` with an
   enter mark; a migration pack `emigrated`. The kernel owns no event type and knows no cause.
5. **Owners learn from a kernel-delivered `lifecycle` call**, not the cause's vocabulary: Systems that declared
   `observing_lifecycle(T)` are called in registration order, in the same generation as the marked fact's
   subscribers, their facts caused by it. Economy never depends on mortality.
6. **Relation types declare their fate**: `on_retire: Dissolve | Keep` (default `Dissolve`). The kernel deletes no
   edge; owners unrelate their own.
7. **Static composition check (primary guard, H1).** Before genesis, on restore and on enable/disable: if any enabled
   System declares `retiring(T)`, every enabled System must declare its **stance** on `T` —
   `observing_lifecycle(T)`, a non-persisted `retirement_stance()` of `Unaffected` (holds no state about a retired entity) or
   `Retains` (holds per-entity state that stays unchanged as history, runs no Process with it) — and
   no System may own a `Dissolve` relation type whose
   ends admit `T` without observing `T`. Otherwise the composition is refused, naming the System. This covers
   components, processes (F-9) and edges without declaring process kinds, and it refuses an unprepared Market Town at
   assembly instead of at the first death.
8. **Runtime backstops halt the world (B1, B3).** After a pass that retired something has fully reduced: a `Dissolve`
   edge still touching the retired entity (`EdgeSurvivedRetirement`); or a component on it owned by an `unaffected`
   System, or a running/suspended Process listing it owned by an `unaffected` or `retains` System (`StanceStale`), is a
   **halting** fault. The fault is journaled as that input's outcome, like every kernel fault, and then the world is
   **halted**: every later input is refused by name (`WorldHalted { revision, recovery }`) without being journaled, no
   further snapshot is written, and a resume that replays to that revision comes up halted again. So no history is
   ever written on a state that restore would refuse. Recovery (operator): `mineworld save fork --before <revision>`
   (A1-r, Q-A1-10) builds a new instance from the last snapshot before the faulting revision under a fixed composition;
   the original save is never edited. **For a composition the static check accepts and whose stances are true, these
   halts are unreachable**; they catch a stance that went stale or a handler that is wrong.
9. **Typed "already retired".** `WorldView::retire` returns `Retirement::Retiring` or `Retirement::AlreadyRetired`;
   only a retirement the call then fails to mark is an error. Two observers dissolving one household is ordinary.
10. **Guards**: dispatch rejects an intent whose actor is not `Active` (`Rejection::ActorNotActive`, wire
    `"actor_not_active"`); `relate` refuses a
    `Dissolve` edge to a retired entity (posthumous `parent-of` stays possible).
11. **Permission** is code: `retiring(types)`/`entering(types)` are declaration builders, checked at install; World or
    Entity Pack data cannot grant them. `mortality` holds `retiring({Person})` for death (§6.4).
12. **Rollback (M2).** `validate` is read-only, so a rejected request never allocates or retires. `resolve` cannot
    return a rejection; a `resolve`/`react`/`wake` that returns `Err` is a journaled fault and its partial writes
    stand, as for every write today. Marks are recorded only on emissions of an `Ok` call; a call that retires or
    enters and returns no marking emission is `UnmarkedLifecycleChange`. Entry (A1-c) buffers allocations per call and
    commits them with the call's emissions; a faulting call's allocations are discarded but its ids stay spent.
13. **Wire (M3).** Marks are **not** projected to clients. Clients learn through observation (`entities.upsert/remove`,
    a Person's perceivable state) and the causing fact as already projected; the SDK and Godot readers need no change.

## 5. Contract sketch

Exact types and invariants are fixed in [`pr-a1a-retirement.md`](pr-a1a-retirement.md) §3. In outline:
`LifecycleMark { Retired{entity, from} | Entered{entity, key, entity_type, tags} }`; `LifecycleChange`; `Retirement`;
`RetirePolicy`; `SystemDeclaration::{retiring, entering, observing_lifecycle}`; `System::retirement_stance()`;
`System::lifecycle`; `Rejection::ActorNotActive`; invariants L-1 … L-11 there.

## 6. Entry, stages, family requirements, health cross-check

### 6.1 Entry (A1-c)
Ids from the counter (ordinal, not random; deterministic under replay and resume). The entering pack supplies a
deterministic key (Q-A1-3, ruled). `attributes` answers the lifecycle call for an `Entered` Person by sampling or
inheriting (ARC-128 extension). Persona, appearance, naming, bodies answer from their own data. `parent-of` (`Keep`)
is formed in the same call as `born`. **Game-stack consequence (flagged):** a 3D depiction for a Person unknown at
build time — only worlds that opt into births need one.

### 6.2 Life stages
Nothing in the kernel. Age/stage is a pack attribute; `validate`, Interaction List `while:` entries and controller
choice gate on it; care is a Commitment of the family pack; seatability is a host roster rule (Q-A1-5).

### 6.3 Requirements from the future `demography`/`family` pack (not designed here)
Needs `entering({Person, Organization})`, `retiring({Organization})`, `observing_lifecycle(Person)`, `parent-of` as
`Keep`, deterministic keys, attributes inheritance. Fertility policy (who, how many, spacing, probability or intent)
and the childbearing-age range are the pack's Interaction List parameters, overridable per world, and are exactly what
a GOV-a **Provision** changes (`pr-gov-a-provisions.md`; same mechanism as the lateness-fine vote). Nothing here
touches Interaction Lists or Provisions. Population bounds are the pack's rule; hard limits a world should declare:
headless seats `stride − 1` (`ARC-341`), memory-home growth per seat, monotonic registry growth (Q-A1-6).

### 6.4 Cross-check with health-affect (#688, `health-affect.md` §5.2)

| Need | Verdict |
| --- | --- |
| E1 System-reachable end citing a cause | **Confirmed.** `mortality` declares `retiring({Person})`, calls `retire`, marks its `died` fact; `died` carries the cause `EventId` in its payload and its causation chain. |
| E2 identity, record, components readable | **Confirmed** (L-7: the kernel removes nothing). |
| E3 intents refused with a typed reason; seat final notice | **Confirmed with a correction**: `Rejected(ActorNotActive)`, not `ActionUnavailable` (which means "no provider", INV-10). The seat notice is the server's `ClosingReason::PersonRetired` (A1-b1), not kernel. |
| E4 domain-neutral `entity-ended` notice | **Corrected**: no kernel-stated event (the kernel owns no event vocabulary); the neutral notice is the mark plus the `lifecycle` call. "Edges returned as today" is withdrawn. |
| E5 owners react in the same instant | **Confirmed** (same cascade generation, before any later input). |

**Joint decisions A-1 × health (red-team #688 review H3; this contract governs; health cites them):**

- **J-1 No kernel-stated "entity-ended" fact.** The retire mark rides on the causing pack's own event (`mortality`'s
  `died`); owners learn through `observing_lifecycle`. A pack that wants a subscribable fact subscribes to `died`.
- **J-2 Intents by a retired Person** are answered `Rejected(ActorNotActive)`, a new closed `Rejection` variant
  (Q-A1a-1). A client sees `{ "t": "result", …, "result": { "rejected": "actor_not_active" } }` (`PROTOCOL.md` §5.4)
  — a rejection, not `unavailable`. In practice the seat is closed first with `ClosingReason::PersonRetired`; the rejection
  answers any intent already in flight and any non-seated controller.
- **J-3 The body.** `presence` removes the retired Person from every Place. Remains as a perceivable thing are a later
  deathcare pack's own entity (FR-1).

### 6.5 Named future requirements (not designed here)

- **FR-1 Entry must cover Items** (QPL-11): a deathcare pack enters remains as an Item at the Place of death; `fragile`
  shards and crafting need the same. A1-c's `entering(types)` therefore takes any `EntityTypeSet`, not Persons only.

## 7. Obligations when a Person retires (method: every `impl ProcessKind` and every `.owning::<_>` in the tree)

`Kind` = per-Person component (C), Process with Person participants (P), edge (E). "Obs" = must observe; "Unaff" =
stance `Unaffected`; "Retains" = stance `Retains` (§4.7). Entry duties are in A1-c.

| Owner | State (code) | Retire duty | Stance | Stage |
| --- | --- | --- | --- | --- |
| presence | C `Presence`; E `present-in` | **remove the retired Person from every Place** (J-3): remove `Presence`, unrelate `present-in` (`Dissolve`) with its own fact; clients see `entities.remove` | Obs | b1 |
| bodies | C `BodyShape` | release the body's occupied space; the Person is no longer an obstacle | Obs | b1 |
| posture | C `Posture`, `SitPoints` | free the sit point | Obs | b1 |
| movement | C `Walking` | stop walking (fact) | Obs | b1 |
| sleep | C `Asleep`, `SleepTerms`; P `SleepProcess` | end the process | Obs | b1 |
| needs | C `Needs`, `Nourishment` | lazy reads stop at the retirement instant; values kept | Obs | b1 |
| schedule | C `Agenda`, `Routine`; P `RoutineProcess` | end routine, clear agenda; Commitments where debtor/creditor end `ended-by-exit` | Obs | b1 |
| consumption | P `MealProcess` (#682) | end the meal | Obs | b1 |
| conversation | C `ConversationHistory`; P `Conversation` (#683) | end open conversations with `conversation-ended` (not time-out) — Q-A1-11 | Obs | b2 |
| relationships | C `Acquaintances`; E `knows` | unrelate `knows` both ways with `dissolved{cause}`; keep values in history | Obs | b2 |
| employment | C `Employment`; E `employed-by`; P `ShiftProcess` | end shift (`ended-by-exit`), unrelate, vacancy fact | Obs | b2 |
| economy | C `Wallet`, `Wealth`, `Proposals`, `Asks`, `Shop*`; P `CurrencyProcess`, `PriceBookProcess` (world-level) | estate frozen; withdraw open asks/proposals | Obs | b2 |
| inventory / item-transfer | C `Holdings`, `OpenedUnits` | holdings are the estate, frozen; transfers refused | Obs | b2 |
| group-activity | C `Invitations`, `Participation`; P `GroupActivity` | withdraw invitations; remove the participant or end the activity if below its minimum | Obs | b2 |
| notices | C `Subscriptions`, `NoticeBoardRecord` keyed `(topic, publisher)`; P `NoticesProcess` | drop subscriptions; a retired publisher's standing notice stays until its `valid_for` (content outlives author) | Obs | b2 |
| price-survey | C `PriceBook` per surveyor | keep frozen (no resurvey) | Obs | b2 |
| attributes | C `Traits`; P `NewcomersProcess`, `CatalogueProcess` | keep traits; refuse an in-flight `evolving` change about a retired Person (`person-retired`); a retired newcomer not yet admitted is never admitted | Obs | b2 |
| governance (GOV-a, designed) | P `ballot` (tallies, who voted) | cast votes stand; uncast = not cast; quorum counts the electorate at close among `Active` Persons; Offices vacated when Offices exist | Obs | its own PRs |
| persona, naming, appearance | C `PersonaComponent`, `DisplayName`, `Look` | keep (history, labels) | Retains | b1 |
| calendar, weather, happenings, item | P `CalendarProcess`, `ClimateProcess`, `RecordProcess`, `AlmanacProcess`, `HappeningProcess`; C world/place/item-level | none (world-level) | Unaff | b1 |
| any pack with a `Deferral` naming a Person | — | its reducer tolerates a retired subject (F-6) | — | b1/b2 |
| any action whose **target** is a Person | — | `validate` refuses a retired target | — | b1/b2 |
| mortality (#688) | `died`, `Deceased` | holds `retiring({Person})` | (retirer) | M-1 |
| server | `SeatRoster`, bindings | close binding with `ClosingReason::PersonRetired`; roster on resume excludes retired | — | b1 |
| cognition | memory home section, LM budget | detach; **archive** the section (frozen, never deleted); free budget | — | b1 |
| clients 2D/3D | observation | no protocol change: the Person leaves view through `entities.remove`, as when walking out; a seated client gets `PersonRetired`; remains, if any, arrive later as a deathcare pack's own entity | — | d |

## 8. Determinism, replay, restart

Allocation and transitions happen only in pipeline calls whose order the journal and registration fix; the registry
counter is the sole id source. Marks live in facts, so a fact-log reader reconstructs the population. A cascade is one
revision, so marks, observers' facts and registry changes commit together. Genesis is unchanged. Entrant sampling uses
ARC-128's keyed words only.

## 9. Acceptance highlights (detailed in each PR design)

**What is persisted: two options for the operator (Q-A1-9).** Red-team finding A1: `InstalledSystemRecord` persists
the whole `SystemDeclaration`, every `.emitting::<T>()` and `.subscribing_to::<T>()` included, and most observers'
cleanups state a fact type of their own (`left-world`, `dissolved`, `employment-ended`, …). So "persist only
`retiring`" does not keep saves: any declaration a cleanup adds changes the composition of every world composing that
pack.

**Option (iii), lifecycle-conditional persistence (designed in `pr-a1a-retirement.md` §3.5).** Everything a System
declares *only for lifecycle* sits in a separate `LifecycleDeclaration`: `observing_lifecycle(T)`,
`emitting_on_lifecycle::<E>()` (types emitted **only** from the `lifecycle` hook, kernel-checked),
`subscribing_on_lifecycle::<E>()`, its stance, and a `lifecycle_version`. A composition is **lifecycle-active** when
some enabled System declares `retiring` (or, from A1-c, `entering`). Only in a lifecycle-active composition is each
System's `LifecycleDeclaration` written into its `InstalledSystemRecord` and compared at restore; otherwise it is
neither written nor compared, and the record is byte-for-byte today's.

- **AC-A1-1′ under (iii):** in a world with no retirer, A1-b1 and A1-b2 change **no byte**: no fact, journal row,
  sealed block, snapshot, fingerprint, summary, sealed key or fixture save, and every existing save resumes. Condition,
  enforced by review and by the shipped worlds' existing journal goldens: an A1-b handler adds no plain `.emitting`,
  no plain `.subscribing_to` and no `SystemVersion` bump; everything it needs is declared `_on_lifecycle`.
- **Adding a retirer to an existing world** makes it lifecycle-active, which is a composition change: resuming an
  existing save under it is refused by name (`RestoredCompositionDiffers`), exactly as installing any new pack into an
  existing save is today. Opting in means a new world (new genesis). The kernel also refuses enabling or disabling a
  retirer after the world has run (`LifecycleActivityChangedWhileRunning`), so one history never switches projection.
- **Versioning (A2, A3):** a lifecycle handler or stance change bumps the pack's `lifecycle_version` (persisted only
  when lifecycle-active), never `SystemVersion`; so no-retirer saves keep resuming, and opt-in saves get a named drift.
  A handler that adds a **plain** emitted or subscribed type changes the base declaration and bumps `SystemVersion`
  (A3). Until the first retirer pack (`mortality`) ships in any build, lifecycle changes are unreachable and need no
  bump at all; from then on, every lifecycle change bumps `lifecycle_version` (A2). Both rules go into ARC-381 and,
  as a proposal, into `.structured-coding/standards.md` review conventions (A1-a C0).
- **Retirers are their own packs.** A pack that declares `retiring` makes every world composing it lifecycle-active,
  so "switched off" means "not installed" (as #688 already does with `mortality`).

**Option (ii), no conditional persistence; batch A1-b1 and A1-b2 into one release.** The kernel persists everything as
today. AC-A1-1′ under (ii): facts unchanged; the 18 observer packs change their declarations once, so `journal-300s`,
`sealed-300s`, snapshots and composition-printing summaries of all four shipped worlds re-record once, and every
existing save of them is refused once as drift (the FE-a/N2 path, fixture refusal tests, `SystemVersion` bumps).
**And again later**: every future lifecycle handler that adds a type breaks those saves again, retirer or not.

**Honest comparison.** (iii) costs one kernel concept (a conditional sub-declaration), ~4 checks (lifecycle-only
emission only from the hook, never deferred; lifecycle-only subscription only to lifecycle-only or retirer-owned types;
no retirer toggling while running; projection equality) and a second builder pair pack authors must choose correctly —
contained in `system.rs`/`world.rs`/`lifecycle.rs`, with mutations for each. (ii) costs no kernel code but makes the
operator's rule ("a world without death and birth stays as it is") true for behaviour only, never for saves, and its
cost recurs with every lifecycle change for worlds that will never retire anyone. **Recommendation: (iii).**

- **AC-A1-2:** a tiny test world retires a Person, is killed, resumed and verified.

## 10. Staged PRs (H2 restated)

| PR | Content | Unblocks |
| --- | --- | --- |
| A1-0 | this review + ARC-381 + `CORE_CONCEPTS` §3/`MODULE_SPEC` text | — |
| A1-a | kernel and contracts for retirement; entry mark's shape fixed | **death in a tiny test world** whose packs are all observers or unaffected (its own fixture) |
| A1-b1 | presence, bodies, posture, movement, sleep, needs, schedule, consumption; persona/naming/appearance declare `retains`, world-level packs `unaffected`; server seat close + roster; cognition archive | death in a world composed of only those packs |
| A1-b2 | conversation, relationships, employment, economy, inventory/item-transfer, group-activity, notices, price-survey, attributes | **death in Market Town** |
| A1-r | `mineworld save fork --before <revision>` recovery path | operator recovery for the backstop |
| A1-c | entry: `enter`, attributes entrant sampling/inheritance, roster rule, cognition lazy section | births |
| A1-d | clients: tolerance tests; 3D depictions for opt-in worlds | game-stack polish |

**Which packs must be ready before a world may install `mortality` is mechanical, not a judgement:** the static
composition check (§4.7) refuses any world in which `mortality` (`retiring({Person})`) is enabled while some enabled
System has no stance on `Person` or owns a `Dissolve` edge over Persons without observing. The minimal handler set of
a world is therefore exactly *its own enabled Systems*, each declaring `observing_lifecycle(Person)` or
a `retirement_stance()`. For Market Town that set spans A1-b1 and A1-b2, so `mortality` there needs
**A1-a + A1-b1 + A1-b2**; before that it runs in the A1-a test world or a world of b1 packs only, and Market Town keeps
#688's interim "out of play" grade.

## 11. Decision records

**ARC-381** (`ARC-380` is reserved for GOV-a by #679; recheck at merge): entity entry and exit as lifecycle marks;
text in `pr-a1a-retirement.md` §9. Later: ARC-128 extension (entrants); server record for `PersonRetired` and the
dynamic roster.

## 12. Questions

Status: whether the answer changed since R-5 ("按照这些", 2026-12-06).

| ID | Question | Answer | Changed since R-5? |
| --- | --- | --- | --- |
| Q-A1-1 | Adopt option (a) for entry and exit? | **Ruled yes.** | no |
| Q-A1-2 | Rename `Destroyed` → `Retired`? | **Ruled yes**, in A1-a (C1), with `serde(alias = "destroyed")`. | no |
| Q-A1-3 | Entrant keys from the entering pack? | **Ruled yes.** | no |
| Q-A1-4 | Emigration with return uses `Dormant`, later? | **Ruled yes.** | no |
| Q-A1-5 | Entered Persons seatable by a world roster rule, ≤ `stride − 1`? | **Ruled yes.** | no |
| Q-A1-6 | Accept monotonic registry growth? | **Ruled yes**; measure in A1-c. | no |
| Q-A1-7 | Missed cleanup handling | **Ruled, refined:** static composition check first; runtime backstops (`EdgeSurvivedRetirement`, `StanceStale`) **halt the world**, recovered by `save fork --before`. | refined (red team; halting added in r3 within the ruling's intent) |
| Q-A1-8 | Reject intents of any non-`Active` actor, `Dormant` included? | **Ruled yes**, as `Rejection::ActorNotActive`. | no (variant named) |
| Q-A1-9 | **Needs an explicit operator answer.** How are lifecycle declarations persisted? **(iii)** lifecycle-only declarations (`observing_lifecycle`, `emitting_on_lifecycle`, `subscribing_on_lifecycle`, stance, `lifecycle_version`) are persisted and compared only in a composition with a retirer: worlds without death or birth keep every byte and every save, forever; opt-in worlds get named drift; cost: a contained kernel mechanism. **(ii)** persist everything; batch A1-b1+b2: one save break for all four shipped worlds now, and again whenever a lifecycle handler adds a type; no kernel cost. | **Recommend (iii)**: it is the only option under which "a world without death and birth stays as it is" holds for saves, and its cost is one-time and kernel-contained while (ii)'s recurs. | **changed** (r3's "persist retiring/observing" withdrawn after red-team A1) |
| Q-A1-10 | Add `mineworld save fork --before <revision>` (A1-r) before any opt-in world ships? | **Recommend yes**; it never edits the original save. | new |
| Q-A1-11 | Conversation with a retired partner ends at once (`conversation-ended`) rather than timing out? | **Recommend end at once.** | new |
| Q-A1-12 | Remains: presence removes the retired Person from every Place; perceivable remains are a later deathcare pack's own entity? | **Settled jointly with #688 (J-3)**; FR-1. | new, settled |
| Q-A1-14 | Versioning: lifecycle changes bump a `lifecycle_version` (from the first shipped retirer on), plain declaration changes bump `SystemVersion` (A2, A3)? | **Recommend yes** (under (iii); under (ii) both bump `SystemVersion`). | new |
| Q-A1-13 | Two non-persisted stances, `unaffected` (no state about the entity) and `retains` (per-entity state kept as history, no Process), both checked by `StanceStale`? | **Recommend yes** (B3; persona, naming, appearance retain). | new |
