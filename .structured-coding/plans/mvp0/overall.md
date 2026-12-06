# Overall — MVP-0 "Composable Worlds"

**Effort ID:** `mvp0`
**Lifecycle:** `DRAFT — AWAITING OPERATOR AGREEMENT`
**Authority:** this document is the top-level plan for the effort. Step documents refine it;
PR documents refine those. A lower document never silently overrides this one.
**Repository:** `/Users/yuema137/MineWorld`, branch `main`, base commit `75e1d2b`
**Remote:** none configured (see D-9)

**Revision 2026-09-25 (material scope change, operator-instructed).**
`docs/ENGINEERING_RULES.md` was added, promoting an embodied 3D client to a required architecture
target with its own reference demo. Consequences recorded in this document: the 3D reference client
leaves the non-goal list, S2 and S6 gain the spatial contract and the two-scale movement model,
S12 becomes Demo A, a new step S14 delivers Demo B, `AC-13` and `AC-14` join the coverage map, and
risks R-7 and R-8 are added. `AC-1` remains the effort's primary criterion. PR 01, currently
frozen and in execution, is unaffected — see §7.

Binding specifications, which this plan implements and may not contradict:
[`docs/MVP.md`](../../../docs/MVP.md) ·
[`docs/ENGINEERING_RULES.md`](../../../docs/ENGINEERING_RULES.md) ·
[`docs/CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) ·
[`docs/ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md) ·
[`docs/MODULE_SPEC.md`](../../../docs/MODULE_SPEC.md) ·
[`docs/NETWORKING.md`](../../../docs/NETWORKING.md) ·
[`docs/ENGINEERING_STANDARDS.md`](../../../docs/ENGINEERING_STANDARDS.md) ·
[`CLAUDE.md`](../../../CLAUDE.md)

---

# 1. The effort and its observable outcome

Deliver MVP-0 as specified in `docs/MVP.md`: a headless-first, server-authoritative kernel
plus enough independently installable systems to prove the project's frozen top-level
criterion.

> **Materially different games can be constructed by composing the same core entities with
> different independently installable interaction systems, without modifying the kernel.**

The effort is complete when all fifteen acceptance criteria `AC-1 … AC-15` in `docs/MVP.md` §9
hold, each demonstrated by an automated, repeatable test rather than by inspection — except
`AC-14`, whose embodiment claim is demonstrated by actually running the 3D client
(`ENGINEERING_RULES.md` §19: rendering work is not validated by inferring it from server tests).

**Two delivery milestones (operator ruling 2026-12-05).** MVP-0 is accepted in two milestones over
one shared core: **MVP-0A, social simulation** (headless Market Town) and **MVP-0B, town game** (the
playable 2D/3D town, which is MVP-0A plus presentation and a player). `docs/MVP.md` §13 defines both
acceptance lists; the ruling is recorded at the end of this document. The split orders delivery and
operator acceptance; it removes no criterion above, and the effort is complete only when both
milestones are accepted and every criterion holds.

The worlds are meant to be played from inside, not watched. A world that satisfies every
simulation criterion and cannot be walked through has failed the product north star
(`ENGINEERING_RULES.md` §1).

The single decisive outcome, restated as an executable claim:

```text
worlds/social-cafe   (movement, conversation, relationships, group_activity)
        + install inventory, item_transfer, economy, employment
        + change world configuration
        = worlds/market-town

with a diff that touches only  systems/  and  worlds/
and no change to  kernel/, contracts/, controllers, or the renderer
```

ARC-35 makes this measurable. The operator approved it on 2026-10-07.

- **The transformation** is the merges of PR 11d and PR 11e. Those merges may touch only
  `systems/**` and `worlds/**`, plus `Cargo.lock` path packages under `systems/` and Markdown
  documentation.
- **The precursors** are 11a–11c. They add framework capability before the transformation, and a
  scan proven to bite holds them to naming no market concept.
- **Installing a pack is static.** It means a pack directory, two lines in `systems/installed`, and
  a rebuild (ARC-33). Installing without a rebuild is ARC-8 and is outside MVP-0.

## Non-goals for this effort

Out of scope, and not to be smuggled in:

```text
romance, children, health, crime, combat, vehicles
property market, education, construction, business ownership
complex interiors, travel between cities
Unreal adapter, photorealistic fidelity, art production
Postgres backend, gateway / multi-worker deployment, Kubernetes
matchmaking, global accounts, server browser
relay / NAT-traversal service
WASM plugin sandbox
Phase 2 world creator GUI, Phase 3 registry, Phase 4 public worlds
```

Each is a later System Pack, client, or phase. None of them may require a kernel change to
become possible later — that is precisely what this effort tests.

Two of those exclusions are now conditional rather than absolute. `travel between cities` stays
out of the MVP as a *system*, but the spatial model designed in S2 and S6 must not preclude it:
walking across a room and travelling between towns are two scales of one model
(`ENGINEERING_RULES.md` §6). Visual fidelity stays out, but the 3D *client* is in — Demo B is
judged on embodiment and interaction correctness, explicitly not on graphics.

---

# 2. Binding constraints carried from the specifications

Restated here because every step is judged against them:

1. Invariants `INV-1 … INV-15` (`docs/CORE_CONCEPTS.md` §2) are structural requirements, not
   review preferences. Where a compile-time expression of an invariant is available, prefer it
   to a runtime check, and prefer a runtime check to a convention.
2. The kernel contains no domain semantics (`INV-12`). Steps S1–S7 must not learn what a job,
   money, hunger, or sleep is.
3. Single-writer rule (`INV-7`): a system writes only components it owns; cross-domain effects
   travel as events.
4. Headless, deterministic, model-free core (`ENGINEERING_STANDARDS.md` §§22–24). **No language
   model is attached before S7 completes.**
5. Integration-first validation (§§17–20): a step is validated by a realistic path
   (create world → load system → act → emit → persist → restart → verify), not by constructors.
6. Rust by default for kernel, systems, persistence, networking, server (§3).
7. Change-amplification test (§8): if a step forces edits across unrelated modules, stop and
   raise an architecture question instead of pushing through.
8. `ENGINEERING_RULES.md` §§1–12 are binding. Two questions gate every spatial or interaction
   contract in this effort **before it merges**: can it support a Minecraft-like embodied 3D
   client without redesigning the kernel (§11), and can 2D and 3D use the capability without
   duplicating game logic (§9, §22)? A "no" returns the contract to design.
9. No mesh, animation, physics, skeleton, camera, scene tree, or navmesh concept enters a generic
   contract (§12). The headless server and the 2D client remain fully valid implementations.
10. `REUSE_POLICY.md` is binding. Every step asks what the ecosystem already provides before
   writing infrastructure, and records the answer in [`docs/DECISIONS.md`](../../../docs/DECISIONS.md)
   whether it adopts or declines. Dependencies selected so far: `DEP-1` purpose-built component
   store, `DEP-2` `rusqlite`, `DEP-3` `tokio`/`axum`, `DEP-4` Godot 4.7, `DEP-5` `serde`,
   `DEP-6` purpose-built discrete-event queue (implemented in S4).
11. Clients report intent; systems decide. Rejections are semantic —  `Unavailable`, `Busy`,
   `TooFarAway`, `PermissionDenied`, `NoSupportedInteraction` — and are produced by the owning
   system, never by a renderer (§§4, 7–8).

---

# 3. High-level steps

Each step is one or more PRs. Steps S1–S7 are the pre-model foundation and run strictly in
order. Later steps are stated at broad scope deliberately; they are detailed only when the
merged code that precedes them exists (`CLAUDE.md` §3, "detail one step ahead").

### S1 — Entity and Component contracts

*Corresponds to the operator's commit 2.*

- **Output:** the contract layer for identity and state: `EntityId`, `EntityType`, `Tags`,
  `LifecycleState`, `Metadata`; distinct newtypes for `PersonId`, `PlaceId`, `ItemId`,
  `OrganizationId`, `EventId`, `ActionId`, `ProcessId`, `SystemId`, `WorldTime`; component
  declaration with its owning system, versioned schema, and typed data; the typed `Relation`
  edge.
- **Depends on:** nothing merged; D-4, D-5 and D-7 are resolved (§5).
- **Acceptance checkpoint:** a test constructs all four entity types, attaches a component
  declared by a stub system, and reads it back; passing a `PlaceId` where a `PersonId` is
  required fails to compile (demonstrated by a compile-fail test); `cargo fmt`, `cargo check`,
  `cargo clippy -D warnings` clean on the new workspace.
- **Adversarial criterion:** an attempt to represent a component with an untyped map, or an
  entity whose semantics live outside a component, must be visibly impossible in the API.

### S2 — ActionIntent, Event, Observation and Spatial contracts

*Corresponds to the operator's commit 3, plus `Observation` (D-3) and the spatial contract (D-10).*
**Design:** [`step-02-action-event-spatial-contracts.md`](step-02-action-event-spatial-contracts.md)
— approved 2026-09-25 under the autonomous authorization above.

- **Output:** `ActionIntent`; `ActionResult` with `Accepted` / `Rejected(reason)` /
  `ActionUnavailable`, the reason set covering `Busy`, `TooFarAway`, `PermissionDenied`,
  `NoSupportedInteraction`; the `Event` schema with all ten fields of `CORE_CONCEPTS.md` §11,
  including `CausedBy`, `Visibility`, `Provenance`; the `Observation` envelope; **and the generic
  spatial contract** — a semantic position reference (`Cafe.Counter`), an optional continuous
  local position and orientation that a client may supply and the server treats as authoritative
  state rather than geometry, and the per-action declaration of spatial requirements (same
  `Place`, interaction radius, line of access, target available) that a System states and no
  renderer evaluates.
- **Depends on:** S1.
- **Acceptance checkpoint:** serialization round-trips for every contract type; a table-driven
  test shows an intent naming an unprovided action resolving to `ActionUnavailable` (`INV-10`);
  an event cannot be constructed without `CausedBy` provenance (`INV-15`); an action can declare
  "requires proximity" and "requires no proximity" and both round-trip; a continuous position is
  representable without importing any engine concept.
- **Adversarial criterion:** no code path can turn an `ActionIntent` into state without passing
  through an `Event` (`INV-2`); the spatial types contain nothing a 2D-only client would need and
  a 3D client could not use, and nothing a 3D engine would recognize as its own
  (`ENGINEERING_RULES.md` §§11–12).

### S3 — System interface and registry

*Corresponds to the operator's commit 4.* Split into two PRs — kernel world state with
ownership-gated writes, then the System interface and dispatch over it. **Design:**
[`step-03-kernel-and-systems.md`](step-03-kernel-and-systems.md), PR 03a frozen.

- **Output:** the `System` declaration of `CORE_CONCEPTS.md` §13 (id, version, dependencies,
  owned components, provided actions, emitted and subscribed events, configuration schema,
  migration schema); the registry that resolves dependencies and enables/disables systems; the
  mechanism that enforces single-writer component access.
- **Depends on:** S1, S2.
- **Acceptance checkpoint:** two stub systems are registered; a system writing a component it
  does not own is rejected — at compile time if the chosen design permits, otherwise at runtime
  with a named error and no partial mutation; the registry refuses to enable a system whose
  declared dependency is absent, naming it; disabling a system removes its provided actions from
  dispatch.
- **Adversarial criterion:** the enforcement must not be bypassable by an ordinary API user who
  is not deliberately subverting it. If the chosen design leaves a bypass, record it and raise
  it — this is the step where the composability claim is either made real or lost.

### S4 — World clock, scheduler, and Process

