# Step RU-1 … RU-3 — Research tooling: run manifest, configuration overrides, experiment runner, export

**Lifecycle:** `DRAFT — AWAITING OPERATOR FREEZE`. Step planning only. It authorizes no code. Each PR
listed in §4 freezes separately, after a red-team review, with its own operator approval.
**Parent:** [`overall.md`](overall.md) (`AGREED OVERALL PLAN`, operator 2026-12-06), steps RU-1, RU-2 and
RU-3, and requirements R-1, R-2 and R-3 (§3.1–§3.3).
**Effort:** `research-use`.
**Audit base:** `origin/main @ a7559b9d7` (2026-12-06). Every claim about code below names the file it was
read in.
**Author:** delegated Claude subagent (research-tooling design lane), worktree
`/Users/yuema137/mineworld-worktrees/plan-ru-tooling`, branch `docs/plan-ru-tooling`.
**PR designs (DRAFT):**
- [`pr-ru-3a-export.md`](pr-ru-3a-export.md): export to CSV, with content hashes;
- [`pr-ru-2a-configure-override.md`](pr-ru-2a-configure-override.md): `--configure KEY=FILE`;
- [`pr-ru-1-run-manifest.md`](pr-ru-1-run-manifest.md): `run --manifest` and `mineworld reproduce`;
- [`pr-ru-2b-experiment-runner.md`](pr-ru-2b-experiment-runner.md): `mineworld experiment`.

RU-3b (Parquet) and RU-1b (provenance of language-model runs) are at medium scope in §4.

---

## 0. Open questions for the operator (each with a recommendation)

