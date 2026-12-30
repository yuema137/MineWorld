# Assets used by the 3D presentation spike

Every third-party file in this directory is **CC0 1.0** (public domain
dedication), from two libraries. Nothing here carries an attribution
requirement, a non-commercial clause, or a redistribution restriction.

Everything not listed as third-party is authored in-engine, from primitives,
in `scripts/`.

Re-fetch the third-party files with `tools/fetch_assets.sh` (idempotent).

---

## Third-party

### Poly Haven — https://polyhaven.com — CC0 1.0

Poly Haven states all its assets are CC0 and explicitly permits
redistribution. Verified against <https://polyhaven.com/license>.

**Textures** — `assets/textures/<slug>/`, 1k JPG, `diff` + `nor_gl` + `arm`:

| Slug | Used for |
| --- | --- |
| `concrete_pavement` | promenade and plaza pavers |
| `pavement_02` | shopfront sidewalk band |
| `cobblestone_floor_08` | side-street setts, shore trail |
| `asphalt_01` | roadway (material defined, currently unused) |
| `red_brick_03` | brick shopfronts (also retinted to a tan brick) |
| `beige_wall_001` | stucco / rendered walls |
| `stone_brick_wall_001` | plinths, kerbs, planter walls, quay, boulders |
| `weathered_brown_planks` | jetty, decking, bins, boat |
| `roof_slates_03` | roofs |
| `leafy_grass` | lawn and verges |

**Models** — `assets/models/<slug>/`, 1k glTF, loaded at runtime through
`GLTFDocument`:

| Slug | Used for |
| --- | --- |
| `painted_wooden_bench` | promenade and plaza benches |
| `outdoor_table_chair_set_01` | café pavement seating |
| `street_lamp_01` | promenade and side-street lamp posts |
| `street_lamp_02` | a wall lantern *(fetched, not placed: it stood on the pavement until S36)* |
| `potted_plant_02` | shopfront planting |
| `celandine_01` | *(fetched, not yet placed)* |
| `grass_medium_01` | *(fetched, not yet placed)* |

**HDRI** — `assets/hdri/qwantani_puresky_2k.hdr`. The one sky and the only
ambient/reflection source in the scene. It replaced
`kloofendal_48d_partly_cloudy_puresky`, which was a bright overcast sky: with it
every frame read grey and desaturated whatever the geometry did, and the plates
are warm, saturated and lit by a low sun. Changing the sky and dropping the sun
to 17 degrees was a larger step toward the reference look than any amount of
geometry would have been.

### Poly Haven, slice set (`VIS-3D-GODOT-2`) — CC0 1.0

Fetched by `tools/fetch_slice_assets.sh`, which names every file, and checked **one asset at a
time** by `tools/check_slice_provenance.py` and by eye. Checked 2026-09-30.

