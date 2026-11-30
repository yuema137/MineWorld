# PR RL1b — Amendment to RL1: a root of about twenty entries

**`DESIGN FROZEN 2026-11-29 — revision 2, operator approved in the primary session ("好的 同意", then "可以" to the
§0.1 rulings: move after the MVP trial; non-pack crates to crates/; cargo-deny at .cargo/; rewrite exceptions;
user-visible bin/ and packs/worlds/ paths). Red-team fixes applied (§10). Implementation runs in a fresh execution
session; the move itself waits for the post-trial window.`**

Revision 1 (`6750c10d`) received red-team verdict FREEZE-AFTER-FIXES
(`/Users/yuema137/mineworld-worktrees/_reviews/629-20261129.md`). Revision 2 applies the operator's rulings
and the six correctness items; §10 traces each finding.

**Amends:** [`pr-rl1-top-level-layout.md`](pr-rl1-top-level-layout.md) (RL1, `DESIGN FROZEN 2026-11-27`,
Option 1). RL1 stays authoritative for everything this file does not change: its invariants I-RL-1 …
I-RL-7, preserve list P-1 … P-4, validation V-1 … V-12, acceptance A-RL-1 … A-RL-10, material stops S-1 …
S-7, its path map §1.4 (with the one exception in Q-RL1b-7) and its in-flight-branch recipe §6. Where this
file changes one of them, the change is stated as a delta with its RL1 identifier.
**Requirement (operator, 2026-11-29):** "现在的顶层文件太多了啊，你要记得organize一下，整个repo应该比较干净，
结构化，而不是一大堆文件" ("the top level still has too many files; remember to organize it — the whole
repository should be fairly clean and structured, not a heap of files"). RL1 (39 → 29 visible entries) is
not enough for this requirement; it has also not run yet.
**Effort:** `repo-layout`. This file is an amendment design to RL1; if frozen, RL1 and RL1b execute as
**one PR** in one window (§7).
**Author:** design session, 2026-11-29, worktree `/Users/yuema137/mineworld-worktrees/design-rl1b`,
branch `docs/pr-design-rl1b`.
**Audit base:** `origin/main @ 07aa23063758d365c69ad14d0df48587f95c42b6`. Every count below was measured
there with `git ls-tree`, `git ls-files` and `git grep`. Counts marked *approx.* use the pattern
`(^|[^A-Za-z0-9_./-])<folder>/` and over-count prose; the implementation re-measures exactly with
`relayout.py --list` (§5) and records the lists in RL1 §10.
**Placeholder ids:** Q-RL1b-n (decisions), I-RL1b-n (invariants added), V-RL1b-n (validation added),
A-RL1b-n (acceptance added), S-RL1b-n (stops added), C-n (commits).

---

## 0. Decisions for the operator (plain language, each with a recommendation)

The table below is the decision record as drafted in revision 1. Where §0.1's rulings differ, **§0.1 binds**
and the row is marked. Result: the §1.3 tree, **21 visible root entries** (from 39 today; RL1 alone gives 29).

### 0.1 Operator rulings (binding)

| Date | Source | Ruling (quoted) | Effect |
| --- | --- | --- | --- |
| 2026-11-29 | operator, relayed by the coordinator (red-team review addendum) | "好的 同意" ("fine, agreed") — the direction: `packs/`, one PR, as recommended | Q-RL1b-1 A, Q-RL1b-2 A, Q-RL1b-12 A and the other recommendations stand, except as amended by the next row |
| 2026-11-29 | operator, relayed by the coordinator; the operator replied "可以" ("OK") to the following rulings | **Timing:** "the move happens right after the MVP trial, not before it. Land the relayout.py extension and its CI checks now, and tag the last pre-move head." | **Q-RL1b-13 → B** (after the trial). §7 rewritten: tool extension + CI checks land now (inert); tag `pre-layout-move` on the last pre-move `main` head |
| 2026-11-29 | same | **Non-pack crates:** "systems/installed, cognition/installed and cognition/decision go to crates/, not packs/, so that packs/ holds only packs and the term stays exact." | §1.4 gains three entries: `crates/installed-systems`, `crates/installed-models`, `crates/decision`; I-RL1b-5 (`packs/` holds only packs) |
| 2026-11-29 | same | **cargo-deny:** "if the dry run shows it discovers its config in .cargo/, put it there; if not, use .config/deny.toml. Settle this by experiment." | Experiment run (§2.1): cargo-deny 0.20.2 discovers `.cargo/deny.toml` → **Q-RL1b-8 → `.cargo/deny.toml`**, no `--config` flag; R-1 dropped; the dry run re-confirms on the real tree (V-RL1b-3) |
| 2026-11-29 | same | **Rewrite exceptions:** "The tool may rewrite the scripts/… command lines in CLAUDE.md and .structured-coding/standards.md, as explicit rewrite exceptions." | §5.1 item 9: both files are rewritten in full for moved paths (not links-only); the skill's own `.claude/skills/structured-coding/scripts/` is never rewritten |
| 2026-11-29 | same | **User-visible paths:** "The user-visible path changes (bin/, packs/worlds/) are accepted. README and the guide update in the same change." | I-RL1b-2 accepted; README, `README.zh-CN.md` and `docs/guide/**` (with mirrors) are updated in C3, verified by the guide tests |
| 2026-11-29 | same | "Also apply the red team's other fixes": ARC-35 synthetic allowed/refused self-tests; a client path existence check and both clients' checks run from the bundle; a test that `.clippy.toml` and `clippy.toml` never coexist | §5.3, V-RL1b-1, V-RL1b-5, V-RL1b-6 |

### 0.2 Decisions as drafted (revision 1), with their rulings

