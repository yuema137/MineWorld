# PR ON-c1 — Setting far fields: a reviewed set a new world picks, and guide chapter 06 made playable

**Lifecycle:** `DESIGN FROZEN 2026-11-29 (operator approved in the primary session: every question answered as recommended)` (operator, 2026-11-29: "几个问题都按照你的推荐来就行了"). History: freeze-ready 2026-11-28 after the red team's FREEZE-AFTER-FIXES review,
`_reviews/design-on-c1.md`, F1–F9 applied; round 2, N1–N4 applied; re-review `_reviews/on-c1-b-rereview.md`, C1-A–C1-E applied. Implementation requires a fresh execution session.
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
   (`CLAUDE.md` §4 item 3: renderer concepts never enter simulation contracts). The world-local pack's `SETTING.md`
   records which setting it came from, for review (`pack.yaml` admits no extra key).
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
  placeholder `"{world}"`.
- `SETTING.md`:
  - the place;
  - the source of every value (the original world's file and its `datum_source`/`source` lines);
  - **the review record** it inherits (the RL-e0/RL-e0b verdicts for `social-cafe`, ARC-143 and its evidence for
    `lakeside`);
  - its open obligations (for `coast`: "approximate; replaced by RL-e (USGS 3DEP)");
  - what kind of world it suits;
  - its reach (`boundary.reach_m`, 2D and 3D), and, as a **stated, reviewed figure**, the extent of its source
    world (the farthest place of `social-cafe` or `lakeside` from that world's origin, measured once in the source
    world's reviewed stills and cited). It is guidance for authors, not a check (N1);
  - the source's slot texts (red team F2, F7).

A setting is **derived** from a reviewed far field. `coast` comes from `social-cafe`'s 2D and 3D files; `lake-hills`
from `lakeside`'s (default pack). Each one is regenerated by `scripts/far_field_variant.py --setting`, a new mode with
three steps:

1. it writes the placeholder scope;
2. it **turns every slot into `unplaced`**. The sources carry filled station and landmark slots tied to their own
   places (`social-cafe.yaml:116-123`, `lakeside.yaml:129-131`). Those slots are refused in a world whose `settlement:`
   is `kind: none`, and the 3D client keeps massing clear around them, which would leave a hole in the ring
   (`far_field_view.gd:711-714`; red team F2);
3. it appends the setting note to every `source` line.

So a change to the source world is a reviewed diff in the setting too. **Drift test:** a setting may differ from its
source only in {`scope.world`, the setting note, slots → `unplaced`}. Any other difference fails, naming the field.
The test also checks that each setting's 2D water sector overlaps its 3D water sector (F8). When RL-e replaces the
"approximate" values in the source, the drift test forces the setting to follow (F7).

### 4.2 Choosing a setting: `mineworld far-field`

```text
mineworld far-field <WORLD> --setting <SETTING> --into <DIR> [--force]
mineworld far-field --list
```

- Reads `<WORLD>/world.yaml` (a path or a name under the current folder) for its `id`. If the `id` differs from the
  folder's name, it warns and names both. The world key a client takes is the `id`, and `mineworld-2d` keys a
  world it hosts by the folder name (§2.2; red team F9).
- **Output contract (red team F1):** `<DIR>/2D` and `<DIR>/3D` are each a **minimal valid Presentation Pack**, which
  `mineworld packs validate` accepts as it is today (`manifest.rs:31-51, 222-226`; `packs.rs:285-316`). Each holds:
  - `pack.yaml`: `id: <id>-far-field-2d|3d`, `type: presentation-pack`, `version: 0.1.0`, `mineworld: "^0.1"`,
    `license: MIT` (the settings' own licence), `authors: [MineWorld contributors]`, since the content is
    MineWorld's. There is **no** extra key: `PackFile` denies unknown fields.
  - `manifest.yaml`: `id` and `dimension: [2d]` or `[3d]`.
  - `far_field/<id>.yaml`.
  - `SETTING.md`: a copy of the setting's, which records the setting for the reviewer.

  The far-field files carry `scope.world: <id>`, all slots `unplaced`, and every `source` string suffixed
  `; setting <s>, chosen for <id>`. `MODULE_SPEC` §6.1.1 states that `--far-field=<dir>` must name a directory that
  `packs validate` accepts for that dimension.
- Validates what it wrote with the same code as `packs validate` (style manifest, then `far_field::check_pack`) before
  reporting success.
- **Reach (red team F3, revised by N1):** the command does **not** compute where the world's places lie. Where
  places sit relative to one another is presentation: clients glue frames at passages (`ARC-45` point 1, `ARC-52`).
  The two dimensions also measure from different origins: 3D from the street centre, 2D from the hub's extent
  centre. A CLI copy of that layout rule would drift from the clients'.

  The command prints the setting's `reach_m` (2D and 3D) and the source-world extent `SETTING.md` states. It says
  the reach is not checked against the world. A layout-free check (a lower bound along passages, owned with the
  semantic layout) is filed as an issue for the far-field owner. Until it exists, the §4.5 stills ("no gap or wall at
  any extreme") are the evidence for a given world.
- Prints, with absolute paths:
  `wrote /abs/DIR/2D and /abs/DIR/3D: the <s> setting (<place>) around world key <id>; open the clients with --world-key=<id> --far-field=/abs/DIR/2D (2D) or /abs/DIR/3D (3D)`.
- **Refuses**, exit 2, naming the cause:
  - an unknown setting (it lists the known ones);
  - an unreadable world;
  - an existing target file without `--force`;
  - a world whose `settlement:` declares slots (`far_field_slots.rs`), because a setting has no slot layout for it:
    `"<id> declares far-field slots; a setting cannot fill them — write its far field by hand (MODULE_SPEC §6.1.1)"`.
- `--list` prints each setting, its place, reach and suitability (read from `SETTING.md`'s first line).

The guide's Corner Shop (two rooms) is far inside both settings' reach. A slot-declaring world is refused, as above.
That is a world whose settlement wants its own station or landmark in the far field, so a setting cannot serve it.

### 4.3 Clients and launchers

- **Shared loader** (`clients/shared/environment/far_field.gd`): no change. `load_for(dir, key, dim)` is called with
  the `--far-field` directory instead of the pack directory.
- **2D** (`app.gd:_load_far_field`): `var dir := options.get("far-field", pack_dir)`. A refusal names the file read, as
  today. `--far-field` together with `--presentation=none` is refused as contradictory.
- **3D** (`slice_main.gd:_load_far_field`): the same, `--far-field=<dir>`. `--slice-far-field-file=` keeps precedence
  for the probes (documented).
- **3D massing caps for a plain-drawn world: no change (red team F3, N2, re-review C1-B).** Plain drawing already
  passes one protected eye, `VP-plain-1`, at the origin at the camera's eye height of 1.66 m
  (`plain_depiction.gd:29-35, 57-60`; `camera_rig.gd:32`). It is set when the ring is built and never rebuilt, so N2's
  concern (eyes that grow as places are disclosed, `ARC-52`) is already met by existing code.

  An earlier revision added eyes at `reach_m` on eight bearings. That is withdrawn:
  - those eyes stand about 10 m from the ring's first boxes, so `_cap` would flatten or remove them
    (`far_field_view.gd:803-819`), the FF-RING failure recorded at `:826-829`;
  - they would also change `bodies-yard`, an existing plain-drawn world with a reviewed far field.

  C3 makes **no** change to the eyes. The residual risk, a roof hiding the silhouette when seen from a place far from
  the origin, is covered by still question 3 (§4.5).
- **Path resolution (red team F4):** `--far-field=` takes an absolute path or a path **relative to the caller's
  working directory**. The launchers resolve it to an absolute path *before* they change into the checkout, and pass
  the absolute path to Godot. A missing directory is refused before Godot starts:
  `mineworld-2d: --far-field: no directory <abs>`.
- **Launchers:** `mineworld-2d` and `mineworld-slice` pass `--far-field=` through. When `mineworld-2d` hosts a world it
  does not add one, because the author names it.
- **Specs:** `MODULE_SPEC.md` §6.1.1 gains "Settings" and "The `--far-field` source". `clients/2d/PRESENTATION.md` and
  `clients/3d-spike/PRESENTATION.md` list the flag.

### 4.4 Guide chapter 06 (fixes #585)

- New **Step 6.3 — Give your world a distant view** (both languages). The text explains why the clients need it ("a
  world is always drawn with a distant view; you choose which real place surrounds yours"). The executed block:

  ```console
  $ mineworld far-field corner-shop --setting coast --into corner-shop-look
  wrote [..]/corner-shop-look/2D and [..]/corner-shop-look/3D: the coast setting (San Diego Bay) around world key corner-shop; open the clients with --world-key=corner-shop --far-field=[..]/corner-shop-look/2D (2D) or [..]/corner-shop-look/3D (3D)
  ```

  It is followed by a `console` block `mineworld packs validate corner-shop-look/2D` with its expected lines (F1).
  Both run in the default guide test, so the command and the validator are pinned.
- **Step 6.4** (old 6.3), run in the second terminal **from the same worlds folder** (no `cd` into the checkout).
  This gives one copy-pasteable command with no placeholder except the invite the server printed (red team F4):

  ```sh
  "$HOME/MineWorld/mineworld-2d" --server 127.0.0.1:7878 --invite INVITE --seat ben --world-key=corner-shop --far-field=corner-shop-look/2D
  ```

  `--far-field` is relative to the folder you are in, and the launcher resolves it before it starts the client.
  `$HOME/MineWorld` is chapter 01's clone. 25g's substitute runs this block's text exactly, in chapter 06's snapshot
  folder, with `INVITE` replaced by the 6.2 server's invite. So the cold-start check runs the page's command.
- **3D paragraph:** replaces the stale sentence with the working command, from the same folder:
  `"$HOME/MineWorld/mineworld-slice" --server=127.0.0.1:7878 --invite=INVITE --world-key=corner-shop --far-field=corner-shop-look/3D`
  (places with no depiction are drawn plainly, `PRESENTATION.md` §6). It is `operator-only`, like 6.4.
- **Windows and the bundle (red team F5, F9):**
  - The page says both client launchers are bash scripts, so on Windows they need Git Bash, as `clients/2d/README.md`
    says. That route is not tested by this PR.
  - A reader of the downloaded bundle has the `mineworld far-field` command, but the bundle's launcher cannot pass
    the far field yet. The page says this waits for ON-c3 and names the issue.
- The guide's `expected_run.toml` gains the two new passing blocks. The operator-only list keeps 6.2 and 6.4 (new
  step name). The known-problem note #570 added is removed.
- **25g's substitute** for 06.3 reads `--world-key` and `--far-field` from the page's block instead of composing its
  own arguments, so the cold-start check runs the exact page command.

### 4.5 Visual review evidence (operator)

`VISUAL_FIDELITY.md` §§8, 10 and `ART_DIRECTION.md` (180–192, 775–786) bind. The acceptance stills are fixed here,
before anything is measured (red team F6). They are taken for each setting (`coast`, `lake-hills`) on the Corner Shop
with `--far-field`, and **the same shots of the source world** (`social-cafe`, `lakeside`):

- **Lighting (revised by N3):** use what exists, with no new flag.
  - 3D pairs: the slice's existing `--sun=fixed` (`mineworld-slice:57`, the ARC-13 golden hour), identical for
    source and candidate.
  - 2D pairs: the 2D client's default lighting.
  - A dusk pair is optional, and only when both worlds include the `calendar` pack. The Corner Shop does not, so it
    is not part of acceptance.
- **2D:** `mineworld-2d --drive=farfield --capture` at the four reachable extremes (the clear-colour rule,
  `clients/2d/PRESENTATION.md` §8).
- **3D (re-review C1-A).** `--farfield-shots` renders only a depiction's `farfield_shots` list
  (`slice_far_field_check.gd:111-117`), and the plain depiction declares none (`plain_depiction.gd:57-63`). So C3 adds
  a **world-independent shot set to the plain depiction**:
  - four views at the origin eye (`VP-plain-1`, 1.66 m), on bearings 0°, 90°, 180° and 270°;
  - one view from above the origin, which ART_DIRECTION requires ("from above as from the street").

  **Mechanism (R-c1):** C3 adds a `--farfield-shots=plain` mode to the slice's far-field probe
  (`slice_far_field_check.gd`). In that mode the probe ignores the depiction's `farfield_shots` list and renders this
  fixed five-shot list, whatever the world. The source worlds (`social-cafe`, `lakeside`) and the candidate (the
  Corner Shop with `--far-field`) are all shot with `--farfield-shots=plain`, never with their own depiction
  viewpoints, so each pair compares like with like. A C3 check runs both and asserts that the two shot lists the
  probe reports (name, position, direction) are **identical**. The ID render (`ARC-290`) comes from `--farfield` (the
  check's `_id_criteria`), for both sides.
- **Close-ups at native resolution:** a band end, the shoreline, and the massing ring at the bearing where the
  source's filled slot was. That is where an F2 hole would show.
- **A side-by-side sheet per pair** (candidate | source), posted on the progress page (section 新用户上手检验).

Questions to the operator, per setting:

1. Is this the reviewed `<place>` far field, drawn around a different world?
2. Is the massing ring continuous, with no hole at the old slot?
3. Does any roof hide the silhouette?
4. Is there no gap or wall at any extreme?

Judged before merge (Q-OC-6). No paid generation (USD 0, QON-7).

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

- [x] Implementation: the spec sections and the record. `docs/MODULE_SPEC.md` §6.1.1 gains "Settings
      (`DECISIONS.md` ARC-376)" and "The `--far-field` source"; `docs/decisions/ARC-376.md` (number: ARC-372…374
      are claimed by open PRs #565 and #582; first taken as 375, renumbered to 376 on 2026-11-30 because FE-d #620
      also claims ARC-375 — checked against main and every open PR's diff, 376–379 unclaimed); dated notes on `ARC-102` and `ARC-143`; `INDEX.md`
      regenerated.
- [x] Validation: `check_doc_headings.py` PASS (257 numbered sections across 357 documents, none duplicated);
      `check_decision_ids.py --write-index` PASS (270 decision ids, all distinct; index current).
- [x] Review: the spec and the record say "Nothing chooses for the author", "Neither a client nor the server
      ever picks a setting, and no simulation file names one", "The world names no setting"; the only
      selection is the author's command. No change to the far-field format or its codes (non-goal kept).

### C1 — The settings

**Goal:** `coast` and `lake-hills` exist, derived and cited. **Scope:**
- `presentation/settings/{coast,lake-hills}/{2d.yaml,3d.yaml,SETTING.md}`;
- `scripts/far_field_variant.py --setting` (placeholder scope);
- a Rust test that each setting equals its source world's file apart from scope and the setting note.

- [x] Implementation (commit `9eb92795`). `scripts/far_field_variant.py --setting=<s>` (`as_setting`: placeholder
      scope, slots `unplaced`, `; setting <s>` on every `source`/`datum_source`/`visibility_source`; degrees must
      be 0; output `2d.yaml`/`3d.yaml` by the file's sections). The four files were generated by it from the
      default pack's `social-cafe` and `lakeside` files; `SETTING.md` per setting (first line = the `--list`
      summary; place, sources, regeneration commands, review record, open obligations, reach and source-world
      extent, slot texts).
- [x] Validation: `cargo test -p mineworld-cli --test far_field_settings` **PASS** (4/4, local macOS, head
      `8bb5eb46`, log `_scratch/on-c1/logs/settings.log`): the drift test on both settings × both dimensions;
      the 2D/3D water overlap; each setting instantiated into a scratch pack passes `far_field::check_pack`
      (2D, 3D); a placeholder-scoped file is refused. Negative/mutation (built into
      `the_drift_check_names_every_other_difference`): datum, a silhouette height, a **filled slot**, the scope,
      a citation, the skyline seed, and a **drifted source** (`sky.visibility_m`) are each caught and named by
      field. clippy clean (CI `fast`, `46358326596`).
- [x] Review: every citation is the source's string plus the note (the drift test proves it byte-for-byte); no
      value is new; `coast/SETTING.md` cites RL-e0/RL-e0b and the "approximate; replaced by RL-e (USGS 3DEP)"
      obligation; `lake-hills/SETTING.md` cites ARC-143/S33-a and its two accepted limitations. The source-world
      extents are cited figures (RL-e0 audit A-3 ≈ 50 m; `tools/far-field/lakeside/SOURCE.md` farthest halt
      corner 45.0 m), guidance only (N1).

### C2 — `mineworld far-field`

**Goal:** the author's one command. **Scope:**
- `tools/cli/src/far_field_cmd.rs` (new; `main.rs` gains the subcommand);
- settings embedded with `include_str!`;
- `tools/cli/tests/far_field_cmd.rs`.

- [x] Implementation: §4.2 (commit `f549b074`; clippy fix `8bb5eb46`). `tools/cli/src/far_field_cmd.rs`
      (`SETTINGS` embedded with `include_str!`, `choose`, `list`, `REFUSED = 2`); `main.rs` `Subcommand::FarField`
      (refusals exit 2); `packs::presentation_pack` shared with `packs validate` (D-3); `MODULE_SPEC` §8.1 row;
      CI checkouts and `.dockerignore` carry `presentation/settings/` (D-5).
- [x] Validation: `cargo test -p mineworld-cli --test far_field_cmd` **PASS** (4/4, local macOS, `8bb5eb46`,
      `logs/command.log`), covering every line below; `--test packs` **PASS** (7/7: `packs validate` unchanged
      after the extraction).
- Validation (integration, real binary), as frozen:
  - `corner-shop --setting coast` writes both packs (`pack.yaml` with `authors`, `manifest.yaml`, `far_field/`,
    `SETTING.md`);
  - `mineworld packs validate` accepts each, as is (F1);
  - **world-aware:** on a scratch **copy** of the world, edited to `requires:` the generated 3D pack, which is placed
    in a pack root. `mineworld validate` passes, so there is no `FAR_FIELD_SLOT` for `settlement: kind: none` (F2).
    The repository's world files are untouched (AC-OC1-3; N4);
  - `scope.world` = `corner-shop`; sources carry the note; slots are `unplaced`;
  - the printed paths are absolute; `--list` prints the reach and the source-world extent.
- [x] Validation, negative cases (`every_refusal_names_its_cause_and_exits_2`, all exit 2):
  - unknown setting (lists `coast, lake-hills`);
  - missing world;
  - existing file without `--force` (nothing replaced; `--force` replaces);
  - a world with slots (`market-town`, a town), refused by name;
  - the reach line is printed, with "not checked against the world" (N1) — in the positive test;
  - `id` ≠ folder name: refused by the loader, naming both (D-2, not a warning).
- [x] Review: every write is `<into>/{2D,3D}/…` built from `Path::join` of fixed names and the world's id (a
      loader-checked key); nothing is written before every target is checked for `--force`. Exit status: the
      design's "exit 2" is kept for every refusal (the CLI's other commands exit 1; clap's usage errors exit 2,
      and an unknown setting is a usage-class error). Recorded as the design's choice, not a new convention.

### C3 — Clients and launchers read `--far-field`

**Goal:** both clients draw a chosen far field around any world. **Scope:**
- `clients/2d/scripts/app.gd`, `clients/3d-spike/scripts/slice/slice_main.gd`;
- `mineworld-2d`, `mineworld-slice`;
- `tools/cli/tests/client_far_field.rs`: new ignored Godot cases. A Corner Shop hosted by the test with a generated
  pack passes the 2D clear-colour check and the 3D sector closure. Without `--far-field` it is still refused
  `FAR_FIELD_MISSING`.
- `clients/2d/PRESENTATION.md`, `clients/3d-spike/PRESENTATION.md`.

- [x] Implementation: §4.3 (commit `b8d6ec11`; `6d0ad596` renames the shot saver to `_save_shot`, because
      `SliceLandmarkCheck` extends the check and owns `_shot` — caught by CI's gdparse). `app.gd`
      `_load_far_field` / `_refuse_far_field`; `slice_main.gd` `_load_far_field` (`SlicePack.resolve`).
- [x] Implementation also covers the plain depiction's shot set (§4.5, C1-A; D-4) and the launchers' path
      resolution (F4: `resolve_dir` in both launchers, before any Godot run). No change to protected eyes (C1-B):
      `plain_depiction.gd`'s `viewpoints()` is untouched.
- [x] Validation:
  - Godot cases through `with-slot.sh`, local macOS, head `8bb5eb46`:
    `cargo test -p mineworld-cli --test client_far_field -- --ignored --test-threads=1` **PASS**, 12/12 in 471 s
    (`logs/godot.log`): the three new cases (`two_d_a_chosen_far_field_…` — 2D clear colour on the hosted Corner
    Shop with the coast, then `FAR_FIELD_MISSING` exit 3 without `--far-field`;
    `three_d_a_chosen_far_field_…` — `all farfield checks pass` at VP-plain-1 × 8, then `FAR_FIELD_MISSING`
    exit 3; `the_plain_shot_set_is_the_same_…` — five identical shot lines for Social Café and the candidate).
  - **CI's Godot jobs: NOT RUN.** Per-PR CI defers tests to the milestone (`changes` job: "mode=deferred …
    ARC-154"; the `farfield` job runs only in full mode). The Linux run of these cases happens at the next
    full/milestone run or nightly. Recorded as a remaining item, not a pass.
  - a relative `--far-field` from a folder outside the checkout resolves, a missing one is refused exit 2 before
    Godot runs: `the_launchers_resolve_a_relative_far_field_and_refuse_a_missing_one` **PASS** (stand-in Godot;
    `mineworld-slice` checked for the refusal only, because following it to Godot would stamp the 3D project's
    import as fresh).
  - default parity: the 9 existing `client_far_field` cases pass unchanged in the same run.
- [x] Review: `--far-field` is read only under `options.has("far-field")` (2D) or an argument with that prefix
      (3D); without it `source` is the pack exactly as before. `--presentation=none` + `--far-field` refuses with a
      named line and exit 3 in a harness. The plain set is a separate constant used only under
      `--slice-farfield-shots-set=plain`; no depiction's `farfield_shots` changed; `bodies-yard`'s far field and
      viewpoints are untouched.

### C4 — Guide chapter 06 (fixes #585)

**Goal:** a reader can play their own world in 2D (and is told how in 3D). **Scope:**
- `docs/guide/06-play-it.md` and its mirror (§4.4);
- `tools/cli/tests/guide/expected_run.toml`;
- 25g's substitute (`tools/cli/tests/guide/substitutes.rs`: arguments from the page);
- `docs/reference/cli.md` (generated) for the new command;
- `docs/onboarding/ONBOARDING.md` §5 (re-review C1-D): replace "copy `mineworld-greybox/3D` and pass
  `--presentation`" with `mineworld far-field <id> --setting <s> --into worlds/<id>-look`, then open the clients with
  `--world-key=<id> --far-field=worlds/<id>-look/2D` (or `/3D`). This matches ON-b's allowed write set and its A5b rule
  (`pr-01b-brief-harness.md` §3.1, §3.2).

- [x] Implementation (commits `61956982`, `743be6f6`, `748965e7`): the page and mirror; `expected_run.toml`
      (166) and `expected_cold_start.toml` ([a] 168, [b] 50); the substitute runs the page's 6.4 line (`bash -c`,
      `INVITE` replaced, `--drive=walk` appended, in `after-06-play-it`); `cli.md` regenerated; ONBOARDING §5;
      `ci_cold_start.py`'s not-covered names; chapter 14's anchor to 6.4 (page, mirror, the agent package's copy).
- **D-9 Step order (found by the guide test).** Previous assumption: the new executed step is 6.3, after the
  operator-only server (6.2). Audit: `GUIDE_FORMAT.md` §8.1 rule 3 (and rule 4) — a pending (operator-only) block
  makes every later executed block of its page pending; the first run reported 6.3's two blocks
  "waits for operator-only" (`logs/guide.log`, 168 passed, FAIL). Corrected: the distant view is **step 6.2**
  (executed, before hosting), the server **6.3**, the walk **6.4**. The blocks and commands are unchanged; the
  substitute reads the server from "Step 6.3". AC/design references to "6.3 substitute" mean the 2D join, now 6.4.
- [x] Validation:
  - the default guide test **PASS** on `748965e7` (local macOS, `logs/guide2.log`): 204 blocks, 170 passed,
    26 pending, 8 other-system, 42 checks; the two new 6.2 blocks run and pass; mirror parity and links are among
    the 42 checks; `--test reference` **PASS** (9/9).
  - one cold-start run (25g) on the final head: see §10.3 (dispatched once, layer a).
- [x] Review: the page's commands are what a person types, in order (validate → far-field → validate pack → server
      → 2D join from the same folder → 3D join). #585 is closed with the cold-start run's evidence when it passes
      (§10.3). Found while reviewing: chapter 14.9's mixed-play join has the same missing far field; out of this
      PR's frozen scope (chapter 06), filed as #621.

### C5 — Review evidence

- [ ] The §4.5 stills on the progress page, with the operator's answers to the four questions recorded here.
      Taken (local macOS, `748965e7`'s code, script `_scratch/on-c1/evidence.sh`, logs and raw shots under
      `_scratch/on-c1/stills/`): for each setting, the Corner Shop with `--far-field` beside its source world —
      3D `--farfield-shots=plain --sun=fixed` (five views + four ID frames each side; the five shot lines identical),
      2D `--drive=farfield --capture` at the four extremes (all four runs `all farfield2d checks pass`). 26
      side-by-side sheets posted to `~/mineworld-demos/progress/index.html` (section 需要你看的画面 · ON-c1),
      files `visual/evidence-20261129/on-c1/`. **Operator's ruling (Q-OC-6, 2026-11-29, relayed by the
      coordinator): "远景 可以缩"** — the far field drawn around the Corner Shop is accepted as the reviewed
      settings; F-OC1-1 is to be fixed by cutting the plain drawing's 400 m ground back to the setting's reach, so
      the bay and the lake show in 3D, accepting that Bodies Yard's picture changes. Done in a separate follow-up
      PR (not this one), so #619 merges on its own once its cold start passes.
      Deviation (bounded): close-ups are the 960×540 regression views themselves (the probe's fixed sec.7 save
      size), not separate native-resolution crops; the ring at the old slot bearing is the W view (coast, 270°)
      and the E view (lake-hills, 90°).
  - **Finding F-OC1-1 (for the operator).** Ridges and the massing ring match the source exactly. The water does
    not show in 3D: the plain depiction lays a 400 m square of ground at the datum (`plain_depiction.gd`
    `GROUND_SIZE`, existing code), which hides far-field water below the datum within and near 200 m — the bay
    (shore 1 km, 18 m down) shows only as a thin line, Lake Cuyamaca (shore 81 m, 1 m down) not at all. This is
    the plain depiction's existing behaviour (`bodies-yard` draws Social Café's bay the same way), not introduced
    here, and the frozen design keeps the plain depiction unchanged except for the shot set. Proposed fix, for the
    operator's decision (it changes `bodies-yard`'s picture): clip the plain ground to a disc of `reach_m`, as
    RL-e0 did for the street's near ground, in a follow-up PR.
- [ ] Platforms (F5):
  - macOS: the C3 Godot cases PASS locally (above). Linux: NOT RUN (CI defers; next full run). Windows: the
    Rust path's tests run in CI's Windows test job only at a full/milestone run (`test-windows` deferred per PR);
    NOT RUN.
  - macOS and Linux: the C3 Godot cases;
  - Windows: the Rust path only (`mineworld far-field`, `packs validate`, world-aware validate in CI's Windows test
    job).
  - The clients on Windows are not claimed: both launchers are bash, and the bundle launcher waits for ON-c3.

---

## 6. Acceptance

- **AC-OC1-1** The guide's Corner Shop opens in the 2D client (25g cold-start 06.3 substitute PASS on Linux and macOS,
  running the page's own 6.4 command) and in the 3D slice (C3 case, Linux and macOS), with the `coast` far field.
  #585 is closed with the run URL. On Windows, `mineworld far-field` and both validations pass (CI); the clients
  on Windows are not claimed (F5).
- **AC-OC1-2** Without `--far-field` the same world is still refused `FAR_FIELD_MISSING`, and with no key
  `FAR_FIELD_WORLD_UNKNOWN`: `ARC-102`'s refusal stays reachable.
- **AC-OC1-3** `world.yaml` and every simulation contract are unchanged (`git diff` of `worldpack/`, `contracts/`,
  `kernel/`, `server/` is empty).
- **AC-OC1-4** Each setting is derived from a reviewed far field and differs from it only in {scope, the setting
  note, slots → `unplaced`}, with a test that fails on any other drift. No new uncited value.
- **AC-OC1-5** The operator judged the §4.5 stills for both settings.
- **AC-OC1-6** The default guide test passes with ch. 06's new blocks; mirror parity holds.
- **AC-OC1-7** The generated packs pass `mineworld packs validate` unchanged, and `mineworld validate` passes on the
  world with the pack in a pack root (F1, F2).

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

## 8. Execution contract (proposed; each line confirmed at freeze)

```text
PROJECT / PR:              onboarding ON-c1 — setting far fields and guide ch. 06
PRIMARY DESIGN DOC:        .structured-coding/plans/onboarding/pr-01c-setting-far-fields.md
RELATED / BINDING DOCS:    step-01-brief-to-playable-world.md (QON-4, §9); docs/MODULE_SPEC.md §6.1.1; ARC-102,
                           ARC-143, ARC-290; ART_DIRECTION.md; VISUAL_FIDELITY.md; GUIDE_FORMAT.md; pr-25g-cold-start.md;
                           _reviews/design-on-c1.md (F1–F9, N1–N4) and _reviews/on-c1-b-rereview.md (C1-A–C1-E, R-c1, R-c2) applied
IMPLEMENTATION BASE:       origin/main at dispatch (#570 merged at af39d717)
APPROVED SCOPE:            C0–C5 of this design, as frozen
FROZEN INVARIANTS:         ARC-102 refusal reachable without --far-field; no setting in any simulation file; settings
                           differ from reviewed sources only in {scope, note, slots → unplaced}; generated packs pass
                           `packs validate` unchanged; no pack layering beyond --far-field; USD 0
AUTONOMOUS VALIDATION BUDGET: local tests and Godot through cast-slots/with-slot.sh, build caches deleted after each
                           cycle; CI's own jobs; one Godot scratch/nightly run; ONE 25g cold-start run on the final
                           head; no paid generation
ENDPOINT AUTHORITY:        commit, push, PR create/update, CI repair: proposed autonomous (source: the operator's
                           freeze, to be quoted) · merge: operator only, after the §4.5 stills are judged
POST-MERGE SYNC OWNER:     the coordinator (step-01 and the progress page); this PR's ledger by its implementer
```

## 9. Freeze questions (with recommendations; all pending operator)

**Ruled 2026-11-29 (operator, primary session):** every question below is answered as recommended.

| # | Question | Recommendation |
| --- | --- | --- |
| Q-OC-1 | **Pending operator.** Mechanism: an author picks a setting, a command writes the world's own far-field files, and the clients read them through an explicit `--far-field` (option D), rather than a fallback or a `setting:` line in `world.yaml`? | **Yes, D.** It keeps `ARC-102` and `ARC-143`, and simulation stays unaware. 建议：用 D——作者选，命令生成该世界自己的远景文件，客户端显式读取。 |
| Q-OC-2 | **Pending operator.** First set: `coast` and `lake-hills` now (both from reviewed, cited far fields), with `city`, `mountain-valley` and `plain` in ON-c2 derived from public data? | **Yes.** No invented content now. ON-c2 brings a derivation recipe per setting (USGS 3DEP / OSM heights), USD 0. 建议：先上两个已审过的，城市/山谷/平原放 ON-c2。 |
| Q-OC-3 | **Pending operator.** Corner Shop's setting in the guide: `coast`? | **`coast`.** The shop sits by San Diego Bay, like the sample café; it reads as a small seaside town. 建议：用海岸。 |
| Q-OC-4 | **Pending operator.** Command name `mineworld far-field <world> --setting <s> --into <dir>`? | **Yes.** It names what it writes; `mineworld create --presentation` (the step's wording) is kept for ON-c3's full world-local pack. 建议：用 `mineworld far-field`。 |
| Q-OC-5 | **Pending operator.** Embed the settings in the binary? | **Yes.** It works the same in the clone and the bundle; a release pins the reviewed set. 建议：嵌入二进制。 |
| Q-OC-6 | **Pending operator.** Should the review stills (§4.5) gate merge? | **Yes.** They are put on the progress page, and the operator judges both settings before merge. 建议：要，合并前看图。 |
| Q-OC-7 | **Pending operator.** Implementer. `CLAUDE.md` §3.4's ruling of 2026-11-27 binds: Claude subagents, preferring Opus 5.5, with a lighter model only for small, fully specified mechanical tasks. The memory "design on Opus, implement on Haiku" is consistent with it only for such tasks. | **Opus 5.5 for C2–C3** (CLI, two clients, the plain shot set). **Haiku only for C1 and C4**, which are mechanical (derivation script runs, the guide and mirror edits, expected-run lines), reviewed by Opus. 建议：C2–C3 用 Opus 5.5；C1、C4 机械部分可用 Haiku，由 Opus 复核。 |
| Q-OC-8 | **Pending operator.** The output is a minimal valid Presentation Pack (with `manifest.yaml` and `authors`, setting recorded in `SETTING.md`), not a new directory type (F1)? | **Yes.** `packs validate` accepts it as it is today, with no new validator. 建议：生成最小的合法 Presentation Pack。 |
| Q-OC-9 | **Pending operator.** Settings store every slot as `unplaced` (F2), the plain depiction keeps its one existing origin eye (no new eyes, C1-B) and gains a world-independent shot set (C1-A)? The reach is printed, not refused (N1)? | **Yes.** Unplaced slots avoid a hole pointing at a station that does not exist; the existing origin eye already caps the ring; new eyes would break FF-RING and change `bodies-yard`. 建议：两项都要。 |

## 10. Evidence ledger

### 10.1 Execution contract as confirmed (implementation session, 2026-11-29)

```text
PROJECT / PR:              onboarding ON-c1 — setting far fields and guide ch. 06
PRIMARY DESIGN DOC:        this file
IMPLEMENTATION BRANCH:     onboarding/pr-on-c1 (worktree /Users/yuema137/mineworld-worktrees/impl-on-c1)
IMPLEMENTATION BASE:       origin/main @ 1c7b6f40 (#614), which contains #570 (af39d717) and this design (#586)
APPROVED SCOPE:            C0–C5 as frozen
ENDPOINT AUTHORITY:        implementation, local validation, semantic commits, branch push, PR create/update,
                           CI repair: authorized (source: the operator's freeze, "几个问题都按照你的推荐来就行了",
                           2026-11-29, relayed by the coordinator's dispatch: "Push the branch and open a PR.
                           Don't merge it.") · merge: operator only, after the §4.5 stills are judged (Q-OC-6)
HEAVY JOBS:                cargo and Godot only through cast-slots/with-slot.sh; target/ deleted after
POST-MERGE SYNC OWNER:     the coordinator (step-01, progress page); this ledger by this implementer
```

### 10.2 Bounded deviations

- **D-1 Branch name.** The header's `Branch:` is the design-doc branch (`docs/pr-design-on-c-setting-far-fields`,
  merged as #586). Reusing a merged docs branch for a code PR would mislabel it, so the implementation branch is
  `onboarding/pr-on-c1`. No content consequence.
- **D-2 `id` ≠ folder name (F9).** Previous assumption: the command reads `world.yaml`'s `id` and warns when it
  differs from the folder. Audit: the World Pack loader already refuses that world
  (`worldpack/src/read.rs` `check_pack_id`, `PackError::PackIdIsNotItsDirectory`, naming both), and the command
  reads the world through the loader (`WorldPack::read_with`, so `--packs` and `requires:` work as in every other
  command). Consequence: such a world is refused (exit 2) with the loader's message, which names both, instead
  of warned; the F9 hazard (`mineworld-2d` keying a hosted world by its folder name) cannot arise, because a
  loadable world's id *is* its folder name. Test: `every_refusal_names_its_cause_and_exits_2` ("other-name").
- **D-3 One validator.** `packs validate`'s Presentation Pack branch was extracted into
  `packs::presentation_content` / `packs::presentation_pack` (`tools/cli/src/packs.rs`), and `mineworld far-field`
  calls the same function on each pack it writes, so "validates with the same code" holds literally. Behaviour of
  `packs validate` unchanged (its own test is untouched).
- **D-4 The plain shot set's home and its ID frames (C1-A, R-c1).** The world-independent set is the constant
  `SlicePlainDepiction.SHOT_SET` (`plain_depiction.gd`); the plain depiction's own `viewpoints()["farfield_shots"]`
  stays empty, so no depicted world and not `bodies-yard` changes. The probe flag is
  `--slice-farfield-shots-set=plain`, the launcher flag `./mineworld-slice --farfield-shots=plain`; output goes to
  `shots/<world>/farfield-plain/`. Audit: the plain depiction has no `judged` or `high` viewpoint, so `--farfield`'s
  `_id_criteria` renders no ID frame for a plain-drawn candidate. To give the review pair an ID render on both
  sides, the plain set also saves an ID-colour frame (`ARC-290`'s flat colours, the check's own `_id_state_on`) of
  each eye-level view, `<name>_id.jpg`. No criterion is added or changed.
- **D-5 CI checkouts and the image embed the settings.** The mac/windows parity jobs (`ci.yml`, `nightly.yml`)
  check out only part of `presentation/`, and `.dockerignore` excludes it; the binary now `include_str!`s
  `presentation/settings/`, so each gains `/presentation/settings/` (`!presentation/settings`). Without this those
  builds fail.
- **D-6 The 3D guide command names a seat.** The slice joins as `visitor` unless `--seat=` is given
  (`slice_link.gd` `seat_from_args`); Corner Shop has no `visitor`, so the page's 3D command carries `--seat=ben`.
- **D-7 C3 cases' file.** The new Godot cases are in `client_far_field.rs` as the design says, because CI's layers
  register that target by name (`ci_layer.py` `farfield`, `ci_godot.py`, `ci_changes.py`). The file grows from 627
  to 800 lines (existing debt above the 500-line trigger, now at the 800-line strong-warning line; a split into a
  second target would need new CI registrations in three scripts, so it is left as visible debt for the
  far-field owner). The 3D refusal and the 2D
  refusal are each one block inside the case that owns the positive path.
- **D-8 Follow-up issues filed** (design §4.2, §4.4): #617 (ON-c3: the bundle's launcher passes a chosen far
  field), #618 (a layout-free reach check, for the far-field owner), #621 (guide 14.9's join lacks a far field).

- **D-10 The walk scenario on a two-place world (found by the cold-start run).** Previous assumption: the 2D
  `--drive=walk` scenario fits the Corner Shop. Audit: cold-start run `46362068172`, Linux layer a, on `41dd1ad7`:
  the page's 6.4 command loaded the chosen far field (`[mineworld-2d] far field from …/after-06-play-it/
  corner-shop-look/2D (--far-field)`), joined as Ben and walked home → shop with every stride accepted, then failed
  `[FAIL] walk  the street discloses no other doorway`: `drive.gd` `_walk` assumes start → street → a third place
  (market-town). The substitute could never have reached this before, because #585 refused the world first.
  Corrected: `_walk` ends in the second place when the world's disclosed places are exactly two joined by one
  doorway (`_two_places`, `_walk_ends_in`: strides accepted, one place change, facing, gait, seated); any other
  street without a second doorway is still refused, and the three-place path is unchanged. Validation: the walk
  on the Corner Shop with the page's command, and market-town's `walks_from_the_apartments_into_the_cafe`,
  locally (below); the cold-start run is not repeated without the coordinator (the budget is one run).

- **D-12 Reach warning (red team #619 MEDIUM; operator ruling 2026-11-30, "都按推荐", relayed by the
  coordinator).** Q-OC-9 stands: the reach is printed, never refused. Added, as recommended: a **warning only**
  (exit status unchanged) when a place's own known points — its doorways (`here` of its passages, `there` of
  others' passages into it) and the people who start in it — span more than twice the smaller of the setting's
  2D and 3D reach. Half that span is a lower bound on the place's half-diagonal however the clients lay the world
  out, so a warning is never false; it is not a full extent check (#618 stays open for that).
  `far_field_cmd.rs` `reach_warnings`; `MODULE_SPEC` §6.1.1 item 2; test
  `a_place_wider_than_the_reach_is_warned_about_and_never_refused` (Corner Shop: no warning; Cai moved 300 m:
  warning naming `home`, exit 0, packs written). Also: main merged into this branch (`a842826c`), resolving
  `slice_far_field_check.gd` against #514's settled shots (the plain set is the view list of that flow).
  Reviewer mutation (the setting lookup `!=`): `far_field_cmd` 2 of 4 FAIL — killed; reverted.
- **D-11 `mineworld-2d` exited 1 after every join (pre-existing, found by D-10's local re-run).** With the
  two-place walk, the Corner Shop drive printed `drive complete: PASS` but the launcher exited 1. Audit: its
  `cleanup` EXIT trap ends with `[ -n "$scratch" ] && rm …`; with no scratch (a join) the function returns 1, and
  under `set -euo pipefail` a failing command inside the EXIT trap replaces the exit status (reproduced with a
  four-line probe script: `exit 0` → status 1). The cold-start substitute requires status 0, so 6.4 could never
  have passed through the launcher. Fix: `cleanup` uses `if` and returns 0. `mineworld-slice`'s trap is a
  different form and keeps the status (probed: 0). Pinned: `the_launchers_resolve_…` now asserts the
  launcher exits 0 after a stand-in Godot that exits 0.

### 10.3 Validation record

| What | Head | Result | Evidence |
| --- | --- | --- | --- |
| `check_doc_headings.py`, `check_decision_ids.py --write-index` | `3d4ab1f9` | PASS | C0 |
| `cargo build -p mineworld-cli` (local, slot) | `8bb5eb46` | PASS, no warnings | `_scratch/on-c1/logs/build.log` |
| `--test far_field_settings` | `8bb5eb46` | PASS 4/4 | `logs/settings.log` |
| `--test far_field_cmd` | `8bb5eb46` | PASS 4/4 | `logs/command.log` |
| `--test packs` | `8bb5eb46` | PASS 7/7 | `logs/packs.log` |
| `--test guide` (first) | `8bb5eb46` | FAIL → D-9 | `logs/guide.log` |
| `--test guide` (after D-9) | `748965e7` | PASS 56/56, 170 blocks passed | `logs/guide2.log` |
| `--test reference` | `748965e7` | PASS 9/9 | `logs/reference2.log` |
| `--test client_far_field -- --ignored` (Godot, macOS) | `8bb5eb46` | PASS 12/12 | `logs/godot.log` |
| Review stills (Godot, macOS) | `748965e7` code | taken; operator judgement pending | `_scratch/on-c1/stills/` |
| CI `fast` (fmt, clippy all targets, gdparse, self-tests) | `8bb5eb46` | PASS (run `46358326596`) | remote |
| CI tests, `farfield` | — | NOT RUN: deferred to milestone by `changes` (ARC-154) | remote |
| 25g cold-start, layer a (run `46362068172`) | `41dd1ad7` | guide phase PASS on Linux, macOS **and Windows** (the 6.2 far-field and pack-validate blocks ran and passed on all three: the Windows Rust path of F5); substitute 06.4 FAIL on Linux and macOS (D-10; the far field itself loaded), NOT COVERED on Windows (bash) | remote |
| Corner Shop walk through the launcher, the page's command from the guide folder (`_scratch/on-c1/walk3.sh`) | `41dd1ad7` + D-10/D-11 (= `0fb48777`) | PASS: `drive complete: PASS`, launcher exit 0 | `logs/walk3-launcher.log` |
| market-town `walks_from_the_apartments_into_the_cafe` (three-place walk unchanged) | same tree | PASS | `logs/walk-market-town.log` |
| `--test far_field_cmd` (with the exit-status pin) | same tree | PASS 4/4 | `logs/walk3-command.log` |
| 25g cold-start, layer a (run `46370541319`, dispatched by the coordinator) | `c5b504e0` | **PASS** on Linux, macOS and Windows: guide phase PASS on all three; substitute 06.4 2D `--drive=walk` **PASS** on Linux (23.2 s) and macOS (31.9 s), the page's own command with the chosen far field; NOT COVERED on Windows (bash). AC-OC1-1 met; #585 closes with this PR | remote |

Local and remote results are separate; local runs were on macOS only. The later commits after `8bb5eb46` touch the
guide page, its tests, the reference page and docs; the Rust/Godot code paths validated at `8bb5eb46` are unchanged
apart from one clap doc string (`743be6f6`), re-validated by the `reference` test on `748965e7`.

Later commits on #619 after `c5b504e0` are text only: `03289568` renumbers the decision record ARC-375 → ARC-376 (FE-d #620 holds 375) in comments, docs, the clap help string and the generated `cli.md`; `214a45a6` and this one are ledger entries.

**Validation after D-12 and the main merge (local macOS, slot, `_scratch/on-c1/run3.sh`, head `05fe5920`):** `far_field_cmd` 5/5 (the reach-warning test included; its first run failed only because the scratch folder name holds the word "warning", fixed in `05fe5920`), `far_field_settings` 4/4, guide 56/56 (170 blocks), `client_far_field` 2D cases 2/2 (`two_d_a_chosen_far_field_…`, `two_d_clear_colour_is_never_visible`); on `a842826c`: the plain shot set and the Corner Shop 3D case 2/2 with #514's settled shots. Reviewer mutation (setting lookup `!=`): killed, 2 of 4 FAIL, reverted.
