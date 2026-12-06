# Overall — Dual platform: one shared skeleton, two product stacks

**Effort ID:** `dual-platform`
**Lifecycle:** `AGREED OVERALL PLAN` (operator, 2026-12-06: Q-DP-7, then "都同意" for Q-DP-1 … Q-DP-6;
§0.1). DP-1 is delivered; DP-2 runs in the CI lane before the MVP trial. Each later step still needs its own
PR design, and code changes need their own freeze.
**Audit base:** `origin/main @ 963f0ae5` (2026-12-05). Every number below was measured there with
`git ls-files`, `wc -l`, `stat`, `cargo metadata`/`cargo tree` and `scripts/ci_impact.py`; nothing was built.
**Author:** delegated Claude subagent for the primary coordinator, worktree
`/Users/yuema137/mineworld-worktrees/plan-dual-platform`, branch `docs/plan-dual-platform`.
**Relations (not duplicated here):**
- [`research-use/overall.md`](../research-use/overall.md) (draft PR #667) owns *what* the simulation stack
  must do (experiment runner, export, longitudinal, scale; RU-0 … RU-6). This plan owns only the
  *packaging boundary* between the two uses: code placement, dependencies, CI lanes, distribution.
- MVP-0 split (draft PR #670, `docs/MVP.md` §13): MVP-0A headless social simulation, MVP-0B town game.
  This plan gives each milestone its own stack, lane and acceptance; it adds no acceptance criterion.
- [`repo-layout/pr-rl1b-root-cleanup.md`](../repo-layout/pr-rl1b-root-cleanup.md) (`DESIGN FROZEN`, move
  after the MVP trial). Every path change here is proposed as an **addition to RL1b's path map**, not a
  second reorganization.

---

## 0. The answer in brief

1. The architecture already separates them: Systems hold no presentation concept, a headless run needs
   no renderer, and Godot is not needed to build or run the simulation. The split is **not** in the
   code's layering; it is in the **repository's packaging, CI triggers and distribution**, which
   treat everything as one game product.
2. ~90 % of the checkout (591.5 of ~654 MB) is game-only; the simulation's code and data fit in ~22 MB.
3. A sparse checkout of the shared skeleton plus the simulation stack (~22 MB, no LFS, no Godot)
   already resolves the Rust workspace and the `mineworld` binary's dependency graph. Nothing documents
   it, CI never proves it, and five small couplings would break its tests (§2.2).
4. Target: a **shared skeleton** (kernel, persistence, server, World Pack loader, Systems, Controllers,
   the `mineworld` binary) plus two **product stacks** (simulation, game), each with its own entry
   point, distribution, CI lane and acceptance. Dependency rule: `game → skeleton ← simulation`; neither
   stack depends on the other; the skeleton depends on neither.
5. Five small steps (§5). DP-1 (docs) and DP-2 (a `fast` job CI fix) can land before the MVP trial;
   the rest wait for the trial or fold into RL1b.

### 0.1 Operator rulings

| Date | Ruling (relayed by the primary coordinator) | Effect |
| --- | --- | --- |
| 2026-12-06 | **Q-DP-7 = yes**: do DP-1 and DP-2 before the MVP trial. Q-DP-1 … Q-DP-6 stay open until after the trial. | DP-1 is delivered in this PR (#671): `docs/decisions/ARC-378.md`, the `ARCHITECTURE.md` §14 note, `docs/HEADLESS_INSTALL.md` and the README sections (§8). DP-2 goes to the CI lane as its own PR. |
| 2026-12-06 | "都同意" ("agree to all"): **Q-DP-1 … Q-DP-6 answered as recommended.** Q-DP-1: one repository. Q-DP-2: add `tools/art/` to RL1b's map; `tools/launch` stays unless free. Q-DP-3: a kernel or System change may skip the Godot client tests only **after** DP-5(b)'s coverage audit; today's rule stays until then. Q-DP-4: ship a headless release archive as a GitHub release asset; each release action still needs the operator at release time. Q-DP-5: one binary, no feature flag. Q-DP-6: Lakeside is a game-stack world and Market Town is the simulation stack's reference world. | The plan becomes the **AGREED OVERALL PLAN**. Each step still needs its own PR design, and its own freeze where code changes; DP-3, DP-4 and DP-5 keep the timing in §5. The §7 recommendations are now rulings. |

## 1. Operator direction (2026-12-05, translated) and scope

- "Long term this is both a virtual-world game platform and a social-simulation platform."
- "Social simulation needs no visualization, and games need different, non-realistic interaction
  mechanisms; backend/frontend separation plus selectable mechanisms serves both."
- "The platform only guarantees it can accept flexible configs, interactions and institutions. Proving a
  config is realistic is not our job. Do not expand scope."
- "The two can share part of the skeleton; they need not be identical. Game and social simulation can be
  two separate stacks sharing some backend."

Binding: `VISION.md` §1.2 (both uses compose the **same Systems**, never parallel implementations;
removing renderers or models leaves a valid world; both reference clients stay), `CLAUDE.md` §1.1 and
§4 items 2–4, `ARCHITECTURE.md` §1, §14. "Simulation stack" and "game stack" are **packaging terms**
for this plan, not `CORE_CONCEPTS.md` terms; they name sets of paths and artifacts, never a rule set.

## 2. Audit

### 2.1 Map by layer (code = `.rs .py .gd .gdshader .sh` lines; size = checked-out bytes)

| Area (current path) | Code lines | Size | Class |
| --- | ---: | ---: | --- |
| `contracts/` `kernel/` `persistence/` | 29.7 k | 1.3 MB | skeleton |
| `server/` (WebSocket host, seats, admission) | 16.9 k | 1.4 MB | skeleton (also used by LM/human-participant research) |
| `worldpack/` `authoring/` `packages/` | 39.3 k | 1.8 MB | skeleton; **mixed**: 5.6 k of `packages/src`'s 7.4 k lines validate Presentation Packs (depictions, far fields, place glTF assets, shells) |
| `sdk/rust` `sdk/python` | 13.0 k | 0.5 MB | skeleton |
| `systems/*` (26 crates incl. `installed`) | 86.0 k | 3.4 MB | skeleton; no presentation concepts found (§2.2 C-0) |
| `cognition/` Rust (decision, installed, motivated, price-reporter, rule-controller) | 19.3 k | — | skeleton |
| `cognition/lm-controller` (Python) | 44.3 k | — | skeleton (NPCs in games, LLM people in studies) |
| `tools/cli` src / tests | 7.7 k / 60.6 k | 4.1 MB | skeleton binary; **mixed** tests: 32 of 141 test files (13.6 k lines) drive Godot |
| `tests/acceptance` `tests/support` | 14.2 k | 0.9 MB | skeleton (incl. guards that scan `clients/` for rules) |
| `worlds/` `entities/` | data (≈130 k YAML/CSV lines) | ~4 MB | content; Lakeside is game-flavoured (requires Presentation Packs) |
| `tools/weather-fetch` `tools/worldgen` `tools/onboarding` | 7.7 k | — | skeleton/authoring tools |
| `clients/agent` (Python MCP/agent player) | 19.2 k | 1.0 MB | mixed: a player client, usable by both |
| `clients/{2d,3d-spike,shared,protocol,runtime}` (Godot) | 61.1 k | 461.7 MB (214.5 MB LFS, 42 files) | **game** |
| `presentation/` (`mineworld-default` 120.4 MB, greybox, settings) | data + art | 121.6 MB | **game** (`settings/` is embedded by `mineworld far-field`) |
| `tools/{character_pipeline,asset_generation,presentation,far-field}` | 30.8 k | 8.4 MB | **game** (Blender, mesh, art tooling) |
| `tools/launch`, `packaging/`, `mineworld-{2d,3d,slice}`, `spike/` | 5.5 k | ~1 MB | **game** (bundle supervisor, launchers, history) |
| `scripts/` (CI) + `.github/` | 17.0 k + 3.7 k YAML | 1.0 MB | mixed |
| `docs/` + `.structured-coding/` | 250 k Markdown | 39.0 MB | shared |

Totals: shared skeleton + simulation ≈ 331 k code lines / 22.0 MB; game-only ≈ 97 k code lines /
591.5 MB. GitHub reports the repository at 804,876 KB of history (no LFS).

### 2.2 Couplings that block a clean split (ranked)

- **C-0 (good news).** No System contains a presentation concept: a scan of `systems/*/src`,
  `kernel/src`, `contracts/src`, `worldpack/src` for sprite/texture/mesh/glTF/Godot/animation finds only
  doc comments that forbid them (`contracts/src/spatial.rs:29`). `appearance` owns a look **key**, not
  art (`systems/appearance/README.md`). Godot tests are all `#[ignore]`d, so `cargo test` needs no Godot.
- **C-1 CI: every kernel or System change runs the Godot lane.** `scripts/ci_impact.py:386-390`: when
  the selection reaches `mineworld-cli` (it links every crate), `selection.godot = True` and the
  binary-driving Python areas run. Measured: commit `1d2c67cb` (one file, `systems/bodies/src/shove.rs`)
  → `mineworld-bodies and 29 dependent package(s)`, `"godot": true`. Any `worlds/` or `entities/` change
  does the same (`CONTENT_ROOTS`, `ci_impact.py:89, 411-418`). `impact-godot` is 3 shards × ≤ 60 min
  (`ci.yml:323-344`).
- **C-2 CI: the required `fast` job installs Godot on every code change.** `ci.yml:130-147` downloads
  the pinned Godot, parses every GDScript file (`scripts/ci_gdparse.py`) and runs a 3D-client probe
  regression whenever `code == 'true'`, though neither can change unless `.gd` files or the Godot pin
  change.
- **C-3 Simulation-rule tests need a Presentation Pack root.** 17 non-Godot `tools/cli/tests` files pass
  `--packs presentation/mineworld-default` (e.g. `needs_sections.rs:123`, `sleep_sections.rs:79`,
  `activity_length.rs:49`, `requirements.rs:181`), because their fixture world Lakeside `requires:`
  `mineworld-default-2d`/`-3d` (`worlds/lakeside/world.yaml:35-39`) and ARC-102 refuses a required
  Presentation Pack without that world's far field. The Docker server image copies Presentation Pack
  manifests and far fields for the same reason (`Dockerfile:49-57`).
- **C-4 Presentation-pack schemas live in the shared `packages` crate.** 5.6 k lines
  (`packages/src/{depiction*,far_field*,place_asset,shells}.rs`) sit in a crate that `worldpack`, `sdk`,
  every Controller and the CLI depend on (`cargo tree -i mineworld-packages`), so a depiction-schema
  edit rebuilds and retests the simulation stack and, by C-1, triggers Godot. No heavy dependency is
  pulled (only serde/semver/spdx/schemars).
- **C-5 One Python workspace, one dev group.** Root `pyproject.toml` `[dependency-groups] dev` pins the
  character pipeline's numpy, libigl, trimesh, python-fcl and pillow (DEP-142/143) for every `uv sync`,
  next to the LM controller and SDK.
- **C-6 Distribution is game-only.** `release.yml` builds one bundle (server + Godot runtime + both
  clients, `scripts/package.py --clients 2d,3d`) published to itch.io (`publish.yml`); no headless
  artifact exists. The README Quick start requires Rust, Godot 4.7 and Git LFS before any command.
- **C-7 The CLI mixes uses, lightly.** Of 16 subcommands (two hidden), `far-field` is game-only and embeds
  `presentation/settings/*` via `include_str!` (`tools/cli/src/far_field_cmd.rs:56-64`); `server`
  serves both; `run --headless`, `biography`, `perceived`, `inspect`, `replay` are the simulation
  surface; the rest are shared authoring. `run` imports `mineworld_server::WorldInstanceId` only
  (`run.rs:39`). Not a blocker.

### 2.3 Minimal install today

| | Social scientist (headless) | Game player |
| --- | --- | --- |
| Toolchain | Rust 1.97.1 (rustup auto); Python 3.12 + uv only for LLM people | Rust + Godot 4.7 + Git LFS (README) |
| Clone | full: ~786 MiB history + ~440 MB checkout; with `git lfs install` (as README says) another 214.5 MB of cast models it never reads | the same, plus `git lfs pull` |
| Run | `cargo run -p mineworld-cli -- run worlds/market-town --headless --seed 7 --days 30 --save out`, then `biography`/`perceived`/`inspect` (no export yet: #667 G-3) | `./mineworld-2d`, `./mineworld-slice --world` |
| Build | `mineworld-cli`: 208 crates incl. axum/tokio-tungstenite/rusqlite (the server is linked in) | same + Godot import of both clients |
| Possible but undocumented | `GIT_LFS_SKIP_SMUDGE=1` + sparse cone of 22 paths (§4 "sim cone") = **22 MB**; `cargo metadata` and `cargo tree -p mineworld-cli` resolve there (verified; not built) | a release bundle (none published yet) |

## 3. Target shape

```text
             ┌──────── game stack ────────┐        ┌──── simulation stack ────┐
             │ clients/ (2d, 3d, shared,  │        │ experiment runner, export │
             │ protocol, runtime)         │        │ (research-use RU-1..RU-3) │
             │ presentation packs, art    │        │ research World Packs      │
             │ tools, launchers, bundle   │        │ headless docs + recipes   │
             └────────────┬───────────────┘        └────────────┬──────────────┘
                          │  wire protocol / Observations       │  facts, saves, snapshots
                          ▼                                     ▼
   ┌──────────────────────────── shared skeleton ─────────────────────────────┐
   │ contracts · kernel · persistence · packages(identity) · worldpack ·       │
   │ authoring · server · sdk · System Packs · Controller Packs · `mineworld`  │
   │ binary · worlds/entities content · acceptance guards                      │
   └───────────────────────────────────────────────────────────────────────────┘
```

Invariants (proposed, I-DP-n):
- **I-DP-1** The skeleton never depends on a game-stack or simulation-stack path (crate, include, test
  fixture), except guard tests that *scan* clients for forbidden rules.
- **I-DP-2** Neither stack holds a rule. Both compose the same Systems (`VISION.md` §1.2); a mechanism
  difference is a World Pack choice (research-use §2.2 L1–L4), never a stack-specific code path.
- **I-DP-3** Removing every game-stack path leaves the skeleton's full headless suite green — proved
  mechanically by the existing removability tool, extended (DP-3).

| | Simulation stack | Game stack |
| --- | --- | --- |
| Entry point | `mineworld run --headless` today; `mineworld experiment` later (#667 RU-2) | `bin/mineworld-2d`, `bin/mineworld-3d`, bundle launchers |
| Distribution | `mineworld` binary archive per OS + the existing server Docker image + a documented sparse clone; no Godot, no LFS | the existing itch.io bundle (`release.yml`/`publish.yml`) |
| CI lane | `fast` without Godot + `impact-core` + `impact-python` (lm-controller, sdk) | `impact-godot` + `farfield` + pipeline/asset checks, triggered by game paths or the wire (Q-DP-3) |
| Acceptance | MVP-0A A-1 … A-9 (#670), then research-use RM-1 | MVP-0B B-0 … B-5 (#670) |

## 4. What moves where (all as additions to RL1b's path map; RL1b targets shown)

| Current | RL1b target (frozen) | Proposed addition | Stack |
| --- | --- | --- | --- |
| `contracts/ kernel/ persistence/ packages/ worldpack/ server/ authoring/` | `crates/<same>/` | none | skeleton |
| `systems/ cognition/ worlds/ entities/` | `packs/<same>/` | none | skeleton |
| `presentation/` | `packs/presentation/` | none | game |
| `clients/{2d,3d-spike,shared,protocol,runtime}` | unchanged | none (RL1b leaves `clients/`) | game |
| `clients/agent` | unchanged | none | shared client |
| `tools/{character_pipeline,asset_generation,presentation,far-field}` | unchanged | **`tools/art/<same>/`** (Q-DP-2) | game |
| `tools/launch`, `packaging/`, `Dockerfile` | `tools/launch`, `tools/packaging/` | **`tools/launch` → `tools/packaging/launch/`** (optional, Q-DP-2) | game / dist |
| `mineworld-{2d,3d,slice}` | `bin/` | none | game |
| `packages/src/{depiction*,far_field*,place_asset,shells}.rs` | unchanged | **new crate `crates/presentation-packages`** (DP-5, a refactor, not part of RL1b) | game-facing skeleton |
| root `pyproject.toml` dev group | unchanged | **split into `dev` and `art` groups** (DP-4) | — |
| — | — | **stack map**: one list of game-stack path prefixes, owned by `scripts/ci_impact.py` (already has `GODOT_PREFIXES`, `REMOVABILITY_PREFIXES`) and read by DP-3/DP-4 | — |

Sim cone (sparse checkout, verified to resolve at `963f0ae5`): `.cargo .config contracts kernel
persistence packages worldpack server authoring sdk/rust systems cognition/{decision,installed,motivated,
price-reporter,rule-controller} tools/cli tools/launch tools/weather-fetch tests/acceptance tests/support
worlds entities presentation/settings` (+ `sdk/python cognition/lm-controller` for LLM people). After
RL1b the cone shrinks to `crates packs/{systems,cognition,worlds,entities} sdk tools/cli tests`.

## 5. Steps (ordered, each independently valuable)

**DP-1 — Record the boundary (docs only). Pre-trial: yes (cheap, no risk).**
A decision record, `ARC-378` "One shared skeleton, two product stacks", holding §3's invariants and
stack sets. A dated note in `ARCHITECTURE.md` §14. A headless-only install specification,
`docs/HEADLESS_INSTALL.md`: a sparse partial clone, no Godot and no LFS. Short README and README.zh-CN
sections link to it. The guide is not changed: its pages run in CI, and the cone gets a CI proof only
with DP-3. The record coordinates with research-use RU-0's `VISION.md` amendment and does not repeat
it. **Status: delivered in #671 (§8).**

**DP-2 — `fast` stops installing Godot unless GDScript can have changed. Pre-trial: yes (CI-only,
low risk).** `fast`'s Godot install, `ci_gdparse.py` and the probe regression run only when a
`GODOT_PREFIXES` path or `scripts/ci_godot.py` changed (C-2). A GDScript parse result cannot change
otherwise. Per the CI ruling the PR gets one full run on its final head. Value: every skeleton PR's
required check gets shorter, with no coverage loss.

**DP-3 — Prove the split: `ci_removability.py --target game`. After the trial.**
Extend the existing removability tool (today `lm` and `3d`) with a `game` target that deletes every
stack-map game path and runs fmt, clippy and the core suite headless. First in report-only mode, to list
what breaks; then fix C-3: the 17 simulation-rule tests stop depending on Lakeside's Presentation Pack
roots (use Social Café/Market Town, or skip with the `SKIPPED: … absent` convention of 16e D-e-3). The
`removability` job gains the target. Value: I-DP-3 becomes a gate, and the "sim cone" recipe of DP-1
is proved on every relevant PR.

**DP-4 — Fold the paths into RL1b; split the Python dev group. After the trial, inside the RL1b
window.** Add the §4 rows (`tools/art/`, optional `tools/packaging/launch/`) to RL1b's combined map so
every branch pays one rewrite. In the same window or just after, move the art geometry pins to a
`[dependency-groups] art` group and pass `--group art` in the pipeline layer (C-5). Value: one
reorganization, not two; `uv sync` for a researcher installs no mesh libraries.

**DP-5 — Distribution and CI lane per stack. After MVP-0A/0B acceptance.**
(a) `release.yml` also publishes the `mineworld` binary it already builds, per OS, with `worlds/` and
`entities/`, as a "headless" archive (no Godot, no launcher); the operator decides the channel (Q-DP-4).
(b) Narrow C-1: Godot client tests run when game paths, `contracts/`, `server/src/protocol*`, the SDK
wire, or the reviewed frame/observation fixtures (`server/tests/frames/`, `tests/fixtures/observations/`)
change — not whenever the binary is selected — but only after an audit shows those fixtures cover every
disclosed payload a client reads (Q-DP-3). (c) Optional: split C-4's presentation-pack schemas into
their own crate so a depiction edit no longer rebuilds Controllers and the SDK.

Pre-trial eligible: DP-1, DP-2. Everything else waits (RL1b's own timing ruling; the trial head stays
functional-only).

## 6. Non-goals

- No realism, calibration, validation or provenance machinery (operator 2026-12-05; research-use §1.3).
- No forked rules, no stack-specific Systems, no `if simulation { … }` paths; no second loader, server
  or binary.
- No new framework, build system, monorepo tool or package manager; the stack map is a list in the
  existing CI script, the proof is the existing removability tool.
- No second repository and no change to the frozen RL1b decisions, only additions to its path map.
- No change to MVP-0A/0B acceptance; no change to the experiment/export scope owned by #667.
- No removal or demotion of either reference client.

## 7. Questions for the operator (all ruled 2026-12-06 as recommended; §0.1)

| # | Question | Recommendation |
| --- | --- | --- |
| **Q-DP-1** | One repository with two stacks, or split the game assets into a second repository now? | **One repository.** The skeleton and both clients move together through the wire contract; a sparse cone already gives researchers 22 MB. Revisit only if history size, not checkout size, becomes the complaint (786 MiB today). |
| **Q-DP-2** | Group the game art tools under `tools/art/` (and optionally `tools/launch` under `tools/packaging/`) in RL1b's map? | **Yes for `tools/art/`** (one cone line, one CI prefix); **no for `tools/launch`** unless RL1b's implementer finds it free: it is a workspace crate and the gain is small. |
| **Q-DP-3** | May a kernel/System change skip the Godot client tests when no wire path and no reviewed frame/observation fixture changed? | **Yes, but only after DP-5(b)'s coverage audit**; until then keep today's rule. Any undecidable change keeps running the full lane (CI ruling 2026-11-27). |
| **Q-DP-4** | Ship a headless archive (binary + worlds + entities) in releases, and where? | **Yes, as a GitHub release asset beside the bundle**, not on itch.io; same version and checksums. Docker image stays as is. |
| **Q-DP-5** | One `mineworld` binary for both stacks, or feature-gate game-only commands (`far-field`, Presentation Pack validation)? | **One binary, no feature flag.** The weight is small (no heavy dependency), a flag doubles the test matrix, and validating a Presentation Pack is a platform function. |
| **Q-DP-6** | Is Lakeside a game-stack world (requires Presentation Packs) and Market Town the simulation stack's reference world? | **Yes.** No contract change to ARC-54/ARC-102; simulation-rule tests use worlds that do not require a Presentation Pack (DP-3). |
| **Q-DP-7** | Land DP-1 and DP-2 before the MVP trial? | **Yes.** Docs plus a CI condition; neither touches the trial's code. |

## 8. DP-1 evidence (2026-12-06)

The headless install of `docs/HEADLESS_INSTALL.md` §2 was run in a fresh clone from GitHub, in
`/Users/yuema137/mineworld-worktrees/_scratch/dp1-headless/`, on macOS. The clone was deleted afterwards.

| Command | Result |
| --- | --- |
| `git clone --filter=blob:none --no-checkout https://github.com/yuema137/MineWorld` | PASS; 1.1 s; `.git` 6.6 MB; 4 260 commits; `origin/main` = `963f0ae5` |
| `git sparse-checkout set --cone …` (the 23 paths) then `git checkout main` | PASS; checkout plus `.git` = 33 MB (`.git` 12 MB); `git lfs ls-files` printed nothing, so LFS was never invoked |
| `cargo build --release -p mineworld-cli` (through `cast-slots/with-slot.sh`, after `PRIORITY_ONLY` cleared) | PASS; 1 min 41 s with a warm `~/.cargo` registry; `target/release/mineworld` is 42.6 MB |
| `mineworld validate worlds/market-town` | PASS; exit 0; prints "worlds/market-town is a valid World Pack." |
| `mineworld run worlds/market-town --headless --seed 7 --days 3 --save ../market-town-run` | PASS; exit 0; `faults 0`; 10 917 facts; 1.6 s wall |
| `mineworld inspect ../market-town-run` | PASS; exit 0; lists the save, all 22 systems and the head revision |
| `validate` of `worlds/social-cafe` and `worlds/bodies-yard` | PASS; exit 0 each |
| `validate worlds/lakeside` (expected refusal, §4 of the spec) | PASS as documented; exit 1, "requires: mineworld-default-2d is not in this build, and no pack directory was given" |

Checks: `scripts/check_decision_ids.py` (277 ids, all distinct; index current) and
`scripts/check_doc_headings.py` (257 numbered sections, none duplicated). Both PASS.

Not verified:
- the Windows PowerShell form;
- Linux;
- a cold `~/.cargo` cache.

These are stated as such in the spec. The guide's CI covers a full-clone build on all three platforms; the
cone gets a CI proof with DP-3.
