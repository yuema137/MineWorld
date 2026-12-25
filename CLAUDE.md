# CLAUDE.md: working on MineWorld with a coding agent

This is the onboarding guide for coding agents, and for the people who direct them. It explains what
MineWorld is, where things live, how to build and check a change, and the rules a change is reviewed
against. It applies to every agent, whatever its provider; [`AGENTS.md`](AGENTS.md) points here.

**What do you want to do?**

| Task | Start here |
| --- | --- |
| Build a world from a description, without changing the framework | [`docs/onboarding/ONBOARDING.md`](docs/onboarding/ONBOARDING.md) |
| Learn world-building step by step | [`docs/guide/`](docs/guide/README.md) |
| Play in a world as an agent | [`clients/agent`](clients/agent/README.md) |
| Run simulations without graphics | [`docs/HEADLESS_INSTALL.md`](docs/HEADLESS_INSTALL.md) |
| Write a new pack, or fix or extend the framework | read on |

---

## 1. What this project is

> **MineWorld is an open-source framework for building persistent, modular living game worlds.**
>
> Worlds are composed from independent entities, simulation systems, controllers, and
> presentation layers rather than implemented as monolithic games.

```text
Simulation creates reality.
Controllers propose actions.
Presentation observes reality.
```

MineWorld is infrastructure, not a game and not a demo to fork. The extension model is
`install modules → compose world → configure → run`, never `fork source → edit game code`.

A world with every language model removed must remain a valid MineWorld world.

The top-level acceptance criterion for the whole project:

> **The framework must demonstrate that materially different games can be constructed by
> composing the same core entities with different independently installable interaction
> systems, without modifying the kernel.**

**One action, end to end.** A client or a controller submits an `ActionIntent`. The System that owns that
area of the rules accepts or refuses it. An accepted action is recorded as an `Event`, the owner's state
follows from that event, and everybody who can perceive it receives an `Observation`. A refused action
changes nothing and returns its reason. A 2D player, a 3D player, a rule, a language model and an outside
agent all take this same path.

### Where things live

| Path | What it is |
| --- | --- |
| `contracts/`, `kernel/` | the typed contracts, and the small engine: identity, time, space, events, scheduling, permissions |
| `systems/` | System Packs, one per area of life: `conversation`, `economy`, `sleep`, … ([overview](systems/README.md)) |
| `entities/`, `worlds/`, `presentation/` | content: Entity Packs, World Packs, Presentation Packs |
| `cognition/` | controllers: rule-based, motivated, and language-model (Python) |
| `server/`, `persistence/`, `packages/`, `worldpack/`, `authoring/` | hosting, saves, pack resolution, world loading, authored data |
| `sdk/rust`, `sdk/python` | what pack authors and client programs build on |
| `clients/2d`, `clients/3d-spike`, `clients/agent` | the 2D and 3D reference clients (Godot) and the agent player (Python, MCP) |
| `tools/cli`, `tools/launch` | the `mineworld` command and the game launchers |
| `tests/`, `scripts/` | acceptance tests and test support; the check and CI entry points |
| `docs/`, `docs/decisions/` | specifications, and one record per architectural or dependency decision |
| `.structured-coding/plans/` | design documents of past and current work: history and evidence, not required reading |

Audit the tree before you describe it: this table names the main folders, not every one.

### Specifications, in reading order

[`docs/VISION.md`](docs/VISION.md) ·
[`docs/CORE_CONCEPTS.md`](docs/CORE_CONCEPTS.md) ·
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) ·
[`docs/MODULE_SPEC.md`](docs/MODULE_SPEC.md) ·
[`docs/PACKAGE_FORMAT.md`](docs/PACKAGE_FORMAT.md) ·
[`docs/NETWORKING.md`](docs/NETWORKING.md) ·
[`docs/MVP.md`](docs/MVP.md) ·
[`docs/ENGINEERING_RULES.md`](docs/ENGINEERING_RULES.md) ·
[`docs/ENGINEERING_STANDARDS.md`](docs/ENGINEERING_STANDARDS.md) ·
[`docs/REUSE_POLICY.md`](docs/REUSE_POLICY.md) ·
[`docs/ART_DIRECTION.md`](docs/ART_DIRECTION.md) ·
[`docs/ACCEPTANCE.md`](docs/ACCEPTANCE.md) ·
[`docs/VISUAL_FIDELITY.md`](docs/VISUAL_FIDELITY.md) ·
[`docs/DECISIONS.md`](docs/DECISIONS.md) (records: [`docs/decisions/`](docs/decisions/INDEX.md)).

**Before modifying production code**, read `CORE_CONCEPTS`, `ENGINEERING_RULES`,
`ENGINEERING_STANDARDS`, and the README and contracts of the module you are touching. Read the others
when your change reaches their subject.

