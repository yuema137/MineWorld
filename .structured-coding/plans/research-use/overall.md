# Overall — Research use: headless social simulation on the same world framework

**Effort ID:** `research-use`
**Lifecycle:** `DRAFT — AWAITING OPERATOR AGREEMENT`. This is overall planning only. It authorizes no step,
PR or code.
**Authority:** this document becomes the top-level plan for the effort once the operator agrees to it.
Step documents refine it and PR documents refine those. A lower document never silently overrides this
one. Until the operator agrees, it is a proposal.
**Repository:** `/Users/yuema137/MineWorld`. Drafted in worktree
`/Users/yuema137/mineworld-worktrees/plan-research-use`, branch `docs/plan-research-use`, audit base
`origin/main @ 61712a3e` (2026-12-05).
**Author:** a delegated Claude subagent (overall-planning lane) for the primary coordinator, 2026-12-05.
**Revision:** r2, 2026-12-05. It applies the operator's framing and the operator's scope correction (§1.1).
r1 proposed requirements for calibration, validation, per-pack realism manifests and research ethics; r2
removes them as platform requirements (§1.3).
**Relation to MVP-0:** the effort starts **after** the MVP-0 operator trial. It does not reorder, delay or
re-scope any MVP-0 step or PR ([`../mvp0/overall.md`](../mvp0/overall.md) §7). §6 lists the MVP-0 work
that already serves it.

Binding specifications, which this plan must not contradict:
[`docs/VISION.md`](../../../docs/VISION.md) (§1.2 above all) ·
[`docs/CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) ·
[`docs/ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md) ·
[`docs/MODULE_SPEC.md`](../../../docs/MODULE_SPEC.md) ·
[`docs/PACKAGE_FORMAT.md`](../../../docs/PACKAGE_FORMAT.md) ·
[`docs/MVP.md`](../../../docs/MVP.md) ·
[`docs/ENGINEERING_STANDARDS.md`](../../../docs/ENGINEERING_STANDARDS.md) ·
[`docs/REUSE_POLICY.md`](../../../docs/REUSE_POLICY.md) ·
[`CLAUDE.md`](../../../CLAUDE.md)

---

# 0. The answer in brief

1. **The framing.** Social simulation and games differ in two ways. Simulation does not need
   visualization. Simulation also needs different interaction mechanisms, because a game does not have to
   be realistic. MineWorld already separates the authoritative backend from presentation, and a world
   already chooses its own mechanisms. That separation and that choice serve both uses at once (§2).
2. **What the platform guarantees.** Compatibility and composability. A researcher can express any
   setting, swap it, seed it, reproduce it and observe it. The platform does **not** guarantee that a
   setting matches the real world. That is the researcher's responsibility (§1.3).
3. **What already exists.** The platform already has:
   - headless, seeded, byte-reproducible runs (`mineworld run --headless --seed N --days N`);
   - an append-only fact log, replayed under verification (`persistence/`);
   - System Packs composed per world;
   - typed, bounded, scoped parameters with per-pack reference lists (the World's Interaction List,
     `MODULE_SPEC.md` §4.2);
   - replaceable Controllers per Person (`decisions.yaml`);
   - recorded cognition (`ARC-58`).
4. **What is missing.** Five things are missing:
   - an **experiment layer** above single runs: arms, sweeps, replicates, a run manifest and resume;
   - **dataset export**: tables, panels and networks in standard formats;
   - a clear **rule for swapping a mechanism**: when a parameter profile suffices, and when a separate pack
     is needed (§2.3 and the gap of §5.2 G-5);
   - **longitudinal expressibility**: multi-year horizons, and people who enter and leave a running world;
   - **scale** beyond the 12 Persons of today's largest world.
5. **The first milestone.** RM-1 is a reproducible parameter-sweep experiment on Market Town, run headless
   with no language model. It sweeps an existing policy lever and exports a person-day panel. It needs only
   tooling above the kernel (§7).

---

# 1. The effort, its outcome and its limits

## 1.1 Operator statements (2026-12-05, translated by the primary coordinator)

**S-1, the requirement:**

> Long term, this is both a virtual-world game platform and a social simulation platform. What
> distinguishes us from traditional persona benchmarks is that we can model how people evolve, and how
> people interact with other people, with society, with institutions and all kinds of mechanisms. Eating,
> shopping, working, these mechanisms are very important. We want dual usage: social scientists should be
> able to use this for simulation.

**S-2, the framing:**

> Social simulation differs from virtual games in two ways. Social simulation doesn't need visualization.
> And games and social simulation need different interaction mechanisms, because games don't need to be
> realistic. Our world's backend/frontend separation and freely selectable mechanisms happen to serve both
> at once.

**S-3, the scope correction:**

> The platform is only responsible for being compatible with different settings. Ensuring that a setting
> matches the real world is NOT our job. Don't expand scope blindly.

This effort also implements these earlier binding statements:

- `VISION.md` §1.2: the operator clarification of 2026-11-23, that games and simulation share one world
  framework;
- `VISION.md` §7: long-term scope, with institutions as System Packs;
- `CLAUDE.md` §1.1.

## 1.2 Observable outcome

When the effort is complete, a researcher who has never contributed to MineWorld can:

1. **Express a setting.** They compose a World Pack from System Packs and Controllers, choose a parameter
   profile or an alternative pack for each mechanism, and supply their own people and data. They edit no
   framework code.
2. **Define an experiment.** One file names a base world, arms that differ only in declared parameters,
   installed packs or Controller assignment, the seeds and replicates, the horizon and the outputs.
