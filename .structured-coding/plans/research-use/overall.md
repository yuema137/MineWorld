# Overall — Research use: headless social simulation on the same world framework

**Effort ID:** `research-use`
**Lifecycle:** `AGREED OVERALL PLAN (operator, 2026-12-06)`. The operator answered Q-RU-0 … Q-RU-6 as
recommended (§9). Agreement covers the requirements, the route and the step boundaries. Each step and PR
design still freezes separately, with its own operator approval, before implementation.
**Authority:** the operator agreed to it on 2026-12-06, so this is the top-level plan for the effort. Step documents
refine it, and PR documents refine those. A lower document never silently overrides this one.
**Repository:** `/Users/yuema137/MineWorld`. Drafted in worktree
`/Users/yuema137/mineworld-worktrees/plan-research-use`, branch `docs/plan-research-use`, audit base
`origin/main @ 61712a3e` (2026-12-05).
**Author:** a delegated Claude subagent (overall-planning lane) for the primary coordinator.
**Revisions:**

- r1, 2026-12-05: first draft.
- r2, 2026-12-05: applied the operator's framing (S-2) and scope correction (S-3).
- r3, 2026-12-06: applied the red-team review `_reviews/667-20261205.md` (FREEZE-AFTER-FIXES) and the
  operator's ruling S-4.
  - Cut scope that goes beyond the five guarantees.
  - Corrected the G-5 and A-1 code claims.
  - Replaced RM-1 with an experiment driven by interaction between people.
- r4, 2026-12-06: recorded the operator's ruling on Q-RU-0 … Q-RU-6, marked the plan agreed, and added
  the person-model track's governance vote (#673) as a candidate for RM-1.

**Relation to MVP-0:** this effort does not reorder, delay or re-scope any MVP-0 step or PR. §6 lists the
sibling plans it depends on.

Binding specifications:

- [`docs/VISION.md`](../../../docs/VISION.md), §1.2 above all
- [`docs/CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md)
- [`docs/ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md)
- [`docs/MODULE_SPEC.md`](../../../docs/MODULE_SPEC.md)
- [`docs/PACKAGE_FORMAT.md`](../../../docs/PACKAGE_FORMAT.md)
- [`docs/ENGINEERING_STANDARDS.md`](../../../docs/ENGINEERING_STANDARDS.md)
- [`docs/REUSE_POLICY.md`](../../../docs/REUSE_POLICY.md)
- [`CLAUDE.md`](../../../CLAUDE.md)

---

# 0. The answer in brief

1. **Framing (S-2).** A social simulation differs from a game in two ways.
   - It needs no visualization.
   - It needs different interaction mechanisms, because a game need not be realistic.

   MineWorld already separates the authoritative backend from presentation, and a world already chooses
   its own mechanisms. Those two properties serve both uses at once (§2).
2. **Platform guarantee (S-3).** Any setting can be **expressed, swapped, seeded, reproduced and
   observed**. Nothing more is guaranteed.
   - Whether a setting matches the real world is the responsibility of whoever writes it.
   - So is any analysis of the results.
3. **What a demo must show (S-4).** The outcome must arise **from interaction between people**.
   Single-person accounting is not social simulation.
4. **What already exists.**
   - Headless, seeded, byte-reproducible runs.
   - A fact log whose replay is verified.
   - System Packs composed per world.
   - Typed, bounded parameters, plus the named reference lists each pack ships in the World's
     Interaction List.
   - Controllers that can be replaced per Person.
   - Recorded cognition.
5. **What is missing.**
   - An experiment layer: arms, seeds, replicates, a run list and resume.
   - A run manifest.
   - Event and entity tables as data.
   - A ruling on replacing a pack (G-5).
   - Mid-run entry and exit of Persons. This is expected to need a kernel change (A-1).
6. **First milestone, RM-1.** One experiment driven by interaction between people, chosen from the sibling
   simulation-demo audit. It must replay byte for byte, give the same result on every operating system,
   and resume after interruption. Its panel is derived from facts alone.

---

# 1. The effort, its outcome and its limits

## 1.1 Operator statements (translated by the primary coordinator)

**S-1, 2026-12-05 (requirement):**

> Long term, this is both a virtual-world game platform and a social simulation platform. What
> distinguishes us from traditional persona benchmarks is that we can model how people evolve, and how
> people interact with other people, with society, with institutions and all kinds of mechanisms. Eating,
> shopping, working, these mechanisms are very important. We want dual usage: social scientists should be
> able to use this for simulation.

