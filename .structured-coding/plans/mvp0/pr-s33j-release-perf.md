# PR S33-j — Lakeside ships as its own file: `3d-lakeside.pck`, the size gate, the perf session, the walk

## DESIGN FROZEN — 2026-10-19 (operator approved in the primary session: every question answered with its recommendation; Q-S33h-1 OpenAI image cap US$8.00)

```text
Design revision:        revision 1 (2026-10-18), DRAFT
Author:                 S33 lane lead (Opus), worktree /Users/yuema137/mineworld-worktrees/design-s33de,
                        branch docs/pr-designs-s33d-j, planning base origin/main @ a1e05874. Read-only: R-a
                        (#146, origin/mvp0/pr-s23-ra @ 57b45f52)
Approved by / evidence: the operator, 2026-10-19, in the primary session: every question answered with its recommendation; Q-S33h-1 OpenAI image cap US$8.00
Implementation base:    origin/main at C0
Start condition:        R-a merged (`scripts/package.py`, export presets); S32-h merged (the cast's packing);
                        S33-c, S33-d, S33-e1, S33-e2, S33-f, S33-g merged (everything Lakeside ships); §14 ruled;
                        this design frozen; the lane lead's dispatch. NONE holds at 2026-10-18
Execution contract:     §12
Implementer:            Haiku-class from this commit plan (step-33 §12.1); the perf session and the walk are the
                        operator's
Lifecycle:              DESIGN FROZEN 2026-10-19; AMENDMENT 1 PROPOSED 2026-11-28 (§16), awaiting review — no
                        implementation until it is accepted
```

**Effort:** `mvp0`, release-blocking · **Step:** [`step-33-lakeside-3d.md`](step-33-lakeside-3d.md) §§1 (outcomes
7, 8), 8.1, 8.2 (PK-2), 9.4 (X-5), 11 (AC-S33-4, AC-S33-5, AC-S33-9, AC-S33-11), 12.1 (the S33-j row), 15
(`ARC-146`) · **Consumes:** [`pr-s33c-world-seam.md`](pr-s33c-world-seam.md) §§5.3, 5.8 (the registry's
convention, the refusal, `ARC-146`'s first half), R-a (step-23 §7: limits, `package.py`) · **Binding parents:**
`CLAUDE.md` §§1 (removability), 4 (items 9, 10); operator memories "All platforms", "Local load: CI is the gate",
"Milestone acceptance handoff".

**Decision ids.** `ARC-146` (step-assigned; this PR writes its export half). `ARC-176` is reserved for Q-S33j-1's
outcome (how a per-world export is declared, so later worlds follow without editing `package.py`), written by C1
only if Q-S33j-1 is ruled A. `DEP-97` is reserved and **not expected**: Godot's own export is used; it is written
only if C0 finds that a per-world pack needs a tool beyond the engine. No other id.

---

## 0. Binding inputs, exactly restated

- **Scope (step §12.1, S33-j row).** "packaging per Q-S33-3 (PK-2: per-world export in `scripts/package.py`); the
  size gate; the operator's perf session; the hands-on checklist item". Depends on R-a, S32-h, S33-d…g.
  Checkpoint: "AC-S33-4, -5, -9; X-5".
- **PK-2 (ruled).** "one Presentation Pack, **two export files**: `3d.pck` (the client, shared assets, the cast,
  social-cafe) and `3d-lakeside.pck` (Lakeside's builders, height grid, sit points and its own textures), loaded at
  start with `ProjectSettings.load_resource_pack` when `--world-key=lakeside`"; without the file the client
  "refuses by name (`PRESENTATION_WORLD_MISSING { world: lakeside }`, exit 3 in a scripted mode) … There is no
  fallback depiction."
- **S33-c §5.3.** The registry looks for `res://scripts/worlds/<key>/depiction.gd`; if absent, it loads
  `3d-<key>.pck` from beside the executable; R-S33j-c-1: "The export puts `scripts/worlds/lakeside/` and its assets
  into `3d-lakeside.pck` and removes them from `3d.pck`; the registry needs no change."
- **Size (step §8.2).** "Target ≤ 12 MB, gate ≤ 16 MB, measured by R-a's export." AC-S33-9: "`3d-lakeside.pck` ≤ 16
  MB; the release within the ruled `3d.pck` limit".
- **Removal (AC-S33-4, X-5).** "headless `lakeside` digest unchanged with and without the file; 2D `lakeside` runs;
  3D `social-cafe` runs and passes; 3D `lakeside` refuses by name".
- **Perf (AC-S33-5).** "Every Lakeside perf view p95 ≤ 16.7 ms and video memory ≤ 2 048 MB on the operator's M5
  (three runs); counts recorded." R-LOAD-1: local timings are INCONCLUSIVE.
- **The walk (AC-S33-11).** "enter at Elin's seat, walk to the pier head, look back at the village, walk to the halt
  and read the board, enter the bakery, sit on the pier bench".

---

## 1. Goal

The release carries Lakeside's 3D look as one separate file. With the file, `--world-key=lakeside` draws the
village; without it, everything else still runs and Lakeside's 3D client says by name what is missing. The file
fits its budget on all three platforms, the operator measures the eight views on their machine, and walks the
village once by a short checklist.

---

## 2. Scope

### 2.1 In scope

1. `clients/3d-spike/export_presets.cfg`: for each platform preset R-a defines (macOS, Linux, Windows), a sibling
   `world-lakeside` preset with `export_filter="resources"` that lists `res://scripts/worlds/lakeside/` and the
   Lakeside-only assets (the height grid, the sit-point depictions, any CC0 set S33-d adopted for Lakeside only);
   the main presets gain the same paths in `exclude_filter`.
2. `scripts/package.py`: per-world exports (Q-S33j-1 A: from a declared list, §5.1): `godot --headless --path … 
   --export-pack world-<key> runtime/clients/3d-<key>.pck`; each file read by `read_pck` and gated by its own limit
   (§5.2); `check_contents` over every `.pck`.
3. `tools/cli/tests/lakeside_removal.rs` (new): X-5 / AC-S33-4 (§5.3).
4. `docs/MVP_STATUS.md` or the release checklist (whichever R-a uses): the Lakeside size row with measured numbers.
5. `docs/HUMAN_REVIEW_QUEUE.md`: `VIS-3D-LAKESIDE` hands-on item (AC-S33-11) and the perf-session item (AC-S33-5).
6. `docs/DECISIONS.md` (or `docs/decisions/`): `ARC-146` (export half), `ARC-176` per Q-S33j-1.
7. `docs/MODULE_SPEC.md` §6: the sentence S33-c wrote is completed with the export's name (if S33-c's text left a
   placeholder).