| # | Question | Options | Recommendation and why |
| --- | --- | --- | --- |
| **Q-RL1b-1** | How far to go? | **A** RL1b, 21 visible entries (§1.3) · **B** RL1 as frozen, 29 · **C** A plus two convention breaks (`CHANGELOG.md` and `README.zh-CN.md` into `docs/`), 19 | **A.** Every file left at the root is there because a tool's lookup rule or a documented convention puts it there (§2); every folder is one layer of the architecture. C saves two entries by breaking the repository's own rule that a mirror sits beside its English original (`tools/cli/tests/guide/run_guide.rs:187`, "A mirror without its English page is a …") and the changelog convention, for no tool benefit. |
| **Q-RL1b-2** | Do the five pack-type folders (`systems/`, `cognition/`, `worlds/`, `entities/`, `presentation/`) move under one `packs/` folder? This **reverses RL1 Q-RL-2 A** and adopts the part of RL1 Option 2 that groups packs. | **A** `packs/<type>/`, names inside unchanged · **B** keep five root folders (RL1) · **C** `content/` for the three data-pack folders only (`worlds`, `entities`, `presentation`) | **A.** It is the largest single cut (5 → 1) and it reads as the extension model: one folder of things you install, beside the kernel (`crates/`) and the clients. "Pack" is already the defined term (`CORE_CONCEPTS.md`, `MODULE_SPEC.md`), so `packs/` introduces no synonym; `content/` would be a new, undefined word and would split Controller and System Packs from data packs for no architectural reason. The pack format itself has no repository-path rule (§3.1), so nothing in `PACKAGE_FORMAT.md` fights it. The cost is four reviewed contract notes (`MODULE_SPEC.md` §3.1 install recipe, `ARC-33` workspace glob, `ARC-80` bundle layout, `ARC-35` history predicate — §3.2–§3.5) and user-visible paths in the guide (`bin/mineworld-2d --world packs/worlds/market-town`). **Ruled A, amended (§0.1):** the three non-pack crates in these folders (`systems/installed`, `cognition/installed`, `cognition/decision`) go to `crates/`, so `packs/` holds only packs. |
| **Q-RL1b-3** | With Q-RL1b-2 A, what does the downloadable bundle and the Docker runtime image look like? `ARC-80`: "Under `runtime/`, every file the clients read from disk keeps its path relative to the repository root, so one argument locates all of them." | **A** keep that rule: the bundle becomes `runtime/packs/presentation/…`, `runtime/packs/worlds/…`; the image `/opt/mineworld/packs/…`; both clients' root-relative defaults move with it · **B** keep the old bundle layout and map paths in `scripts/package.py` | **A.** One rule ("the bundle mirrors the repository") stays true and testable; B creates a second layout and a translation table that every future client path must remember — exactly the coupling `ARC-80` was written to avoid. Both clients change the same way, in the same commit, verified by both clients' checks (I-RL1b-2). `ARC-80` gets a dated note. |
| **Q-RL1b-4** | Python: a `python/` folder for all Python (`sdk/python`, `cognition/lm-controller`, `clients/agent`, `tools/onboarding`), or keep each where its layer is? | **A** keep by layer; `pyproject.toml` + `uv.lock` stay at the root · **B** `python/…`, uv workspace root moved into it | **A.** The four uv members belong to four different layers (SDK, Controller Pack, client, tool); grouping by language breaks RL1's layout rule "one folder per architectural layer or pack type" and would put the removable LM Controller Pack (`ci_removability.py --target lm`) outside `packs/`. B saves one root folder but no root files would leave (`pyproject.toml`/`uv.lock` only move if every member is below them). |
| **Q-RL1b-5** | `sdk/` (`sdk/rust` crate + `sdk/python` package) | **A** keep `sdk/{rust,python}` · **B** `crates/sdk` + `python/sdk` | **A.** It is the pack author's boundary, one concept in two languages; splitting it to save one entry hides it. 50 code lines name it (*approx.*); no change. |
| **Q-RL1b-6** | `scripts/` (37 files: CI and repository checks) → `tools/ci/`. This **reverses RL1 Q-RL-6 A**. | **A** move; the 26 `ROOT = …parent.parent` computations become a reviewed patch (§5.2 R-2) · **B** keep `scripts/` at the root | **A.** Scripts are tools; two root folders for "programs developers run" is the clutter the operator objects to. RL1 rejected it for depth bugs and the then-active `ci/econ-*` lanes; the tool now owns depth patches and re-runs on every branch (§6), which removes both reasons. ~447 code lines and 112 workflow references (*approx.*) are rewritten by the tool. |
| **Q-RL1b-7** | Where do the release templates (`packaging/`) and the container build (`Dockerfile`, `.dockerignore`) go? **Changes RL1 Q-RL-5 A** (`scripts/bundle/`). | **A** `tools/packaging/` holding the templates and `Dockerfile` + `Dockerfile.dockerignore` · **B** RL1's `scripts/bundle/`, Dockerfile at the root | **A.** Both are inputs to distribution builds; Docker's documented per-Dockerfile ignore file (§2) lets both leave the root with identical build contents. RL1's reason for the name `bundle` (a `packaging/` folder on `sys.path[0]` of `scripts/` shadows the PyPI `packaging` module) does not apply: `tools/packaging/` is not the directory of any script (`sys.path[0]` for `tools/ci/x.py` is `tools/ci/`). |
| **Q-RL1b-8** | Where does `deny.toml` go? | **A** (rev. 1) `.config/deny.toml`, with `--config` at the one call in `scripts/ci_layer.py` · **A′** `.cargo/deny.toml`, if cargo-deny finds it there by itself · **B** keep at the root | **Ruled (§0.1): settle by experiment.** The experiment (§2.1) shows cargo-deny 0.20.2 finds `.cargo/deny.toml` with no flag, so the answer is **A′**. A bare `cargo deny check` keeps the policy, and no CLI flag or caller edit is needed. Revision 1's A would have given a bare run the default policy instead: the same experiment shows `.config/deny.toml` is not discovered. |
| **Q-RL1b-9** | `clippy.toml` | **A** rename to `.clippy.toml` at the root · **B** keep · **C** `.config/clippy.toml` via `CLIPPY_CONF_DIR` | **A.** Clippy accepts both names in the same nearest-ancestor search (§2), so behaviour is identical. Clippy errors when both names exist in one directory, so the rename is a `git mv`, never a copy, and a check enforces it (V-RL1b-6). **C is wrong:** `CLIPPY_CONF_DIR` replaces the starting directory for *every* crate, so the per-crate `clippy.toml` files of `cognition/{decision,motivated,price-reporter,rule-controller}` (which forbid interior mutability for decision models, `MODULE_SPEC.md` §5.1) would stop applying. |
| **Q-RL1b-10** | Do `CLAUDE.md` and `AGENTS.md` stay? | **A** both stay · **B** `CLAUDE.md` → `.claude/CLAUDE.md` | **A.** Claude Code reads `./CLAUDE.md` or `./.claude/CLAUDE.md`, but its `AGENTS.md` fallback is keyed to "a `CLAUDE.md` … in your working directory or above it" (§2), so B risks Claude reading the 9-line pointer instead of the specification; `CLAUDE.md` is also cited from hundreds of files. Other agents read root `AGENTS.md` by convention. |
| **Q-RL1b-11** | `ARC-35`'s acceptance test judges **historical** merges by path prefix (`tests/acceptance/tests/ac1_composability.rs:171-176`, `allowed()`: `systems/`, `worlds/`). After Q-RL1b-2 a future merge touches `packs/systems/`. | **A** a reviewed patch: `allowed()` maps each diffed path through the layout path map before judging (old-era paths pass unchanged, new-era paths are read back to old), with a dated `ARC-35` note · **B** list both prefixes literally | **A.** One rule, no duplicated prefix list, and it is the same path map the layout record publishes. RL1's S-5 ("a P-1 history-pinned literal would have to change") is answered by not changing the literal: the old prefixes stay and the mapping is added. |
| **Q-RL1b-12** | Commit and PR shape | **A** one PR: C1 = RL1 C1, C2 = RL1 C2 (spike), C3 = RL1b moves; the tool runs the **combined** map, so a branch runs it once · **B** two PRs (RL1 now, RL1b later) | **A.** Every open branch pays the merge-and-rewrite cost once, not twice; C3 is still separately reviewable and revertible (§4). |
| **Q-RL1b-13** | When? | **A** right after the MVP-critical PRs merge — #613, #551, #565, #605, #582, #597 (FE-b) — and **before** the MVP trial · **B** after the whole trial (RL1's current plan) | **Ruled B (§0.1): right after the MVP trial**, with the tool extension and its CI checks landed now and the last pre-move head tagged; the red team's reason (the trial head stays functional-only, so a trial defect has one suspect) prevailed. Revision 1 recommended **A**: The trial then exercises the final layout, and the milestone handoff (#592) and the operator's test list are written once with `bin/…` and `packs/…` paths instead of being rewritten after the trial. The six PRs are the ones the trial cannot run without; every other open PR rebases mechanically (§6). Waiting for the whole trial lets more PRs open against the old tree and grows the rewrite. |
| **Q-RL1b-14** | `tools/cli` → `crates/cli` (RL1 "Deferred") | **A** still deferred · **B** include | **A.** It does not change the root count, and its ~144 code lines plus the guide's `cargo run -p` commands are churn without clutter benefit. |

