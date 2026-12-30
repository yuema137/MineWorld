# MineWorld — Core Concepts

**Status:** frozen ontology for v0.1 planning
**Audience:** coding agents. This document defines MineWorld's vocabulary and its hard
invariants. Every other document, contract, and implementation must use these terms with
exactly these meanings.

Terminology discipline: never introduce a synonym for a term defined here, and never reuse a
term defined here for a different concept. Extending the ontology is a change to this
document, reviewed as such.

---

# 1. The core primitives

The core stays at roughly ten concepts. Growth happens in modules, not here.

```text
Entity
├── Person
├── Place
├── Item
└── Organization

Relation
Process
ActionIntent
Event
System
Controller
World
```

Supporting concepts that are part of the kernel vocabulary but not themselves entities:

```text
Component        typed state attached to an entity, owned by exactly one system
Observation      the filtered view of the world delivered to a controller
WorldTime        the simulation clock
```

Deliberately **not** core: `Vehicle`, `Building`, `Job`, `Money`, `Food`, `Pet`, `School`,
`Hospital`, `Restaurant`, and every other domain noun. They are compositions:

```text
Building = Place  + StructureComponent
Vehicle  = Entity + TransportComponent + InventoryComponent
Job      = Relation(Person, Organization) + EmploymentComponent
Money    = EconomySystem's owned component plus its own action set
```

**Social concepts at specification level** ([`DECISIONS.md`](DECISIONS.md) `ARC-379`). Beyond the primitives,
this document defines the vocabulary every pack that models social life must use. It covers six questions:

| Question | Concept family | Section |
| --- | --- | --- |
| who acts | Actor; Resource | §§3.2, 3.3 |
| what an Actor is like inside | inner state: Issue, Stance | §4.6 |
| how Actors stand to each other | Relation ends, lifecycle and value dimensions; Commitment | §§9.1, 9.2 |
| what is permitted, owed, and how that changes | Institution: Office, Provision, rules-in-use | §9.3 |
| the shape of a social act | interaction shapes: Act, Agreement, Collective choice, joint Process; Assertion | §12.2 |
| how any of it changes | Event with a cause; update function | §11.1 |

These terms are **specification**, not kernel vocabulary and not core primitives:
- The kernel learns none of them (INV-12), and each piece of state they describe has one owning System (INV-7).
- A term is given code (a contract type or an SDK helper) only when at least two packs already repeat it. Until
  then it fixes the vocabulary and the shape that a pack modelling the concept must follow.
- §14.1 states the consequence for Controllers: a Person's agenda is derived, not authored.

---

# 2. Hard invariants

These are contracts, not guidelines. Code that violates one is defective even if it works.

| ID | Invariant |
| --- | --- |
| **INV-1** | `Person ≠ Controller`. A Person exists independently of whatever decides its actions, and control may change at runtime without altering the Person. |
| **INV-2** | `ActionIntent ≠ Event`. An intent is a request that may be rejected. An event is an immutable fact that already happened. |
| **INV-3** | `Process ≠ Event`. A Process is something happening over time and is mutable while it runs. An Event is instantaneous and immutable. |
| **INV-4** | `Memory ≠ Biography ≠ World Truth`. Subjective belief, derived life history, and the authoritative event log are three distinct things. |
| **INV-5** | The renderer does not own world state. Presentation observes; it never mutates. |
| **INV-6** | The controller does not own world state. Controllers submit `ActionIntent`s; they never mutate. |
| **INV-7** | Only systems mutate state, and only the components they own. Cross-system change happens through events. |
| **INV-8** | No entity may directly modify another entity. All change is mediated by a system. |
| **INV-9** | The server is authoritative. Every client and every controller is a requester. |
| **INV-10** | An action that no enabled system provides does not exist. The kernel answers `ActionUnavailable`, regardless of who asked or how convincingly. |
| **INV-11** | The Event Log is the single source of truth for history. Every other historical view is derived and reconstructible from it. |
| **INV-12** | The kernel contains no domain semantics. It does not know what a job, money, romance, hunger, or sleep is. |
| **INV-13** | Controllers receive `Observation`s, never global world state. Omniscience must be impossible by construction, not by convention. |
| **INV-14** | Simulation semantics never depend on the renderer, the transport, the persistence backend, the deployment target, or the model provider. |
| **INV-15** | Every significant state mutation is traceable to an `ActionIntent`, a `Process`, or a system-emitted `Event`. Untraceable mutation is a defect. |

INV-10 deserves an example, because it is the invariant that makes controllers safe:

```text
CombatSystem = disabled

LM controller output:  "I shoot Bob."
Kernel response:       ActionUnavailable

There is no shoot() in this universe.
```

---

# 3. Entity

The universal identity primitive. Everything persistent is an Entity.

```text
EntityID          stable, unique, never reused
EntityType        Person | Place | Item | Organization
Tags              open set of semantic labels
LifecycleState    e.g. active, dormant, destroyed / archived
Metadata          authoring provenance; never gameplay semantics
```

An Entity carries almost no semantics on its own. Semantics come from Components, and
Components are owned by systems. Removing a system removes the meaning it contributed without
invalidating the Entity.

## 3.1 Component

A Component is typed state attached to an Entity by exactly one system.

```text
ComponentType     declared by its owning system
OwnerSystem       the single writer (INV-7)
Schema            explicit and versioned
Data              typed fields, never an untyped blob
```

Reading a component may be permitted broadly. Writing it is the owning system's exclusive
right.

## 3.2 Actor

An **Actor** is an entity that acts: a Person, or an Organization. An Organization acts through a seat. The seat
is either a Person who holds one of its Offices (§9.3) or a Controller seated for the Organization. Places and
Items never act; Systems change them.

**Relation to the lower-case `actor`.** An `ActionIntent`'s `actor` field (§12) and the Interaction List's `actor` role
([`MODULE_SPEC.md`](MODULE_SPEC.md) §4.2) keep their meanings unchanged: the entity that submits or performs one
act. That entity is always an Actor, or the Person seated for one. "Actor", capitalised, names the kind of entity;
the lower-case `actor` names a position in one act.

## 3.3 Resource

A **Resource** is any quantity an Actor controls that one owning System holds as a Component and moves only by its
own Events. Examples, each with a different owner:
- money (an economy System);
- goods (an inventory System);
- a skill (an `evolving` attribute, §4.5);
- a credential.

A System may declare which of its quantities are Resources, with an id, a unit, and whether the quantity can be
transferred.
- **No generic store.** There is no generic Resource store and no universal wallet; that would be a God object.
- **Social capital is derived**, from Relations (§9.1), and is never stored.
- **Conversion.** Converting one Resource into another is an Agreement (§12.2) whose two transfers belong to their
  two owners. Each owner states its own Event, the second caused by the first (`ARC-26`).

`Resource` is a defined term with this meaning only.

---

# 4. Person

A Person is an Entity representing an individual. Per INV-1, a Person is not an agent: a
Person may be controlled by a `HumanController`, `LMController`, `RuleController`,
`ScriptController`, or `RLController`, and that binding may change during runtime without
touching the Person's identity, biography, relationships, inventory, or employment.

A Person's state falls into four classes.

## 4.1 Identity

Usually immutable.

```text
entity_id
origin
birth information
```

## 4.2 Traits

Slow-changing characteristics. They may change, but only through an explicit system.

```text
personality
preferences
skills
values
habits
```

Traits, together with the identity facts (§4.1) and the views of mutable state (§4.3) that a reader needs by
name, are declared as **attributes** (§4.5).