| # | Question | Recommendation |
| --- | --- | --- |
| **Q-RUT-1** | In what order should the PRs land? | **RU-3a → RU-2a → RU-1 → RU-2b → RU-3b**, with RU-1b conditional. The overall plan lists RU-1 first, but experiment batch 1 is blocked on export and on overrides, not on a manifest (§2). RU-3a and RU-2a each unblock batch 2 alone. RU-1 then records what they produce, and RU-2b composes all three. |
| **Q-RUT-2** | How does an arm change an Interaction List section? Option A: a run-level `--configure KEY=FILE` that the World Pack reader applies in place of `configure/KEY.yaml`. Option B: the runner copies the pack per arm and edits the copy. | **A** (RU-2a). The simulation-demo audit asks for exactly this (#678 §6 item 5, "in the manner of `--decisions`"). Batch 1 copies packs by hand because it is missing (§2, item E-1). The section's content still passes the owner's typed decoder and bounds, so nothing gets around validation. It is seeded as genesis facts, so the fact log records it. It is checked against the save at resume (`worldpack/src/read.rs` `check_configuration`), so a resume cannot silently change it. B would leave a second copy of every pack per arm, and its edits would be invisible to `interactions`. |
| **Q-RUT-3** | How is an L4 arm (enabling or disabling a System Pack) expressed? | **As a separate base World Pack per arm**, named in the experiment file, never as a patch to `systems:`. Removing a System also removes its sections from people's files (Market Town's header: "leave out `inventory` and the `holdings:` sections must go too", `worlds/market-town/world.yaml`). That is entity data, which Q-RU-2 rules is not patched. |
| **Q-RUT-4** | In what form does an arm state a section override in the experiment file? | **An RFC 7396 JSON Merge Patch over the section's document**, or a whole file (`file:`). A sweep varies one leaf, and a merge patch states only that leaf. The result is written to a file and passed as `--configure`, so what runs is an ordinary file that can be inspected. |
| **Q-RUT-5** | Do replicates vary only the controllers' `--seed`, or the world's content seeds too? `--seed` seeds controllers only (`tools/cli/src/main.rs` `Run.seed`). Happenings and weather have their own `seed:` in `configure/` (`worlds/market-town/configure/happenings.yaml:8-11`, `weather.yaml:17`). | **Controllers only by default.** An experiment may also declare content-seed paths (for example `happenings.seed`); each replicate then receives a derived value through a merge patch. The choice is explicit and recorded, never implied. |
| **Q-RUT-6** | What is the seed derivation rule? | `seed(r) = first 8 bytes, big-endian, of SHA-256("mineworld-experiment-seed\0" ‖ master as 8 bytes BE ‖ r as 8 bytes BE)`. It does not depend on the arm, so every arm runs on common seeds by default (common random numbers). An explicit seed list overrides it. Any Python can recompute it with `hashlib`. |
| **Q-RUT-7** | Which new dependencies, and when? | **RU-3a adopts `sha2` (RustCrypto) and `csv` (BurntSushi)**, each with a `DEP-` record. **RU-3b adopts the `parquet` crate (Apache arrow-rs) without its `arrow` feature**, only after a prototype measures its build cost and dependency count. It rejects `polars`, `duckdb` (both bring a query engine) and `arrow2`/`parquet2` (archived). See §3. |
| **Q-RUT-8** | Where do an event table's payload columns come from? | **From the data, by a fixed rule** (flattened JSON paths observed per fact type, sorted, with typed inference), always next to the raw `payload_json` column. Generating JSON Schemas for all 79 event types (`git grep -c 'const EVENT_TYPE'`) would touch every System Pack. That is the change amplification `CLAUDE.md` §4 item 5 warns about, so it is deferred until a stable column contract is needed. |
| **Q-RUT-9** | Where does the code live? | **A new library crate, `tools/research` (`mineworld-research`).** It holds the manifest, export and experiment planning, and depends on `persistence`, `contracts`, `worldpack`, `packages` and `decision`, never on `kernel` internals beyond the snapshot types or on `server`. The one `mineworld` binary only parses arguments (dual-platform Q-DP-5: one binary). This keeps `tools/cli/src/main.rs` (959 lines) from growing a fourth subsystem, and Cargo enforces the boundary. |
| **Q-RUT-10** | Batch-1 gap E-2: the rule controller's social bands (`ACCEPTS = 70`, `INVITES_BELOW = 10`, …) are compile-time constants (`cognition/rule-controller/src/social.rs:36-52`). Should they become decision-list parameters? | **Yes, as a separate small PR owned by `cognition/rule-controller`** (`models.rule.parameters.social`), outside these tooling PRs. Q-RU-2 already rules that a sweepable value moves into its owner's parameters. Once it does, RU-2a's `--decisions` and RU-2b's decision overrides reach it with no tooling change. |
| **Q-RUT-11** | When are the provenance requirements for language-model runs (R-2.2) delivered? | **As RU-1b, after RU-2b, for hosted runs only.** `run --headless` hosts no out-of-process model (`decisions::RUN_HOSTS_NONE`, `tools/cli/src/run.rs:144`), so an LM seat there runs its fallback. LLM runs go through `mineworld server` and the Python cognition process, and are reproduced by replaying their save and cassettes, not by re-execution (`run.rs` module docs explain why the server path depends on timing). |
| **Q-RUT-12** | How is three-platform equality proved? | **By extending the existing AC-8 instrument** (`scripts/ci_parity.py`, `ARC-49`) with a `run-manifest` key per world, rather than by adding a new workflow. It runs in the `ac8` job at milestones and nightly, and once on the RU-1 PR's final head because that PR changes a CI script (CI ruling 2026-11-27). |
| **Q-RUT-14** | How does a binary record its commit and whether its tree was dirty (R-2.1)? | **Build-time `option_env!` variables** set by `scripts/package.py`, the Dockerfile and the CI layers. Without them the manifest records `unrecorded`, and in every case it also records the executable's SHA-256. A `build.rs` that runs `git` is rejected, because its dirty flag goes stale. Details: [`pr-ru-1-run-manifest.md`](pr-ru-1-run-manifest.md) §2.1 (Q-RU1-1). |
| **Q-RUT-13** | Does the export include pack-owned state (component rows), as well as facts, requests and entities? | **Yes, as a `state` table read from the save's newest snapshot, with that snapshot's revision on every row.** `run` writes no checkpoint at its end (`persistence/src/world.rs:331` `checkpoint` is called only by `server/src/runtime.rs:262`), so the snapshot can lag behind the head. The export says so; it never replays to catch up. Controller memory is excluded (`CORE_CONCEPTS.md` §5, R-3.4). |

---

## 1. Scope

