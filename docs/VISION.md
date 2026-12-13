# MineWorld — Vision

**Status:** frozen positioning for v0.1 planning
**Audience:** coding agents and contributors. This is a specification of intent; every other
document must remain consistent with it.

This document answers exactly three questions: what MineWorld is, what MineWorld is not, and
what a creator can do with it.

---

# 1. One-sentence definition

> **MineWorld is an open-source, LM-native framework for building persistent, modular, playable
> game worlds.**

Second sentence, equally binding:

> **Worlds are composed from independent entities, simulation systems, controllers, and
> presentation layers rather than implemented as monolithic games.**

MineWorld is not intended to be one fixed game. It is infrastructure that lets people — assisted
heavily by language and generative models — create their own worlds by composing reusable
modules. The long-term goal:

> **Anyone should be able to build a game with LMs, without a traditional studio pipeline.**

## 1.1 LM-native means authored, not dependent

These two statements are both binding, and reading either without the other produces a different
project:

| | |
| --- | --- |
| **Authoring is LM-native** | Generated content is a first-class input. Worlds, characters, assets, styles and even systems may be produced by models, and the framework is shaped to receive that. |
| **Runtime is LM-independent** | A running world must not require a model. Rule controllers, human players and deterministic systems stand alone, and a world with every model unplugged is still a valid MineWorld world. |

The distinction is *creation versus execution*. "LM-native" describes how a world comes to
exist; it is never licence for the runtime to depend on a model. If unplugging the models makes
a **running** world meaningless, MineWorld has degenerated into an AI-NPC demo — the failure
this project was defined against. If unplugging them makes a world impossible to **build without
a studio**, MineWorld has failed at its purpose.

Three-line architectural slogan, used throughout the repository:

```text
Simulation creates reality.
Controllers propose actions.
Presentation observes reality.
```

MineWorld deliberately positions one abstraction level above "AI NPC framework". An LM-driven
character is one kind of `Controller`, not the point of the project.

And the worlds it builds are meant to be **played**, from inside:

```text
enter world → move through space → explore → enter places → encounter people
→ interact → participate in activities → travel elsewhere
→ continue living in the same persistent world
```