## 1.1 The worlds are meant to be played, and to be studied

The player stands inside the world:

```text
enter world → move through space → explore → enter places → encounter people
→ interact → participate in activities → travel elsewhere → keep living there
```

Two reference clients are first-class and permanent: 2D for fast architectural validation, 3D for the
embodied experience. The playable experience must not be reduced to a dashboard, a chatbot framework or a
benchmark.

Headless agent and social simulation is an equal use of the same framework
([`docs/VISION.md`](docs/VISION.md) §1.2). A world must run without either renderer and without any
language model. Human, rule, language-model and other controllers are replaceable without changing a
Person's identity or a world's history. Rules, authority, persistence and observations are shared by
headless, 2D and 3D entry points: do not fork game and research rules, and do not put domain behaviour
into a client.

---

## 2. Documentation law

Documentation is the reviewable artifact that makes the architecture auditable, and it is written
*before* the code it governs.

### 2.1 Documentation audiences

The basename match for `README.md` is **case-insensitive**, at every depth.

| File | Audience | Requirement |
| --- | --- | --- |
| Any `README.md` | Humans | Concise, clear orientation: purpose, mental model, one obvious starting path, links to detail. |
| Every other Markdown file | Coding agents | Complete, precise, unambiguous specifications and instructions. Do not shorten by omitting requirements. |

Rules that follow from that split:

1. A `README.md` never becomes the authority for a design. If a reader must know a rule to implement
   correctly, the rule lives in a specification document, and the README links to it.
2. A specification document never sacrifices completeness for brevity.
3. Terminology is fixed across all documents. `Entity`, `Person`, `Place`, `Item`,
   `Organization`, `Relation`, `Process`, `ActionIntent`, `Event`, `System`, `Controller`,
   `World`, `Component`, `Observation`, `World Pack`, `System Pack`, `Entity Pack`,
   `Controller Pack`, `Presentation Pack`, `Kernel` mean exactly what
   [`docs/CORE_CONCEPTS.md`](docs/CORE_CONCEPTS.md) and
   [`docs/MODULE_SPEC.md`](docs/MODULE_SPEC.md) say they mean. Never introduce a synonym for
   a defined term, and never reuse a defined term for a different concept. Extending the
   ontology is a change to those documents, reviewed as such.
4. When code and specification disagree, that is a defect. Decide explicitly whether the
   code is wrong or the specification is stale, record the decision, and fix one of them.
   Never leave the contradiction unrecorded.
5. English is the authoritative language for all documentation and specifications. Chinese
5. English is the authoritative language for documentation and specifications. A Chinese file is only ever a
   mirror of an English original, named `*.zh-CN.md`, and may never introduce, relax, or amend a requirement.

### 2.2 Design before implementation

Every design and every plan that affects architecture must exist as a document before the
implementation starts, so that it can be reviewed afterwards. This is a hard requirement of
this project, not a style preference.

That includes: module boundaries and ownership, contract shapes, new systems, new pack
types, networking and persistence decisions, and any deviation from a previously agreed
design. "It is in the commit message" and "it is in the conversation" do not satisfy this.

---

## 3. How a change moves

### 3.1 Phases

- **A small fix** (a typo, a clear bug, a missing test): open a pull request directly.
- **Anything substantial** (a new pack, a contract, several commits): agree on the design first. Open an
  issue or a draft pull request that holds the design document (§2.2), and wait for a maintainer to approve
  it before implementing.

An approved design freezes scope, invariants and acceptance criteria. Inside that contract, implement,
validate and iterate freely. If you find that a frozen invariant, a public contract, an ownership boundary or
a material dependency has to change, stop, and bring the evidence and the smallest revision back to the
design discussion.

An agent does not approve its own design and does not merge. Both are decisions of a maintainer.

This repository ships the [`structured-coding`](.claude/skills/structured-coding/SKILL.md) skill, which the
maintainers use to plan and execute substantial work. You may use it. What a pull request needs is the design
document and the evidence, not a particular tool.

### 3.2 Where designs and decisions live

- Design documents: `.structured-coding/plans/<effort>/`. They are tracked in Git, so that a decision can be
  reviewed later by somebody who has only the repository.
- Architectural (`ARC-*`) and dependency (`DEP-*`) decisions: one file each in
  [`docs/decisions/`](docs/decisions/INDEX.md). Read [`docs/DECISIONS.md`](docs/DECISIONS.md) before adding one.
- Older plans record how the project got here. When a plan and a specification in `docs/` disagree, the
  specification binds, and the disagreement is a defect to report (§2.1 rule 4).

### 3.3 Build and check

