# PR ON-c1 — Setting far fields: a reviewed set a new world picks, and guide chapter 06 made playable

**Lifecycle:** `DRAFT — FREEZE-READY` (2026-11-28). Not frozen; nothing here authorizes implementation.
**Parent:** [`step-01-brief-to-playable-world.md`](step-01-brief-to-playable-world.md) — QON-4, §9 row ON-c (this is
the first slice of ON-c; the rest of ON-c is listed in §2.3 as later PRs). **Issue:** #585 (guide ch. 06.3: the 2D
client refuses the Corner Shop). **Found by:** S25 PR 25g's cold-start check (#570, run `46127041129`, F-25g-8).
**Base:** `origin/main @ 7cd6c728`. **Branch:** `docs/pr-design-on-c-setting-far-fields`.
**Binding parents:** `CLAUDE.md` §§2, 4 (items 3, 7, 14, 16); `ARC-102` (a far field is required, typed and per world;
no pack-wide fallback); `ARC-143` (a far field is a real setting, derived reproducibly and cited, never invented
"design content"); `ARC-290` (depth order judged by an ID render); `docs/MODULE_SPEC.md` §6.1.1; `docs/ART_DIRECTION.md`
(each setting value cited; every direction closes on sky, terrain, water, massing); `docs/VISUAL_FIDELITY.md` §§8, 10
(evidence at the resolution of the claim; the review set); operator memory "always a far field" and "realistic
defaults".

---

## 0. The answer in brief

1. **What is missing.** A world the reader or an agent writes (the guide's Corner Shop, any brief's world) has no
   `far_field/<world-key>.yaml` in any Presentation Pack, so both clients refuse it by name, as `ARC-102` requires.
   The bundled packs carry far fields for the four bundled worlds only, and each is scoped to its world. Nothing lets
   an author give a new world one without hand-writing a 3D far field (8–11 KB of cited profiles).
2. **Setting far fields.** A small reviewed set of **settings**. Each one is a real place's far field, already cited
   and derived as `ARC-143` requires, held once as a *template* in both dimensions. A world author does not get a
   default. They **choose** a setting with one command, which writes the world's own far-field files:

   ```console
   $ mineworld far-field corner-shop --setting coast --into corner-shop-look
   ```

   The output is a world-local Presentation Pack (`corner-shop-look/2D`, `corner-shop-look/3D`) holding
   `far_field/corner-shop.yaml`. Its `scope.world` is the world's id, and every `source` line keeps the setting's
   citation, plus "chosen for corner-shop". `mineworld packs validate` checks it with the existing validator.
3. **No fallback (`ARC-102` kept).** A world without a chosen setting is refused exactly as today. The setting is
   written into a file the author owns and the reviewer can read. Neither the client nor the server ever picks one.
4. **Both clients read the chosen far field through one explicit flag, `--far-field=<pack-dir>`.** The far field
   comes from that pack instead of the presentation pack. Everything else (art, depictions, daylight) still comes from
   the presentation pack. The flag generalizes the 3D slice's existing `--slice-far-field-file=` override
   (`slice_main.gd:242-262`) and removes the 2D one-pack limit (`presentation.gd:30`) for far fields only: no general
   pack layering. The launchers pass it through.
5. **The world does not name its setting.** The setting is presentation. `world.yaml` (simulation) never mentions it
   (`CLAUDE.md` §4 item 3: renderer concepts never enter simulation contracts). The world-local pack's `pack.yaml`
   records which setting it came from, for review.
6. **First set:** `coast` (from the reviewed San Diego far field of `social-cafe`) and `lake-hills` (from Lakeside's
   USGS-derived far field, `tools/far-field/lakeside`). Both already exist, are reviewed, and are cited. `city`,
   `mountain-valley` and `plain` need new derivations from public data. They are a later PR (ON-c2) with the same
   recipe, so this PR invents nothing (Q-OC-2).