---

## 1. Before / RL1 / RL1b

### 1.1 Today (`git ls-tree --name-only 07aa2306`: 39 visible + 8 dot entries)

```text
.cargo/ .claude/ .config/ .github/ .structured-coding/ .dockerignore .gitattributes .gitignore
AGENTS.md CHANGELOG.md CITATION.cff CLAUDE.md LICENSE NOTICE README.md README.zh-CN.md        8 docs/legal
Cargo.toml Cargo.lock rust-toolchain.toml clippy.toml deny.toml pyproject.toml uv.lock Dockerfile   8 config
mineworld-2d mineworld-3d mineworld-slice                                                 3 launchers
authoring contracts kernel packages persistence server worldpack                          7 crates
sdk systems cognition worlds entities presentation                                        6
clients tools scripts packaging tests docs spike                                          7
```

### 1.2 RL1 as frozen: 29 visible entries (see RL1 §1.2)

### 1.3 RL1b target: 21 visible + 8 dot entries

```text
.cargo/ (config.toml, deny.toml)  .claude/  .config/ (nextest.toml)  .github/  .structured-coding/
.clippy.toml  .gitattributes  .gitignore

AGENTS.md  CLAUDE.md  README.md  README.zh-CN.md          agent and human entry points
LICENSE  NOTICE  CHANGELOG.md  CITATION.cff                 legal and release
Cargo.toml  Cargo.lock  rust-toolchain.toml                 Rust workspace root
pyproject.toml  uv.lock                                     Python workspace root

bin/       mineworld-2d  mineworld-slice  mineworld-3d                       developer launchers
crates/    contracts kernel persistence packages worldpack server authoring  kernel and host (RL1)
           installed-systems installed-models decision                       registries, decision-list reader
packs/     systems/ cognition/ worlds/ entities/ presentation/               packs only (I-RL1b-5)
clients/   2d 3d-spike agent protocol runtime shared                         unchanged
sdk/       rust/ python/                                                     unchanged
tools/     cli launch weather-fetch onboarding worldgen far-field presentation
           asset_generation character_pipeline
           ci/          (← scripts/)
           packaging/   (← packaging/, Dockerfile, .dockerignore → Dockerfile.dockerignore)
tests/     acceptance support fixtures                                       unchanged
docs/      specifications, guide, decisions (+ history/renderer-spike/, RL1 C2)
```

13 files, 8 folders. The order reads `ENGINEERING_STANDARDS.md` §6's dependency direction: `crates/` ←
`sdk/` ← `packs/`; `clients/` observe over the protocol; `tools/`, `tests/`, `docs/` sit outside the
runtime. Two crates in `crates/` point the other way by design and already did at the old paths: the
registries `installed-systems` and `installed-models` list the installed packs (each depends on every pack it
lists), and `worldpack` and the CLI read them. They are the composition point, not kernel code. Kernel
ignorance is unchanged (RL1 I-RL-7): `kernel` and `contracts` depend on neither.

### 1.4 Path map added by RL1b (on top of RL1 §1.4)

| Old | New | Note |
| --- | --- | --- |
| `systems/installed/` (`mineworld-installed-systems`) | `crates/installed-systems/` | §0.1 non-pack crates; listed before the folder entries (most specific first) |
| `cognition/installed/` (`mineworld-installed-models`) | `crates/installed-models/` | §0.1 |
| `cognition/decision/` (`mineworld-decision`; keeps its own `clippy.toml`) | `crates/decision/` | §0.1 |
| `systems/`, `cognition/`, `worlds/`, `entities/`, `presentation/` (the rest) | `packs/<same>/` | Q-RL1b-2 |
| `scripts/` | `tools/ci/` | Q-RL1b-6 |
| `packaging/` | `tools/packaging/` | **replaces** RL1's `packaging/ → scripts/bundle/` (Q-RL1b-7) |
| `Dockerfile` | `tools/packaging/Dockerfile` | Q-RL1b-7 |
| `.dockerignore` | `tools/packaging/Dockerfile.dockerignore` | Q-RL1b-7 |
| `deny.toml` | `.cargo/deny.toml` | Q-RL1b-8 as ruled (§2.1 experiment) |
| `clippy.toml` | `.clippy.toml` | Q-RL1b-9 |

Not moved: `clients/`, `sdk/`, `tools/<existing>`, `tests/`, `docs/`, the 13 root files.

---

## 2. Root files: what must stay, by each tool's actual lookup rule