**In:**
- **R-1** (experiment definition, arms, designs, seeds, run list, resume) — RU-2a and RU-2b.
- **R-2.1 and R-2.3** (manifest; reproduction on three platforms) — RU-1.
- **R-2.2** (language-model provenance) — RU-1b, conditional.
- **R-3.1 … R-3.4** (tables, formats, content hashes, subjective data kept apart) — RU-3a (CSV) and RU-3b
  (Parquet).

**Out:**
- statistics, panels or plots (overall §1.3; a panel script is an RM-1 example, not a platform interface);
- RU-4 (Person entry and exit);
- calibration or realism of any kind;
- every change to the kernel or contracts;
- any research-only rule path.

**Invariants for every PR in this step:**
- **I-RUT-1 Kernel ignorance.** No file under `kernel/` or `contracts/` changes. The tools read saves
  through `persistence`'s `PersistenceBackend` and read packs through `worldpack`. They never reach into a
  running world.
- **I-RUT-2 One world, one authority.** An experiment run is an ordinary `mineworld run --headless` of an
  ordinary World Pack, with the same Systems and the same loader as the game. An override goes through the
  owner's typed decoder and bounds. No tool writes a fact.
- **I-RUT-3 No renderer and no model.** Every tool here works in the headless sparse cone
  (`docs/HEADLESS_INSTALL.md`). No path into `clients/` or `presentation/` is used.
- **I-RUT-4 Traceability.** Every exported row carries the `EventId` or `ActionId` it comes from and its
  cause. Every manifest names the content hash of every input it read.
- **I-RUT-5 Determinism.** The reproducible part of a manifest, and every content hash, is a function of the
  inputs and the code alone: never of wall time, host paths, the instance id or the platform.
- **I-RUT-6 Fail closed.** An invalid arm, a tampered input or an unverifiable run is refused by name before
  anything is written, never skipped silently.

## 2. Requirements evidence from experiment batch 1

The experiments lane (agent `a74c4211a31de64e7`, worktree `/Users/yuema137/mineworld-worktrees/exp-social-1`)
replied on 2026-12-06 that batch 1 had **not yet run** (its release build was still compiling), so it had no
measured gaps yet. It named three it knows of up front:

| ID | Gap (from the lane, 2026-12-06) | Same finding elsewhere | Addressed by |
| --- | --- | --- | --- |
| E-1 | No `run` flag overrides an Interaction List section, so an arm is a copy of the World Pack with an edited `configure/*.yaml`. | #678 §2 ("The conversation levers are World Pack copies …") and §6 item 5 | RU-2a |
| E-2 | The rule controller's social bands (greet 20 %, approach, invite 10 %, accept 70 %) are compile-time constants in `cognition/rule-controller/src/{paced,social}.rs`. | `social.rs:36-52` | Q-RUT-10, a separate Controller Pack PR |
| E-3 | No export of all facts. Measures come from `mineworld perceived --json` per person, unioned and deduplicated by fact id, which **misses facts with no person in their audience**. | #678 §2 ("collected from every person's `perceived --json` and deduplicated by fact id") | RU-3a |

The lane has promised measured items after its pilots: manifest fields, scraped commands, arm expressions,
timings and determinism. They are written to `/Users/yuema137/mineworld-worktrees/exp-social-1/.structured-coding/plans/research-use/experiments-1.md`
and `/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1/scripts/`. **Before a PR here is frozen,
its design is reconciled with those items.** Any field or measure batch 1 needed and the design lacks is
either added or recorded as a non-goal, with the reason. Until then, §2 is the evidence.

## 3. Reuse decisions (`docs/REUSE_POLICY.md`; each becomes a decision record in the PR named)

