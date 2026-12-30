# PR S28-g — Memory scale gates: 12 people and 100 people for 300 days, every night on three platforms, with the cost formulas checked; and the generic world tiler that builds the 100-person town

## DESIGN FROZEN — 2026-10-19 (operator approved in the primary session: QS28g-1…6 as recommended; AS28-17 file-size bound becomes the measured factor plus 25 %)

```text
Design revision:        draft 1 (2026-10-19)
Author:                 S28-f / S28-g PR-design session (Opus), worktree
                        /Users/yuema137/mineworld-worktrees/design-s28fg, branch docs/pr-designs-s28fg,
                        planning base origin/main @ 1308db6d (#329). S28-a (#242) merged; S28-b, S28-c,
                        S28-e designs FROZEN; S28-d has no design yet; S28-f is designed beside this file
Approved by / evidence: the operator, 2026-10-19, in the primary session: QS28g-1…6 as recommended; AS28-17 file-size bound becomes the measured factor plus 25 %
Implementation base:    origin/main at C0, after S28-d and S28-f have merged; C0 records the commit
Start condition:        step-28 §11.1: S28-d MERGED and S28-f MERGED (neither yet); the nightly workflow
                        exists (yes: .github/workflows/nightly.yml); this design frozen; the primary's dispatch
Execution contract:     §12 (filled; endpoint authority included)
Implementer:            Haiku-class (step-28 §11.1), the primary reviewing
Lifecycle:              DESIGN FROZEN 2026-10-19
```

### Amendment — 2026-11-30 (operator ruling): the 100-person gate runs weekly and before every release

**Ruling.** The operator approved on 2026-11-30 ("全都同意", relayed by the primary session): the 100-person
gate (`test_a_hundred_people_for_three_hundred_days`, §5.5) runs **weekly and before every release, not
nightly**. The nightly keeps the 12-person gate (`test_twelve_people_for_three_hundred_days`). This amends the
scope line ("100 × 300 days … in nightly CI on all three platforms", step-28 §11 S28-g row), §5 item 6 (the
nightly wiring) and the "nightly" half of AS28-18 for the 100-person gate only. The checks S-1…S-9, the bounds,
QS28g-2's homes per OS and the 12-person gate are unchanged. Issue #642 (the 12-person gate's S-7 result) is
separate and is not decided here.

