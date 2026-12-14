# MineWorld Engineering Rules

**Status:** mandatory pre-implementation rules
**Audience:** coding agents and contributors. Read this before modifying production code.

## How this document relates to the others

Sections **1–12** are the authoritative product and spatial-architecture requirements. They are
stated only here, and they bind every contract, system, and client. In particular §§2–3 promote
a playable 3D client from "later, optional" to a required architecture target, which supersedes
the earlier statement in [`MVP.md`](MVP.md) §7 that a 3D renderer comes only after kernel
contracts stabilize.

Sections **13–22** are a deliberately short pre-implementation checklist over rules whose
complete statement lives in [`ENGINEERING_STANDARDS.md`](ENGINEERING_STANDARDS.md). Where the two
differ in detail, that document governs; nothing here relaxes it.

Section **23** (behaviour emerges from explicit world rules and perception; no behavioural patches; operator
ruling of 2026-12-13) is authoritative like §§1–12, is stated only here, and binds every Controller, every System
Pack whose rules shape what a Person does, and every experiment configuration.

Before modifying production code, read and follow:

- `docs/VISION.md`
- `docs/ARCHITECTURE.md`
- `docs/ENGINEERING_STANDARDS.md`
- relevant module contracts/specifications

These rules are mandatory unless an approved design document explicitly overrides them.

---

## 1. Product North Star: MineWorld Is a Playable Living World

The required playable reference delivery cannot be replaced by only:

- a social-science simulator;
- an agent benchmark;
- an NPC chatbot framework;
- a backend world-state database;
- a dashboard for watching agents move.

MineWorld is fundamentally infrastructure for building **playable walking / exploration / travel-oriented worlds**.

The intended player experience is:

```text
enter world
→ move through space
→ explore
→ enter places
→ encounter people
→ interact with people and objects
→ participate in activities
→ travel elsewhere
→ continue living in the same persistent world
```

The player should feel that they are **inside the world**, not observing a simulation from outside.

Agent simulation exists to make that world alive.

It is not sufficient by itself to pass the playable delivery.

**Operator clarification, 2026-11-23 (`VISION.md` §1.2):** headless agent/social
simulation is also a supported application of the same framework. It may omit
human players and presentation. Preserve common server-authoritative Systems,
observations, actions, persistence and interchangeable Controllers across that
application and the two playable clients. No renderer or LLM is required to keep
the world valid. This does not remove either reference client or relax its
playability requirements; it prevents interpreting them as a ban on research use.

---

## 2. Both 2D and 3D Must Remain First-Class

MineWorld must maintain reference implementations for both:

```text
2D playable world
3D playable world
```

They serve different purposes.

### 2D Reference World

The 2D client is the fastest environment for validating:

- world state;
- entities;
- movement;
- interactions;
- multiplayer;
- persistence;
- agent behavior;
- system composition.

It should remain lightweight and easy to run.

It is an architectural and integration testbed, not merely a temporary mock UI.

### 3D Reference World

The 3D client validates that MineWorld can support the intended final category of experience:

> a first-person / embodied walking and exploration game inside a persistent living world.

The 3D implementation must therefore be treated as a required architecture target, not an optional cosmetic renderer added much later.

Core contracts must not make assumptions that prevent a real-time 3D client.

---

## 3. 3D Interaction Reference: Minecraft-Like Embodiment

For basic 3D movement and interaction semantics, use **Minecraft as an interaction reference**, not as a visual or gameplay template.

The important properties are:

```text
player has a physical position in the world

player directly controls movement

player looks around using a camera

player approaches things spatially

player targets nearby world entities

player initiates interactions from the world view

distance and spatial accessibility matter
```

Typical interaction flow:

```text
walk toward café
→ enter café
→ look at NPC
→ interact
→ conversation begins
```

or:

```text
walk toward object
→ target object
→ interact
→ available world action executes
```

The player should generally not interact with the world primarily by choosing locations or entities from abstract menus.

Menus may supplement the experience but should not replace spatial interaction.

---

## 4. MineWorld Is More Semantically Complex Than Minecraft

Minecraft is useful as a reference for movement and direct world interaction, but MineWorld's semantic world is substantially richer.