**The licence test (`DEP-8` as amended 2026-09-27) is whether we may relicense, not whether we
may redistribute.** CC0 1.0 is a waiver of all copyright and related rights to the extent the
law allows, with a fallback licence where it does not, so a CC0 file may be placed under MIT.
Poly Haven, at <https://polyhaven.com/license>, verbatim: *"Our assets are all licensed as CC0"*;
*"All assets (HDRIs, textures and 3D models) on this site are the original work of Poly Haven
staff, or artists who willingly and directly donate/sell their work to Poly Haven."*; *"You can
redistribute them, share them around, include them when sharing your own work, or even in a
product you sell."* Poly Haven's API terms (fetched from
`github.com/Poly-Haven/Public-API/blob/master/ToS.md`) state that the assets stay CC0 when
fetched through the API (*"CC0 assets carry no attribution requirement whatsoever, now or
ever"*) and ask API calls to carry an identifying User-Agent, which both tools send.

**What CC0 can and cannot cover.** A CC0 dedication waives the rights *its authors* held. It
cannot waive someone else's copyright reproduced inside the asset, such as a signed painting, a
banknote or a logo. That is not visible in the catalogue, so every model atlas was inspected as
pixels. Two failed, and are **excluded: not fetched, not on disk, not in this repository**:

| Slug | What the atlas contains | Why it fails |
| --- | --- | --- |
| `CashRegister_01` | a reproduction of a Bank of Canada $1 note (portrait, `CANADA` legend) in `CashRegister_01_diff_1k.jpg`; also `I ♥ LAS VEGAS` / `I ♥ QUEBEC` badges | banknote designs are the issuing bank's copyright; Poly Haven's authors (credited: Joe Seabuhr) could not dedicate it. The till in the café is authored in-engine instead (`cafe_interior.gd` `_till`) |
| `hanging_picture_frame_02` | a painting of a palace façade signed **"Celine F"** in `hanging_picture_frame_02_artwork_diff_1k.jpg` | the credited author is James Ray Cock; nothing establishes that the painter dedicated the painting to CC0. Removed from the café wall rather than replaced |

Atlases that contain imagery or lettering, inspected and **passed**:

| Slug | What was seen | Why it passes |
| --- | --- | --- |
| `fancy_picture_frame_01` | an unsigned Dutch-manner oil landscape (stepped-gable mill, bridge, riders) | an antique painting photographed by the credited authors (Rob Tuytel, Rico Cilliers); no signature, no modern artist named. **Residual:** the painting's date is not documented. Its style and craquelure point to pre-20th-century, and that is a judgement from the pixels, not a fact |
| `wine_bottles_01` | four labels: *Ftero Vinea*, *Clearwater Crystals*, *Intertwine* | invented brands. The Intertwine label's own copy names "the Haven Vineyards", which is Poly Haven's in-joke |
| `wall_clock` | dial numerals and a small `URBAN quartz` wordmark | numerals and a bare wordmark carry no copyright. A wordmark is a trademark question at most, and that does not bear on relicensing the file |
| `tea_set_01` | floral transfer decoration | generic period decoration on a scanned object, by the credited authors |

**Added 2026-10-06:** `cobblestone_floor_08` (Rob Tuytel), the grey setts of both pavements.
Already on disk for the promenade spike (`tools/fetch_assets.sh`); now also named in the slice
script so the slice's own check covers it. Its diffuse atlas was inspected at 1024 px: a
photograph of granite setts, soil joints and weeds, with no lettering, logo or artwork.

`check_slice_provenance.py` result for the set that remains: 13 textures and 33 models, each
found in Poly Haven's own catalogue as the asset type it is fetched as, each with credited
authors, every glTF dependency present locally, none external, nothing unreferenced, no
`asset.copyright` field in any glTF. **0 failed.**

**Textures** — `assets/textures/<slug>/`, 1k JPG, `diff` + `nor_gl` + `arm`:
`cobblestone_floor_08` · `rectangular_paving` · `concrete` · `worn_asphalt` · `sandstone_blocks_05` · `red_bricks_04` ·
`yellow_bricks` · `clay_roof_tiles_02` · `wood_floor_worn` · `brown_planks_09` ·
`wood_table_worn` · `long_white_tiles` · `painted_plaster_wall`. What each is for is in the
fetch script, beside the slug.

**Models** — `assets/models/<slug>/`, 1k glTF:
`wooden_bookshelf_worn` · `wooden_display_shelves_01` · `steel_frame_shelves_02` · `Shelf_01` ·
`round_wooden_table_02` · `dining_chair_02` · `painted_wooden_chair_01` · `bar_chair_round_01` ·
`wooden_crate_01` · `wicker_basket_01` · `hanging_industrial_lamp` · `modern_ceiling_lamp_01` ·
`industrial_pipe_lamp` · `croissant` · `carrot_cake` · `tea_set_01` · `wine_bottles_01` ·
`jug_01` · `wooden_bowl_01` · `food_apple_01` · `ceramic_vase_02` · `antique_ceramic_vase_01` ·
`brass_pot_01` · `pot_enamel_01` · `fancy_picture_frame_01` · `wall_clock` ·
`calathea_orbifolia_01` · `standing_chalkboard_01` · `planter_box_01` · `planter_pot_clay` ·
`shrub_02` · `shrub_03` · `water_manhole_cover` · `football`.

**`football`** (added 2026-10-19) — Poly Haven, CC0 1.0, author Amal Kumar (credited for all),
catalogue category Leisure/Sports/Balls; verified by `check_slice_provenance.py` like the rest.
It is the look of every ball a place discloses (`object_view.gd`, bound by the disclosed `ball`
shape, never by an item id): the file's inflated variant only, scaled to the disclosed radius.
The file also holds a deflated ball, which is not drawn. Its atlas, inspected as pixels, is a
worn, scuffed panel pattern with one patch carrying tiny, near-illegible "SIZE 4" style print and
a barcode on a single panel; no logo or artwork. Generic ball print is no copyright claim, and a
brand-like word, if any, is a trademark question at most (as for `wall_clock`).

**One derived file per card-foliage model.** `shrub_02` and `shrub_03` draw their leaves on
cards whose outline is an alpha cut, but Poly Haven's glTF ships the base colour as a JPG, which
has no alpha. The fetch script therefore also downloads that asset's published `Alpha` map and
composes it with the `Diffuse` PNG into `textures/<slug>_diff_alpha_1k.png`. It is the same
asset's own data, so it is equally CC0. `scripts/slice/dressing.gd` swaps it in at load.

**Recorded geometry corrections (S36).** `cast.py contact-items` (step-36 C-3 rest, C-4 part
overlap) found props whose files are slightly wrong: a chair whose feet sit 5.9 mm under the floor,
a bulb seated 4 mm into its socket, a bulb holder running through a glass cover. Both fetch scripts
end with `tools/fix_props.py`, which applies the corrections listed, each with its reason, in
`assets/models/prop_fixes.json` (move a node or one primitive; or `cut` away the part of one
primitive hidden inside another, with Blender through `tools/prop_cut.py`), and records the ids it
applied in the file's `extras.mineworld_prop_fixes`, so a re-run changes nothing. Re-fetching
therefore needs `blender` on PATH. The corrected files are committed. A correction moves or trims
the asset's own data, so the licence is unchanged.
`assets/models/contact.json` says, per prop, how it is mounted and why a remaining finding is by
design.

Also fetched, inspected and rejected **on appearance**, not on licence: `granite_tile_02`,
`white_plaster_rough_02`, `yellow_plaster_02` and `grey_cartago_02`. The reasons are in the
fetch script.

### Amazon Berkeley Objects — CC BY 4.0 — `assets/models/round_pedestal_table_01/`

The round table on one iron column (kinds `table.round` and `table`, #1217, `DEP-172`): model `B07QFB1TMP` of the Amazon
Berkeley Objects dataset, <https://amazon-berkeley-objects.s3.amazonaws.com/index.html>. The dataset's own licence file
(read 2026-12-29) is Creative Commons Attribution 4.0; its page asks that credit for the data, "including all images and 3D
models", be given to **Amazon.com**. Fetched and unpacked by `tools/fetch_glb_models.py` from `assets/models/glb_sources.json`,
which holds the file's address and SHA-256. Changed: the three 4k maps reduced to 1k and written as JPEG beside the model;
the geometry is as published. The base colour, inspected as pixels, is wood grain and grey iron, with no lettering, logo or
artwork. The credit and the changes travel with it in
[`LICENSES/AMAZON_BERKELEY_OBJECTS.txt`](../../presentation/mineworld-default/LICENSES/AMAZON_BERKELEY_OBJECTS.txt), in
`NOTICE` and in the model's `asset.copyright` field. MineWorld names Amazon.com as the author; it claims no endorsement, and
the seller's product and brand names are not used.

### CharMorph "Vitruvian" — CC0 — `assets/characters/vitruvian/`

The rigged human. Baked out of a [VitruvianGodot](https://github.com/ibrews/VitruvianGodot)
clone by `tools/character_bake.py`; the clone itself is **not** in this tree.

**Read [`docs/CHARACTER_ASSET_AUDIT.md`](../../docs/CHARACTER_ASSET_AUDIT.md) before
touching this.** Upstream ships six Mixamo-derived animations baked into the body GLB
and six Mixamo source FBX beside it. None of them are here: the bake drops the
animation array and the clone stays outside the repository. What is here is the
CharMorph character — mesh, skeleton and skin weights — which `config.yaml` in
CharMorph-Vitruvian declares `license: CC0`, credits Sean Buckley and Olaf
Delgado-Friedrichs for, and which derives from the CC0 *Antonia Polygon*. Two of the
textures beside it, `tee_bc.jpg` and `denim_bc.jpg`, are not CC0 but generated; see the
next section. The
`mixamorig:` bone names it carries are CharMorph's own "Mixamo (Game-Ready)"
compatibility preset, not Mixamo output; the audit shows the evidence.

The one gap, stated: the CharMorph-Vitruvian repositories carry no `LICENSE` file,
so CC0 rests on a machine-readable field in the shipped data plus a documented
relicensing permission plus a CC0 upstream.

### Generated garment source art — AI-generated (OpenAI `gpt-image-1`), owned — `tools/texture_art/`

The tee print's mountains and the denim albedo of the default character. Recorded 2026-10-08
from the repository: the files carry no embedded metadata (the script re-encodes the model's
PNG to JPEG), so the record below is the provenance.

| File | Origin |
| --- | --- |
| `tools/texture_art/tee_mountains.jpg` | `gpt-image-1` via the OpenAI Images API (`POST /v1/images/generations`, `size` 1024x1024, `n` 1), prompt `MOUNTAIN_PROMPT` in `tools/character_textures.py`; resized to 768 px, JPEG quality 92; accepted by a person (`ARC-9`). First committed in `78d5c86`, 2026-09-27; bytes unchanged since (blob `aff506a`) |
| `tools/texture_art/denim.jpg` | the same call with prompt `DENIM_PROMPT` in the same script; first committed in `78d5c86`, 2026-09-27; bytes unchanged since (blob `b0230d2`) |

The prompts are the constants in `character_textures.py`, identical in `78d5c86` and today;
`character_textures.py --generate` is the call that produced them. Without `--generate` the
committed art is reused and no model is called.

Derived, under `assets/characters/vitruvian/textures/`, by `character_textures.py`:

- `tee_bc.jpg` — a crop of the mountain range in `tee_mountains.jpg`, turned into an alpha mask
  in the print-ink colour and composited onto a noise-mottled cloth colour, with the slogan
  "Good Places / Brighter People" **drawn** from a system font, not generated.
- `denim_bc.jpg` — `denim.jpg` resized to 512 x 512, desaturated and levelled into the albedo
  band.

Terms: OpenAI Services Agreement §4.1 assigns Output to the customer, read first-hand 2026-10-08
— [`docs/DECISIONS.md`](../../docs/DECISIONS.md) `DEP-8`, "Generated images (OpenAI)". Owned
output, distributed under the repository's MIT licence; disclosed as AI-generated here.

### Meshy route D+ candidate — AI-generated, owned (paid Meshy plan) — `assets/characters/meshy_d/`

The default character's own body slot (`Human.Body.REFERENCE`; only the player uses it).
One Meshy image-to-3D generation from the canonical reference, decimated to 95,000
triangles, base colour re-baked, rigged on the CharMorph skeleton above so the same bone
map and clips apply. **A candidate, not an accepted asset** (`ARC-9`): it is under
review as `VIS-3D-GODOT-1`. Provenance is kept in the GLB itself
(`scenes[0].extras.mineworld_provenance`, `"ai_generated": true`) and must survive any
re-export. Licence and the AI-identifier record:
[`presentation/mineworld-default/LICENSES/MESHY_ROUTE_D_CHARACTER.txt`](../../presentation/mineworld-default/LICENSES/MESHY_ROUTE_D_CHARACTER.txt);
method: [`docs/references/CHARACTER_ROUTE_D_PLUS.md`](../../docs/references/CHARACTER_ROUTE_D_PLUS.md).
`meshy_d_base_color.png` is Godot's extraction of the GLB's embedded image; Godot does not
overwrite it on reimport, so replace it together with the GLB.

### Café-town and lakeside cast (S26) — AI-generated, owned (paid Meshy plan) — `assets/characters/cast/<id>/`

Twenty-one characters, one per named Person. Café town (`social-cafe`): `alice-moreau`, `bob-achterberg`,
`carol-mensah`, `dev-raman`, `erin-walsh`, `felix-okafor`, `grace-liu`, `hana-sato`, `ivan-petrov`,
`otto-brandt`, `wes-calloway` (his backpack is part of the body; no strap grip). Lakeside (`lakeside`):
`alba-ferreira`, `bruno-lindqvist`, `celia-okafor`, `dario-russo`, `elin-berg`, `finn-halvorsen`,
`greta-novak`, `hugo-marchetti`, `ines-duarte`, `nils-aaltonen`.
Each is `<id>.gltf` + `<id>.bin` + `<id>_base_color.png`: one Meshy image-to-3D generation (meshy-7.1)
from the Person's operator-picked reference portrait (OpenAI `gpt-image-2.5-sunburst`, casting
template v2, `presentation/mineworld-default/3D/characters/cast/PICKS.yaml`), put through
`tools/character_pipeline/` (scaled to the brief's stature, welded, decimated to 95,000 triangles, base
colour re-baked, fitted and weighted on the CharMorph 52-joint skeleton above), so the same bone map and
clips apply. One material, `MW_Cast`. Authored at true stature: drawn at instance scale 1. **Candidates,
not accepted assets** (`ARC-9`): their runtime review is step-26 §6.4's. Provenance is kept in each glTF
(`scenes[0].extras.mineworld_provenance`: generator, Meshy task, input and reference hashes, pipeline
version, `"ai_generated": true`) and must survive any re-export; terms as
[`presentation/mineworld-default/LICENSES/MESHY_ROUTE_D_CHARACTER.txt`](../../presentation/mineworld-default/LICENSES/MESHY_ROUTE_D_CHARACTER.txt)
(the same paid plan). The `.bin` and `.png` are stored with **Git LFS** (`DEP-141`); a checkout without
LFS has pointer files there and the client draws those Persons as the town figure. Each character's
manifest — scene, stature, material, surface, measured clip speeds — is
`presentation/mineworld-default/3D/characters/cast/<id>/character.yaml` (`ARC-93`; PR S26-c1). The
2D sprites rendered from these files are recorded in
[`presentation/mineworld-default/2D/art/PROVENANCE.md`](../../presentation/mineworld-default/2D/art/PROVENANCE.md).

### 100STYLE `Neutral` idle — CC BY 4.0 — `assets/characters/stand_lib.glb`

The standing loop every body plays (`Human` `Stand`, PR S26-c-pose, `DEP-146`): the `Neutral` style's idle take
(`Neutral_ID.bvh`) of the 100STYLE dataset by Ian Mason, Sebastian Starke and Taku Komura (2022),
<https://www.ianxmason.com/100style/>, licensed CC BY 4.0. Converted offline by
`tools/blender/clip_from_bvh.py` with `clips/stand_lib.json` (until 2026-11-28 `stand_from_bvh.py`, which it replaces and
rebuilds byte for byte; the standing part looped, the fourth chest joint folded away, renamed to the
bone map, the root's drift removed) and imported through `vitruvian_bonemap.tres` like every body. Attribution and
the list of changes travel with the clip in `LICENSE.100style.txt`. Credit: *The 100STYLE Dataset - Ian Mason.*

### CMU Graphics Lab Motion Capture Database — CMU's terms, not relicensed — `assets/characters/sit_*_lib.glb`

The clips for sitting down, sitting and getting up (`Human` `SitDown`, `SitIdle`, `StandUp`; PR S34-f, `DEP-166`).
- **Chair set** (`sit_chair_lib.glb` + `sit_chair_lib.json`): take 114_05 "Sitting in chair".
- **High-stool set** (`sit_stool_lib.glb` + `sit_stool_lib.json`): take 13_03 "sit on high stool, stand up".
- **Source and conversion.** Both come from the CMU Graphics Lab Motion Capture Database, <http://mocap.cs.cmu.edu>,
  as Bruce Hahne's 2010 BVH conversion. `tools/blender/clip_from_bvh.py` converts them offline with the frame ranges
  in `tools/blender/clips/`. It imports them through `vitruvian_bonemap.tres` like every body.
- **Terms.** The data may be used in products but not resold, even converted. So it is **not relicensed MIT** (`DEP-8`
  as amended 2026-11-28). CMU's terms, its acknowledgement, the takes with their SHA-256 and the changes travel with
  the clips in `LICENSE.cmu-mocap.txt`.
- **Acknowledgement:** *The data used in this project was obtained from mocap.cs.cmu.edu. The database was created
  with funding from NSF EIA-0196217.*

### Quaternius Universal Animation Library (Standard) — CC0 — `assets/characters/`

`quaternius_ual.glb`, trimmed by `tools/animation_trim.py` to the four clips used
(`Idle`, `Walk`, `Jog_Fwd`, `A_TPose`) with the mannequin removed. The pack's own
`License.txt` ships alongside as `LICENSE.quaternius-ual.txt`.

Two deliberate deviations from the sourcing advice:

- **1k tier, not 2k.** These are all small props. 1k across a 1.8 m bench is
  ~570 px/m, already past the ~512 px/m target for a walkable street, and it
  roughly halves the repository.
- **Every imported prop is retinted** (`Props.retint`). Poly Haven's street
  furniture comes from their `hidden_alley` collection and arrives grimy and
  back-alley grey. Albedo is multiplied toward the promenade palette and
  roughness clamped to 0.30–0.80. Taking material authority back from the asset
  author is what stops borrowed props announcing that they were borrowed.

---

## Authored in-engine

No open licence covers these at a semi-realistic fidelity, so they are built
from primitives in `scripts/`:

| Thing | Where |
| --- | --- |
| Walking controller and the three cameras | `scripts/player.gd`, `scripts/camera_rig.gd` |
| The player character | `scripts/player.gd` -- it *is* `scripts/npc.gd`'s mannequin, built by the same `NPC.make()` from the same primitives and the same clothing palette, with a fixed seed and its gait driven by the controller's measured ground speed instead of by a path. No second character, and no new third-party file. |
| Buildings, shopfronts, doors, windows, fascias, awnings | `scripts/town.gd` |
| Broadleaf trees and conifers (alpha-cut card canopies) | `scripts/props.gd` |
| Leaf / needle / flower / grass / treeline cut-out textures | `scripts/procgen.gd` |
| Planters, bollards, bins, sandwich boards, hanging signs, wayfinders, railings, parasols, bicycles | `scripts/props.gd` |
| Fountain, jetty, rowing boat, boulders | `scripts/town.gd`, `scripts/props.gd` |
| Mountain ridge line (noise heightfield), far shore | `scripts/town.gd` |
| NPCs and the dog | `scripts/npc.gd`, `scripts/town.gd` |
| Lake surface shader | `shaders/water.gdshader` |

---

## Considered and rejected

- **Quality Godot First Person Controller v2** (MIT,
  <https://github.com/ColormaticStudios/quality-godot-first-person-2>) — a
  legitimate option, but it targets Godot 4.2–4.3 and its defaults (head bob,
  FOV kick, jump, sprint) are tuned for an FPS. Getting it to a walking-sim
  feel on 4.7 is comparable work to the ~120 lines in `player.gd`, and those
  120 lines are tuned to the brief: real human speeds, no jump, minimal bob.
- **Poly Haven `tree_small_02` / `jacaranda_tree`** (CC0) — correct look, but
  95 MB and 200 MB of mesh respectively at the 1k tier. Unusable when the scene
  needs thirty trees.
- **Poly Haven `boulder_01`, `metal_trash_can`, `fire_hydrant`** (CC0) — fine
  assets, dropped purely on repository size; equivalents are built from
  primitives with the same stone and metal materials, which is also more
  coherent.
- **Mixamo** — excluded on licence. Their terms permit use inside a project but
  not redistribution of the character and animation files as content, which is
  exactly what committing an FBX to a public repository does. No Mixamo file is
  in this tree.
- **Synty, Unity/Unreal marketplace packs, CGTrader/TurboSquid "free",
  Renderpeople samples, SMPL/AMASS** — excluded on licence. (100STYLE was listed here too; its BVH is CC BY 4.0
  and the operator adopted it with attribution, `DEP-146`. SMPL-fitted copies of it inside AMASS-style
  redistributions stay excluded.)
- **A semi-realistic modular building kit** — does not exist under an open
  licence. Every CC0 kit is low-poly or PSX-era. Box geometry at correct
  proportions dressed in Poly Haven brick, stucco, painted wood and roofing is
  the intended path, not a fallback.
- ~~**Clothed, rigged, realistically-proportioned modern people** — likewise does
  not exist CC0.~~ **This was wrong, and it is the main correction this branch
  makes.** One does: the CharMorph "Vitruvian" character, listed above. The capsule
  mannequin that used to stand in for it is gone. `DEP-8` records the same gap and
  should be amended with it. **Mixamo, Synty, marketplace packs and the SMPL/AMASS
  family remain excluded on licence, and nothing from them is in this tree** — see
  the audit for how the Mixamo-derived parts of the upstream project were separated
  out.