3. **Run it headless** in parallel, with no renderer and, if they choose, no language model, and resume it
   after an interruption.
4. **Reproduce it.** Re-running a manifest yields a byte-identical fact log on every supported platform. An
   LLM run replays from its recorded cognition with no model.
5. **Observe it.** They receive event tables, a person-period panel and relation networks with a codebook,
   in formats that load in pandas or R without MineWorld installed.
6. **Run long and large.** Persons who live through simulated years, and who enter and leave the world,
   are expressible. Worlds of about a thousand Persons run within a measured time budget.
7. **Open the same world in a renderer.** A 2D or 3D client can join the world as an optional observer or
   player, with no change to its rules.

## 1.3 Non-goals and out of scope (S-3)

Out of scope. These are the researcher's responsibility, not the platform's:

- **Matching reality.** The platform does not calibrate, validate or certify that any setting, pack or
  parameter matches real data, and it makes no predictive claim.
- **Per-pack realism or provenance declarations.** The platform defines no calibration manifests and no
  research-mode refusal of uncalibrated mechanisms. A researcher records where their data and parameters
  come from in their own World Pack or paper. The run manifest records which files were used and their
  hashes (R-2.1). It does not record whether they are true.
- **Statistical analysis, sensitivity analysis, plotting, model-description write-ups** (for example
  ODD). The researcher does these in their own tools. The platform supplies an explicit run list and the
  data.
- **Ethics approval, consent and participant recruitment** for studies with human participants. The
  platform documents what it logs (§3.6). Running a study is the researcher's responsibility.
- **Representativeness of LLM-driven people.** The researcher judges it. The platform pins and records
  which model was used (R-2.2).

Our own reference packs keep their cited, realistic defaults: the ATUS rhythm in
`cognition/motivated/data/atus-a3-2025.tsv`, ACS and NHANES in `entities/populations-us/`, and the BLS and
USDA food prices of FE-b. These follow the operator's existing realistic-defaults rule for **our default
content**. They are not a platform guarantee, and no research feature depends on them.

Not done in this effort:

- No change to MVP-0 scope or order.
- No research-only rule path. A study's world composes the same Systems a playable world does
  (`VISION.md` §1.2).
- No kernel growth for research concepts. Experiments, arms, panels and instruments are tooling terms. If a
  step cannot be built without a kernel edit, that is an architecture review (`VISION.md` §2.7).
- No catalogue of institution packs (labour market, housing, taxes) as platform deliverables. These are
  content. Each one is its own effort when a world needs it (Q-RU-6). This effort proves only that such
  mechanisms are expressible and swappable.
- No hosted service and no paid model calls.

---

# 2. Central framing: one backend, optional observers, mechanisms chosen per world

## 2.1 Headless is the primary research mode; renderers are optional observers

This is already the architecture. The work here is to state it for research use and to keep it true:

- The authoritative simulation runs and is tested with no renderer (`CLAUDE.md` §4 item 10). `mineworld run
  --headless` has no network, no renderer and no model (`MODULE_SPEC.md` §8.1).
- Presentation observes reality (the three-line slogan, `VISION.md` §1.1). A client is a detector, in the
  particle analogy of `PACKAGE_FORMAT.md` §1 and `VISION.md` §7.5. It receives Observations and submits
  ActionIntents. It never evaluates a rule (`CLAUDE.md` §4 item 15).