A MineWorld interaction may depend on:

```text
identity
location
distance
orientation
permissions
relationships
ownership
organization membership
current Process
schedule
world time
object state
social context
enabled Systems
```

For example:

```text
Player looks at Alice
        ↓
ConversationSystem available?
        ↓
Alice reachable?
        ↓
Alice currently available?
        ↓
Alice willing to interact?
        ↓
conversation begins
```

The 3D renderer must not implement these rules itself.

It only gathers the player's physical interaction intent.

The authoritative server determines whether the interaction is valid.

---

## 5. Separate Semantic Space From Render Geometry

MineWorld must distinguish:

### Semantic world position

Used by simulation.

Examples:

```text
Cafe
Cafe.Kitchen
Cafe.Counter
LakePark
Apartment_12
```

### Render-space position

Used by a specific client.

Examples:

```text
(x, y)
(x, y, z)
navigation mesh location
animation anchor
```

The kernel must not depend on Godot, Unreal, meshes, colliders, scene nodes, or specific coordinates unless provided through a generic spatial contract.

A world should be representable as:

```text
2D
3D
headless
```

without changing its underlying social/economic state.

---

## 6. Movement Is a Core World Capability

Movement is not merely a rendering animation.

MineWorld should distinguish:

```text
MoveIntent
Travel Process
Spatial State
Rendered Movement
```

Example:

```text
Human input:
move forward

3D client:
interprets physical controller input

World:
updates authoritative spatial state

Renderer:
shows corresponding movement
```

For longer travel:

```text
Player chooses to travel to another town
        ↓
TravelSystem creates Process
        ↓
world time advances
        ↓
arrival Event
        ↓
new Place becomes current location
```

Walking across a room and traveling between cities are therefore different scales of the same broader spatial model.

Do not collapse all movement into either:

- renderer-local physics only; or
- abstract teleportation between locations.

MineWorld must eventually support both continuous local movement and higher-level travel.

---

## 7. Interaction Must Be Spatially Grounded Where Appropriate

Actions should declare whether they require spatial conditions.

Examples:

```text
talk
give item
open door
sit
use machine
pick up object
```

may require:

```text
same Place
within interaction radius
line of access
target available
```

Other actions such as:

```text
send message
make phone call
apply for remote job
```

do not require physical proximity.

This requirement belongs to the relevant System contract.

The renderer does not decide it independently.

---

## 8. Renderers Request Actions; They Do Not Implement World Rules

A 3D client may detect:

```text
player pressed interact
target = Alice
```

It sends something equivalent to:

```text
InteractIntent(
    actor = player,
    target = Alice
)
```

The server may resolve this into:

```text
StartConversation
```

or return:

```text
Unavailable
Busy
TooFarAway
PermissionDenied
NoSupportedInteraction
```

The client must not directly start or modify semantic world processes.

The same rule applies to the 2D client.

---

## 9. Shared Interaction Semantics Across 2D and 3D

2D and 3D reference clients must exercise the same core world actions whenever possible.

For example:

```text
Move
Talk
GiveItem
Buy
Invite
JoinActivity
Work
UseObject
```

A 2D renderer might initiate `Talk` by clicking an NPC.

A 3D renderer might initiate `Talk` by approaching the NPC, looking at them, and pressing an interaction key.

Both must ultimately produce the same semantic ActionIntent.

This is an important architecture test.

If the 2D and 3D clients require separate implementations of business rules, the architecture is wrong.

---

## 10. Reference Demo Requirements

MineWorld development must maintain two evolving integration demos.

### Demo A — 2D Living World

Purpose:

> fast architectural validation.

Must demonstrate:

```text
multiple Persons
Places
movement
conversation
relationships
basic items
basic group activity
persistence
human + agent controllers
multiplayer connectivity
```

---

### Demo B — 3D Walking World

Purpose:

> validate actual MineWorld gameplay.

The initial 3D demo does not need high visual fidelity.

It must demonstrate:

```text
first-person or embodied player movement
camera/look controls
collision / basic navigation
walkable environment
enterable Place
NPC represented physically
approach NPC
spatially initiate conversation
interact with at least one Item/Object
human + AI-controlled Persons sharing the same world
server-authoritative state
```