| Need | Options compared | Decision |
| --- | --- | --- |
| Experiment definition format | NetLogo BehaviorSpace (XML, enumerated and stepped values, repetitions). Mesa `batch_run` (a Python dict, product of parameters, iterations). Hydra multirun (Python, `key=a,b` overrides). DVC `params.yaml` and experiments (Git-centred, Python). Snakemake and Nextflow (workflow engines). SALib and EMA Workbench (samplers). | **Borrow the semantics** (BehaviorSpace and Mesa: a full grid or an explicit list, replicates, common seeds). **Build** a small typed YAML read by the existing `serde-saphyr` (`DEP-10`). Reject Hydra, DVC, Snakemake and Nextflow as runtimes: Python, or an imposed execution model. The explicit-list form accepts rows written by SALib or by a researcher's own sampler. `ARC-` record in RU-2b. |
| Override form | Whole-file replacement; RFC 6902 JSON Patch; RFC 7396 JSON Merge Patch; Hydra dotted paths | **Adopt RFC 7396**, through `json-patch` 4.2.0, already in `Cargo.lock` as a `mineworld-cli` dev-dependency (`tools/cli/Cargo.toml:86`), with the `merge` function. Whole-file replacement is also allowed. Recorded in RU-2b's `ARC-` record. |
| Content hash | FNV-1a 64, as `run` prints today ("for reading; not evidence", `run.rs` `Fingerprint`); `sha2`; `blake3` | **Adopt `sha2`** (SHA-256). It is collision-resistant, pure Rust, and recomputable by any researcher with Python's `hashlib`, without MineWorld. `blake3` would need a non-standard Python package. `DEP-` record in RU-3a. |
| CSV writing | Hand-written RFC 4180 quoting; `csv` crate | **Adopt `csv`.** Serialization is commodity infrastructure (`CLAUDE.md` §4 item 16). `DEP-` record in RU-3a. |
| Parquet writing | `parquet` (Apache arrow-rs), with or without `arrow`; `polars`; `duckdb` (bundled C++); `arrow2`/`parquet2` (archived) | **Prototype, then adopt `parquet` without `arrow`** (its low-level column writer) in RU-3b. The prototype measures added crates, clean build time, and the binary size on all three platforms; the `DEP-` record states them. Rejected: `polars` and `duckdb` force a query engine into the binary, and `arrow2`/`parquet2` are unmaintained. If the measured cost is unacceptable, the fallback is CSV plus a documented `pyarrow` conversion. That would be an operator decision recorded in RU-3b, not a silent drop. |
| Cross-platform comparison | A new workflow; extend `scripts/ci_parity.py` (AC-8, `ARC-49`) | **Extend `ci_parity.py`** (Q-RUT-12). |

## 4. PRs (order per Q-RUT-1)

```text
RU-3a export (CSV)  ──────────────┐
RU-2a --configure override ───────┼── RU-1 run manifest ── RU-2b experiment runner ── RU-3b Parquet
Q-RUT-10 rule social parameters ──┘  (separate Controller Pack PR)                      RU-1b LLM provenance (conditional)
```