**S-2, 2026-12-05 (framing):**

> Social simulation differs from virtual games in two ways. Social simulation doesn't need visualization.
> And games and social simulation need different interaction mechanisms, because games don't need to be
> realistic. Our world's backend/frontend separation and freely selectable mechanisms happen to serve both
> at once.

**S-3, 2026-12-05 (scope):**

> The platform is only responsible for being compatible with different settings. Ensuring that a setting
> matches the real world is NOT our job. Don't expand scope blindly.

**S-4, 2026-12-06 (relayed by the coordinator):**

> Single-person accounting demos (lateness fine, food price) are "not social simulation, just adding
> numbers". A demo counts only if the outcome arises from interaction between people.

This effort also implements these earlier binding sections: `VISION.md` §1.2 (games and simulation share
one framework), `VISION.md` §7, and `CLAUDE.md` §1.1.

## 1.2 Observable outcome

A researcher who has never contributed to MineWorld can do the following.

1. **Express a setting.** They compose a World Pack from System Packs and Controllers, and choose a
   parameter profile or a pack for each mechanism. They need no framework edit.
2. **Define an experiment.** One file names the base world, the arms, the seeds, the replicates and the
   horizon.
3. **Run it headless,** in parallel, with no renderer and, if they choose, no language model. A run
   resumes after interruption.
4. **Reproduce it.**
   - A re-run of a manifest gives the same fact log on macOS, Linux and Windows.
   - An LLM run replays from its recorded cognition with no model.
5. **Observe it.** They get complete, typed event and entity tables that load without MineWorld, with the
   generated schema reference as their documentation.
6. **Open the same world in a 2D or 3D client,** as an optional observer or player, with no change to the
   world's rules.

## 1.3 Out of scope

The following are the researcher's responsibility. The platform does not take them on.

- Matching reality. This covers calibration, validation and predictive claims.
- Declaring per-pack realism or provenance, and refusing "uncalibrated" mechanisms. The run manifest
  records which files a run used and their hashes. It does not record whether they are true.
- Analysis. This covers statistics, sensitivity analysis, samplers, plotting, panels and networks derived
  from the tables, codebooks beyond the schema reference, and ODD write-ups.
- Ethics approval, consent and recruitment for studies with human participants.
- Judging whether LLM-driven people are representative.
- Performance targets beyond what is needed to express a setting. Scale targets are a later effort, taken
  on only if the operator asks.
- Interoperability adapters (Mesa, Concordia) and scheduler integrations. The run list is the interface.

The realistic defaults in our reference packs are **our default content**, not a platform guarantee. These
are the ATUS rhythm in `cognition/motivated/data/atus-a3-2025.tsv`, ACS and NHANES in
`entities/populations-us/`, and the BLS and USDA prices of FE-b.

This effort also does not include:

- a research-only rule path (`VISION.md` §1.2);
- kernel growth for research concepts;
- a catalogue of institution packs. Institutions and the evolving person model belong to the sibling
  document `person-model.md` (§6).

---

# 2. Central framing: one backend, optional observers, mechanisms chosen per world

## 2.1 Headless is the primary research mode; renderers are optional observers

- `mineworld run --headless` runs with no network, no renderer and no model (`MODULE_SPEC.md` §8.1). The
  authoritative simulation is tested without a renderer (`CLAUDE.md` §4 item 10).
- A client is a detector (`PACKAGE_FORMAT.md` §1; `VISION.md` §7.5). It receives Observations, submits
  ActionIntents, and never evaluates a rule (`CLAUDE.md` §4 item 15).
- A research World Pack may ship without Presentation Packs or Asset Packs. The same pack stays hostable
  with `mineworld server`, so a client can watch a run or seat a participant in it.
- **I-RU-1.** No research feature may need a renderer. No research measurement is computed in a client.
  Research tools read facts, snapshots and saves.

## 2.2 Alternatives, not forks

A game's mechanism and a study's mechanism are both compositions chosen per world. The existing contracts
offer four levels of choice:

| Level | What changes | Existing contract | Example |
| --- | --- | --- | --- |
| L1 Parameter values | numbers a pack reads | Interaction List parameter blocks. Each block is typed, bounded and scoped by role, class and region (`MODULE_SPEC.md` §4.2; `ARC-63`, `ARC-64`). | `configure/needs.yaml` rates |
| L2 Named profiles | a coherent set of rules, parameters and consequences | **Reference lists.** Each pack compiles `default` and may ship named lists. A world section selects one with `extends:` (`MODULE_SPEC.md` §4.2). | the Geant4 physics-list analogy, `VISION.md` §7.5 |
| L3 Named choices | a pluggable function behind a typed name | **Extension catalogs**, which are a named-choice bound (`MODULE_SPEC.md` §4.2), and the per-person decision models (§5.1) | `relationships`' decay curves (`ARC-62`, `ARC-86`); `rule` or `motivated` in `decisions.yaml` |
| L4 A different pack | different owned state, actions or facts | the `systems:` composition (`MODULE_SPEC.md` §3; out-of-tree packs §3.2) | Social Café vs Market Town (`AC-1`) |

**I-RU-2.** A "realistic" and a "stylized" variant of a mechanism are both ordinary compositions at L1–L4.
The platform privileges neither. Neither is a fork of the other's code.

## 2.3 When a profile suffices, and when a separate pack is needed

Use a **profile of one pack (L1–L3)** when all three conditions hold:

- the variants own the same state;
- they provide the same actions and emit the same fact types;
- they differ only in numbers, permissions, audiences, or a function with a fixed signature.

Use a **separate pack (L4)** when any one of these holds:

- the variant needs state the other lacks;
- it needs actions or facts the other lacks;
- a profile would need mode switches in the code, such as `if realistic { … }`, which is a hidden fork;
- its dependencies differ.

**Add a pack before replacing one.** A richer pack is added beside the existing one and states facts that
the owner reduces. This follows the precedent of movement deciding and presence owning (`ARC-26`). The
reason is G-5 (§5.2): a replacement pack under a different id cannot state the original's facts.

## 2.4 The five guarantees

| Guarantee | Meaning | Today |
| --- | --- | --- |
| **Expressed** | A setting is a World Pack plus packs plus a decision list. No framework edit is needed. | Yes, within G-5 and A-1 |
| **Swapped** | An arm changes any L1–L4 choice or any Controller assignment. The arm either runs, or is refused before any run, naming the key and the bound. | Validation exists (`mineworld validate`). Arms do not (G-1). |
| **Seeded** | Every draw derives from the run's seed by a documented rule. | Yes (`ARC-23`, `--seed`) |
| **Reproduced** | The same manifest gives the same facts on all three operating systems. An LLM run replays from cassettes. | Facts: yes (`ARC-30`, `mineworld replay`). Manifest: no (G-2). |
| **Observed** | Every fact and every entity is exportable as typed tables without a renderer. | Only per-Person CLI views (G-3) |

---

# 3. Requirements

## 3.1 Experiment definition (R-1)

- **R-1.1 Experiment file.** An experiment is one typed YAML file outside the World Pack. It names:
  - the base World Pack, by path and content hash;
  - the pack roots;
  - the horizon in days;
  - the arms;
  - the seeds and replicates;
  - the output directory.
- **R-1.2 Arm overrides.** An arm overrides only:
  - (a) Interaction List section content, including `extends:`;
  - (b) the decision list and per-seat models;
  - (c) which System Packs are enabled, where the world validates both ways.

  Every arm is validated by the `mineworld validate` loader before any run. One invalid arm refuses the
  whole experiment.
- **R-1.3 Designs.** Two forms of design are accepted:
  - full factorial grids;
  - explicit lists.

  These follow the NetLogo BehaviorSpace and Mesa `batch_run` semantics (§4).
- **R-1.4 Seeds.** Each pair of arm and replicate gets a recorded seed. The seed is either explicit or
  derived from a master seed by a documented rule. By default, every arm uses the same seed list.
- **R-1.5 Run list and resume.** The runner first writes the expanded run list, then executes it. An
  interrupted experiment resumes by skipping each run whose manifest and outputs verify.
- **Evidence.** These checks must pass:
  - an experiment of 3 arms × 5 replicates resolves to 15 runs;
  - a killed experiment resumes;
  - an out-of-bounds override is refused before any run.

## 3.2 Run manifest (R-2)

- **R-2.1 What the manifest records.**
  - The build: commit, dirty flag and `SAVE_FORMAT` (`persistence/src/format.rs`).
  - The platform.
  - Every pack's id, version and hash (`mineworld packs resolve`).
  - The resolved Interaction List (`mineworld interactions --json`).
  - The resolved decision list (`mineworld decisions --json`).
  - The arm, the seed and the horizon.
  - The world instance id.
  - The final revision, the fact count and a fact-log fingerprint.
  - The hashes of the data files read and of the exports written.