The first 3D demo should prioritize **interaction correctness and embodiment**, not graphics quality.

---

## 11. Do Not Optimize Only for the 2D Demo

The 2D client is easier to implement.

That must not cause core architecture to accumulate assumptions such as:

```text
tile-only movement
click-only interaction
instant movement
single-room locations
no orientation
no local geometry
```

Any major spatial or interaction contract should be reviewed against this question:

> **Can this reasonably support a Minecraft-like embodied 3D client later without redesigning the kernel?**

If not, reconsider the contract before merging it.

---

## 12. Do Not Optimize Only for the 3D Demo Either

Conversely, do not encode:

```text
mesh
animation
physics engine
skeleton
camera
scene tree
navmesh
```

into generic MineWorld entity contracts.

The 2D client and headless server must remain fully valid implementations.

The correct architecture is:

```text
Semantic World
      │
      ├── Headless
      ├── 2D
      └── 3D
```

not:

```text
3D Game Engine
      └── everything else attached to it
```

---

## 13. Architecture First

MineWorld is modular infrastructure, not a monolithic game.

Before implementing a feature, identify:

1. which module owns it;
2. what state it owns;
3. what contracts it exposes;
4. which existing modules it depends on;
5. how it will be integration-tested;
6. how the feature behaves in both headless and playable contexts where relevant.

If a feature requires invasive changes across unrelated modules, stop and report an architecture problem rather than patching around it.

---

## 14. Rust First

Prefer Rust for long-lived infrastructure, deterministic simulation, state, networking, scheduling, persistence, and core systems.

Use another language only when it provides a meaningful ecosystem or implementation advantage.

Typical exceptions include Python for cognition/ML and engine-specific languages for rendering adapters.

Cross-language boundaries must remain explicit and typed.

---

## 15. Preserve Module Boundaries

Do not directly mutate another system's owned state.

Communicate through typed:

- actions;
- events;
- processes;
- public interfaces.

Do not introduce hidden global state or cross-module implementation dependencies.

Avoid god objects and central managers accumulating unrelated responsibilities.

---

## 16. Strong Types

Do not pass arbitrary dictionaries, `Any`, or unstructured JSON through core boundaries when a domain type can be defined.

Important domain concepts and cross-module messages must use explicit schemas/types.

Make invalid states difficult to represent when practical.

---

## 17. Keep Code Understandable

Prefer simple, readable implementations.

Warning thresholds for handwritten production code:

- functions around 50 lines deserve review;
- functions around 100+ lines are a strong warning;
- files around 500 lines deserve review;
- files around 800+ lines are a strong warning;
- multi-thousand-line handwritten files are not acceptable.

These are architectural warnings, not mechanical limits.

---

## 18. Integration Tests First

Do not optimize for unit-test count or coverage percentage.

Testing priority:

1. integration tests;
2. contract tests;
3. regression tests;
4. end-to-end smoke tests;
5. meaningful unit tests.

Do not add trivial tests merely to increase test count.

---

## 19. Test Real Execution

A feature is not validated merely because isolated tests pass.

Core validation should exercise flows such as:

```text
create world
→ start server
→ connect client
→ move through world
→ interact with entity
→ submit semantic action
→ resolve system behavior
→ emit event
→ update world
→ persist
→ restart
→ continue
```

For rendering-related work, actually run the relevant reference client.

Do not infer that the 3D experience works merely because the server tests pass.

---

## 20. Change Amplification Check

Before finalizing a feature, ask:

> How many unrelated existing modules had to change?

Adding a new MineWorld capability should primarily require:

```text
new/updated module
contracts
registration/configuration
integration tests
```

If adding one feature requires widespread unrelated edits, revisit the architecture.

---

## 21. Definition of Done

A substantial feature is done only when:

- module ownership is clear;
- boundaries remain clean;
- types/contracts are explicit;
- automated checks pass;
- meaningful integration tests pass;
- the relevant runnable scenario has actually been exercised;
- existing reference worlds continue to work;
- 2D/3D compatibility implications have been considered where relevant;
- documentation is updated where public behavior changed.

---

## 22. Primary Maintainability Test

Always ask:

> **Does this change make the next similar feature easier to add without modifying unrelated code?**