You need [Rust](https://rustup.rs) (the pinned toolchain installs itself) and, for the Python packages,
[uv](https://docs.astral.sh/uv/). The game clients also need Godot 4.7 and Git LFS; see the
[README](README.md#2-walk-around-in-it-needs-godot-and-git-lfs).

```sh
# see it run: three days of a town, with no graphics, network or language model
cargo run -p mineworld-cli -- run worlds/market-town --headless --seed 7 --days 3 --save ../market-town-run

# while you work: only what you touch
cargo test -p mineworld-weather
cargo clippy -p mineworld-weather --all-targets -- -D warnings
cargo fmt --all --check

# Python packages
uv sync --locked
uv run --locked ruff check sdk/python cognition/lm-controller clients/agent
uv run --locked pyright
cargo build -p mineworld-cli                 # some Python tests drive the real binary
uv run --locked pytest sdk/python            # one package per command

# what CI runs, by layer
uv run python scripts/ci_layer.py --list fast  # print a layer's commands
uv run python scripts/ci_layer.py docs         # documentation-only changes
```

- Start with the smallest check that covers the change, then widen it to the packages that depend on it. The
  full workspace suite is long; CI selects the tests a pull request can reach.
- macOS, Linux and Windows are all supported. Do not assume a path separator, a shell or a case-sensitive
  file system.
- Report a result as `PASS`, `FAIL` or `INCONCLUSIVE`, from what actually ran. A test that did not run is
  not a pass.
- No test may need a live language model or network access. Use deterministic controllers or recorded
  answers.
- Never commit credentials, local paths or personal settings. Personal agent settings belong in untracked
  files such as `.claude/settings.local.json` and `CLAUDE.local.md`.

### 3.4 Review

A pull request says what changed and why, links its design if it has one, lists the exact checks that ran and
their results, and names what was not tested. Keep one concern per pull request; they are squash-merged.

Reviewers look at correctness first, then at ownership and module boundaries, readability, robustness
(explicit errors, invariants, restart behaviour), coupling and size. For a behaviour change, show that its
test fails without the change: a test that cannot fail proves nothing. Fix or name new maintainability debt;
do not hide it. [`docs/ENGINEERING_STANDARDS.md`](docs/ENGINEERING_STANDARDS.md) §32 lists the review
questions.

## 4. Engineering standards are binding

[`docs/ENGINEERING_STANDARDS.md`](docs/ENGINEERING_STANDARDS.md) is the complete, authoritative
engineering policy for all production code, plugins, infrastructure, tests, and AI-assisted
development. Read it before implementing. It is not advisory.

The non-negotiable subset, restated here because every change is reviewed against it; the
document itself governs in every case:

1. **Single ownership.** Every mutable piece of authoritative state has exactly one owning
   system. A system that needs another system's state to change emits an event; the owner
   decides. `EmploymentSystem` emits `WageDue`; only `EconomySystem` moves money.
2. **Kernel ignorance.** The kernel knows identity, components, time, spatial semantics,
   action dispatch, system registry, process scheduling, event sourcing, relationships,
   persistence, networking, permissions, and plugin lifecycle. It does not know what a job
   is, what money is, what romance is, or that people sleep. Those are System Packs.
3. **No leakage across layers.** Renderer concepts never enter simulation contracts.
   LM-provider concepts never enter cognition contracts. Controllers and clients submit
   `ActionIntent`s and never mutate world state. Single-player and multiplayer share one
   server-authoritative path.
4. **Dependency direction.** World Pack → Systems → kernel contracts, one way. A circular
   dependency is an architectural warning, not a detail to route around.
5. **Change amplification test.** Adding a capability should add a module plus contracts,
   registration, and integration tests — not edits to `Person`, unrelated systems, renderer
   internals, cognition internals, or scheduler logic. If it does, stop implementing and
   raise the architecture question.
6. **No God objects.** No `WorldManager`, `GameManager`, `GlobalState`, or type that knows
   rendering, networking, cognition, and domain logic at once.
7. **Strong typing at boundaries.** Named domain types, not `dict`, `map<string, any>`, JSON
   blobs, `Any`, or untyped metadata. Distinct identifier types do not silently interchange.
   Prefer models in which invalid states are hard to represent.
8. **Integration over unit count.** Integration, contract, scenario, and regression tests
   carry the weight. Never write a test whose only assertion is that a getter returns a
   field, a constructor assigns its arguments, an enum lists its variants, or a library works
   as documented. Test observable behavior and events, not internal helper calls.
9. **Real execution.** A feature is validated when it runs in a realistic integration path:
   create world → load system → act → emit → persist → restart → verify. Sample worlds are
   integration fixtures, not demos; major changes are evaluated by running them.
10. **Headless first, deterministic, LM-independent.** The authoritative simulation runs and
    is tested with no renderer. Randomness is seeded and reproducible. Core tests never
    require a live external model; use deterministic controllers or recorded cognition.
11. **No premature abstraction.** Simple implementation → observe the repeated concept →
    define the abstraction. The kernel stays small; complexity goes into optional systems.
12. **No early compatibility debt.** Before a public stable contract exists, a wrong
    interface is changed cleanly rather than wrapped in adapters.
13. **Agents do not optimize for volume.** Not files changed, not tests added, not
    abstractions introduced, not lines generated. Before substantial implementation:
    identify the owning module, the affected contracts, the integration points, whether an
    existing abstraction already covers this, and surface architectural holes instead of
    patching around them.
14. **Semantic space is not render geometry.** The simulation knows `Cafe.Counter`; a client
    knows `(x, y, z)`, a navmesh point, or an animation anchor. Continuous local movement and
    higher-level travel are two scales of one spatial model — never collapse movement into
    renderer-local physics alone, nor into teleportation between place names. `MoveIntent`,
    the travel `Process`, authoritative spatial state, and rendered movement stay four distinct
    things ([`docs/ENGINEERING_RULES.md`](docs/ENGINEERING_RULES.md) §§5–6).
15. **Spatial requirements belong to System contracts, and clients only report intent.** An
    action declares whether it needs the same `Place`, an interaction radius, line of access, or
    an available target; `send message` and `apply for remote job` declare that they do not. A
    client detects "player pressed interact while targeting Alice" and sends an intent; the
    server answers with the resolved action or with `Unavailable`, `Busy`, `TooFarAway`,
    `PermissionDenied`, `NoSupportedInteraction`. A rule evaluated in a renderer is a defect
    ([`docs/ENGINEERING_RULES.md`](docs/ENGINEERING_RULES.md) §§4, 7–9).

16. **Reuse before reinvention.** Before building any substantial infrastructure component,
    check whether a mature library already solves it, and prefer: adopt → adapt behind a
    MineWorld interface → extend → build our own. Never adopt a dependency merely because it
    exists, and never force MineWorld inside a framework's execution model — world state,
    system ownership, network authority, plugin contracts and persistence semantics stay under
    MineWorld's control. Commodity infrastructure (SQLite, HTTP/WebSocket, TLS, serialization,
    rendering, physics, navigation, containers, model serving) is reused, not rebuilt. Both
    adopting a substantial dependency **and** rejecting one in favour of our own code require a
    short record in [`docs/decisions/`](docs/DECISIONS.md); "writing it ourselves feels
    cleaner" is not a reason. Prototype before committing to anything large
    ([`docs/REUSE_POLICY.md`](docs/REUSE_POLICY.md)).

Two questions gate every spatial or interaction contract before it merges: can it support a
Minecraft-like embodied 3D client without redesigning the kernel, and can both the 2D and 3D
clients use the capability without duplicating game logic? A "no" to either sends the design
back ([`docs/ENGINEERING_RULES.md`](docs/ENGINEERING_RULES.md) §§11–12, §22).

Every substantial design review also asks both halves of the reuse question: are we reinventing
a mature wheel, and are we forcing an existing wheel where it does not fit?

Size thresholds are review triggers, not mechanical rules: a function past ~50 lines is
questioned and past ~100 is a strong warning; a file past ~500 lines is reviewed and past
~800 is a strong warning. Do not shatter code into meaningless fragments to satisfy a
number — the goal is conceptual locality.

Stop and raise an architecture review when the symptoms in §30 of the standards appear
repeatedly. They are architectural evidence, not style complaints.

**Behaviour emerges; it is not patched in** ([`docs/ENGINEERING_RULES.md`](docs/ENGINEERING_RULES.md) §23).
When people in a world behave oddly, do not add a reminder, a special case or a target rate. Fix what they
can perceive, what they need, or the rules of the world, and make every effect visible to the person it
touches.

---

## 5. Languages, and where language models belong

Rust by default for the kernel, systems, persistence, networking and server; Python for cognition,
language-model integration and client programs; engine-native code only inside presentation adapters;
TypeScript only for web clients and admin tooling
([`docs/ENGINEERING_STANDARDS.md`](docs/ENGINEERING_STANDARDS.md) §3).

A language model is one optional controller among several. Build and prove a capability with deterministic
controllers first: a model attached early gives the illusion of progress while the infrastructure is still
missing.

---

## 6. Before your first edit

1. Read this file, then the documents §1 asks for.
2. Check the branch, its status and recent history, and look for an open issue or pull request on the same
   subject.
3. Find the module that owns the behaviour, and read its README, its contracts and its tests.
4. Decide whether the change needs a design first (§3.1).
5. Read the real source before proposing changes to a file or function. Never invent structure.
6. Make the smallest change that solves the problem, with a test that fails without it.