| File | Lookup rule (source) | Verdict |
| --- | --- | --- |
| `Cargo.toml`, `Cargo.lock` | Cargo finds the workspace root by searching upward from the current manifest for a `[workspace]` manifest, and writes `Cargo.lock` beside it (The Cargo Book, "Workspaces" and "Cargo.toml vs Cargo.lock"). | **Stay.** A workspace root anywhere but the top would leave the root without a Cargo entry point. |
| `rust-toolchain.toml` | rustup: the toolchain file "is discovered by walking up the directory tree toward the filesystem root"; no `.config/` location exists (rustup book, "Overrides"). | **Stay.** It must be at or above every crate. |
| `clippy.toml` | Clippy starts at `CLIPPY_CONF_DIR`, else `CARGO_MANIFEST_DIR`, else the current directory, looks for `clippy.toml` **or `.clippy.toml`**, and "will walk up the directory tree … until it finds one"; no `.config/` (Clippy book, "Configuring Clippy"). | **Rename** to `.clippy.toml` (Q-RL1b-9). Not `CLIPPY_CONF_DIR`: it would override the four per-crate files in `packs/cognition/*`. |
| `deny.toml` | cargo-deny's book says only that `--config` "Defaults to `<cwd>/deny.toml` if not specified" (CLI common options). The installed 0.20.2 does more than that: it also finds `.deny.toml` and `.cargo/deny.toml`, including from a subdirectory. It does not find `.config/deny.toml` (§2.1). | **Move** to `.cargo/deny.toml`. A bare `cargo deny check` keeps the policy, and no caller changes (Q-RL1b-8 as ruled). |
| `pyproject.toml`, `uv.lock` | uv: a workspace is a `pyproject.toml` with `[tool.uv.workspace]`; members are globs relative to it; one shared lockfile beside the root (uv docs, "Workspaces"). Members today: `sdk/python`, `cognition/lm-controller`, `clients/agent`, `tools/onboarding`. | **Stay** (Q-RL1b-4 A). `uv.lock` *contents* change: three `editable = "cognition/lm-controller"` sources become `packs/cognition/lm-controller` (§3.6). |
| `Dockerfile` | Any path via `docker build -f` / `docker/build-push-action` `file:`; CI uses `context: .` (`.github/actions/layer/action.yml:31`, `ci.yml:644,682`, `nightly.yml:94,135`). | **Move** (Q-RL1b-7); each of those steps gains `file: tools/packaging/Dockerfile`. |
| `.dockerignore` | BuildKit: "Place your ignore-file in the same directory as the Dockerfile, and prefix the ignore-file with the name of the Dockerfile"; it "takes precedence over the `.dockerignore` file at the root of the build context" (Docker docs, "Build context"). Patterns stay relative to the context root. `docker/build-push-action` always uses BuildKit. | **Move** to `tools/packaging/Dockerfile.dockerignore`, contents rewritten only for moved paths (`presentation/` → `packs/presentation/`, launchers → `bin/`). |
| `README.md` | GitHub shows a README from `.github/`, then the root, then `docs/` (GitHub docs, "About READMEs"). | **Stay.** The root is the one place every reader and every mirror of the repository looks. |
| `README.zh-CN.md` | Repository convention: a mirror sits beside its English original (`CLAUDE.md` §2.1 rule 5; `run_guide.rs:187,232`). | **Stay** (Q-RL1b-1). |
| `LICENSE`, `NOTICE` | GitHub's licence detection reads the root; `scripts/package.py:624` copies `ROOT/{LICENSE,NOTICE}` into every bundle; `NOTICE` names the GPL and OFL exceptions repository-wide. | **Stay.** |
| `CITATION.cff` | GitHub reads it only at the root; `ci_release.py` validates it there. | **Stay.** |
| `CHANGELOG.md` | `ci_release.py:436` `ROOT / "CHANGELOG.md"`; keep-a-changelog convention; released entries are history (RL1 P-3). | **Stay** (Q-RL1b-1). |
| `CLAUDE.md` | Claude Code reads `./CLAUDE.md` or `./.claude/CLAUDE.md`; it reads `AGENTS.md` instead only when no `CLAUDE.md` is in the working directory or above (Claude Code docs, "How Claude remembers your project"). | **Stay** (Q-RL1b-10). |
| `AGENTS.md` | The `AGENTS.md` convention: read at the repository root (and nested directories) by Codex and other agents. | **Stay.** |
| `.cargo/`, `.github/`, `.claude/`, `.config/`, `.structured-coding/`, `.gitattributes`, `.gitignore` | Fixed names read by Cargo, GitHub, Claude Code, nextest, the Structured Coding skill and Git. | **Stay** (dot entries). |

**Docker note (red team, LOW).** A per-Dockerfile ignore file needs BuildKit. CI's
`docker/build-push-action` uses BuildKit, and so does Docker 23 and later by default. A developer on the
legacy builder would send the whole repository as context: the build still succeeds, but slowly. The layout
record states this.

### 2.1 cargo-deny config discovery, settled by experiment (2026-11-29)

**Setup.**
- Tool: `cargo-deny 0.20.2`, the version the Dockerfile pins (`cargo install --locked cargo-deny@0.20.2`).
- Workspace: a scratch two-crate workspace in the session scratchpad. Crate `a` depends on path crate `b`.
  The config file holds only `[bans] deny = [{ name = "b" }]`, so the policy shows up only if the file is
  read.
- Command: `cargo deny --offline check bans`.
- Script: kept in the session scratchpad. The scratch workspace was removed afterwards.

| Config location | Result |
| --- | --- |
| none | exit 0, `[WARN] unable to find a config path, falling back to default config` |
| `deny.toml` (root) | exit 2, `b` banned — policy applied |
| `.deny.toml` (root) | exit 2, policy applied |
| **`.cargo/deny.toml`** | **exit 2, policy applied** |
| `.cargo/deny.toml`, run from subdirectory `a/` | exit 2, policy applied |
| `.config/deny.toml`, no flag | exit 0, same "falling back to default config" warning — **policy silently lost** |

**Conclusion.** `.cargo/deny.toml` is discovered, so the ruling places it there (Q-RL1b-8 A′):
- `scripts/ci_layer.py:104` is unchanged.
- A bare `cargo deny check` keeps the policy.
- Revision 1's R-1 patch is dropped.

The pre-window dry run re-confirms this on the real tree (V-RL1b-3). This local evidence comes from one
cargo-deny version. A cargo-deny upgrade is a reviewed change (`DEP-22`) and must re-run V-RL1b-3.

---

## 3. Audit of the additional moves at `07aa2306`

### 3.1 The pack format has no repository-path rule

`docs/PACKAGE_FORMAT.md` defines a pack by its own files (`pack.yaml`, `world.yaml`, `Cargo.toml`, an
`items/` directory) and locates packs only through the build and the pack roots named by `--packs` and
`MINEWORLD_PACKS` (§5.0, lines 251–255). Bundled versus third-party is decided at compile time from where
the crate's manifest lies (`ARC-54`), which RL1's K-9 patch (`FRAMEWORK_DEPTH = 2`) already handles:
`packs/systems/x` lies under the framework root exactly as `systems/x` did. Sibling path dependencies
(`path = "../calendar"`, `path = "../../systems/notices"` from `cognition/*`) stay valid because the five
folders move together (44 such lines, all relative within the moved set). **Nothing in the pack format
fights `packs/`.** What does name the folders is listed in §3.2–§3.7.

### 3.2 `MODULE_SPEC.md` §3.1 and `ARC-33` (the install recipe and the workspace glob)

`MODULE_SPEC.md:286` documents "install a System Pack" as `systems/<name>/`, and `:303` the root
`Cargo.toml`'s `"systems/*"` glob (`ARC-33`). Both become `packs/systems/<name>/` and `"packs/systems/*"`:
the same recipe, one folder deeper. A dated note is appended to `ARC-33`; `MODULE_SPEC.md` §3.1–§3.2
(including the third-party `patch.crates-io` override paths RL1 K-10 already changes) are updated in C3.
The frozen criterion ("independently installable interaction systems") is unaffected: installing a pack
still means adding one directory, plus the one line in the registry.

**Non-pack crates (§0.1 ruling).** Three crates leave the pack folders:
- the registry `systems/installed` (`mineworld-installed-systems`, "the build's only list of packs"),
- its counterpart `cognition/installed` (`mineworld-installed-models`),
- the decision-list reader `cognition/decision` (`mineworld-decision`).

They move to `crates/installed-systems`, `crates/installed-models` and `crates/decision`. Consequences:
- **Workspace members.** `crates/installed-systems` is no longer covered by the `packs/systems/*` glob. The
  root `Cargo.toml` names it explicitly, as it already names `cognition/installed` and `cognition/decision`
  one by one.
- **Relative paths.** Its 17 relative path dependencies (`path = "../presence"`, …) become
  `"../../packs/systems/presence"`. The tool does this: K-7 re-resolves relative TOML paths in moved files,
  and a self-test covers it (§5.3).