And for world-facing features:

> **Can the same semantic capability be used by both 2D and 3D clients without duplicating game logic?**

If either answer is no, reconsider the design.

MineWorld should grow through independently composable capability, not increasing global coupling.

---

## 23. Behaviour Emerges; It Is Not Patched In

**Status:** authoritative, like §§1–12. **Recorded from the operator on 2026-12-13** (original in Chinese):

> 我们不应该试图加入外在机制来打补丁，而应该让这些行为和思考都涌现出来。
>
> (We should not try to add external mechanisms as patches; these behaviours and thoughts should emerge.)

and, earlier the same day, the companion principle: *every mechanism's effect on a person reaches that person as
perceivable plain feedback, and every rule is explicit*; and the addition: *every mechanism is pluggable and
tunable, and there are two families of mechanism, a person's own motivation and behaviour, and objective
social institutions, which interact and act on the world's physics and physiology.*

The rulings on PR #840 (operator, 2026-12-13, "全部照建议，审过即定稿", relayed by the coordinator) approved this
section's rules and the audit's recommendations Q-EM-1 … Q-EM-11 and Q-EM-14, with two amendments written into
E-6 and E-9 below; Q-EM-12 and Q-EM-13 are pending. E-4 was amended by the operator's ruling on PR #849
(2026-12-13): thinking is prompted by perceived change, an own felt state crossing a band, or an own activity ending
or Commitment coming due; the uniform rhythm is a declared interim, off by default once the motivation step's host
consults merge.

This section states those rulings as rules. It binds every Controller (rule, `motivated`, LM, scheduled, agent
adapters), every System Pack whose rules shape what a Person does, and every experiment configuration. It
builds on `VISION.md` §1.2, `CORE_CONCEPTS.md` INV-4, INV-6 and INV-15, and on the agreed directions in
`.structured-coding/plans/research-use/person-model.md` (§§4–6), `social-framework.md` (§§4, 6, 9) and
`health-affect.md` (§4). The audit that applied it first is
`.structured-coding/plans/research-use/audit-emergence.md`.

### 23.1 Why

A behaviour that the framework produces by a hidden trigger, an injected instruction or a suppression is a
behaviour of the framework, not of the Person. It cannot be studied (a researcher would measure the patch), it
cannot be replaced (another Controller kind does not inherit it, so baselines diverge for reasons nobody
declared), and it hides the defect it covers (a loop that a suppressor stops is still a loop the world gives no
way to end). Behaviour that arises from explicit rules and from what a Person perceives is reproducible from
facts, comparable across Controllers, and tunable by changing the rule or the perception, not the outcome.

### 23.2 The four classes

Every mechanism that shapes what a Person thinks about, when they think, or what they do belongs to exactly one
of four classes. A mechanism that seems to belong to two is split until each part belongs to one.

**(a) World rule.** An explicit rule owned by one System Pack, evaluated by the server for every Person whatever
drives them, whose outcomes are facts (INV-15). A world rule constrains or causes; it never chooses for a Person.
It is declared in the owner's contract or configuration with its parameters and their defaults' sources.
Examples: walking speed and travel time; that a spoken line takes speaking time (CC-d); place occupancy and
seats; body states and their consequences (hunger rises, a sleeping Person perceives nothing, malnutrition
degrades faculties); a fine for lateness; a wage paid at a shift's end; a conversation's farewell and parting
(`ARC-390`). A world rule may be physical or bodily (the world's physics and physiology) or social (an
Institution's rules-in-use, `social-framework.md` §6).

**(b) Perceivable information.** Content of a Person's Observation, or of the Controller's memory of past
Observations, that the Person could perceive through an in-world channel: their senses (who and what is here,
what was said in earshot), their own body (felt words for needs, health and mood), their own possessions and
home, their own Commitments and today's agenda, and the messages, notices and feedback that owners send (a wage
received, a fine deducted with its reason, a refusal and its code). It is stated as plain description of what is,
in the Person's own perspective, never as an instruction. It is disclosed by the owner under the visibility rules
of `CORE_CONCEPTS.md` §4 (`perceivable`, `learnable`), never assembled by a Controller from world truth the Person
could not perceive.