### 2.2 Not in scope

The cast's packing (S32-h / S26-f); a separate Presentation Pack (PK-3, 16f); any loader change (S33-c's registry is
final); fixing a perf failure (a material stop with the levers measured, step §8.1).

---

## 3. Audit (`origin/main @ a1e05874`; R-a `@ 57b45f52`)

### 3.1 Source anchors

| # | Fact | Where |
| --- | --- | --- |
| A-1 | `scripts/package.py` exists only on R-a (#146, open): `MB = 1_000_000`; `LIMITS = {"bundle": (400 MB, 250 MB), "3d": (250 MB, 150 MB), "2d": (40 MB, 20 MB)}`; `export()` runs `godot --headless --path <project> --export-release <preset> <dest>`; `has_preset`; `read_pck`; `check_contents` over every `.pck`; `budget()` | `pr-s23-ra:scripts/package.py:49, 108, 140, 216–278, 406–460` |
| A-2 | The registry's convention and refusal are S33-c's (`3d-<key>.pck` beside the executable; `PRESENTATION_WORLD_MISSING`, exit 3) | `pr-s33c-world-seam.md` §5.3 |
| A-3 | Godot 4's command line has `--export-pack <preset> <path>` (a `.pck` only) and presets carry `export_filter` (`all_resources`, `resources`, `scenes`, `exclude`) with `include_filter`/`exclude_filter` | Godot 4 docs, "Exporting projects" and "Command line tutorial" (C0 re-reads for 4.7.2 and records the URLs) |
| A-4 | The 3D size is over its limit already (≈ 259.5 MB measured, ruled levers O-1/O-3/O-5, else O-4 ≈ 350 MB) | step A-13 |
| A-5 | `SlicePerf` (`--perf`): settle 6, warm 120, measure 300 frames, 1920 × 1080, gi=voxel; binding p95 ≤ 16.7 ms, video memory ≤ 2 048 MB | step A-12 |

### 3.2 Findings

| ID | Finding | Resolution |
| --- | --- | --- |
| **F-S33j-1** | **`package.py` would learn world keys.** Writing `"lakeside"` into it would make every later world an edit of the packaging script (the change-amplification test, `CLAUDE.md` §4 item 5) | Q-S33j-1: the per-world exports are derived from the presets themselves (every preset named `world-<key>`), so a new world adds a preset and its files, never a line of Python |
| **F-S33j-2** | **Removal must be tested on an exported build**, not in the editor, because in the dev tree both depictions are always present (S33-c F-S33c-3) | AC-S33-4's 3D rows run on R-a's exported client with and without `3d-lakeside.pck`; the headless digest rows run on the server binary |
| **F-S33j-3** | **The perf numbers are the operator's.** Local timings are INCONCLUSIVE (R-LOAD-1) | the PR records counts; the operator runs the three-run protocol on the M5 and the results go into the ledger |

### 3.3 What does not exist

No per-world export, no Lakeside size row, no removal test, no Lakeside hands-on item.

---

## 4. Reuse, both ways

| Need | Decision | Why |
| --- | --- | --- |
| A per-world file | **Godot's `--export-pack` with a filtered preset** | the engine's mechanism; declined: a hand-written archive or a GDExtension loader |
| Gate and contents | R-a's `read_pck`, `check_contents`, `budget` | one packaging tool |
| Perf | `SlicePerf` and RL-b's three-run protocol | one method |

No dependency is added.

---

## 5. Design

### 5.1 Declaring a world export (Q-S33j-1)

`package.py` lists the presets in `export_presets.cfg` whose name matches `world-<key>` for the current platform
(the preset's `platform=`). For each, it exports `3d-<key>.pck` beside the client. It names no world. The main
preset's `exclude_filter` must cover exactly each world preset's files; a check fails when a file is in both or in
neither (M-j-1).

### 5.2 Limits

`LIMITS["3d-world"] = Limit(16 MB, 12 MB)` per world file (step §8.2's gate and target), applied to each
`3d-<key>.pck`; `3d.pck`'s limit is unchanged (its ruling is Q-S26-5's / Q-S32-8's). The bundle's limit includes the
world files.

### 5.3 The removal test (AC-S33-4, X-5)

`lakeside_removal.rs` on the packaged bundle (`#[ignore]`, nightly, three OSes):

1. `mineworld run worlds/lakeside 30d --seed 7` digest with the bundle complete, and with `3d-lakeside.pck`
   removed: equal (the server never reads the file).
2. 2D `lakeside` (`mineworld-2d --world-key=lakeside --drive`): passes, with and without the file.
3. 3D `social-cafe` (`--world --link`): passes without the file.
4. 3D `lakeside` without the file: exit 3, stdout contains `PRESENTATION_WORLD_MISSING: { world: lakeside }`.
5. 3D `lakeside` with the file: `--link` passes.

### 5.4 The perf session and the walk (for the operator)

Added to `HUMAN_REVIEW_QUEUE.md`, each a short, runnable list (operator memory "Milestone acceptance handoff"):

- **Perf:** `./mineworld-slice --world=lakeside --perf` three times on the M5 (RL-b's protocol); the eight views of
  step §8.1; record p95 and video memory per view.
- **The walk (AC-S33-11):** `./mineworld-slice --world=lakeside` → you are Elin in the cottages' yard → walk to the
  pier head → turn round: the village across the water → walk to the halt: the board reads "No service yet" → enter
  the bakery → go back to the pier and sit on the bench.

---

## 6. Invariants this PR holds

| ID | Invariant | Checked by |
| --- | --- | --- |
| I-j-1 (I-S33-1) | No kernel, contract, System, server or world change | diff scan |
| I-j-2 | No world key in `package.py` | a scan of the file for `worlds/*` stems |
| I-j-3 | Every Lakeside-only file is in exactly one `.pck` | M-j-1's check |
| I-j-4 | No fallback depiction | AC-j-2 row 4 |

---

## 7. Test ownership

| Layer | Owns | Where |
| --- | --- | --- |
| Packaging | sizes, contents, the filter partition | `scripts/package.py` (R-a's CI job), three OSes |
| Removal | AC-S33-4 | `lakeside_removal.rs` (`#[ignore]`), nightly, three OSes |
| Perf | AC-S33-5 | the operator's session; counts in CI logs |

---

## 8. Acceptance criteria (fixed before measuring)

| ID | Criterion | Step ref |
| --- | --- | --- |
| AC-j-1 | `3d-lakeside.pck` ≤ 16 MB on macOS, Linux and Windows exports; `3d.pck` within its ruled limit | AC-S33-9 |
| AC-j-2 | §5.3's five rows pass on three OSes | AC-S33-4, X-5 |
| AC-j-3 | M-j-1 (a Lakeside file dropped from the main preset's `exclude_filter`) → the partition check fails naming the file | I-j-3 |
| AC-j-4 | The operator's three perf runs: every Lakeside view p95 ≤ 16.7 ms, video memory ≤ 2 048 MB | AC-S33-5 |
| AC-j-5 | The operator's walk recorded in `HUMAN_REVIEW_QUEUE.md` | AC-S33-11 |

---

## 9. Commit plan

Procedure: [`pr-s33d-terrain-water-exterior.md`](pr-s33d-terrain-water-exterior.md) §9.0, from
`/Users/yuema137/mineworld-worktrees/impl-s33j`; exports through `cast-slots/with-slot.sh`, one at a time.

- **C0 — Base, prerequisites, ledger.** R-a, S32-h, S33-c…g merged; Godot 4.7.2's export flags re-read (A-3).
  `docs(plan): S33-j — open the ledger at the base`.
- **C1 — Records.** `ARC-146` (export half), `ARC-176` per Q-S33j-1; MODULE_SPEC §6. `docs: ARC-146 — a world's 3D
  look ships as its own file (S33-j)`.
- **C2 — Presets.** §2.1 item 1. `build(3d): a world-lakeside export preset per platform (S33-j)`.
- **C3 — `package.py`.** §5.1, §5.2; AC-j-1 on the host platform; AC-j-3 (M-j-1). `build: per-world 3D exports and
  their size gate (S33-j)`.
- **C4 — The removal test.** §5.3; AC-j-2 on the host. `test(release): Lakeside's 3D file is removable (X-5; S33-j)`.
- **C5 — The operator's items.** §5.4. `docs: the Lakeside perf session and walk for the operator (S33-j)`.
- **C6 — Close-out.** Push; PR with `full-ci` (this PR touches the build and completes ACs: the charter's
  exception); CI on the exact head; repair; train-ready; the two operator items handed over. `docs(plan): S33-j
  close-out`.

---

## 10. Requirements this PR places on other PRs

- **R-Ra-j-1 (on R-a).** `export()` accepts `--export-pack` for a preset as well as `--export-release`.
- **R-S33dfg-j-1 (on S33-d, S33-f, S33-g).** Lakeside-only files live under `scripts/worlds/lakeside/` or a
  `lakeside`-named presentation path, so the preset's filter is a short list.

## 11. Edits to parent documents (owner: the primary session)

| Document | Edit |
| --- | --- |
| `step-23-*` (R-a) §7 | the per-world file's limit (16 MB gate, 12 MB target) |

---

## 12. Execution contract

```text
PROJECT / PR:            MineWorld mvp0, S33-j — Lakeside's export, size gate, perf session and walk
PRIMARY DESIGN DOC:      .structured-coding/plans/mvp0/pr-s33j-release-perf.md
WORKTREE / BRANCH:       /Users/yuema137/mineworld-worktrees/impl-s33j, mvp0/pr-s33j, one session
START CONDITION:         per the header (NONE met at 2026-10-18)
APPROVED SCOPE:          §2.1 items 1–7
NEVER:                   a world key in package.py; a fallback depiction; a local timing as evidence; as pr-s33d §12
MATERIAL STOPS:          `3d-lakeside.pck` over 16 MB with S33-d's levers spent; a perf view over 16.7 ms on the
                         operator's runs; the engine unable to filter a preset
PLATFORMS:               exports and the removal test on macOS, Linux, Windows (full-ci)
ENDPOINT AUTHORITY:      implementation, commits, push, PR, CI repair: authorized once started;
                         merge: through a merge train under the charter, after AC-j-4 and AC-j-5 are recorded
STOP CONDITION:          train-ready with the operator's items handed over
```

---

## 13. Risks

| Id | Risk | Mitigation |
| --- | --- | --- |
| R-j-1 | Shared assets (a CC0 set used by both worlds) end up in both files | the partition check (I-j-3); a shared file stays in `3d.pck` |
| R-j-2 | R-a changes shape before merging | this PR starts after R-a merges and re-reads it at C0 |
| R-j-3 | A view fails 16.7 ms on the operator's machine | a material stop with the levers measured (step §8.1); the fix goes to S33-d/e/f/g |

---

## 14. Operator questions (each with a recommendation)

| Id | Question | Recommendation |
| --- | --- | --- |
| **Q-S33j-1 [operator — how a world's 3D file is declared]** | `package.py` must export `3d-lakeside.pck`. (A) Derive per-world exports from export presets named `world-<key>`, so a new world adds a preset, never Python; or (B) list `lakeside` in `package.py` | **(A).** A later world is then a module plus its preset, not an edit of the release tool (`CLAUDE.md` §4 item 5). *Chinese:* 每个世界的 3D 文件由名为 world-<key> 的导出预设自动导出，打包脚本里不写世界名——同意吗？ |

### 14.1 Rulings

(none yet)

---

## 15. Ledger (live during implementation)

| Commit | SHA | Implementation | Validation | Review |
| --- | --- | --- | --- | --- |
| C0 … C6 | — | [ ] | [ ] | [ ] |

Mutations: M-j-1, X-5 (none run yet). Findings: F-S33j-1…F-S33j-3.

**Execution under amendment 1 (2026-11-29; worktree `impl-s33j`, branch `mvp0/pr-s33j`, base `origin/main @ 10e888f0`).**

| Commit (§16.6) | State | Validation (local, through `cast-slots/with-slot.sh`) |
| --- | --- | --- |
| C0 base and audit | [x] | see C0 below |
| C1 `package.py` | [x] | `python3 scripts/package.py --self-test` PASS (68 cases, 11 new) |
| C1b launcher | [x] | `cargo clippy -p mineworld-launch --all-targets -D warnings` clean; `cargo test -p mineworld-launch --lib` PASS (8); `--test launcher lakeside` PASS |
| C2 `lakeside_removal.rs` | [x] | macOS local: 5/5 rows PASS (`--ignored --test-threads=1`, 494 s); mutation X-5-m1 red, then green (below); row 1 re-run after its liveness guard was tightened PASS (28 s); `cargo clippy -p mineworld-cli -D warnings` over every test target that includes `godot3d` (9 targets) clean; `rustfmt --check` clean; `ci_godot.py --self-test` PASS |
| C3 operator items | [x] handed over | `docs/HUMAN_REVIEW_QUEUE.md` `VIS-3D-LAKESIDE`: the perf session (AC-j-4) and the walk (AC-j-5). Results: NOT RUN (the operator's) |
| C5 close-out | [x] | see C5 below; remote: NOT RUN at the time of writing (CI on the pushed head) |
| C4 records | [x] | dated note in `ARC-146` |

- **C0.**
  - The pinned fishing commit (`yuema137/mineworld-pack-fishing@262213781d42`) carries a `LICENSE` at its root,
    and its `Cargo.toml` says `license = "MIT"`.
  - `cargo about generate` over the server's graph already lists `acme-fishing 0.1.1` in `THIRD_PARTY_RUST.html`.
    So 1c needs no new notice file. Instead, the bundle's content check refuses a bundle whose Rust notices omit
    any git-pinned crate of `Cargo.lock`.
  - Entity Packs required by the shipped worlds: only `modern-goods` (Lakeside). Social Café, Market Town and
    Bodies Yard declare no `requires:`.
  - Lakeside validates from `entities/` plus the Presentation Pack's `pack.yaml`, `manifest.yaml` and `far_field/`
    of both 2D and 3D; all of these already ship (`PACK_2D_PARTS`, `PACK_3D_PARTS`).
  - The 3D client resolves material names to `clients/3d-spike/assets/textures/<name>/`, and the panorama to
    `assets/hdri/<name>.*`. These are inside `3d.pck`, so the footprint counts their source bytes.
- **Implementation.**
  - `package.py`:
    - `WORLDS` gains `lakeside`.
    - `entity_packs()` derives `ENTITY_PACKS` from the shipped worlds' `requires:` against `entities/*/pack.yaml`
      ids; no world key is written in code.
    - `layout()` copies them to `runtime/entities/<pack>`.
    - `content_problems()` checks three things: every world the 3D Presentation Pack depicts is shipped; every
      required Entity Pack is present; every git-pinned crate has a Rust notice.
    - `validate_worlds()` runs the bundle's own server `validate` on every shipped world with the bundle's pack
      roots, only when the target is the host (a cross-built server is not run). `assemble()` fails on any of
      these, by name.
    - `LIMITS["world"]` (16 MB hard, 12 MB goal) judges `footprints()`: each shipped world's World Pack, its
      Presentation Pack files and the 3D assets only its data names. A file is counted once; an asset another
      world or a 3D script names is not counted.
    - `start_server()` (probe) passes the roots.
  - Launcher: `Bundle::pack_roots()` (`runtime/entities`, `runtime/presentation/mineworld-default`, each only if
    present), passed as `--packs` on every server start (`children.rs`). `LAUNCHER.md` §§4 and 7 updated.
    `PLAY.txt` shows no hand-started server, so it is unchanged.
- **AC-j-1′ (local, macOS, from the laid-out runtime):** bodies-yard 0.02 MB, **lakeside 0.09 MB**, market-town
  0.24 MB, social-cafe 0.08 MB, all under 16 MB. Every material Lakeside's data names is also named by another
  world or a 3D script, so none is Lakeside's own. The three-OS numbers come from the release workflow.
  `3d.pck` keeps step-23's existing gate unchanged; this PR adds no 3D export, and its size is printed by
  `budget()` as before.
- **AC-j-3′ (a)** (local, macOS; the runtime laid out by `package.layout()` with this tree's server; an
  evidence-only driver under `_scratch`, not committed): `validate` ok for bodies-yard, lakeside, market-town and
  social-cafe; content check PASS. The full `assemble` (Godot exports) runs in the release workflow on three OSes.
- **AC-j-3′ (b):** `launcher` test `lakeside_starts_with_the_bundles_pack_roots` PASS. The launcher starts Lakeside
  from a scratch bundle holding `entities/modern-goods` and the Presentation Pack parts; the server listens and
  offers `alba`, with every listed System Pack loaded, `fishing` included (linked in). Removing `entities/` makes
  the next start fail, naming `modern-goods`.
- **Mutations (each red, then restored and green):**
  - `lakeside` dropped from `WORLDS` → FAIL `runtime/worlds/lakeside is missing: the 3D Presentation Pack depicts
    it`.
  - `ENTITY_PACKS` emptied → FAIL `worlds/lakeside does not validate: … requires: modern-goods is not in this
    build or …`.
  - The launcher's pack roots filtered out (`bundle.rs`) → `lakeside_starts_with_the_bundles_pack_roots` FAIL ("the
    server stopped before it was ready").
  - The asset-counting rule: self-test cases "an asset only one world names counts once for it, a shared asset not
    at all", "a world's footprint over its limit fails the budget", "a git-pinned crate without a notice is
    refused naming it", "a bundle without the required Entity Pack is refused naming modern-goods" and "a depicted
    world left out of the bundle is refused naming worlds/lakeside".

- **C2 — `tools/cli/tests/lakeside_removal.rs` (X-5, AC-j-2′).**
  - **Bounded correction 1: the setup.** The test does not run on an exported bundle. No existing test runs
    exported clients: every Godot-pair test spawns `godot --path clients/<client>` against the debug server
    (`godot2d::Drive`, `godot3d`), and a bundle needs Godot export templates and a full `package.py assemble`.
    The closest setup that existing tests use was chosen instead. The pack root the bundle ships and passes
    to every server (`presentation/mineworld-default`, C1b's `--packs`) is used as it is ("with"), and as a
    scratch copy with Lakeside's depiction removed ("without"). The copy goes to the server (`--packs`) and to
    the clients (`--presentation=<copy>/2D|3D`). For a data-drawn world, this root is exactly what the bundle
    changes (M-1). The packaged bundle's own content is checked by AC-j-3′ (a).
  - **Bounded correction 2: what "Lakeside's Presentation Pack files" means.** It means every `lakeside.*` file
    of the root **outside `far_field/`**. The run removed `3D/depictions/lakeside.yaml`,
    `3D/sit_points/lakeside.yaml` and `3D/characters/populations/lakeside.yaml`. The test fails unless the 3D
    depiction is among them.
    - The far fields stay because a far field is not removable: "always a far field" (`ARC-102`). The plain
      drawing of `ARC-52` point 5 draws the far field from the pack, and the client refuses
      `FAR_FIELD_MISSING` without it (`registry.gd` step 3).
    - Removing the far fields would turn rows 2 and 4 into refusals, which contradicts §16.4 item 3 itself.
  - **Reuse.** The 3D link runner reuses `godot3d`. Its spawn, read and deadline loop was extracted from
    `play_in` into `godot3d::slice(arguments)`, and `play_in` now calls it, with no change in behaviour. The
    2D runner reuses `godot2d::Drive` and `World`. Row 1 reuses `headless::Tables::assert_same_history` (byte
    equality of facts, journal and snapshots, as `run.rs`) and `deterministic`.
  - **The rows.**
    - Row 1 is guarded against idle agreement: 30 day lines, and accepted `walk-to`, `talk` and `fish`.
    - Rows 3–5 run `--slice-link` headless with `SLICE_3D_CI`. Each needs the probe's own summary line
      (INCONCLUSIVE otherwise), a clean exit, no `SCRIPT ERROR` and `all link checks pass`.
    - Row 4 also needs the exact plain start line, and no `drawn by SliceDataDepiction` or
      `PRESENTATION_WORLD_MISSING` line.
    - Rows 3 and 5 need the start line to name the expected depiction file.
  - **Nightly wiring.** `lakeside_removal` joins `scripts/ci_godot.py` `GODOT_TESTS`. That puts it in the nightly
    `clients` layer (`ci_layer.py`, `python3 scripts/ci_godot.py tests`) on Linux, macOS and Windows, which is how
    every other `#[ignore]`d Godot test target is wired. No weight was added: it takes `ci_shard.DEFAULT_WEIGHT`
    until a night measures it. `ci_godot.py --self-test` passed (run with `uv run`, because the system
    `python3` 3.9 lacks `tomllib`).
  - **Local evidence (macOS, through `cast-slots/with-slot.sh`).**
    - `cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1`: **PASS 5/5**
      (493.85 s).
    - Row 4 re-run with `--nocapture`: start line `[slice] world lakeside, drawn by the world's disclosure (no
      depiction of it in this pack or client; drawn plainly)`, then `== 16f-b -- a world drawn plainly from
      disclosure … ==` and `all link checks pass`.
    - The local 2D run printed Godot's `ERROR: Not supported by this display server.` once (headless). The
      drive's own verdict passed.
    - `check_scratch.py left`: no `x5-*` entry; six older entries belong to other lanes.
  - **Mutation X-5-m1 (red, then green).** Row 4 was given the complete root, so the depiction was left in
    place. Result: **FAIL** `the start line names the plain drawing`, left `… drawn by SliceDataDepiction from
    …/3D/depictions/lakeside.yaml`. With the mutation restored, **PASS**.
  - **Remote:** NOT RUN. The nightly runs it on three OSes; AC-j-2′ on Linux and Windows waits for that night.
- **C3.** The perf session and the walk are in `HUMAN_REVIEW_QUEUE.md` `VIS-3D-LAKESIDE` as short runnable lists.
  - Finding (recorded, not fixed): Lakeside's depiction declares **six** perf views. Step-33 §8.1 lists eight;
    `bakery interior` and `boathouse shed` are not declared. The queue item asks the operator to rule. Adding
    views is S33-d/f/g's file, outside S33-j's scope.
  - The perf command is `./mineworld-slice --perf --world-key=lakeside`. §5.4's `--world=lakeside --perf` would
    host a server, while perf is an offline mode; `SliceWorlds.key()` takes `--world-key`.
  - The walk enters at Elin's seat (`--world=lakeside --seat=elin`). Without `--seat`, the launcher joins the
    first seat, alba.
  - AC-j-4 and AC-j-5: NOT RUN (the operator's). The merge stays gated on them.
- **C5 — close-out.**
  - `origin/main` was merged into the branch (`89687f94`, 51 commits, no conflict). A merge, not a rebase, and
    no force push.
  - LLM logic review of the full diff against `origin/main`, by the implementer. This is not independent; the
    coordinator arranges the red-team review.
    - **I-j-1 holds.** No kernel, contract, System, server or world file changes.
    - **I-j-2 holds.** The only world keys in `package.py` are the ruled `WORLDS` tuple (release content) and
      self-test fixtures. `ENTITY_PACKS` is derived from `requires:`, and the footprint from `<world>.*` names.
    - **Boundaries.** The launcher only adds the bundle's pack roots (`bundle.rs`, `children.rs`). The test is
      under `tools/cli/tests` and reuses its helpers. `godot3d::slice` is an extraction, not a new
      abstraction.
    - **Sizes.** No function over 50 lines is added. `lakeside_removal.rs` is about 320 lines.
    - **Robustness.**
      - Each probe needs its own verdict line, and a missing one is named INCONCLUSIVE.
      - Every child process is killed on drop (`World`, `Drive`, the `godot3d` deadline).
      - The copy is a `scratch!` guard removed on drop.
    - **Nit, not fixed:** `footprints()` reads the 3D scripts from `ROOT` while its other reads honour the
      `root` parameter. This is harmless because the bundle is always built from `ROOT`.
    - **Process slip:** one `sed -i` was run on `lakeside_removal.rs`, against the lane brief. It made only the
      intended one-line import change, and its `.bak` was removed.

**Resume, 2026-12-05 (stale-PR refresh; worktree `impl-s33j`; base `origin/main @ 963f0ae5`).**

- `origin/main` merged in (`e21cab9e`, a merge, no force push). One conflict, `tools/cli/tests/godot3d/mod.rs`:
  this PR moved the Godot spawn out of `play_in` into `slice(arguments)`; main had meanwhile added a client-only
  environment to `play_env` (`.envs(environment)`). Resolved faithfully to both: `slice(arguments)` stays (the
  removal test calls it) and delegates to a new `slice_env(arguments, environment)`, which `play_env` calls. No
  behaviour changes on either side.
- Local evidence on the merge (macOS, Godot 4.7.2):
  - `cargo fmt --all --check` PASS; `cargo clippy -p mineworld-cli -p mineworld-launch --all-targets --all-features
    -D warnings` clean (every `godot3d` user included).
  - `cargo test -p mineworld-launch --lib` PASS (8); `--test launcher lakeside` PASS
    (`lakeside_starts_with_the_bundles_pack_roots`).
  - `cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1` through
    `cast-slots/with-slot.sh`: **PASS 5/5** (277 s). Godot printed its known headless `ERROR: Not supported by this
    display server.` line in the 2D row; the verdicts are the tests' own.
  - `fast`'s Python checks, including `package.py --self-test`, `ci_godot.py --self-test`, `trial_bundle.py
    --self-test`, `ci_release.py` (self-test, citation, check-secrets, check-switch), `test_ci_execution.py` and
    `check_ci_pins.py`: PASS (the `tomllib` ones under `uv run --no-project python`, 3.12).
- Still open: AC-j-4 and AC-j-5 (the operator's, `HUMAN_REVIEW_QUEUE.md` `VIS-3D-LAKESIDE`), the operator ruling on
  the two undeclared perf views, and an independent red-team review of this PR (none is recorded).

**Design review (2026-10-18).** One independent Opus reviewer, verdict REQUEST CHANGES overall, no finding on this
file; R-a's anchors confirmed.

---

## 16. Amendment 1 — decoupled from S32-h, re-based on the data-drawn Lakeside (PROPOSED 2026-11-28)

**Status:** proposed by the implementation session, **awaiting the coordinator's review and, where marked, the
operator's**. §§0–15 stay visible as frozen. Where this section and §§1–14 differ, this section is the proposal and
nothing is implemented until it is accepted.

### 16.1 The ruling recorded

Operator, 2026-11-28 (relayed by the coordinator), quoted: **"8A"**. That is ready-queue
(`_planning/ready-queue-20261127.md`) question 6, answered with its recommendation: "decouple. S33-j measures the
shipped cast as it is; S32 becomes post-MVP unless the operator says otherwise." S32-h is therefore removed from the
start condition. The cast is measured as shipped and not packed by this PR.

Operator, 2026-11-29 (relayed by the coordinator), Q-S33j-2: **Lakeside ships in the release as a playable world.**
§16.4 item 1 (with 1a–1c: the `modern-goods` Entity Pack, the pack roots in `package.py` and the launcher, and
the `fishing` System Pack's licence) is therefore in scope without condition.
### 16.2 What the decoupling alone removes

Only AC-j-1's second clause, "`3d.pck` within its ruled limit". That clause depends on the cast's packing (A-4: the
3D export was already over its limit, and S32-h was to repack the cast). Under the ruling, the clause becomes
**recorded, not gated**: C3 prints `3d.pck`'s measured size beside its ruled limit. Every other part of §2.1 is
independent of S32-h.

### 16.3 Why the rest cannot be implemented as frozen (material; audit at `origin/main @ 35111b0e`)

| # | The frozen premise | Repository truth now | Effect |
| --- | --- | --- | --- |
| M-1 | Lakeside's look is a bespoke script, `scripts/worlds/lakeside/` (S33-c §5.3, R-S33j-c-1). The export moves it into `3d-lakeside.pck`. | Lakeside is drawn **from data**: `presentation/mineworld-default/3D/depictions/lakeside.yaml` (41 KB), `sit_points/lakeside.yaml`, `far_field/lakeside.yaml`, read by the generic builders (`ARC-177`, 16f-c). No `scripts/depictions/lakeside/` exists. `ARC-146`'s note of 2026-10-21 says it directly: "a world drawn from data never needs a `.pck` … S33-j's split concerns only the worlds that still have a bespoke script". | §2.1 items 1–2 (a `world-lakeside` preset, `--export-pack`, `3d-lakeside.pck`) have nothing to package. Q-S33j-1 and `ARC-176` are moot. |
| M-2 | Without the file, 3D `lakeside` **refuses** `PRESENTATION_WORLD_MISSING` (AC-S33-4 row 4, I-j-4 "no fallback depiction"). | The operator's Q-16f-1 (A), recorded in `ARC-52` point 5 and `ARC-146`'s 2026-10-20 note, replaced the refusal: a world key with no depiction is **drawn plainly** from the server's disclosure (`SlicePlainDepiction`). The refusal remains only for a key that is not a world key (`registry.gd:18–24`). | §5.3 row 4 and I-j-4 contradict a later operator ruling. |
| M-3 | The release bundle already carries the Lakeside world. | `scripts/package.py:70` `WORLDS = ("social-cafe", "market-town", "bodies-yard")`. The **Lakeside world pack is not in the bundle**. Its 3D data already ships, because `PACK_3D_PARTS` copies every `depictions/`, `sit_points/` and `far_field/` file. | A player of the release cannot host Lakeside. This is the real packaging gap. |

### 16.4 Proposed revised scope (replaces §2.1 items 1–3 and 6; items 4, 5 and 7 stay)

1. **Ship Lakeside in the bundle, with every pack it requires (revised after the red-team review
   `_reviews/s33j-amend.md`, MAJOR).**
   **Ruled (Q-S33j-2):** the operator, 2026-11-29 (relayed by the coordinator): Lakeside **ships in the release
   as a playable world**. Items 1, 1a, 1b and 1c below are therefore in scope unconditionally.
   - **1 (world).** Add `lakeside` to `package.py`'s `WORLDS`, the bundle's list of shipped worlds. This is
     release content, not packaging logic. The world pack is 35 KB.
   - **1a (Entity Pack).** Lakeside requires `modern-goods` (`worlds/lakeside/world.yaml` `requires:`), and the
     data packs are found only through pack roots named on the command line (`world.yaml:12-15`, `ARC-54`).
     - `package.py` gains `ENTITY_PACKS`, the Entity Packs the shipped worlds require. It is computed at package
       time from every shipped world's `requires:` resolved against `entities/`, never listed by world name. Each
       one is copied with `copy_tracked` to `runtime/entities/<pack>`.
     - Today that is `modern-goods`, plus whatever the other shipped worlds' `requires:` name. C0 lists them.
     - The Presentation Pack root already exists in the bundle: `runtime/presentation/mineworld-default/{2D,3D}`,
       from `PACK_2D_PARTS` and `PACK_3D_PARTS`. C0 checks that its `pack.yaml` files resolve
       `mineworld-default-2d/-3d` from that root.
   - **1b (pack roots).** Nothing in the bundle passes pack roots today (`tools/launch/src/children.rs:55-60`
     starts `server <world> --listen … --save … --stop-on-stdin-eof`; F-RC-7 hit the same gap).
     - The launcher adds `--packs <runtime>/entities --packs <runtime>/presentation/mineworld-default` to every
       server start, for every world: roots are harmless to a world that requires nothing from them.
     - `bundle.rs` names the two roots beside `server()`.
     - `package.py`'s own `probe` server starts pass the same roots.
     - `PLAY.txt` and `LAUNCHER.md` show the same flags for a hand-started server.
   - **1c (the `fishing` System Pack).** No runtime plugin loading is involved.
     - `acme-fishing` is a Rust crate linked into the server binary: `systems/installed/Cargo.toml:33` pins it as
       a git dependency at a fixed `rev` (`ARC-33`, `ARC-66`), and `worldpack` depends on
       `mineworld-installed-systems`. The release binary that `package.py` builds
       (`cargo build --release --locked -p mineworld-cli`) therefore already serves `fishing`, exactly as on the
       development tree, pinned by `Cargo.lock`.
     - What the bundle adds is its licence: C0 reads the pinned commit's licence, and `package.py`'s notices
       include it beside the other third-party notices (`check_contents` refuses a bundle without it).
     - The release build needs network access to the pinned git revision; CI's packaging job already builds the
       workspace, so no new fetch step is added. C0 confirms this on the three OSes.
2. **Size gate, reinterpreted for data.** Lakeside's own footprint in the bundle is its world pack plus the
   Presentation Pack files that only Lakeside uses. C0 lists them: the depiction's referenced assets, minus those
   another shipped world also references. The gate is ≤ 16 MB, the target ≤ 12 MB, the step §8.2 numbers. A
   `package.py` check computes it from the depiction files, so no world key is written in code (I-j-2 holds).
   `3d.pck` is recorded only (§16.2).
3. **The removal test (X-5) under ARC-52 point 5.** `tools/cli/tests/lakeside_removal.rs` (`#[ignore]`, nightly,
   three OSes), on the packaged bundle:
   - (1) the headless `lakeside` digest is equal with and without Lakeside's Presentation Pack files;
   - (2) 2D `lakeside` passes with and without them;
   - (3) 3D `social-cafe` passes without them;
   - (4) **3D `lakeside` without them is drawn plainly** (the start line names "the world's disclosure … drawn
     plainly"), with no crash and no other world's depiction;
   - (5) with them, `--link` passes.

   Row 4 replaces "refuses by name" and follows the later ruling (M-2). I-j-4 becomes "no other world's depiction
   is ever drawn for Lakeside".
4. **Records.** No `ARC-176`. A dated note in `ARC-146` says S33-j shipped no `.pck`, because Lakeside is
   data-drawn, and names the gate of item 2. `docs/MODULE_SPEC.md` §6 is checked against `ARC-177`.
5. **Unchanged:** the perf session (AC-j-4) and the walk (AC-j-5) for the operator, §5.4.

### 16.5 Revised acceptance (replaces AC-j-1 … AC-j-3)

| ID | Criterion |
| --- | --- |
| AC-j-1′ | Lakeside's bundle footprint (item 2) ≤ 16 MB on the macOS, Linux and Windows bundles. `3d.pck`'s size is printed beside its ruled limit, recorded only (§16.2). |
| AC-j-2′ | §16.4 item 3's five rows pass on three OSes. |
| AC-j-3′ | (a) The packaged bundle on each OS holds `runtime/worlds/lakeside`, `runtime/entities/modern-goods` and the fishing licence, and `mineworld validate runtime/worlds/lakeside --packs runtime/entities --packs runtime/presentation/mineworld-default` (the bundle's server) passes. (b) The launcher starts Lakeside from the bundle, and its server log shows the world loaded with `fishing` installed. Mutations, each refused by name: `lakeside` dropped from `WORLDS` (`worlds/lakeside` missing); `modern-goods` left out of `ENTITY_PACKS` (the bundle's validate fails naming `modern-goods`); the launcher's `--packs` removed (the launcher test fails naming the unresolved requirement); an asset only Lakeside references counted twice (the footprint check fails). |

AC-j-4 and AC-j-5 are unchanged.

### 16.6 Revised commit plan (replaces §9 C1–C4)

C0 base and audit (the footprint list; the Entity Packs the shipped worlds require; the fishing licence) · C1
`WORLDS`, `ENTITY_PACKS`, the fishing notice and the footprint gate in `package.py`, with its self-test · C1b the
launcher's pack roots (`tools/launch`, `bundle.rs`, `children.rs`, `PLAY.txt`, `LAUNCHER.md`) and a launcher test ·
C2 `lakeside_removal.rs` · C3 the operator's items (§5.4) · C4 records (§16.4 item 4) · C5 close-out (`full-ci`).
Size: ≈ +90 lines of Python, ≈ +40 lines of launcher Rust, ≈ +300 lines of test.

### 16.7 What the implementation session did instead of implementing

Nothing outside this document changed. It stops here for review (the coordinator's instruction: "if … the decoupled
scope changes the design materially, write the smallest amendment and stop").