- **Contract text.** MODULE_SPEC §3.1's "add a line to `systems/installed`" and the `ARC-33` note name
  `crates/installed-systems`.
- **Clippy.** `cognition/decision/clippy.toml` (the decision-model rule) moves with its crate.
- **Not a pack.** None of the three is a pack, so `package!()` and the ARC-54 bundled/third-party
  classification never apply to them.
- **References.** About 48, 11 and 6 non-history lines (*approx.*).

Every other directory in the five folders was checked at the audit base:
- the 25 other `systems/*` crates;
- `cognition/{motivated,price-reporter,rule-controller}` (`package!()` packs) and `cognition/lm-controller`
  (the Python Controller Pack);
- `entities/{modern-goods,person-attributes,populations-us}`;
- `presentation/{mineworld-default,mineworld-greybox}`;
- `worlds/{bodies-yard,lakeside,market-town,social-cafe}`.

Each is a pack, apart from the folder `README.md` files, which document their folder. The implementer
re-lists them at the window, and any non-pack directory found is a stop (S-RL1b-2).

### 3.3 `ARC-80`: bundle, `--root`, and both clients

`ARC-80` makes the bundle's `runtime/` mirror the repository so one `--root` locates every file. Under
Q-RL1b-3 A the mirror is kept: `scripts/package.py` (4 `presentation/` sites), the Docker runtime stage
(`COPY worlds/ … /opt/mineworld/worlds/`, `entities/`, four `presentation/…` lines) and the client
defaults move together. Client sites that compute a root-relative pack path (rewritten by the tool, but
each reviewed as a semantic site, RL1 K-9 kind):

- 2D: `clients/2d/scripts/app.gd:56` `DEFAULT_PACK := "presentation/mineworld-default/2D"`,
  `clients/2d/scripts/scene/seating.gd:13` `SIT_PACK`, harness checks `identity_check.gd:23`,
  `item_names.gd:24`, `needs_rows.gd:28` (`../../presentation/…` from the Godot project).
- 3D: `SliceMain.pack_dir()` → `<root>/presentation/mineworld-default/3D` (`ARC-80`, `ARC-102`).
- Shared: none (`MineWorldText.module_dir()` is `<root>/clients/shared/settings`; `clients/` does not move).
- Launchers: `mineworld-2d:192`, `mineworld-slice:356` pass `--packs "$here/entities" --packs
  "$here/presentation/mineworld-default"` → `$here/../packs/entities`, `…/packs/presentation/…` (combined with
  RL1's `$here/..` root patch).

The `--presentation=` argument a user types keeps its meaning (relative to `--root`); its default value
changes. `ARC-80` gets a dated note; `clients/2d/PRESENTATION.md` §1 and the 3D client's settings document
name the new defaults.

### 3.4 Docker

`check_ci_pins.py:71,122` and `ci_parity.py:287` read `ROOT / "Dockerfile"` (K-3, rewritten);
`.github/actions/layer/action.yml:47` `hashFiles('Cargo.lock', 'rust-toolchain.toml', 'Dockerfile')`
becomes `tools/packaging/Dockerfile` — this changes the cache key once, which subsumes RL1's V-11 salt.

### 3.5 `ARC-35` history predicate (Q-RL1b-11)

`ac1_composability.rs:171-176` `allowed()` judges `git diff --name-only --no-renames <merge>^1 <merge>`
of recorded historical merges. Those diffs carry old paths forever. The literal prefixes stay (RL1 P-1);
the reviewed patch reads each path through the layout map's inverse first. Other prefix sites in the same
file judge the **current** tree and are plain rewrites: `:662` `MAY_NAME_THE_MARKET`, `:758`
`member.directory.starts_with("systems/")`, `:1597` `trim_start_matches("worlds/")`. The implementer
classifies every prefix site in `tests/acceptance/**` as history or current in RL1 §10, with the evidence
(which input the function reads).

### 3.6 `uv.lock`

RL1 skips `uv.lock` (no paths moved). RL1b moves `cognition/lm-controller`, so `uv.lock` lines 381–464
(`editable = "cognition/lm-controller"`; `sdk/python` and `clients/agent` unchanged) and `pyproject.toml:9`
`members` change. The tool rewrites the editable sources; then `uv lock --locked` must pass (the lock is
consistent with the manifests) and the diff of `uv.lock` must be exactly those source lines (I-RL1b-1).

### 3.7 Prefix lists and other configuration (RL1 K-6/K-7 extended)

`scripts/ci_changes.py:93` `CLIENT_PREFIXES = ("clients/", "presentation/")` and its layer
classification; `scripts/check_secrets.py:47-53` (`systems/`, `cognition/`); `ci_removability.py`
(`cognition/lm-controller`); `.gitignore:72` (`!/cognition/lm-controller/…`); `.gitattributes`
(`worlds/*/data/**/*.csv`); `.cargo/config.toml` `[patch.crates-io]` (`systems/presence`,
`systems/inventory`) and its comment "every Cargo.toml outside systems/"; root `Cargo.toml` members and
`[workspace.dependencies]`; `.structured-coding/standards.md` (its `scripts/…` commands and
`cognition/lm-controller` entries, §5.1 item 9). `.gitattributes` must be added to the tool's text set if its
suffix rule misses it (§5.1). `deny.toml`'s header comment and `packaging/about.toml:2` ("deny.toml's")
name the file by word only and are rewritten as paths to `.cargo/deny.toml` where they are paths.

### 3.8 Reference volume (*approx.*, for sizing; exact lists at the window)

| Folder | code/config lines | live Markdown lines |
| --- | ---: | ---: |
| `worlds/` | 330 | 129 |
| `presentation/` | 283 | 75 |
| `systems/` | 164 | 84 |
| `cognition/` | 82 | 48 |
| `entities/` | 15 | 37 |
| `scripts/` | 447 (+112 in `.github/`) | 80 |
| `packaging/`, `Dockerfile`, `deny.toml`, `clippy.toml` | < 30 | < 20 |
| **RL1b adds** | **~1 350** | **~470** |

With RL1's ~720, the combined move rewrites roughly 2 000–2 500 lines across ~900 files. RL1's dry run
measured 716 against an estimate of ~720, so these estimates are expected to hold within the over-count
of the pattern. History (plans, decision records, released changelog) is untouched (RL1 Q-RL-7 A).

---

## 4. Constraints kept

- **Both clients stay first-class** (`ENGINEERING_RULES.md` §§2–3, §10; `MVP.md` §7). No client folder moves;
  the 2D and 3D clients' root-relative pack defaults change in the same commit, and C3's acceptance runs
  both clients' checks (I-RL1b-2). No rule moves into a client.
- **Pack paths:** a pack's own layout, `pack.yaml`/`world.yaml`, keys, `requires:` and the `--packs` /
  `MINEWORLD_PACKS` mechanism are unchanged; only the repository folder that holds the bundled packs is
  one level deeper. Bundled/third-party classification is unchanged (RL1 I-RL-3).
- **Kernel ignorance and dependency direction** unchanged (RL1 I-RL-7): placement only.
- **No compatibility shims** (`CLAUDE.md` §4.12): no root symlinks or forwarding scripts at old paths.

### 4.1 Invariant, validation and stop deltas to RL1

- **I-RL1b-1 (extends I-RL-2).** `Cargo.lock` byte-identical; `uv.lock` differs only in the
  `cognition/lm-controller` editable source lines; `uv lock --locked` passes.
- **I-RL1b-2 (amends I-RL-5).** User-facing path changes are exactly: RL1's launcher and
  `patch.crates-io` changes, plus `packs/…` in guide commands, the bundle's `runtime/packs/…`, the Docker
  image's `/opt/mineworld/packs/…`, and the two clients' default pack paths. Every other user-facing path
  is unchanged.
- **I-RL1b-3 (amends I-RL-1).** Permitted non-path source edits add:
  - the `tools/ci/` root-depth patch (§5.2 R-2);
  - the `ARC-35` mapping patch (§5.2 R-3);
  - the workflow `file:` keys (R-4);
  - the explicit workspace member line for `crates/installed-systems`.

  There is no cargo-deny caller edit (§2.1).
- **I-RL1b-4 (rewrite exceptions, §0.1).** `CLAUDE.md` and `.structured-coding/standards.md` are rewritten
  for every moved path, not only links. Q-RL-7 A's links-only rule continues to apply to
  `.structured-coding/plans/**`.
- **I-RL1b-5 (`packs/` holds only packs, §0.1).** Every directory directly under `packs/<type>/` is a pack
  of that type: a `package!()` crate, a Controller Pack, a World Pack, an Entity Pack or a Presentation
  Pack. The only exception is the folder's `README.md`. V-RL1b-7 enforces this.
- **V-RL1b-1 (amends V-7; red-team F3).** The release dry run compares bundle file lists **after mapping**
  `runtime/<old>` → `runtime/packs/<old>`, with every non-binary digest equal. Then, on the three OSes,
  **from the extracted bundle with `--root=<runtime>`** (not from the repository):
  - `package.py smoke --modes 2d,3d` and `--modes both`, as `release.yml:413,419` already run;
  - the 2D pack-reading harness checks `identity_check`, `item_names`, `needs_rows`, `seat_check`,
    `far_field_2d_check`;
  - the 3D checks `depiction_check`, `seat_check` and the shared `far_field_check`.

  A default that resolves in the repository through `$here/..` but not under `runtime/` fails here. If a
  check cannot run against a bundle today, C3 adds the `--root` plumbing to that check, and only to the
  check. The red team's planted mutation is a 2D default left at `presentation/…`; it must fail this step.
- **V-RL1b-2.** `cargo clippy --workspace --all-targets -- -D warnings` uses the same configuration at
  head as at base. Two deliberate violations are rejected at both base and head:
  - a root `.clippy.toml` rule (e.g. `HashMap` in a scratch test crate);
  - a per-crate rule, in `packs/cognition/motivated` and in `crates/decision`.

  This proves the root file and the per-crate files are all found.
- **V-RL1b-3 (rewritten per §2.1).** At head:
  - `cargo deny check licenses sources bans` through `ci_layer.py` passes;
  - a **bare** `cargo deny check bans`, run from the root and from `packs/systems/presence/`, applies the
    policy: no "falling back to default config" warning. A planted ban of a workspace crate fails.
- **V-RL1b-4.** Docker:
  - the runtime image's file list equals base after mapping;
  - the build log names `tools/packaging/Dockerfile.dockerignore`;
  - the context transfer size equals base ± 1%.
- **V-RL1b-5 (client path existence, red-team F3).** `relayout.py --exists --clients` checks every string
  literal in `clients/**/*.gd`, `*.tscn`, `*.godot` and the launchers that names a moved folder:
  - a root-relative literal (`"presentation/…"`) must resolve against the repository root after the move;
  - a project-relative literal (`"../../presentation/…"`, `res://`-anchored joins) must resolve against
    the Godot project.

  Exit 1 on any miss. This complements the grep-derived inventory in §3.3, which is not trusted to be
  complete.
- **V-RL1b-6 (clippy config uniqueness).** A repository check, added to `check_client_rules.py`'s sibling
  set as `tools/ci/check_layout.py` and run in the `fast` layer, fails when any directory holds both
  `clippy.toml` and `.clippy.toml` (Clippy errors on both). It has a self-test with a planted pair. The
  relayout tool's self-test also proves that `--move` uses `git mv` (the old name is untracked afterwards),
  never a copy.
- **V-RL1b-7 (`packs/` purity).** The same `check_layout.py` fails when a directory under `packs/<type>/`
  is not a pack of that type (I-RL1b-5).
- **A-RL1b-1.** `git ls-tree --name-only HEAD` equals §1.3's 21 + 8 entries (replaces A-RL-1's list).
- **S-RL1b-1.** Any prefix site in `tests/acceptance/**` that cannot be classified as history or current
  stops C3 and returns to the operator. The classification is recorded with evidence: the input the
  function reads.