*Corresponds to the operator's commit 5.* **Design:**
[`step-04-clock-scheduler-process.md`](step-04-clock-scheduler-process.md), frozen; implemented as
PR 06 (GitHub #20), ready for operator review — see §7.

- **Output:** `WorldTime`; the discrete-event / semantic-tick scheduler; process lifecycle with
  interruption *requests* routed to the owning system; event delivery to subscribers.
- **Depends on:** S3. Needs D-6.
- **Acceptance checkpoint:** a seeded run produces an identical event sequence on repeat
  (`AC-12` in the small); a process receiving an interruption request ends only through its
  owner's decision (`CORE_CONCEPTS.md` §10); event ordering under simultaneous timestamps is
  deterministic and documented.

### S5 — Persistence and event sourcing

*Corresponds to the operator's commit 6.*

*Design:* [`step-06-persistence.md`](step-06-persistence.md), frozen 2026-09-30, PR 07.

- **Output:** `PersistenceBackend` trait and `SqliteBackend`; append-only semantic event log;
  the input journal; periodic snapshots; `snapshot + journal tail` reconstruction verified against
  the event log; save manifest.
- **Depends on:** S4.
- **Acceptance checkpoint:** run N ticks → persist → kill the process → restart → state and
  event-log head are identical (`AC-6`); re-executing the journal from genesis reproduces the event
  log byte for byte and the same state; a snapshot plus its journal tail reproduces the same state as
  full re-execution.
- **Adversarial criterion:** no state exists that re-executing the journal cannot reconstruct, and
  no reconstruction is accepted whose re-executed facts differ from the logged ones. State that is
  only reachable by having been in memory is a defect, detected as a replay divergence.
- **Reworded 2026-09-30 (`ARC-25`).** This entry read "replaying the event log from empty
  reproduces the same state". The S5 audit showed that literal fact replay is incompatible with the
  merged System contract — `react`, `wake` and `interrupt` write state *and* return further
  emissions, `resolve` may write, and process wakes are driven by time rather than by facts — so
  reconstruction re-executes the recorded inputs and the event log is the byte-for-byte check on it.

### S6 — First real systems: time, places, movement

*Corresponds to the operator's commit 7.*

- **Output:** the smallest system set that makes a world do something observable: place
  occupancy and the `move` action. `MovementSystem` decides whether a step is legal and states
  presence's `Arrived` fact; **presence** owns location and states `PersonEnteredPlace`, because
  occupancy is presence's state (`ARC-26`; reworded after step-07 Q5). `MoveIntent`,
  authoritative spatial state, and rendered movement stay distinct, with room for a travel
  `Process` at the larger scale without implementing one (`ENGINEERING_RULES.md` §6). The old
  `arrive` action is retired, since it bypassed every distance rule.
- **Depends on:** S5.
- **Acceptance checkpoint:** `move` intent → validate → resolve → event → occupancy change,
  persisted and reloaded; disabling `MovementSystem` makes `move` return `ActionUnavailable`
  with no change to any other module (first real evidence for `AC-2`); a movement rejected for
  distance returns `TooFarAway` from the system, decided server-side.

### Artefact note, from S7 onward

**Artefact note (`ARC-6`).** From S7 onward every step produces something a person can *run*, not
a library another step will use. S7 is where `mineworld` becomes a real command:
`create`, `validate`, `run`, `inspect`. S11 makes `mineworld server <world>` the hosted runtime;
S12 and S14 produce `mineworld-2d` and `mineworld-3d` as programs, however they end up packaged.

### S7 — Headless demo: World Pack loading and rule controller

*Corresponds to the operator's commit 8. This step closes the pre-model foundation.*

- **Output:** World Pack loader with schema validation (`world.yaml`, `people/`, `places/`);
  `RuleController`; `mineworld run <world> --headless --seed <n> --days <n>`.
- **Depends on:** S6.
- **Acceptance checkpoint:** a seeded rule-based world runs hundreds of simulated days with no
  renderer and no model (`AC-11`); the same seed reproduces the run exactly (`AC-12`); a
  mid-run restart continues correctly (`AC-6` end to end); every state change in a sampled
  window traces to an intent, a process, or a system event (`AC-9`).

### S8 — Social Café system set

- **Output:** `conversation`, `relationships`, `schedule`, `group_activity` System Packs;
  `worlds/social-cafe` World Pack with the MVP population of `docs/MVP.md` §3.
- **Depends on:** S7.
- **Acceptance checkpoint:** a headless seeded run produces conversations, relationship-value
  changes, and group activities; an objective biography for a Person is derived from the event
  log and matches the events that produced it.

### S9 — Market Town and the AC-1 composability proof

- **Output:** `item`, `inventory`, `item_transfer`, `economy`, `employment` System Packs;
  `worlds/market-town`; the automated composability test.
- **Depends on:** S8.
- **Acceptance checkpoint (the primary criterion of the whole effort):** `market-town` is
  produced from `social-cafe` by installing systems and changing configuration, and the test
  asserts mechanically that the change set touches only `systems/` and `worlds/` — no
  `kernel/`, no `contracts/`, no controller, no renderer (`AC-1`).

### S10 — Cognition layer *(reduced for MVP-0)*

**Scope decision, 2026-09-25.** The finish line is two playable demos sharing one semantic path,
and no part of it requires a language model: the operator's own direction is that LM integration
is not the MVP's architectural centre and must not delay validating the world infrastructure, and
that deterministic controllers are what stable integration testing should use. So MVP-0 delivers
the **controller abstraction with `HumanController` and `RuleController`**, plus perception and
`Observation` production, which the clients genuinely need. `LMController` over Ollama and one
OpenAI-compatible endpoint, subjective memory, and hierarchical biography compression move to
MVP-1.

Consequences recorded honestly rather than quietly: `AC-4` (swapping the model backend changes no
World Pack) and `AC-10` (bounded context after 100 simulated days) are **deferred with S10's LM
half**, since neither can be demonstrated without a model. They remain MVP acceptance criteria;
they are simply not gates on the demo finish line the operator set. Every other criterion stays
in MVP-0.

Original scope, retained for MVP-1:

- **Output:** perception producing `Observation`s; subjective memory; hierarchical biography
  compression L0–L3 with retained Event IDs; `LMController` over Ollama and one
  OpenAI-compatible endpoint; asynchronous cognition workers with mandatory revalidation;
  cognition budgets; recorded and replayable model outputs.
- **Depends on:** S7 (technically), S8 (for anything worth thinking about).
- **Acceptance checkpoint:** swapping the model backend changes no World Pack (`AC-4`); after
  100 simulated days a character's context stays bounded while event provenance is retained
  (`AC-10`); the full core test suite still passes with no model reachable (§24).

### S11 — Server and networking

- **Output:** the server process: HTTP control plane, WebSocket observation streams and intent
  submission, invite-token plus nickname authentication, multi-client sessions, admin client
  surface.
- **Depends on:** S7; meaningful with S8.
- **Acceptance checkpoint:** simulation continues while clients disconnect and reconnect
  (`AC-3`); a human takes over an existing NPC with biography, relationships, inventory and
  employment intact (`AC-5`); several clients inhabit one world and interact with the same NPCs
  (`AC-7`); a message asserting state rather than requesting an action is rejected (`INV-9`).

### S12 — Demo A: 2D reference client

- **Output:** the reference top-down 2D client, reading observations and submitting intents. It
  is a permanent integration testbed, not a mock UI to be discarded once 3D exists
  (`ENGINEERING_RULES.md` §2).
- **Depends on:** S11.
- **Acceptance checkpoint:** the client renders the world and drives a human-controlled Person;
  killing the client leaves the simulation running (`AC-3` end to end); no simulation contract
  changed to accommodate the renderer (`INV-5`, `INV-14`); it demonstrates the Demo A list in
  `docs/MVP.md` §7.1 — multiple Persons, places, movement, conversation, relationships, basic
  items, basic group activity, persistence, human and agent controllers, multiplayer.

### S13 — Deployment parity and layered CI

- **Output:** Dockerfile and container run; the four CI layers of
  `ENGINEERING_STANDARDS.md` §16 — fast structural checks, core integration tests, scenario
  tests, long-running stability.
- **Depends on:** S11. The repository now exists (`D-12`), so this step keeps the CI workflow files and the container work only.
- **Acceptance checkpoint:** the same World Pack runs on the laptop and in the container with no
  semantic difference, demonstrated by identical seeded event sequences (`AC-8`); CI runs the
  layers on the right triggers.

### S14 — Demo B: 3D walking world

- **Output:** the embodied first-person reference client: movement, camera and look controls,
  collision and basic navigation, a walkable environment, an enterable `Place`, physically
  represented NPCs, spatial targeting, and interaction with at least one object. Low fidelity is
  expected and acceptable.
- **Depends on:** S11, and on the spatial contract from S2 having survived the §11 gate.
- **Acceptance checkpoint:** `AC-14` — a player walks through the environment, enters a `Place`,
  approaches an NPC, spatially initiates a conversation, and interacts with an object, with all
  state server-authoritative; and `AC-13` — the `Talk` this produces is the *same*
  `ActionIntent`, resolved by the same system, as the one Demo A produces by clicking. Validated
  by actually running the client (`ENGINEERING_RULES.md` §19).
- **Adversarial criterion:** no business rule exists in either client. Removing the 3D client
  changes no system, and the diff that added it touches no kernel contract. If the two clients
  needed separate rule implementations, the architecture is wrong (§9).

### S15 — Bodies and physical interaction *(inserted 2026-10-07, operator requirement)*

**Design:** [`step-11-bodies.md`](step-11-bodies.md). People never pass through each other or through
walls; walking nudges people and pushes loose objects aside; people can kick, throw and shove. Presence
resolves every arrival before recording it, through an `ArrivalResolver` seam carried by `installed!`
(`ARC-39`, a framework precursor proven with a synthetic resolver); a `bodies` System Pack on Rapier
(`DEP-13`) is the first resolver. The 3D client collides with people and reconciles on difference (Jolt,
`DEP-14`). No kernel or contract change; the log holds only true arrivals.

- **Depends on:** S9 complete (11f merged). **Feeds:** S14 (`AC-14` collision and object interaction),
  S12 (the same three actions).
- **Acceptance checkpoint:** with no resolver installed, existing worlds' facts are byte-identical; after
  every request of a seeded 30-day run with bodies, no two people in one place are closer than 595 mm,
  every nudge is at most 310 mm and every chain at most two generations; a person walking into a box
  moves it; kick, throw and shove are resolved server-side and replay byte for byte after SIGKILL, on
  arm64 and on x86_64; removing `bodies` makes the three actions unavailable and changes nothing else.

Applied in the S9 closeout from `step-11-bodies.md` §12.1. The step design is `DESIGN FROZEN
(2026-10-07)`, revision 1, with PRs 12a–12e; S15 precedes S14 (step-11 §12).

### S26–S33 — steps added 2026-10-14 and 2026-10-15 *(entries added 2026-10-15, S33 approval)*

Each step has its own document; the document is the authority, and this list only places it in the effort.
All are MVP-0. S29–S33 are release-blocking under the operator's principle of 2026-10-15,
"我们要发布就得把这些功能全部做好" (every requested feature is done before the public release).

| Step | Document | Lifecycle | Scope in one line |
| --- | --- | --- | --- |
| S26 | [step-26-cast.md](step-26-cast.md) | STEP DESIGN FROZEN 2026-10-14; amendment APPROVED 2026-10-15 | every person built with the protagonist's pipeline and standard; the `appearance` pack and the cast binding |
| S27 | [step-27-agent-players.md](step-27-agent-players.md) | STEP DESIGN FROZEN 2026-10-14 | agents as first-class players, starting with an MCP adapter |
| S28 | [step-28-shared-memory.md](step-28-shared-memory.md) | STEP DESIGN FROZEN 2026-10-14 | shared, access-controlled, modular memory |
| S29 | [step-29-station-landmark.md](step-29-station-landmark.md) | APPROVED 2026-10-15 | every town's train station and signature landmark; after Milestone F, before the first public release |
| S30 | [step-30-person-attributes.md](step-30-person-attributes.md) | APPROVED 2026-10-15 (amended the same day); S30-a and S30-b PR designs FROZEN 2026-10-15 (#234); S30-a's specifications and records (`ARC-120` … `ARC-126`, `DEP-66` … `DEP-68`) in review | person attributes and dependency-aware population sampling; S30-a … S30-k all MVP-0 and release-blocking (step-30 §13.2, RR-S30-2) |
| S31 | [step-31-wealth-prices.md](step-31-wealth-prices.md) | APPROVED 2026-10-15 | wealth, seller-set prices, the notice board and the price reporter |
| S32 | [step-32-wardrobe.md](step-32-wardrobe.md) | APPROVED 2026-10-15 | changeable hair and clothing, starting outfits, buying clothes; the modular cast route; S32-p (wardrobe pilot) PR design FROZEN 2026-10-15 ([`pr-s32p-wardrobe-pilot.md`](pr-s32p-wardrobe-pilot.md), #231), implementation awaits the tooling on main |
| S33 | [step-33-lakeside-3d.md](step-33-lakeside-3d.md) | APPROVED 2026-10-15 | the Lakeside world in 3D: Lake Cuyamaca setting and far field, the pier landmark and the halt, interiors, sit points, its own cast, `3d-lakeside.pck`; after Milestone F's checklist |

**S26 and S30 (2026-10-15, step-30 §§10, 15.6).** S26 casting switches from its interim Python sampler to
S30's `mineworld attributes resolve --json` in S30-g. That switch depends on S26-cast having merged; it does
**not** block S26-cast's own merge.

**Re-ruling recorded (2026-10-15, S33 Q-S33-10).** Lakeside's own 3D world is MVP-0 and release-blocking. This
supersedes Q-S26-1's "Lakeside's 3D cast is MVP-1" and S29 §11.2's "Lakeside in 3D comes with 16f (MVP-1)".

**16f placement (2026-10-15, S33 Q-S33-4).** 16f — the 3D client reads a Presentation Pack and builds places
from disclosure — is **MVP-0**, as QPL-17 ruled (§5 "Physics list", decision 3). Step-29 §11.2 and RL-e0
SD-FF-7, which call it MVP-1, are superseded on this point. **S33-c is 16f's seed:** it builds 3D world
selection and the per-world depiction seam bound by tag (`ARC-144`); 16f's own design generalises that seam
to depictions loaded from a Presentation Pack and walls built from disclosure.

**Required follow-up before release (2026-10-15, S33 Q-S33-6).** A `posture` System Pack step — sitting and
standing owned by the server, with `sit`/`stand` for humans, NPCs and agents, disclosed to every observer, in
every world — is a **required, release-blocking** step, not optional. Its record id is `ARC-147` (reserved);
its step document is still to be written and assigned by the primary session.

### The `AC-13` harness — proven, 2026-09-25

The mandatory cross-renderer test now has a mechanism rather than an intention, demonstrated on
throwaway clients before any real one exists:

```text
2D client:  click Alice                              ─┐
                                                      ├─► identical ActionIntent ─► one system
3D client:  walk near Alice → look at her → press E  ─┘
```

Both clients submitted `{action_type: "talk", actor: "person:player", target: "person:alice"}`.
The server recorded each verbatim, tagged only by which client sent it, and compared them:
identical.

**Corrected 2026-09-26.** That proof used a stripped-down intent, so "byte identical" held for it
and does not hold for the real contract — `docs/MVP.md` §9 now states the criterion as an
identical *semantic core*. PR 04 narrowed the gap further: with `ActionRequest`, a client no
longer invents an `action_id` or an `issued_at`, so of the three fields that legitimately
differed, only `actor_location` remains — and that one differs by design, because a 2D client
that models no position sends none. The outcome — accept, or `TooFarAway`, or `Unavailable` — was decided by the server
alone; neither client evaluated distance, availability or permission.

The harness for S12/S14 follows from that: the server records submitted intents with a client
tag, and the acceptance test asserts equality of the two recordings. What must differ between
renderers is only acquisition — a click versus a camera ray. What must not differ is everything
after it.

### Critical-path reorder, 2026-09-26 — a vertical slice before more layers

The steps as numbered build the runtime bottom-up and reach three live windows only at S14. That
ordering delays the project's most informative moment for no dependency reason. `AC-15`'s minimal
form does not need the scheduler, durable persistence, the economy or any LM: it needs dispatch
(done), a thin conversation system, enough perception to see who is present, a server, and two
clients.

So after PR 03b merges, the next effort is a **vertical slice** — the thinnest possible everything
— aimed squarely at:

```text
Terminal 1:  mineworld server worlds/social-cafe
Terminal 2:  mineworld-2d
Terminal 3:  mineworld-3d
```

alive at once, with one Alice between them. S4 (scheduler), S5 (durable persistence), S9 (Market
Town) and the rest then thicken a system that already runs end to end, rather than being
prerequisites to seeing it run at all. The composition axis (`AC-1`) is unaffected and follows the
slice.

This is a sequencing change, not a scope change: every acceptance criterion stands.

### S5V — the vertical slice *(inserted 2026-09-26, ahead of S4)*

**Design:** [`step-05-vertical-slice.md`](step-05-vertical-slice.md), frozen. Four PRs taking the
project to three live windows and one Alice, since `AC-15`'s minimal form needs dispatch, a thin
conversation system, perception, a server and two clients — and nothing from S4, S5 or S10.

### Cross-cutting, delivered with the step that first needs them

```text
tools/world-validator   with S7 — delivered as `mineworld validate` (S5V/05c); no separate tool
tools/replay            with S5 — delivered as `mineworld replay` (S5)
tools/inspector         with S8 — delivered early as `mineworld inspect` (S7, with the AC-9 check)
tools/benchmark         with S13
sdk/rust, sdk/python    with S10 (Python) and S9 (Rust pack authoring)
```

---

# 4. Requirement coverage

Every operator-required outcome has a home. Nothing leaves this effort except by an explicit
scope decision.

| Requirement | Step |
| --- | --- |
| `AC-1` composability (primary) | S9 |
| `AC-2` modularity | S6 first, confirmed in S9 |
| `AC-3` renderer independence | S11, end-to-end in S12 |
| `AC-4` cognition independence | S10 |
| `AC-5` controller independence | S11, with S10 |
| `AC-6` persistence | S5, end-to-end in S7 |
| `AC-7` networking | S11 |
| `AC-8` local/cloud parity | S13 |
| `AC-9` causality | S2 and S4, verified in S7 |
| `AC-10` bounded cognition context | S10 |
| `AC-11` headless stability | S7 |
| `AC-12` determinism | S4, verified in S7 |
| `AC-13` 2D / 3D semantic parity | S14, against the client delivered in S12 |
| `AC-14` embodiment | S14 |
| `AC-15` one world, many windows | S14, against S11's server with S12's client also connected |
| `AC-16` agent-native play | S27 |
| `AC-17` creator onboarding | S25 |
| `AC-18` persistent, coherent, modular memory | S28 (with S24) |
| `AC-19` pluggable evolution, decisions and forgetting | S24 |
| `AC-20` one standard for every character | S26 |
| Milestone MVP-0A, social simulation (`docs/MVP.md` §13.3, A-1 … A-9; operator ruling 2026-12-05) | [`trial-a-social-sim.md`](trial-a-social-sim.md); the mechanisms of S7–S10, S35, FE and the dialogue + memory PR-B (#565) |
| Milestone MVP-0B, town game (`docs/MVP.md` §13.4, B-0 … B-5; operator ruling 2026-12-05) | [`mvp-trial-checklist.md`](mvp-trial-checklist.md); S12, S14, S26, S34 (#608), S26-ac (#658), the neck refit and the trial bundle |
| Commit sequence 2–8 (`docs/MVP.md` §12) | S1 → S7, in order |
| Sample worlds as integration fixtures (§21) | S8, S9, maintained thereafter |
| Layered CI (§16) | S13, with fast checks introduced in S1 |
| Playable-world north star (`ENGINEERING_RULES.md` §1) | S12 and S14; gated continuously from S2 onward by the §11 review question |
| Operator requirement 2026-10-07: bodies do not interpenetrate; nudge, push, kick, throw | S15 |
| Operator requirement 2026-10-15: many person attributes, user-defined attributes, distributions chosen by data, an optional MatrAIx backend (`AC-S30-1` … `AC-S30-17`) | S30 (S30-a … S30-k) |

---

# 5. Decisions

Resolved by the operator on 2026-09-25, in the planning session that produced this document.

| ID | Decision | Resolution |
| --- | --- | --- |
| **D-4** | Contract representation. | **Rust types first.** `mineworld-contracts` holds the single source of truth as Rust types. Protobuf is introduced at the first real cross-language boundary (S10 Python cognition, S11/S12 Godot) and is mirrored from those types. `ARCHITECTURE.md` §13 is amended to record this route in the PR that first writes contracts. |
| **D-5** | Component storage. | **Purpose-built typed store**, now recorded at project level as [`DEP-1`](../../../docs/DECISIONS.md) with the full comparison the reuse policy requires: ECS handles are mostly unstable across save/load, archetype storage optimizes an iteration profile MineWorld does not have, and `&mut World` access would reduce `INV-7` to a convention. |
| **D-7** | Rust layout. | **One Cargo workspace at the repository root**, crates `mineworld-contracts` (`contracts/`), `mineworld-kernel` (`kernel/`), `mineworld-system-*` (`systems/<name>/`), `mineworld-server` (`server/`), `mineworld-cli` (`tools/cli/`). Crate boundaries make the one-way dependency rule compiler-checked rather than review-checked. |
| **D-9** | Publication endpoint. | ~~Local-only until S13.~~ **Superseded 2026-09-26 by `D-12`.** |
| **D-12** | Publication endpoint, revised. | **Remote from now on.** `git@github.com:yuema137/MineWorld.git` exists; `main` and the in-flight branch are pushed. The operator is enabling branch protection on `main`, so from here every change reaches `main` through a pull request. Execution contracts change accordingly: **branch push is authorized**, **PR creation is authorized**, and **merge still requires explicit operator authorization** — protection makes that a mechanism rather than a promise. Remote CI becomes possible earlier than S13 planned, so S13 keeps only the workflow files and container work. |
| **D-3** | Whether S2 includes the `Observation` contract. | **Included in S2.** `RuleController` in S7 needs observations, and defining the controller-facing triple (`ActionIntent`, `Event`, `Observation`) together prevents `INV-13` from being retrofitted. Recorded as a planning decision; raise it when agreeing to this document if you disagree. |
| **D-1** | License. | **MIT stays.** Operator decision 2026-09-25. Revisit only before publication in S13 if the patent-grant argument becomes material. **Revisited 2026-10-08, before publication: MIT kept.** The patent argument was found not material: the pre-publication audit read the licence of all 183 crates in `Cargo.lock` and found none that requires Apache-2.0 outbound (every Apache-2.0 crate is dual-licensed with MIT or is Apache-only and compatible with an MIT project), no copyleft-only and no non-OSI dependency; Apache-2.0's patent grant protects users against patent claims by contributors, and the history has one human author and no outside contributions, so there is no such claim for it to guard against today; and every bundled asset is CC0 or owned output, so nothing third-party needs Apache-2.0's terms. Revisit if outside contributions begin and a contributor's patents become a real question. **Publication decisions, operator, 2026-10-08:** (a) the Blender scripts that use `bpy` are licensed GPL-2.0-or-later in `clients/3d-spike/tools/blender/`, while the rest stays MIT ("这 7 个文件单独标 GPL"); (b) the institutional email that GitHub wrote into 61 web-merge commits becomes public with the repository, and history is not rewritten ("可以，不改历史"). Follow-up for the operator: enable GitHub's "Keep my email addresses private". |
| **D-2** | `ENGINEERING_STANDARDS.md` §16 wording. | **Fixed** to "The principle does not change:" — operator approved 2026-09-25. |
| **D-6** | Time model: fixed semantic tick versus a discrete-event queue. | **Discrete-event queue**, keyed by `(WorldTime, sequence)` with a monotonic sequence as the tie-break, at one-simulated-second granularity. Idle time is skipped rather than ticked, which is what makes `AC-11`'s hundreds of simulated days cheap. Recorded at project level as [`DEP-6`](../../../docs/DECISIONS.md) with the comparison against existing crates. |
| **D-11** | How the reference clients are built and how their demos are verified, given that "actually run the renderer" must be mechanically possible. | **Godot 4.7.2 for both clients, as the frozen spec already names.** Installed and verified on 2026-09-25 to run headless and execute GDScript with stdout. Demo evidence comes from a scripted run that drives input and writes PNG frames, which are then inspected — not from compilation or from server tests. No deviation from `ARCHITECTURE.md` §13 is needed, and therefore no engine concept needs to enter a contract to make verification possible. **Proven end to end on 2026-09-25**, not assumed: a windowed run rendered through Metal on the host GPU, `get_viewport().get_texture().get_image().save_png()` returned `0`, and the resulting 640×360 PNG was read back and visually confirmed. The recipe is `godot --path <project>`, a `_process` counter that captures after a few frames and calls `get_tree().quit(0)`; `--headless` runs scripts and prints but renders nothing, so it is for logic checks only. |
| **D-10** | Whether an embodied 3D client belongs in this effort or a later phase. | **In this effort, as S14.** Operator instruction 2026-09-25 adding `docs/ENGINEERING_RULES.md` §§2–3, §10: 3D is a required architecture target, not a cosmetic renderer added later. This materially expands the effort; `AC-1` is unaffected. |

## Parallel build-out, 2026-10-08 (operator direction and decisions)

**Direction.** The operator asked for the rest of the framework to be built in parallel. In their
words: "多派一些subagent并行，早点把我们的整体计划框架都搭好…分别验收，然后整合" (send out more
subagents in parallel and get the overall framework in place early; accept each part separately,
then integrate).

They also gave a standing rule: "保持代码干净整洁，模块化，可插拔…对比多种实现方案" (keep the code
clean, modular and pluggable; compare several implementation options). Every design below carries a
reuse comparison of at least 2–3 real candidates plus "build our own", and a modularity section.

Six step designs were drafted at once:

| Step | Document |
| --- | --- |
| S11 | [`step-12-server.md`](step-12-server.md) |
| S12 | [`step-13-client-2d.md`](step-13-client-2d.md) |
| S13 | [`step-14-ci.md`](step-14-ci.md) |
| S14 + S15's 12e | [`step-15-demo-3d.md`](step-15-demo-3d.md) |
| S16 (new, Milestone E) | [`step-16-packages.md`](step-16-packages.md) |
| S10 (full) | [`step-17-cognition.md`](step-17-cognition.md) |

**Operator decisions, 2026-10-08:**

- **Repository: make it public now.** This replaces QS13-1's "private and free" path. It happens only
  after a pre-publication audit (secrets in all history, asset licences, D-1 MIT) reports clear.
  Once public, CI minutes are free and branch protection becomes possible, so D-12's "protection
  makes it a mechanism" becomes true at that point.
- **Milestone E: reading E-B2.** A new world, Lakeside, is composed from versioned packs. One of them
  is a third-party System Pack in its own public repository (`yuema137/mineworld-pack-fishing`),
  pinned by git revision. The framework version becomes 0.1.0. A registry, `.mwpack` and WASM
  stay out of scope. Accepting E-B2 accepts QSE-1 to QSE-4, QSE-6, QSE-8, QSE-9, QSE-11 and QSE-17
  as recommended, including the revision of ARC-33's sentence on out-of-repository packs.
- **2D client: isometric, as the accepted `town` style.** `MVP.md` §7.1's "top-down" is reworded
  accordingly. The map follows market-town's real street layout, not the spike's invented square
  (QS12-1, QS12-2).
- **Accepted as recommended:**
  - JSON stays the wire encoding for MVP-0; this supersedes D-4's timing, not its direction (QS11-1).
  - An invite is required even on loopback, and the server prints a ready join line (QS11-6).
  - Nicknames are not shown to other players (QS11-7).
  - Plain `ws://` is used on a LAN, with TLS at a gateway documented by S13 (QS11-14).
  - Hosted unoccupied seats are driven by the server and take initiative (QS12-11, R-S10-1).
  - The 3D visual defaults (QS14-4, -7, -8, -9, -11, -13, -15) are chosen by the primary session
    and judged by the operator when playing.
- **S10, the language-model half, is MVP-0's last step.** This reverses the 2026-09-25 deferral.
  AC-4, AC-10 and Milestone D are MVP-0 gates again. The parts that need no client start early; the
  operator demo waits for S12 and S14.
- **Also accepted as recommended:**
  - a local Ollama model, chosen by a spike against fixed criteria;
  - hosted paid endpoints are optional and operator-run only, never in CI;
  - a `persona` System Pack;
  - headless `run` never uses a model;
  - tests use recorded outputs and pass with no network (QS10-1, -2, -4, -5, -7, -14).

**Primary-session coordination rulings (binding on every step document above):**

1. **One owner per shared interface.**
   - S11 owns wire protocol revision 2. It must carry every requirement the other steps stated:
     - S12's R-S11-1 to R-S11-9, adding a `--time-scale` server option to S11-B, reported in
       `welcome`;
     - S14's R-S11-1 to R-S11-9, adding `acted_through` to the observation frame in S11-C;
     - S10's R-S11-1 to R-S11-8.
   - Where names differ, S11's names win: for example `seat_occupied`, with an explicit
     `take_over: true` join flag in S11-B.
2. **Event perception has one owner: S11-C.** S10's P1 is folded into S11-C. That covers the
   presence-owned audience function, the reliable cursor-resumable `perceived` stream with
   `cursor_unavailable` and `lagged`, and `mineworld perceived`. S11-C delivers both the
   per-observation `events` and that stream from the one function. S10 starts at P3.
3. **F-13 is fixed in S11-B,** by `RuleController::since(bind instant)`. S10's P2 is dropped unless
   S11-B's fix proves insufficient.
4. **The shared GDScript module `clients/protocol/mineworld` changes in this order:**
   - first, one shared-module PR carrying the read-only additions both clients asked for (S12's
     M-1 to M-3 and S14's M-1 to M-3, unified), owned by S14's 16b and landing before S11-A;
   - then S11-A, which adds the join credentials;
   - the readers for `events`, `perceived` and `acted_through` land with S11-C.

   No other PR edits the module.
5. **Digests.** Both towns' replay digests are re-baselined once, in S15's 12d. That re-baseline also
   includes S12's item names (R-PK-2, QS12-3) and any other content change queued for it.
6. **Decision-record numbers are assigned now,** replacing every placeholder:

   | Step | ARC | DEP |
   | --- | --- | --- |
   | S11 | ARC-40 to ARC-44 | DEP-14 to DEP-15 |
   | S12 | ARC-45 to ARC-47 | DEP-16 |
   | S13 | ARC-48 to ARC-49 | DEP-17 to DEP-19 |
   | S14 | ARC-50 to ARC-52 | DEP-20 |
   | S16 | ARC-53 to ARC-55 | DEP-21 to DEP-23 |
   | S10 | ARC-56 to ARC-60 | DEP-24 to DEP-27 |

   - S14's DEP-20 is Jolt, the record step-11 called "DEP-14".
   - S15 continues with ARC-39 notes and DEP-13.
   - A step that needs more numbers asks the primary session.
7. **PR numbering.** PR numbers are assigned at each PR's freeze. Step-local names (S11-A, 13a, 16a,
   E-a, P3) stay as working names.
8. **Lanes that may run at once, each in its own worktree:**
   - S15: 12c → 12d → 12e.
   - S11: A → B → (C ∥ D) → E.
   - S13: 13a now → 13b after 12d → 13c.
   - S12: 13a now; R-PK-1 now; 13b after the shared-module PR; the rest after S11 and S15.
   - S14: the shared-module PR and 16a now; the rest as `step-15-demo-3d.md` §13 orders it.
   - S16: E-a now, rebasing over S15 and S11 as they land.
   - S10: P3 after S11-A; P4 and P5 after P3; the rest later.
9. **Freezes happen per PR.** Each step design below is frozen at step level. Each PR is detailed to
   the commit by its implementing session as its first, Markdown-only commit, and the primary
   session freezes it before code begins.
10. **Test hygiene.** The full suite leaves about 16 GB of scratch saves in `target/` (S13 audit).
    Every test must remove its own scratch data. One bounded PR fixes this after 12c merges.

## Framework, not demo: operator requirements, 2026-10-08

1. **What ships is a framework.** The operator's words:

   > "我们ship的需要是一个框架，大家可以按自己喜欢的画风，设定，enable不同的功能…大家可以加入自己的'physics list'，决定不同object之间的相互作用"

   That is: users choose their own art style and setting, enable the features they want, and supply
   their own "physics list" for how kinds of object interact. The design of interaction rules as
   content or pluggable code, together with a framework-wide pluggability audit, is being drafted as
   [`step-18-physics-list.md`](step-18-physics-list.md).
2. **The README presents the framework.** It states what MineWorld provides and what a user
   implements. It gives a playable demo first, then shows how to make your own world.
3. **The default demo covers every basic feature.**

   > "我们要保证提供一个已经可以玩的demo，然后其他的user也可以轻松方便做自己的。我们的demo里面应该把所有基本功能都cover"

   That is: ship an already-playable demo, make it easy for other users to build their own, and
   have the demo cover every basic function.

   **Acceptance, to be made executable before MVP-0 closes:**
   - One default demo world enables every System Pack the framework ships with basic features.
   - A coverage test lists every interaction those packs offer and shows that each one occurs in a
     scripted or headless run of the demo world.
   - The playable clients expose every one of those interactions through affordances.
   - Gaps known today:
     - the towns get bodies only in S15 12d;
     - `sleep` and needs do not exist (MVP §5);
     - `persona` arrives with S10;
     - a third-party pack arrives with S16.
4. **In-game settings.** The operator's words:

   > "增加设置功能，在游戏里可以修改设置。设置要包括基本的语言选择（目前支持英文和简体中文就行，英文是default），然后刷新率 分辨率之类的"

   That is: settings changeable in game, including language (English as default, plus Simplified
   Chinese), refresh rate, resolution and the like.

   **Requirement, binding on both reference clients (S12 and S14):**
   - An in-game settings menu with:
     - language: `en` by default, plus `zh-Hans`, covering all client UI text;
     - display: resolution, window or fullscreen, VSync, frame-rate cap (refresh rate);
     - basic input options.
   - Settings persist per user on the local machine.
   - Settings are presentation-only and never reach the server.
   - Settings are shared between the 2D and 3D clients through one client-side settings module.
     This is not the protocol module.
   - Translations live in the Presentation layer as standard translation files, so a user can add a
     language without code.
   - World content (names, dialogue) is not translated by this requirement.
   - A planning agent is to compare options (Godot `TranslationServer` with gettext `.po` versus
     CSV, Godot's `DisplayServer`/project settings, existing settings-menu addons) and propose the
     PR. It runs after S12 13a and S14 16a land, so it does not collide with them.

## One world, two views: client-parity rule (operator, 2026-10-08)

The operator wrote:

> "为什么现在2d和3d的场景并非一一对应？我们不是说好了吗，2d和3d只是视觉呈现方式，但是后端应该保持一样"

That is: the 2D and 3D scenes do not correspond one-to-one, but the agreement was that 2D and 3D
are only presentation and the backend stays the same.

The backend already is one: one server, one World Pack, one set of facts. The divergence is on the
client side:
- the 2D the operator saw was the unconnected spike, an invented quayside square that was never
  merged;
- the 3D slice is hand-built and draws 2 of the town's 6 places, with three doorways on blank walls
  and decorative townspeople who do not exist in the world;
- nothing enforces correspondence.

**Rule, binding on S12, S14 and S15 12e:**

1. **The server is the single source of layout.** Every place, doorway, wall/solid (`PlaceShape`),
   person and loose object a client shows comes from what the server discloses. A client may add
   decoration: art, props with no simulation meaning, lighting. It may not add or omit anything
   the world has.
   - The decorative townspeople are hidden whenever the client is connected (QS14-9).
   - Standalone mode is labelled as a showcase, not as the world.
2. **2D derives its layout from the disclosure.** 3D is authored art over the disclosed geometry, held
   to it by S14 16a's geometry probe (walls within 150 mm) and S14 16c's binding of every doorway and
   every place.
3. **A parity test, owned by S14 16e together with S12 13f.**
   - **Setup:** both reference clients join one running world. For one seed, each reports what it
     currently shows: places, doorways with destinations, people by id and name, loose objects by
     id, and available affordances.
   - **Check:** the two reports must be identical, apart from fields declared presentation-only.
   - **Mutation:** removing a doorway from one client's scene must make the test fail.
   - **Coverage:** this extends AC-13 and AC-15 from "same request" to "same world shown".
4. **Order of work:**
   - S12 13a (in implementation) already builds 2D from market-town's real street.
   - The rest lands with 12d (towns get geometry), 16c (all places and doorways in 3D) and 16e/13f
     (the parity test).

## Physics list and configurable rules (operator, 2026-10-08)

The step design [`step-18-physics-list.md`](step-18-physics-list.md) is frozen at step level and
numbered **S17 — Physics list**.

**Operator decisions:**

1. **S17's full scope is in MVP-0 (QPL-13).** It includes PL-a to PL-c and the PL-d demonstration:
   an `ice` interaction kind, a `fragile` consequence pack and `worlds/rink`. Its key test is that
   the commit installing `ice` and `fragile` leaves `systems/bodies` unedited. This is AC-1's
   physics counterpart. The operator plays a configured world after PL-c.
2. **Every pack's rule numbers become world-configurable, in MVP-0.**
   - This is a new step, **S18 — Configurable rules** (the audit's S-CFG, G-PL-4).
   - It covers, among others: inventory capacity, interaction ranges, relationship regard values,
     `MAX_STRIDE`, and consumption's food and drink categories.
   - Each value moves behind S17's `configure:` seam.
   - Defaults reproduce today's behaviour byte for byte.
   - S18 starts after S17's PL-a lands the seam.
3. **The 3D client reads a Presentation Pack and builds places from the server's disclosure, in
   MVP-0 (QPL-17, G-PL-1).**
   - This is a new S14 PR, **16f**, after 12e.
   - *(2026-10-15, S33 Q-S33-4)* 16f stays MVP-0; S33-c is its seed (see "S26–S33" in §3).
   - Walls, doors and places come from disclosed geometry, and art only decorates.
   - Changing the Presentation Pack changes the look.
   - Today's hand-built café becomes part of the default Presentation Pack.
   - This completes the "One world, two views" rule.
4. **Accepted as recommended:**
   - QPL-1: a list is data, never scripts. New behaviour comes from installed packs.
   - QPL-2: the generic `configure:` seam (ARC-PL-a), with `configure/<system>.yaml` typed by its
     owning pack.
   - QPL-12: resume is refused on configuration drift.
   - QPL-11: no runtime entity creation by a System in this step, because it needs a kernel change.
   - QPL-15: the README tagline drops "LM-native" and leads with "framework". README PR #68
     already does this.
   - QPL-4: the timing:
     - PL-a beside 12d, after S16 E-a, because both touch `installed!`/`worldpack`;
     - PL-b after 12d, beside 12e;
     - then PL-c and PL-d.

**Primary-session rulings:**

- QPL-3, -5 to -10, -14, -16, -18 to -20 are accepted as recommended.
- QPL-10's migration of presence's `resolution:` line to the generic extension form happens in PL-a,
  with no compatibility shim.
- **Decision numbers:**
  - S17 uses ARC-61 to ARC-63 and DEP-28. ARC-PL-a becomes ARC-61, ARC-PL-b becomes ARC-62,
    DEP-PL-a becomes DEP-28.
  - S18 uses ARC-64 to ARC-65.
  - S14's 16f uses its existing range, ARC-50 to ARC-52.
- **PRs are frozen one at a time,** as with every other step. 12d is unaffected by S17 and proceeds
  now. PL-b re-checks 12d's re-baselined digests.

## The World Interaction List (operator, 2026-10-08)

The operator clarified that the "physics list" means interactions between **any** virtual objects,
not only physical law:

> "我们这里说的physics list，并非只是物理规律，而是不同的object之间的相互作用，比如，人物是否可以对话，对话内容是否进入npc的biography和history，物品是否可以交易（改变人物归属）等等，是广义的虚拟object之间的相互作用"

The examples given are whether people may talk, whether what is said enters an NPC's biography and
history, and whether an item may be traded (its ownership changed).

The design [`step-18-interaction-list.md`](step-18-interaction-list.md) supersedes
`step-18-physics-list.md`. Its bodies parts are incorporated by reference. It is frozen at step
level.

**Operator decisions:**

1. **S17 and S18 merge into one step:** **S17 — The World's Interaction List.** S18's number is
   retired (QIL-1).
2. **Classes come from tags (QIL-3) and are fixed for MVP-0 (QIL-7).**
   - Classes are declared as tag selectors.
   - An entity's class does not change during play.
   - Promotion and demotion are left for a later dedicated pack.
3. **Consequence routing (QIL-8).**
   - The world's objective fact log always records everything. Saves, replay and causality depend
     on it (INV-11).
   - The list may narrow a fact's audience, within the owning pack's declared bounds.
   - The list may switch the biography flag where the owning pack allows it.
   - An NPC remembers only what it perceived, so memory follows audience.
4. **A world cannot order minds to forget (QIL-10).** That belongs to cognition.
5. **Demonstrations in MVP-0, which the operator plays (QIL-17):**
   - **`worlds/manor` (IL-h)**, configured with no code edit:
     - nobles and villagers cannot talk;
     - servants' lines enter no biography;
     - heirlooms cannot be given or bought.
   - **`worlds/rink` (IL-i)**: ice and fragile.

**Primary-session rulings:**

- **QIL-2: overruled.** The operator approved the generic `configure:` seam (QPL-2) for any pack's
  configuration, and S16 E-b's licence policy already relies on it.
  - The carrier stays `configure:` (ARC-61), with files at `configure/<pack>.yaml`.
  - The Interaction List is the set of interaction sections under that seam, following ARC-63's
    schema.
  - Classes live in `configure/classes.yaml`.
- **QIL-4 to QIL-6, QIL-9, QIL-11 to QIL-16 and QIL-18 to QIL-20: accepted as recommended.**
  - Default effect is permit.
  - Precedence: level, then specificity, then forbid-wins. Conflicts at equal specificity are
    refused at load.
  - A forbidden offer is shown as unavailable with `PermissionDenied`.
  - ARC-29 is amended.
  - PR order: IL-a, IL-b, then (IL-c, IL-d, IL-i) and (IL-e, IL-f, IL-g, IL-h).
- **Decision numbers:**

  | Number | Subject |
  | --- | --- |
  | ARC-61 | configuration seam |
  | ARC-62 | extension catalogs |
  | ARC-63 | the Interaction List schema |
  | ARC-64 | classes |
  | ARC-65 | consequence routing |
  | DEP-28 | our own schema on Cedar's semantics; the Cedar engine declined |

- **IL-a starts next, in parallel with 12d.** S16 E-a has landed. E-b is in implementation and touches
  `worldpack/src/{format,read}.rs` adjacently, so whichever PR merges second performs the mechanical
  merge.

## Operator requirements and rulings, 2026-10-08 to 2026-10-09

These are binding on every step from the date recorded. Each lane's design records how it meets them;
this section is the index.

### Every platform

> "我们要保证支持全平台，mac linux windows都可以" (2026-10-08)

- MineWorld supports macOS, Linux and Windows. Every design names its behaviour on each: paths,
  signals and process control, line endings, file locking, display modes, fonts and settings folders.
- A test that cannot run on one platform is a recorded finding with an owner lane, never a silent skip.
- CI: S13 13b adds AC-8 parity legs (macOS runner, Linux x86_64 container, Linux arm64, Windows) and a
  non-required `test-windows`; 13w makes the default suite portable and adds `test-macos`. Making the
  Windows and macOS suites required checks is an open operator question (QB-11).

### Realistic defaults

> "我们应该跟真实世界靠拢" (2026-10-08)

- Physical and behavioural defaults follow real-world values, and a design states the reference next to
  each default. First application: `PERSON_RADIUS` 300 → 250 mm (shoulder breadth plus clothing), in 12d.
- Defaults remain content: the World Interaction List (S17, IL-c onward) makes them configurable per world.

### Classical-mechanics realism (2026-10-09)

> "我们最终希望我们的这个小世界，在经典力学范围内是可以1:1复刻真实世界的，当然精度不需要那么高，但是要满足基本的
> 真实，比如说水流，比如说，风吹的树叶动之类的，这些都需要比较真实。"

- The long-term target is approximate 1:1 reproduction of the real world within classical mechanics.
- The boundary, binding on every design:
  - **Authoritative simulation** changes world state and is server-side and deterministic (bodies,
    objects, and later anything a body can interact with, such as wading or floating). Its physical
    parameters have real-world defaults and become World Interaction List content.
  - **Presentation-only physics** changes no world state (foliage in the wind, water-surface flow, cloth,
    hair). It may run in the client, but it is driven by disclosed server state — wind from the `weather`
    pack (S19 TW-b), the sun from `calendar` (TW-a) — so every view and every player sees the same wind.
    It never decides anything.
- Visual realism is also required: the operator judged the shop goods crude and the distant mountains and
  river "very fake" (2026-10-09). Design: S22 (`.structured-coding/plans/mvp1/step-22-realism.md`,
  in planning), including quick wins inside current MVP-0 lanes.

### Navigation before walls (2026-10-09)

- With walls (12d), NPCs that walk in straight lines stop short on 62 % of moves and miss their agendas.
  The operator ruled: add pathfinding first; 12d waits. **12n** adds server-side route planning
  (`walk-to`, a `Wayfinder` catalog implemented by `bodies`, the `pathfinding` crate's A* over an integer
  visibility graph). Routes are server-authoritative; strides are client- and host-paced in wall time
  (`walk-step`), so the time scale never speeds up walking (S19 §4). Order: 12n-1 → 12n-2 → 12d.

### AC-1 check 3: generic packs (2026-10-09)

- Market Town is Social Café plus exactly the six market packs — the claim is unchanged — followed only
  by packs on an explicit allow-list of generic packs (`calendar`, then `weather`, …), each enabled and
  configured through the `configure:` seam, with their named `data/` attachments. Recorded as ARC-35 notes
  by TW-a and TW-d.

### One world of many regions, linked by transport (2026-10-09; MVP-1 main line)

> "下一个我们需要解决的问题，就是怎么样才能让不同的小世界连起来，产生了一个有大世界的感觉……我们应该把不同的小世界用
> 交通工具给联系起来，然后交通工具一律用火车或者汽车。乘坐交通工具的时候，就按照当前地点和要去的地点的风景特征之类的
> 安插一小段……到了一个新的小世界，就可以再加载那一边的素材……我们肯定是需要有一个地图的功能"

Rulings:

1. **Design now, implement after MVP-0** as MVP-1's main line. MVP-0 designs must not preclude it.
2. **One world, many regions.** One server, one timeline; every region is simulated all the time (the
   simulation is cheap); NPCs may live across regions. A world author composes region packs into a world.
   Clients load presentation assets per region and release them on leaving.
3. **Transport is trains and cars**, an optional System Pack: lines, stops, timetables, fares through the
   economy, NPCs commuting. A trip takes calendar time; the ride's window scenery, chosen from the origin
   and destination's landscape tags, lasts the trip in wall time and doubles as the destination's loading.
4. **The carriage is a place.** Riders can walk about and talk to NPCs and players on board.
5. **Maps:** a local region map and a world map (regions, lines, roads), served by the server and drawn by
   both clients.

Design: S21 (`.structured-coding/plans/mvp1/step-21-regions-travel.md`, in planning), including an
MVP-0 non-preclusion audit.

### Decision numbers assigned since the parallel build-out table

| Step / PR | ARC | DEP |
| --- | --- | --- |
| S16 E-c | ARC-66 | DEP-22 (cargo-deny), DEP-23 (the external pack) |
| S19 | ARC-67 (time terms, TW-a), ARC-68 (weather, TW-b), ARC-69 (host clock, TW-c) | DEP-30 (solar position, TW-a), DEP-31 (weather data, TW-d) |
| S12 13b | ARC-70 (wording and translation in packs) | — |
| S16 E-d | ARC-71 | — |
| S11-D | ARC-44 (from S11's reserve) | — |
| S10 P3 | ARC-56 | DEP-24, DEP-25, DEP-26 (DEP-27 remains; S10 asks the primary session for more when needed) |
| S10 P5a / P5b | ARC-57, ARC-58 (P5a), ARC-60 (P5b); ARC-72, ARC-73, ARC-74 reserved for P4 and P6 | DEP-27 (`httpx2`), DEP-32 (`python-dotenv`, P5a), DEP-33 (native Anthropic adapter, P5b) |
| S15 12n-1 | ARC-75 (walking and wayfinding; first drafted as ARC-73, renumbered before merge) | DEP-34 (`pathfinding`) |
| S20 SET-a | ARC-76 (first drafted as ARC-72, renumbered before merge) | DEP-35, DEP-36 (first drafted as DEP-32 and DEP-33) |
| S10 P4 | ARC-59 (memory and compression) | DEP-37 (SQLite store with FTS5 matching) |
| S16 E-e | ARC-77 (Lakeside, the repository's own Entity Pack) | — |
| S23 release | ARC-78 (windowless launcher), ARC-79 (release channels and versioning), ARC-80 (bundle layout and per-user data) | DEP-38 (cargo-about), DEP-39 (butler), DEP-40 (syft), DEP-41 (Godot export templates), DEP-42 (actions/attest) |
| S6 save retention (`pr-s6-save-retention.md`, design frozen #145, 2026-10-10) | ARC-81 (retention and codec, D-SR-1 … D-SR-9) | DEP-43 (`zstd`) |
| S10 P3b (`pr-s10-p3b-perceived.md`, design frozen #149, 2026-10-10) | — (no ARC record) | DEP-44 (own reconnect loop; the `websockets` reconnect iterator, `tenacity` and its backoff declined) |
| S17 IL-e (`pr-il-e-social.md`, design frozen #147, 2026-10-10) | — (no new number; dated notes on `ARC-63` and `ARC-65`, QIE-9) | — |
| S19 TW-c (`pr-tw-c-host-clock.md`, design frozen #150, 2026-10-10) | ARC-69 (host clock; the reservation is now used; dated notes on `ARC-42` and `ARC-44`) | — (no DEP) |
| S20 SET-b | — (dated note under `ARC-76` (SET-b design §11), not a new number) | — |
| S12 13c doorway names (`pr-13c-doorway-names.md`, merged #161) | ARC-82 (a doorway discloses its destination's tags) | — |
| S13 13c nightly (`pr-13c-nightly.md`, design frozen #158) | ARC-83 | DEP-45 |
| Prior-art audit (`docs/references/PRIOR_ART_2026-10.md`, 2026-10-11) | — | DEP-46 (no shared-world or AI-NPC framework adopted) |
| Step-24 decision and memory (`mvp1/step-24-decision-and-memory.md`, approved 2026-10-12; DOC-24 and later PRs) | ARC-84 (the decision list is host-read content, not world state); ARC-85 (behaviour extension points: interface, carrier, selection, parameters, host); ARC-86 (System-owned forgetting is lazy, pure and in the owner; no model); ARC-87 (controller-memory retention: host-computed importance, event-time recency, forgotten set, hard bounds); ARC-88 (world evolution: happenings System and directors that only propose) | DEP-47 (build our own utility core; big-brain, bonsai-bt, dogoap rejected); DEP-48 (ATUS A-3 public-domain tables via an offline fit tool) |

The next free numbers are ARC-89 and DEP-49. ARC-81 and DEP-43 were assigned to S6 save retention, and
DEP-44 to S10 P3b, on 2026-10-10; IL-e's conditional request for ARC-81 is void, since IL-e takes no number.
An implementation session never picks a number; it asks
the primary session, which records the assignment here before the PR merges. Two collisions on
2026-10-09 (12n-1 and SET-a both took S10's reserved numbers because the reservation lived only in the
S10 PR designs) are why this table now lists reservations as well as assignments.

### Evening of 2026-10-09: merges and review findings

Merged after the primary session's review (gates re-run on the exact head plus one mutation of its own):

| PR | Merge commit | Review mutation | Caught by |
| --- | --- | --- | --- |
| #99 E-c, third-party pack | `0ba037f` | `origin_word` always "bundled" | `packs::every_system_pack_is_listed_bundled_or_third_party_as_the_build_compiled_it` |
| #95 S11-C, perception | `370bb38` | `Visibility::Place` admits every observer | `tools/cli/tests/facts.rs::a_line_reaches_who_was_there_and_nobody_else` only |
| #116 12n-1, the walk | `ecc8d40` | `walk::toward` returns the target within two strides | four `tools/cli/tests/walking.rs` tests |
| #120 S10 P5a, backends | `60a6295` | the budget window counts charges 2 s older than its edge | `test_budget.py::test_the_21st_call_in_a_wall_hour_is_refused_before_the_backend` |

Closeout records: #119 (E-c), #122 (S11-C), #123 (12n-1).

Operator ruling (12n-1 material stop M-1): at R 250, SD-N11 claim 2 is restated as "nudge chains are
bounded and a stride may be blocked; a blocked walker re-plans" (option (a)); recorded in step-11 §21.15.

Test-gap findings, each owned by the next PR that touches the file:

- **F-SC1 / F-PRES-1.** The S11-C mutation (in `systems/presence/src/audience.rs` `admits`) survived
  presence's own unit tests and `server/tests/facts.rs`; only the CLI end-to-end test caught it. Presence's
  unit test needs an observer outside the place for the `Place` case.
- **F-12n-R1.** `walk.rs`'s unit test has no case between one and two strides; add a 2 000 mm case
  expecting exactly (1 340, 0).
- **F-P5-4.** On Windows, asyncio's default loop connects without `socket.connect`, so pytest-socket does
  not guard async connections. Fixed for the cognition suite (selector loop); the `sdk/python` suite (P3)
  still has the gap. Owner: S10.

The operator's local-model spike (S10 C7) is now runnable; it blocks P6's freeze, not P5b.

Also merged: #117 S20 SET-a, shared client settings (`44ac762`; review mutation: `action.walk-to`
removed from `zh_Hans.po`, caught by `client_text::the_catalogs_are_complete_and_consistent`).

### Late evening of 2026-10-09: merges, rulings, and a CI rule

Merged after review (primary mutation in brackets, each caught by name unless noted):

| PR | Merge commit | Review mutation |
| --- | --- | --- |
| #126 S10 P5b, Anthropic adapter and CLI bridge | `5f9b8bb` | `_NEVER_PASSED` filter dropped → `test_the_environment_is_an_allowlist` |
| #118 S13 13w, default suite on Windows and macOS | `0345922` | `interrupt` sends SIGKILL → `admin::an_interrupt_stops_an_administered_server_gracefully`; `ended_by_kill` accepting SIGTERM survived (F-13w-R1, equivalent today) |
| #121 S19 TW-d, San Diego record weather | `9f06d0e` | fog dropped on record days survived the default suite at first (TWd-R1); fixed before merge, now caught by `record_days_replay_their_rows_fog_thunder_and_wind` |
| #115 README rework (WeKnora-style banner, diagrams, tour) | `37cb52a` | docs only |
| #133 S13 13x, docs-only changes skip the build | `9f5c176` | `server/PROTOCOL.md` treated as docs → `ci_changes.py --self-test` |

Closeout records: #127 (SET-a), #129 (P5b), #130 (13w), #132 (TW-d).

Operator rulings:

- **P5b C4 (Codex subscription opt-in):** merge P5b without it; C4 becomes P5c once the operator pastes the
  current OpenAI Terms of Use and `codex exec --help`.
- **TWd-F4:** one `deny.toml` licence exception for `webpki-roots` (CDLA-Permissive-2.0, root-certificate
  data, reached only through the weather tool's off-by-default `fetch` feature); notes under DEP-22 and DEP-31.
- **RL-b M-6 (3D budget):** accept the slight visual change — VoxelGI 256 → 128 and soft-shadow quality
  3 → 2. Frame time p95 ≤ 16.7 ms and video memory ≤ 2048 MB stay binding; draw calls and primitives
  become advisory. Mipmap softening (C3) accepted. The skyline preview is not kept; it returns with S22's
  sea surface and real terrain.
- **README and other public pages ship early:** merge a first version once it is honest (✅/🚧), iterate in
  follow-up PRs, never hold it for review rounds.
- **Documentation-only changes do not run the build** (operator, 2026-10-09: "纯文档更新不应该触发ci").
  Implemented by 13x: a `changes` job classifies the diff against an audited docs set (`docs/**`,
  `.structured-coding/plans/**`, root `README*.md`, `CLAUDE.md`); docs-only runs only the doc checks
  (about 20 s) and the other jobs are skipped; `push` runs only for `main` and `scratch/**`. Docs-only PRs
  may be merged as soon as `fast` passes.

QB-11 (make `test-windows` and `test-macos` required) is now decidable: 13w is green on all three systems.
`test-windows` takes about 43 minutes on a PR, which is the cost of making it required.

### Milestone F — walk, walls, interact (operator hands-on gate)

Milestone F is the operator's next hands-on acceptance, named in conversation on 2026-10-08 and
defined here so later documents can cite it. It is not an MVP-0 acceptance criterion of its own; it
is the point at which the primary session stops and hands the operator one numbered checklist
(see the standing rule in §5: at a milestone, stop and give the operator a short runnable test list).

| Prerequisite | Lane | State on 2026-10-09 |
| --- | --- | --- |
| 12n-1, the walk (server routes) | S15 | merged (#116) |
| 12n-2, people walk there | S15 | in progress (#125) |
| 12d, the towns get walls | S15 | waiting for 12n-2; merges immediately after it (QN-2) |
| 16c, the living street in 3D | S14 | waiting for 12d |
| SET-a, shared settings | S20 | merged (#117) |
| 2D menus and interaction (13a / IL-b) | S12 | merged (#82, #102, #103) |

The checklist covers, on the operator's own machines: walking round walls and furniture in both
clients; doors; people walking to their agenda places at 1.34 m/s on screen at every time scale;
the interaction menu and its refusals in 2D and 3D; the settings menu (language, clock, display); and
the hand checks carried from SET-a (`docs/MVP_STATUS.md`, "Carried to milestone F": H-1 … H-10 on
Windows and Linux, and the macOS manual items).

### Saves grow without bound (finding F-SAVE-1, 2026-10-09)

- A 30-day Market Town save measures 266 MB: a full snapshot every 64 revisions, none ever pruned
  (≈ 2.5 GB per 300 days). Owner: the persistence lane (S6 follow-up), to design snapshot retention and
  compaction without weakening byte-exact replay (ARC-25).
- 2026-10-10: snapshots resolved by #153 (merge `97e92a0`; 300-day save 3 795 013 632 B → 615 399 424 B,
  −83.8 %; 30-day 373 882 880 B → 62 029 824 B, −83.4 %). The log still grows ≈ 1.9 MiB per simulated
  day; SR-b (sealed-block log compression, ≈ 40 MiB per 300 days) is the follow-up per QSR-1. F-SAVE-2
  stays with the kernel lane.

### 2026-10-10: one development session, rulings and freezes

Operator rules:

- **One development session.** Only one Claude session develops MineWorld. Parallel sessions in the
  folder are stopped; a second session on the same checkout overwrites uncommitted work (§3.1 of
  `CLAUDE.md`).
- **Model choice for subagents.** Simple, well-specified tasks go to Haiku 5.5 subagents. Only long,
  unsplittable work goes to Opus 5.5.

Operator rulings:

- **12n-2, M-2.** NW-4's cost bound is restated as ≤ 2.5× against today's `main`.
- **12n-2, M-3.** The `route.rs` start snap is fixed inside 12n-2. NW-3 is restated as: geometry-caused
  stops ≤ 10 %, with person-caused stops printed.
- **TW-c.** Only a `--solo` world (loopback-only) may exceed 24×. The start-time scale obeys the same rule.
- **Save retention (S6).** Format-2 saves are refused. SR-b (log compression) is a separate, later PR.
  There is no player or pack retention configuration.
- **R-a.** VRAM texture compression is used to meet the size budget (RL-b's BC7 work).
- **Recommended answers accepted** for SET-b, IL-e, P3b, save retention and TW-c.

Merged:

- #141: test gaps F-PRES-1 and F-12n-R1.
- #142: the `sdk/python` selector loop; F-P5-4 closed.
- #151: test servers bind port 0; F-13w-3 closed. A 20-iteration stress run gave 12 port collisions on
  `main` and 0 on the branch.

Design freezes: #145 (S6 save retention), #147 (S17 IL-e), #149 (S10 P3b), #150 (S19 TW-c).

Finding **F-SAVE-2** (kernel lane). A Process's `state` bytes are stored as a JSON array of numbers,
which inflates the weather series ≈ 3.7× in every snapshot.

Note. R-c learned from R-a's probe that the official Godot release templates reject `--main-pack`.
Bundles therefore ship two full client exports (D-Ra-1).

### 2026-10-11: prior-art audit and the deferred follow-ups

**Operator ruling (2026-10-11).** For now only documentation and plan updates. All implementation of
the audit's ideas is deferred.

The prior-art audit ([`PRIOR_ART_2026-10.md`](../../../docs/references/PRIOR_ART_2026-10.md), merged as
#166; decision [`DEP-46`](../../../docs/DECISIONS.md)) reviewed shared-world and AI-NPC projects and
proposed eleven design ideas, PA-1 to PA-11. None is adopted, and none changes a frozen contract. Each
idea becomes binding only through its own design document and operator ruling. Priorities are those the
audit assigns. The "before code" column states what must exist first.

| ID | Idea | Priority | Owner lane | What is needed before code | State |
| --- | --- | --- | --- | --- | --- |
| PA-1 | Ban wall-clock and unseeded-random calls by lint in simulation crates (`clippy.toml` `disallowed-methods`) | P1 | engineering standards / CI (S13) | none; a short note in `ENGINEERING_STANDARDS.md` | deferred (operator 2026-10-11) |
| PA-2 | An integration test that a resumed world never re-runs genesis | P1 | persistence (S6) | none; test-only | deferred (operator 2026-10-11) |
| PA-3 | Name the world identity a save is bound to, and what a System Pack upgrade does to an existing save | P2 | persistence (S6) and packages (S16) | short design and operator ruling; needs an `ARC-` record | deferred (operator 2026-10-11) |
| PA-4 | Declare per-component replication in the component contract | P2 | contracts / networking (S11) | short design and operator ruling; touches a public contract | deferred (operator 2026-10-11) |
| PA-5 | Stable keys for authored entities, separate from runtime-spawned ones | P3 | packages (S16) | verify the existing `ARC-71`/`ARC-77` keys, then document the split | deferred (operator 2026-10-11) |
| PA-6 | Hard budgets at validation and soft budgets as warnings for Presentation Pack assets | P2 | release (S23, R-b) and packages | short design and operator ruling; touches release budgets | deferred (operator 2026-10-11) |
| PA-7 | Pack permissions declared and checked at load | P3 | packages and interaction list (S16/S17) | short design when third-party packs grow; operator ruling | deferred (operator 2026-10-11) |
| PA-8 | Watch mode for data packs (re-validate on save) | P3 | CLI and creator tooling | none | deferred (operator 2026-10-11) |
| PA-9 | Server roles written down, and content-addressed assets | P3 | networking docs (S11) and `DEP-8` | none; documentation | deferred (operator 2026-10-11) |
| PA-10 | Controller made of small typed parts; the model's free text is a proposal the server validates | P1 for P6's design | S10 P6 design | inside P6's design, which must cite the audit | deferred (operator 2026-10-11) |
| PA-11 | One bounded retrieval-count knob beside the 6 000-byte retrieval budget | P2 | S10 P6 design | inside P6's design | deferred (operator 2026-10-11) |

Effect on the plan, as the audit records it: no change to MVP-0's scope or order. PA-10 and PA-11 enter
the P6 design of [`step-17-cognition.md`](step-17-cognition.md), which carries a dated note. Per the
audit's §6, `REUSE_POLICY.md` §19's "worth auditing next" list is updated: Concordia and AI Town are now
audited, and AgentSociety and SimWorld remain.

### 2026-10-12: Milestone E accepted; decision, world-evolution and forgetting extension points (step-24)

**Milestone E accepted.** The operator accepted Milestone E on 2026-10-12 (#172). The operator ran it by hand
on `main`, and every step behaved as expected.

**Operator rule.** At a milestone all work stops: no merges, and agents are paused, until the operator reports
the result of the milestone check.

**Ruling reversed: character-memory forgetting is in MVP-0.** The earlier ruling that placed it in MVP-1
(`pr-s10-p4-memory.md` QP4-11, 2026-10-10) is superseded. Reason (operator): without forgetting, storage,
memory and LLM tokens would all explode. The forgetting PRs are FG-a … FG-d in MVP-0 (step-24 §1.2, §8).

**Operator requirement: pluggable behaviour.** World evolution, person decisions and forgetting are all
pluggable. Users can write their own plug-ins. Each of the three ships one no-LLM example and one LLM example.
LLMs only propose; they never mutate state. The host enforces hard bounds, and those bounds hold in every mode
(step-24 §3, §10.1).

**Step-24 approved (2026-10-12)**, with operator rulings from `step-24-decision-and-memory.md` §14.1:

- QS24-2: an Organization may hold a seat, for the director only. The details are decided before the
  director PR (WE-b, MVP-1), and `CORE_CONCEPTS.md` §14 is amended then, not now.
- QS24-6: LLM forgetting may decide which memories survive. The host's bounds still apply, forgotten Event IDs
  stay resolvable, and falling back to the no-LLM policy on failure is recorded.
- QS24-8: the `needs` System Pack is in MVP-1 (DL-c).
- QS24-1, 3, 4, 5, 7, 9, 10, 11, 12, 13 and 14 are accepted as recommended.

Decision ids are recorded in the decision table above: `ARC-84` … `ARC-88`, `DEP-47`, `DEP-48`.

**MVP-0 PRs from step-24** (filed under `mvp0/` when each is detailed, QS24-14):

- DOC-24: spec amendments and decision records (no code)
- DL-a: decision-list interface and seat wiring
- DL-b: the `motivated` utility model, curves and the ATUS-derived curve set
- FG-a: relationship decay and eviction
- FG-b: the memory retention host, retention budgets and the forgotten set
- FG-c: the LLM-assisted forgetting policy
- FG-d: save retention SR-b, as designed in `pr-s6-save-retention.md` §6.9
- WE-a: the `happenings` System Pack

**MVP-1 PRs from step-24:**

- DL-c: the `needs` System Pack and its `motivated` considerations
- WE-b: the director Controller Pack, with Organization seats (QS24-2)
- FG-e: cold archive segments, after F-S24-1's streaming readers (QS24-13)

**Operator rulings from 12d (TD-D12 and TD-D14, 2026-10-12):**

- Kicks, throws and pushes are printed in the walking towns, not required. `bodies-yard` proves them.
- The 30-day market-town save bound is ≤ 192 MiB for towns with bodies.
- modern-goods goes from 0.1.0 to 0.2.0, with item names.
- HB-3 at R 250 is restated: a blocked walker re-plans round a standing person.

**Operator ruling QB-14 (2026-10-26): packaged clients are published publicly.** The operator's words:
"要不要公开发布打包好的客户端 当然要啊，要不然别人玩不了" ("Should we publish the packaged clients publicly? Of
course, otherwise nobody else can play"). So the bundles S23 builds (the exported 2D and 3D clients with the
server and the launcher, ARC-78, ARC-80) are published for macOS, Windows and Linux on the channels ARC-79
names: GitHub Releases as the canonical store, itch.io as the player page, Zenodo as the archive. The ruling
decides *whether*, not *when*: the first public tag still follows QR-12 (after Milestone F's hands-on
acceptance and after the visuals settle), and publishing waits for the operator's go-ahead after milestone
acceptance. Recorded in `step-23-release.md` (header note of 2026-10-26) and in ARC-79.

**Operator ruling of 2026-10-26: "all pending questions as recommended"** (relayed by the coordinator). The
items no other PR carries, each recorded where it lives:

- S32 wardrobe: MVP-0 ships the wardrobe on the protagonist only; nothing is spent on the full-cast wardrobe
  (≈ 3,330 Meshy credits). `pr-s32p-la-levers.md`, Authority.
- The depiction format's `extras_from` and `decor` (at most 5) fields, merged with #454, are accepted.
  `ARC-177` note of 2026-10-26.
- Known issues, deferred to after the milestone: Q-CC10-8, the standing idle's arms sinking into the body by
  29–117 mm (`mvp1/pr-s36-cc10-arm-clearance.md`); Q-S36-P4b-1 and -2, the jog's stance-phase time warp and the
  street run kept record-only (`mvp1/pr-s36-p4b-colliders-jog.md` §8); the `motivated` controller's eat weight,
  F-Nc3-1 (`pr-s35-nc3-motivated-sleep.md` §9); and the calendar start time, which has no ledger of its own and
  is recorded here only.
- Confirmed after the fact: #438 (N-c3, tiredness recovering exponentially; `pr-s35-nc3-motivated-sleep.md` §9)
  and #448 (13e's `MineWorldStatus` node, deviation D-2; `pr-13e-many-players-2d.md`).

## Still open

| ID | Decision | Blocks | Recommendation |
| --- | --- | --- | --- |
| QB-11 | Make `test-windows` and `test-macos` required checks after five consecutive green `main` pushes | nothing now | yes, once 13w is green |
| QB-15 | Run the local-model spike (`model_spike.py`, 40 scenarios, smallest model first) and pick the default model | S10 P6's freeze | operator-only; starts with `qwen3.5:4b`. **2026-10-10:** Ollama installed by the operator; the first spike attempt ran with no model pulled (40/40 HTTP 404) and must be re-run |


# 6. Risks

| ID | Risk | Mitigation |
| --- | --- | --- |
| **R-1** | Compile-time single-writer enforcement may make the system API awkward or impossible in safe Rust without excessive generics. | S3 explores it with a real stub system before committing; if compile-time enforcement costs too much clarity, fall back to runtime enforcement plus a review convention, and record the decision and its cost in the S3 design. Never fall back silently. |
| **R-2** | Event sourcing and component storage are easy to couple accidentally, producing state that replay cannot reconstruct. | S5's adversarial criterion tests reconstruction from an empty store; S1 keeps component data serializable by construction. |
| **R-3** | YAML World Pack schemas drift from the Rust contracts. | S7 generates or derives validation from the contract types rather than hand-writing a parallel schema; `tools/world-validator` is the single validation path. |
| **R-4** | Kernel absorbs domain semantics under time pressure — the failure mode that ends the project's premise. | `INV-12` is an acceptance criterion of every kernel step; S6 and S8 exist partly to keep domain logic outside the kernel from the first real system onward. |
| **R-5** | Effort drifts toward making an appealing demo rather than proving composability. | `AC-1` is mechanically tested in S9, and no model is attached before S7 closes. |
| **R-6** | Determinism erodes as systems are added (iteration order, hash maps, floating point). | S4 fixes ordering rules; every subsequent step's checkpoint includes a seeded-repeat assertion. |
| **R-7** | Spatial and interaction contracts get designed against the easy 2D client, accumulating tile-only movement, click-only interaction, instant movement, single-room places, no orientation and no local geometry — each quietly foreclosing Demo B. | The §11 gate question is part of the acceptance checkpoint of S2 and S6, not a late review. S14 is planned inside this effort precisely so the assumption is tested while changing the contract is still cheap. |
| **R-9** | A client-side encoding defect corrupts world data in a way no Rust test can see. Already demonstrated once: Godot parses JSON numbers as doubles, so 64-bit ids round above 2^53 (S2 design, DD-15). | S11 owns a JSON wire encoding that renders 64-bit ids as decimal strings, and its acceptance requires a round-trip proven through an actual Godot client, not a Rust-only test. The general rule this instance establishes: every cross-language boundary is verified from the far side. |
| **R-8** | The opposite failure: building Demo B pulls engine concepts (mesh, navmesh, camera, scene tree) into generic contracts, so the headless server and 2D client stop being first-class. | S14's adversarial criterion is that removing the 3D client changes no system and its diff touches no kernel contract; `ENGINEERING_RULES.md` §12 is a frozen invariant of that step. |

---

# 7. Current position

**Update 2026-12-05** (operator ruling; origin/main `963f0ae5`, after FE-b #597 merged). The first
MVP is now two milestones, recorded in "Operator ruling 2026-12-05 — MVP-0 split" at the end of
this document and specified in `docs/MVP.md` §13:

- **MVP-0A, social simulation (headless).** Acceptance A-1 … A-9; the operator's command checklist
  is [`trial-a-social-sim.md`](trial-a-social-sim.md). Open dependencies: #565 (dialogue + memory
  PR-B, for A-5's LM part; live gate 9 passed 2026-11-30/12-01 on the pinned local
  `qwen3.5:9b-q4_K_M-mwgate`, armed to merge at `d28a71a2`) and the fix for issue #600 (motivated
  seats buy and eat, for A-3's motivated part; approved by the operator 2026-12-05, in progress on
  `fix/600-residents-eat`). Every other item runs on `main` today. The frozen action-duration
  design (#669, AD-a/AD-b) is not an MVP-0A dependency: no A item needs it, A-8 included, though it
  will move the checklist's quoted counts. No new tooling: the research-use
  experiment runner and export (#667, draft) are the next milestone.
- **MVP-0B, town game.** Acceptance B-0 … B-5: the existing trial checklist
  ([`mvp-trial-checklist.md`](mvp-trial-checklist.md)) on a bundle from one commit, gated
  additionally on #608 (S34-f, 3D sit and stand), #658 (S26-ac arm clearance, design then
  implementation), the neck refit (CC-13 follow-up; #666) and trial packaging. B-0 re-runs
  MVP-0A's checklist on the bundle's source commit.
- The milestone handoff draft #592 must be revised to this split before it is refreshed and
  merged (its single-milestone framing, checklist reference and gap list).

**Update 2026-11-29/30** (Claude Code primary coordinator, after the takeover of 2026-11-29
evening; origin/main `0bd0f0d7`). This section was not updated between 2026-10-09 and this
entry — the same lapse recorded on 2026-09-29. The work of that period is recorded in the step
and PR designs, the operator-side decisions log `~/mineworld-demos/progress/pending-decisions.md`
and, from 2026-11-29 evening, the tracked [`pending-decisions.md`](pending-decisions.md). The
continuation aid is [`handoff-coordinator.md`](handoff-coordinator.md). The entries below this one
are history and are kept as written.

*Done (merged 2026-11-27 to 2026-11-30, by area; each PR's design and evidence are the detail):*

- Recovery and process: #531 (Codex-period rulings, takeover record, CLAUDE.md model rule),
  #538 (eleven design status lines corrected to frozen), #556 (CI, push and merge rulings in
  CLAUDE.md), #539 (repository layout design RL1), #598 (`scripts/relayout.py` and the RL1
  pre-window dry run; nothing moved), #581 (README), #614 (coordinator handoff and tracked
  decisions log).
- Release and CI: #529 S23 R-b, #524 S23 R-d, #534 CI P1, #546, #542/#554/#567/#590 (main
  regressions), #563, #570 (guide cold-start check), #593 (nightly time limits), #579 (one-command
  trial bundle), #572 (trial checklist), #573 (MoltenVK licence). Release rehearsal run
  46233945611 at `73e0f91a`: all five bundles passed, private draft only.
- Seats and bodies: #532 F-RC-7, #544 S34-e, #553 S34-c2 (Lakeside sit points), #557 (bodies v8),
  #576 (walkers route round seated people, bodies v9), #589 (bench orientation, stand before
  reseat).
- Playable MVP: #533 S31-b2, #545 S30-j, #547 (dialogue reply timeout PR-A), #555 FE-a (kcal
  energy reserve), #552 N1 shop hours, #564 (`begins`, worlds start at 07:00), #558/#559 (shop ask
  during price adjustment), #566, #568 (leave on quit), #580 S30-k1 (attribute localisation), #588
  PDN (place and door display names), #604 (host clock on restart).
- Startup and 3D: #548 (loading screen), #549, #550 (launcher design), #561 (Market Town default,
  `--solo`), #560, #569 (macOS Vulkan; first 3D launch 164 s → 47.5 s), #575.
- Designs (docs only): #535 dialogue + memory, #536 nutrition, #537 nightlife, #574 onboarding,
  #577 FE-b, #578 ON-a, #584 SD (post-MVP), #586 ON-c1, #587 FE-c, #591 ON-b, #595 S33-j amendment,
  #596 S33-h amendment, #606 FE-d, #615 LM social layer (draft), #616 launcher hosted-backend
  amendment (draft).
- Tonight's operator trial (2026-11-29) ran from the #565 branch with OpenAI `gpt-5.6-luna` NPCs
  (`trial-luna/trial/play.sh`). It found that all-LM residents freeze the town; #615 is the design
  answer (the LM speaks, the rule keeps the routine).

*MVP critical path (open):*

| Item | PR | State 2026-11-29/30 |
| --- | --- | --- |
| Dialogue + memory formal gate | #565 | Formal rerun on local Ollama `qwen3.5:4b` (ruling 6A; Q-DM-G4 = A), then red team. |
| Food by the portion | FE-d #620 | Implementation of the frozen #606 design; open. |
| Food content, dated US prices, M1 money | FE-b #597 (draft) | Waits for #605 and FE-d; then rerecords baselines. |
| Nightlife N2, sleep-until | #582 (draft) | Ready apart from its baseline rerecord. |
| NPCs sit and stop bobbing | #551 S34-d1 | Red-team changes, then baseline rerecord and the 300-day save check (96 MiB cap). |

*Baseline rerecord queue (strictly one at a time, because each rerecords shared baselines):*

```text
#613 (main-green expectations) → #551 S34-d1 → #605 shove landing → #582 N2 → FE-b #597 → S33-h #601
```

After the four MVP items are merged: the rehearsal run, the #579 trial bundle, the full CI matrix
and the real 3D run, then the #572 checklist to the operator with #592 as handoff material.

*Other open work:* #594 S34-d2 and #603 S34-c3 (seats for agents), #612 S33-j, #608 S34-f (3D sit
and stand), #583 S30-h1 (MatrAIx backend; follow-up FU-h1-1 in step-30 §14), #619 ON-c1, #624
ON-b, #540/#571/#622/#623 (CI) and issues #609/#610/#611, #592 milestone handoff draft, #600
(all-motivated controllers do not eat; deferred after the MVP, see `pending-decisions.md`).

*Estimate (unchanged since 2026-11-28):* first playable **2026-11-30 to 2026-12-01**; MVP
acceptance **2026-12-03 to 2026-12-04**. Risks: build-slot queueing (two general slots), the serial
baseline rerecords, the dialogue rerun result, FE-b data.

*Spending:* the shared paid-API ledger is now tracked at [`spend-ledger.md`](spend-ledger.md)
(US$100 total budget).

**Update 2026-10-09.** Merged since the entry below: S11-A (#76), test hygiene (#77), E-b (#78),
16a (#79), IL-a (#80), 13a CI (#63, main protected by `fast` and `test`), 12d-0 (#84), 2D 13a (#82),
S11-B (#83), TW-a (#94), and the frozen designs for 12d, 13b, 16c, S11-C/D, SET-a, S10 P3, E-c/E-d,
13b CI, 13w, IL-b, 16d, 12e, TW-b/TW-d and 12n. 12d is paused for 12n (navigation). The operator
requirements of 2026-10-08/09 are indexed in §5 "Operator requirements and rulings".

**Last updated 2026-10-08** (S15: 12c merged as `889d217`; next is 12d. Before that: 12b merged as
`9c617ed`, 12a as `03f1d7c`; the S9 closeout, 11f merged as `fea2516`, S9 complete, S15 placed).
**Restated 2026-09-29.** This section had not been updated since PR 01 — it still read
"In flight: PR 01" with seventeen PRs merged — because the post-merge obligation to update
PR → step → overall was skipped after nearly every merge. A plan that cannot answer "where are
we" has stopped being the authority, so the obligation is restated below and is not optional.

```text
Done (main @ 41d4ab1, 311 tests):
  S1   Entity / Component contracts                          PR 01
  S2   ActionIntent / Event / Observation / spatial          PR 02
  S3   System interface, registry, dispatch                  PR 03a, 03b
  --   contract fixes from the renderer-integration spike    GitHub PR #2 ("PR 04")
  S5V  vertical slice                                        05a 05b 05c 05d (GitHub #3 #4 #5 #7)
       -> Milestone A complete: AC-15 holds, one Alice across two clients and an agent
  S4   world clock, scheduler, Process                       PR 06 (GitHub #20), merged 1241cab
       Reviewed independently before merge: all gates re-run (294 passed, 0 failed); two
       mutations the implementing session could not run were run in review — disabling the
       clock's backwards check fails 2 tests, reversing same-instant queue order fails 5 — and
       both were reverted. F-6 (ProcessTypeId added to contracts) accepted as bounded: purely
       additive, follows the EventTypeId pattern, backs the `type` field CORE_CONCEPTS §10
       already specifies. 300 simulated days replay byte for byte from one seed.
  S5   persistence and event sourcing                        PR 07 (GitHub #22), merged 41d4ab1
       ARC-25: state = newest snapshot + journal of inputs re-executed, verified byte for
       byte against the append-only fact log (literal fact replay is incompatible with the
       merged System contract — react/wake/interrupt both mutate and emit). Reviewed
       independently before merge: gates re-run (311 passed, 0 failed); the process-kill
       checkpoint IC-1 re-run (SIGKILL early/middle/late in two worlds, every resume
       byte-identical to an uninterrupted run); one mutation run in review — restarting the
       server's ActionId allocator at 1, i.e. reinstating the restart defect found at
       freeze — fails both restart tests, then reverted. AC-15's fourth evidence line,
       same persisted revision, now holds.
       Open, outside S5 (F-13): a restarted `--agent` rule controller re-answers its last
       line, because what it has answered lives in controller memory, not world state.
       Belongs with S10 (cognition); recorded so Milestone D does not rediscover it.
  S6   places and movement                                   PR 08 (GitHub #25), merged 6f61582
       ARC-26: movement decides whether a step is legal and states presence's `Arrived`;
       presence alone reduces it and keeps the power to refuse an invalid one. A system may
       emit another's vocabulary only by declaring it and depending on its owner, enforced by
       the kernel at install. `arrive` retired; social-cafe gains the street outside the café,
       joined by a passage, so `PersonEnteredPlace` fires in a real world. Client reporting
       rule: report before travelling MAX_STRIDE (2 m). Reviewed independently before merge:
       gates re-run (330 passed, 0 failed); one mutation run in review — disabling the ARC-26
       install check fails its targeted test, then reverted. The implementing session's own
       mutations showed the AC-2 removability test and the reporting-rule test both bite.
  S7   headless demo: run, create, inspect                   PR 09 (GitHub #27), merged 4f4cb1d
       The audit's key finding: a headless social-cafe did nothing (no system acts alone and
       RuleController only answers), so a 300-day run would have been five reproducible,
       meaningless facts. A seeded PacedRuleController takes initiative; an activity
       precondition (every seat moved and talked in every 30-day bucket) is checked before
       determinism. `mineworld run|create|inspect`; argument parsing on clap (DEP-11, the
       trigger recorded in main.rs having been met). Movement discloses a place's passages,
       verified through the real Godot module. F-13 closed for `run` by a stateless pace
       window; still open for `--agent` (S10). Reviewed independently before merge: gates re-run
       (350 passed, 0 failed), and the deliverable run by hand — two `run --seed 7 --days 60`
       saves dump to byte-identical 55 MB fact tables, seed 8 differs, every seat moved ~2,000
       and talked ~1,400 times per 30 days, and `inspect` resolved all 28,170 causes.

Next, framework (critical path to Milestone B):
  S8   Social Café system set — three PRs (step-09, frozen 2026-10-07). Milestone B closes at 10b.
       10a  the town                              PR 10a (GitHub #29), merged 2f24eef
            The café re-authored to the 3D slice's layout, so a person at the counter can talk to
            Alice (and is refused from the door) — the world-data follow-up is closed. The MVP
            town: six places on one street, twelve people, eleven seats. Also fixed a latent S7
            bug: the paced controller's strides came out a fraction of a millimetre over 2 m
            through a rounded-down square root, and S7's own test measured with the same
            rounding, so it passed. Reviewed before merge: gates re-run (353/0), and a 30-day
            run checked by hand — 16,595 moves accepted, none refused, after confirming the run
            summary does print rejected outcomes when they occur.
       10b  social life                             PR 10b (GitHub #31), merged 85451c7
            `relationships` and `group-activity` System Packs, `mineworld biography`, and a
            controller that invites, answers, joins and leaves. Milestone B DEMONSTRATED,
            awaiting the operator: `milestone_b.rs` locates Alice and Bob becoming acquainted,
            sharing an activity and crossing a relationship level, SIGKILLs the run after that
            history, resumes it byte-identical, then hosts the save, SIGKILLs and restarts the
            server, and reads both relationship values and both biographies unchanged. Reviewed
            before merge: gates re-run (381/0); a 30-day run and Alice's biography read by hand;
            the Milestone B test confirmed to have run and passed in the review's own run.
            Dev profile now opt-level 1 (ARC-30): a 300-day run 64.7 s → 10.6 s, output identical.
            **Known gap:** relationships never decay, so the social graph saturates — level
            crossings are 313 in days 1–30, 39 in 31–60, and 0 in every later bucket, while group
            activities continue at ~640 per bucket. A living-world deficiency for a later step.
       10c  names and routines, on a generic content seam   PR 10c (GitHub #33), merged 9ab5e62
            The `authoring/` crate (`AuthoredSection`, ARC-31): a pack owns its section of a
            person file and seeds its own facts. `naming` owns `display-name`; it is public, and
            every name differs from its key. Replies say "Earlier, Vera Lindgren said …" or
            "someone else", and never an id. The biography and the Godot module show names.
            `schedule` (ARC-32) gives each person an agenda. It never moves anyone itself, and
            the controller follows it: seats reach 96.7–100 % of agenda time against 39–51 %
            with following off. I-1 held: kernel, contracts, persistence and server unchanged.
            Freeze condition met: the restart and AC-15 tests assert the routine-free
            00:00–05:00 window themselves and fail by name when a boundary moves into it.
            Reviewed before merge: gates re-run (419/0; 407 tests + 12 doctests, which explains
            10b's 369 vs 381). Mutation check: with name disclosure turned off, three tests fail
            (AC-15, naming's AC-2, disclosure).
            **Known gap (L-12):** people walk ~8 m per in-world hour at the headless pace, so a
            journey takes a median of 2 h. The routines were authored with parts of the day of
            at least 4 h so that they can be followed. This is a living-world deficiency for a
            later step, alongside relationship saturation.
       S8 COMPLETE. Milestone B is demonstrated and awaits the operator's test (on 266daf7;
       10c does not change its claims).
       F-1 and F-3 (AC-1: independently installable packs; a controller limited to actions it
       knows by name) are carried to S9 as material findings (step-09 §10.1).

  S9   Market Town and AC-1 — six PRs (step-10, frozen 2026-10-07; operator approved ARC-35)
       11a  installable System Packs                PR 11a (GitHub #36), merged c472636
            `sdk/rust` (`SystemPack`, `installed!`), `systems/installed` as the build's only list of
            packs, `worldpack` naming only presence and movement, the members glob `systems/*`
            (ARC-33, DEP-12). The I-2 vocabulary scan is `tests/acceptance` (ARC-35 point 7).
            A canary install touched only `systems/**`, `worlds/**` and one `Cargo.lock` path
            package. Reviewed before merge:
            - gates re-run (428/0);
            - my own plant ("wages" in sdk) failed the scan by file and line;
            - kernel/contracts/persistence/server diff empty.
            The social-cafe 300-day output is unchanged (E-0 sha reproduced by the
            implementer). The PR must be merged with a merge commit, which the scan's range uses.
       11b  items and organizations as content kinds  PR 11b (GitHub #39), merged ae1a315
            `world.yaml`'s `items:` and `organizations:` name files under `items/` and
            `organizations/` with tags, a note and sections (ARC-36: an authored Item is a kind,
            and holdings are counts). Their ids come after people's, so no existing id or genesis
            fact moves. The I-2 scan admits words, not lines. Reviewed before merge:
            - gates re-run (441/0);
            - my own plant (`// an item shop` in `worldpack/src/read.rs`) was refused naming `shop`;
            - the diff touched no contracts, kernel, persistence, server, clients or systems.
       11c  complete affordances (F-3)              PR 11c (GitHub #40), merged c5dc51c
            An affordance may carry the exact request its pack would accept (`Affordance<P>.payload`,
            `Offer::complete`, ARC-34). The paced controller attempts an available one at a fixed
            rate of 20 in 100, frozen before the market exists (I-9). CP-3 is shown with a
            test-only pack the controller was never compiled against. Rebased onto ae1a315 and
            merged second. Reviewed before merge:
            - gates re-run on the rebased head (456/0);
            - my own mutation (`ATTEMPTS_OFFERED = 0`) failed the CP-3 ring test and the
              byte-identity test;
            - the contract change is additive;
            - the worst-case `chimes` measurement passed at 20.
       The precursors are complete. On c5dc51c the I-2 scan reads all three as merged, and the
       social-cafe 300-day sha is still E-0 (step-10 §9 E-3).
       11d  owning and giving things                PR 11d (GitHub #43), merged 70e532f
            The first half of the measured AC-1 transformation. `item` declares kinds, `inventory`
            alone writes what people and organizations hold and refuses any fact it may not take, a
            person carries at most six (ARC-37: without it the unseated Otto absorbs every item), and
            `item-transfer` offers a complete `give` per kind held, which the unchanged paced
            controller attempts. `worlds/market-town` is Social Café plus the three packs and their
            content. Reviewed before merge:
            - the change set, checked on the actual merge diff `70e532f^1..70e532f`: 0 paths outside
              `systems/`, `worlds/`, `Cargo.lock` and Markdown;
            - gates re-run (479/0);
            - my own 300-day market-town run, seed 7: 0 faults, 15.2 s, every seat moved and talked in
              every bucket;
            - my own 30-day save holds `items-transferred` facts, each caused by an action, 37,090
              facts in all — the implementer's count;
            - my own mutation, `PERSON_CAPACITY` 6→7, failed two capacity tests.
            F-37 (authoring's `Seeding` doc said sections see earlier genesis facts; none are applied
            before every section is seeded) is fixed by a docs-only PR outside the AC-1 range.
       11e  work, money, shops and consumption      PR 11e (GitHub #46), merged 2dddda8
            The second and last half of the measured AC-1 transformation; the market is six packs
            (ARC-35 note, operator QS-35). `economy` owns wallets and shops and is the only mover of
            money; `employment` turns attendance at a shift into `wage-due` and production, never
            touching a wallet; `consumption` offers `eat` and `drink`; `inventory` gained
            `items-produced` and `items-consumed` and is still the only writer of holdings (ARC-38).
            The unchanged paced controller buys, eats and drinks; two people work by following the
            routines they already had. Reviewed before merge:
            - the change set, checked on the actual merge diff `2dddda8^1..2dddda8`: 0 paths outside
              `systems/`, `worlds/`, `Cargo.lock` and Markdown;
            - gates re-run (510/0);
            - my own 300-day market-town run, seed 7, with `--save`: 0 faults, 372,755 facts (the
              implementer's count), 33.7 s; `inspect` shows 2,717 `items-consumed` and 3,300
              `money-transferred`, and no `wage-unpaid`;
            - my own mutation (the payer is not debited, which breaks money conservation) failed two
              economy tests, the buy test among them.
            **Known gap (L-13):** a bounded-horizon economy, not a closed one. Ten of twelve people
            have no income and live on endowments sized for the measured 300 days; past that they run
            out. Closing it (more jobs, or income without one) is a later step's work.
            F-47 (a pack owns one section, so a shop is authored on its operator) and F-48 (an offer
            carries one unavailability reason) are framework limits worked within; both are carried
            to the S9 closeout.
            The measured transformation is complete: 11d `70e532f` and 11e `2dddda8`.
       11f  the proof                               PR 11f (GitHub #51), merged fea2516
            Outside the AC-1 range. `tests/acceptance/tests/ac1_composability.rs` runs ARC-35's
            three checks: the two transformation merges change only `systems/`, `worlds/`,
            `Cargo.lock` and Markdown; only `systems/` depends on a market pack (normal and build
            edges, QS-54); Market Town's files are Social Café's plus sections the six packs own.
            Check 1 fails, never skips, on a shallow clone. `market_town.rs` makes CP-4 a committed
            300-day test, `market_composition.rs` is AC-2 at world level for the six market packs,
            and `milestone_c.rs` drives Milestone C through the real server with a real SIGKILL.
            No pack, world or framework file changed. Reviewed before merge:
            - gates re-run on the PR head (526/0);
            - the diff touched no pack, world or framework file; the only change under `worlds/`
              is market-town's README;
            - my own mutation, a comment naming `mineworld_inventory` planted in
              `server/src/lib.rs`, failed check 2, naming `server/src/lib.rs:84`; reverted;
            - after the merge, `ac1_composability` passes on main itself, 13/13, on a non-shallow
              clone.
            DP-5 is ruled a bounded deviation, not a material stop. Milestone C's claim, "works and
            earns", is located in the save: Alice arrives during the shift, then `shift-ended` with
            time worked, `wage-due`, and the payment. "Present at shift start" was a wrong planning
            assumption. Content finding, not fixed here (I-9): Alice's routine and her shift both
            start at 05:30, so she is always late; a content issue for a later step.
       S9 COMPLETE (2026-10-07).
            AC-1       demonstrated as ARC-35 measures it, within ARC-33's static-linking boundary
                       (installing = a directory, two lines in systems/installed, a rebuild; without
                       a rebuild is ARC-8, outside MVP-0) — ACCEPTED by the operator 2026-10-07 (QS-65),
                       who ran the checklist on main: all passing
            AC-2       confirmed for the six market packs at world level, beside S6's movement and
                       S8's social packs
            CP-4       the market lives 300 days, as a committed test (market_town.rs)
            Milest. C  demonstrated, awaiting the operator's review
          Known limits carried forward (step-10 §4.6.6):
            F-47       a System Pack owns one section, so a shop is authored on its operator (ARC-38);
                       lifting it is framework work for a later step
            F-48       an offer carries one unavailability reason: out of stock, cannot pay and
                       cannot carry all read TargetUnavailable
            F-41       item kinds and organizations have no names; a listing shows ids (S12)
            L-12       people walk ~8 m per in-world hour headless; routines are authored in ≥ 4 h parts
            L-13       a bounded-horizon economy: ten of twelve people live on endowments sized for
                       300 days
            Rel. sat.  relationships never decay; the social graph saturates after ~60 days
            QS-10      `sleep` and needs are still open (MVP §5); `eat` and `drink` closed by
                       consumption
            DP-5       shift-started.present is false whenever routine and shift begin at the same
                       minute — Market Town's content (Alice, 05:30), for a later step
            F-58       persistence's kill_and_resume test links the market packs through worldpack
                       and the installed set; check 2 reads normal and build edges (QS-54)
            S13        CI must check out with `fetch-depth: 0`, or the AC-1 test fails (by design,
                       never a skip)

  S15  Bodies and physical interaction — five PRs (step-11, DESIGN FROZEN 2026-10-07, revision 1;
       operator decisions QB-1 resolve before recording, QB-10 nudging, QB-2 withdrawn, QB-15 F1
       registration at start-up; QB-16 decided and tested in 12b; QB-17 deferred; the remaining
       QBs as recommended). Placed in §3 by step-11-bodies §12.1:
       12a  the arrival-resolver seam               PR 12a (GitHub #56), merged 03f1d7c
            A framework precursor that names no physics (ARC-39). presence asks every registered
            `ArrivalResolver` what an arrival achieves before it records it, and records only that:
            the walker's `arrived`, one `arrived` per person displaced, and `stopped-short`. movement
            states through `arrivals()` and names no resolver. The installed set gained an optional
            `resolution:` line, still `[]`, which `worldpack::compose` registers once per process.
            presence is now v3, so a save from before 12a is refused by name. Proven with synthetic
            resolvers in `tests/acceptance` only. Reviewed before merge:
            - gates re-run on the PR head (542/0), `resolver-yard`, `cafe` and `clock` PASS;
            - the diff touched no kernel, contracts, server, persistence, cognition or worlds path;
            - my own mutation, `stopped-short` suppressed while the shortened arrival was kept,
              failed four acceptance tests (RS-3, RS-4, RS-5, RS-6); reverted;
            - after the merge, `ac1_composability` 13/13 and `precursor_vocabulary` 4/4 on main.
            Both 300-day seed-7 digests are unchanged (I-7). DR-3 accepted: one 988-line test support
            file. DR-4 accepted: three pre-existing words are allow-listed in `seam_vocabulary.rs`.
            Follow-up FU-12a-1: the next PR allowed to edit movement's `action.rs` and worldpack's
            `read.rs` rewords those comments and removes the entries.
       12b  people: walls and nudging               PR 12b (GitHub #59), merged 9c617ed
            The first resolver pack. `systems/bodies` (DEP-13: `rapier3d =0.36.0` with
            `enhanced-determinism`, pinned in the pack's own manifest, named only in `rapier.rs`) is
            the build's only registered resolver. A place file's `body:` section gives a place a floor
            and solids; an arrival into it stops at walls and furniture, nudges the people in the way
            (≤ 310 mm, ≤ 2 generations, ≤ 4 people), and is verified on integers so no two people
            stand closer than 595 mm (blocked → halved → stay). Head-on walkers keep right and pass
            (QB-16). A crossing into a crowded doorway lands at the nearest free point, which a
            capacity check at load guarantees (QP-7). A guard on the starting state replaces ARC-39's
            reaction guard (QP-1). `worlds/bodies-yard` is the integration world: 30 days, 30 803
            requests, no violation; without bodies, 0 mm overlaps; SIGKILL and resume byte-identical;
            arm64 and x86_64 under Rosetta agree. No place of social-cafe or market-town has a
            `body:`, so both 300-day digests are unchanged. Reviewed before merge:
            - gates re-run on the PR head (582/0);
            - the root `Cargo.toml` has no diff; no kernel, contracts, server, persistence or
              cognition path; `rapier3d` and `parry3d` used only in `systems/bodies/src/rapier.rs`;
            - my own mutation, `CLEARANCE` 300 mm, failed
              `resolve::tests::verify_then_degrade_keeps_the_pair_apart`; reverted;
            - after the merge, `ac1_composability` 13/13 and the I-2 scan 4/4 on main.
            PB-14(b) FAILED as frozen (2.06× on bodies-yard; QP-9's opt-level remedy did not move it
            and was reverted) and was re-scoped by the primary session after the failure (DB-10):
            (b1) ≤ 25 s on bodies-yard PASSES at 19.3 s; (b2), QB-11's ≤ 1.5× on the towns, is
            carried to 12d unchanged. Also carried to 12d: F-B7 (the café's doorway point 200 mm from
            its wall) and FU-12a-1.
       12c  objects: push, kick, throw; shove        PR 12c (GitHub #67), merged 889d217
            An item file's `body:` section is one loose object (ARC-36 note), placed at genesis in a
            second generation under eight checks. Walking into one pushes it; the resolver predicts
            every push and resolves the stride with objects solid when a push would jam, so nobody
            ends inside a box. `kick`, `throw` (target-less, the object in the payload) and `shove`
            (through presence's `arrivals()`) are complete affordances the unchanged paced controller
            attempts. Flights are Rapier's, resolved at the instant and verified on integers. bodies is
            v2; it reads `mineworld_item::is_declared` and nothing else from `item`. Proven on
            `worlds/bodies-yard` with 16 objects. Reviewed before merge:
            - gates re-run on the PR head (636 passed, 0 failed, 1 ignored), `resolver-yard`, `cafe`
              and `clock` PASS;
            - no forbidden path touched: the merge diff lies under `systems/bodies/`,
              `worlds/bodies-yard/`, `tools/cli/tests/`, `Cargo.lock` and Markdown;
            - my own mutation, `KICK_REACH` 800 → 1 000 mm, failed
              `a_kick_reaches_800_mm_and_no_farther`; reverted;
            - after the merge, `ac1_composability` 13/13 and the I-2 scan 4/4 on main.
            Both towns' 300-day seed-7 digests are unchanged (neither installs bodies yet).
            **AO-2, recorded honestly: it failed as frozen.** The activity criterion "every rare
            action in every 10-day bucket" failed on every rung of the frozen ladder (c1, p1, p2). The
            primary session then added two rules after measuring — p3 (unaimed kicks and throws head
            for the room's free centre) and p4 (launched objects rest 300 mm clear of solids unless
            blocked) — and it failed with each. DO-18 is a defect fix to p3 (a kick could drive the
            object into its kicker), not a new rule. AO-2 was replaced by AO-2′ after those failures,
            and AO-2′'s clause (b), "every moved object rests 300 mm clear of solids", was replaced by
            (b′) reachability after measuring that (b) failed on every seed: (b) forbade ordinary
            pushes against a pillar, which are legitimate, and its intent was that every object stays
            interactable, which (b′) states. AO-2′ with (b′) holds on seeds 7, 8 and 9. Every
            correctness claim (literals to ± 1 mm, the full scan, determinism, Rosetta) passed as
            frozen. Cost: bodies-yard's 300-day run is 30.7 s with objects (≤ 40 s, PASS), 3.1× its
            copy without bodies, recorded as information.
            Carried to 12d: QB-11's ≤ 1.5× on the towns (DB-10 (b2), never re-scoped), F-B7,
            FU-12a-1 and FU-12c-1 (a stride away from somebody within the controller's offset is
            swept with them, DO-11).
       12d  the town gets bodies (digests re-baselined here, and only here; QB-11's bound on the towns;
            S12's item names, R-PK-2)
       12e  the 3D client (Jolt, DEP-14), after the visual slice (now on main as #50)
       Each PR is detailed to the commit and frozen in turn. 12a, 12b and 12c merged; 12d and 12e not
       frozen.

Next, framework:  S15 12d, the town gets bodies — detailed to the commit in step-11 by the planning
                  session on `mvp0/s15-12d-plan`, then frozen and implemented in a fresh session. S15
                  precedes S14 (step-11 §12); S13 13b's AC-8 reference values wait for 12d.
Next, operator:   AC-1, Milestone B and Milestone C ACCEPTED 2026-10-07 (the operator ran
                  milestone_b, ac1_composability, milestone_c, market_town and a 30-day run on
                  main, all passing). VIS-3D-GODOT-2 accepted after the operator played it. Nothing pending with the operator.

Remaining:  S15 (12d–12e), S10 (reduced), S11 (authentication, admin frames, deltas), S12, S13,
            S14; Milestones D and E

Visual track (parallel, never blocking the above; ARC-20):
  VIS-2D-1         town accepted as default style (ARC-14); milestone not yet packaged
  VIS-3D-GODOT-1   route D+ ACCEPTED by the operator as the interim standard, 2026-10-07 —
                   not a final acceptance; refinement continues later. Fixed afterwards: the
                   hand and pack clipping, and the head sway while running. Before it, the
                   CharMorph candidate FAILED (2026-10-06) and is kept as pipeline validation
                   only (VISUAL_FIDELITY §9.2).
  VIS-3D-GODOT-2   ACCEPTED by the operator, 2026-10-07, after playing the combined session
                   (standalone and connected, with the character): every point passed.
                   Both are on main as of #50 (squash, 690c9d0).
  VIS-3D-UE5-1     parked (ARC-21)

Toolchain:  rust 1.97.1, Godot 4.7.2, Blender 5.2.2, Python 3.14.7
```

## Why the framework track stopped, recorded so it does not recur

Between 05d's merge and 2026-09-29 no framework work was scheduled. Every PR in that window
(GitHub #6, #8–#18) was visual or process documentation, although the operator's direction was
explicit that Milestones A–E continue and that the visual track never blocks them. Nothing was
waiting on the operator: S4 was frozen and ready. The cause was the primary session directing
every agent at the visual track.

**Standing rule from here:** while any framework step is unblocked, at least one agent is
working on it. The visual track runs beside it, never instead of it.

**Post-merge rule, restated:** after every merge, update the PR document, its step, and this
section before starting the next PR on that track.

## Governance and merge order (operator, 2026-09-25)

Project-level rules and revisions to frozen specifications merge into `main` **independently of
implementation work**, and as soon as they are agreed:

Since 2026-09-26 this happens through pull requests against a protected `main` (`D-12`); the
shape below is unchanged, only the mechanism that enforces it.

```text
docs/engineering-rules ──ff──► main          (10dc9ef, merged 2026-09-25)
                                  │
                                  │  authoritative specs
                                  │
PR 01 branch ─────────────────────┤  frozen scope, untouched mid-flight
  implementation                  │
                                  ▼
                            review PR 01 against the latest main
                                  │
                            approve implementation
                                  │
                            sync with main
                                  │
                            final checks → merge PR 01
```

Two reasons this is not deferred until PR 01 merges. A governance decision must own its own
commit, so that "why did 3D move from non-goal to required architecture target?" is answerable
from history without reading an implementation diff. And any session that starts other work
before PR 01 is reviewed must read the *current* rules from `main` — leaving them on an
unmerged branch reproduces exactly the risk D-10 was recorded to remove.

**PR 01 does not synchronize with `main` mid-flight.** Its scope is frozen and unaffected by
D-10 (§7), so pulling the docs commit into its worktree would add interference for no change in
what it must build. It synchronizes after implementation is approved.

## Autonomous execution authorization (operator, 2026-09-25)

The operator authorized the primary session to act as reviewer and approver for the design
documents, PR plans, architecture reviews, implementation reviews and local integration decisions
required to complete MVP-0, and to continue through step boundaries without pausing for routine
approval.

What this changes:

```text
design → self-review against the frozen specs → record the review → approve
       → implement → validate → review → semantic commit → local integration → next step
```

- The `DESIGN FROZEN` gate stays, but the approval recorded in it may be this session's, and each
  design document carries the review that justified it (see step-02 §8 for the shape).
- Remote PR creation is now part of the flow (`D-12`), and `main` is protected, so integration
  happens by opening a PR rather than by a local merge.
- Reviewing and approving a design remains this session's authority; **merging a PR into a
  protected `main` remains the operator's**. Every other authority boundary
  stands: frozen invariants still require an explicit revision with evidence, and an architecture
  review trigger still stops feature work.

What this does not change: the obligation to record decisions, evidence, deviations and known
limitations. Self-approval without a recorded review is not approval.

## Review criteria carried into PR 01's review (operator, 2026-09-25)

D-10 does not invalidate PR 01, but the review must confirm that rather than assume it. The
governing question:

> **Does anything in PR 01 accidentally introduce assumptions that constrain the S2 spatial
> contracts?**

Specifically:

```text
1  Entity carries no x/y, tile coordinate, or any other positional field
2  Person inherits no movement or render concept
3  Relation assumes nothing about endpoints sharing a 2D map or any spatial frame
4  the component abstraction is bound to no renderer
5  the id and component model leave normal room for a future spatial component
```

If all five hold, PR 01 needs no rework for D-10. A violation of any of them is a material
finding against the S2 gate in §2, not a style note.

## Process facts for this effort

- Planning documents live in `.structured-coding/plans/mvp0/` and **are tracked in Git**, a
  deliberate deviation from the skill default, recorded in `CLAUDE.md` §3.2.
- Project standards are declared in `.structured-coding/standards.md` with `review.trigger`
  at `commit`. The helper reports; it never blocks. `cargo` checks require one
  `standards.py approve` before they run, and report `INCONCLUSIVE` until a workspace exists.
- No host hooks are registered. The `continuity`, `checkpoints`, and `standards` presets are
  off; their obligations are met procedurally.
- Synchronization owner for parent-document updates after a merge: the planning session, per
  the skill default. The implementation session owns updating its own PR document.


## Operator requirement recorded 2026-11-22 — intent to a playable world

The operator clarified the product destination during the Codex handover: anyone should be
able to compose worlds, objects and interactions, structured memories, and strategies using
MineWorld infrastructure, supported by rich playable demonstrations. Onboarding must ultimately
accept a few sentences or a simple Markdown brief and let an agent build and launch a playable
world in one user-facing step. This makes the creator experience in `docs/VISION.md` §5 an
explicit end-to-end product goal.

This entry records the requirement; it is not a DESIGN FROZEN implementation contract and does
not silently amend the approved MVP-0 release scope. A subsequent design must define the input
contract, supported world capabilities, installation and generation path, failure recovery,
resource/spending limits, and measurable acceptance. Its evidence must include at least two
materially different briefs, generated artifacts, a real server/client interaction, persistence
and restart, elapsed time, and manual interventions. Existing executable guide checks and
recorded model-free MCP play sessions are prerequisites, not proof of agent-authored worlds.
The coordinator must explicitly resolve release placement when that design is reviewed.

## Operator ruling recorded 2026-11-22 — S30-j runtime fidelity A

The operator approved “采用 A，按推荐修改并审查验收契约” for F-S30j-10.
The bounded runtime acceptance amendment is recorded in step-30 §16.4 and the
S30-j PR ledger §16. It preserves independent-draw production semantics and fixed
inputs, keeps balance tolerances for eligible stratified attributes-owned rows,
and requires direct independent-draw correctness/invariance checks with retained
full discrepancy diagnostics and historical FAIL evidence. This is neither a
release-scope reduction nor an automatic acceptance PASS. The amendment subsequently
passed independent design and final review at executable/test head `7628805f`, with
final documentation head `22e34273`. Targeted local tests and four discriminating
mutations passed; original failed evidence remains unchanged. Cross-platform digest
comparison and other recorded integration gates remain open; S30-j stays release-blocking.

## Operator delivery target recorded 2026-11-22 — first MVP within two days

The operator requests the first MVP within two days (target: 2026-11-24 evening,
America/Los_Angeles), with timely updates to the existing progress page and tangible
playable output. This establishes priority and target, not a waiver of approved
MVP scope or unexecuted acceptance. The coordinator must distinguish local reviewed
implementation, public PR/merge state, actual playable artifacts and full acceptance.

The immediate checkpoint is an honestly labelled local macOS 2D/3D candidate, followed
by integration, persistence and hands-on acceptance. A previously built exact-source
`bcee3173` candidate already passed packaged 2D/3D/both smoke and a saved-history replay,
but its review found an exported 2D resource-root omission causing a 477 mm seat-pose
error and a separate unresolved windowed-click failure. Those concrete delivery defects
are the active packaging lane's priority. Existing complete-MVP obligations remain;
the evidence does not yet justify a guaranteed full-scope two-day delivery claim.
Unproven CI P3 performance work must not displace these playable-delivery repairs.

Confirmed delivery checkpoint: PR #530 merged at 2026-11-23T05:01:29Z (November22
Pacific), merge `b457a94d9a1ace6a39005de683cc393886e19288`, after explicit operator
approval of reviewed head `4cd160bb`. The runtime diagnostic export dependency is
closed; current tools exclusion is preserved. This is one completed repair PR,
not full release or MVP acceptance. Step-23 §18.7 and the repair PR ledger record
the same result. Remaining local stacks and playable validation continue separately.

### November 23 actual play feedback and playable-MVP reconciliation

The local trial artifact subsequently completed its bounded graphical/pose/replay
checks at source `703aa8dc` (export `e3f20718`), but actual operator play exposed
startup feedback and living-world integration gaps. The successful scripted
checks above do not establish meaningful resident behavior or complete gameplay.
The operator's clarified first-MVP loop and current audit are recorded in
[the playable-MVP reconciliation](operator-playable-mvp-20261123.md). It records
requirements and draft implementation amendments, not a new blanket design freeze.

Current repairs: truthful startup UI; packaged town-controller activation; private
local-host clock capability. Operator explicitly approved reuse of existing
getrandom for that capability. Demo requirements: USD 10,000 initial new-player
assets, realistic configured item prices, **2000 kcal/day configurable**, persistent
contextual resident memory and the shopping/consumption/save-resume player loop.
Existing hunger units and template replies do not satisfy those new requirements
by relabeling. Social Cafe remains a removal witness; Market Town's richer actual
packaged play must be validated. Shop hours, personal residence semantics and
single-player sleep advance have explicit design gaps in the reconciliation.
Update 2026-11-27: shop hours (PR N1) and single-player `sleep-until` advance
(PR N2) are DESIGN FROZEN in [`pr-nightlife.md`](pr-nightlife.md) (operator ruling
Q-L1 … Q-L5 as recommended; private residences deferred). N1 can start on main;
N2 follows N1, and its packaged client commit waits for launcher prerequisites P1–P3.

Operator also requests a future scalability/hosting plan for hundreds/thousands
of residents while retaining clean code and measured performance. Section7 of
the reconciliation records cost domains, proposed experiments, local-to-hosted
deployment stages and upgrade triggers. No unsupported capacity number, hosted
infrastructure purchase or new heavy benchmark is authorized by that roadmap.


## Operator-authorized backlog integration checkpoint — 2026-11-23

Five PRs merged after explicit operator authorization, independent review and
required checks: #521 water corpus test (`2d93776d`), #522 system-version
expectations (`1fe14a51`), #523 Cargo failure reporting/evidence (`78e49c7f`),
#525 guide recording boundary validation (`02b17504`), and #526 canonical CI
execution ledger (`79c2fc5e`). Targeted local evidence is retained separately
from remote checks; skipped full matrices are not suite passes.

These merges close bounded backlog work. They do not complete playable MVP
acceptance. Release #498/#524/#529, actual startup performance, final exported
living-world trial, and the proposed nutrition/dialogue/nightlife work remain
open at their documented boundaries. Next ready delivery work is startup
measurement/packaging validation followed by the existing integration trial;
nutrition engine design is independently reviewed before operator freeze.

## Dialogue + memory design frozen — 2026-11-27

Operator ruling 2026-11-27 ("同意三个都按推荐冻结"): Q-D1…Q-D5 of
[`pr-playable-dialogue-memory.md`](pr-playable-dialogue-memory.md) answered as recommended; design
DM-20261127-3 is DESIGN FROZEN with its contract
[`pr-playable-dialogue-memory-contract.md`](pr-playable-dialogue-memory-contract.md). R1 local runtime
(installed Python + local `qwen3.5:4b`, rule-only fallback); Market Town profile (LM Alice, human Vera, 3D
Wes); bounded local live gate (≤ 8 calls, ≤ 180 s inference, $0). Delivery is two PRs: PR-A (C1, absolute
consult deadline and gateway accounting, `ARC-57` dated note) on `main` @ `8c971f0f`; PR-B (C2–C5: profile,
supervised cognition child, corrected-recall acceptance, package and live gate) after the recovered client
integration stack (`e37ce9fd`) and PR-A merge. Bounded resolutions B1–B3 (`--fresh` deletes the world's
cognition store; per-user cognition profile; cross-platform CI with a Mac-only live gate) are recorded in the
design §0 and may be overruled by the operator. Operator check 2 stays open until PR-B's live gate passes.

## Nutrition engine design frozen — 2026-11-27

Operator rulings 2026-11-27 ("同意三个都按推荐冻结"; "营养设计那两点、S34-c3 也全都同意你的推荐"): Q-FE-1…Q-FE-6 and
C-FE-2 of [`step-fe-food-energy.md`](step-fe-food-energy.md) answered as recommended. PR FE-a
([`pr-fe-a-food-energy-engine.md`](pr-fe-a-food-energy-engine.md), contract
[`pr-fe-a-contract.md`](pr-fe-a-contract.md)) is DESIGN FROZEN on `main` @ `24dbc3bf`. Market Town content
PR FE-b stays blocked on its own design and freeze.

## Operator ruling 2026-12-05 — MVP-0 split into social simulation and town game

Operator ruling, 2026-12-05 (in Chinese; translated): *"Split the first MVP into two parts: social
simulation, and the town game."* The operator approved the proposed split as follows.

- **Part A, social simulation (headless) — milestone MVP-0A.** Market Town runs headless with its
  current mechanisms: routines and the wake spread; eating and food in kcal, with buying food
  (issue #600 in flight for the motivated controller); work and money; dialogue memory (#565); rule
  and LLM controllers. The trial is a command checklist: run the world, change a setting, re-run
  with the same seed, confirm the same result, and inspect the fact/event log. No new tooling: the
  experiment runner and export of the research-use plan (PR #667) belong to the next milestone. The
  operator wants Part A kept high-level: step-level or line-level world time is explicitly not in
  scope.
- **Part B, town game — milestone MVP-0B.** The 2D/3D playable town, as the current MVP trial plans
  it, gated additionally on #608 (sit and stand), #658 (arm clearance), the neck refit and trial
  packaging.
- **Shared core.** Both parts compose the same Systems and rules, with no fork. Part B is Part A plus
  presentation and a player.

Consequences recorded in this change: `docs/MVP.md` gains §13 (scope, acceptance lists A-1 … A-9 and
B-0 … B-5, the shared-core rule, and the §9 criteria neither milestone closes); §1 and §4 of this
document name the two milestones; [`trial-a-social-sim.md`](trial-a-social-sim.md) is the MVP-0A
command checklist, audited against the `mineworld` CLI at `963f0ae5`. No §9 criterion is removed or
relaxed, no frozen PR design changes, and no code changes. The milestone handoff draft #592 is
revised separately to match (its required changes are listed in the PR that records this ruling).