## 4.3 Mutable state

Fast-changing properties. Each field is owned by whichever system provides it; a world that
does not enable that system simply does not have the field.

```text
location
money
hunger
energy
mood
employment
inventory
health
current_activity
```

## 4.4 Relationships

Relationships are structured typed edges, never prose.

```text
Alice --friendship=0.72--> Bob
Alice --trust=0.83------> Bob
Alice --coworker--------> Bob
```

Narrative text may be *generated* from these values for display or for an LM prompt. The
structured value remains authoritative; generated prose is never read back as state.

## 4.5 Attributes

Specified by [`DECISIONS.md`](DECISIONS.md) `ARC-120` (ownership), `ARC-122` (the model), `ARC-123`
(generation), `ARC-125` (appearance descriptors) and `ARC-126` (backends and masks). The formats an author
writes are [`MODULE_SPEC.md`](MODULE_SPEC.md) §2 (data directories of an Entity Pack), §3.1 (what a System
Pack declares) and §4.1 ("Attributes"). Introduced by step S30
(`.structured-coding/plans/mvp0/step-30-person-attributes.md`).

**Definition.** An **Attribute** is a declared, typed property of a Person. Every attribute belongs to one
of the first three classes of state above:

```text
identity   §4.1   core.birth, core.natal-sex                 set at genesis
trait      §4.2   core.stature, core.chronotype, core.diet   slow-changing
view       §4.3   economy.wealth-band, employment.occupation  a projection of another System's state
```

A relationship (§4.4) is never an attribute: it is an edge between two entities, owned by the System that
models it (§9).

Every attribute is:

- **declared as data**, in an `attributes/` file of an Entity Pack, a World Pack, or a System Pack that
  ships it, never in code;
- **named by a qualified id**, `<namespace>.<slug>`, whose namespace is the declaring pack's id (`core` is
  the built-in catalogue's, `entities/person-attributes`);
- **owned by exactly one System** (INV-7), named in its declaration. The default owner is the `attributes`
  System Pack.

`Attribute` is a defined term with this meaning only.

**An attribute is not a Component.** A Component (§3.1) is one owning System's typed state. Attributes are
the declared vocabulary over such state:

- **Plain traits** — attributes no specialised System models, such as stature, chronotype or diet — are
  owned by the `attributes` System Pack, which holds a Person's values in one component, `traits`.
- **An attribute another System already models** stays with that System. `economy.wealth-band` is a
  projection of `economy`'s own state, computed by `economy` when the attribute is read or disclosed. Nobody
  else stores it: an owner's attribute is **a view, never a copy**.
- **No owner, no attribute.** An attribute whose owner the world does not enable does not exist in that
  world; declaring one is refused at load by name.

**Kinds.** Every attribute has one value kind, fixed by its declaration: `category` (one of a closed list),
`level` (one of an ordered list), `quantity` (an integer at a declared scale in a declared unit; never a
float), `flag`, `set` (a subset of a closed list or of a declared vocabulary), `text` (bounded prose, never
readable by a System) or `instant` (a world instant). A value is checked against its declaration where it is
written. There is no `unknown` value: an attribute that nothing states is **absent**.

**Visibility.** Disclosure is by perception only, never by what the observer knows (INV-13):

| Visibility | Disclosed to the holder | Disclosed to another observer who perceives the holder |
| --- | --- | --- |
| `perceivable` | the value | the declaration's coarser `perceived_as` wording if it has one, else the value |
| `learnable` | the value | nothing; it may be learned only in conversation, and what is learned is the learner's memory (INV-4) |
| `private` | the value | nothing, ever |
| `hidden` | nothing | nothing |

A System that declares an attribute it reads may read it whatever its visibility, through a typed handle
obtained when it is installed; no System reads a `text` attribute.

**Mutability.**

| Mutability | Meaning |
| --- | --- |
| `fixed` | set at genesis; never changes |
| `evolving` | changes only through its owner, on an event the owner accepts, and every change cites its cause (INV-15) |
| `derived` | computed when it is read, from stored state and the observation's instant; never stored and never stated as a fact |

Another System changes a plain trait only by proposing the change to `attributes`, which accepts or refuses
it; a specialised owner changes its own attribute through its own actions.

**Generation.** A world's people receive the attribute values their files do not state from a **population
profile**: per-world data, sampled deterministically from the world's **population seed**, which is world
content and never the run's seed. The biography wins: a value a person's file states, or that a casting
ruling pinned, is never re-drawn, and nothing reads a person's name. Which catalogue and which way of
generating people a world uses is its **backend**, chosen as data; the default backend is MineWorld's own,
and a backend runs no code.

**What is not an attribute.**

- **A name.** A display name is identity owned by `naming` (§4.1); it is never input to generation.
- **A memory.** What someone said about themselves is the listener's subjective memory (INV-4, §5.3). It is
  never world state and never widens an observation.
- **A look key.** `appearance`'s look key is opaque and is the only thing a renderer binds. Apparent
  descriptors (stature, hair colour, apparent age band) are `perceivable` attributes, and a descriptor never
  selects art (`ARC-125`).
- **Provenance.** Where a value came from (authored, ruled, sampled, defaulted) is authoring metadata,
  reported by tools and never saved as world state (§3).

**The kernel learns nothing** (INV-12). The attribute vocabulary, its values, handles and sampler live above
the contracts and below the System Packs; no type, word or id of it is in the kernel or the contracts.

## 4.6 Inner state

A Person's **inner state** is the part of its state that is not location, possessions, Relations or employment.
It comes in four kinds, the last of them in two parts. Each of the first three has a world-truth owner (a System)
and may have a subjective counterpart in Controller memory (INV-4, §5.3).

| Kind | Examples | World-truth owner | How it changes |
| --- | --- | --- | --- |
| (i) stable traits | identity (§4.1), `fixed` attributes, an authored persona | the attribute's owner; the persona's System | never |
| (ii) dispositions | `evolving` attributes such as personality and values (§4.2), a revision of the persona, a **Stance** on an **Issue** | the attribute's owner; the persona's System; the System that declares the Issue | only by its owner accepting a change that cites its cause (INV-15) |
| (iii) fast states | needs; **affect** (the `mood` of §4.3), a Person's own state and never a Relation's | the System that models each | lazily, from Events and the passage of time |
| (iv-a) **recollection** | what the Person perceived, and when, as typed values: a price seen, one's own vote | the System that keeps it | from the facts the Person perceived; forgets by a pure rule in its reduction |
| (iv-b) interpretation | episodes, consolidated summaries, beliefs, a self-narrative, intentions | none: Controller-side (§5.3) | by the Controller's memory policy |

**Issue.** An Issue is a declared subject on which a Person may hold a Stance, such as a public question or a
choice of taste.
- It is declared as data by the System that owns Stances on it, and named by a qualified id `<namespace>.<slug>`
  (§4.5).
- Its declaration states its **value fields**: one or more of an ordered level, a choice from a closed list, and
  optional per-Person parameters such as certainty or susceptibility.

**Stance.** A Stance is a Person's **held** value on one Issue.
- It is owned by the Issue's System and is private to its holder unless the declaration says otherwise.
- It changes like an `evolving` attribute: only through its owner, and every change cites its cause.
- **Expressing** a Stance is a separate act, an Assertion (§12.2), with an audience. Others perceive what was
  expressed, never what is held, so a Person may say one thing and hold another.