- **S-RL1b-2.** A non-pack directory found in the five folders at the window, beyond the three in §1.4,
  stops C3.

---

## 5. Extending `scripts/relayout.py`

The tool was merged in #598 as `relayout.py`, `relayout_patches.py` and `relayout_selftest.py`. It already
has the machinery RL1b needs:
- the path map;
- the K-1 … K-11 rules and the P-1 … P-4 preserve list;
- depth-aware relative literals;
- reviewed patches with preflight;
- the modes `--check`, `--exists`, `--links`, `--normalise-metadata` and `--reverse`;
- the dirty-tree and moved-state guards.

### 5.1 Map and rule changes

1. **Stages.** `--stage` gains `rl1b`. The default for `--move` and for rewriting becomes the combined map
   `C1_MAP ∪ C2_MAP ∪ RL1B_MAP` (Q-RL1b-12 A), so a branch runs one command. Each stage stays separately
   runnable, for the C1/C2/C3 commits and for `--reverse`.
2. **`RL1B_MAP`** is §1.4, most specific entry first: the three non-pack crates before their folders.
   - `C1_MAP["packaging/"]` changes from `scripts/bundle/` to `tools/packaging/`.
   - The single-file entries (`Dockerfile`, `.dockerignore`, `deny.toml` → `.cargo/deny.toml`,
     `clippy.toml` → `.clippy.toml`) use the existing single-segment support (K-3 is built from every map
     entry).
3. **Self-location.** The tool moves with `scripts/`. `ROOT` is computed from the tool file, and
   `TOOL_FILES` names both locations. After the move, the recipe calls `python3 tools/ci/relayout.py` (§6).
4. **`SKIP_FILES`.** `uv.lock` leaves the skip list, for K-7-style `editable = "<path>"` sources only.
5. **Prefix-list files** (a `LAUNCHER_LIST_FILES` analogue): add `ci_changes.py`'s `CLIENT_PREFIXES` and
   layer table, and `check_secrets.py`'s prefixes.
6. **Text set.** Confirm that `.gitattributes` and `Dockerfile.dockerignore` are read, and add them to the
   suffix/name set if not. The `.dockerignore` K-6 logic follows the file to its new name.
7. **K-11 folder lists** extend automatically, because the map grows. Add self-tests for
   `["systems", "worlds"]`-style lists and for `REPOSITORY / "worlds" / "market-town"` (K-3; 20+ sites in
   `clients/agent/tests/`).