- **R-2.2 LLM runs.** The manifest also records:
  - the pinned backend and model;
  - the revision or digest, where the backend exposes one;
  - the decoding parameters, prompt-template version and memory policy;
  - the cognition cassette (`ARC-58`).

  The cassette replays with no network. A model with no exposed revision is marked `unpinned`.
- **R-2.3 Cross-platform reproduction.** A run without a language model, re-run from its manifest on macOS,
  Linux and Windows, gives the same fact fingerprint.

## 3.3 Observation (R-3)

- **R-3.1 Tables.** Export one table per fact type, with these typed columns: instant, revision, cause,
  actor, target, place, and payload fields. Also export an entity table. Export works from the save outside
  the running world and streams block by block (`ARC-89`). No in-world Controller becomes omniscient
  (`CORE_CONCEPTS.md` §15).
- **R-3.2 Formats.** Write CSV and Parquet. Their columns are documented by the generated schema reference:
  `docs/reference/schema/*.json` and `docs/reference/interaction-list.md`.
- **R-3.3 Determinism of exports.** Equality of datasets is defined by **content**: a canonical hash over
  sorted rows. It is not defined by file bytes, because Parquet writers embed `created_by` and version
  metadata and may vary encoding. Byte equality is required only if the writer and its properties are
  pinned.
- **R-3.4 Subjective data.** World truth and Controller memory stay distinct (INV-4, `CORE_CONCEPTS.md`
  §5). Memory exports (`mineworld perceived`, S28-e) are labelled as subjective.

## 3.4 Expressibility over time and population (R-4)

- **R-4.1 Long horizons.** Runs of years are expressible. Save growth is **measured and reported**, within
  the existing retention rules (`ARC-81`, `ARC-89`). No horizon is a target.
- **R-4.2 Entry and exit.** A mechanism can bring a Person into a running world and take one out. The
  Person stays in history (`CORE_CONCEPTS.md` §5.3). This is gap A-1, which is expected to need a kernel
  change. It goes to architecture review, and this document does not design it.
- **R-4.3 Large worlds.** A World Pack of N Persons can be authored without N hand-written files. This
  builds on the attribute sampler (S30-d) and `tools/worldgen/tile.py`.

## 3.5 Participants (R-5)

- **R-5.1 Mixed Controllers.** Rule, scored, LLM, human and MCP Controllers drive Persons in one world,
  on one authoritative path (INV-1). The manifest logs each Controller's tenure.
- **R-5.2 Logging disclosure.** A short specification states that a participant's intents and speech are
  world truth in an append-only log, and that deleting them means destroying the save.

---

# 4. Prior art and reuse (orientation)

Peers that put LLM-driven people in a world include:

- Generative Agents (Park et al. 2023, arXiv:2304.03442);
- AgentSociety (Piao et al. 2025, arXiv:2502.08691), with over 10 000 agents and experiments on
  polarization, UBI and shocks;
- OASIS (Yang et al. 2024, arXiv:2411.11581), a social-media simulation with up to 1 M agents;
- Project Sid (Altera.AL 2024, arXiv:2411.00114);
- Concordia (Vezhnevets et al. 2023, arXiv:2312.03664), where an LLM Game Master resolves actions.

Persona benchmarks measure how faithfully a model answers a survey, with no world and no time. Examples
are Park et al. 2024 (arXiv:2411.10109), Argyle et al. 2023 (*Political Analysis* 31), and Sotopia (Zhou
et al. 2024, arXiv:2310.11667).

MineWorld differs from these peers in three ways:

- its world runs with every model removed;
- its world replays byte for byte from an integer fact log;
- **the mechanisms themselves are swappable per arm**, while the world stays playable.

Reuse decisions:

- **Adopt** Apache Arrow and Parquet for export. This needs a `DEP-` record in RU-3.
- **Borrow** the sweep semantics of NetLogo BehaviorSpace (Wilensky 1999) and Mesa `batch_run` (ter Hoeven
  et al. 2025, JOSS 10(107) 7668).
- **Reject** an LLM-referee engine (`DEP-46`).

---

# 5. Fit with the architecture (audit at `origin/main @ 61712a3e`)

## 5.1 Already supported