In the playable reference experience, the player is a participant standing in the
world. That delivery must not be replaced by an observer-only demonstration. The
framework also supports headless simulation applications as clarified below; the
binding playable requirements remain [`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §§1–12.

## 1.2 Games and simulation share one world framework

**Operator clarification, 2026-11-23.** MineWorld must support both playable games
and agent/social simulation. Backend simulation and 2D/3D presentation are
independent; a simulation application may run with no player or renderer. Its
people need not all be LLM agents: each Person may use a human, rule, LLM, RL or
other Controller under the same authoritative action and observation contracts.
Replacing a Controller must not recreate the Person or erase world history.
Subjective controller memory remains governed by its own persistence and access
contracts; it is not identical to world truth.

This clarification supersedes categorical wording elsewhere that excluded social
simulation as a use. It does not waive the first MVP's playable delivery or either
reference client, nor does it promise that every research World Pack ships visual
assets. A headless application and a playable application must compose the same
Systems, not maintain parallel implementations of their rules. Removing renderers
or all models must leave a valid running world.

System Pack installability and behavior across Systems are separate claims. The
framework must validate meaningful composed actions through shared authority,
events and persistence, in addition to loading plugins. Emergent institutions,
novel agent strategies and benchmark outcomes require empirical evidence; this
positioning does not claim them delivered or authorize agents to edit the simulator.

**Behaviour emerges; it is not patched in (operator ruling, 2026-12-13).** What a
Person thinks and does must arise from explicit world rules and from what that
Person perceives, never from mechanisms that decide for them when to think what:
"我们不应该试图加入外在机制来打补丁，而应该让这些行为和思考都涌现出来" ("we should
not add external mechanisms as patches; these behaviours and thoughts should
emerge"). Every effect of a mechanism reaches the Person as perceivable plain
feedback, every rule is explicit, and every mechanism is pluggable and tunable and
belongs to one of two families of mechanism, a Person's own motivation and
behaviour or objective social institutions, both acting on the world's physics
and physiology. Cost ceilings on cognition are experiment controls,
not world rules, and are reported whenever they act. The complete rules, their
definitions and the review test are
[`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §23.

---

# 2. What MineWorld is

## 2.1 Infrastructure, not a game

MineWorld owns the **world**: identity, state, time, causality, interaction rules,
persistence, and authority. It does not own the renderer and it does not own the language
model.

Think of it as an operating system for game worlds:

```text
                    ┌──────────────────┐
                    │    MineWorld     │
                    │      Kernel      │
                    └────────┬─────────┘
                             │
       ┌──────────────┬──────┼──────┬──────────────┐
       ▼              ▼      ▼      ▼              ▼
    Entities       Systems  Time   Events      Persistence
       │              │
       ▼              ▼
 Person/Place       Social
 Item/Org           Economy
                    Employment
                    Combat
                    ...

             nothing above requires an LM
```

and then, attached from outside:

```text
Controllers                    Presentation

Human                          2D pixel
Rule policy                    stylized 3D
Behavior tree                  photorealistic 3D
RL agent                       text
Local LM                       custom engine
Cloud LM
```

## 2.2 Composition, not modification

A creator builds a world by installing and configuring independent modules. There are exactly
five publishable module kinds, specified in [`MODULE_SPEC.md`](MODULE_SPEC.md):

```text
Entity Pack        what exists in the world
System Pack        what is allowed to happen between the things that exist
World Pack         a specific world: people, places, organizations, initial state, config
Controller Pack    who decides what a character does
Presentation Pack  how the world is rendered
```

Composition example:

```text
Modern Life Entity Pack
+ Conversation System
+ Relationship System
+ Employment System
+ Local LM Controller
+ Pixel Presentation Pack
= a game
```

Replace only the last line with `Realistic 3D Presentation Pack` and the simulation is
bit-for-bit the same world.

## 2.3 The particle-physics principle

Entities exist independently. Interactions exist only when the corresponding system is
enabled.

```text
Person + Person

without a social system
→ no social interaction exists

with ConversationSystem
→ talking becomes possible

with InventorySystem + ItemTransferSystem
→ giving becomes possible

with GroupActivitySystem
→ invite / join / leave becomes possible

with EmploymentSystem
→ hire / work / fire becomes possible

with RomanceSystem
→ romantic relationships become possible
```

Therefore:

> Entities define what exists.
> Systems define how things can interact.
> Events record what happened.

`Person` is identical in all of those worlds. What changes is the set of permitted
interactions. That is what composability means in MineWorld.

## 2.4 A world with no language model still runs

The runtime half of §1.1, stated as the hard constraint it is:

> **If unplugging every language model makes a running world pointless, then it is not
> infrastructure — it is an AI-NPC demo.**

Rule-driven, scripted, RL-driven, and human-driven worlds must all be first-class. LM cognition
is an optional, replaceable controller implementation.

## 2.5 What LMs are expected to author

The creation half. Users should be able to generate and iterate on, with human judgement in the
loop at every step:

```text
world concepts          characters and biographies      places and buildings
visual assets           3D models, textures, materials   lighting configurations
animations              dialogue, quests, events         gameplay rules
interaction systems     economies, jobs, organizations   UI and presentation styles
world / asset / presentation / system / controller packs
```

Generation output is a **candidate**, never automatically content
([`DECISIONS.md`](DECISIONS.md) `ARC-9`). The workflow that makes it safe:

```text
LM generation → human curation → modular packaging → runtime validation → iterative refinement
```

This applies to code, art, world definitions, mechanics, characters, systems and presentation
alike. The more powerful a generated module, the stronger its validation: schema and type
checks, dependency and licence validation, integration tests, sandboxing, smoke runs, human
inspection. A module is not trusted because it compiles.

## 2.6 MineWorld is not a game engine

MineWorld must not reimplement mature engine technology. It does **not** build a GPU renderer,
graphics API, physics engine, animation system, audio engine, input framework, camera system,
shader compiler, scene editor, navmesh generator or asset importer.

```text
                     MineWorld
        ┌────────────────┴────────────────┐
   WE BUILD                          WE REUSE
        │                                 │
 Entity · Component                 GPU rendering
 Systems · Actions · Events         2D and 3D renderers
 Process · Person · Controller      physics · collision
 Persistence · networking semantics animation · audio · input
 World / Asset / Style contracts    camera · navmesh · shaders
 LM generation pipeline             particles · platform export
 Validation · package system
```

> **MineWorld does not build a rendering engine. It builds the semantic world layer above
> existing ones.**

The official reference client is **Godot** — MIT, cross-platform, 2D and 3D in one engine, and
extensible without vendor permission, which matches what this project is
([`DECISIONS.md`](DECISIONS.md) `DEP-9`). But Godot is not MineWorld: no generic contract may
expose a `Node`, `SceneTree`, `MeshInstance`, `Camera3D` or `NavigationMesh`. Those live in
renderer adapters, and the semantic world runs headless without any of them.

Performance follows the same discipline. A rendering problem is answered by profiling, engine
configuration, LOD, culling, asset optimization, then existing extensions — custom GPU code
last, if ever.

## 2.7 The kernel stays small

The kernel is responsible for identity, component storage, the world clock, spatial
semantics, action dispatch, the system registry, process scheduling, event sourcing, the
relationship graph, persistence, networking, permissions, and plugin lifecycle.

The kernel does not know how romance works, what employment is, how eating works, what coffee
costs, or even that people need to sleep. All of that lives in System Packs. Core primitives
stay at roughly ten concepts ([`CORE_CONCEPTS.md`](CORE_CONCEPTS.md)); `Vehicle`, `Building`,
`Job`, `Money`, and `Food` are explicitly **not** core:

```text
Building = Place  + StructureComponent
Vehicle  = Entity + TransportComponent + InventoryComponent
Job      = Relation(Person, Organization) + EmploymentComponent
```

If the core ontology starts listing `Dog`, `Car`, `House`, `Restaurant`, `School`,
`Hospital`, MineWorld has become a monolithic life simulator.

---

# 3. What MineWorld is not

```text
not The Sims, not inZOI
not GTA, not a Minecraft replacement
not a photorealistic game
not an "AI NPC framework"
not a starter kit you fork and edit in place
not a single monolithic life simulator

not limited to a social-science simulator or agent benchmark
not merely an NPC chatbot framework
not merely a backend world-state database
not merely a dashboard for watching agents move
```

Those reductions fail when offered in place of the required playable reference
delivery, even if simulation tests pass. Headless research applications themselves
are supported (§1.2); they are not required to masquerade as games.

## 3.1 The boundary against demo / starter-kit projects

The difference is the abstraction boundary, not the scale. A demo separates its code into
folders yet still expects extension by editing source: adding one gameplay element means
touching game logic, agent code, and frontend at once; character definitions mix personality,
plans, and sprite references in one file; changing that data requires wiping the database.
Demo engines also carry demo assumptions — a world that must fit in memory each step, an
active-state budget measured in tens of kilobytes, conversations fixed at two participants.

Those are reasonable choices for a demo. They are disqualifying for infrastructure.

```text
demo / starter kit          MineWorld
fork source            →    install modules
modify game code       →    compose world
modify agent code      →    configure
modify frontend        →    run
```

## 3.2 What Minecraft is a reference for

Two separate things, neither of them visual style or gameplay.

**Ontology.** A minimal core plus explicit interaction rules plus enormous extension space:
`Block`, `Entity`, `Item`, `World`, `Recipe`, `Event` compose into far more than they enumerate.
MineWorld's domain is more complex, which is exactly why its core must stay small and its
complexity must live in optional systems.

**Embodiment.** The player has a physical position, controls movement directly, looks around with
a camera, approaches things spatially, targets nearby entities, and initiates interaction from the
world view. Distance and spatial accessibility matter. Interaction happens in the world, not
primarily through abstract menus — menus may supplement spatial interaction but never replace it
([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §3).

What MineWorld adds on top is semantic depth: whether `Talk` succeeds can depend on identity,
distance, orientation, permissions, relationships, ownership, organization membership, the current
`Process`, a schedule, world time, object state, social context, and which systems are enabled.
The renderer evaluates none of that. It reports that the player pressed interact while targeting
Alice; the server decides what, if anything, that means.

---

# 4. What a creator can do with it

## 4.1 Independent choices

A creator chooses each of these independently, without forking the framework:

- what exists in the world;
- which interactions and simulation rules exist;
- how characters make decisions;
- how the world is rendered;
- whether the world is 2D or 3D;
- whether buildings have interiors, and at what granularity;
- which LM backend is used, if any;
- whether the world runs locally or on a cloud server;
- whether the world is single-player, private multiplayer, or public multiplayer.

The same semantic world runs as:

```text
headless simulation
        │
        ├── 2D Godot client        Demo A — architectural testbed, permanent
        ├── 3D Godot client        Demo B — embodied walking world, required
        ├── Unreal client
        └── custom client
```

Both reference clients are first-class and both are maintained. 2D is not a placeholder for 3D,
and 3D is not a cosmetic layer added late: a `Talk` initiated by a click and a `Talk` initiated by
walking up to someone and pressing a key must produce the same `ActionIntent`, or the architecture
is wrong ([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §9).

The same character is controllable by:

```text
Rule-based policy
Local LM
Cloud LM
Human player
Scripted scenario controller
RL policy
Custom community controller
```

## 4.2 Same entities, different games

```yaml
# World A
systems: [time, movement, conversation, relationships]
```

Walking and talking. Nothing can be owned, bought, or exchanged.

```yaml
# World B
systems: [time, movement, conversation, relationships,
          inventory, item_transfer, economy, employment, property]
```

A life simulation.

```yaml
# World C
systems: [time, movement, inventory, crafting, survival, combat]
```

A survival game.

`Person` never changed.

## 4.3 Installing capability instead of building it

```bash
mineworld install modern-life
mineworld install employment
mineworld install restaurant
mineworld install relationships
mineworld install godot-realistic
mineworld create my-town
mineworld add-system university
```

After the last command the world gains `University`, `Student`, `Professor`, `Course`,
`Enroll`, `AttendClass`, `TakeExam`, `Graduate` — without the world author implementing a
university simulation. That leverage is the point of the module system.

---

# 5. Roadmap beyond the MVP

The MVP validates the architecture and nothing else; see [`MVP.md`](MVP.md).

## Next after MVP-0 — one world of many regions, linked by transport

Decided by the operator on 2026-10-09 and recorded in the MVP-0 overall plan
(`.structured-coding/plans/mvp0/overall.md` §5, "Operator requirements and rulings"):

- **One world, many regions.** A world is one server and one timeline; every region is simulated all
  the time, and people may live across regions. A world author composes region packs into one world.
  Clients load each region's presentation assets when the player arrives, never the whole world at once.
- **Travel by train or car.** Transport is an optional System Pack (lines, stops, timetables, fares).
  A trip takes world time; the ride's carriage is itself a place where riders can walk about and talk,
  and the window scenery is drawn from the landscapes of the origin and destination while the
  destination loads.
- **Maps.** A region map and a world map, served by the server and drawn by every client.
- **Realism within classical mechanics.** The long-term target is approximate 1:1 reproduction of the
  real world within classical mechanics: authoritative physics on the server with real-world defaults,
  and presentation-only effects (wind in foliage, flowing water) driven by the server's weather and sun.

The step designs are `.structured-coding/plans/mvp1/step-21-regions-travel.md` and
`.structured-coding/plans/mvp1/step-22-realism.md`.

## Phase 2 — World Creator

A visual creator experience replaces hand-editing YAML: world editor, character editor,
system selector, interaction configuration, asset binding, packaging — and style authoring, where
a creator uploads four to ten reference images, writes two or three sentences, picks 2D or 3D, and
the system generates an initial style manifest for them to correct
([`ART_DIRECTION.md`](ART_DIRECTION.md) §23).

```text
Create World

Name:            Lakewood
Style:           realistic / stylized / pixel
Dimension:       2D / 3D
Spatial detail:  exterior only / semantic interiors / room-level interiors

Simulation systems:
  ☑ conversation     ☑ relationships     ☑ inventory
  ☑ economy          ☑ employment        ☑ group activities
  ☐ romance          ☐ education         ☐ vehicles
  ☐ crime            ☐ combat            ☐ health

Agents:
  background NPC: local 8B
  major NPC:      local 32B
  human players:  enabled

Rendering:       Lakewood Realistic 3D

            [ Create World ]
```

### The creator experience this is all for

A creator should be able to say:

> *"A realistic small Japanese coastal town where I run a café and meet persistent characters."*

and have MineWorld tooling turn it into a World Pack, Asset Packs, a Presentation Pack, System
Packs and controller configuration — runnable without implementing every subsystem by hand. When
they ask for a university, an LM generates `Course`, `Enrollment`, `Professor`, `Student`,
`AttendClass`, `TakeExam`, `Graduate` **against explicit MineWorld contracts**, and MineWorld
validates the module before it runs.

Humans keep what matters: intent, taste, selection, evaluation, direction. LMs expand what one
person can build. The loop MineWorld optimizes is the one between human intent and generated
implementation — not the removal of the human from it.

## Phase 3 — Ecosystem

The community publishes Entity Packs, System Packs, World Packs, Controller Packs, and
Presentation Packs: 1990s American small town, modern Tokyo, university campus, space colony,
medieval village, research station, cruise ship. One framework runs them all.

## Phase 4 — Public living worlds

Cloud-hosted persistent servers that advertise what they are:

```text
World:        Lakewood
Players:      37 / 100
NPCs:         142
Systems:      social, economy, employment, property, vehicles
Presentation: realistic-3D
Cognition:    local-hosted-model
```

Players join an already-running society instead of starting a save. NPCs may have existed for
months before a player arrives.

---

# 6. Final vision

```text
Server starts.

Nobody logs in.

The world continues living.

People wake up.
People go to work.
Businesses open.
People meet.
Relationships change.
People move.
Organizations evolve.

A player connects.

They enter this existing world.

They do not become the center of the universe.

They simply become another participant in it.

They log out.

The world continues.
```

The long-term product is therefore not an AI NPC framework. It is:

> **an open runtime for persistent, composable, multiplayer living worlds.**

---

# 7. Long-term scope (direction, recorded 2026-10-18)

**Status:** direction, not commitment. Nothing in this section is scheduled, designed, or promised
by any milestone. It records where the operator wants the framework to be able to go, so that
present-day designs do not close those doors by accident.

## 7.1 The operator's statement

Recorded from the operator on 2026-10-18 (original in Chinese, translated):

> MineWorld is really a complete digital world. Later it could even host trading simulation,
> stock-market simulation, political simulation, and even autonomous-driving algorithms.

## 7.2 What the statement means in MineWorld's own terms

A *complete digital world* is a world in which any domain of human activity can be added as one
more independently installable capability, without the kernel learning what that domain is. The
domains named so far, each of which would be one or more System Packs (with Entity Packs for its
kinds of things and, where it needs them, Controller Packs):

| Domain | What it would add to a world | How it would enter |
| --- | --- | --- |
| Trading | goods changing hands at negotiated prices; merchants, contracts, supply and demand | System Packs that own their own state and receive money only through the economy System's events |
| Markets and a stock market | listed organizations, shares, an order book, a price that moves with what people do | a System Pack that owns listings and orders; a listed company is an ordinary `Organization` |
| Politics and institutions | offices, elections, laws, councils, public opinion | System Packs that own offices and rules; a law constrains other Systems only through their own declared configuration and events |
| Autonomous driving | vehicles on roads among walking people, so a driving algorithm is tested inside a living world | a System Pack that owns vehicle state on the authoritative spatial model, with the driving algorithm attached as a `Controller` that submits `ActionIntent`s like any other |

## 7.3 What does not change

1. **Kernel ignorance holds** ([`ENGINEERING_STANDARDS.md`](ENGINEERING_STANDARDS.md); `CLAUDE.md`
   §4 item 2). The kernel never learns what a share, a vote, or a lane is. If one of these domains
   cannot be built without a kernel edit, that is an architecture question raised under §2.7, not a
   reason to widen the kernel quietly.
2. **Play and simulation remain compatible** (§1.2; `CLAUDE.md` §1.1). A domain's
   semantic contracts must support both headless participation and embodied
   interaction through optional presentation. The playable examples may include
   a trading floor, council or street; a research application may omit their
   renderer. Neither use may move authoritative rules into a client. Required
   playable reference delivery cannot be replaced by an observer dashboard.
3. **Single ownership, server authority, determinism, and LM independence** apply to these domains
   exactly as to the café town: one owning System per piece of state, every change an event with its
   cause, seeded and reproducible, and valid with every language model removed.
4. **Realism follows §5's classical-mechanics target.** Autonomous-driving use rests on the
   authoritative physical and spatial model the next stage builds; it never moves physics into a
   renderer.

## 7.4 A 1:1 digital world, not only a game framework

Recorded from the operator on 2026-10-18 (original in Chinese, translated):

> This is not just a game framework, but a framework for a 1:1 digital world, far beyond a game
> framework.

Read with §5's realism target ("approximate 1:1 reproduction of the real world within classical
mechanics"), this names the long-term ambition: a framework in which a faithful digital counterpart
of a place, its people, its institutions and its physics can be composed, and in which games are one
use among several. Today's state is narrower and is the honest baseline: playable, modular living
worlds (`worlds/social-cafe`, `worlds/market-town`, `worlds/lakeside`). The 1:1 scope is direction,
under this section's status line, and every requirement of §7.3 applies to it.

## 7.5 Design inspiration: the particle-physics analogy

Recorded from the operator on 2026-10-18: the interaction list, modelled on Geant4, is to be
highlighted, because the operator uses particle-physics thinking as the analogy for simulating a human
world. §2.3 states the principle; the World's Interaction List is its mechanism
([`MODULE_SPEC.md`](MODULE_SPEC.md) §4.2, `DECISIONS.md` `ARC-63`; the design record is
`.structured-coding/plans/mvp0/step-18-interaction-list.md`, which takes the pattern and the name from
Geant4's physics lists, not its code). The correspondence is an analogy for orientation, not a contract:

| Geant4 | MineWorld |
| --- | --- |
| particle | `Entity` (`Person`, `Place`, `Item`, `Organization`) |
| physics process | `System`, shipped in a System Pack |
| physics list | the World's Interaction List |
| reference physics list (`FTFP_BERT`, …), a module swapped | a pack's reference list `default`; a section that `extends` it |
| step; track | an `ActionIntent` resolved into an `Event`; an entity's history |
| detector | observers: each client, `Controller` and agent receives only its `Observation` |