8. **History preserve.** Add `ac1_composability.rs::allowed` to the P-1 marked ranges. The
   `PRESERVE_LINES` entry for `clients/agent/tests/fixtures/SOURCE.md` already covers `systems/`.
9. **Rewrite exceptions (§0.1, I-RL1b-4).** Two files are rewritten in full, not links-only:
   - `CLAUDE.md`, for example `scripts/ci_impact.py` and "under `cognition/`";
   - `.structured-coding/standards.md`, including the `scripts/…` commands and the
     `cognition/lm-controller` entries under `checks.tools`, which `standards.py run` executes.

   P-4 already protects `.claude/skills/structured-coding/scripts/standards.py`: a moved name preceded by a
   path character is never rewritten. A negative self-test pins that.
10. **Moved crates' relative TOML paths.** `crates/installed-systems/Cargo.toml`'s 17
    `path = "../<pack>"` entries become `"../../packs/systems/<pack>"`. K-7 already re-resolves relative
    paths in moved files; a self-test pins this case. The root `Cargo.toml` gains an explicit member line
    for `crates/installed-systems` (I-RL1b-3).
11. **`--exists --clients`** (V-RL1b-5). A mode restricted to `clients/**` and the launchers that resolves
    each literal against two bases: the repository root for root-relative literals, and the Godot project
    for `../`- and `res://`-anchored literals.

### 5.2 Reviewed patches added to `relayout_patches.py`

Each patch has a preflight and an idempotence self-test.

- ~~R-1 `ci_layer.py --config`~~: **dropped** by the §2.1 experiment. `.cargo/deny.toml` is discovered
  without a flag.
- **R-2 `tools/ci/` root depth.** The 26 `Path(__file__).resolve().parent.parent` / `parents[1]` sites
  become `parents[2]`. Preflight enumerates them, and a site that does not match the anchor refuses the
  move.
- **R-3 `ARC-35` mapping.** `allowed()` reads its argument through a `LAYOUT_PATH_MAP` constant (the
  inverse map) before the unchanged prefix test.
- **R-4 workflows.** `file: tools/packaging/Dockerfile` is added beside each `context: .` that builds the
  image.
- **R-5 launcher pack roots.** Folded into RL1's launcher patch (`$here/..` and `packs/`).

### 5.3 Self-tests and checks

**Tool self-tests.**
- **Coverage.** At least one positive and one negative case per new map entry and per R-patch, plus the
  reverse round trip of every positive case. Expected total: about 51 → 80 checks.
- **ARC-35 synthetic cases (red team, §0.1).** They run against the patched `allowed()`:
  - **allowed:** a synthetic merge diff touching only `packs/systems/x/src/lib.rs` and
    `packs/worlds/y/world.yaml`;
  - **allowed:** the same diff at old-era paths (`systems/x/…`), so history still passes;
  - **refused:** a diff touching `crates/kernel/src/lib.rs`;
  - **allowed:** a diff touching `crates/installed-systems/src/lib.rs`. At base, `allowed()` accepted
    `systems/installed/…`, since it starts with `systems/`, and adding a pack's registry line is part of
    installing it. The inverse map sends the new path back to `systems/installed/…`, so the verdict is
    unchanged. This case proves the mapping preserves the base verdict for a crate that left the pack
    folders;
  - **refused:** a diff touching `crates/decision/src/lib.rs`, which maps back to `cognition/decision/…`.
    That was not an allowed prefix at base, and it stays refused.

  A mapping that sends everything to "allowed" fails the refused cases. That is the red team's planted
  mutation.
- **Clippy.** After `--move` on a scratch tree, `clippy.toml` is untracked and absent and `.clippy.toml` is
  tracked. A planted copy (both present) makes V-RL1b-6's check fail.
- **Client existence.** `--exists --clients` passes on the moved tree. A planted unmoved default
  (`"presentation/mineworld-default/2D"` left in `app.gd`) fails it.

**Checks that land now with the extension (§0.1 timing ruling).** All are inert or vacuous until the move.
- `relayout_selftest.py` joins the CI `fast` layer (`ci_layer.py`), so every PR keeps the tool working
  against the moving `main` until the window.
- `check_layout.py` (V-RL1b-6, V-RL1b-7) lands in `scripts/` and joins the `fast` layer:
  - clippy-pair uniqueness is live at once;
  - `packs/` purity reports "no packs/ folder" until the move.
- A **dry-run CI job** (`relayout-dry-run`, `fast` layer, Linux only) runs, on a throwaway checkout of the
  PR head: `--move`, then `--check`, `--exists`, `--exists --clients` and `cargo metadata` normalisation.
  This keeps the move continuously proven as `main` evolves through the trial, so the window does not start
  with a stale tool. It needs no build beyond `cargo metadata`, so its cost is small.

### 5.4 Dry run before the window

As in RL1 §10.1, a throwaway local branch runs `--move` with the combined map, followed by:
- `--check` 0, `--exists` 0 and `--exists --clients` 0;
- V-1 metadata and `uv lock --locked`;
- `cargo check --workspace --all-targets`;
- the targeted tests of RL1 §10.2, plus `ac1_composability`;
- V-RL1b-2 and V-RL1b-3 on the real tree;
- the 2D and 3D client checks that read pack paths (§4.1 V-RL1b-1 list), from the repository;
- one `mineworld run packs/worlds/market-town` with the launchers' pack roots.

Heavy jobs go through `cast-slots/with-slot.sh`. Results are recorded in RL1 §10 under a new §10.4. The
bundle-side half of V-RL1b-1 runs in the window's three-OS release dry run.

---

## 6. Open pull requests: re-run the tool on each branch

RL1 §6's recipe stands: **merge, not rebase**, so recorded heads survive and no force-push is needed. Only
the tool's location changes:

```sh
git status --short                                   # clean
git fetch origin
git -c merge.directoryRenames=true -c merge.renameLimit=0 merge origin/main
python3 tools/ci/relayout.py                         # combined map; rewrites paths this branch added
python3 tools/ci/relayout.py --check                 # exit 0
git add -u                                           # plus new files by name; never git add -A
git commit -m "chore(layout): map this branch's paths after the layout move"
git status --ignored --short -- systems cognition worlds entities presentation scripts packaging \
  authoring contracts kernel persistence packages worldpack server spike   # remove leftover caches
cargo check --workspace                              # then the branch's own validation
```

**How the merge and the tool divide the work.**
- `merge.directoryRenames=true` places files a branch **added** under `systems/` into `packs/systems/`, or
  under `systems/installed/` into `crates/installed-systems/`.
- The tool then fixes the strings those files contain.
- A branch that changed `uv.lock` re-runs `uv lock` after the merge.
- Stacks integrate bottom-up (RL1 §6).
- Frozen but unimplemented designs map their paths through the path map, as a bounded correction recorded
  in their ledger (RL1 Q-RL-10 A).

**Evidence cost (red team).** Each integrated PR's recorded local results and heads predate the move.
- Every integrated PR needs at least one CI run of its relevant layers on its new head.
- A PR with goldens or baselines must show them byte-identical after the merge. They are never re-recorded
  for the move.