- A private opinion that no System reads is interpretation (iv-b), not a Stance.

**Rules.**
1. Only kinds (i)–(iii) are world truth, and only through their owners. A Controller, including a language model,
   changes them only by submitting an `ActionIntent` that the owner validates (INV-6).
2. Interpretation (iv-b) never becomes world truth by being written. It reaches the world only as Intents.
   Recollection (iv-a) is world state *about a Person*: it records that they perceived something. It is never
   evidence of how the world is, and no System but its owner reads it.
3. A Controller may keep deterministic state of its own, such as learned weights or expectations about others,
   only if that state is a pure function of the Observations it received and its seed. That state is then rebuilt
   on replay and never stored as a second history. This rule is about such Controller state only.
   Interpretation (kind iv-b), including a language-model Controller's persisted memory home, is governed by §5.3.

`Inner state`, `Issue`, `Stance` and `Recollection` are defined terms with these meanings only.

---

# 5. Biography, Memory, and World Truth

Per INV-4 these are three distinct layers. Conflating them is one of the most damaging
mistakes available in this architecture.

## 5.1 World truth

The Event Log. Append-only, immutable, complete, authoritative (INV-11).

## 5.2 Objective biography

What actually happened to this person, derived from the global event history.

```text
2027-03-02   Alice joined Lakeside Cafe.
2027-04-14   Alice met Bob.
2027-06-01   Alice became cafe manager.
```

Biography is a compressed index over the Event Log, not a source of truth. It can always be
regenerated from events.

## 5.3 Subjective memory

What a character saw, heard, believes, remembers, forgot, or misunderstood. What a person **makes** of
what they perceived belongs to cognition, not to the world. **That** they perceived it, and for how long
they hold it, is state of the Person, and a System may own it (place 1 below; Recollection, §4.6).

```text
World truth:      Bob lost his job.
Alice's memory:   Bob told Alice he quit voluntarily.
Charlie's memory: Charlie knows nothing about it.
```

This is what makes limited knowledge and conflicting beliefs representable. A cognition
implementation that reads world truth instead of memory has destroyed the distinction and
violates INV-13.

### Forgetting: the world log never forgets, subjective memory may

Subjective memory may forget. The world's Event Log may not: it is the single source of truth
(INV-11), so it is compacted or archived and never forgotten. Every Event ID stays resolvable in the
save for as long as the save exists.

Forgetting happens in one of two places, and ownership decides which:

1. **System-owned person state** — a relationship's familiarity and regard, an acquaintance list, a
   conversation's remembered lines, a Person's recollection — is a Component of a System. The owning System forgets it by a
   pure rule inside its own reduction, so replay reproduces it exactly (ARC-25). Decay writes no
   fact and starts no Process; a level change caused by decay is observed lazily, and a biographical
   fact about it is emitted only by a reduction that touches the pair. No model may touch this place.
2. **Controller-owned memory** — a seat's store of what it perceived — is not world state. Its
   controller forgets it through a memory policy, under bounds the host enforces outside any policy.
   The world never reads this store, so forgetting in it changes no byte of any save.

A controller cannot forget world state for the world; it can only stop reading it.

What the person no longer holds is their **forgotten set**: the Event IDs that were perceived and are
no longer held. Place 2 **records** it, as Event ID ranges kept sorted and bounded, since nothing else
could reproduce it. Place 1 forgets by a pure rule, so its forgotten set is **derived** from the Event Log
and that rule; it states a fact when a limit, not time, removes something. An Event ID is **forgotten**
when **neither** place holds it any more: a language-model person's own store may have dropped a purchase
that their recollection still cites. A forgotten Event ID is never shown to the person again and is never
cited by anything the person says, but it still resolves in the save, so tools may say that a person has forgotten a span of time. Memory
remembers or forgot; it never deletes the truth. Its bounds are stated in
[`ARCHITECTURE.md`](ARCHITECTURE.md) §9.3, and the decisions in `DECISIONS.md` `ARC-86` and `ARC-87`.

### Shared storage is not shared knowledge

Storing a perceived fact once for several persons is a storage detail. Each person still remembers
only what they perceived, in their own rendering. Shared storage is not shared knowledge.

A fact record may therefore be held in one place for every person who perceived that fact, but a
person's access to it is their perception and nothing else: no scope, policy, query, cache or
service may grant a person access to a fact they did not perceive. How a controller's memory is
stored, shared and sized is stated in [`ARCHITECTURE.md`](ARCHITECTURE.md) §9.3, and the decisions
are `DECISIONS.md` `ARC-98` and `ARC-99`.

**A published text is neither the truth nor anybody's memory.** The world keeps what was published, by
whom and when, and never that it is true. A person knows of it only after perceiving it. That they read
it is recollection; what they make of it is interpretation.

## 5.4 Hierarchical biography compression

Biography must not grow without bound in an LM context window. Layers:

```text
L0 — recent structured events        last hours / days
L1 — episode summaries               "Started working at the cafe and became close to Bob."
L2 — life chapters                   "Early adulthood in Lakewood"
L3 — stable biography                major long-term facts only
```

Every summary retains references to the underlying Event IDs:

```text
Early Career Summary

events:
    1732-2188

summary:
    Alice began working at Lakeside Cafe,
    developed a close friendship with Bob,
    and was promoted after six months.
```

A controller normally reads the compression of its own perceived history; the objective biography's
compression is a tool's view ([`DECISIONS.md`](DECISIONS.md) `ARC-59`). Debugging and evaluation
tools follow the Event IDs back to the original facts. Compression therefore reduces **context**, never historical
truth.

---

# 6. Place

A Place represents semantic space. Places form an optional hierarchy.

Detailed world:

```text
World
└── Lakewood
    ├── Downtown
    │   └── Lakeside Cafe
    │       ├── Main Room
    │       ├── Kitchen
    │       └── Bathroom
    └── Lake Park
```

Simple world:

```text
Lakewood
├── Cafe
├── Apartment
├── Park
└── Store
```

Room-level topology exists only when a world enables `InteriorSystem`, `RoomSystem`,
`DoorSystem`, or their equivalents. **Interior granularity is a simulation-system choice, not
a graphics setting.**

Possible mutable Place state, each field owned by the system that provides it:

```text
owner
occupants
open / closed
capacity
inventory
condition
access permissions
temporary events
```

Geometry belongs to the renderer. Semantic location belongs to the simulation (INV-5, INV-14).

## 6.1 The spatial frame, stated because two clients cannot guess it alike

`LocalPosition` and `Orientation` fix units and ranges but said nothing about the frame, and the
renderer spike showed what that costs: Godot 3D is −Z forward and Godot 2D is +Y down, so each
client invented a convention and wrote its own sign flips. Two independently written clients
would disagree, and the symptom is NPCs facing backwards.

```text
+x  east        +y  north        +z  up        right-handed
yaw  measured from +y toward +x, so 0 mdeg faces north and 90 000 mdeg faces east
pitch  positive looks up
```

Worked example: a person at `LocalPosition { x: 2000, y: 0, z: 0 }` with
`Orientation { yaw: 180_000 }` stands two metres east of the place origin, facing south. A 2D
top-down client maps `+y` to screen-up and flips its own axis; a 3D client maps `+y` to −Z. Both
conversions live in the adapter, and neither is the contract's business — but the frame is.

## 6.2 Location: semantic place, optionally refined

Where something is, is one type with an optional refinement:

```text
Location
    place     PlaceId              always present, authoritative
    local     LocalPosition?       optional: where inside the place
    facing    Orientation?         optional: which way it is turned
```