- Consequence for research: an experiment never requires a Presentation Pack, an Asset Pack, a far field
  or a client build. A research World Pack may ship with none of them (`VISION.md` §1.2: "does not promise
  that every research World Pack ships visual assets").
- Consequence for play: the same World Pack can still be hosted (`mineworld server`). A 2D or 3D client
  then joins as an observer or a player. A researcher can watch a run, or put a human participant in it,
  without a second implementation.
- **Invariant for every step (I-RU-1):** no research feature may need a renderer, and no research
  measurement may be computed in a client. A research tool reads facts, snapshots and saves. A client reads
  Observations.

## 2.2 Different settings fill the same mechanism; alternatives, not forks

A game wants mechanisms that are fun and legible. A study wants mechanisms that follow the researcher's
model of reality. Both are **choices composed per world**, never copies of the rules. MineWorld already
offers four levels of choice, from lightest to heaviest. Each is grounded in an existing contract:

| Level | What changes | Existing contract | Example in the tree |
| --- | --- | --- | --- |
| L1 Parameter values | the numbers a pack reads | parameter blocks in the World's Interaction List, each field typed and bounded by its pack, scoped by `actor`/`target`/`place`/class and by region (`MODULE_SPEC.md` §4.2; `ARC-63`, `ARC-64`) | `configure/needs.yaml` rates; `configure/employment.yaml` `deduction_enabled`, `per_late_minute` (`ARC-287`) |
| L2 Named profiles of one pack | a coherent set of rules, parameters and consequences, chosen by name | **reference lists**: each pack compiles `default` and may ship named lists; a world section says `extends: <list>`, in chains of at most four (`MODULE_SPEC.md` §4.2 "reference list", precedence rules) | the Geant4 physics-list analogy, `VISION.md` §7.5; `ARC-63` |
| L3 Named choices inside one pack | a pluggable function behind a typed name | **extension catalogs**: a named-choice bound over a catalog that other packs may extend (`MODULE_SPEC.md` §4.2, "A bound is a value") | `relationships`' `familiarity_decay` curves (`ARC-62`, `ARC-86`); decision models per seat in `decisions.yaml` (`MODULE_SPEC.md` §5.1) |
| L4 A different pack | different owned state, actions or facts | System Pack composition in `world.yaml` `systems:` (`MODULE_SPEC.md` §3), with installation through `systems/installed/` or an out-of-tree pack (§3.2) | Social Café vs Market Town (`AC-1`); `sleep` absent while `needs` is present (`configure/needs.yaml` `restore`) |

The same choices exist on the Controller side. `rule`, `motivated` and LM Controllers are alternatives for
each Person (`decisions.yaml`, `--seat-model`). A study can use a researcher-written decision model without
touching any System.

**Invariant (I-RU-2):** a "realistic" and a "stylized" variant of a mechanism are both ordinary
compositions: different values (L1), different profiles (L2), different catalog entries (L3) or different
packs (L4). Neither is privileged by the platform, and neither is a fork of the other's code.

## 2.3 When a profile suffices and when a separate pack is warranted

This is the decision rule proposed for every pack design. It is recorded in RU-0 (§7) as a `MODULE_SPEC.md`
§3 note, if the operator agrees.

Use a **profile (L1 to L3) of one pack** when all of the following hold:

1. The variants own the **same state**: the same Components, the same meaning of each field.
2. They provide the **same actions** and emit the **same fact types**, so that dependents, exports and
   clients are unaffected. Variants may differ in which actions are permitted (Interaction List rules).
3. The difference is in numbers, thresholds, permissions, audiences, or the choice of a function with a
   fixed signature.

Examples of profiles:

- hunger rising faster in a survival game;
- wage deduction on or off;
- a gentler or harsher relationship decay curve;
- shop price modifiers during a happening.

Use a **separate pack (L4)** when any of the following holds:

1. The variant needs **state the other does not have**. Example: a stylized "coins and shops" economy
   compared with one that has credit, debt and interest.
2. It needs **actions or facts the other does not have**. Example: job applications and dismissals
   compared with today's employment, where jobs are fixed at genesis.
3. Expressing it as a profile would put **mode switches in the code**, such as `if realistic { … }`
   branches. Those switches are the fork that I-RU-2 forbids, hidden inside one crate.
4. The variant's dependencies differ. Example: one variant needs `calendar` and the other does not.

**Additive packs before replacing packs.** Where possible, a richer mechanism is added beside a simpler one
and reacts to its facts. It should not replace the simpler pack. Example: a labour-market pack that posts
vacancies and states hires, while `employment` stays the owner of `Employment`. This follows the
movement → presence precedent: one pack decides, the other owns (`ARC-26`).

When **replacement** is unavoidable, the current contracts limit it. G-5 in §5.2 states the limit, and
Q-RU-4 asks the operator about it.

## 2.4 What the platform must guarantee for any setting

These are the platform's obligations. They hold for every combination of L1 to L4 and every Controller
choice, and each one is tested in this effort:

| Guarantee | Meaning | Today |
| --- | --- | --- |
| **Expressible** | A setting is a World Pack plus packs plus a decision list. No framework edit is needed. | Yes for L1–L4 within the limits of G-5 and G-6 |
| **Swappable** | An experiment arm can change any L1–L4 choice or any Controller assignment and stay valid, or be refused before running with the exact key and bound | Validation exists (`mineworld validate`); arms do not (G-1) |
| **Seeded** | Every random draw comes from the run's seed by a documented rule | Yes (`ARC-23`, integer draws; `--seed`) |
| **Reproducible** | The same manifest gives the same facts, byte for byte, on macOS, Linux and Windows. LLM runs replay from cassettes. | Facts yes (`ARC-30`, `mineworld replay`); no manifest (G-2) |
| **Observable** | Every fact and every pack-owned state can be exported as data with a codebook, without a renderer | Only per-Person CLI views (G-3) |

---

# 3. Requirements

Each requirement has an ID `R-x.y`. "Must" is binding once this overall is agreed. "Should" is a
recommended default for the step design.

## 3.1 Experiment definition (R-1)

- **R-1.1 Experiment file.** An experiment is one typed YAML file outside the World Pack. It names:
  - the base World Pack, by path and content hash;
  - its pack roots;
  - the horizon, in days, or in years converted by the world's calendar;
  - the arms, the seeds, the replicates and the exports.
- **R-1.2 Arms.** An arm is a named set of overrides of exactly these kinds:
  - (a) Interaction List section content, including `extends` of a named reference list (L1, L2, L3);
  - (b) decision-list content and per-seat models, so Controller assignment can be a treatment;
  - (c) enabling or disabling System Packs (L4), only where the world validates both ways.

  Every arm is validated by the same loader as `mineworld validate` before any run starts. One invalid arm
  refuses the whole experiment, naming the arm, the key and the bound.
- **R-1.3 Designs.** The file supports two kinds of design:
  - full factorial grids and explicit lists, with BehaviorSpace / Mesa `batch_run` semantics (§4);
  - **an imported design file**: a researcher-generated table of parameter rows, for example a Sobol or
    Latin-hypercube sample from their own tool.

  The platform does not include samplers.
- **R-1.4 Seeds and replicates.** Each (arm, replicate) pair gets a recorded seed, given explicitly or
  derived from one master seed by a documented rule. By default every arm uses the same seed list (common
  random numbers).
- **R-1.5 Resolved plan and resume.** The runner first writes the fully expanded run list. Running the
  experiment means executing that list. An interrupted experiment resumes by skipping each run whose
  manifest and outputs verify. The run list is also the interface to external schedulers such as Slurm
  arrays or GNU Parallel.
- **Evidence:** 3 arms × 5 replicates resolve to 15 runs. A run killed mid-way resumes. An out-of-bounds
  override is refused before any run.

## 3.2 Reproducibility and provenance of the run (R-2)

- **R-2.1 Run manifest.** Each run writes a manifest with:
  - the build: git commit, dirty flag, `SAVE_FORMAT` (`persistence/src/format.rs`);
  - the platform;
  - every pack's id, version and hash (`mineworld packs resolve`);
  - the resolved Interaction List (`mineworld interactions --json`);
  - the resolved decision list (`mineworld decisions --json`);
  - the arm's overrides, the seed and the horizon;
  - the world instance id (the persistence `Manifest`);
  - the final revision, the fact count and a fact-log fingerprint;
  - the hash of every data file the world read and of every export written.

  The manifest records **what was used**, not whether it is realistic (§1.3).
- **R-2.2 LLM runs.** The manifest pins the backend, the model identifier, a revision or digest where the
  backend exposes one, the decoding parameters, the prompt-template version and the memory policy. The run
  records a cognition cassette (`ARC-58`; `cognition/lm-controller` modes `record`/`replay`). Replaying from
  the cassette needs no model and no network. A model without a revision is marked `unpinned`.
- **R-2.3 Cross-platform check.** An LM-free manifest re-run on macOS, Linux and Windows yields the same
  fingerprint.

## 3.3 Observation and export (R-3)

Measurement happens **outside** the running world: from saves, snapshots or replay, by tooling. No in-world
Controller becomes omniscient (`CORE_CONCEPTS.md` §15), and I-RU-1 holds.

- **R-3.1 Event tables.** There is one table per fact type, with typed columns: instant, revision, cause,
  actor, target, place and payload fields. There is also an entity table. The export streams block by
  block, as persistence already reads sealed blocks (`ARC-89`).
- **R-3.2 Panels.** Person-period panels (and organization-period panels) are taken at a declared cadence.
  Each **pack owns the measurement of its own state**: it declares named, typed, unit-bearing measures,
  just as it declares its parameters. The exporter therefore never reaches into a pack's state. Values come
  from snapshots or replay to the measurement instant. Long format is primary.
- **R-3.3 Networks.** Waves of `knows` edges with familiarity and regard, and interaction edges per period
  (who spoke, traded or worked with whom).
- **R-3.4 Subjective data is labelled.** World truth and Controller memory stay distinct (INV-4,
  `CORE_CONCEPTS.md` §5). Memory exports (`mineworld perceived`, memory inspect from S28-e) are labelled as
  subjective. A Controller-side questionnaire interface is conditional (Q-RU-7).
- **R-3.5 Formats and codebook.** Apache Parquet is primary and CSV is the fallback. The codebook is
  generated from pack declarations and `docs/reference/schema/*.json`: each column's type, unit (for
  example minor currency units per `configure/economy.yaml`) and owning pack. There is one row of run-level
  aggregates per run.