**Why (measured).** Dispatch 46412434902 (head 518c5ee3, #636) ran the 100-person gate in its own job:
- macOS (per-block homes, 3 workers): PASS. The test took 12 216 s (run 3 101 s, absorb 7 739 s, rebuild
  1 374 s; 47 740 578 facts, 6 169 facts/s absorbed), and the build 448 s: about 3.5 h of job.
- Linux (one 100-seat home, QS28g-2) and Windows (per-block): cancelled at the 240-minute cap, with no verdict.
  On Linux one process absorbs the one home. The 12-person absorb ran at about 3 540 facts/s
  (nightly 46296821527), so the 100-person absorb alone is projected at about 13 500 s (3.7 h), and with the
  run, the rebuilds and the build about 5.1 h.
- A nightly cannot carry a job of 3.5–5 h each night. A weekly run, and one before every release, can.

**Wiring (ARC-83 note of 2026-11-30, the weekly half).**
- `.github/workflows/weekly.yml` runs `memory-scale-100-linux`, `-mac` and `-windows`: Sundays at 03:41 UTC,
  on `workflow_dispatch` with the boolean input `release` (the pre-release gate), and on a push to
  `scratch/**-weekly` (pre-merge evidence).
- Each job has 360 minutes, GitHub's limit for a hosted job, so the projected 5.1 h on Linux fits.
- Each job runs `ci_layer.py`'s `memory-scale-100` layer and writes its verdict file. A `report` job judges the
  week through `ci_nightly.py`'s shared report code and keeps the issue "Weekly memory scale is red on main".
- "Before every release" is checked: `release.yml`'s `verify-tag` refuses a final tag whose commit has no green
  `release: true` Weekly run (`ci_release.py` `weekly_release_gate`). A release candidate (`-rc.N`) is exempt,
  and `verify-tag` prints `rc: weekly gate not required` (primary ruling 2026-11-30).
- `nightly.yml` and `ci_nightly.py` `JOBS` no longer list the 100-person jobs. Its `KNOWN_REDS` entry is
  removed.
- `ci_nightly.py --self-test` pins all of this: the weekly jobs exist, the schedule is one day a week, there is a
  `release` input, every job runs the layer with 360 minutes, and no 100-person job is nightly.

### Amendment — 2026-12-29 (operator ruling of 2026-12-29): the 100-person gate runs in parts

The gate outgrew one hosted job. It runs as [`pr-s28g-parts.md`](pr-s28g-parts.md) and `ARC-430` say: one job per system
runs the world, the others absorb their part of the people from its save. This amends §5.5 for the 100-person gate: the
test is now `test_the_world_of_the_hundred` and `test_a_part_of_the_hundred`, S-4 on Linux sees at most 34 people in
one process, and S-10 is new, also for the 12-person gate. The days, the bounds and QS28g-2 are unchanged.

**Effort:** `mvp0` · **Step:** [`step-28-shared-memory.md`](step-28-shared-memory.md) (STEP DESIGN FROZEN
2026-10-14) §§3 (I-S28-2, I-S28-5, I-S28-6), 7.3 (cost formulas), 8.4 (F-S28-11), 9.2 (C-7, C-8), 11 and 11.1
(the S28-g row), 14.1 (QS28-9), 15 (AS28-12 steady state, AS28-17, AS28-18 nightly half), 17 (the risks
"contention" and "too heavy for CI") · **Parent:** [`overall.md`](overall.md) · **Previous PRs:**
[`pr-s28f-home-wiring.md`](pr-s28f-home-wiring.md) (its R-S28g-f-1), S28-d (the anchored scope; design not yet
written: every S28-d name below is the step's and is re-anchored at C0) · **Binding parents:** `CLAUDE.md` §§2,
3, 4 (items 8, 9, 10, 11, 13, 16); `docs/ARCHITECTURE.md` §9.3; `docs/MVP.md` §9 `AC-18`;
`docs/ENGINEERING_STANDARDS.md` §16 (layer 4, nightly); `docs/DECISIONS.md` `ARC-83` (the nightly), `ARC-98`,
`ARC-99`, `ARC-149` (Windows scratch on the local disk).

**Decision ids.** None new. The tiler adds no dependency (it uses PyYAML from the root dev group and the
repository's own generated JSON Schemas), so no `DEP` record is needed.

No hosted model is called by this design or by anything it specifies for CI.

---

## 0. Binding inputs, exactly restated

- **Scope (step-28 §11, S28-g row).** "Scale gates: 12 × 300 days in nightly CI, and 100 × 300 days on a
  generated fixture World Pack (`tests/fixtures/worlds/town-100`, generated by a committed tool) in nightly CI on
  all three platforms; cost-formula checks (AS28-17)." Implementer Haiku; MVP-0's nightly gate.
- **Start (step-28 §11.1).** "S28-d and S28-f merged. The nightly workflow exists (S14)."
- **QS28-9 (ruled "as recommended").** "A generated fixture, built by a committed tool from `social-cafe`'s
  packs, used only by the nightly gate. A 100-person reference world is a product decision, separate from S28."
- **AS28-17 (step §15, verbatim).** "Nightly, on all three platforms: 12 × 300 days, and the generated 100-person
  world × 300 days. Every seat view ≤ bound at every pass point. Home file ≤ physical × 1.25 + 8 MiB. Process RSS
  ≤ `page_cache_kib` + `cache_records` × 512 B + 256 MiB. Rebuild determinism on a sampled 10 seats."
- **AS28-12, second sentence (verbatim).** "Steady state at 300 days (nightly): physical ≤ 0.70 × Σ logical."
- **AS28-18 (verbatim).** "Each criterion of §9.2 as its own test, on social-cafe, 30 days (CI) and 300 days
  (nightly)."
- **The cost formulas (step §7.3).** Seat view ≤ B; Σ seat views ≤ N·B; physical ≤ Σ seat views (I-S28-6);
  expected physical ≈ Σ private + ρ·Σ shared; file ≤ P·(1 + ε) + freelist; process memory = page cache +
  `cache_records` × ≈ 300 B + one consult's rows; place/item shared index ≈ distinct held facts × anchors per
  fact × ≈ 40 B; place/item private ≤ N × `anchors_max` × ≈ 180 B.
- **R-S28g-f-1 (S28-f §10).** "The scale harness opens its homes with `page_cache_kib` from `MemoryConfig()` and
  uses AS28-17's RSS formula with `cache_records = 0` if QS28f-1 is ruled as recommended."
- **Charter (2026-10-18/19).** Speed first; heavy and nightly runs happen at the milestone, not per PR; no
  world-specific hard-coding (a generator that only works for the café is rejected); tools first; at most two
  code-PR CI runs in flight per lane; macOS runners are shared (cap 5).

---

## 1. Goal

S28-a … S28-f prove memory correct on 12 people over 30 days in per-PR CI. Nothing proves it stays bounded and
correct at the scale the step promises: 300 days, and 100 people. After this PR, every night, on Linux, macOS and
Windows:

1. **12 people × 300 days** (`social-cafe`, seed 7) and **100 people × 300 days** (a generated town) run through
   the shipped memory code: real `mineworld run`, real `mineworld perceived` exports, `absorb` with the default
   retention and the stack `person`, `place`, `item`.
2. **The cost formulas are checked** (§5.5): every seat view within its bound after every ingest call and every
   pass; physical ≤ logical; the file and the process memory within their formulas; ten sampled seats rebuilt alone
   give byte-identical seat views; at 300 days the café's physical bytes are at most 70 % of logical; continuity
   C-7 and C-8 hold at 300 days.
3. **The 100-person town is generated** by a committed, generic tool, `tools/worldgen/tile.py`, that tiles any
   World Pack into a larger one. It finds every reference to a place, person or item from the repository's own
   generated JSON Schemas, so it names no world, section or key.
4. **Each night writes its measurements** (wall time per phase, facts per second, bytes, peak RSS) to
   `artifacts/nightly/timings-memory-scale.json`, so a slow-down or a growth is visible as a trend before it is a
   failure.

Nothing changes in memory's behaviour. The one source change is `MemoryHome.dump_lines()` (§5.4), a streaming
form of `dump()` that gives the same bytes without building a 1 GB string. Nothing changes under `kernel/`,
`contracts/`, `server/`, `persistence/`, `systems/`, `worlds/` or `sdk/`.

---

## 2. Scope

### 2.1 In scope

1. **The tiler** `tools/worldgen/` (new): `tile.py`, `README.md`, `pytest.ini`, `tests/test_tile.py` (§5.2).
2. **`MemoryHome.dump_lines()`** (`memory/home/home.py`), `dump()` rewritten on it, same bytes (§5.4).
3. **The scale harness** `cognition/lm-controller/tests/scale_harness.py` (new) and its per-PR smoke test
   `tests/test_scale_harness.py` (new, `real_binary`, a few seconds) (§5.3).
4. **The gates** `cognition/lm-controller/tests/test_memory_scale.py` (new, marker `scale`) and the stack fixture
   `cognition/lm-controller/tests/fixtures/scale.decisions.yaml` (new) (§5.5).
5. **The marker** `scale` in `cognition/lm-controller/pyproject.toml`, deselected by `addopts` (§5.6).
6. **The nightly wiring:** layer `memory-scale` in `scripts/ci_layer.py`; group `memory-scale` and three jobs in
   `scripts/ci_nightly.py`; three jobs and the report's `needs` in `.github/workflows/nightly.yml`; `tools/worldgen`
   in the Python static checks and the `python` / `python-smoke` layers (§5.6).
7. **Calibration evidence** recorded in §15 before the gates' numbers are fixed (C4).

### 2.2 Not in scope, and where it goes

| Item | Where |
| --- | --- |
| A 100-person reference world for players | never in S28 (QS28-9: a product decision) |
| Linking the tiled blocks with passages so people cross between them | not done (QS28g-1 recommended); a later tiler option |
| Tiling Organizations, or configure files that name entities | refused by name by the tiler (§5.2); a later tiler option |
| A multi-person `mineworld perceived` export | not done (QS28g-6 recommended); FU-S28g-1 only if C4's calibration or the nightly shows the exports dominate |
| The record LRU | S28-f FU-S28f-1 |
| C-1 … C-6 at 300 days | they stay with their PRs' 30-day CI tests; C-1's 300-day half is covered by the sampled rebuild (§5.5 S-5) (QS28g-5) |
| Running the nightly on this PR | not done: heavy and nightly runs happen at the milestone (task rule); C7 records the dispatch command for the milestone |
| Any change to memory's behaviour, a schema, a dump or the meter | never (material stop) |

### 2.3 Dependencies and the start condition

- **Required: S28-d merged** (the `place` and `item` scopes, `anchors_max`, the anchored scope's private rows).
  The stack fixture names them, and S-6 counts their rows. C0 records S28-d's shipped ids, parameter names and the
  call that reads a seat's `anchor_known` rows.
- **Required: S28-f merged** (`MemoryHome.open(…, page_cache_kib=…)`, `MemoryConfig`, the `<store>/<instance>/`
  layout; QS28f-1's ruling decides the RSS formula's `cache_records` term).
- **Merged and used:** S28-a's home, S28-b's retention on seat views, S28-c's stack resolution, S28-e's
  `inspect` API (C-7's explanation of sampled ids).
- **Lane limit.** This PR touches CI files, so its own CI runs the full per-PR matrix once; it is one of the
  lane's two allowed code-PR runs.

---

## 3. Audit (`origin/main @ 1308db6d`)

### 3.1 Source anchors

| # | Fact | Where |
| --- | --- | --- |
| G-1 | **No world has more than 12 people** (F-S28-11): `social-cafe`, `bodies-yard`, `market-town` 12, `lakeside` 10. No generator of World Packs exists; `mineworld create` writes a fixed 2-person template. | `worlds/*/world.yaml`; `tools/cli/src/create.rs:1-40` |
| G-2 | **The generated JSON Schemas mark every reference.** Every field that names a place, person, item or organization is `{"$ref": "#/$defs/EntityKey"}`: `world.schema.json` (6 positions), `person.schema.json` (2), `section-routine.schema.json` (`place`), `section-body.schema.json` (2), `section-job`, `section-economy`, `configure-economy`, `configure-happenings`; a place's `passages[].to` in `place.schema.json`. A file of `people/`, `places/` or `items/` "may carry the sections of the System Packs the world enables"; each section `<key>` has `section-<key>.schema.json`. `mineworld reference` generates them and CI checks they do not drift. | `docs/reference/schema/*.json`; `tools/cli/src/reference/` |
| G-3 | `social-cafe`: 6 places (one `street` joins the other five by passages), 4 items, 12 people (11 seats; `otto` is not a seat), the `calendar` configure file (no entity reference). Positions are place-local. | `worlds/social-cafe/` |
| G-4 | PyYAML 6.0 is in the root `[dependency-groups] dev` ("tooling, never a runtime dependency"); `jsonschema` and `referencing` are locked. | `pyproject.toml:27-38`; `uv.lock` |
| G-5 | A path-checked tool with its own tests is the `tools/onboarding` pattern: `pytest.ini` with `testpaths = tests` and a `real_binary` marker; listed in `PYTHON_TOOLS` for ruff, ruff format and pyright; `uv run --locked pytest tools/onboarding` in the `python` layer. | `tools/onboarding/pytest.ini`; `scripts/ci_layer.py:233-283` |
| G-6 | **The nightly.** Groups `parity-long`, `stability`, `clients`, `repeat` (`ci_nightly.py GROUPS`); every job is listed in `JOBS` and in the report's `needs`, and writes a verdict file; a layer in `NIGHTLY_LAYERS` records `started` / `passed` / `failed at`. The `stability` layer already runs `pytest cognition/lm-controller -m slow` on all three OSes (90-minute jobs). Windows jobs move `TEMP`/`TMP` to `RUNNER_TEMP` (`ARC-149`). | `scripts/ci_nightly.py:50-60`; `scripts/ci_layer.py:143-223`; `.github/workflows/nightly.yml:277-372`, `:665-686` |
| G-7 | The cognition member's `addopts` deselect `live_model` and `slow`; a layer's `-m <marker>` replaces that expression. | `cognition/lm-controller/pyproject.toml:78-92` |
| G-8 | **Throughput evidence.** Alice alone, 100 days of the café: 124 066 facts absorbed (≈ 1 241 per person-day), the whole test 48.8 s of which `run` 24.0 s (AFGd-3; AP7-10). The 12-person café perceives 449 726 copies in 30 days (F-S28-1). Wire form ≈ 534 B per perceived fact (F-S28-4). | `pr-p6c-fgd-memory-coherence.md:226`; `pr-s10-p7-milestone-d.md:206`; step §2.2 |
| G-9 | **The file is about three times the dump.** FG-b2 measured an unretained store's file at 3.13 × its dump (40 714 240 B / 12 996 459 B, schema 3); ARCHITECTURE §9.3: the file "holds indexes beside the rows and may reach about three times the dump". | `pr-fg-b2-size-trigger.md:109`, `:401`; `docs/ARCHITECTURE.md:415-417` |
| G-10 | `MemoryHome.dump()` builds the whole canonical text in memory; `SeatView.size()` is metered; `StoreBounds.bound`, `.target` (75 %), `.trigger`; `PassReport.bytes_after`; `home.reclaim()` runs `incremental_vacuum`. | `memory/home/home.py:245-276`; `memory/home/view.py:255-273`; `memory/retention/bound.py:60-90`; `memory/retention/host.py:57-80` |
| G-11 | `home_streams.cafe12` runs `mineworld run … --days 2`, exports each person with `mineworld perceived … --json` into memory, and finds each person's entity from the `named` fact whose name is the person file's `name:`. `binary.mineworld()` runs the binary; `REPOSITORY` is the repository root. | `tests/home_streams.py:191-245`; `tests/binary.py:20-40` |
| G-12 | `mineworld perceived` reads the whole save for each call, one sealed block in memory at a time, and prints as it goes; it has `--since` but no multi-person mode. | `tools/cli/src/perceived.rs:1-90` |
| G-13 | `mineworld decisions <world> --decisions FILE --json` reads any decision list without editing the world. | `tools/cli/src/main.rs:240-250`, `:452-470` |

### 3.2 Findings

| ID | Finding | Resolution |
| --- | --- | --- |
| **F-S28g-1** | AS28-17's "home file ≤ physical × 1.25 + 8 MiB" contradicts the measured ratio (G-9: ≈ 3.1 × on schema 3, and schema 4's positional dump is smaller for the same indexes, so the ratio can only be larger). The criterion as written will fail on a correct home. | **§14 QS28g-3.** |
| **F-S28g-2** | **Cost.** At the café's rate (G-8), 100 people × 300 days is ≈ 37 M perceived facts to export, parse and absorb, and ≈ 20 GB of wire JSON. 12 × 300 is ≈ 4.5 M. Absorption speed at that scale has never been measured; a single process may take hours on Windows. | **§14 QS28g-2** (homes per platform); C4 measures before numbers are fixed; a projection over budget is a material stop. |
| **F-S28g-3** | `MemoryHome.dump()` of a 100-seat home near its bounds is up to ≈ 1 GB, built in memory. That alone would break the RSS criterion it is measured beside. | **Bounded:** `dump_lines()` (§5.4); the harness sums line lengths. |
| **F-S28g-4** | A reference field can live in any System Pack's section, and new sections keep arriving (S29, S30, S34 add them). A tiler with its own list of fields would silently miss the next one. | **Bounded:** the tiler reads the generated schemas (G-2) and refuses any section key that has no schema (§5.2). |
| **F-S28g-5** | Committing a 190-file generated copy of `social-cafe` makes every later edit of the café (frequent: S26, S34, S35) stale the copy, so either a per-PR drift test blocks other lanes or the copy rots. | **§14 QS28g-4.** |
| **F-S28g-6** | AS28-18's 300-day half has no owner in the step's PR list; C-7 and C-8 are the two criteria that only mean something at length. | **§14 QS28g-5.** |
| **F-S28g-7** | Exporting each of 100 people re-reads the whole save (G-12): cost grows with people × facts. | **§14 QS28g-6.** |
| **F-S28g-8** | Measuring RSS in the pytest process would include every earlier test's memory. | **Bounded:** every gate absorbs inside a worker process (`spawn`), and each worker reports its own peak. |

### 3.3 What does not exist

No world tiler; no world of more than 12 people; no scale harness; no `scale` marker; no `memory-scale` layer,
group or job; no streaming dump; no record of absorption speed above one seat.

---

## 4. Reuse, both ways (`REUSE_POLICY.md`)

| Need | Decision | Why |
| --- | --- | --- |
| Reading and writing World Pack YAML | **PyYAML** (`safe_load`, `safe_dump`), already locked in the dev group | the format is YAML; no new dependency |
| Knowing which fields are references | **the repository's generated JSON Schemas** (`mineworld reference`) | already the authority for the pack format and drift-checked in CI; a hand list would rot (F-S28g-4) |
| Validating the generated pack | **the `mineworld` loader itself** (`mineworld run --days 1`) | the loader is the authority; a schema validator would be a second opinion |
| A procedural world generator (WFC tools, roguelike map generators, Godot scene generators) | **Declined** | they make geometry; we need to replicate existing, authored packs with their references rewritten. Our tiler is ≈ 200 lines over our own schemas |
| Peak RSS | stdlib `resource.getrusage` (Linux, macOS) and `ctypes` `GetProcessMemoryInfo` (Windows) | `psutil` is not locked; adding it for one number is not worth a dependency |
| Parallel workers | stdlib `concurrent.futures.ProcessPoolExecutor` with the `spawn` context | same on all three OSes |

---

## 5. Design

Written with every §14 question answered as recommended; each place a "no" would change is marked **[QS…]**.

### 5.1 Layout

```text
tools/worldgen/tile.py                 the tiler (CLI and functions)                          §5.2
tools/worldgen/README.md               what it does, the command, its limits
tools/worldgen/pytest.ini              testpaths = tests; marker real_binary
tools/worldgen/tests/test_tile.py      unit cases + two real-binary cases (two source worlds)
memory/home/home.py                    + MemoryHome.dump_lines(); dump() on it                §5.4
tests/scale_harness.py                 run, export, absorb in workers, measure, check           §5.3
tests/test_scale_harness.py            per-PR smoke (real_binary, seconds)                     §5.3
tests/test_memory_scale.py             the two nightly gates (marker scale)                    §5.5
tests/fixtures/scale.decisions.yaml    the memory stack the gates run                          §5.5
```

(`tests/` here is `cognition/lm-controller/tests/`.)

### 5.2 The tiler (`tools/worldgen/tile.py`)

**What it does, in one sentence.** It copies a World Pack K times as K independent "blocks" of the same town,
gives every place, person and item of block *b* the key `<key>-<bb>`, rewrites every reference inside a block to
that block's copy, and keeps only as many people as asked.

**Command.**

```text
uv run --locked python tools/worldgen/tile.py --source worlds/social-cafe --people 100 --id town-100 \
    --out <dir> [--schemas docs/reference/schema]
```

- `blocks = ceil(people / len(source population))`. Person *p* (0-based, in the source population's order,
  repeated) goes to block `p // n + 1`. For the café, 100 people make 8 full blocks of 12 and a 9th block with
  `alice`, `bob`, `carol`, `dev`. Every block gets every place and every item.
- Keys: `<key>-<bb>`, `bb` two digits from `01`. A source key longer than 61 characters is refused
  (`EntityKey` allows 64).
- `world.id` becomes `--id`; `world.name` becomes `"<source name>, tiled <blocks> times"` (ASCII only).
- **References, found from the schemas.** The tiler loads `world.schema.json`, `place.schema.json`,
  `person.schema.json`, `item.schema.json` and, for each top-level key `<s>` of a place, person or item file that
  the base schema does not define, `section-<s>.schema.json`. It walks each YAML value beside its schema node
  (`properties`, `items`, `additionalProperties`, `$ref` into `$defs`, `anyOf`/`oneOf`: the first branch whose
  type matches the value). A value at an `EntityKey` node is a reference.
  - Inside a place, person or item file of block *b*: the reference `k` becomes `k-bb`.
  - In `world.yaml`, a list of references (`places`, `items`, `population`, `seats`) becomes, block by block, the
    copies that exist (so the 9th block's seats are only its four people's).
- **Names.** A person's `name` (the `naming` section) becomes `"<name> <b>"` for block *b* ≥ 2, so every name
  stays unique; block 1 keeps the source names.
- **Copied as they are:** `mineworld`, `requires`, `systems`, `hosting`, `configure` (the list) and every
  `configure/<key>.yaml` whose schema has no `EntityKey` node holding a value; every non-reference field.
- **Refused by name** (`TileRefused(what, why)`, exit 2, nothing written): an `organizations` section or
  directory; a configure file that holds a reference; a section key with no `section-<key>.schema.json`; a
  reference to a key the source does not define; an output directory that exists.
- **Determinism.** Files are written in key order; YAML with `sort_keys=False` (the source's own order),
  `allow_unicode=True`, `width=100`, LF line ends on every OS; each file starts with `# Generated by
  tools/worldgen/tile.py from <source> (people <N>, blocks <K>). Do not edit; regenerate.` The same arguments give
  byte-identical output on every OS.
- **Python surface** (pyright strict): `tile(source: Path, people: int, world_id: str, schemas: Path) ->
  dict[PurePosixPath, str]` (pure: reads, returns the files); `write(files, out)`; `main(argv) -> int`.

**Why independent blocks [QS28g-1].** Linking blocks needs new passages, and a passage needs two points on two
floors that avoid every solid: geometry the tiler would have to invent per world. Independent blocks need none,
and they keep each person's perception rate the café's, so the 100-person run measures what grows with the number
of seats (the home, its indexes, the process), which is the step's question (§17's contention risk).

### 5.3 The scale harness (`tests/scale_harness.py`)

```python
@dataclass(frozen=True)
class ScaleSpec:
    world: Path; days: int; seed: int; frame: int            # frame 4096
    homes: Literal["one", "per-block"]; workers: int
    sample: int                                              # seats rebuilt alone (10)
    continuity: bool                                         # C-7 / C-8 recall points (the café only)

@dataclass(frozen=True)
class SeatResult:
    seat: str; facts: int; passes: int; largest_size: int; largest_after_pass: int
    size: int; dump_sha256: str | None                      # sha256 only for sampled seats
    l2_empty_days: tuple[int, ...]; most_met_in_l3: bool | None; unexplained: int | None

@dataclass(frozen=True)
class HomeResult:
    path: str; seats: tuple[SeatResult, ...]
    physical: int; logical: int; file_bytes: int; peak_rss: int
    anchor_rows_max: int; wall: dict[str, float]

def run_world(spec, scratch) -> tuple[Path, WorldInstanceId]          # mineworld run …, inspect
def people(world) -> list[tuple[EntityKey, str]]                      # (key, name) from people/*.yaml
def frames(world, save, person, size) -> Iterator[list[PerceivedEvent]]   # a Popen pipe, never a file
def absorb_group(spec, save, instance, group, home_path) -> HomeResult    # runs in a worker
def rebuild_alone(spec, save, instance, seat, path) -> str            # sha256 of the seat view, frames 256
def peak_rss_bytes() -> int                                           # this process's peak, per OS
def check(spec, results, bounds, memory) -> list[str]                 # every S-n violation, as text
def timings(spec, results) -> dict[str, JsonValue]                    # written to artifacts/nightly/
```

- **The run.** `mineworld run <world> --headless --seed <seed> --days <days> --save <scratch>/save`; the instance
  from `mineworld inspect` (as `cafe12`).
- **The stack.** `mineworld decisions <world> --decisions tests/fixtures/scale.decisions.yaml --json`, read with
  the controller's reader; its `memory.default` choice is resolved with S28-c's `resolve(…, seat=…)` and
  `resolve_stack(…)` for every person (non-seats included: memory is the controller's, and every person
  perceives). C0 fixes the exact reading path.
- **Groups.** `homes = "one"`: one group of every person, one home. `homes = "per-block"`: one group per block
  (people whose key ends `-<bb>`; the café is one block). Each group runs in its own worker process
  (`ProcessPoolExecutor(max_workers=workers, mp_context=get_context("spawn"))`). A group's home is
  `MemoryHome.open(<scratch>/store/<instance>/<group>.sqlite, instance, page_cache_kib=MemoryConfig().page_cache_kib)`.
- **Inside a group.** Persons in key order, one after the other (seat-major; I-S28-5 makes the final home the
  same for any interleaving, and AS28-3's per-PR harness owns interleavings). For each person: `home.seat(identity)`
  (the entity from the `named` fact, as `cafe12`); for each frame of `frames(...)`: `report = run(absorb(view,
  frame, frame[-1].id, retention))`; then record `view.size()` and each `PassReport.bytes_after`. At the end:
  `home.reclaim()`; `physical = Σ len(line) over home.dump_lines()`; `logical = Σ view.size()`; `file_bytes` = the
  home file plus any `-wal` / `-journal` beside it; `peak_rss_bytes()`; the `anchor_known` row count per seat
  (S28-d's read, C0).
- **Continuity points** (`continuity = True`): for sampled seats, at the first fact of each simulated day from day
  8, the frame is split there, and `memory_view(view, stack, RecallQuery(at=<that fact's at>, …))` is taken
  (S28-c's signature, C0); a day whose L2 section is empty is recorded. At the end: the counterpart with the most
  perceived facts in the seat's stream (an oracle counted by the harness from the stream it fed, never from
  memory) must be named in L3; 1 000 ids drawn (SplitMix64, seed 7) from the seat's stream are explained by S28-e's
  `explain`, and any answer but held, merged or forgotten counts as unexplained (see S-9).
- **Sampled rebuild.** After the groups end, `sample` seats drawn with SplitMix64 (seed 7) over the sorted keys are
  each rebuilt alone in a fresh one-seat home from a null cursor, frames of 256, in reverse key order;
  `rebuild_alone` returns the sha256 of `SeatView.dump()`.
- **Never** a file of perceived facts on disk (≈ 200 MB per person-year); never `verify` (its per-pass full dumps
  would dominate the run; the per-PR suites own `verify`).

**The smoke test** (`tests/test_scale_harness.py`, `real_binary`, per PR): tile the café to 24 people into
`tmp_path`, run 2 days, run the harness with `homes = "per-block"`, `workers = 2`, `sample = 2`; `check(...)` returns
`[]`; then each S-n check is shown to fire by feeding `check` a copy of the results with one planted violation
(a size over the bound, physical > logical, a file over its formula, an RSS over its formula, a sampled sha256
that differs, an L2-empty day, an unexplained id) and asserting the matching message.

### 5.4 The streaming dump (`memory/home/home.py`)

`MemoryHome.dump_lines() -> Iterator[str]` yields the canonical lines in exactly `dump()`'s order (fact records,
then each seat's private tables in seat order, then shared scope rows), each without its newline.
`dump()` becomes `("\n".join(self.dump_lines()) + "\n").encode("utf-8")` and must give the same bytes on every
existing fixture (the golden and transparency suites, unchanged, prove it). Nothing else changes.

### 5.5 The gates (`tests/test_memory_scale.py`, marker `scale`)

```python
CAFE = ScaleSpec(world=REPOSITORY/"worlds/social-cafe", days=300, seed=7, frame=4096,
                 homes="one", workers=1, sample=10, continuity=True)
TOWN = ScaleSpec(world=<tiled 100 into scratch>, days=300, seed=7, frame=4096,
                 homes=HOMES[sys.platform], workers=os.cpu_count() or 2, sample=10, continuity=False)
HOMES = {"linux": "one", "darwin": "per-block", "win32": "per-block"}      # [QS28g-2]
```

`test_twelve_people_for_three_hundred_days()` and `test_a_hundred_people_for_three_hundred_days()` each run the
harness, write `timings(...)`, and assert `check(...) == []`. The checks:

| Id | Check (hard) | Source |
| --- | --- | --- |
| S-0 | A gate that had nothing to look at is INCONCLUSIVE, never a pass: every person of the world was absorbed and perceived something, had a view and at least one pass; as many seats were sampled as the gate asks, and a followed gate followed somebody; no home's bytes, file, peak memory or (café) shared part reads 0; a followed seat has its S-8 and S-9b answers. Each message carries the id of the check that would have been silent. It sets no limit | #923 (2026-12-28) |
| S-1 | After every `absorb` call, `view.size() ≤ bounds.bound`; every pass's `bytes_after ≤ bounds.target` | AS28-17 "every seat view ≤ bound at every pass point"; §7.3 |
| S-2 | Per home: `physical ≤ logical ≤ seats × bounds.bound`. The upper half follows from S-1 and is no evidence of its own | I-S28-6; §7.3 |
| S-3 | Per home, after `reclaim()`: `file_bytes ≤ physical × K_FILE + 8 MiB`, `K_FILE` as ruled **[QS28g-3]** | AS28-17 |
| ~~S-4~~ | ~~Per worker: `peak_rss ≤ page_cache_kib × 1 024 + cache_records × 512 + 256 MiB`, with `cache_records = 0` while no LRU exists (R-S28g-f-1)~~. Replaced 2026-12-09 (operator ruling on #739) | ~~AS28-17~~ |
| S-4 | Per worker: `peak_rss ≤ rss_bound(sys.platform)`, the OS's largest measured peak × 1.25 rounded up to a MiB (`scale_checks.RSS_PEAKS`, pinned by `test_s4_bounds_are_the_measured_peaks_times_one_and_a_quarter`). Measured on the 12-person gate after #736: Linux 240 586 752 B (nightly 47948251700; also 240 111 616 in 47927508779, 240 218 112 in 48170943626) → **287 MiB**; macOS 269 287 424 B (47948251700; also 259 850 240 in 47927508779, 261 210 112 in 48170943626) → **322 MiB**; Windows 200 835 072 B (48170943626; also 181 018 624 in 47948251700) → **240 MiB**. Earlier peaks, all under these bounds: macOS 275 480 576 (46837570854) and 283 541 504 (46412434902, #642); Windows 180 764 672 (46837570854). The 100-person gate's per-block workers measured macOS 160–164 MB and Windows 127 MB (weekly 46522380490, nightly 46837570854); its one-home Linux worker has no completed run, so its peak is unmeasured and a trip there is evidence for a re-derivation, not a defect by itself | AS28-17 as amended 2026-12-09 |
| S-5 | Each sampled seat's rebuilt-alone sha256 equals its seat view's in the run | AS28-17 "rebuild determinism"; I-S28-2 at 300 days |
| S-6 | Every seat's `anchor_known` row count ≤ the `place` and `item` scopes' `anchors_max`. In the nightly gates nobody comes near the shipped 256 (at most 81 rows in the 100-person run), so there it shows nothing about forgetting; the timings file says `anchor_limit: not reached`. Since 2026-12-24 (#923) the per-PR smoke run sets the limit to 9 for people who meet more places, and is INCONCLUSIVE if nobody does. It reaches the limit for places only: `item_known` is empty in the café. Which row goes, and that no more go than must, is `test_scope_tables.py`'s | §7.3 place/item private |
| ~~S-7~~ | ~~The café only: `physical ≤ 0.70 × logical`~~. Replaced 2026-12-06 by S-7a … S-7w (AS28-12′, operator ruling; step-28 §15.1): the whole-home ratio is reported, not gated | ~~AS28-12 steady state~~ |
| S-7a | The café only: `fact` + `access` + `fact_who` dump bytes ≤ 0.70 × the seats' `l0` + `l0_who` bytes (measured 0.577 × 1.2) | AS28-12′ (a) |
| S-7b | The café's 300-day gate: each seat's private bytes (view less `l0`, `l0_who`) at the end ≤ 1.5 × at day 100 | AS28-12′ (b) |
| S-7c | The café only: exactly one daily pass for each world day after the first on which the seat absorbed a fact | AS28-12′ (c) |
| S-7w | The per-PR probe (café, 70 days): R-W0 and R-W1, each covering a non-zero count | step-28 §15.1.6 |
| S-8 | The café only, sampled seats: no L2-empty day from day 8; the most-met counterpart is in L3 | C-8 **[QS28g-5]** |
| S-9 | The café only, sampled seats: 0 unexplained of 1 000 ids; every id is held, merged or forgotten. It finds an id that no record, episode, chapter or forgotten range accounts for, not every lost record: one whose episode survives reads merged (S-9b). Until 2026-12-24 only `never-perceived` was counted, which a drawn id can never be, so the check could not fail | C-7 **[QS28g-5]** |
| S-9b | The café (sampled seats) and the probe (every seat), against what the seat perceived: each surviving episode counts exactly the perceived facts in its range; every fact of the last `l1_weeks` before the last pass, and every later one, lies in an episode; every fact since the last pass is held; the first `keepsakes` lines exchanged with each person are held. The second and the fourth are judged while no pass was forced. A rule that looked at nothing, or that was judged for nobody, is INCONCLUSIVE, and so are S-5 without a rebuild and S-8 without a day | C-7; #923 (2026-12-24) |

Printed beside the checks (advisory, in the timings file, never asserted): ρ (distinct held ÷ held copies),
expected physical by §7.3's formula against measured, the anchored shared-index bytes against
`distinct × anchors per fact × 40 B`, facts per second per phase, and the per-block homes' duplicate of
world-audience facts (facts every block perceives, stored once per block home).

`tests/fixtures/scale.decisions.yaml`:

```yaml
# The memory stack the nightly scale gates run (pr-s28g §5.5): the default policy and bound, and the three bundled
# recall scopes at their defaults. Names re-anchored on S28-d at C0.
memory:
  default:
    policy: consolidate
    store_bound_mib: 20
    scopes:
      - { id: person }
      - { id: place }
      - { id: item }
```

### 5.6 The wiring

- **Marker.** `cognition/lm-controller/pyproject.toml`: `"scale: a nightly scale gate (pr-s28g); the nightly
  memory-scale layer runs these"`; `addopts` `-m "not live_model and not slow and not scale"`.
- **`scripts/ci_layer.py`:** `"memory-scale": [["cargo", "build", "--release", "--locked", "-p", "mineworld-cli"],
  ["uv", "run", "--locked", "pytest", "cognition/lm-controller", "-m", "scale"], ["python3",
  "scripts/check_scratch.py", "left", "--target-dir", "target"]]`; `"memory-scale"` in `NIGHTLY_LAYERS` and in
  `MEASURES_DISK`. The harness uses `MINEWORLD_BIN` = `target/release/mineworld` (set by the test from the
  repository root when the release binary exists, else the debug one, as `binary.binary()` does).
  `tools/worldgen` joins `PYTHON_TOOLS`; `["uv", "run", "--locked", "pytest", "tools/worldgen"]` joins `python`,
  and `… "-m", "not real_binary"` joins `python-smoke`.
- **`scripts/ci_nightly.py`:** `GROUPS` gains `"memory-scale"`; `JOBS` gains `("memory-scale-linux",
  "memory-scale")`, `("memory-scale-mac", "memory-scale")`, `("memory-scale-windows", "memory-scale")`; the
  self-test still passes (it counts `JOBS`).
- **`.github/workflows/nightly.yml`:** three jobs modelled line for line on `stability-linux` / `-mac` /
  `-windows` (`needs: gate`; `if: … contains(needs.gate.outputs.groups, ',memory-scale,')`; layer
  `memory-scale`; the Windows `TEMP`/`TMP` step; verdict with `--layer memory-scale`; artifact
  `nightly-memory-scale-<os>`), `timeout-minutes: 240` **[QS28g-2]**; the report's `needs` gains the three; the
  `groups` input description lists `memory-scale`.

---

## 6. Invariants this PR holds

| ID | Invariant | Checked by |
| --- | --- | --- |
| I-g-1 | Memory's behaviour, every schema, every dump and the meter are unchanged; `dump()` gives the same bytes | the golden and transparency suites, unchanged, on the PR's CI |
| I-g-2 | The tiler names no world, section, key or system; every reference it rewrites is found from a schema | AC-g-1, AC-g-3 (scan) |
| I-g-3 | The same tiler arguments give byte-identical output on every OS | AC-g-2 |
| I-g-4 | No gate writes perceived facts to disk; no gate calls a model | AC-g-6 (scan) |
| I-g-5 | No per-PR run gets slower by more than the smoke test (seconds) | AC-g-7 |
| I-g-6 (I-S28-10) | No path under `kernel/`, `contracts/`, `server/`, `persistence/`, `systems/`, `worlds/`, `sdk/` changes | AC-g-9 |

---

## 7. Test ownership (test rules §26)

| Layer | Owns | Where |
| --- | --- | --- |
| Static | ruff, ruff format, pyright strict over `tools/worldgen` and the new test modules | CI `fast` |
| Unit | the tiler's walk against small schema and YAML fixtures: a reference in a section, in a list, under `anyOf`; renaming; world-list expansion; the 9th block's partial seats; names; every refusal | `tools/worldgen/tests/test_tile.py` |
| Real binary (per PR) | the tiled café (24 people) and tiled `bodies-yard` (30 people) load and run one day; the harness end to end on 24 × 2 days; every check fires on its planted violation | `test_tile.py` (`real_binary`), `tests/test_scale_harness.py` |
| Unit | `dump_lines()` joined equals `dump()` on a two-seat home; the existing golden suite | `tests/test_home_store.py` (one case added) |
| Gate 2 (real lifecycle, nightly) | the two 300-day gates: real run, real exports, real absorption, real files and processes | `tests/test_memory_scale.py` in the `memory-scale` layer |
| Gate 1 (real LLM) | **NOT REQUIRED**: no model anywhere | — |

The oracles: the bounds are the retention's own `StoreBounds` (fixed numbers); physical and logical are lengths
of canonical dumps; the rebuild compares two independent runs; the most-met counterpart and the sampled ids come
from the stream the harness fed, never from memory.

---

## 8. Acceptance criteria (fixed before measuring, `ARC-23`)

| ID | Criterion | Ref |
| --- | --- | --- |
| AC-g-1 | **Tiler, café.** `tile.py --source worlds/social-cafe --people 100 --id town-100` writes 54 places, 36 items, 100 people (the 9th block `alice-09`, `bob-09`, `carol-09`, `dev-09`), seats = the copies of the 11 source seats that exist (8 × 11 + 4 = 92), every `passages[].to`, `routine[].place`, `location.place` and `body.at.place` naming its own block; `mineworld run <out> --headless --seed 7 --days 1` succeeds | §5.2 |
| AC-g-2 | **Determinism.** Two runs of the same command give identical bytes (sha256 over every file in path order); every file ends in LF and starts with the generated header | I-g-3 |
| AC-g-3 | **Second world (charter).** `--source worlds/bodies-yard --people 30` loads and runs one day; `--source worlds/market-town` is refused naming `organizations`; a fixture pack with a section that has no schema is refused naming the section; a fixture reference to an undefined key is refused naming the file and the key; `tile.py` contains no world, place, person or section name (source scan against the source packs' keys) | I-g-2 |
| AC-g-4 | **Harness smoke.** On the 24-person tiled café over 2 days, `check(...) == []`; each of S-1 … S-9's planted violations produces its message | §5.3 |
| AC-g-5 | **Streaming dump.** `b"".join` of `dump_lines()` with newlines equals `dump()` on a two-seat home, and the golden and transparency files pass unchanged | I-g-1 |
| AC-g-6 | **Scans.** No `open(` in `scale_harness.py` writes a perceived fact; no import of `record`, `gateway` or a backend in the harness or the gates | I-g-4 |
| AC-g-7 | **Per-PR cost.** `test_tile.py` and `test_scale_harness.py` together ≤ 60 s on Linux CI | I-g-5 |
| AC-g-8 | **Wiring.** `python3 scripts/ci_layer.py --list memory-scale` prints the three commands; `python3 scripts/ci_nightly.py --self-test` passes; `nightly.yml` lists three `memory-scale-*` jobs, each in the report's `needs` | §5.6 |
| AC-g-9 | **Diff scan.** `git diff --name-only origin/main...HEAD` lists nothing under `kernel/`, `contracts/`, `server/`, `persistence/`, `systems/`, `worlds/`, `sdk/` | I-g-6 |
| AC-g-10 | **The nightly gates (at the milestone).** On the first milestone night: `memory-scale-linux`, `-mac` and `-windows` each PASS, both gates, every S-n; the timings file is in each artifact. A FAIL is fixed in the milestone's batch (charter) | AS28-17, AS28-12, AS28-18 |

---

## 9. Commit plan

Each commit tracks **implementation**, **deterministic validation** and **LLM logic review** separately; `[x]`
needs the work and recorded evidence; an inapplicable item is `N/A` with the audited reason.

### 9.0 The procedure for every commit

Run every command from `/Users/yuema137/mineworld-worktrees/impl-s28g`. Never `cd` elsewhere.

1. Re-read this commit's section and the design sections it cites. Re-read every file you will edit, in full.
2. Make the numbered steps, in order. Do not do work that belongs to a later commit.
3. Run the commit's validation commands. Record the command, the count, the wall time and PASS / FAIL /
   INCONCLUSIVE.
4. Mutations: `cp f f.orig`, plant, run the named test, record it red, `mv f.orig f`, check `git diff --stat`
   clean for that file, run it green.
5. Static: `uv run --locked ruff check cognition/lm-controller tools/worldgen`; `uv run --locked ruff format
   --check cognition/lm-controller tools/worldgen`; `uv run --locked pyright cognition/lm-controller
   tools/worldgen`. Tests one file at a time. **R-LOAD-1:** never the whole member suite, never `cargo test
   --workspace`; anything that runs `mineworld` for more than a few seconds goes through
   `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`. Markdown: `python3 scripts/check_doc_headings.py`;
   `python3 scripts/check_decision_ids.py`.
6. Review: answer the commit's review question in §15.
7. `git status --short`, `git diff --stat`: every changed path is in the commit's **Files**.
8. Update §15 in the same commit.
9. Stage by explicit path; `git commit -m "<message>" -m "Co-Authored-By: Claude Opus 5.5 (1M context)
   <noreply@anthropic.com>"`. No heredoc, no `sed -i`, no `python3 -c`.
10. A material stop (§12) is reported, not improvised around.

#### C0 — Base and re-audit (Markdown only)

- **Files:** this file (§15).
- Steps:
  1. Record the base. Confirm S28-d and S28-f merged (`git log`); not merged → material stop.
  2. Re-anchor G-1 … G-13. Record S28-d's scope ids, the `anchors_max` parameter name, and the call that counts a
     seat's `anchor_known` rows; S28-f's `MemoryConfig` and `MemoryHome.open(…, page_cache_kib=…)`; S28-c's
     `resolve` / `resolve_stack` / `memory_view` signatures; S28-e's `inspect` entry for one id.
  3. Record QS28f-1's ruling (the `cache_records` term) and QS28g-3's (`K_FILE`).
  4. Check that `docs/reference/schema/` holds a `section-<key>.schema.json` for every top-level key used in
     `worlds/social-cafe` and `worlds/bodies-yard` people, places and items files (list them).
- Validation: the doc scripts.
- [ ] Implementation. [ ] Validation. [ ] Review: the base satisfies §2.3.
- **Commit message:** `docs(plan): S28-g — open the ledger at the base`

#### C1 — The tiler

- **Goal:** a generic, deterministic tool makes the 100-person town from any simple World Pack.
- **Files:** `tools/worldgen/{tile.py, README.md, pytest.ini}`, `tools/worldgen/tests/{test_tile.py,
  conftest.py, fixtures/…}`, `scripts/ci_layer.py` (`PYTHON_TOOLS`, `python`, `python-smoke` lines only).
- Steps: §5.2. The README: one paragraph (what, the command, the limits: independent blocks, refusals), a link to
  this design. `conftest.py` provides the `mineworld` binary path as `tools/onboarding/tests/conftest.py` does.
- Validation: `uv run --locked pytest tools/worldgen` (unit and `real_binary`, AC-g-1 … AC-g-3). Mutation
  **M-g-1** (the walk ignores `anyOf`) → the `anyOf` unit case red; **M-g-2** (world lists renamed instead of
  expanded) → AC-g-1 red; **M-g-3** (no refusal for a section without a schema) → its case red.
- [ ] Implementation. [ ] Validation. [ ] Review: no literal of a world, a key or a section name in `tile.py`.
- **Commit message:** `feat(tools): worldgen tile — a World Pack tiled into independent blocks (S28-g)`

#### C2 — The streaming dump

- **Files:** `cognition/lm-controller/src/mineworld_cognition/memory/home/home.py`,
  `cognition/lm-controller/tests/test_home_store.py`.
- Steps: §5.4; one test (AC-g-5).
- Validation: `test_home_store.py`; `test_home_golden.py`; `test_home_transparency.py` (one at a time). Mutation
  **M-g-4** (`dump_lines` yields the seats before the fact records) → AC-g-5 red.
- [ ] Implementation. [ ] Validation. [ ] Review: `dump()`'s bytes are statement-for-statement the same order.
- **Commit message:** `feat(memory): MemoryHome.dump_lines, the home's dump without building it (S28-g)`

#### C3 — The scale harness and its smoke test

- **Files:** `cognition/lm-controller/tests/{scale_harness.py, test_scale_harness.py,
  fixtures/scale.decisions.yaml}`, `cognition/lm-controller/pyproject.toml` (the `scale` marker and `addopts`).
- Steps: §5.3, §5.5's fixture, §5.6's marker.
- Validation: `test_scale_harness.py` through the slot (AC-g-4, AC-g-6, AC-g-7: record its wall time). Mutation
  **M-g-5** (`check` skips S-5) → the planted sha256 case red.
- [ ] Implementation. [ ] Validation. [ ] Review: the harness never writes a perceived fact to disk; RSS is taken
  in the worker, not in pytest.
- **Commit message:** `test(cognition): the memory scale harness, with a per-PR smoke run (S28-g)`

#### C4 — Calibration (ledger only; local, through the slot)

- **Goal:** measure before the gates' numbers and budgets are fixed (`ARC-23`: criteria are fixed before the
  measurement they judge; here the criteria are fixed, and only `K_FILE` and the per-platform mode depend on it).
- **Files:** this file (§15).
- Steps, each through `with-slot.sh`, recording wall time and load average:
  1. The café, 12 people, 30 days, `homes = "one"`: wall per phase (run, exports, absorb), facts per second,
     physical, logical, `file_bytes / physical`, peak RSS.
  2. The tiled town, 100 people, 10 days, `homes = "one"` and `homes = "per-block"` with 4 workers: the same
     figures.
  3. **Projection to 300 days:** `wall_300 = wall_measured × 30 × 1.5` for the town (× 10 × 1.5 for the café),
     the 1.5 for passes growing as stores fill; Windows assumed × 3 Linux (G-6's Windows scratch note).
  4. If QS28g-3 is ruled as recommended: `K_FILE = ceil_to_0.05(max measured file_bytes / physical × 1.25)`;
     record it and write it into `test_memory_scale.py` at C5.
  5. **Stop rule (material):** if the projected Linux `homes = "one"` town run exceeds 200 minutes, or the
     projected Windows `per-block` run exceeds 200 minutes, stop and report the figures with the options (more
     workers, a multi-person export, a shorter frame of days per night) to the coordinator.
- [ ] Implementation (measurements recorded). [ ] Validation (projection under the stop rule). [ ] Review: the
  numbers came from the shipped code on the base.
- **Commit message:** `docs(plan): S28-g — calibration of the scale gates`

#### C5 — The gates

- **Files:** `cognition/lm-controller/tests/test_memory_scale.py`.
- Steps: §5.5 with `K_FILE` from C4; the timings file at `REPOSITORY / "artifacts/nightly/timings-memory-scale.json"`
  (directory created if missing).
- Validation: `uv run --locked pytest cognition/lm-controller/tests/test_memory_scale.py -m scale --collect-only`
  collects exactly two tests; the full run is **not** made locally (it is the nightly's).
- [ ] Implementation. [ ] Validation. [ ] Review: each S-n of §5.5 is asserted once, in one place (`check`).
- **Commit message:** `test(cognition): nightly memory scale gates, 12 and 100 people for 300 days (S28-g)`

#### C6 — The nightly wiring

- **Files:** `scripts/ci_layer.py`, `scripts/ci_nightly.py`, `.github/workflows/nightly.yml`.
- Steps: §5.6.
- Validation: `python3 scripts/ci_layer.py --list memory-scale`; `python3 scripts/ci_nightly.py --self-test`;
  `python3 scripts/check_ci_pins.py` (the new jobs reuse the pinned action SHAs). Mutation **M-g-6** (one new job
  left out of the report's `needs`) → `ci_nightly.py --self-test` or `check_ci_pins.py` red (record which; if
  neither catches it, record that honestly and add the job to `JOBS` only).
- [ ] Implementation. [ ] Validation. [ ] Review: the three jobs differ from the `stability-*` jobs only in name,
  layer, group and timeout.
- **Commit message:** `ci(nightly): the memory-scale group on Linux, macOS and Windows (S28-g)`

#### C7 — Close-out

- **Files:** this file (§15).
- Steps: AC-g-9's diff scan; push `mvp0/pr-s28g`; `gh pr create`; report MERGE-READY with the head SHA once its CI
  is green. Record the milestone command: `gh workflow run nightly.yml -f groups=memory-scale -f force=true`
  (run by the coordinator at the milestone, AC-g-10).
- [ ] Implementation. [ ] Validation: CI green on the exact head. [ ] Review: deviations recorded.
- **Commit message:** `docs(plan): S28-g close-out`

---

## 10. Requirements on other PRs, and parent edits (owner: the primary session)

- **FU-S28g-1 (follow-up, unassigned).** A multi-person `mineworld perceived` export (one save scan, one file or
  pipe per person), only if C4 or the nightly shows the exports dominate.
- **FU-S28g-2 (follow-up, unassigned).** A tiler option that links blocks by passages, if a later gate needs
  people to cross between blocks.

| Document | Edit |
| --- | --- |
| `step-28-shared-memory.md` §15 AS28-17 | the file bound reads `physical × K_FILE + 8 MiB` with C4's `K_FILE` (QS28g-3 as ruled); the RSS term `cache_records × 512 B` is 0 while no LRU exists |
| `step-28-shared-memory.md` §11 | the fixture is generated at use, not committed (QS28g-4 as ruled); AS28-18's 300-day half for C-7 and C-8 is S28-g's (QS28g-5) |
| `docs/ARCHITECTURE.md` §9.3 | none: its "about three times the dump" already matches G-9 |
| `overall.md` | S28-g frozen / merged; the nightly's new group |

---

## 11. R-LOAD-1

Locally: only the commit's test files, one at a time, plus ruff, ruff format, pyright and the doc scripts.
Everything that runs `mineworld` beyond a few seconds, and all of C4, goes through
`/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`, with the load average recorded. The 300-day gates
never run locally; they are the nightly's. The PR's CI on the exact head is the gate for the PR.

---

## 12. Execution contract

```text
PROJECT / PR:            MineWorld mvp0, S28-g — memory scale gates (12 and 100 people × 300 days, nightly, three
                         platforms), the cost formulas, the generic world tiler
PRIMARY DESIGN DOC:      .structured-coding/plans/mvp0/pr-s28g-scale-gates.md
RELATED / BINDING DOCS:  step-28-shared-memory.md (§§3, 7.3, 8.4, 9.2, 11, 14.1, 15, 17); pr-s28f-home-wiring.md
                         (§10); S28-d's design once written; docs/ARCHITECTURE.md §9.3; docs/MVP.md §9 AC-18;
                         docs/ENGINEERING_STANDARDS.md §16; docs/DECISIONS.md ARC-83, ARC-149;
                         .structured-coding/standards.md; CLAUDE.md
WORKTREE:                /Users/yuema137/mineworld-worktrees/impl-s28g, its own, held by one session
BRANCH:                  mvp0/pr-s28g, created from origin/main
START CONDITION:         S28-d and S28-f merged AND this design frozen, then the primary session's dispatch
IMPLEMENTATION BASE:     origin/main at C0; C0 records it
APPROVED SCOPE:          §2.1 items 1–7, as §14's rulings shape them        (unresolved until §14 is ruled)
FROZEN INVARIANTS:       step-28 I-S28-2, I-S28-5, I-S28-6, I-S28-10; §6 I-g-1 … I-g-6; memory's behaviour,
                         schemas, dumps and meter unchanged; §8 as written
SEQUENCE:                C0 … C7 (§9)
ALLOWED COMMANDS:        uv run --locked *; uv sync --locked; cargo build [--release] -p mineworld-cli;
                         target/*/mineworld *; the slot script; git; gh (never merge; never dispatch the
                         nightly); python3 scripts/*; mkdir -p; cp; mv; sed -n
NEVER:                   python3 -c; sed -i; heredoc writes; curl; git add -A; cargo test --workspace or the
                         whole member suite locally (R-LOAD-1); a 300-day run locally; reading any key or .env;
                         calling any model; editing a golden, a cassette, a pinned digest or a World Pack under
                         worlds/; edits outside APPROVED SCOPE
MATERIAL STOPS:          S28-d or S28-f not merged; C4's stop rule; a check that fails on correct code for a
                         reason this design did not foresee (report with numbers, never loosen silently); a
                         needed change to memory's behaviour, a schema, a dump or the meter; a needed change
                         under kernel/, contracts/, server/, persistence/, systems/, worlds/, sdk/; a new
                         dependency or a lock change
PLATFORMS:               Linux, macOS, Windows (the tiler's tests in the python jobs; the gates in the nightly)
VALIDATION BUDGET:       per PR: the tiler tests and the smoke test ≤ 60 s on Linux CI; C4 ≤ 60 min of local
                         slot time in all; the nightly jobs ≤ 240 min each. Gate 1: NOT REQUIRED
LIVE DOCUMENTATION:      this document (§15)
ENDPOINT AUTHORITY:      implementation + local validation: authorized once the start condition holds and the
                                                         design is frozen
                         semantic commits: authorized
                         branch push: authorized
                         PR creation / update: authorized
                         CI repair to green on the exact head: authorized
                         endpoint: the PR MERGE-READY (head SHA reported to the coordinator)
                         merge: NOT authorized for the implementation session; the coordinator merges
                         nightly dispatch: NOT authorized; the coordinator runs it at the milestone (AC-g-10)
POST-MERGE SYNC OWNER:   primary: step-28, overall.md; implementation session: this ledger
STOP CONDITION:          S28-g MERGE-READY — DO NOT MERGE
```

---

## 13. Risks

| Id | Risk | Mitigation |
| --- | --- | --- |
| R-g-1 | The 100-person run does not fit 240 minutes on some platform | C4's projection and stop rule; `per-block` with all cores on macOS and Windows; FU-S28g-1 if the exports dominate |
| R-g-2 | A nightly macOS job of up to 4 h holds one of the 5 shared macOS runners | it runs at 10:17 UTC, outside working hours; the gate skips nights when `main` has not moved (G-6) |
| R-g-3 | Runner disk: a 300-day 100-person save plus homes | the save holds compressed sealed blocks (SR-b); homes are bounded (S-2); no perceived file is written; `check_scratch.py left` cleans up |
| R-g-4 | A new System Pack section arrives without a schema and the tiler refuses the café | that refusal is the intended fail-closed signal; `mineworld reference` generates a schema for every section, so the fix is regenerating the reference |
| R-g-5 | Independent blocks under-state sharing in a dense town | stated in the README and the timings file; S-7's 0.70 holds on the café, which is the step's criterion; FU-S28g-2 can add links |
| R-g-6 | A Haiku implementer loosens a check to get a green night | NEVER list and the material-stop rule; the checks live in one function, reviewed by the primary |

---

## 14. Operator questions (each with a recommendation)

| Id | Question | Recommendation |
| --- | --- | --- |
| **QS28g-1 [operator — the 100-person town's shape]** | The generated town copies the café into 9 blocks. Should the blocks be linked so people walk between them? Linking needs new doorways placed on floors and clear of furniture, which the tool would have to invent for each world. | **Independent blocks.** The tool stays generic (it works on any simple World Pack), each person perceives at the café's real rate, and the run tests what grows with the number of people: the home file, its indexes and the process. Linking can be a later option (FU-S28g-2). |
| **QS28g-2 [operator — one home or several, and the time budget]** | 100 people × 300 days is about 37 million perceived facts. One process with one home may take hours, longest on Windows. Run one 100-seat home on every platform, or one home per block in parallel processes? | **Linux: one 100-seat home** (this is the scale question of step §17: one file for many seats). **macOS and Windows: one home per block, in parallel worker processes.** Every seat's memory is the same either way (I-S28-2), and blocks share almost no facts, so the bytes barely change. Jobs get 240 minutes. C4 measures first and stops if even this does not fit. |
| **QS28g-3 [operator — the file-size bound]** | AS28-17 says the home file is at most 1.25 × its canonical dump + 8 MiB. FG-b2 measured 3.13 × (SQLite stores indexes beside the rows), and ARCHITECTURE §9.3 says "about three times". As written, the check fails on a correct home. | **Amend it to a measured factor:** file ≤ physical × `K_FILE` + 8 MiB, where `K_FILE` is the largest ratio C4 measures, plus 25 %, rounded up to 0.05. The same kind of amendment as AC-a-9 (2026-10-18). The check still catches a home that stops reclaiming pages, which is what it is for. |
| **QS28g-4 [operator — commit the generated town?]** | The step names `tests/fixtures/worlds/town-100`, generated by a committed tool. Committing the 190 generated files means every later edit of the café makes the copy stale. | **Generate it at use, commit only the tool.** The gate tiles the café into scratch each night, so the town always matches today's café. The tool's own tests prove it deterministic and generic. Nothing is kept under `tests/fixtures/worlds/`. |
| **QS28g-5 [operator — continuity at 300 days]** | AS28-18 asks for each continuity criterion at 300 days nightly, but no PR owns that half. | **S28-g runs C-7 (every id held, merged or forgotten) and C-8 (life accumulates) on 10 sampled café seats at 300 days**, and its sampled rebuild already proves C-1 (sharing is invisible) at 300 days. C-2 … C-6 stay with their own PRs at 30 days in per-PR CI, where they are cheaper and already discriminating. |
| **QS28g-6 [primary — the perceived exports]** | `mineworld perceived` re-reads the whole save for each person, so 100 people read it 100 times. Add a multi-person export now? | **Not now.** Stream each person's export through a pipe (no files). C4 measures the share of time the exports take; if they dominate, a multi-person export is a small follow-up (FU-S28g-1). |

---

## 15. Ledger (live during implementation)

### Commit ledger

Implementation session 2026-10-19 (Opus, worktree `impl-s28g`, branch `mvp0/pr-s28g`), under the charter's
SPEED FIRST rule: quick local checks only, no mutation runs, no independent reviewer, no 300-day or 100-person
run locally.

| Commit | SHA | Implementation | Validation | Review |
| --- | --- | --- | --- | --- |
| D-g-0 stack: S28-f merged into S28-d's head | `9401e443` | [x] | [x] pyright 0; test_controller_seat 20, _log 6, _homes 15, test_home_open 12, test_scope_host 14, test_home_cassettes 2: PASS | [x] both PRs' behaviour kept (below) |
| C2 streaming dump | `a6494ff6` | [x] | [x] test_home_store 12, test_home_golden 6, test_home_transparency 3: PASS | [x] same statements, same order; `dump()` is the join |
| C1 tiler | `54352122` | [x] | [x] unit 13 PASS; real-binary 2: see Evidence | [x] scan: no world key in `tile.py` (AC-g-3 test) |
| C3 harness + smoke | `68816fc8` | [x] | [~] static PASS; AC-g-6 scan PASS; smoke: see Evidence | [x] no perceived file; RSS taken in the worker |
| C4 calibration | — | N/A locally | INCONCLUSIVE: left to the nightly (task rule) | — |
| C5 gates | `ed61d92c` | [x] | [x] `--collect-only -m scale`: exactly 2; default run: 0 collected (2 deselected) | [x] every S-n in `check` only |
| C6 nightly wiring | `7c96bb43` | [x] | [x] `ci_layer.py --list memory-scale` 3 commands; `ci_nightly.py --self-test` passed; `check_ci_pins.py` agrees; nightly.yml parses, 19 jobs = 19 needs = 19 `JOBS` | [x] the jobs differ from `stability-*` in name, layer, group, timeout only |
| C7 close-out | this commit | [x] | AC-g-9 scan below | [x] deviations recorded |

### Evidence

- **Base (C0).** Not origin/main: the branch is stacked (D-g-0) on S28-d's head `2811550a` (PR #365, open) with
  `origin/mvp0/pr-s28f` merged (`9401e443`); #361 (S28-f) merged to main during the session (`c6964872`).
- **Re-anchors (C0).** S28-d: scopes `place`, `item` (`memory/scopes/anchored.py`), parameter `anchors_max`
  (`AnchoredParameters`), table `<scope>_known` keyed by `seat`; S28-f: `MemoryConfig().page_cache_kib` (8 192),
  `MemoryHome.open(…, page_cache_kib=…)`; S28-c: `resolve(choice, registry, seat=)`, `resolve_stack(choice,
  registry, seat=)`, recall through `memory.scopes.host.recall(view, stack, RecallQuery(at=…), on_defect=)`;
  S28-e: `memory.explain.explain(view, event, perceived)`. QS28f-1 ruled as recommended (no LRU):
  `cache_records = 0`. QS28g-3 ruled: `K_FILE` = measured + 25 %.
- **Schemas (C0 step 4).** Every top-level key of `social-cafe` and `bodies-yard` people/places/items files has a
  schema (`section-name`, `-appearance`, `-routine`, `-persona`, `-body`, base `location`/`tags`/`note`/
  `passages`): the tiler tiles both without a refusal.
- **Tiler smoke (pure Python).** `tile.py --source worlds/social-cafe --people 100 --id town-100 --unique name
  --drop settlement`: 219 files, 81 places, 36 items, 100 people, the 9th block `alice-09` … `dev-09`.
- **Real-binary cases** (debug build, after #374 and #377 were merged in, 2026-10-20), each run alone:
  - `test_tile.py` social-cafe-24, one day: PASS.
  - `test_tile.py` bodies-yard-30, one day: PASS.
  - `test_scale_harness.py`, 24 people × 2 days, per-block homes, 2 workers: 3 passed in 10.4 s. This
    includes `check(...) == []` and every planted S-n firing (AC-g-4). It is within AC-g-7's 60 s.
  - Extra smoke, not a gate: the café tiled to 100 people ran one day with `--stride 100` (6.6 s), and
    `perceived --person alice-09` gave 1 103 facts. So the 100-person run is no longer refused.
  - Before the fixes, the same cases failed as D-g-8 records.
- **AC-g-9.** `git diff --name-only origin/main...HEAD` lists nothing under `kernel/`, `contracts/`, `server/`,
  `persistence/`, `systems/`, `worlds/`, `sdk/` (run 2026-10-19: `.github` 1, `.structured-coding` 2,
  `cognition` 62, `docs` 8, `scripts` 2, `tools` 7 files, S28-d's stacked diff included). PASS.
- **Milestone command (AC-g-10, the coordinator's).** `gh workflow run nightly.yml -f groups=memory-scale -f
  force=true`; C4's calibration is that night's `timings-memory-scale.json` (`file_over_physical`, walls, RSS).

### Mutations

N/A for this session: the charter's SPEED FIRST rule (2026-10-18) removes mutation runs per PR; M-g-1 … M-g-6
stay listed for the milestone batch.

### Deviations and findings

F-S28g-1 … F-S28g-8 (§3.2), recorded at design time.

| Id | Kind | Record |
| --- | --- | --- |
| D-g-0 | bounded (process) | Stacked on S28-d and S28-f before either merged (the lead's dispatch). The merge's three conflicts were resolved keeping both: `log.py` has both `ScopeChangeRecord` and `PassLine` in one `LogLine`; `seat.py` holds the view through `SeatHomes.hold` and binds the stack under the home's write lock; `home.py` imports both `scope_tables` and the page-cache config. Later the lead merged main into S28-d (#365, `42610bc4`) and reached the home through `held.view.home`. This branch merged that head and took its `seat.py` and `homes.py`, so the extra `HeldSeat.home` field is gone. |
| D-g-1 | bounded | The café now has 9 places (not 6), so AC-g-1's "54 places" is 81; the test asserts `9 × len(source places)` and 36 items, which is the criterion's intent. |
| D-g-2 | bounded | `tile.py` names no section: the per-block name suffix is the option `--unique <section>` and a world key the copy cannot keep is `--drop <key>`; the gates pass `--unique name --drop settlement`. A town's `settlement` names one station hall every seat must reach, which independent blocks (QS28g-1) cannot keep; the loader treats an absent settlement as optional. Also: the committed `docs/reference/schema/world.schema.json` has no `settlement` property although `worldpack/src/format.rs` carries a schemars type for it, so the tiler refuses `settlement` unless dropped (fail-closed, as R-g-4); flagged for the reference owner. |
| D-g-3 | bounded | World-level single references (none on the café once `settlement` is dropped) name block 1's copy; a world `decisions:` list is refused by name (it names seats). |
| D-g-4 | bounded | The fixture's `memory.default` is read from `mineworld decisions --json` through `ResolvedDecisions`; every seat entry carries the same choice and the harness gives it to every person, seats or not (§5.3's intent). |
| D-g-5 | bounded | Frames of sampled café seats also end at each day's first fact, so the continuity point follows that day's pass; S-5 assumes framing independence, which the 256-frame rebuild checks. |
| D-g-6 | bounded | `test_home_store.py`'s id-conversion scan failed after #361 (it does not list S28-f's `int(page_cache_kib)`, a configuration number). This was superseded by S28-d's fix (`{page_cache_kib:d}`, merged here), so the scan's set is back to as it was. |
| D-g-8 | material stop, **RESOLVED** 2026-10-20 | Ruled as recommended. #374 (`fix/bodies-reachable-capacity`, ARC-340) checks a place's capacity only against the people who can reach it. #377 (`fix/headless-seat-cap`, ARC-341) adds `mineworld run --stride`. Both are merged into this branch. The harness and the tiler's real-binary test pass `--pace 900` (run's default `PACE`) and a computed `--stride`: the smallest divisor of the pace that is at least the default 30 s and greater than the pack's seat count. That gives 30 for the café and 100 for the 92-seat town. Re-run results after the fix are in the Evidence section. Original record: | The real-binary cases FAIL (debug build of this head, 2026-10-19): `tile.py` itself works, but `mineworld run` refuses a tiled town for two reasons this design did not foresee. (1) `systems/bodies/src/genesis.rs` (`bodies-capacity`) requires every place's floor to hold the **whole** population: "station-tickets-01's floor has room for a person at 54 points of the 650 mm grid; a world of 24 people needs 93". Already 24 people fail, so 100 people cannot run. (2) `tools/cli/src/run.rs:100` caps a headless run at 29 seats (`RUN_STEP` 30 s, one consult per second): "bodies-yard-30 offers 30 seats; a headless run consults at most 29". The 100-person town has 92 seats. Fixing (1) needs `systems/` (I-g-6 forbids it); fixing (2) needs `tools/cli` (outside scope). The smoke test (`test_scale_harness.py`, 24 people) fails for reason (1) too. Reported to the coordinator with options; the gates are wired but cannot pass until it is ruled. |
| D-g-9 | finding, **RESOLVED** by #377 (it regenerates `docs/reference`, `world.schema.json` gains `settlement`) | The committed `docs/reference/schema/world.schema.json` has no `settlement`, but `mineworld reference --out` from this build writes it (3 matches): the committed reference is stale. |
| D-g-7 | INCONCLUSIVE | C4 not run locally (task rule, saturated machine). `K_FILE = 3.95` is provisional (G-9's 3.13 × 1.25, rounded up to 0.05); the first nightly's `file_over_physical` recalibrates it, and the C4 stop rule (projection > 200 min) is judged from that night's walls. |
| D-g-10 | bounded (measurement defect, post-merge) | Milestone run 40403074977 (main @30021293, the smoke's first Linux run) failed S-4 with `peak RSS 3358437376 B > 276824064 B`; macOS passed. Cause: on Linux `ru_maxrss` survives `exec` (`exec_mmap` folds the old mm's high-water mark into the signal's `maxrss`), and `spawn` starts the worker by vfork + exec from the pytest process, so the worker read the pytest process's peak. A Linux probe (python:3.12-slim, parent touched 1 GiB, then spawned one worker) read worker `ru_maxrss` 1 092 427 776 B and `VmHWM` 18 845 696 B. Fix: on Linux `peak_rss_bytes` reads `/proc/self/status` `VmHWM` (stdlib, still no `psutil`; §4's tool row otherwise unchanged), and the pool runs `max_tasks_per_child=1` so a reused worker never reports an earlier group's peak (F-S28g-8's intent). The S-4 bound is unchanged; no regression in the memory code. |