7. **Guide chapter 06** gains Step 6.3 "Give your world a distant view" (the command above, a `console` block that the
   guide test runs). Step 6.4 joins with `--world-key=corner-shop --far-field=corner-shop-look/2D`. The stale "3D
   client draws the café only" sentence is replaced by the real `mineworld-slice --server … --far-field=…` command
   (QON-4's F1). This fixes #585; 25g's cold-start check covers it.
8. **Review evidence the operator sees:** for each setting, the 2D far-field capture and the 3D `--farfield-shots`
   set (front, rear, two sides, and the ID render), taken on the Corner Shop through the new path. They are put on the
   progress page beside the source world's stills, so the reviewer judges "is this the coast we reviewed, drawn around a
   different world".

---

## 1. Requirement

- **Operator (QON-4, 2026-11-27):** keep `ARC-102`. A new world gets a world-local Presentation Pack carrying
  `far_field/<world-key>.yaml`, "seeded from a small reviewed set of setting archetypes (coast, city, mountain, plain
  …)", checked by `mineworld packs validate`. No generic fallback.
- **Coordinator dispatch (2026-11-28):** reusable setting-type far fields an author or agent picks. Keep `ARC-102`.
  Say how the world names its setting and how 2D and 3D both consume it. Cover the `ART_DIRECTION`/`VISUAL_FIDELITY`
  constraints, the review stills, and the fix for guide ch. 06 / #585.
- **"Realistic defaults" and `ARC-143`:** a far field shows a real, cited place. A reviewer must be able to tell a right
  ridge from a wrong one. So a setting is a real place's far field reused, not an invented generic horizon.

---

## 2. Audit (origin/main @ 7cd6c728)

### 2.1 Contract and validator

| Fact | Where |
| --- | --- |
| A far field is required per world in each dimension pack. A pack-wide fallback was rejected because it "makes refusal unreachable, draws the wrong place" | `docs/decisions/ARC-102.md:7` |
| Clients take `--world-key` "until the protocol carries a pack id (revisit with S21)" | `ARC-102.md:9` |
| Invented "design content" was replaced by a real setting derived from public data; an uncitable value says "approximate" and names who replaces it | `ARC-143.md:14-27` |
| Files are `far_field/<world-key>.yaml`. `scope.world` must equal the file's stem. 3D needs `datum_m`, `datum_source`, `sky`, `foreground`, `terrain_silhouettes`, `skyline`; 2D needs `surround`. Distances are measured from the origin | `docs/MODULE_SPEC.md:3144-3314` |
| Check order: MALFORMED/SLOT/SLOT_TOWN → SCOPE_MISMATCH → SECTION_MISSING → SECTION_FOREIGN → UNCITED → OUT_OF_RANGE → INSIDE_BOUNDARY → PROFILE → GAP | `packages/src/far_field.rs:11-14` |
| `check_scope` compares `scope.world` with the stem only. `check_citations` rejects only an empty source. `check_boundary` is internal to the file; nothing reads the world's places | `packages/src/far_field_check.rs:92-105, 171-206, 351-389` |
| The only world-aware far-field check: slots against `settlement:`, file looked up by the world's `id` | `worldpack/src/far_field_slots.rs:30-69`; `packages/src/resolve.rs:151` |
| One file serves one world. The practice for reuse is to copy: `scripts/far_field_variant.py` writes a scoped copy whose `datum_source` names the original; `market-town` and `bodies-yard` are such copies of `social-cafe` | `scripts/far_field_variant.py:13-18` |

### 2.2 Where far fields live and how clients load them