| PR | Scope (medium) | Depends on | Integration checkpoint (relations that can fail) | Batch 2 gains |
| --- | --- | --- | --- | --- |
| **RU-3a** [`pr-ru-3a-export.md`](pr-ru-3a-export.md) | New crate `tools/research` with an export module. `mineworld export --save DIR --out DIR` writes `events.csv`, `events/<type>.csv` with flattened payload, `requests.csv`, `entities.csv`, `state.csv` and `tables.json`, with a SHA-256 content hash per table. `DEP-` records for `sha2` and `csv`. | — | Export of a real Market Town save: the event row count equals the save's fact count; every cause resolves; `spoke` rows equal the union of every person's `perceived --json`. Facts whose audience holds no Person appear here although no `perceived` stream shows them. The Python reference recomputes every hash from the CSV. Two runs with the same seed give equal hashes; a different seed gives a different `events` hash. | Every measure from one table, with no per-person scraping (E-3) |
| **RU-2a** [`pr-ru-2a-configure-override.md`](pr-ru-2a-configure-override.md) | `worldpack` reads an optional set of configuration overrides. The CLI flag `--configure KEY=FILE` is added to `run`, `validate`, `interactions`, `decisions`, `replay` and `server`. | — | An override run's fingerprint **equals** that of a copied pack holding the same file, and **differs** from the baseline. `interactions` shows the overridden value. A resume with a different override is refused as drift. An out-of-bounds value is refused before any save exists, naming the key and the bound. | Arms without pack copies (E-1) |
| **RU-1** [`pr-ru-1-run-manifest.md`](pr-ru-1-run-manifest.md) | `run --manifest FILE` writes a JSON manifest: inputs with content hashes, the resolved Interaction List and decisions, the outcome (head, fact count, SHA-256 fact-log digest) and a separate environment block. `mineworld reproduce MANIFEST` re-executes the run and compares. `ci_parity.py` gains a `run-manifest` key. | RU-2a (overrides are inputs), RU-3a (`sha2`, crate) | The `reproduction` and `outcome` blocks are byte-equal on macOS, Linux and Windows (AC-8). `reproduce` matches the original. Altering one byte of a configure file, of an Entity Pack under `--packs`, or of an override file makes `reproduce` refuse before running, naming the file. | A machine-written manifest instead of a hand-written one |
| **RU-2b** [`pr-ru-2b-experiment-runner.md`](pr-ru-2b-experiment-runner.md) | `mineworld experiment plan\|run\|status FILE`: typed experiment YAML (base packs, arms by merge patch or file, decisions, grid or list, replicates, seeds per Q-RUT-5/6, days, exports), an expanded run list with its own hash, child `mineworld run` processes with `--jobs N`, resume by verification, and exports per run. | RU-1, RU-2a, RU-3a | 3 arms × 5 replicates give 15 runs with recorded seeds. The runner is killed mid-experiment and resumed, and the final per-run manifests' outcomes **equal** those of an uninterrupted experiment. An out-of-bounds arm refuses the whole experiment before any run directory exists. A negative-control arm (currency symbol) gives a `spoke` content hash equal to the baseline's. | Batches defined by one file, with resume |
| **RU-3b** (medium) | `export --format parquet`: the prototype and measurements, the `DEP-` record, then the writer. The content hash is computed from the same canonical rows, so CSV and Parquet hash equal. | RU-3a | For the same save, Parquet and CSV hashes are equal. The tables load in pandas (`pyarrow`) and in R (`arrow`). An R load is recorded as NOT RUN when R is absent. | Typed columns for large exports |
| **RU-1b** (medium, conditional, Q-RUT-11) | The manifest's LLM block for hosted runs: backend, model, revision or `unpinned`, decoding parameters, prompt-template and memory-policy versions, cassette hash. Reproduction by `replay` of the save plus an offline cassette replay. | RU-1, #565 | An LLM seat's run replays offline from its cassette with no network. A changed prompt template changes the manifest. | LLM arms |

The 300-day memory bound of the overall plan's RU-3 checkpoint belongs to RU-3a, as a bounded real-lifecycle
measurement (`pr-ru-3a-export.md` V-6).

## 5. Test ownership across the step

| Layer | Owns |
| --- | --- |
| **Static** | `cargo fmt`, `clippy -D warnings`, and the type checks that make identifiers distinct. `ruff` and `pyright` for the Python reference hasher in RU-3a. |
| **Unit (Rust)** | canonical cell encoding and row hashing; payload flattening and type inference; CSV null versus empty-string round trip; merge-patch application; seed derivation against literal SHA-256 values computed outside the implementation; plan expansion (grid, list, replicate order); pack content hashing (sorted paths, dot directories excluded); manifest canonical JSON |
| **Integration / real lifecycle (Gate 2)** | real `mineworld run` on Market Town and Social Café; export of the real save; an override against a copied pack; `reproduce`; the experiment killed and resumed by a real `SIGKILL` or `TerminateProcess`; the 300-day export memory bound |
| **Gate 1 (real LLM)** | **NOT REQUIRED** for RU-3a, RU-2a, RU-1, RU-2b and RU-3b: no LLM-facing semantics change. RU-1b decides its own. |
| **CI** | Changes to `tools/cli` select `mineworld-cli`, so impact selection also runs the Godot lane (dual-platform finding C-1; today's rule stands until its coverage audit, operator 2026-12-06). The RU-1 PR changes `scripts/ci_parity.py`, so it gets one full run on its final head (CI ruling 2026-11-27). No PR is labelled `milestone`. |

Local validation follows `R-LOAD-1`: targeted tests and release-binary runs of a few simulated days. No local
full-workspace test run. Heavy builds go through `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`.

## 6. Step completion

The step is complete when all of the following hold:
- RU-3a, RU-2a, RU-1 and RU-2b are merged;
- RU-3b is merged, or the operator has explicitly decided on CSV only;
- RU-1b is merged or explicitly deferred;
- one experiment of at least 2 arms × 5 replicates runs from one file, is killed and resumed, exports its
  tables, and gives equal `reproduction`/`outcome` blocks and dataset content hashes on a second operating
  system.

That run is the overall plan's RM-1 tooling precondition. It is not RM-1 itself.