- **Evidence:** RM-1's panel opens in pandas and in R without MineWorld. Exporting a 300-day save stays
  within a stated memory bound.

## 3.4 Longitudinal expressibility (R-4)

The operator's differentiator is people who evolve inside mechanisms. The platform's job is to make that
**expressible**. Shipping a realistic life-course model is not its job.

- **R-4.1 Horizons of years.** Runs of 10 simulated years keep the save size bounded (`ARC-81`, `ARC-89`,
  F-SAVE-1) and keep the export streaming.
- **R-4.2 Entry and exit.** A pack can bring a Person into a running world (birth, arrival) and take one out
  (death, departure). The Person stays in history, because world truth never forgets (`CORE_CONCEPTS.md`
  §5.3). The kernel can create and destroy entities. Whether a System can do so mid-run through the
  pipeline is audit item A-1 (§5.2).
- **R-4.3 Changing state.** Pack-owned state that changes over a life is expressible: wealth (`economy`
  wallets), relations (`relationships`), traits (`attributes` already states `trait-changed`), employment,
  needs and energy. A new kind of state, such as skills, health or housing, is a pack written by whoever
  needs it, under §2.3.
- **R-4.4 Biography at length.** `mineworld biography` and the life-event export work across years.
- **Evidence:** a minimal test pack makes Persons arrive and depart over a 10-year headless run. The run
  replays, and the export shows each Person's tenure.

## 3.5 Scale and throughput (R-5)

- **R-5.1 Expressing large worlds.** A World Pack of N Persons can be produced without N hand-written
  files. This builds on the attribute sampler (S30-d) and `tools/worldgen/tile.py`. The tiler's blocks are
  disconnected today (S28-g G-1), so the generated world must have connected places. The people, profiles
  and data are the researcher's.
- **R-5.2 Measured targets.** The baseline is `social-cafe`, 12 Persons × 300 days, 8.4 s in memory
  (`ARC-30`). The proposed target is 1 000 Persons × 365 days with rule or scored Controllers in ≤ 1 h on one
  laptop core, on each platform (Q-RU-5). The target is fixed only after RU-5 measures it.
- **R-5.3 Parallelism.** Runs proceed in parallel processes first. Parallelism within one world comes only
  if measurement shows it is needed and determinism holds.
