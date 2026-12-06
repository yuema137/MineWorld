# A-1 — Persons entering and leaving a world mid-run: architecture review and recommended design

**Lifecycle:** `AGREED DIRECTION (operator 2026-12-06)`. **Ruled:** option (a), Q-A1-1 … Q-A1-8 (R-5) and Q-A1-9 =
option (ii) (R-6). **Recommended, not ruled:** Q-A1-10 … Q-A1-14 and Q-A1a-1 … Q-A1a-9. The first kernel PR design,
[`pr-a1a-retirement.md`](pr-a1a-retirement.md), is `CONVERGED r4, awaiting the operator's freeze`; later PR designs
(A1-b, A1-r, A1-c, A1-d) need their own freeze. This changes the kernel and its public contracts (`mineworld-contracts` `EventEnvelope`, `LifecycleState`,
`RelationTypeDeclaration`; `mineworld-kernel` `SystemDeclaration`, `WorldView`, dispatch). No code may be written until
the relevant PR design (first: [`pr-a1a-retirement.md`](pr-a1a-retirement.md)) carries a `DESIGN FROZEN` header.

**Origin.** Gap A-1 (`overall.md` §5, `docs/plan-research-use`), TC-8 (`theory-coverage.md` rows 55, 69–73), Q-23 of
`social-framework.md`. **Base:** `origin/main` `b2d2323f1`; branches `mvp0/pr-ad-a-conversation` (#683),
`mvp0/pr-ad-b-meal` (#682), `docs/plan-social-framework` (#679, GOV-a), `docs/plan-health-mood` (#688) were read too.
**Revision r6 (2026-12-06, evening):** correction on the coordinator's word: the A1-a freeze and Q-A1-10 … Q-A1-14,
Q-A1a-1 … Q-A1a-9 were not put to the operator, so they are marked recommended, not ruled; A1-a is CONVERGED r4,
awaiting the freeze; ARC-381 is proposed; "For the operator" block added. R-6 confirmed: the list stated
"内核'退场'设计的存档问题：建议做法二". **Revision r5 (2026-12-06, evening):** operator ruling R-6 (Q-A1-9 = option (ii)) recorded; option (iii) moved to
§9.3 as rejected; the single save break stated precisely; merged `origin/main` `0697f5937`.
**Revision r4 (2026-12-06):** red-team `_reviews/687-20261206-c.md` (A1–A3) and the coordinator's direction:
Q-A1-9 restated as option (iii) (lifecycle-conditional persistence, §9) versus option (ii) (batched save break).
**Revision r3 (2026-12-06):** red-team second review `_reviews/687-20261206-b.md` (B1–B4) folded in: halting faults,
non-persisted stances, a stale-stance check, the exact save cost of A1-b. **Revision r2 (2026-12-06):** red-team review `_reviews/687-20261206.md` (H1, H2, M1–M3, nits) and the health-affect
cross-check (§6.4) folded in; operator ruling R-5 recorded.

## For the operator (2026-12-06; to be put verbatim)

**Request: freeze the A1-a kernel design** (`pr-a1a-retirement.md`, CONVERGED r4). It lets a declared System retire a
Person or other entity mid-run through the event pipeline; owners clean their own state. A1-a itself changes no byte
and every save still loads. **What option (ii), already ruled, costs in saves, in plain words:** when the follow-up
A1-b lands (the packs learning to clean up after a departure), **every existing save of every shipped world is refused
once, with no migration** — the player starts a new world; and **the same happens again**, for the worlds that compose
a pack, **whenever that pack later gains a lifecycle declaration**. Once saves matter to players, option (ii) will need
a **save migration story** — recorded as a future need, not designed now. Recommend: **freeze.**

Choices that matter, most important first (recommendation; cost):

1. **Q-A1-10 — a recovery tool.** Build `mineworld save fork --before <revision>` before any world with death ships.
   **Yes**; one small persistence/CLI PR (A1-r); the original save is never edited.
2. **Q-A1a-9 (with L-6/L-12) — a cleanup failure halts the world.** If a pack fails to clean up after a retirement,
   the world stops and refuses every later input by name until the operator forks the save. **Yes**; a faulty pack
   stops a run outright, while the static composition check makes this unreachable for correctly declared packs.
3. **Q-A1a-7 — no dead ancestors at genesis.** A world cannot begin with already-dead people. **Yes**; family trees
   with dead ancestors wait for the birth/family work.
4. **Q-A1-11 — a conversation with a retired partner ends at once** (`conversation-ended`), not by timeout. **Yes**;
   one handler in the conversation pack (A1-b).
5. **Q-A1-14 — versioning under (ii).** A pack bumps `SystemVersion` whenever its saved declaration or reachable
   behaviour changes (handler-body-only changes need no bump until the first death pack ships). **Yes**; this is the
   rule that produces the **recurring** save break above each time a pack gains a lifecycle declaration.

Details approved with the freeze unless the operator objects: Q-A1-12 (a retired Person leaves every Place; a body is a
later deathcare pack's entity, as settled with the health design), Q-A1-13 (two non-saved stances, `Unaffected` and
`Retains`, checked at runtime), Q-A1a-1 (typed refusal `actor_not_active`, one SDK word), Q-A1a-4 (the future "entered"
mark's shape fixed now), Q-A1a-2, -3, -5, -6, -8 (implementation details).

**Future need recorded (not designed):** FN-1 — a save migration path for composition changes, needed before saves
are something players keep across releases.

## 0. Operator rulings (2026-12-06, translated by the coordinator)

| # | Ruling | Consequence |
| --- | --- | --- |
| R-1 | "Of course there must be death; otherwise the simulation is unrealistic." | Exit required; consumed by `mortality` (#688). |
| R-2 | "And people must also be able to have children." | Entry and exit designed once; PRs staged exit first (§10). |
| R-3 | "Population control goes through fertility policy, and the childbearing age can be given as a range." | Requirements on the future family pack (§6.3); nothing in the kernel. |
| R-4 | "These are all social-simulation requirements … The game can have no death and no birth." | Opt-in per world by composition, inert otherwise (`ARC-378`: shared skeleton, mechanisms chosen per world). |
| R-5 | "嗯好的 我们就按照这些" ("OK, let's go with these"), after seeing the recommendation and Q-A1-1 … Q-A1-8 | **Option (a) adopted; Q-A1-1 … Q-A1-8 answered as recommended.** The red team's refinement of Q-A1-7 — *static composition check first; the runtime fail-stop is a backstop with a documented recovery* — is accepted by the coordinator within the ruling's intent. No other ruled answer changes. |
| R-6 | "我觉得这些可以都按建议" ("I think these can all go as recommended"), 2026-12-06 evening, on the coordinator's decision list whose A-1 item read "内核'退场'设计的存档问题：建议做法二" (Q-A1-9, option (ii) recommended); relayed by the coordinator | **Q-A1-9 = option (ii):** persist every declaration as today; A1-b1 and A1-b2 land together, with one documented save break (§9.2). Option (iii) is rejected (§9.3). (This review had recommended (iii); the coordinator's list recommended (ii), and the operator ruled on that list.) |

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

### 9.1 What is persisted (Q-A1-9 = option (ii), R-6)

Every declaration a System makes is persisted in its `InstalledSystemRecord` as today: `retiring`,
`observing_lifecycle`, and every `emitting`/`subscribing_to` a cleanup handler adds. The non-observing stances
(`Unaffected`, `Retains`) stay **code properties**, never persisted and re-checked at every restore (B2, confirmed by
the red team), so packs that only declare a stance change no persisted byte. `on_retire` is persisted only when
`Keep`; no shipped relation type becomes `Keep` in A1-b (`present-in` stays `Dissolve`, J-3).

- **AC-A1-1 (A1-a):** no shipped System declares any new builder, so every fact, journal row, sealed block, snapshot,
  fingerprint, summary and `verify` result of every shipped world is byte-identical; every existing save that resumes
  today still resumes, and every committed fixture save gives today's outcome; no file under `clients/` changes.

### 9.2 AC-A1-1′: the single save break, stated exactly

- **When:** once, at the merge of **A1-b**, which carries the b1 and b2 handler sets together (one PR, or two PRs
  merged back to back with no release and no fixture save written between them). `main` never holds a composition in
  which only the b1 packs observe.
- **Why:** the 18 observer packs — presence, bodies, posture, movement, sleep, needs, schedule, consumption,
  conversation, relationships, employment, economy, inventory, item-transfer, group-activity, notices, price-survey,
  attributes — gain `observing_lifecycle(Person)` and their cleanup facts' `emitting` entries, and each bumps its
  `SystemVersion`. Their persisted declarations change.
- **Which saves stop loading:** every save written before A1-b of any world composing at least one of those packs —
  all four shipped worlds (bodies-yard, social-cafe, market-town, lakeside, each composing presence, movement, bodies
  and conversation), and any user world composing them. Saves written by the A1-b build and later resume normally.
- **The committed fixture saves (F3b):** none of them loads today, and none changes role.
  - `persistence/tests/fixtures/format-2` and `format-3` are refused by save format (`SaveFormatOutdated`) in
    `PersistentWorld::resume` and `verify` before any composition is compared (`persistence/tests/save.rs:565`), so
    A1-b does not touch them; their test asserts exactly what it asserts today.
  - `tools/cli/tests/fixtures/pre-fe-save` and `pre-n2-market-town` are already refusal fixtures for configuration drift
    (`food_energy.rs`, `sleep_until.rs`). A1-b keeps them as refusal fixtures and must confirm that their asserted first
    error is still the configuration drift; if composition drift is now reached first, their expected message is
    updated in A1-b and the fixture files stay as they are.
- **The error they get:** at resume, `PersistError::CompositionDiffers` — "the save's composition differs at position
  {position}: saved {saved}, running {running}" (`persistence/src/error.rs:49`; the kernel's
  `RestoredCompositionDiffers` underneath), naming the first differing System. The save is left untouched (the FE-a
  `C-FE-2` and N2 `N2-I14` path). No migration tool exists or is proposed; the player starts a new world.
- **What does not move:** facts (`facts-300s`, fact fingerprints) of every world without a retirer stay
  byte-identical; behaviour of every world without a retirer is unchanged.
- **What re-records once:** `journal-300s`, `sealed-300s`, snapshots and composition-printing summaries of the four
  shipped worlds, each with a `reason` line in `scripts/baselines.txt` (AD-a/AD-b precedent). A1-b adds a refusal test
  on a pre-A1-b fixture save.
- **Afterwards:** a later lifecycle handler that adds a declaration bumps `SystemVersion` and breaks saves of worlds
  composing that pack again, as any declaration change does today; that recurring cost is what (ii) accepts.
- **Versioning (A2, A3 under (ii)):** a pack bumps `SystemVersion` when its persisted declaration or its reachable
  behaviour changes. Until the first retirer pack ships in any build, a lifecycle handler body is unreachable, so
  changing only a handler body (no declaration change) needs no bump; from then on, any lifecycle handler or stance
  change bumps (A2). A handler that adds an emitted or subscribed type is a declaration change and always bumps (A3).

### 9.3 Rejected: option (iii), lifecycle-conditional persistence

Lifecycle-only declarations (`observing_lifecycle`, `emitting_on_lifecycle`, `subscribing_on_lifecycle`, stance,
`lifecycle_version`) would have been persisted and compared only in a composition with a retirer, with four kernel
checks (lifecycle-only types emitted only from the hook and never deferred; lifecycle-only subscriptions only to
lifecycle-only or retirer-owned types; no retirer toggled while running; equality on the projection). It would have kept
every no-retirer save forever. **Rejected by the operator (R-6)** in favour of (ii): no conditional serialization in the
kernel, one more concept and builder pair avoided, and a one-time documented break accepted instead.

- **AC-A1-2:** a tiny test world retires a Person, is killed, resumed and verified.

## 10. Staged PRs (H2 restated)

| PR | Content | Unblocks |
| --- | --- | --- |
| A1-0 | this review + ARC-381 + `CORE_CONCEPTS` §3/`MODULE_SPEC` text | — |
| A1-a | kernel and contracts for retirement; entry mark's shape fixed | **death in a tiny test world** whose packs are all observers or unaffected (its own fixture) |
| A1-b (b1 + b2, landed together; the single save break, §9.2) | b1: presence, bodies, posture, movement, sleep, needs, schedule, consumption; persona/naming/appearance `Retains`, world-level packs `Unaffected`; server seat close + roster; cognition archive. b2: conversation, relationships, employment, economy, inventory/item-transfer, group-activity, notices, price-survey, attributes | **death in Market Town** |
| A1-r | `mineworld save fork --before <revision>` recovery path | operator recovery for the backstop |
| A1-c | entry: `enter`, attributes entrant sampling/inheritance, roster rule, cognition lazy section | births |
| A1-d | clients: tolerance tests; 3D depictions for opt-in worlds | game-stack polish |

**Which packs must be ready before a world may install `mortality` is mechanical, not a judgement:** the static
composition check (§4.7) refuses any world in which `mortality` (`retiring({Person})`) is enabled while some enabled
System has no stance on `Person` or owns a `Dissolve` edge over Persons without observing. The minimal handler set of
a world is therefore exactly *its own enabled Systems*, each declaring `observing_lifecycle(Person)` or
a `retirement_stance()`. For Market Town that set spans b1 and b2, so `mortality` there needs
**A1-a + A1-b**; before that it runs in the A1-a test world only, and Market Town keeps
#688's interim "out of play" grade.

## 11. Decision records

**ARC-381** (reserved for A-1; `ARC-380` is GOV-a's, #706; `scripts/check_decision_ids.py` clean on `0697f5937`): entity entry and exit as lifecycle marks;
text in `pr-a1a-retirement.md` §9. Later: ARC-128 extension (entrants); server record for `PersonRetired` and the
dynamic roster.

## 12. Questions

Ruled: Q-A1-1 … Q-A1-8 by R-5 ("嗯好的 我们就按照这些"); Q-A1-9 by R-6. Q-A1-10 … Q-A1-14 are **recommended, not ruled**;
they are put to the operator in "For the operator" above. Status: whether the answer changed since R-5.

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
| Q-A1-9 | How are lifecycle declarations persisted? | **Ruled (ii)** (R-6): persist everything; A1-b1 and A1-b2 land together; one documented save break (§9.2). (iii) rejected (§9.3). | **changed**: ruled after r4, against this review's (iii) recommendation, on the coordinator's list recommending (ii) |
| Q-A1-10 | Add `mineworld save fork --before <revision>` (A1-r) before any opt-in world ships? | **Recommend yes**; it never edits the original save. | new; recommended, not ruled |
| Q-A1-11 | Conversation with a retired partner ends at once (`conversation-ended`) rather than timing out? | **Recommend end at once.** | new; recommended, not ruled |
| Q-A1-12 | Remains: presence removes the retired Person from every Place; perceivable remains are a later deathcare pack's own entity? | **Recommend yes**, as settled jointly with #688 (J-3); FR-1. | new; recommended, not ruled |
| Q-A1-14 | Versioning rule | **Recommend, following (ii):** bump `SystemVersion` on any persisted-declaration or reachable-behaviour change; a handler-body-only change needs no bump until the first retirer pack ships, then always (A2); a new emitted/subscribed type always bumps (A3). No `lifecycle_version`. | changed (follows Q-A1-9); recommended, not ruled |
| Q-A1-13 | Two non-persisted stances, `unaffected` (no state about the entity) and `retains` (per-entity state kept as history, no Process), both checked by `StanceStale`? | **Recommend yes** (B3; persona, naming, appearance retain); stances stay non-persisted under (ii). | new; recommended, not ruled |
