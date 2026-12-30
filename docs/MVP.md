# MineWorld MVP-0 — Composable Worlds

> **MVP success is not measured by how intelligent an NPC appears. It is measured by whether
> materially different games can be constructed by composing independently installable systems
> without modifying the kernel.**

**Status:** frozen MVP definition for v0.1 planning
**Audience:** coding agents. Vocabulary: [`CORE_CONCEPTS.md`](CORE_CONCEPTS.md). Layering:
[`ARCHITECTURE.md`](ARCHITECTURE.md). Packaging: [`MODULE_SPEC.md`](MODULE_SPEC.md). Mandatory
pre-implementation rules: [`ENGINEERING_RULES.md`](ENGINEERING_RULES.md).

**Revision 2026-09-25.** [`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §§2–3 and §10 promote an
embodied 3D client from "after the kernel stabilizes" to a required architecture target with its
own reference demo. This document is revised accordingly: §7 now defines three presentation
modes and two reference demos, and §9 gains `AC-13` and `AC-14`. The primary criterion `AC-1` is
unchanged.

**Revision 2026-12-05 (operator ruling).** The first MVP is delivered as two milestones over one
shared core: **MVP-0A, social simulation** (headless Market Town) and **MVP-0B, town game** (the
playable 2D/3D town). §13 defines both milestones, their acceptance lists and the shared-core rule.
No requirement of §§1–12 is removed or relaxed: MVP-0 as a whole is complete only when both
milestones are accepted **and** every criterion of §9 holds.

---

# 1. What the MVP is for

The MVP is not an attempt to build a life-simulation game, and not an attempt to demonstrate
convincing NPC dialogue. Generative-agent work has demonstrated conversational plausibility
many times over; repeating it proves nothing about this architecture.

The MVP exists to answer one question:

> Can two materially different games be built by composing modules, without touching the
> kernel, `Person`, the renderer, or the controller implementations?

---

# 2. The primary acceptance test

## World A — Social Café

```text
Entities:
    Person
    Place

Systems:
    Time
    Movement
    Conversation
    Relationship
    GroupActivity
```

Available behavior:

```text
walk
talk
get to know people
invite
do something together
```

## World B — Market Town

Same kernel. Same `Person` schema. Same renderer. Same controllers. The only change is
installed systems and world configuration:

```text
+ Item
+ Inventory
+ Economy
+ Employment
```

Available behavior becomes:

```text
own items
exchange items
work
earn money
spend money
run a shop
```

## The test

```text
World A
+ install economy
+ install inventory
+ change world config
= World B
```

The MVP succeeds only if that transformation requires **no modification** to:

```text
kernel
Person
renderer
controller implementations
```

This is the highest-level acceptance criterion of the project, and it is frozen.

---

# 3. MVP world content

One very small town, sized for iteration speed rather than richness.

```text
10–15 Persons

5 Places:
    apartments
    cafe
    convenience store
    park
    workplace

~20 Item Types

2 Organizations:
    cafe
    store

2 Jobs
```

*Amended 2026-10-20 (operator ruling).* Every place some routine visits is at most two doors from every
other such place, so a stateless controller reaches any of them: through its door if it is adjacent,
otherwise through the hub first. A place no routine names may lie further in: a town's station adds a
hall that routines visit, and inner rooms behind it (the platform, the ticket bay) that are excepted
(`MODULE_SPEC.md` §4.3).

*Amended 2026-12-29 (operator ruling, item 52; `pr-lakeside-homes.md`).* A home may lie further in than two
doors: Lakeside's cottages open onto a yard behind the lane, three doors from the bakery. The limit was for a
controller that finds only what is two doors away; since `ARC-75` a person's walk is planned over any number
of doors.

---

# 4. MVP systems

Enable only:

```text
Time
Places
Movement
Schedule
Conversation
Relationships
Inventory
ItemTransfer
GroupActivity
BasicEconomy
BasicEmployment
```

Do **not** implement yet:

```text
romance            children           health
crime              combat             vehicles
property market    education          construction
business ownership complex interiors  travel between cities
```

Each omission is a System Pack that a later world installs. None of them may require a kernel
change to become possible — that is exactly what the MVP is testing.

---

# 5. MVP interactions

A Person can:

```text
move            talk             work
eat             buy              give item
invite          accept invitation  reject invitation
join group activity  leave group activity
sleep
```

That set is sufficient to observe whether interesting social trajectories emerge. Emergence is
a welcome observation, not an acceptance criterion.

**Added 2026-10-18 (operator, primary session).** `sleep` and two needs, hunger and tiredness, are
in MVP-0. They were planned for MVP-1. They are designed in step 35
(`.structured-coding/plans/mvp0/step-35-needs-and-sleep.md`) as two optional System Packs, `sleep`
and `needs` ([`DECISIONS.md`](DECISIONS.md) `ARC-283` … `ARC-286`). The kernel does not learn that
people sleep or eat. Needs only motivate: in MVP-0 a famished or exhausted person suffers no forced
consequence. A world that does not enable the packs stays exactly as it was. The section shapes are
in [`MODULE_SPEC.md`](MODULE_SPEC.md) §§4.1–4.2.

---

# 6. MVP controllers

```text
8–12 LM-driven NPCs
up to 4 human players
```

Controller kinds:

```text
HumanController
RuleController
LMController
```

`LMController` supports Ollama plus one generic OpenAI-compatible endpoint. No sophisticated
multi-agent framework is required, and none should be introduced.

Per the implementation sequence in [`../CLAUDE.md`](../CLAUDE.md) §5, **no language model is
attached before the headless demo exists**. A seeded rule-based configuration must be able to
run the whole world with no model present.

---

# 7. MVP presentation

Three presentation modes, all first-class, all shipping within this effort
([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §2):

```text
headless        no renderer at all; the simulation's own truth
2D              Demo A — fast architectural validation
3D              Demo B — the experience the project actually exists to enable
```

Headless is the baseline: the world runs, persists, and replays with no client attached. The two
clients then prove the same semantic world can be inhabited two different ways.

## 7.1 Demo A — 2D living world

A simple Godot 2D client — isometric in the default Presentation Pack (`DECISIONS.md` `ARC-14`), a
north-up plan with no pack; nothing semantic depends on the projection (operator, 2026-10-08). Its
purpose is speed: it is the cheapest place to validate world
state, movement, interaction, multiplayer, persistence, agent behavior, and system composition.
It is a permanent integration testbed, **not** a temporary mock UI to be discarded once 3D
exists.

Must demonstrate: multiple Persons, Places, movement, conversation, relationships, basic items,
basic group activity, persistence, human and agent controllers, multiplayer connectivity.

## 7.2 Demo B — 3D walking world

An embodied first-person client. Visual fidelity is explicitly not the goal; interaction
correctness and embodiment are ([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §10).

This does not conflict with [`ART_DIRECTION.md`](ART_DIRECTION.md), which defines the default
*Presentation Style Pack* and its own acceptance criteria (§21). Those criteria judge the default
style pack once it is populated with assets; they are not gates on `AC-14`. MVP-0 ships the pack's
skeleton — manifest, art direction, references — and a Demo B built from simple geometry. Making
Demo B actually look like the references is MVP-1 work, and the reason the direction is fixed now
is so asset selection never has to be redone.

Must demonstrate:

```text
first-person or embodied player movement
camera / look controls
collision / basic navigation
walkable environment
enterable Place
NPC represented physically
approach NPC
spatially initiate conversation
interact with at least one Item / Object
human and AI-controlled Persons sharing the same world
server-authoritative state
```

## 7.3 Why both, from the start

The 2D client is easier, and that is the danger. Left alone it invites contracts that assume
tile-only movement, click-only interaction, instant movement, single-room places, no orientation,
and no local geometry — each of which quietly forecloses the 3D experience
([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §11). Every spatial or interaction contract in
this effort is therefore reviewed against one question before it merges:

> Can this reasonably support a Minecraft-like embodied 3D client later without redesigning the
> kernel?

The converse rule is equally binding: no mesh, animation, physics, skeleton, camera, scene tree,
or navmesh concept enters a generic MineWorld contract
([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §12).

# 7.4 What MVP-0 actually ships

MineWorld is not an application. It is **an installable world runtime, a set of developer tools,
and some reference clients** — closer in shape to Godot, a Minecraft server, or ROS than to a
game executable. The split that matters:

```text
             MineWorld
                 │
        ┌────────┴────────┐
        │                 │
   Infrastructure     Applications
        │                 │
   World Server       2D Client
   Kernel             3D Client
   Systems            Launcher, editor, studio — all later
   SDK
```

The left column is the project. The right column is what the project ships to show the left
column works, and a community creator may replace all of it.

MVP-0's deliverable is therefore a set of artefacts, not a demo video:

| Artefact | Invocation | What it is |
| --- | --- | --- |
| World server | `mineworld server worlds/social-cafe` | the authoritative runtime: state, systems, events, processes, persistence, networking, controllers. Runs with nothing attached. |
| 2D client | `mineworld-2d` | a real program you open and play: walk, see NPCs, click a person, talk |
| 3D client | `mineworld-3d` | a real program you open and play: WASD, mouse look, walk up to an NPC, aim, press E |
| Developer CLI | `mineworld create \| validate \| run \| inspect` | how a world author first touches MineWorld |
| Sample World Packs | `worlds/social-cafe`, `worlds/market-town` | copy one, change people, places and enabled systems, get your own world |

Explicitly **not** MVP-0: a launcher, a world editor GUI, a MineWorld Studio shell. Those are the
product surface over this runtime and are Phase 2 work; building a GUI before the runtime is
proven would be building the shell of a thing that does not exist yet.

# 8. MVP networking

One binary, three deployments:

```text
single player:         localhost
private multiplayer:   LAN / direct server
cloud:                 Docker deployment on a VPS
```

No matchmaking, no global account service, no server browser. Authentication is a server
invite token plus a player nickname ([`NETWORKING.md`](NETWORKING.md) §9).

---

# 9. Acceptance criteria

The MVP is successful only when **all** of the following hold. Each is stated as an observable
test, because an unobservable criterion is not a criterion.

| ID | Criterion | Observable test |
| --- | --- | --- |
| **AC-1** | Composability (primary) | World A plus installed Inventory/Economy/Employment plus config change yields World B, with no edit to kernel, `Person`, renderer, or controllers. |
| **AC-2** | Modularity | Disabling `ItemTransferSystem` removes item-giving interactions with no change to `Person` code, and the world still runs. |
| **AC-3** | Renderer independence | The simulation continues correctly while the Godot client is disconnected, and a client may reconnect to the running world. |
| **AC-4** | Cognition independence | Replacing the LM backend requires no change to the World Pack. |
| **AC-5** | Controller independence | A human takes control of an existing NPC without destroying that Person's biography, relationships, inventory, or employment. |
| **AC-6** | Persistence | Restarting the server preserves the world exactly. |
| **AC-7** | Networking | Several human clients inhabit the same world simultaneously and interact with the same NPCs. |
| **AC-8** | Local/cloud parity | The same World Pack runs on a laptop and inside a cloud Docker container with no semantic differences. |
| **AC-9** | Causality | Every significant state mutation traces to an `ActionIntent`, a `Process`, or a system `Event`. |
| **AC-10** | Bounded cognition context | After 100 simulated days, character history does not require feeding all historical events to a model; biography compression stays bounded while original event provenance is retained. |
| **AC-11** | Headless stability | A seeded rule-based configuration runs at least hundreds of simulated days with no renderer and no model. |
| **AC-12** | Determinism | The same initial state, inputs, system versions, and seed reproduce the same run, excluding explicitly non-deterministic external controller calls. |
| **AC-13** | 2D / 3D semantic parity | `Talk` initiated by clicking an NPC in Demo A and by approaching, looking at, and pressing interact in Demo B produce an **identical semantic core** — `actor`, `action_type`, `target`, payload — resolved by the same system to the same result. Neither client implements any validity rule: distance, availability, permission and willingness are all decided server-side. |

**Corrected 2026-09-26.** This criterion previously demanded a *byte-identical* `ActionIntent`,
which the renderer spike proved unachievable — and wrong to want. Three fields legitimately
differ: `action_id` and `issued_at` are per-request, and `actor_location` is *designed* to differ,
since a 2D client that models no position sends none. Demanding byte equality would have forced
the two clients to converge on things the contract deliberately lets them disagree about. The
comparison is defined once, in the server, so the S12/S14 test cannot quietly compare a different
set of fields.
| **AC-14** | Embodiment | In Demo B a player moves in first person through a walkable environment, enters a Place, approaches an NPC, spatially initiates a conversation, and interacts with one object, with all state authoritative on the server. |
| **AC-15** | **There is only one Alice** | A 2D client, a 3D client and an agent-driven Person are connected to **one running server** at the same time. Something a player does in the 2D client is visible in the 3D client, and an NPC carries the consequence forward: speak to Alice in 2D, then walk up to her in 3D, and Alice knows it happened. |
| **AC-16** | **Agent-native play** | An external agent (Claude Code first) connects to a running world **only through the MCP adapter** (step 27) and plays a full session: join a seat, walk to a Place, talk to a Person, buy an item, lose the connection and resume, have its seat taken over by a human and back. Every observation it receives is at least as information-rich as what a human sees and can infer on screen — current Place, people present and what they are doing, what it can do and why not, its own money, holdings, job, agenda, acquaintances and invitations, time, weather, recent events, where it can go — within the same perception limits. The server applies the same seats, validation, refusals, budget and persistence as for a human client and cannot tell the two apart (step-27 INV-S27-1…13). CI proves it with a scripted, model-free MCP client on Linux, macOS and Windows; the live Claude Code session is an operator check. |
| **AC-17** | **Creator onboarding** | A fresh agent with no prior context, given only `docs/guide/` and the generated reference `docs/reference/`, builds and runs a new world from nothing (the guide's `corner-shop`) within the onboarding harness's budget (step 25). Every command and file in the guide is executed by CI on all three platforms and passes; steps that need unmerged features are listed by name as pending, never counted as passed. The operator follows chapters 1–5 by hand. |
| **AC-18** | **Persistent, coherent, modular memory** | Memory is composed of installable scopes behind one typed interface — person-private memory, shared world memory stored once with access granted by perception, and memory anchored to Places and Items — each with typed, validated, documented parameters (step 28). After 300 simulated days in the café town, every person's memory stays within its configured bound (default 20 MiB per person, raisable only); no person can recall an event they did not perceive; what a person recalls about a Place or Item agrees with that Place's or Item's memory and with the world log; summaries never contradict retained detail; and the run is byte-reproducible across frame sizes and kill/resume. All of this holds with an LLM controller and with no LLM. A diagnostic view traces any recalled line to its source events and any forgotten item to the policy that removed it. |
| **AC-19** | **Pluggable evolution, decisions and forgetting** | World evolution (`happenings`), per-person decision models (`decisions.yaml`) and forgetting policies are each replaceable by a user-written plugin without a kernel edit (step 24). Each ships one bundled example that uses no LLM and one that uses an LLM. An LLM only proposes; its failures (malformed output, timeouts, exhausted budgets) fall back to the no-LLM path and the world keeps running. |
| **AC-20** | **One standard for every character** | Every named Person of the café town is built through the protagonist's character pipeline and passes the same per-character gates G-1…G-14 (step 26); no two named people look alike; each Person's look is the same in the 2D and 3D clients. The operator accepts the cast batch by batch through the review pages, batched into a milestone checklist. |

**Added 2026-10-14 (operator, primary session).** `AC-16`…`AC-20` record requirements the operator
set after the original fifteen: agents are first-class players with an information-rich interface
(step 27); creators must be able to onboard from the guide alone (step 25); memory is modular,
shared where events are shared, tunable and bounded (steps 24 and 28); evolution, decisions and
forgetting are pluggable with and without an LLM (step 24); and every character meets the
protagonist's standard (step 26).

`AC-15` is the criterion that distinguishes this project from a game. `AC-13` proves the two
clients *ask* the same question; `AC-15` proves they are looking at **the same world** rather than
at two consistent copies of one. It is also the most convincing thing the MVP can show a person in
thirty seconds:

```text
2D client ───────┐
                 │
3D client ───────┼──►  one MineWorld Server
                 │
agent  ──────────┘
```

## 9.1 What `AC-15` must record, and the false success it exists to exclude

"Both clients showed the same thing" is **not** evidence. Two clients each holding their own
Alice, kept in step well enough to look identical, would pass that reading and would mean the
opposite of what this project claims. The evidence must therefore name identity, not appearance:

```text
same world instance id
same Alice EntityId
same authoritative event sequence
same persisted state revision
```

The claim being tested is that **there is only one Alice**.

## 9.2 How Alice remembers, in MVP-0

`AC-15` must not become a reason to build a cognition architecture first. The minimum that
satisfies it is a projection, not a memory system:

```text
objective event log
      ↓
a conversation-history projection for Alice
      ↓
her controller's context
```

Alice knowing *"Player A spoke to me three minutes ago about X"* is enough. Episodic memory,
summarized biography, retrieval and forgetting are the MVP-1 evolution of this path, and
`CORE_CONCEPTS.md` §5's distinction between world truth, biography and subjective memory is
already the design they grow into. Nothing here contradicts it; the projection is simply the
first and thinnest member of that family.

AC-11 and AC-12 are what make the rest of the criteria testable in CI
([`ENGINEERING_STANDARDS.md`](ENGINEERING_STANDARDS.md) §§16, 22–24).

---

# 10. Sample worlds are integration fixtures

`Social Café` and `Market Town` are not demos. They are the project's primary integration
fixtures, maintained runnable throughout development, and major architectural changes are
evaluated by actually running them (§21 of the standards).

---

# 11. Explicit non-goals

The MVP is not:

```text
The Sims
inZOI
GTA
a Minecraft replacement
a photorealistic game
a massively multiplayer world
a demonstration of clever NPC dialogue
```

It is:

> A minimal proof that independent people, places, items, and organizations can inhabit a
> persistent networked world whose possible interactions are determined entirely by composable
> systems.

---

# 12. Delivery sequence

Each entry is at least one PR under the Structured Coding workflow
([`../CLAUDE.md`](../CLAUDE.md) §3).

```text
1  Vision + architecture + MVP specifications        (done)
2  Entity / Component contracts
3  ActionIntent / Event contracts
4  System interface
5  World clock + scheduler
6  Persistence
7  First trivial system
8  Headless demo
```

Everything after step 8 — the CLI and the server binary, the 2D client, Social Café, Market Town,
the 3D walking world, and the `AC-1` transformation test — builds on a kernel that already runs,
persists, and replays without a renderer or a model.

The 3D demo comes after the kernel, but the **contracts it needs do not**: spatial position,
orientation, interaction range, and the distinction between a move intent and rendered movement
are designed while the contracts are being written, not retrofitted once a 3D client exists.

---

# 13. Two delivery milestones: MVP-0A social simulation, MVP-0B town game

**Operator ruling, 2026-12-05** (original in Chinese; translated): *"Split the first MVP into two
parts: social simulation, and the town game."* The operator approved the split below as proposed,
and asked that Part A stay high-level: step-level or line-level world time is explicitly not in its
scope. The planning record is `.structured-coding/plans/mvp0/overall.md` (the 2026-12-05 entry).

## 13.1 What the split is, and what it is not

The split orders **delivery and operator acceptance**. It is not a change of architecture, of
ontology, or of the definition of done:

1. **One shared core, no fork.** Both milestones compose the same World Pack
   (`worlds/market-town`), the same System Packs, the same rules, the same decision lists and the
   same server-authoritative path. **MVP-0B is MVP-0A plus presentation and a player.** No rule,
   parameter, content file or System Pack may exist in one milestone's form and differ in the
   other's. A mechanism change that one milestone needs lands in the owning System Pack or in the
   world's configuration, and both milestones then observe it.
2. **No requirement is removed.** §§1–12 stay binding. `AC-1` … `AC-20` (§9) remain the definition
   of MVP-0 complete. Each milestone has its own acceptance list (§§13.3, 13.4); passing a
   milestone list is operator acceptance of that milestone, not a claim that any §9 criterion
   beyond those it names is closed.
3. **No research-only and no game-only rule.** The operator clarification of 2026-11-23
   (`../CLAUDE.md` §1.1; `VISION.md` §1.2) applies: a world runs without either renderer and
   without any LLM; simulation rules, authority, persistence and observations are shared across
   the headless, 2D and 3D entry points; domain behaviour never moves into a client to satisfy one
   use, and the game's rules are never forked for research.
4. **Order.** MVP-0A may be accepted before MVP-0B. MVP-0B's acceptance re-runs MVP-0A's list on
   the same source commit (§13.4, B-0), so the game is never accepted on a core the simulation
   milestone did not pass.

## 13.2 Scope of each milestone

| | MVP-0A — social simulation | MVP-0B — town game |
| --- | --- | --- |
| World | `worlds/market-town`, headless | the same `worlds/market-town`, played |
| Entry points | `mineworld run --headless`, `mineworld server` with no client attached, the inspection commands (`inspect`, `replay`, `biography`, `perceived`, `decisions`), the LM controller process (`python -m mineworld_cognition`) | the packaged 2D, 3D and 2D + 3D launchers, over the same server |
| Mechanisms in scope | routines and the seeded wake spread; food and energy in kcal, including buying food; work and money; dialogue memory; rule and LLM controllers | everything in MVP-0A, plus presentation, a human player, the player loop of the current trial checklist, seated bodies, and the trial bundle |
| Evidence form | a command checklist run by the operator: run → change a setting → re-run with the same seed → confirm the same result → inspect the fact/event log | the trial checklist played by the operator on a packaged bundle |
| Planning artefact | `.structured-coding/plans/mvp0/trial-a-social-sim.md` | `.structured-coding/plans/mvp0/mvp-trial-checklist.md` |

**Out of MVP-0A scope (next milestone).** The experiment runner (experiment files, arms, sweeps,
replicates), run manifests and data export (Parquet/CSV, panels, networks) proposed in the
research-use plan (`.structured-coding/plans/research-use/overall.md`, PR #667, a draft) belong to
the milestone after MVP-0A. MVP-0A adds **no new tooling**: every command in its checklist exists on
`main` or arrives with work already in flight (§13.3). Step-level or line-level world time (per-step
or per-line simulated durations) is not in MVP-0A.

## 13.3 MVP-0A acceptance list — social simulation

Each item is an observable test the operator runs from the command line. "Needs" names the work an
item waits for; an item whose work has not merged is recorded `NOT RUN — waits for <work>`, never as
passed or failed. The exact commands and expected observations are in the checklist
(`trial-a-social-sim.md`); this list is the authority for what they must show.

| ID | Criterion | Observable test | Needs |
| --- | --- | --- | --- |
| **A-1** | Headless run | `mineworld run worlds/market-town --headless --seed N --days D` completes with no renderer, no network and no model, prints one `day` line per simulated day, a per-seat activity table in which every seat moves, and `faults 0`. | main |
| **A-2** | Routines and wake spread | In the fact log of a saved run, residents fall asleep at night and wake across the morning (06:00–09:00 by the world's `wake_spread_minutes: 180`), not all at one instant; they reach their routines' places. Changing the spread to 0 in an operator decision list (outside the world directory) changes when they wake. | main |
| **A-3** | Food in kcal, including buying food | Rule-driven residents buy food (`sold` facts) and eat it (`items-consumed` facts), and their energy is kept in kcal (FE-a/FE-b content). With every seat on the `motivated` controller, residents also buy and eat (issue #600; today they do neither). | main (rule seats); #600 (motivated seats) |
| **A-4** | Work and money | Employed residents work their shifts and are paid (`wage-due` answered by a `money-transferred` fact; `wage-unpaid` only when an employer cannot pay); money moves only through `economy`, so `money-transferred` = `sold` + (`wage-due` − `wage-unpaid`) + (`wage-deduction-due` − `deduction-unpaid`). | main |
| **A-5** | Dialogue memory | Rule controllers recall earlier conversation from the perceived log (`I remember you. You said "…"`, `Earlier, … said "…" to me`, §9.2), visible in `mineworld perceived --json`. With one seat on the LM controller and a local model, that Person's memory store holds only what the Person perceived, survives a restart, and `mineworld-memory inspect … recall --trace` traces each recalled line to its source facts. | main (rule recall, memory inspect); #565 (supervised LM cognition and the corrected-memory acceptance) |
| **A-6** | Rule and LLM controllers, swapped without a World Pack edit | The same world runs with its own `decisions.yaml` (all `rule`), with an operator `--decisions` list or `--seat-model SEAT=MODEL` (for example `motivated`), and with one seat on `lm` through `mineworld server` plus the LM controller process; `mineworld decisions` shows each seat's model. No file under `worlds/market-town` changes (`AC-4`). Without a reachable model the `lm` seat falls back to `rule` and the world keeps running. | main; a local model for the `lm` part (no paid call) |
| **A-7** | Change a setting, then reproduce | Two runs with the same seed, days and decision list print identical reports apart from the header's save path and the `wall` line, and their saves pass `mineworld replay`. A run with a changed setting (a different seed, a different decision list or a changed parameter in it) prints a different report. Excludes the LM seat, whose external calls are explicitly non-deterministic (`AC-12`). | main |
| **A-8** | Inspect the fact/event log | `mineworld inspect SAVE --last N` lists the newest facts and checks that every fact in the save has a cause (`AC-9`); `mineworld biography` and `mineworld perceived` print one Person's objective biography and what that Person perceived. | main |
| **A-9** | Persistence and resume | Re-running `run` with the same `--save` and a larger `--days` resumes the saved world; a killed run, re-run with the same command, finishes the same world (`AC-6`, `AC-11`). | main |

Each item passes on the relation it states, never on absolute counts: content and rule changes move the
numbers, and the checklist quotes the numbers of the commit it was audited on only as a labelled example.
**MVP-0A acceptance does not wait for action durations** (#669, AD-a/AD-b): no item depends on them, and if
they land first every item still holds as stated.

`AC-1` was accepted by the operator on 2026-10-07; MVP-0A must keep it holding. The §9 criteria
MVP-0A exercises directly are `AC-2` (through A-2's removable packs, unchanged), `AC-4` (A-6),
`AC-6` (A-9), `AC-9` (A-8), `AC-11` (A-1, A-9) and `AC-12` (A-7); MVP-0A does not by itself close
them — their automated tests in CI remain the evidence §9 requires.

## 13.4 MVP-0B acceptance list — town game

MVP-0B is the playable 2D/3D town as the current MVP trial plans it: the requirements in
`.structured-coding/plans/mvp0/operator-playable-mvp-20261123.md` §4 and the operator checks in
`.structured-coding/plans/mvp0/mvp-trial-checklist.md` §2. It is gated, in addition, on four pieces
of work the operator named on 2026-12-05.

| ID | Criterion | Observable test | Needs |
| --- | --- | --- | --- |
| **B-0** | Shared core | MVP-0A's checklist passes on the same source commit as the trial bundle; the bundle plays the same `worlds/market-town` and the same decision list the checklist ran. | MVP-0A |
| **B-1** | The trial checklist | Every check of `mvp-trial-checklist.md` §2 is PASS on a bundle built from one commit by `scripts/trial_bundle.py --smoke`, or is `NOT RUN` with an operator-accepted reason. | the work each check names |
| **B-2** | Sit and stand in 3D | Residents and the player sit down and stand up in the 3D client from recorded motion, matching the server's posture state; nobody bobs while seated. | #608 (S34-f) |
| **B-3** | Arm clearance | Standing bodies' hands and arms clear the thigh in every pose the trial shows. | #658 (S26-ac design, then its implementation) |
| **B-4** | Neck refit | The cast's neck fit passes the CC-13 neck gate for every named Person, and no neck looks wrong in the trial. | the neck refit (CC-13 follow-up of #662; estimator finding #666) |
| **B-5** | Trial packaging | The operator receives one bundle per supported platform built from the milestone head, with `START-HERE.txt` and `manifest.json`, and starts every mode from it without a build tool. | trial packaging (bundle on the milestone head; Linux/Windows bundles by operator-authorized dry run) |

The §9 criteria MVP-0B exercises directly are `AC-3`, `AC-5`, `AC-7`, `AC-13`, `AC-14`, `AC-15` and
`AC-20`, together with the playable-integration requirements of the 2026-11-23 reconciliation. As in
§13.3, operator acceptance of the milestone does not replace the automated evidence §9 requires.

## 13.5 What neither milestone closes

`AC-8` (local/cloud parity), `AC-10` (bounded cognition context over 100 days), `AC-16`
(agent-native play), `AC-17` (creator onboarding), `AC-18` (memory scopes at 300 days) and `AC-19`
(pluggable evolution, decisions and forgetting) are not on either milestone's list. They remain
required for MVP-0 complete and are tracked in the overall plan's requirement coverage
(`.structured-coding/plans/mvp0/overall.md` §4).