| Fact | Where |
| --- | --- |
| Default pack: `presentation/mineworld-default/{2D,3D}/far_field/` for bodies-yard, lakeside, market-town, social-cafe (2D 0.6–1 KB; 3D 8–11 KB). Greybox 3D: the same four (its `lakeside.yaml` is the old invented one) | tree |
| Citations: San Diego Bay / Bankers Hill / Mount Soledad, "approximate; replaced by RL-e (USGS 3DEP)" (three worlds); Lake Cuyamaca, USGS NHD/3DEP (lakeside), derived by `tools/far-field/lakeside/derive.py` | the files; `tools/far-field/lakeside/SOURCE.md` |
| Shared loader: an empty key → `FAR_FIELD_WORLD_UNKNOWN`; a missing file → `FAR_FIELD_MISSING`; `load_file(path, dims)` validates any path | `clients/shared/environment/far_field.gd:51-66` |
| 2D: `DEFAULT_PACK`, `--presentation`, `_load_far_field` refuses, and drive/capture exit 3; `load_pack` holds one directory (no layering) | `clients/2d/scripts/app.gd:56, 126, 240-262`; `clients/2d/scripts/presentation.gd:30` |
| 3D: one `--presentation`; `_load_far_field` uses the pack or `--slice-far-field-file=<path>` (an explicit override that already exists); the key comes from `--world-key` | `clients/3d-spike/scripts/pack/pack.gd:19-44`; `slice/slice_main.gd:242-262`; `registry.gd:47-52` |
| `mineworld-2d`: when it hosts, the key is the world folder's name; with `--server` no key is added; `--world-key` is passed through | `mineworld-2d:91, 157-233` |
| `mineworld-slice`: `--world=<pack>` only for `worlds/<pack>`; `--server … --world-key` joins any world | `mineworld-slice:89-91, 311-312, 367` |
| `mineworld packs validate`: style manifest → `far_field/` present → `far_field::check_pack` → shells, assets, depictions; licence from `pack.yaml` | `tools/cli/src/packs.rs:285-316` |
| Bundle: worlds social-cafe, market-town, bodies-yard; only the default 2D and 3D packs; the launcher never passes `--presentation`; `launch.toml`'s `world` is a folder under `runtime/worlds/` | `scripts/package.py:65-75, 609-614`; `tools/launch/LAUNCHER.md:130, 155-159` |
| Rendered checks: `client_far_field.rs` (3D sector closure, 2D clear colour for four hard-coded worlds, refusal by name, Rust/GDScript agreement); launch modes `mineworld-2d --drive=farfield --capture`, `mineworld-slice --farfield-shots` | `tools/cli/tests/client_far_field.rs:131-332` |
| Guide 06.3 runs `./mineworld-2d --server … --invite INVITE --seat ben`: no key, so the client refuses (cold-start run `46127041129`). With a key, `FAR_FIELD_MISSING`. `06-play-it.md:83-84` claims the 3D client draws the café only, which is stale (onboarding step §2) | `docs/guide/06-play-it.md:68-84` |
| No decision record discusses far-field archetypes or settings | `grep` |

### 2.3 What ON-c contains, and what this PR takes

The step's ON-c row (§9) lists: archetype far fields; a world-local Presentation Pack scaffold (greybox-seeded 3D
pack, a 2D pack); self-hosting a world outside `worlds/` (`mineworld-2d`/`mineworld-slice`); a per-world pack in the
bundle; the guide ch. 06 correction; evidence on three OS. **This PR (ON-c1)** takes: the settings, the scaffold for
the far field only, the clients' `--far-field` flag, the launchers' pass-through, and the ch. 06 correction. **Later:**
ON-c2 adds `city`, `mountain-valley` and `plain`, derived from public data. ON-c3 adds the bundle path
(`package.py`/`launch.toml`) and world-local depictions (greybox-seeded 3D, a 2D set). The self-hosting `--world=<dir>`
convenience of `mineworld-slice` is ON-c3 too.

---

## 3. Options compared

### 3.1 How a new world gets a far field

| Option | How | Verdict |
| --- | --- | --- |
| A. Pack-wide fallback | The pack's default far field is drawn for any unknown key | **Excluded** by `ARC-102` (refusal unreachable, wrong place drawn). |
| B. The world names a setting; the client resolves it | `world.yaml` gains `setting: coast`; clients load `settings/coast.yaml` | **Declined.** It puts a renderer concept into the simulation contract (`CLAUDE.md` §4 item 3). It is also a silent indirection: the drawn place is decided at run time, not written down for review. |
| C. Copy the default pack and add a file | The author copies `mineworld-default/2D` and `3D` (art and all) and adds `far_field/<key>.yaml` | **Declined.** It is a fork of the pack, which goes stale the next time the default pack changes; 3D is tens of MB. |
| **D. Instantiate a setting into a world-local far-field pack; clients take it explicitly** | `mineworld far-field <world> --setting <s> --into <dir>` writes the world's own scoped, cited files; clients get `--far-field=<dir>` | **Recommended.** It keeps `ARC-102`: per world, required, refused when absent. It keeps `ARC-143`: real, cited, reproducible. No simulation change. It follows the existing copy practice (`far_field_variant.py`) and the existing explicit override (`--slice-far-field-file=`). |

