## DEP-96 — Lakeside's 2D sprites are generated with OpenAI `gpt-image-2.5-flare` through the existing pipeline

**Date** 2026-11-29 · **Status** accepted · **Approved by** the operator: Q-S33h-1's spending cap (2026-10-19, USD
8.00), raised on 2026-11-29 ("我给你100美元的budget，不需要限制在8美元": USD 100.00 in total for paid generation),
and the contact-sheet picks accepted on 2026-11-29 ("几个问题都按照你的推荐来就行了"), each relayed by the
primary session · **Relates to** `DEP-8` (generated art and its terms), `ARC-9` (a generated output is an asset
only when a person accepts it), `ARC-14` (the `town` 2D style) · **Design**
`.structured-coding/plans/mvp0/pr-s33h-2d-parity.md` §§5.1, 15, 16

**Problem.** Lakeside's 2D village drew its bakery, boathouse and cottages as the town's apartment block, its well
as a planter, and had no lime tree on the square (`asset_bindings.yaml`'s `facade:residential` and
`facade:unknown:n` fallbacks). Five sprites in the existing 2D style were needed: `sib_building_bakery`,
`sib_building_boathouse`, `sib_building_cottage_row`, `sib_prop_well`, `sib_tree_lime`.

**Choice.** The existing tool, unchanged: `tools/asset_generation` (`OpenAIImageProvider`, `/v1/images/edits`),
recipe `tools/asset_generation/recipes/lakeside_2d.yaml`, conditioned on the two `town` style references
(`presentation/mineworld-default/2D/references/01_town_square.png`, `02_cafe_street.png`).

| Fact | Value |
| --- | --- |
| Model | `gpt-image-2.5-flare`, the pipeline's default (`mineworld_gen/openai_images.py`); the API names no dated snapshot for it, so the sidecars record the model id and the run date |
| Parameters | 1024 × 1024, quality `high`, transparent background, PNG; seed not supported (recorded `null`) |
| Price, read at C0 (the day before the paid run) | 2026-11-28 at <https://developers.openai.com/api/docs/pricing>: text input $5.00, image input $8.00, image output $30.00 per 1M tokens (unchanged from the 2026-10-18 reading in the design's A-7) |
| Calls | 42 in all: 22 refused with an expired key (no image, no cost) and 20 produced on 2026-11-29 (four candidates per sprite, one round, no reroll) |
| Spend | **USD 1.54** (sum of the 20 sidecars' `cost_usd_estimate`: 1.5436), under every cap in force |
| Accepted | bakery `_1`, boathouse `_1`, cottage row `_3`, well `_2`, lime `_2`; their sidecars read `approval.status: approved`, `approved_by: operator`, `approved_date: 2026-11-29`. The other fifteen stay `candidate` and are not bound |
| Fitting | `mineworld_gen/fit.py` (crop at alpha 0.06, at most 64 px per metre) into `presentation/mineworld-default/2D/art/generated/`; design heights: bakery 9.0 m, boathouse 8.0, cottage row 5.0, well with its frame 2.0, lime 12.0 |

**Terms.** As `DEP-8`: under OpenAI's terms the customer owns the output, so the images may be committed to and
redistributed from the MIT-licensed repository; no model weights are redistributed. Provenance is one
`.provenance.yaml` sidecar per candidate under `presentation/mineworld-default/2D/candidates/lakeside/` and a row in
`presentation/mineworld-default/2D/art/PROVENANCE.md`.

**Alternatives.** A local model was not reconsidered: `tools/asset_generation/GENERATION.md` records why an API backend
is used (reference conditioning under a permissive licence). Hand-drawn or CC0 sprites in the `town` style do not
exist for these subjects; drawing them by hand would not match the generated set the 2D pack already uses.

**Keys.** The key was sourced from `~/.config/mineworld/secrets.env` inside the calling command only; it was never
read, printed, copied or committed.