**(c) Behavioural patch.** Any mechanism, in a Controller, in a prompt, in a harness or in a System, that decides
for a Person when to think, what to think about, or what to do, other than as the consequence of a world rule or
of perceived information. A patch is a defect. Typical forms:

1. a **clock trigger for a behaviour**: a consult fired at a named time-of-day because a behaviour is expected
   then (a meal hour, "night", a bedtime), rather than by a uniform rhythm or a perceived change;
2. a **special-purpose trigger**: a consult kind that exists for one expected behaviour (a "part" trigger to make
   people leave, an "idle" trigger to make them do something);
3. **suppression or rewriting** of a decision the Person made: dropping a repeated line, replacing an act with a
   default, filtering an option out of the menu for one Controller kind only;
4. an **instructing prompt line**: text that tells the model what to do or prefer ("go home at night", "do not
   repeat yourself", "say goodbye when the conversation is over") rather than what is;
5. a **hard-coded outcome**: a fixed probability, rate or clock time that states how often or when a behaviour
   happens ("30 % of consults chat", "lunch at 12:00") rather than a property of the world, the body or the
   Person from which that frequency would follow;
6. **privileged knowledge**: a Controller reading world truth the Person could not perceive to decide.

**Attention policy is family M, and bounded.** Which perceived changes a Person attends to (a cooldown on
repeated arrivals of one person, attending only to people one remembers) is family-M policy. It is allowed only
when it is declared in data, names no act, treats every change of its kind alike, and its filtered count is
reported. A filter keyed on an act (whether `talk` is offered, whether a greeting is possible) or on an expected
behaviour is a special-purpose trigger, form 2.

**A content guard is a declared temporary patch.** A check that refuses one kind of content in a Person's
decision (an unsupported number in spoken words) is form 3, whatever its motive. It is kept only under E-1: as a
declared confound, switched by configuration, counted per seat and world day, and named beside every finding it
could touch. Whether research-integrity guards become a class of their own is pending (audit Q-EM-12).

**(d) Cost control.** A bound on what an experiment spends on cognition: calls, tokens or money per seat-day,
per wall hour or per call (`ARCHITECTURE.md` §9.1). A cost control is not a world rule and claims nothing about
the Person. It is declared in experiment or operator configuration, never in a World Pack. When it triggers, the
trigger is recorded as a controller-side record per seat and per world day, and every report on a run states how
often each cost control triggered and for which seats; a finding drawn from a run in which a cost control
triggered names that fact beside the finding. A cost control that triggers on most seat-days of a run is a
measured confound, not a background detail.

**Not a class: interface mechanics.** The output format, the decision schema, validation of a reply against
the offers listed, transport retries, a re-ask for an unusable reply, the ordering of a pending queue and the
seeding of sampling are interface. They shape no behaviour as long as they are **neutral among acts**: a re-ask
states why the reply could not be used and lists the same offers; a queue keeps the newest perceived change.
A reviewer records each as interface and checks that neutrality. Interface that is not neutral (a validator
that refuses one kind of act, a re-ask text that suggests an act) is a patch.

### 23.3 The two families of mechanism

Every social world rule of class (a) and every part of a Controller's decision policy belongs to one of two
families of mechanism; the two interact only through facts and Observations, and both act on the world's physics
and physiology (below):

| Family | What it is | Where it lives | Examples |
| --- | --- | --- | --- |
| **M — a person's own motivation and behaviour** | how a Person comes to want and choose: needs, drives, traits, dispositions, mood, habits, memory, a decision policy | needs and affect System Packs (fast states); `attributes` and `persona` (traits, dispositions); a Controller's policy **data** (considerations, curves, weights, precedence) or a Controller Pack | the needs catalog (`person-model.md` §5); `motivated` considerations; prepotency as a Controller parameter; `health`/`affect` packs |
| **I — objective social institutions** | rules that apply to actors whatever they want: rules-in-use, Offices, Provisions, owners' sanctions and payments | System Packs and their Interaction List sections (`social-framework.md` §6, ADICO) | employment shifts, wages and fines; conversation closings and parting; prices; a governance pack's Provisions |

The world's physics and physiology (movement, speaking time, occupancy, body processes) are world rules that
belong to neither family; they are the stage both families act on. A body state is physiology; what a Person does
about it is family M.

The families interact as Coleman's macro → micro → macro: an institution's fact reaches a Person as perceivable
information (b); the Person's motivation (M) chooses an act; the act is judged by rules (a) and becomes a fact an
institution (I) may answer. Neither family reaches into the other's state.

### 23.4 Rules

1. **E-1 No patches.** A new behavioural patch (§23.2 (c)) is not merged. An existing one is recorded in the
   emergence audit with its replacement and the measurement that proves the replacement, and is removed when the
   replacement has been measured. A temporary patch needed to run an experiment before its replacement exists is
   declared in the experiment's pre-registration as a confound, switched by configuration, and reported with how
   often it acted; it is never on by default in a reference world.
2. **E-2 Explicit rules.** Every world rule is declared by its owner, with its parameters, their defaults and
   the defaults' sources. A rule that exists only as code in a Controller is not a world rule; it is a patch or
   a Controller policy and is classified as such.
3. **E-3 Plain perceivable feedback.** Every effect of a mechanism on a Person reaches that Person as perceivable
   information: the fact, in plain words, through an in-world channel the Person has (a refusal with its reason,
   a deduction with its cause, a felt need word, a notice). A mechanism whose effect a Person cannot perceive is
   either a world rule they will perceive through its consequence, or a defect. The same disclosure reaches every
   Controller kind.
4. **E-4 Thinking is prompted by the Person's own world** (amended by the operator, 2026-12-13, on PR #849: "the
   fixed 60-minute rhythm is too rigid"). Every Controller kind is consulted when one of three things happens to the
   Person, and only then:
   1. **a perceived change**: a new fact in the Person's Observation that the Person could notice (someone arrives or
      speaks, a message or notice arrives, an act is refused, a fine or a wage reaches them);
   2. **an own felt state crosses a band** its owner declares: a need or motive word (company, solitude, hunger),
      sleepiness, stress or mood, a health grade, or waking;
   3. **an own activity ends or an own Commitment comes due**: a Process the Person is in ends (a walk, a
      conversation, a group activity, sleep, a shift), or the disclosed start of a Commitment of theirs is reached.
      This is the Commitment's own instant, never a lead time or a repeated re-ask chosen so that a behaviour
      happens. Anticipation of a Commitment is a felt state (the commitment motive's band, item 2), not a trigger.
   No consult kind is fired by a clock time chosen for a behaviour, and no consult kind exists for one expected
   behaviour. The instants of items 2 and 3 are computed by the owners of those states and Processes and reach the
   host on a **host-only scheduling channel**; they never enter an Observation (E-9). A consult's prompt states what
   prompted it as perceived information, not as a cue for a behaviour.
   **Interim rhythm.** A uniform world-time rhythm (the same for every Person, place and hour; for LM seats
   `cadence_minutes`, default 60 per Q-EM-1; for in-process seats the consult lattice) is allowed only as a
   **declared interim**: a Controller parameter in data, stated in every run report. It is **off by default** once
   the motivation step's host consults are merged (`.structured-coding/plans/research-use/motivation.md` MT-2); a
   run that turns it on declares it. Under `drive` and `utility` it changes no fact (that step's §4.3), so it is
   only an interim for Controllers whose decisions are not functions of banded state (LM seats, `legacy`).
5. **E-5 Describe, do not instruct.** A prompt states the Person's perspective, persona, perceived situation,
   memory and the acts the world offers with their declared requirements. It never tells the model which act to
   prefer, when to stop, or what not to say. The output format and the decision schema are interface, not
   instruction, and stay neutral among acts.
6. **E-6 Outcomes emerge from properties.** A fixed number in a Controller or pack is a property of the world
   (travel speed), the body (a need's rise per hour), the Person (a trait, a preference weight, a habit's
   strength) or an institution (a shift time, a fine). It is never the frequency or time of a behaviour that
   should follow from those properties. Randomness is allowed as a seeded model of individual variation or of
   unmodelled causes, with its distribution declared as a property and its source cited; a draw that directly
   decides "does this Person do X now" with a fixed rate is family M policy and must at least live in pluggable
   data with a cited source (E-7), and is a candidate for replacement by a need, trait or habit from which X
   follows. **Calibration** of a property against an observed aggregate (pattern-oriented modelling: choosing a
   need's weight so that the population's eating hours match a time-use survey) is allowed and recorded with the
   target and the fit; the calibrated value stays a property, and the aggregate used for calibration is never then
   cited as evidence that the behaviour emerged. The calibration targets and the evaluation targets of a study are
   **disjoint and pre-registered** before the run (operator, Q-EM-9, 2026-12-13): an evaluation is a held-out
   comparison. Feeding an aggregate in as an input (a population's hourly
   share of an activity used as each Person's hourly propensity) is not calibration: it is a hard-coded outcome.
   A deliberately simple baseline Controller (`rule`, `ARC-23` rule 2) may keep declared literal rates as a null
   model, provided they live in its policy data and every report names them as inputs, not results (Q-EM-6,
   approved). `rule` is also the fallback that drives an LM seat's Person after a handback; every act it takes
   there is likewise an input, not a result, of the LM arm, and is reported as such.
7. **E-7 Pluggable and tunable.** Every mechanism of family M or I lives in an installable pack or in a
   Controller's policy data, never as an unparameterised constant in Controller code. Its parameters are
   declared with defaults, bounds and sources; it can be removed or replaced without editing another mechanism;
   and a world with it removed remains valid (`VISION.md` §2.4). Prepotency, precedence and weights are
   Controller parameters (`person-model.md` §5), not code order.
8. **E-8 Same rules for every Controller.** A world rule applies to players, agents, rule, `motivated` and LM
   Controllers alike; the server does not know who drives a Person (`ARC-390`). A Controller kind may lack a policy
   for an act (a baseline that never draws the farewell), but no Controller kind is exempted from a rule or given
   a rule of its own.
9. **E-9 Information, not privilege.** A Controller decides only from the Person's Observations and its own memory
   of them (INV-4). It does not read world truth, other seats' memory, or the clock as a cue the Person does not
   perceive. Knowing the time of day is perceivable (a clock or daylight) where the world discloses it; using it
   to fire a behaviour is a patch under E-4. Knowledge of other places, such as what a shop has in stock, is held
   only as the Person saw it there or heard or read of it; every Controller kind, `rule` included, keeps the memory
   this needs (operator, Q-EM-10, 2026-12-13: `rule` gains a memory of the shops it has visited; this reverses
   `pr-s35-nh-hands-and-errands.md` Q-Nh-4 and `ARC-364` N1-I6, which disclosed every shop's stock everywhere so a
   memoryless controller could skip an empty shop).

### 23.5 How a reviewer judges a mechanism

Answer, in order, with evidence (file and line):

1. **Who decides?** If the server decides for every Person by a declared rule, it is (a). If it only changes what
   the Person perceives, as plain description of what is (E-5), it is (b). If it decides for the Person, or changes when they are asked, it is a
   candidate patch: continue.
2. **Counterfactual perception test.** Hold everything the Person perceives fixed and change only the mechanism.
   If the Person's behaviour changes, the mechanism acts on behaviour directly and is a patch unless it is one of
   E-4's three consult occasions or its declared interim rhythm.
3. **Controller-swap test.** Replace the Controller with another kind. If the behaviour the mechanism produces
   disappears although the world and the Person's perception are unchanged, it lived in the Controller: it is
   family M policy (allowed only as pluggable, declared data, E-7) or a patch (if it names one behaviour, E-4 to
   E-6).
4. **Names a behaviour?** A trigger, prompt line, rate or suppressor whose definition names a specific behaviour
   (eat, sleep, leave, stop repeating, go home) is a patch, unless it is a world rule about that act (a farewell is
   an act the world offers; refusing a repeated line is not).
5. **Spending?** A bound whose purpose is money or compute is (d) and is checked for E-1's reporting duty.
6. **Plugging.** For (a) and family M policy: is it in a pack or policy data, with declared parameters, defaults and
   sources, removable without editing another mechanism? A "no" is a finding under E-7.

A finding records the class, the family, the evidence, and, for a patch, the replacement and the measurement that
will show the replacement works without the patch.