### 3.2 How clients take the world-local far field

| Option | Verdict |
| --- | --- |
| General pack layering (a list of packs, later wins) | **Declined:** a general mechanism with shadowing rules for art, depictions and daylight, for a need that is far fields only. That is a premature abstraction (`CLAUDE.md` §4 item 11). |
| **`--far-field=<pack-dir>`**: read `far_field/<key>.yaml` from this pack *instead of* the presentation pack's; refuse by the same codes | **Recommended.** It is one explicit source, with no merging and no shadowing. The 3D `--slice-far-field-file=` stays for its probes. |

### 3.3 Where the settings live

| Option | Verdict |
| --- | --- |
| A folder the CLI searches at run time (`presentation/settings/`) | **Declined:** the bundle and the clone lay folders out differently, so it would need a search path. |
| **Embedded in the `mineworld` binary** (`include_str!` from `presentation/settings/<s>/{2d,3d}.yaml`) | **Recommended.** It is a few KB, behaves the same in the clone and the bundle, and a release pins the reviewed set. The files stay in the repository, under review, with their sources. |

### 3.4 Reuse check (`REUSE_POLICY.md`)

No external library is involved. The data is existing reviewed far fields, and the code reuses
`mineworld_packages::far_field` (validation), the shared GDScript loader, and the copy semantics of
`scripts/far_field_variant.py` (ported to Rust for a reader-facing command, because a reader of the bundle has no
Python). No decision record is needed for a dependency. One ARC record is needed for the setting mechanism (§5 C0).

---

## 4. Design

### 4.1 A setting

`presentation/settings/<setting>/` holds:

- `2d.yaml` and `3d.yaml`: far-field files in the `MODULE_SPEC` §6.1.1 format, with `scope.world` set to the
  placeholder `"{world}"`;
- `SETTING.md`: the place, the source of every value (the original world's file and its `datum_source`/`source` lines),
  what kind of world it suits, and its reach (`boundary.reach_m`).

A setting is **derived** from a reviewed far field. `coast` = `social-cafe`'s 2D and 3D files; `lake-hills` =
`lakeside`'s (default pack). Each one is regenerated by `scripts/far_field_variant.py --setting` (a new mode that
writes the placeholder scope), so a change to the source world is a reviewed diff in the setting too. A test fails if
the setting differs from its source apart from the scope and the "setting" note.

### 4.2 Choosing a setting: `mineworld far-field`

```text
mineworld far-field <WORLD> --setting <SETTING> --into <DIR> [--force]
mineworld far-field --list
```