```text
LocalPosition       x, y, z          millimetres from the place's own origin
Orientation         yaw              millidegrees, canonicalized into [0, 360000)
                    pitch?           millidegrees, optional, within ±90000
```

Both refinements are optional because a world may not model them, and a world that does not
loses nothing: a headless world and a 2D client work with the place alone, an embodied 3D
client fills both in, and every System is written against the same type either way. One
`Location` therefore describes both *"standing 1.2 m from Alice, facing her, inside the café"*
and *"in the café, position irrelevant"*
([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §§5–6, §§11–12).

Three properties are not negotiable:

1. **Fixed-point, never floating-point.** Positions are `i32` millimetres and angles are `i32`
   millidegrees. Positions reach the Event Log, the log is replayed, and floating-point
   arithmetic is not reproducible across platforms — so a float here would break the
   determinism the framework requires of a seeded run.
2. **No engine concept.** No mesh, navmesh, collider, camera, scene node, animation, skeleton
   or physics ([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §12). A client maps a `Location`
   onto whatever its engine uses; the simulation never learns what that was.
3. **Hierarchy is a Relation, not a field.** That a kitchen is inside a café is a fact about two
   Places and lives as a Relation (§9), not as a parent field on this type.

## 6.3 SpatialRequirement: what an action needs of space

Whether an action needs proximity belongs to the contract of the System that provides it, and no
renderer decides it ([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §7). The requirement is
therefore **data** a System declares, not code it hides:

```text
SpatialRequirement
    place                       Any | SamePlaceAsActor | Specific(PlaceId)
    within_range                Millimetres?     interaction radius
    requires_line_of_access     bool
    requires_target_available   bool
```

`talk`, `give item`, `open door`, `sit` and `use machine` declare what they need. `send message`,
`make phone call` and `apply for remote job` declare that they need nothing, which is as much a
declaration as the others.

Because it is data, it has two consumers rather than one: the authoritative server evaluates it,
and a client can be *told* it — inside an Affordance (§15) — without implementing the check.
The kernel supplies one evaluation of it, which answers `TooFarAway`, `TargetUnavailable` or
`PreconditionFailed`, and which a renderer never performs itself
([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §8).

Two boundaries of that evaluation are stated rather than hidden:

- **Line of access is declared and not yet evaluated.** Deciding whether a wall stands between
  two positions needs world geometry that no layer owns yet. The declaration is carried so that
  a geometry provider can answer it later; until then the kernel does not pretend to have
  checked it.
- **A range requirement in a world with no continuous position means *same place*.** That is the
  finest proximity such a world can express. Passing everything would let a three-metre range
  reach another town; failing everything would make an action declared by a 3D-capable System
  unusable in a 2D world, which §§6.1 and 9 of this document forbid.

## 6.4 Sit point: where a person may sit, as place data

A **sit point** is a place-local, authored position at which one Person may sit. It is semantic
place data, owned by the `posture` System Pack (`DECISIONS.md` `ARC-147`). It is not an Entity, not
an Item, and not geometry: a bench is drawn by a Presentation Pack and is solid to bodies, and the
sit point is what the server knows about where a person may sit on it.

```text
SitPoint
    key       slug, 1 to 48 bytes of a–z, 0–9, '-' and '.'; unique within its place
    at        x and y in millimetres in the place's frame: the seated person's position, on free floor
    facing    yaw in millidegrees: the direction a seated person faces
    group     optional slug naming the furniture the point belongs to, for presentation to name once
```

- **Sit point is the term; "seat" is not.** "Seat" already names a player's or an agent's seat in
  other specifications. A sit point is never called a seat in a contract, a key, an event or a
  document that defines one.
- **The position is free floor.** `at` is the centre of the seated person's footprint in front of the
  seat's front edge, clear of every solid by a person's radius and the gap bodies states. The server
  never learns a height: the pelvis over the seat, the knees and the seat's height belong to a
  Presentation Pack. Two sit points of one place stand at least two person radii and the gap apart,
  so two seated people never overlap.
- **Sitting is a state of a person, not of a sit point.** A seated person holds `Seated { place, point }` (a
  row on the Person; the place is kept because a key is unique only within its place); a person who
  stands holds no such row. Whether a sit point is taken is derived
  from the people in its place, never stored on the point.
- **A seated person is at their point.** Their Presence is their sit point's place and position.
  Facing may change while seated; moving away from the point stands the person up.
- **Nothing pushes a seated person.** Other people's movement stops short of a seated person, and
  `shove` is refused for one (`ARC-147`; bodies' part is the record's second step, S34-b). Until that
  step lands, a seated person moved by anybody is stood up, so a seated person is still always at
  their point.

Each client draws a sit point's bench, its seated figure and its settling animation from the same
disclosure; what the server answers about sitting is the same for a 2D click and a 3D look.

## 6.5 Furnishing: what stands on a place's floor, as place data

A **furnishing** is a named piece that stands on a place's floor and that a body can meet: a table, a
chair, a stool, a shelf unit, a potted plant, a bench, a lamp post. It is semantic place data, owned by
the `bodies` System Pack (`DECISIONS.md` `ARC-307`), and written in the place file's `body:` section
beside the solids. It is not an Entity and not an Item: it never moves, is never owned or carried, and
has no state.

```text
Furnishing
    key       slug, 1 to 48 bytes of a–z, 0–9, '-' and '.'; unique within its place
    kind      slug, the same grammar: what it is (`table.round`), never what it looks like
    at        x and y in millimetres in the place's frame: the centre of its drawn footprint
    facing    yaw in millidegrees, clockwise from north (0 north, 90 000 east): where its front faces

Solid.furnishing   optional key: the furnishing this solid belongs to
```

- **Three things, three owners.** The furnishing says what stands where. Its solids — every solid that
  names its key — are what a body meets; the server resolves against them as against any solid. Its
  look belongs to a Presentation Pack, which binds a `kind` to a model or a sprite. Example: the café
  lists `{ key: table.east, kind: table.round, at: (4 860, 3 160) }`, one solid names `table.east`, and
  the 3D pack draws `round_wooden_table_02` there. A world whose table stands a metre further west is
  drawn a metre further west, with no client change.
- **The link is total.** Every furnishing is named by at least one solid, and every solid's
  `furnishing` names a furnishing of its place, so a piece with nothing a body can meet cannot be
  written (`ARC-306`). One piece may have several solids: a terrace table set is two crossed boxes,
  both naming it. `at` lies on the floor and inside the rectangle that bounds its own solids.
- **A kind is a label, not a closed list.** A client that binds no `chair.painted` draws `chair`,
  dropping one `.`-segment at a time; a kind nothing binds is drawn as plain boxes over its solids and
  reported, never left out, because an undrawn solid is an invisible wall.
- **Furnishing or shell.** A piece is a furnishing when it stands free and another layout of the room
  could put it elsewhere: tables, chairs, stools, shelf units, potted plants, benches, lamp posts. It is
  the place's **shell** when it is part of the building: walls, a fitted counter, a built-in bench, a
  dresser built into the wall, a door leaf. A shell solid names no furnishing and is drawn by the
  Presentation Pack's depiction of the place, or, where the pack has none, plainly from disclosure
  (`ARC-52`).
- **"Fixture" is not the term.** The repository uses it for test fixtures and sample worlds.

A furnishing is disclosed inside the place's `place-shape`, to whoever perceives the place: today the
observer's own place. Both clients draw it from that disclosure; neither places a piece in its code.

## 6.6 Role tags: tags whose meaning the framework fixes

A **role tag** is a tag whose meaning the framework fixes, so that validation and every client read it
alike (`DECISIONS.md` `ARC-105`). Role tags are authored content, written in a place file's `tags`
like any other tag. They grant no behaviour; behaviour comes only from Systems. A client may choose a
drawing or order lines by a role tag; what a person can do in a Place still comes only from Systems.

The role tags are: `station`, `stop`, `platform`, `ticket-office`, `landmark`.

- A **station** is the group of Places tagged `station` joined, through passages between
  `station`-tagged Places, to the station hall a town declares (`MODULE_SPEC.md` §4.3).
- A **stop** is a Place a line serves. In a station it is the platform Place, tagged `stop` and
  `platform`.
- The origin of a `stop` Place is its **platform anchor**: a point on the platform edge, mid-length,
  at platform height. The track lies beyond that edge, so the origin lies on exactly one edge of the
  platform's floor. The rule is held by the content tests of the towns and, once lines exist, by the
  System that serves the stop; the World Pack loader does not read floors (`ARC-31`).
- A **ticket office** is the station Place, tagged `ticket-office`, where tickets are sold once a shop
  is there. Without a shop nothing is sold, and nothing pretends to be.
- A **landmark** is the Place a town declares as its signature building, tagged `landmark`. It may be
  the station hall.

Example: Market Town's hall `station` is tagged `[station, public, landmark]`, its ticket bay
`[station, ticket-office, public]` and its platform `[station, stop, platform, public, outdoor]`.
Lakeside's waiting room is tagged `[station, public]`; its landmark is the pier.

---

# 7. Item

Items are objects that participate in simulation. Type and instance are separate concepts.

```text
ItemType
    coffee

ItemInstance
    coffee_18517
    owner:       Alice
    location:    cafe_table_3
    temperature: 61 C
```

Not every world needs individual instances. A system may support unique items, stacked items,
or abstract quantities with no instances (a count, not a Resource in the sense of §3.3). This is what prevents a world from being forced to instantiate millions
of forks, plates, and coins.

In MVP-0, an Item authored in a World Pack is an item kind, and what anybody holds of it is a count
of that kind: stacked items only ([`DECISIONS.md`](DECISIONS.md) `ARC-36`).

An item kind may carry an authored **reference value**, its typical worth in the world's currency. It is never a
price: nobody is charged it, and what a kind costs is always the asking price of the seller one buys from
(`ARC-113`, `ARC-112`).

---

# 8. Organization

An Organization is a core primitive. Without it, companies, schools, and families degenerate
into Person-to-Person hacks.

Examples: company, restaurant, school, university, family, club, government, sports team,
gang, research laboratory.

Possible Organization state:

```text
members
roles
owned places
accounts
inventory
rules
schedule
relationships with other organizations
```

Expressed as relations:

```text
Alice         --employee---> Lakeside Cafe
Lakeside Cafe --occupies---> Building_12
Bob           --student----> UCSD
```

An Organization sells through a shop: a Place where its asking prices are on display and can be bought without
the Organization being present. The Persons its shop names as keepers change those prices while standing in the
shop (`ARC-112`). A Person sells for itself, face to face.

In the list of possible Organization state above, `roles` means the Organization's **Offices** (§9.3). It is unrelated
to the Interaction List's roles ([`MODULE_SPEC.md`](MODULE_SPEC.md) §4.2), which are positions in one act. An Organization may operate an Institution (§9.3); a
household is an Organization.

---

# 9. Relation

A Relation is a first-class typed edge between entities — not only Person ↔ Person.

```text
Person ↔ Person          friend, parent, partner
Person ↔ Organization    employee, member
Organization ↔ Place     owns, operates_at
Person ↔ Item            owns
Place ↔ Place            connected_to
```

A system may attach its own structured state to a relation, subject to INV-7: the attaching
system owns that state.

## 9.1 Relation ends, lifecycle and value dimensions

**Ends.** A Relation type declares its two **ends**. Each end has a label in the declaring System's vocabulary,
such as `employer` / `employee`, or `partner` / `partner` for an undirected type. The edge itself, its direction
and its owner are the Relation contract's.

**Lifecycle.** The owning System states three kinds of Event about an edge, each citing its cause:
- **formed**: the edge comes into being;
- **changed**: its values moved across a level the System declares;
- **dissolved**: the edge ends.

A dissolved edge stays in history (INV-11).

**Value dimensions.** A Relation's values are **several independent dimensions that the owning System declares,
never one scalar**. For each dimension the System states its name, its range, the default for a counterpart not
yet known, and the Events that move it. Each dimension is reduced from its own Events and may fade by its own
curve.

Wherever a System models them, it keeps these apart:
- **familiarity**: how well one knows the other. Never negative.
- **regard**: liking, a signed valence. One may know someone well and dislike them. This is the dimension the
  relationships System already keeps under that name (`ARC-28`, `ARC-86`).
- **trust**, or another evaluative dimension: only where a System needs it.

A named level ("friend", "close") may be **derived** from the dimensions for display or a prompt. It is never
stored in place of them. By default, friendship, courtship and enmity differ by their dimension values and the
Commitments (§9.2) they carry; they are not different Relation types. A separate type, such as `partner-of`,
exists only when a System forms it, by an Agreement (§12.2), and owns its lifecycle.

`end`, `familiarity` and `regard` are defined terms with these meanings when they name a Relation's parts. A Person's
mood is **affect**, a fast state (§4.6), never a Relation dimension.

## 9.2 Commitment

A **Commitment** is what an accepted Agreement (§12.2), or an Office held (§9.3), leaves owed. It states:
- a **debtor** and a **creditor**, each an Actor;
- **what** is owed: an act, a transfer, or presence at a Place;
- **by when**.

It is owned by the System that formed it. Its owner states these Events about it, each citing its cause:
- **breached**: a failure to meet it, such as being late or missing a payment. The owner declares, per kind of
  Commitment, whether a breach **ends** the Commitment or only records a partial failure while it continues.
- It **ends** by exactly one of:
  - **fulfilled**;
  - **waived**: the creditor waives it;
  - **expired**;
  - **defaulted**: a breach the owner declares final.

  This ending is always written "a defaulted Commitment" or "ended in default". It never names a configuration
  default, nor a value "defaulted" in the authoring-provenance sense of §4.5.

What a breach costs is that owner's consequence: its own Events, and nothing the owner did not declare.

A Commitment is the **single home** of obligations, contracts, debts, promises a System records, and terms of
office. The rules-in-use of §9.3 have no "must" of their own: a "must" is a Commitment plus its owner's
consequence of a breach.
- **Existing mechanisms read as Commitments.** These are interpretations at specification level, not instances.
  No code has a Commitment type, a debtor and creditor, or the Events above.
  - A shift reads as a Commitment from a job. `late-for-shift` reads as a partial breach (`ARC-287`), and the shift
    still ends normally.
  - A punctual agenda part (`ARC-280`).
  - An accepted invitation's activity.
- **What is not a Commitment:** a promise said only in speech is the speaker's intention in memory (§4.6, kind iv-b)
  until a System records it.

`Commitment` is a defined term with this meaning only.

## 9.3 Institution

An **Institution** is a declared, named set of rules that applies to a set of Actors. It consists of:

1. **Offices**: named slots that a Person holds through a `holds` Relation (§9.1). Examples are a manager, a
   member, a mayor, a voter. Holding an Office is a Relation with a lifecycle; it is not a tag, because tags are
   authored content fixed during play.
2. **Rules-in-use**: who may or may not do what, under which conditions, with which consequence.
3. **Parameters**: the numbers those rules read, typed and bounded by their owning Systems.
4. **Procedures**: how Offices are filled and how rules or parameters change. Each is a Collective choice
   (§12.2).

An Institution is **world content enforced by Systems, not an Entity**. An Organization may operate one; a law may
have no Organization of its own. An Institution may also declare relations between its Offices (supervises,
appoints, may veto), and may be nested within another, in which case its Provisions may only narrow the outer
Institution's bounds.

**Rules-in-use and the Interaction List.** A World's Interaction List ([`MODULE_SPEC.md`](MODULE_SPEC.md) §4.2) is
the operational part of rules-in-use for the actions installed Systems declare. Read against Crawford and Ostrom's
grammar of institutions (*Attribute, Deontic, aIm, Condition, Or else*):

| Part | Where it lives |
| --- | --- |
| Attribute (who) | the list's selectors: an entity class or an implicit class, in a role |
| Deontic | the list's `permit` and `forbid`. An obligation is a Commitment (§9.2) |
| aIm (what) | an action type its owner declares |
| Condition | the list's place and region scopes; a Provision in force (below) |
| Or else | the owning System's own Events and code. The list's consequence entries tune audiences, biography and knobs; they are not sanctions |

**Provision.** A Provision is a named change to rules-in-use or parameters, declared by the world's author, that is
either **in force** or not.
- **Declaration.** The System that runs the Institution's procedure declares it.
- **Effect.** Each owning System declares the Provision's effect **in its own configuration**, as entries that
  apply while the Provision is in force, within that owner's bounds.
- **Enactment and repeal.** These are Events of the procedure's System. Each owner answers them with Events of its
  own that cite them. A Provision grants nothing an owner did not declare, and no System writes another's state.
- **Precedent.** This generalises the pattern of `ARC-88`, in which the happenings System announces and the
  economy System answers with its own configured price changes.

**Levels.**

| Level | Who decides | Examples |
| --- | --- | --- |
| constitutional | the World's author | which Institutions, Offices and Provisions exist; procedures; owners' bounds |
| collective choice | Persons, through a procedure | enacting or repealing Provisions; filling Offices |
| operational | Persons acting | Intents judged by the rules in force; Commitments kept or breached |

The constitutional level does not change while a World runs.

**Informal norms are not world truth.** Nobody enforces them (INV-6). They live in Controller policy and memory. A
System may let a Person act on one in two ways:
- an act that **cites a fact the actor perceived** as its object, such as a reproach, praise, a report or
  retaliation. The owner checks, from world truth, only that the actor was in the cited Event's audience when it
  was recorded. Systems never read a Controller's Observations;
- a **shared statement** that an author seeds as a System's data and discloses to an audience. It grants and
  forbids nothing.

`Institution`, `Office`, `Provision` and `rules-in-use` are defined terms with these meanings only.

---

# 10. Process

A Process is something that happens **over time**. It is not an Event.

Examples: working, sleeping, driving, having dinner, talking, attending class, traveling,
watching a movie, running a business meeting.

```text
ProcessID
type
participants
location
start_time
expected_end
state
progress
interruptibility
owning_system
```

Example:

```text
DinnerProcess

participants:  Alice, Bob
location:      Restaurant_03
started:       19:04
state:         eating_main_course
```

If Bob receives an emergency call, another system may *request* interruption. The owning
system — `DinnerSystem` — decides whether and how the process ends. No other system terminates
it directly (INV-7).

---

# 11. Event

Events are immutable facts. They are the canonical historical record (INV-11).

Examples:

```text
PersonEnteredPlace
ConversationStarted
ItemTransferred
EmploymentStarted
RelationshipChanged
DinnerInterrupted
PersonMovedHome
```

Schema:

```text
EventID
Timestamp
EventType
Subjects
Participants
Location
CausedBy
Payload
Visibility
Provenance
```

`CausedBy` is what makes causality traceable (INV-15), and it is never absent: an Event is
caused by an `ActionIntent`, by a `Process`, by another Event, by a System's own tick, or by the
world coming into existence. The last exists so that a world's initial facts are *explained*
rather than uncaused.

`Visibility` is what lets perception systems decide who could have learned of the event, and it
is never absent either: an Event that did not state its audience would leave a perception system
to choose a default, and the only available defaults are omniscience and silence (INV-13).
Declaring it is the emitting System's job, because only that System knows whether the fact was
shouted across a room or noticed by nobody. A System may also close a person's **senses** for a
while, as sleep does. They then learn an Event only when they take part in it or it is addressed to
them ([`decisions/ARC-408.md`](decisions/ARC-408.md)).

`Provenance` records which system emitted it and, where relevant, which controller decision led
to it.

Every EventType has exactly one **owner** — the System that defines its vocabulary (schema and
public constructor) and the **only** System that reduces it into owned state. Usually the owner is
also the only System that emits it. Another System may state a fact of that type only if it
declares the emission, declares a dependency on the owner, and builds the payload with the owner's
constructor; the kernel refuses the first two at installation otherwise. The owner still decides:
it may refuse a fact its state may not take, at construction and again at reduction. Provenance
then names the System that *stated* the fact, and the type's owner names whose vocabulary it is
(`DECISIONS.md` `ARC-26`). Example: `MovementSystem` decides that a move is legal and states
`PresenceSystem`'s `Arrived`; only `PresenceSystem` writes where the person now is.

`Location` here is the **semantic** location: the Place the fact happened in (§6). It is not a
`Location` with a continuous refinement, because a millimetre position and an orientation are
properties an *entity* has rather than properties a *fact* has. A System whose events genuinely
carry continuous geometry — a movement system recording a new position — puts it in that
System's own typed Payload, where it is that System's contract rather than the kernel's.

## 11.1 Change and update functions

Every **discrete** change to authored or slow state is a fact with a cause (INV-15). That covers:
- a disposition or Stance (§4.6, kind ii);
- a Relation formed or dissolved, or its value moved by a contact (§9.1);
- a Commitment (§9.2);
- the rules in force (§9.3).

A **lazily evolving** value is a pure function of its owner's last Event about it and of time, and writes no Event
while it evolves. Examples are a need rising (§4.6, kind iii) and a familiarity fading. The next Event that touches
it starts from its current reading (`ARC-284`, `ARC-86`). Its change is therefore traceable to that Event and the
owner's declared rule.

An **update function** is a pure, integer function that a System applies to Events it hears, in order to state or
propose such a change. It is listed in an extension catalog (`ARC-62`). Examples:
- a threshold of adopters;
- bounded-confidence averaging;
- a decay curve.

In a World driven only by rule-based Controllers, every change comes from Systems resolving Intents, from Systems'
Processes and reductions, and from update functions, all seeded. Such a World therefore reproduces byte for byte. A language model changes world truth only through an Intent its owner validates. Removing
every model leaves every update function working.

`update function` is a defined term with this meaning only.

---

# 12. ActionIntent

Controllers never create events. They create `ActionIntent`s (INV-2, INV-6).

```text
actor:   Bob
action:  give_item
target:  Alice
item:    coffee_18517
```

The owning interaction system validates it:

```text
Does Bob possess the coffee?
Is Alice reachable?
Does ItemTransferSystem exist in this world?
Is transferring this item permitted?
```

Only then is it resolved. The pipeline is one of the central contracts of the framework:

```text
ActionIntent
     ↓
Validate
     ↓
Resolve
     ↓
Event(s)
     ↓
Reducer(s)
     ↓
New World State
```

Rejection is a normal, first-class outcome, and `ActionUnavailable` is the answer whenever no
enabled system provides the action (INV-10).

## 12.1 What the world answers

An `ActionIntent` is answered with exactly one of three things:

```text
Accepted        with the Events the request caused
Rejected        with a reason
Unavailable     no enabled system provides this action at all (INV-10)
```

The reasons are kernel vocabulary, because every client must be able to show them
([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §8):

```text
Busy                    TooFarAway              PermissionDenied
NoSupportedInteraction  TargetUnavailable       PreconditionFailed
Unavailable             the action exists and this attempt was refused without
                        further classification — distinct from the answer above,
                        which says the action does not exist in this world
```

A System may add a reason of its own, as a code it owns together with an optional note, so that
installing a System Pack never requires editing the kernel's list. A client that does not
recognize a System's code falls back to showing the request as refused.

The System that provides an Action judges the request. Before it does, a System may **restrain** the actor (§13.2): it
refuses a person's Actions by their type, whichever System provides them, with a code of its own. The world gives the same
reason in the answer and in the Affordance (§15.2).

None of these carries display text. What a player reads is presentation, and which language they
read it in is a Presentation Pack's decision, so a client maps a reason to its own wording
([`ART_DIRECTION.md`](ART_DIRECTION.md), [`MODULE_SPEC.md`](MODULE_SPEC.md)).

An intent may also report where the actor was when it was made. That is a *report* from a
client, not authoritative state: the server holds the authority and is free to evaluate against
its own ([`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §8, INV-9).

## 12.2 Interaction shapes

Every social act instantiates one of four **interaction shapes**. A shape is a pattern of `ActionIntent`s, Events
and a Process, stated by each System in its own vocabulary. A shape is not a contract type.

| Shape | Steps | Outcome |
| --- | --- | --- |
| **Act** | one Intent → one Event. It may cite a perceived Event as its object (§9.3) | an Event others may react to |
| **Agreement** | a **proposal** to a counterparty → accepted, declined, withdrawn, or expired | on acceptance: a Relation formed or changed (§9.1), a transfer of Resources (§3.3), and/or a Commitment (§9.2) |
| **Collective choice** | opened → deliberation (Acts and joint Processes among participants) → **submissions** (ballots, preference lists, bids) → an **aggregation rule** declared by the System (a vote, deferred acceptance, a clearing rule) → its outcome | a set of: Relations formed, Offices filled, Provisions put in or out of force, transfers |
| **joint Process** | a Process (§10) with several participants, started and ended by its owner. It declares **participant labels**, such as interviewer and candidate, and discloses its **situation type** to its participants | Events at its end that other Systems reduce |

Examples in the installed Systems:
- **Acts:** speaking, giving, eating, penalizing, posting a notice.
- **Agreements:** haggling over a price; an invitation.
- **joint Processes:** a group activity, a shift.
- **Matching** (a labour or marriage market) is an Agreement when decentralised and a Collective choice when
  centralised; it is not a fifth shape.

**Assertion.** An Assertion is an Act whose payload is a structured statement in a System's vocabulary about one of
four things: an Event (by its id), a Stance, an Entity's attribute, or a Relation.
- It has the audience of speech.
- Its owning System records **that it was said**, never that it is true. A false Assertion is representable and
  traceable, and what a listener believes from it is the listener's memory (INV-4).
- Spoken text may carry an Assertion beside the line.

**Reputation** is not a primitive. It is one of two things:
- a Person's subjective beliefs, formed from perceived Assertions and acts;
- a Component that one System keeps about an Actor, with a declared audience, such as a rating, a list of breached
  Commitments, or a licence.

**Terms not used.** "Offer" names an Affordance (§15.2), so an Agreement begins with a *proposal*. A System's
proposal of a change to another System's state (§4.5) is not an Agreement.

`Act`, `Agreement`, `proposal` (in an Agreement), `Collective choice`, `submission`, `aggregation rule`,
`joint Process`, `participant label`, `situation type` and `Assertion` are defined terms with these meanings
only.

---

# 13. System

A System is analogous to an enabled physics process. It declares:

```text
ID
Version
Dependencies

Owned Components
Provided Actions
Emitted Events
Subscribed Events

Configuration Schema
Migration Schema
```

Example:

```text
InventorySystem

provides:
    InventoryComponent

actions:
    pick_up
    drop
    give

events:
    ItemPickedUp
    ItemDropped
    ItemTransferred
```

## 13.1 Single-writer rule

A system may only directly modify components it owns (INV-7). Cross-domain effects travel as
events:

```text
EmploymentSystem  ──WageDue──►  EconomySystem  ──MoneyTransferred──►  balance changed
```

`EmploymentSystem` must never write `BankAccount.balance`. This is what keeps systems
independently installable and removable.

The event that carries a cross-domain effect is normally the requester's own (`WageDue` is
`EmploymentSystem`'s). When the owner of the state cannot depend on the requester — because the
requester already depends on the owner to read its state — the requester instead states a fact in
the owner's vocabulary, under the conditions of §11 (`ARC-26`). Either way, only the owner writes
its components.

## 13.2 Restraint

A System may refuse a person's Actions that other Systems provide, because of a state that it owns: somebody asleep does
nothing until awake (`ARC-414`). A restraint only refuses. It sees the actor and the type of the Action, not the payload and
not the target; what may be done *to* somebody is judged by the System that provides the Action. The kernel asks and knows no
reason. What a restraint refuses must end without an Action of that person.

---

# 14. Controller

A Controller decides what a Person attempts. It is outside the authoritative world.

```text
HumanController
RuleController
BehaviorTreeController
LMController
RLController
ScriptController
```

Within one world simultaneously:

```text
Alice   → human
Bob     → local Qwen
Charlie → cloud model
David   → deterministic NPC
Emma    → RL policy
```

A Controller cannot create new interactions (INV-10). It receives `Observation`s (INV-13) and
emits `ActionIntent`s (INV-6). Rebinding a Person's controller at runtime must preserve that
Person's biography, relationships, inventory, and employment (INV-1).

## 14.1 Agenda: derived, not authored

What a Person does next is its Controller's decision, drawn from two sources:
1. **motivation**: the Person's dispositions and fast states (§4.6, kinds ii and iii);
2. **Commitments** (§9.2): a shift, an accepted invitation's time and place, a term of office.

An authored routine is at most a set of Commitments (its punctual parts) and habits (its other parts). It is not an
itinerary the Person must follow. This holds alike for a game and for a headless simulation, because both use the
same Systems and the same Controllers. No client or game-only rule supplies an agenda.

---

# 15. Observation

Controllers must never read arbitrary global world state. The world produces an Observation.

```text
Alice is in Cafe.

Visible:
    Bob
    Cafe counter
    5 customers

Audible:
    Bob says hello

Known from memory:
    Bob cancelled dinner yesterday
```

Which channels exist depends on which perception systems a world enables. Future modules may
include `VisionSystem`, `HearingSystem`, `RumorSystem`, `PhoneSystem`, `InternetSystem`,
`NewsSystem`. The purpose is structural: an omniscient controller must be impossible, not
merely discouraged.

## 15.1 What an Observation contains

```text
Observation
    observer          which Person's view this is
    at                the world time it was taken
    self_location     where the observer itself is
    entities          the entities exposed to it, each with only the
                      components this observer is entitled to
    events            the Events this observer is entitled to have learned of,
                      each optionally with its Wording
    affordances       what this observer may attempt, and the world's answer,
                      each optionally with its Wording
```

**Wording** (`ARC-396`). A perceived Event, an Affordance and the refusal an outcome carries may each carry a
**Wording**: the owning System Pack's plain, factual English sentence about that one fact, offer or refusal, *as this
observer perceives it*, with the entities and quantities it mentions kept as typed references rather than spelled
into the text:

```text
Wording
    text      one line, at most 280 bytes; references written {0}, {1}, …
    refs      in order, each one of:
                entity   { id, as: person | place | organization | item }   named by the reader from what the
                                                                             observer perceived, else
                                                                             "someone" / "somewhere" / "an item"
                kind     item kind id                                         named from the item catalogue
                amount   { value, unit }                                      formatted by the unit's disclosed record
                instant  world time                                           "Day n HH:MM"
                duration seconds                                              "33 minutes"
    rule      optional: the rule that produced the fact or refusal — { provision id, title }
```

The owner of the fact (the System whose vocabulary the event type is), the System that provides the offered
action, or the System that resolved a refused action writes the sentence and its perspective; no Controller, client
or kernel composes domain text (I-FR-1). A reader only substitutes the references, which needs no domain meaning.
A Wording is presentation under `ARC-129`'s rules: it is never a fact, never part of a payload, a digest, a save or
a resume comparison. It is still a language-model Controller's input, so changing one is a prompt change. A fact
with no Wording is the same bytes as before the term existed.

For example, a perceived Person's entry carries, among its components, the `traits` component filtered for
this observer (§4.5): the holder's own observation lists every non-hidden attribute value, and another
observer's lists only the `perceivable` ones, in their `perceived_as` wording. Nothing in the filtered
component can be widened into the rest.

"Structural" means specifically this: an Observation is a **value listing what was exposed**. It
holds no component store, no entity registry, no world handle and no query, so there is nothing
in it to widen. Asking it about an entity it does not list answers *nothing*, and there is no
second call that would answer more. A Controller that was not shown something cannot distinguish
that from the thing not existing, and that asymmetry is the feature (INV-13).

**What a person can do elsewhere** (`ARC-417`). An Affordance speaks of what can be attempted from where the observer
stands. About the places that are the observer's own or in their day (home, workplace, the next part of the day) the Observation
also carries, among the observer's own components, what they can do there, in the words of the Systems that provide it.
It is knowledge, not an Affordance: nothing can be submitted from it, and the act is judged when it is attempted. It is told
to the observer alone, and says nothing of who else lives or works there.

## 15.2 Affordance: the world's answer about what can be attempted

A Controller or a client still has to know what it may try. A 3D client shows a prompt over the
person the camera is pointing at; a 2D client greys out a menu entry; a language-model controller
is told what is possible instead of guessing. If the Observation did not carry that answer, each
of them would compute it from whatever it could see — which is the duplicated rule logic
[`ENGINEERING_RULES.md`](ENGINEERING_RULES.md) §§8–9 identifies as an architectural failure.

```text
Affordance
    action_type           which action
    target                what it would be directed at, if anything
    available             whether it can be attempted right now
    unavailable_reason    why not, when it cannot
    requirement           the action's SpatialRequirement (§6.2), unevaluated
    payload               the complete request, when the offering system can state one
```

The server computes it; a client renders it. Three consequences follow, and all three are
contracts rather than conventions:

1. **The reason is carried, not just the refusal.** A client told only *that* something is
   unavailable can grey it out; one told `TooFarAway` can say so, and a player who is told
   nothing learns nothing.
2. **No display text but the owner's Wording.** The Affordance names the action type and the target;
   a client maps the type to its own wording, or shows the optional Wording the providing System
   wrote (§15.1), and reads the target's *name* from a component of that target in the same
   Observation. A name is world data and must not be invented by a client, while wording and
   language are presentation and must not be invented by the kernel or by a client.
3. **The requirement travels unevaluated.** A client can show what an action needs — a reach, a
   place — without checking it. Checking remains the server's, in one implementation shared by
   every client (§6.2).

An Affordance that carries a `payload` is a **complete affordance**: the owning System has stated
the exact request it would accept, so a requester — a Controller or a client — may submit it
unchanged, labelled with the Affordance's own action type and target, without knowing the action's
payload shape. Only the owning System makes an offer complete, and the payload cannot be attached
to an offer of another action type. The server still validates whatever is submitted, and a
Controller that submits a complete affordance has not created an interaction: it has attempted one
the world offered, and a world without the owning System offers none (INV-10). An action whose
payload is free-form — an utterance, a position — cannot be offered complete and is attempted by a
requester that knows it by name ([`DECISIONS.md`](DECISIONS.md) `ARC-34`).

---

# 16. World

A World is the composed, running whole: an entity population, a set of enabled systems,
configuration, a clock, an event log, and persistence.

Its declarative definition is a World Pack ([`MODULE_SPEC.md`](MODULE_SPEC.md)). Its runtime is
the authoritative server ([`ARCHITECTURE.md`](ARCHITECTURE.md)).

```yaml
world:
  id: lakewood
  calendar: modern

systems:
  - movement
  - conversation
  - relationships
  - inventory
  - group_activity
  - economy
  - employment

cognition_profile:
  default: local_agents

presentation_profile:
  default: lakewood_realistic

network_profile:
  default: private_server
```

A world's identity is its semantics. Renderer, transport, deployment target, database, and
model provider are all interchangeable around it (INV-14).

---

# 17. Time

A world has one clock, `WorldTime`: whole simulated seconds from the world's epoch. Four terms say how
it relates to real time ([`DECISIONS.md`](DECISIONS.md) `ARC-67`). They are not synonyms of one another,
nor of `Process` or `Event`.

```text
calendar time   WorldTime. Every Event, every Process wake-up and every Observation is stamped in it;
                dates, the sun, weather, routines, shifts and wages are functions of it, and so is
                walking: a walk is movement's Process, one stride per world second at the walker's
                speed (ARC-391). A System Pack gives it a meaning (a calendar pack says which date an
                instant is); the kernel does not.
embodied time   real (wall-clock) time as a body experiences it: how long a line takes to type, how
                long an animation or a physics impulse plays, how fast a player's keys move them. NOT a
                world quantity: no Event, Component, Process or rule carries it. It exists only as the
                cadence at which embodied inputs reach the server.
time scale      world seconds per wall second while a hosted world runs (an integer ≥ 1). Host pacing,
                not world state.
paused          the host pacing state in which world seconds do not pass. Not world state.
```

Rules that follow:

1. No System Pack, Controller decision or Event depends on the time scale or on paused. Only the host
   and the clients see them.
2. A per-request rule — a `move`, an impulse, a spoken line — is resolved at the instant its
   `ActionIntent` arrives, so the time scale cannot reach it.
5. Walking is calendar time (`ARC-391`, reversing `ARC-67` item 2 for walking): the same world, seed and
   requests give the same walk durations in every host. At time scale *s* a walk is therefore drawn *s*
   times faster on screen; no rule reads *s* to correct it.
3. Headless `run` has no time scale: it advances calendar time as fast as the machine allows.
4. A calendar's local midnight is every multiple of 86 400 s from instant 0, the convention every
   calendar-driven pack shares.