- Its ledger records "paths mapped per repo-layout ARC-<next>", with the new head.

**Open PRs.** At the audit base, 18 PRs were open: #623, #622, #620, #619, #613, #612, #608, #605, #603,
#601, #597, #592, #583, #582, #571, #565, #551, #540. Under the ruled timing (§7), whatever is still open
when the trial ends gets the recipe. The primary dispatches it to each owner, or to one mechanical lane
that takes one worktree per branch, right after the move merges.

---

## 7. Execution window (Q-RL1b-13 as ruled: right after the MVP trial)

1. **Now.**
   - Freeze this amendment.
   - Land the tool extension (§5.1–§5.2) and the checks of §5.3 as their own PR. They are inert until
     `--move`, as #598 was.
   - Run the dry run (§5.4) and record it.
   - The `relayout-dry-run` CI job keeps proving the move on every PR during the trial.
2. **The MVP trial runs on the unmoved `main`.** The trial head carries no layout change, so a trial defect
   has one suspect.
3. **Tag the last pre-move head.** When the trial ends and its fixes have merged, the coordinator tags that
   head `pre-layout-move` (annotated, naming this design). Lanes never tag. If a later defect looks path- or
   packaging-related, the trial smoke test runs on both `pre-layout-move` and the moved head (the red team's
   residual-risk mitigation). The coordinator then announces a merge freeze on `main`.
4. **Fresh implementation session** in worktree `/Users/yuema137/mineworld-worktrees/impl-repo-layout`,
   with three commits:
   - **C1:** the RL1 move and its docs.
   - **C2:** the spike retirement.
   - **C3:** RL1b, covering:
     - the moves: `packs/`, the three non-pack crates to `crates/`, `tools/ci/`, `tools/packaging/`,
       `.cargo/deny.toml`, `.clippy.toml`;
     - the reviewed patches R-2 … R-5;
     - the `ARC-33`/`ARC-35`/`ARC-80` notes, `MODULE_SPEC.md` §3.1–§3.2 and `ARCHITECTURE.md` §14;
     - the layout record's path map, extended;
     - **README, `README.zh-CN.md` and `docs/guide/**` with mirrors, in the same change** (§0.1), checked
       by the guide tests.
5. **Validation.**
   - Local, per RL1 §7 and §4.1 above.
   - One CI milestone run, plus the three-OS release dry run with the bundle-side client checks
     (V-RL1b-1), at the final head (RL1 Q-RL-11 A; the S-7 budget is unchanged).
6. **Operator merge.** Then:
   - the freeze lifts;
   - the recipe runs on every open branch;
   - the progress page and any operator-facing test list are updated to `bin/…` and `packs/…`;
   - the next milestone's lanes start on the moved tree.

Expected window length: one implementation day plus CI. The freeze covers only the span from the final CI
run to the merge (RL1 §6).

---

## 8. Risks

- **R-RL1b-1 Bundle/client path drift** (Q-RL1b-3) → V-RL1b-1 (both clients' pack checks from the bundle on
  three OSes), V-RL1b-5 (client literal existence).
- **R-RL1b-2 History predicates** (`ARC-35`) → R-3, its synthetic allowed/refused self-tests (§5.3),
  S-RL1b-1.
- **R-RL1b-3 Silent config loss** (clippy/deny found nowhere) → §2.1 experiment, V-RL1b-2, V-RL1b-3,
  V-RL1b-6.
- **R-RL1b-4 Docker context grows** if the per-Dockerfile ignore file is missed, or on a legacy builder →
  V-RL1b-4; layout-record note.
- **R-RL1b-5 Larger rewrite, more in-flight branches** (the ruled after-trial timing lets more PRs open
  against the old tree) → one combined map, one recipe run per branch, the `relayout-dry-run` CI job
  keeping the tool current through the trial, CI on each integrated head.
- **R-RL1b-8 Tool rot during the trial** (main moves on while the move waits) → `relayout_selftest.py` and
  `relayout-dry-run` in the `fast` layer from now (§5.3).
- **R-RL1b-6 User-visible guide/README/video paths** (`packs/worlds/…`) → listed in the PR body and the
  layout record; progress page updated on merge.
- **R-RL1b-7 Windows path length:** the longest moved path grows by `packs/` (6 characters); the implementer
  re-measures the repository maximum (RL1 R-RL-7: 120) and records it.

## 9. Sources for §2

- The Cargo Book, "Workspaces": <https://doc.rust-lang.org/cargo/reference/workspaces.html>
- rustup book, "Overrides": <https://rust-lang.github.io/rustup/overrides.html>
- Clippy book, "Configuring Clippy": <https://doc.rust-lang.org/clippy/configuration.html>
- cargo-deny book, CLI: <https://embarkstudios.github.io/cargo-deny/cli/common.html>
- uv docs, "Workspaces": <https://docs.astral.sh/uv/concepts/projects/workspaces/>
- Docker docs, "Build context" (Dockerfile-specific ignore files): <https://docs.docker.com/build/concepts/context/>
- GitHub docs, "About READMEs": <https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes>
- Claude Code docs, "How Claude remembers your project": <https://code.claude.com/docs/en/memory>
- nextest, configuration (`.config/nextest.toml`): <https://nexte.st/docs/configuration/>

---

## 10. Red-team trace (review of revision 1 at `6750c10d`, `_reviews/629-20261129.md`)

| Finding | Disposition in revision 2 |
| --- | --- |
| F1 cargo-deny lookup unverified | Settled by experiment (§2.1): `.cargo/deny.toml` is discovered by 0.20.2 and `.config/deny.toml` is not. Ruled: `.cargo/deny.toml` (Q-RL1b-8 A′). R-1 dropped. V-RL1b-3 rewritten. |
| F2 non-pack crates under `packs/` | Ruled (b): `crates/installed-systems`, `crates/installed-models`, `crates/decision` (§1.4, §3.2). I-RL1b-5, V-RL1b-7, S-RL1b-2. |
| F3 client default-path inventory may be incomplete; checks only in-repo | V-RL1b-5 (`--exists --clients`). V-RL1b-1 runs both clients' pack checks from the bundle on three OSes. A planted mutation is in §5.3. |
| ARC-35 R-3 could map everything to allowed | Synthetic allowed/refused self-tests (§5.3), including an old-era path and a moved-out crate. |
| Clippy errors on both names | V-RL1b-6 `check_layout.py` in the `fast` layer, plus a tool self-test that `--move` is a `git mv`. |
| `CLAUDE.md` / `standards.md` command lines | Ruled: explicit rewrite exceptions (I-RL1b-4, §5.1 item 9). The skill's own `scripts/` path is protected by a negative self-test. |
| Docker legacy builder (LOW) | Note in §2 and in the layout record. |
| Evidence cost for integrated PRs | §6: CI on each new head; goldens shown byte-identical, never re-recorded; ledger line. |
| Timing (§5 of the review) | Ruled after the trial (§0.1, §7). `pre-layout-move` tag. Smoke test on both heads for path or packaging defects. |
| Guide and video paths | Ruled accepted. README and guide updated in C3. |