- Reads `<WORLD>/world.yaml` (a path or a name under the current folder) for its `id`.
- Writes `<DIR>/2D/{pack.yaml, far_field/<id>.yaml}` and `<DIR>/3D/{pack.yaml, far_field/<id>.yaml}`.
  - `pack.yaml` follows the existing form: id `<id>-far-field-2d|3d`, `type: presentation-pack`, `version 0.1.0`,
    `mineworld "^0.1"`, `license: MIT` (the settings' own licence), `setting: <s>`.
  - The far-field files carry `scope.world: <id>`, and every `source` string gets the suffix
    `; setting <s>, chosen for <id>`.
- Validates what it wrote with `mineworld_packages::far_field::check_pack` before reporting success.
- Prints:
  `wrote <DIR>/2D and <DIR>/3D: the <s> setting (<place>) around <id>; open the clients with --far-field=<DIR>/2D (2D) or <DIR>/3D (3D)`.
- **Refuses**, exit 2, naming the cause:
  - an unknown setting (it lists the known ones);
  - an unreadable world;
  - an existing target file without `--force`;
  - a world whose `settlement:` declares slots (`far_field_slots.rs`), because a setting has no slot layout for it:
    `"<id> declares far-field slots; a setting cannot fill them — write its far field by hand (MODULE_SPEC §6.1.1)"`.
- `--list` prints each setting, its place, reach and suitability (read from `SETTING.md`'s first line).

**Reach.** Nothing in the code base checks `boundary.reach_m` against the world's extent (§2.1; existing debt, not
introduced here). The command prints the setting's reach. `SETTING.md` states the world size it suits. The guide's
Corner Shop (two rooms) is far inside both settings' reach.

### 4.3 Clients and launchers

- **Shared loader** (`clients/shared/environment/far_field.gd`): no change. `load_for(dir, key, dim)` is called with
  the `--far-field` directory instead of the pack directory.
- **2D** (`app.gd:_load_far_field`): `var dir := options.get("far-field", pack_dir)`. A refusal names the file read, as
  today. `--far-field` together with `--presentation=none` is refused as contradictory.
- **3D** (`slice_main.gd:_load_far_field`): the same, `--far-field=<dir>`. `--slice-far-field-file=` keeps precedence
  for the probes (documented).
- **Launchers:** `mineworld-2d` and `mineworld-slice` pass `--far-field=` through. When `mineworld-2d` hosts a world it
  does not add one, because the author names it.
- **Specs:** `MODULE_SPEC.md` §6.1.1 gains "Settings" and "The `--far-field` source". `clients/2d/PRESENTATION.md` and
  `clients/3d-spike/PRESENTATION.md` list the flag.

### 4.4 Guide chapter 06 (fixes #585)

- New **Step 6.3 — Give your world a distant view** (both languages). The text explains why the clients need it ("a
  world is always drawn with a distant view; you choose which real place surrounds yours"). The executed block:

  ```console
  $ mineworld far-field corner-shop --setting coast --into corner-shop-look
  wrote corner-shop-look/2D and corner-shop-look/3D: the coast setting (San Diego Bay) around corner-shop; open the clients with --far-field=corner-shop-look/2D (2D) or corner-shop-look/3D (3D)
  ```

  It is followed by a `console` block `mineworld packs validate corner-shop-look/2D` with its expected lines. Both run
  in the default guide test, so the command and the validator are pinned.
- **Step 6.4** (old 6.3):
  `./mineworld-2d --server 127.0.0.1:7878 --invite INVITE --seat ben --world-key=corner-shop --far-field=$HOME/<worlds folder>/corner-shop-look/2D`.
  The page says to use the folder from Step 6.3.
- **3D paragraph:** replaces the stale sentence with the working command:
  `./mineworld-slice --server=127.0.0.1:7878 --invite=INVITE --world-key=corner-shop --far-field=…/corner-shop-look/3D`
  (places with no depiction are drawn plainly, `PRESENTATION.md` §6). It is `operator-only`, like 6.4.
- The guide's `expected_run.toml` gains the two new passing blocks. The operator-only list keeps 6.2 and 6.4 (new
  step name). The known-problem note #570 added is removed.
- **25g's substitute** for 06.3 reads `--world-key` and `--far-field` from the page's block instead of composing its
  own arguments, so the cold-start check runs the exact page command.

### 4.5 Visual review evidence (operator)

`VISUAL_FIDELITY.md` §§8, 10 and `ART_DIRECTION.md` §§186-188, 779-783 bind. For each setting (`coast`, `lake-hills`),
on the Corner Shop with `--far-field`:

- 2D: `mineworld-2d --drive=farfield --capture` stills at the four reachable extremes (the 2D clear-colour rule,
  `clients/2d/PRESENTATION.md` §8);
- 3D: `mineworld-slice --farfield-shots` front, rear, two sides, plus the ID render (`ARC-290`);
- beside them, the same shots of the source world (`social-cafe`, `lakeside`).

They go on the progress page (section 新用户上手检验) with one question each: "Is this the reviewed `<place>` far field,
drawn around a different world, with no gap or wall?". Judged by the operator; no paid generation (USD 0, QON-7).

---

## 5. Commit plan

Each commit tracks implementation, deterministic validation and LLM review separately. Nothing is checked: this is a
draft.

### C0 — Specification and decision

**Goal:** the rules before the code. **Scope:**
- `docs/MODULE_SPEC.md` §6.1.1: Settings, and the `--far-field` source;
- `docs/decisions/ARC-NNN.md` (number assigned at freeze): options 3.1 A–D, 3.2, 3.3; why `ARC-102` and `ARC-143`
  hold;
- dated notes on `ARC-102` and `ARC-143` pointing to it;
- this ledger.

**Non-goals:** no change to the far-field format or its codes.

- [ ] Implementation: the spec sections and the record.
- [ ] Validation: `check_doc_headings.py`; `check_decision_ids.py --write-index`.
- [ ] Review: no sentence lets a client or server pick a setting; the world file never names one.

### C1 — The settings

**Goal:** `coast` and `lake-hills` exist, derived and cited. **Scope:**
- `presentation/settings/{coast,lake-hills}/{2d.yaml,3d.yaml,SETTING.md}`;
- `scripts/far_field_variant.py --setting` (placeholder scope);
- a Rust test that each setting equals its source world's file apart from scope and the setting note.

- [ ] Implementation.
- [ ] Validation: the derivation test; each setting instantiated into a scratch pack passes `far_field::check_pack`
      (both dimensions). Negative: a setting whose source drifted fails, naming the field.
- [ ] Review: every `source` string traces to `social-cafe`'s or `lakeside`'s; no new invented value.

### C2 — `mineworld far-field`

**Goal:** the author's one command. **Scope:**
- `tools/cli/src/far_field_cmd.rs` (new; `main.rs` gains the subcommand);
- settings embedded with `include_str!`;
- `tools/cli/tests/far_field_cmd.rs`.

- [ ] Implementation: §4.2.
- [ ] Validation (integration, real binary):
  - `corner-shop --setting coast` writes both packs;
  - `mineworld packs validate` accepts each;
  - `scope.world` = `corner-shop`; sources carry the note;
  - `--list` output.
- [ ] Validation, negative cases:
  - unknown setting;
  - missing world;
  - existing file without `--force`;
  - a world with slots, refused by name.
- [ ] Review: no path is written outside `--into`; exit codes match the CLI's convention.

### C3 — Clients and launchers read `--far-field`

**Goal:** both clients draw a chosen far field around any world. **Scope:**
- `clients/2d/scripts/app.gd`, `clients/3d-spike/scripts/slice/slice_main.gd`;
- `mineworld-2d`, `mineworld-slice`;
- `tools/cli/tests/client_far_field.rs`: new ignored Godot cases. A Corner Shop hosted by the test with a generated
  pack passes the 2D clear-colour check and the 3D sector closure. Without `--far-field` it is still refused
  `FAR_FIELD_MISSING`.
- `clients/2d/PRESENTATION.md`, `clients/3d-spike/PRESENTATION.md`.

- [ ] Implementation: §4.3.
- [ ] Validation: the Godot cases through `with-slot.sh` (local, macOS), and once on CI's Godot jobs (nightly group
      or a scratch push). Default parity: every existing `client_far_field.rs` case unchanged.