| Capability | Where |
| --- | --- |
| Headless, seeded, reproducible runs | `tools/cli/src/run.rs`; `mineworld run … --headless --seed N --days N` (`MODULE_SPEC.md` §8.1); `ARC-30` |
| Fact log, journal, snapshots, verified replay, sealed blocks | `persistence/` (`format.rs`, `replay.rs`, `block.rs`); `mineworld replay`, `mineworld inspect` |
| Four levels of mechanism choice | `MODULE_SPEC.md` §3, §4.2, §5.1; `systems/installed/` |
| Pack identity and requirements | `PACKAGE_FORMAT.md` §5.0; `ARC-54` |
| Controllers replaceable per Person; recorded cognition | `decisions.yaml`; `cognition/*`; `ARC-58`; MCP adapter (S27) |
| Separation of truth, biography and memory | `CORE_CONCEPTS.md` §5; `mineworld biography`, `mineworld perceived` |
| Generated schemas | `docs/reference/schema/*.json` (`mineworld reference`) |

## 5.2 Gaps

| ID | Gap | Evidence | Step |
| --- | --- | --- | --- |
| G-1 | No experiment layer | `MODULE_SPEC.md` §8.1 | RU-2 |
| G-2 | No run manifest beyond the save's own `Manifest` | `persistence/src/format.rs` | RU-1 |
| G-3 | No tabular export | `docs/reference/cli.md` | RU-3 |
| G-5 | **A replacement pack cannot state the original's facts.** The kernel refuses to install a system that declares it emits an event type owned by another system unless it depends on that owner (`KernelError::EmittedEventOwnerNotADependency`, `kernel/src/error.rs` ~l.315–333; `ARC-26`). A pack replacing X under a different id would have to depend on X, which means X stays installed, so it is not a replacement. In addition, dependents name packs by id, and one build holds one pack per id (`systems/installed/`, `ARC-54`). | `kernel/src/error.rs`; `systems/installed/README.md` | RU-0 / Q-RU-3 |
| G-6 | Entity data such as `job.wage` is not an Interaction List parameter, so it cannot be swept | `MODULE_SPEC.md` §4.1 vs §4.2 | Q-RU-2 |
| A-1 | **Persons cannot enter or leave mid-run through Systems.** `World::create_entity` and `destroy_entity` take `&mut World` (`kernel/src/world.rs` ~l.572, ~l.602). No view or emission effect that a System can reach creates or destroys an entity. The only non-test caller outside the kernel is host code (`server/src/runtime/advance/town.rs`). A System creating a Person mid-run, replayed from facts, is therefore expected to need a kernel effect. That calls for an **architecture review**, not tooling. | `kernel/src/world.rs`, `kernel/src/view.rs` | RU-4 |

---

# 6. Sibling documents (referenced, not duplicated)