- **R-5.4 LLMs at scale.** The platform does not assume that LLM Controllers for thousands of Persons are
  affordable. Mixed assignment (R-1.2b) and the LM social layer pattern (#615) are the levers. An archetype
  strategy (Chopra et al. 2024) would be a Controller Pack.

## 3.6 Participants and logged data (R-6)

The platform needs only the following. Everything else is the researcher's (§1.3).

- **R-6.1 Mixed Controllers.** Rule, scored, LLM, human (through a 2D or 3D client) and external-agent
  (MCP, S27) Controllers are mixed in one world on one authoritative path (INV-1). A Controller change
  keeps the Person and its history (`VISION.md` §1.2). The manifest logs each Controller's tenure.
- **R-6.2 What is logged is documented.** A human participant's intents and speech are world truth in an
  append-only log. A short specification states this, along with what export does. Export uses
  pseudonymous Person identifiers on request. Deleting data means destroying the save.
- **R-6.3 Our own documentation makes no realism claims.** Research-facing documents say what the
  platform guarantees (§2.4) and nothing more.

---

# 4. Differentiation and reuse

These facts were read on 2026-12-05 from the cited sources. This is an orientation, not a full audit. Each
adoption still needs its own `DEP-` record (`CLAUDE.md` §4 item 16).

| Platform | What it is | How MineWorld differs | Verdict |
| --- | --- | --- | --- |
| Generative Agents / Smallville (Park et al. 2023, arXiv 2304.03442) | 25 LLM agents in a sandbox town | Smallville's world and agent are one program, and its behaviour needs the model. MineWorld runs with every model removed and replays byte for byte. | Reference only (`DEP-46`) |
| Generative Agent Simulations of 1,000 People (Park et al. 2024, arXiv 2411.10109) | Agents built from interviews with 1 052 people. They reproduce General Social Survey answers about 85 % as well as the people themselves did two weeks later. | Measures how faithfully a persona answers a survey. It has no world and no time. | The persona-benchmark contrast S-1 draws |
| Silicon samples (Argyle et al. 2023, *Political Analysis* 31); PersonaHub (Ge et al. 2024, arXiv 2406.20094) | LLM personas that emulate survey responses or generate data | No world, no time, no institutions | Contrast only |
| AgentSociety (Piao et al. 2025, arXiv 2502.08691) | Over 10 000 LLM agents with needs and motivations in urban, social and economic spaces. MQTT-distributed. Experiments on polarization, UBI and hurricane shocks. | The closest peer. Its runtime needs LLMs. MineWorld has an integer, seeded, replayable fact log, LM-optional Controllers, swappable mechanism packs, and playable clients on the same rules. | Interoperate at the dataset level. Its experiments are examples a researcher could express. Do not adopt its runtime. |
| OASIS (Yang et al. 2024, arXiv 2411.11581) | A simulator of X and Reddit with up to 1 M agents | Platform-specific feeds rather than a place-based world | Reference for a possible feed pack |
| Concordia (Vezhnevets et al. 2023, arXiv 2312.03664) | Generative agent-based modelling. An LLM Game Master resolves actions. | The model-referee design inverts MineWorld's authority, and there is no seeded replay (`DEP-46`). | Candidate Controller adapter only (Q-RU-8) |
| Sotopia (Zhou et al. 2024, ICLR, arXiv 2310.11667) | Scored social-goal episodes (90 scenarios) | Episodes have no persistent consequence | Reference only |
| Project Sid / PIANO (Altera.AL 2024, arXiv 2411.00114) | 50–1 000 LLM agents in Minecraft | The rules are the game's, not composable mechanisms, and behaviour needs models | Reference only |
| AgentTorch, LLM archetypes (Chopra et al. 2024, arXiv 2409.10568) | Population-scale models that query the LLM once per archetype | A population tensor rather than individual lives | Adapt as a Controller strategy (R-5.4) |
| Mesa 3 (ter Hoeven et al. 2025, JOSS 10(107) 7668) | A Python ABM library with `DataCollector` and `batch_run` | No authority, persistence or embodiment | **Interoperate**: export shapes compatible with its model and agent tables, and `batch_run` semantics. Do not embed its scheduler (`ARC-72`). |
| NetLogo BehaviorSpace (Wilensky 1999) | Sweeps, repetitions, run numbers, parallel runs | — | **Borrow the semantics** for R-1.3 |

What MineWorld offers that the others do not: one authoritative, replayable world in which **the
mechanisms themselves are swappable per experiment arm** (§2.2), whatever the Controllers are, and the same
world stays playable.

**Reuse proposals for the steps:**

- **Adopt** Apache Arrow and Parquet (Rust `arrow`/`parquet`, Apache-2.0) for export.
- **Adapt** BehaviorSpace and `batch_run` semantics behind the experiment file.
- **Interoperate** with external schedulers through the run list.
- **Do not build** samplers, statistics, plotting or notebooks.
- **Reject** an LLM-referee engine as the runtime (`DEP-46`).

---

# 5. Fit with the architecture (audit at `origin/main @ 61712a3e`)

## 5.1 Already supported

| Capability | Where |
| --- | --- |
| Headless, seeded, byte-reproducible runs | `tools/cli/src/run.rs`; `mineworld run … --headless --seed N --days N [--save] [--decisions] [--seat-model]` (`MODULE_SPEC.md` §8.1); `ARC-30` |
| Fact log, journal, snapshots, verified replay, sealed blocks | `persistence/` (`format.rs` `SAVE_FORMAT = 4`, `replay.rs`, `block.rs`); `mineworld replay`, `mineworld inspect` |
| Mechanism choice at four levels | `MODULE_SPEC.md` §3 (System Packs), §4.2 (Interaction List, reference lists, extension catalogs), §5.1 (decision models); `systems/installed/` |
| Pack identity and requirements | `PACKAGE_FORMAT.md` §5.0 (`id`, `version`, `type`, `mineworld`, `license`, `provenance`; `requires:` resolution `ARC-54`) |
| Replaceable Controllers, recorded cognition | `decisions.yaml`; `cognition/rule-controller`, `cognition/motivated`, `cognition/lm-controller` (`ARC-58`); MCP adapter (S27) |
| World truth, biography and memory kept apart | `CORE_CONCEPTS.md` §5; `mineworld biography`, `mineworld perceived` |
| An existing policy lever | `configure/employment.yaml` (`deduction_enabled`, `per_late_minute`, `cap_per_shift`, `grace_minutes`; `ARC-287`); `configure/economy.yaml` `price_modifiers` (`ARC-88`) |
| Generated schemas | `docs/reference/schema/*.json` and `docs/reference/interaction-list.md` (`mineworld reference`) |
| Large-world starting points | attribute sampler (S30-d); `tools/worldgen/tile.py` |

## 5.2 Gaps

| ID | Gap | Evidence | Step |
| --- | --- | --- | --- |
| G-1 | No experiment layer: no arms, replicates, run list or resume | CLI surface, `MODULE_SPEC.md` §8.1 | RU-2 |
| G-2 | No run manifest beyond the save's own `Manifest` | `persistence/src/format.rs` | RU-1 |
| G-3 | No tabular export. `biography`, `perceived` and `inspect` are views for one Person or the tail of the log. | `docs/reference/cli.md` | RU-3 |
| G-4 | Packs declare what they disclose to holders, but no measures for researchers | `systems/*/README.md` (`discloses`) | RU-3 |
| G-5 | **Whole-pack replacement is constrained.** An event type's owner is the pack that declares it (`ARC-26`), and dependents name packs by id (for example `employment` "depends on inventory, presence"). One build holds one pack per id (`systems/installed/`, `ARC-54`). A replacement for a pack that other packs depend on therefore cannot coexist with the original in one build under the same id. Under a different id, its dependents do not recognise its facts. Additive packs (§2.3) avoid the problem. Replacement does not. | `ARC-26`; `systems/installed/README.md`; `systems/employment/README.md` | RU-0 / Q-RU-4 |
| G-6 | Entity data such as `job.wage` is not an Interaction List parameter, so an arm cannot sweep it | `MODULE_SPEC.md` §4.1 `job` row vs §4.2 | RU-2 (Q-RU-3) |
| A-1 | **Audit item.** The kernel has entity creation and destruction: `World::create_entity` and `World::destroy`-style lifecycle transitions keep the record and spend the identity (`kernel/src/world.rs` ~l.560–600; `kernel/src/entities.rs` `transition`). Not yet established: whether a **System**, through the action and reaction pipeline, can create or retire a Person mid-run with a fact that replay reproduces, and how other packs attach their state to a newcomer. | `kernel/src/world.rs`, `kernel/src/entities.rs` | RU-4 |
| G-7 | Largest world: 12 Persons. The tiler makes disconnected blocks. Throughput has been measured only at 12 × 300 days. | S28-g G-1; `ARC-30` | RU-5 |

No gap found so far requires a kernel change. A-1 might. If it does, it goes to architecture review.

---

# 6. MVP-0 work that already serves this effort

None of this is re-scoped:

- **FE-a, FE-b, FE-d, needs and sleep (S35), shop hours (N1), nightlife (N2).** Eating and daily rhythm as
  mechanisms with parameters. These are the "eating" of S-1.
- **Economy, employment, the lateness lever (`ARC-287`), price survey and haggling (S31).** Shopping and
  working, and the first policy lever.
- **The Interaction List, reference lists and extension catalogs (S18, `ARC-63`).** The swap mechanism of
  §2.2.
- **Memory scopes, forgetting, retention and scale gates (S28, FG); log compression (`ARC-81`,
  `ARC-89`).** Long, bounded runs.
- **Person attributes and the sampler (S30).** Expressing large populations.
- **The LM social layer (#615) and MCP agent players (S27).** Mixed Controllers.

---

# 7. Proposed step boundaries

```text
RU-0  framing docs (VISION amendment, profile-vs-pack rule, G-5 decision) ─┐
RU-1  run manifest ──┐                                                    │
RU-2  experiment runner ──┼── RM-1 (first research milestone)             │
RU-3  export, slice A ────┘                                               │
RU-3  export, slices B–C (pack-owned measures, networks, life events)     │
RU-4  longitudinal expressibility (A-1 audit; entry/exit; 10-year run) ───┴── RM-2
RU-5  scale (connected generator, benchmarks) ── RM-3
RU-6  interop (conditional: Mesa shapes doc; Concordia Controller adapter)
```

### RU-0 — Framing (docs only)

- **Output:**
  - the `VISION.md` §1.2 amendment of §11;
  - the profile-or-pack rule of §2.3 as a `MODULE_SPEC.md` §3 note;
  - a recorded decision on G-5 (Q-RU-4);
  - a decision that experiment, arm, panel and measure stay tooling terms (Q-RU-2).
- **Checkpoint:** a docs-only PR under the operator's design-doc merge authority.

### RU-1 — Run manifest

- **Output:** R-2 in full, including `unpinned` marking and cassette references.
- **Checkpoint:** one manifest re-run on three operating systems gives the same fingerprint. An LLM-seat run
  replays offline.

### RU-2 — Experiment runner

- **Output:** R-1. This means:
  - the experiment file and its resolution to a run list;
  - parallel execution through the RU-1 path;
  - resume;
  - refusals before any run;
  - imported design tables.
- **Language:** proposed as a Rust `mineworld experiment` subcommand (Q-RU-1).
- **Checkpoint:** 3 arms × 5 replicates × 30 days on Market Town. The run is killed, resumes, and finishes
  with 15 verified manifests.

### RU-3 — Export

- **Slice A (for RM-1):** event tables and the entity table for the packs Market Town installs; a
  person-day panel (wallet, income, spending, shifts, lateness and deductions, meals and kcal, sleep
  minutes); run aggregates; Parquet and CSV; the codebook.
- **Slice B:** a measure-declaration interface owned by each pack (G-4). It is reviewed against
  `discloses` so the two do not overlap.
- **Slice C:** network waves (R-3.3) and the life-event table (R-4.4).

### RM-1 — First research milestone (after the MVP-0 trial)

**A reproducible, LM-free parameter-sweep experiment on Market Town with an exported panel dataset.**

- **World:** `worlds/market-town`, unchanged.
- **Arms:** the control has `deduction_enabled: false`. The treatments have `deduction_enabled: true` with
  `per_late_minute` ∈ {10, 50} (`ARC-287`).
- **Design:** 3 arms × 10 replicates on common seeds × 90 days. The decision list's rule and `motivated`
  Controllers drive the Persons, with no model.
- **Acceptance:**
  1. every run replays byte for byte;
  2. a rerun on a second operating system yields identical dataset file hashes;
  3. a kill-and-resume run gives the same result;
  4. the panel loads in pandas and in R.
- **Precondition (a bounded discovery):** a pilot must show that lateness occurs. If rule Controllers are
  never late, RM-1 switches to a lever with variance, such as a `needs` rate or a price modifier. That
  switch is recorded, not escalated.
- **Analysis of the treatment effect is the researcher's, not part of acceptance.** A sample script may be
  shipped as an example.

### RU-4 — Longitudinal expressibility

- **Output:**
  - the A-1 audit;
  - if needed, an architecture review of creating and retiring Persons after genesis;
  - a minimal test pack for arrival and departure;
  - a 10-year headless run with bounded save size;
  - long-horizon biography and export.
- **Checkpoint RM-2:** the R-4 evidence. Also, two arms that differ only in a mechanism choice: one by
  profile (L2) and one by an additive pack (L4). Both run on the same Persons and Places with no kernel
  edit. This is `VISION.md`'s composability criterion applied to research.

### RU-5 — Scale

- **Output:**
  - a generator for connected worlds of N Persons, built on the sampler and tiler, filled from
    researcher-supplied profiles;
  - a benchmark table per operating system for 100 and 1 000 Persons × 365 days;
  - a disk budget per run.
- **Checkpoint RM-3:** the agreed R-5.2 target, with replay verified.

### RU-6 — Interoperability (conditional)

- **Output:** a document mapping the exports to Mesa shapes. Optionally, the design of a Concordia
  Controller adapter, revisiting `DEP-46`.
- **Depends on:** RU-3, and the operator's interest (Q-RU-8).

## 7.1 Requirement coverage

| Requirement | Step | Milestone |
| --- | --- | --- |
| §2.4 guarantees | RU-0 to RU-3 | RM-1 |
| R-1 Experiment | RU-2 | RM-1 |
| R-2 Run provenance | RU-1 | RM-1 (LM-free); LLM replay by RU-1's checkpoint |
| R-3 Export | RU-3 | RM-1 (slice A) |
| R-4 Longitudinal | RU-4, RU-3 C | RM-2 |
| R-5 Scale | RU-5 | RM-3 |
| R-6 Participants | RU-1 (tenure), RU-0 (logged-data specification) | before any human-participant run |

---

# 8. Risks

| ID | Risk | Mitigation |
| --- | --- | --- |
| RR-1 | Research work competes with the MVP-0 critical path | Start after the trial. RU-0 is docs only. |
| RR-2 | A research fork of the rules appears ("just for the study") | I-RU-1 and I-RU-2. Review checks for mode switches inside a pack (§2.3 rule 3). |
| RR-3 | Scope creeps back into realism work | §1.3 is binding. Realism belongs to the researcher's content or our default content, never to a platform requirement. |
| RR-4 | Rule Controllers are too uniform for an arm to matter | The RM-1 pilot precondition |
| RR-5 | A new pack breaks byte reproducibility across platforms | The integer-only rule. RU-1's cross-OS check becomes a nightly gate. |
| RR-6 | Saves and exports of year-long runs fill the disk | Streaming export, a disk budget per run, the disk-hygiene rule |
| RR-7 | G-5 blocks a researcher who needs to replace a mechanism | Prefer additive packs. Q-RU-4 asks for a ruling before the first replacement is designed. |

---

# 9. Open questions for the operator

Each has a recommended answer.

| ID | Question | Recommendation |
| --- | --- | --- |
| **Q-RU-0** | Is the effort accepted as post-MVP, with RM-1 as its first milestone, starting after the MVP-0 trial? | **Yes.** RM-1 is tooling only and proves the path end to end. |
| **Q-RU-1** | Should the runner be a Rust `mineworld experiment` subcommand or a Python tool? | **Rust.** One binary on all platforms, so reproducing a run needs no Python. |
| **Q-RU-2** | Do experiment, arm, panel and measure become `CORE_CONCEPTS.md` terms? | **No.** They are tooling terms in the RU-2 and RU-3 specifications, promoted only if a System or Controller contract must name them. |
| **Q-RU-3** | May arms override entity data (for example `job.wage`)? | **No free-form YAML patching.** A value worth sweeping moves into its owning pack's Interaction List section, scoped by `actor`, so it stays typed and bounded. |
| **Q-RU-4** | G-5: how may a mechanism be **replaced** rather than added? | **Additive first** (§2.3). For true replacement, the recommendation is that an alternative implementation keeps the **same pack id and fact contract** and is chosen per build or pack root. Two implementations under one id never coexist in one world. Contract tests shared by both implementations prove the substitution. Allowing several ids to provide one vocabulary would be a contract change, and needs its own review. |
| **Q-RU-5** | Is the RM-3 throughput target 1 000 Persons × 365 days, rule or scored Controllers, ≤ 1 h on one laptop core per operating system? | **Yes, as a target**, fixed only after RU-5 has measured it. |
| **Q-RU-6** | Are institution packs (labour market, housing, taxes and transfers) part of this effort? | **No.** They are content. Each is its own effort when a world or a partner needs it, designed under §2.3. This effort proves only that such mechanisms are expressible and swappable (RM-2). |
| **Q-RU-7** | Is a Controller-side questionnaire interface (asking Controllers questions outside the world) wanted? | **Later, conditional.** It is an observation interface, not core. Revisit after RM-1. |
| **Q-RU-8** | Is a Concordia Controller adapter wanted? | **Only if a research partner asks**, after RM-2, keeping `DEP-46`'s stance. |
| **Q-RU-9** | Is the `VISION.md` amendment text of §10 approved? | **Yes.** It goes in RU-0. |
| **Q-RU-10** | Should there be a Chinese mirror of this plan? | **After agreement**, so that the mirror tracks agreed text. |

---

# 10. Proposed `VISION.md` amendment (text for RU-0; this document does not apply it)

Proposed as a new final paragraph of `VISION.md` §1.2:

> **Operator statements, 2026-12-05.** Social simulation differs from a game in two ways: it needs no
> visualization, and it needs different interaction mechanisms, because a game need not be realistic.
> MineWorld's separation of the authoritative backend from presentation, and a world's free choice of
> mechanisms, serve both at once. Headless is the primary research mode, and renderers are optional
> observers of the same world. A realistic and a stylized variant of a mechanism are alternative
> compositions — parameter values, a pack's named reference lists, catalog entries, or different System
> Packs — never forks of the rules. The platform guarantees that any setting can be expressed, swapped,
> seeded, reproduced and observed. Whether a setting matches the real world is the responsibility of
> whoever authors it; MineWorld's own realistic defaults are default content, not a platform guarantee. The
> plan is `.structured-coding/plans/research-use/overall.md`.

---

# 11. References (read 2026-12-05)

- Altera.AL (2024). Project Sid: Many-agent simulations toward AI civilization. arXiv:2411.00114.
  <https://arxiv.org/abs/2411.00114>
- Argyle, L. P., et al. (2023). Out of One, Many: Using Language Models to Simulate Human Samples.
  *Political Analysis* 31, 337–351. doi:10.1017/pan.2023.2
- Chopra, A., et al. (2024). On the limits of agency in agent-based models. arXiv:2409.10568 (AAMAS 2025).
  <https://arxiv.org/abs/2409.10568>
- Ge, T., et al. (2024). Scaling Synthetic Data Creation with 1,000,000,000 Personas. arXiv:2406.20094.
  <https://arxiv.org/abs/2406.20094>
- Park, J. S., et al. (2023). Generative Agents: Interactive Simulacra of Human Behavior. arXiv:2304.03442.
  <https://arxiv.org/abs/2304.03442>
- Park, J. S., et al. (2024). Generative Agent Simulations of 1,000 People. arXiv:2411.10109.
  <https://arxiv.org/abs/2411.10109>; <https://hai.stanford.edu/policy/simulating-human-behavior-with-ai-agents>
- Piao, J., et al. (2025). AgentSociety: Large-Scale Simulation of LLM-Driven Generative Agents.
  arXiv:2502.08691. <https://arxiv.org/abs/2502.08691>
- ter Hoeven, E., et al. (2025). Mesa 3: Agent-based modeling with Python in 2025. *JOSS* 10(107) 7668.
  <https://joss.theoj.org/papers/10.21105/joss.07668>
- Vezhnevets, A. S., et al. (2023). Generative agent-based modeling … using Concordia. arXiv:2312.03664.
  <https://arxiv.org/abs/2312.03664>; <https://github.com/google-deepmind/concordia>
- Wilensky, U. (1999). NetLogo. BehaviorSpace guide:
  <https://ccl.northwestern.edu/netlogo/7.0.0/docs/behaviorspace.html>
- Yang, Z., et al. (2024). OASIS: Open Agent Social Interaction Simulations with One Million Agents.
  arXiv:2411.11581. <https://arxiv.org/abs/2411.11581>
- Zhou, X., et al. (2024). SOTOPIA: Interactive Evaluation for Social Intelligence in Language Agents.
  arXiv:2310.11667. <https://arxiv.org/abs/2310.11667>

Repository evidence: `docs/decisions/ARC-23`, `ARC-26`, `ARC-30`, `ARC-54`, `ARC-58`, `ARC-62`, `ARC-63`,
`ARC-81`, `ARC-89`, `ARC-287`, `DEP-46`; `docs/references/PRIOR_ART_2026-10.md`;
`.structured-coding/plans/mvp0/pr-s28g-scale-gates.md` (G-1); `.structured-coding/plans/mvp0/pr-lm-social-layer.md`.