- [ ] Review: no code path reads `--far-field` when absent; `--presentation=none` with `--far-field` refused.

### C4 — Guide chapter 06 (fixes #585)

**Goal:** a reader can play their own world in 2D (and is told how in 3D). **Scope:**
- `docs/guide/06-play-it.md` and its mirror (§4.4);
- `tools/cli/tests/guide/expected_run.toml`;
- 25g's substitute (`tools/cli/tests/guide/substitutes.rs`: arguments from the page);
- `docs/reference/cli.md` (generated) for the new command.

- [ ] Implementation.
- [ ] Validation:
  - the default guide test, with the two new blocks passing;
  - mirror parity;
  - one cold-start run (25g) on the final head: 06.3's substitute `--drive=walk` PASS on Linux and macOS.
- [ ] Review: the page's commands are the ones a person types, in order; #585 closed by the run's evidence.

### C5 — Review evidence

- [ ] The §4.5 stills on the progress page, with the operator's verdict recorded here.
- [ ] macOS, Linux and Windows: the C3 Godot cases on each (Windows: 3D only; the 2D launcher is bash, as in
      ch. 06).

---

## 6. Acceptance

- **AC-OC1-1** The guide's Corner Shop opens in the 2D client (25g cold-start 06.3 substitute PASS on Linux and macOS)
  and in the 3D slice (C3 case), with the `coast` far field. #585 is closed with the run URL.
- **AC-OC1-2** Without `--far-field` the same world is still refused `FAR_FIELD_MISSING`, and with no key
  `FAR_FIELD_WORLD_UNKNOWN`: `ARC-102`'s refusal stays reachable.