| Document | What it owns | Relation |
| --- | --- | --- |
| [`../dual-platform/overall.md`](../dual-platform/overall.md) (#671) | One shared skeleton and two product stacks (headless simulation, town game): entry points, distribution, CI lanes | The packaging of the headless stack this effort's tools run in. Its DP steps defer the `VISION.md` amendment to RU-0 here. |
| [`docs/MVP.md`](../../../docs/MVP.md) §13 (#670) | MVP-0A (social simulation) and MVP-0B (town game) | RM-1 is intended as research evidence for MVP-0A. Where MVP.md §13 sets acceptance, it governs. |
| [`person-model.md`](person-model.md) (in progress) | Motivation, the evolving persona, institutions | Owns *what* evolves and which institution mechanisms exist. This document owns only how such settings are expressed, swapped, seeded, reproduced and observed. |
| Simulation-demo audit (branch `docs/plan-sim-demos`, PR pending) | Which interaction-driven demos run today: message diffusion, network formation, bargained prices, peer influence | Chooses RM-1's experiment |

---

# 7. Proposed steps

```text
RU-0  framing docs (VISION amendment, profile-vs-pack rule, G-5 ruling)
RU-1  run manifest ───────┐
RU-2  experiment runner ──┼── RM-1
RU-3  event/entity export ┘
RU-4  A-1 architecture review → Person entry/exit (kernel change if ruled) ── RM-2
```

- **RU-0, framing (docs only).** Deliverables:
  - the `VISION.md` §1.2 amendment of §10;
  - the §2.3 rule as a note in `MODULE_SPEC.md` §3;
  - the G-5 ruling (Q-RU-3).

  It merges under the operator's authority to merge design-document PRs.
- **RU-1, run manifest.** Delivers R-2. Checkpoint: one manifest gives the same fingerprint on three
  operating systems, and an LLM seat replays offline.
- **RU-2, experiment runner.** Delivers R-1, proposed as a Rust `mineworld experiment` subcommand
  (Q-RU-1). Checkpoint: an experiment of 3 arms × 5 replicates is killed, resumes, and verifies.
- **RU-3, export.** Delivers R-3: event and entity tables in CSV and Parquet, compared by content hash.
  Checkpoint: a 300-day save exports within a stated memory bound, and the tables load in pandas and R.
- **RU-4, entry and exit.** First, the A-1 architecture review. Then, if the review rules for it, the
  kernel effect, plus a minimal test pack that brings Persons into the world and takes them out.
  Checkpoint RM-2: Persons arrive and depart in a headless run lasting years. The run replays, and save
  growth is reported. Two arms differ only in a mechanism choice, one at L2 and one at L4, with no other
  kernel edit.

## 7.1 RM-1, the first research milestone

**One reproducible experiment whose outcome arises from interaction between people (S-4).** There are two
candidates. RM-1 uses whichever is live first, and the choice is recorded when it is made.

- The person-model track (#673, `person-model.md`) now puts a **minimal governance vote** first: Persons
  vote on lateness fines. The fine is then the *outcome of a collective decision*, not a single-person
  accounting lever.
- One of the simulation-demo audit's demos that is live today: message diffusion, network formation,
  bargained prices or peer influence.

The lateness lever alone, or food prices alone, is not an RM-1 experiment.

- **Arms** vary an interaction mechanism or its parameters (L1–L4), or the Controller assignment. Examples:
  - a relationship decay profile;
  - the haggling window;
  - who perceives whom.
- **Controllers.** Rule seats, unless the chosen demo needs an LLM; if it does, the LLM runs from recorded
  cassettes. The panel's columns must not depend on `motivated` seats until #600 is closed, because
  all-motivated seats never eat.
- **Panel.** It is derived **from facts only**, by a script over RU-3's tables. Examples of sources:
  - who spoke to whom, from `spoke`;
  - acquaintance and regard levels, from `became-acquainted` and `relationship-changed`;
  - money, from `money-transferred`;
  - offers, from `price-proposed` and `proposal-accepted`.

  The script ships as an example. It is not a platform interface.
- **Design.** At least 2 arms × 10 replicates on common seeds. The horizon is set by the demo.
- **Acceptance.** All four checks must pass:
  1. every run replays byte for byte;
  2. a re-run on a second operating system gives identical fact fingerprints and identical dataset
     **content** hashes (R-3.3);
  3. a killed experiment resumes to the same result;
  4. the tables load without MineWorld.
- **Precondition: an outcome that varies.** A pilot must show that the outcome varies across arms or
  seeds. If it does not, a different demo from the audit is chosen. That switch is a bounded discovery,
  recorded but not escalated.
- **Out of RM-1's acceptance: interpreting the effect.** That is the researcher's work.

---

# 8. Risks

| ID | Risk | Mitigation |
| --- | --- | --- |
| RR-1 | Research work competes with the MVP-0 critical path | RU-0 is documents only. RU-1 to RU-3 are tooling above the kernel. |
| RR-2 | A rule fork "just for the study" | I-RU-1 and I-RU-2. Review looks for mode switches (§2.3). |
| RR-3 | Scope creeps back: realism, analysis, scale | §1.3 is binding. Anything beyond the five guarantees needs an explicit operator request. |
| RR-4 | The chosen demo's outcome barely varies | RM-1's pilot precondition |
| RR-5 | A new pack breaks cross-platform reproducibility | The integer-only rule. RU-1's cross-OS check becomes a nightly gate. |
| RR-6 | The A-1 kernel change grows beyond entry and exit | Architecture review with the smallest effect. `person-model.md` owns what uses it. |

---

# 9. Open questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| **Q-RU-0** | Accept this effort with RM-1 as its first milestone? | **Yes.** |
| **Q-RU-1** | Should the runner be written in Rust or Python? | **Rust** (`mineworld experiment`). A Rust subcommand ships in the one binary on all three operating systems, and reproduction then needs no Python. |
| **Q-RU-2** | G-6: may arms override entity data (for example `job.wage`)? | **No YAML patching.** A value worth sweeping moves into its owning pack's Interaction List, scoped by `actor`. |
| **Q-RU-3** | G-5: how may a mechanism be *replaced*? | **Add a pack first.** For true replacement, the alternative implementation keeps the **same pack id and fact contract** and is chosen per build or pack root. Shared contract tests prove the substitution. Letting several ids own one vocabulary would be a contract change requiring its own review. |
| **Q-RU-4** | A-1: open the architecture review for Person entry and exit now, or when `person-model.md` needs it? | **When `person-model.md` needs it.** Then RU-4 is scheduled on real demand. |
| **Q-RU-5** | Approve the `VISION.md` amendment text of §10? | **Yes**, in RU-0. |
| **Q-RU-6** | Chinese mirror? | **After the operator agrees to the document.** |

**Ruling, 2026-12-06 (operator, relayed by the primary coordinator):** Q-RU-0 … Q-RU-6 are all answered as
recommended.

- The effort is accepted, with RM-1 as its first milestone.
- The runner is Rust (`mineworld experiment`).
- Arms do not patch YAML; sweepable values move into the Interaction List.
- G-5: add a pack before replacing one, and a replacement keeps the same pack id and fact contract.
- The A-1 review opens when `person-model.md` needs it.
- The `VISION.md` amendment of §10 is approved for RU-0.
- A Chinese mirror follows the agreement.

---

# 10. Proposed `VISION.md` amendment (text for RU-0; this document does not apply it)

New final paragraph of `VISION.md` §1.2:

> **Operator statements, 2026-12-05/06.** Social simulation differs from a game in two ways: it needs no
> visualization, and it needs different interaction mechanisms, because a game need not be realistic.
> MineWorld's separation of the authoritative backend from presentation, and a world's free choice of
> mechanisms, serve both at once. Headless is the primary research mode; renderers are optional observers
> of the same world. A realistic and a stylized variant of a mechanism are alternative compositions —
> parameter values, a pack's named reference lists, catalog entries, or different System Packs — never
> forks of the rules. The platform guarantees that any setting can be expressed, swapped, seeded,
> reproduced and observed; whether a setting matches the real world is the responsibility of whoever
> authors it, and MineWorld's own realistic defaults are default content, not a platform guarantee. A
> research demonstration shows outcomes that arise from interaction between people. The plan is
> `.structured-coding/plans/research-use/overall.md`.

---

# 11. References (read 2026-12-05)

- Altera.AL (2024). Project Sid. arXiv:2411.00114. <https://arxiv.org/abs/2411.00114>
- Argyle, L. P., et al. (2023). Out of One, Many. *Political Analysis* 31, 337–351. doi:10.1017/pan.2023.2
- Park, J. S., et al. (2023). Generative Agents. arXiv:2304.03442. <https://arxiv.org/abs/2304.03442>
- Park, J. S., et al. (2024). Generative Agent Simulations of 1,000 People. arXiv:2411.10109.
  <https://arxiv.org/abs/2411.10109>
- Piao, J., et al. (2025). AgentSociety. arXiv:2502.08691. <https://arxiv.org/abs/2502.08691>
- ter Hoeven, E., et al. (2025). Mesa 3. *JOSS* 10(107) 7668. <https://joss.theoj.org/papers/10.21105/joss.07668>
- Vezhnevets, A. S., et al. (2023). Concordia. arXiv:2312.03664. <https://arxiv.org/abs/2312.03664>
- Wilensky, U. (1999). NetLogo; BehaviorSpace: <https://ccl.northwestern.edu/netlogo/7.0.0/docs/behaviorspace.html>
- Yang, Z., et al. (2024). OASIS. arXiv:2411.11581. <https://arxiv.org/abs/2411.11581>
- Zhou, X., et al. (2024). SOTOPIA. arXiv:2310.11667. <https://arxiv.org/abs/2310.11667>

Repository evidence:

- `kernel/src/error.rs` (`EmittedEventOwnerNotADependency`)
- `kernel/src/world.rs` (`create_entity`, `destroy_entity`)
- `docs/decisions/ARC-23`, `ARC-26`, `ARC-30`, `ARC-54`, `ARC-58`, `ARC-62`, `ARC-63`, `ARC-81`, `ARC-89`,
  `DEP-46`
- red-team review `/Users/yuema137/mineworld-worktrees/_reviews/667-20261205.md`