- **AC-OC1-3** `world.yaml` and every simulation contract are unchanged (`git diff` of `worldpack/`, `contracts/`,
  `kernel/`, `server/` is empty).
- **AC-OC1-4** Each setting is byte-derived from a reviewed far field, with a test that fails on drift; no new uncited
  value.
- **AC-OC1-5** The operator judged the §4.5 stills for both settings.
- **AC-OC1-6** The default guide test passes with ch. 06's new blocks; mirror parity holds.

## 7. Test ownership

```text
UNIT/INTEGRATION (cargo, every CI leg): setting derivation; the far-field command against the real binary (writes,
  validates, refuses); the guide test running 6.3's two console blocks.
GODOT (ignored, nightly/scratch and local with-slot): 2D clear colour and 3D sector closure on a world with a chosen
  far field; refusal without it.
GATE (25g cold-start, one run): the page's 06.4 command, followed by a stranger, enters the world.
VISUAL (operator): the §4.5 stills.
STATIC: clippy, gdparse (fast), check_doc_headings, check_decision_ids.
```

## 8. Execution contract (unfilled)

```text
PROJECT / PR:              onboarding ON-c1 — setting far fields and guide ch. 06
PRIMARY DESIGN DOC:        .structured-coding/plans/onboarding/pr-01c-setting-far-fields.md
RELATED / BINDING DOCS:    step-01-brief-to-playable-world.md (QON-4, §9); docs/MODULE_SPEC.md §6.1.1; ARC-102,
                           ARC-143, ARC-290; ART_DIRECTION.md; VISUAL_FIDELITY.md; GUIDE_FORMAT.md; pr-25g-cold-start.md
IMPLEMENTATION BASE:       <unfilled: origin/main at dispatch, after #570 merges>
APPROVED SCOPE:            <unfilled>
FROZEN INVARIANTS:         <proposed: ARC-102 refusal reachable; no setting in any simulation file; settings derived
                           from reviewed far fields only; no pack layering beyond --far-field>
AUTONOMOUS VALIDATION BUDGET: <proposed: local Godot through with-slot.sh; one 25g cold-start run; CI's own jobs;
                           USD 0>
ENDPOINT AUTHORITY:        commit/push/PR: <unresolved> · merge: operator only
```

## 9. Freeze questions (with recommendations)

| # | Question | Recommendation |
| --- | --- | --- |
| Q-OC-1 | Mechanism: an author picks a setting, a command writes the world's own far-field files, and the clients read them through an explicit `--far-field` (option D), rather than a fallback or a `setting:` line in `world.yaml`? | **Yes, D.** It keeps `ARC-102` and `ARC-143`, and simulation stays unaware. 建议：用 D——作者选，命令生成该世界自己的远景文件，客户端显式读取。 |
| Q-OC-2 | First set: `coast` and `lake-hills` now (both from reviewed, cited far fields), with `city`, `mountain-valley` and `plain` in ON-c2 derived from public data? | **Yes.** No invented content now. ON-c2 brings a derivation recipe per setting (USGS 3DEP / OSM heights), USD 0. 建议：先上两个已审过的，城市/山谷/平原放 ON-c2。 |
| Q-OC-3 | Corner Shop's setting in the guide: `coast`? | **`coast`.** The shop sits by San Diego Bay, like the sample café; it reads as a small seaside town. 建议：用海岸。 |
| Q-OC-4 | Command name `mineworld far-field <world> --setting <s> --into <dir>`? | **Yes.** It names what it writes; `mineworld create --presentation` (the step's wording) is kept for ON-c3's full world-local pack. 建议：用 `mineworld far-field`。 |
| Q-OC-5 | Embed the settings in the binary? | **Yes.** It works the same in the clone and the bundle; a release pins the reviewed set. 建议：嵌入二进制。 |
| Q-OC-6 | Should the review stills (§4.5) gate merge? | **Yes.** They are put on the progress page, and the operator judges both settings before merge. 建议：要，合并前看图。 |
| Q-OC-7 | Implementer. | **Opus** for C0–C3 (two clients, a spec and a CLI); Haiku may take C4's mirror and expected-run edits under review. 建议：C0–C3 用 Opus。 |

## 10. Evidence ledger

Empty until implementation is authorized.
