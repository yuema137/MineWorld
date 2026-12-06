# PR S33-h — Lakeside in 2D matches Lakeside in 3D: façades, place names, the lake, and one `SHOWN`

## DESIGN FROZEN — 2026-10-19 (operator approved in the primary session: every question answered with its recommendation; Q-S33h-1 OpenAI image cap US$8.00)

```text
Design revision:        revision 1 (2026-10-18), DRAFT
Author:                 S33 lane lead (Opus), worktree /Users/yuema137/mineworld-worktrees/design-s33de,
                        branch docs/pr-designs-s33d-j, planning base origin/main @ a1e05874
Approved by / evidence: the operator, 2026-10-19, in the primary session: every question answered with its recommendation; Q-S33h-1 OpenAI image cap US$8.00
                        answered by Q-S33h-1 below; the rest of the step is not re-asked
Implementation base:    origin/main at C0
Start condition:        S29-f merged (the halt and pier-pavilion bindings and the shared station words);
                        S33-a merged (the 2D far field); S33-c merged (the 3D `SHOWN` on Lakeside); Q-S33h-1
                        ruled with a dollar cap; this design frozen; the lane lead's dispatch. NONE holds at
                        2026-10-18
Execution contract:     §12
Implementer:            Haiku-class (the pipeline run, the bindings, the words); the operator's contact-sheet
                        gate decides which candidates are accepted
Lifecycle:              DESIGN FROZEN 2026-10-19; AMENDMENT 1 PROPOSED 2026-11-28 (§16); AMENDMENT 1 ACCEPTED
                        2026-11-29 with the operator's rulings of §16.1 — where §16 and §§1–14 differ, §16 governs
```

**Effort:** `mvp0`, release-blocking · **Step:** [`step-33-lakeside-3d.md`](step-33-lakeside-3d.md) §§1 (outcome
6), 2.2 (A-20), 2.3 (F-S33-7), 6, 9.3 (`SHOWN` parity), 11 (AC-S33-7), 12.1 (the S33-h row), 14 (Q-S33-7) ·
**Consumes:** S29-f (step-29 §11.1 row), [`pr-s33a-setting-far-field.md`](pr-s33a-setting-far-field.md) §5.5,
[`pr-s33c-world-seam.md`](pr-s33c-world-seam.md) (`SHOWN` on Lakeside), `tools/asset_generation/` (the 2D image
pipeline) · **Binding parents:** `CLAUDE.md` §§1.1 (two first-class clients), 4 (items 3, 15); operator memory "API
keys: call, never read".

**Decision ids.** `ARC-174` (§5.4: the `SHOWN` parity test is the contract between the two clients on every world,
not only Lakeside), written by C1. `DEP-96` (the image model and snapshot used for Lakeside's sprites, with the
price read on the run's date), written by C3. No other id.

**Money.** This PR calls the OpenAI Images API under Q-S33h-1's cap only. Keys are sourced, never read, printed,
copied or committed (`source ~/.config/mineworld/secrets.env`).

---

## 0. Binding inputs, exactly restated

- **Scope (step §12.1, S33-h row).** "façade and prop bindings (new `sib_*` by the existing pipeline, operator
  contact sheet); place-name keys in every locale; the 2D far field's lake; `SHOWN` parity test". Depends on S29-f,
  S33-a, S33-c, Q-S33-7 (images). Checkpoint: "`./mineworld-2d` on Lakeside: named places, bound façades, the halt
  and pavilion; parity test green". Adversarial: "the 2D far-field clear-colour check; a missing binding falls
  back, never crashes".
- **Step §6.** "Place names | the shared locale layer gains `place.bakery`, `place.boathouse`, `place.cottages`,
  `place.square`, `place.shore`, `place.pier`, `place.lane` in every shipped locale; `PLACE_NAME_KEYS` reads them."
  "Façades | `facade:bakery`, `facade:boathouse`, `facade:cottages`, `prop:well`, `prop:lime-tree` bindings to new
  `sib_*` images from the existing 2D pipeline (OpenAI image edits, 64 px per metre, provenance sidecars), with the
  operator's contact sheet."
- **Q-S33-7(b), ruled.** "the OpenAI cap for 2D façades is set at S33-h's freeze".

---

## 1. Goal

A player who opens Lakeside in the 2D client sees the same village the 3D client draws: a bakery that looks like a
bakery, a boatbuilder's shed, cottages round a yard, a well and a lime tree on the square, the halt and the pier
pavilion, doors labelled with the right names, and the lake to the south. A test proves the two clients show the
same places and doorways.

---

## 2. Scope

### 2.1 In scope

1. `tools/asset_generation/recipes/lakeside_2d.yaml` (new): five sprite briefs in the 2D style (§5.1).
2. `presentation/mineworld-default/2D/assets/`: the accepted `sib_building_bakery`, `sib_building_boathouse`,
   `sib_building_cottage_row`, `sib_prop_well`, `sib_tree_lime` images, each with its provenance sidecar.
3. `presentation/mineworld-default/2D/assets/asset_bindings.yaml`: `facade:bakery`, `facade:boathouse`,
   `facade:cottages`, `prop:well`, `prop:lime-tree`.
4. `clients/2d/scripts/scene/places.gd`: `PLACE_NAME_KEYS` gains `bakery`, `boathouse`, `cottages`, `square`,
   `shore`, `pier`.
5. `clients/shared/settings/locale/{messages.pot, en.po, zh_Hans.po}`: the six words.
6. The 2D client places the well and the lime tree from the square's disclosed solids (12d's `place-shape`, if 2D
   reads it) or from the façade binding's anchor; C0 decides from the audited 2D code.
7. `tools/cli/tests/shown_parity.rs` (new, `#[ignore]`, Godot): the `SHOWN` parity test (§5.4).
8. `scripts/ci_layer.py`: the parity test in nightly `clients`.
9. `clients/2d/shots/lakeside/` (the village, the square, the pier, the halt).
10. `docs/DECISIONS.md` (or `docs/decisions/`): `ARC-174`, `DEP-96`.

### 2.2 Not in scope

| Item | Where |
| --- | --- |
| The halt, kiosk, board, window and pier-pavilion sprites | S29-f |
| People's sprites | S26-e, S32-e |
| Seated drawing | S34-e |
| The 2D far field's data | S33-a (this PR re-runs the check) |

---

## 3. Audit (`origin/main @ a1e05874`)

### 3.1 Source anchors

| # | Fact | Where |
| --- | --- | --- |
| A-1 | `PLACE_NAME_KEYS` = cafe, park, store, apartments, workplace, street; "the keys are written out, not built, so the catalogue check (client_text, AC-SET-4) sees each one as used"; the door label names the first tag the wording names, else the display name, else "outside" | `clients/2d/scripts/scene/places.gd:78–90` |
| A-2 | Façade roles in the `town` set: `facade:apartments`, `facade:cafe`, `facade:residential` → `sib_building_apartment_block`, `facade:unknown:0/1` → townhouse / cottage | `presentation/mineworld-default/2D/assets/asset_bindings.yaml:73–80` |
| A-3 | Lakeside's tags: lane `street, public, outdoor`; cottages `cottages, residential`; boathouse `boathouse, residential`; bakery `bakery, indoor`; square `square, public, outdoor`; shore `shore, public, outdoor, water`; pier `pier, public, outdoor, water` | `worlds/lakeside/places/*.yaml` |
| A-4 | Locales shipped: `en.po`, `zh_Hans.po`, template `messages.pot`; `place.cafe` and `place.street` exist | `clients/shared/settings/locale/` |
| A-5 | The 2D `SHOWN` line: `print("SHOWN ", JSON.stringify({"place", "places", "doorways", …}))` | `clients/2d/scripts/harness/drive.gd:13, 468` |
| A-6 | The pipeline: `OpenAIImageProvider`, default model `gpt-image-2.5-flare`, recipe `2d_default.yaml` at 1024 × 1024, quality `high`; "about $0.077 per image" with two references, "each extra reference adds roughly $0.012"; the tooling only ever writes `candidate` | `tools/asset_generation/README.md:19–26, 118–121`; `mineworld_gen/openai_images.py:32–41` |
| A-7 | OpenAI's published price, read 2026-10-18: `gpt-image-2.5-flare` text input $5.00, image input $8.00, image output $30.00 per 1M tokens (batch: $2.50 / $4.00 / $15.00) — equal to the pipeline's table | <https://developers.openai.com/api/docs/pricing> |
| A-8 | The 2D far field loads per world (`app.gd:67–93`) | `clients/2d/scripts/app.gd` |

### 3.2 Findings

| ID | Finding | Resolution |
| --- | --- | --- |
| **F-S33h-1** | **`place.lane` would never be read.** The lane is tagged `street` (A-3), and the door label uses the first tag the wording names (A-1), so it reads "street" | The step's `place.lane` is dropped; the lane reads as the street it is. Naming it "the lane" would need a display name in world data (a world change, I-S33-1) — not proposed |
| **F-S33h-2** | **The boathouse would still draw as an apartment block** if `facade:residential` were looked up before `facade:boathouse` | C0 audits the role lookup's order; the binding of the most specific tag must win (the tag order the world lists: `boathouse` before `residential`, A-3). If the lookup does not follow tag order, C2 fixes the lookup, not the world |
| **F-S33h-3** | **The cost is small but real**: five sprites × up to four candidates × at most two rounds = 40 images; at three references ≈ $0.089 each (A-6) ≈ **$3.56** | Q-S33h-1: a cap of **$8.00** |

### 3.3 What does not exist

No Lakeside 2D sprite or binding, no Lakeside place-name word, no parity test between the clients.

---

## 4. Reuse

The existing pipeline, the 2D style references and the contact-sheet gate (`tools/asset_generation`); the 2D
far-field check (RL-e0); the two `SHOWN` lines. Nothing new is adopted.

---

## 5. Design

### 5.1 The sprites

| Role | Image | Brief (64 px per metre; the 2D style references) | Size source |
| --- | --- | --- | --- |
| `facade:bakery` | `sib_building_bakery` | a two-storey stone bakery, a shop window with bread, a chimney | S33-d §5.5: 6 m frontage |
| `facade:boathouse` | `sib_building_boathouse` | a timber boatbuilder's shed, wide double doors, rooms above | S33-d §5.5: 6 m, two storeys |
| `facade:cottages` | `sib_building_cottage_row` | a low wall and gate to a yard, cottages round it | S33-d §5.5: 6 m frontage |
| `prop:well` | `sib_prop_well` | a stone well drum with a timber winch frame | S33-b's well: 1.2 m, h 0.9 m |
| `prop:lime-tree` | `sib_tree_lime` | a mature lime (*Tilia*), round crown | S33-d §5.5: 12 m |

Each run writes `candidate` sidecars (model, snapshot, references, prompt, token counts, cost estimate). The
operator picks from a contact sheet; only accepted images are bound (the pipeline's rule).

### 5.2 Names

`place.bakery` "bakery" / "面包房"; `place.boathouse` "boathouse" / "船屋"; `place.cottages` "cottages" / "小屋";
`place.square` "square" / "广场"; `place.shore` "shore" / "湖岸"; `place.pier` "pier" / "码头". The Chinese words
are the mirror's; English is authoritative (`CLAUDE.md` §2.1 rule 5).

### 5.3 The lake

S33-a's 2D file puts the lake south. This PR runs RL-e0's 2D far-field check on Lakeside (zero clear-colour
pixels) and commits the shots.

### 5.4 The parity test (`ARC-174`)

`shown_parity.rs`: host `worlds/lakeside` once; run the 2D client's `--drive` and the 3D client's `--world=lakeside
--link` against it, each printing `SHOWN` at the same disclosed moments (spawn, after entering the bakery, on the
pier). Compare the **sets** of `places` and `doorways` (place keys from disclosure; doorway pairs), not positions
or pixels. Any difference fails, naming the client and the item. `ARC-174` makes this the standing contract
between the two clients for every world that both draw; Social Café gains its case in the same file.

---

## 6. Invariants this PR holds

| ID | Invariant | Checked by |
| --- | --- | --- |
| I-h-1 (I-S33-1) | No world, System or contract change | diff scan |
| I-h-2 | A missing binding falls back to `facade:unknown:n`, never crashes | M-h-2 |
| I-h-3 | Spend ≤ Q-S33h-1's cap; keys never read or printed | the sidecars' summed `cost_usd_estimate`; review |
| I-h-4 | Only operator-accepted images are bound | the sidecars' `approval.status` |

---

## 7. Test ownership

| Layer | Owns | Where |
| --- | --- | --- |
| Godot pair | the parity test | `shown_parity.rs` (`#[ignore]`), nightly `clients` on three OSes |
| 2D check | the far field's clear colour; the words' catalogue (`client_text`) | RL-e0's 2D check; the existing catalogue test |
| Pipeline | sidecars valid | `tools/asset_generation/tests` |

---

## 8. Acceptance criteria (fixed before measuring)

| ID | Criterion | Step ref |
| --- | --- | --- |
| AC-h-1 | `./mineworld-2d` on Lakeside: every door label names its place; the five façades and props bound | §12.1 checkpoint |
| AC-h-2 | The parity test passes on Lakeside and Social Café | AC-S33-7 |
| AC-h-3 | RL-e0's 2D far-field check on Lakeside: zero clear-colour pixels | §12.1 adversarial |
| AC-h-4 | M-h-1 (the 3D depiction's bakery entry removed) → the parity test fails naming `bakery` | AC-S33-7 |
| AC-h-5 | M-h-2 (`facade:bakery` binding deleted) → the bakery draws `facade:unknown:n`; no error | §12.1 adversarial |
| AC-h-6 | Total spend ≤ the cap, from the sidecars | Q-S33h-1 |

---

## 9. Commit plan

Procedure: [`pr-s33d-terrain-water-exterior.md`](pr-s33d-terrain-water-exterior.md) §9.0, from
`/Users/yuema137/mineworld-worktrees/impl-s33h`; image calls only through the pipeline with the sourced secrets.

- **C0 — Base, prerequisites, ledger.** S29-f, S33-a, S33-c merged; the façade lookup's order (F-S33h-2); the price
  re-read from OpenAI's page on the day. `docs(plan): S33-h — open the ledger at the base`.
- **C1 — `ARC-174`.** `docs: ARC-174 — the two clients show the same places and doorways (S33-h)`.
- **C2 — Names and the lookup.** §5.2; F-S33h-2's fix if needed; the catalogue test. `feat(2d): Lakeside's places
  are named (S33-h)`.
- **C3 — The sprites (spend).** The recipe; one round of four candidates per role; the contact sheet to the operator
  through the lane lead; a second round only for rejected roles; `DEP-96`. Stop when the cap would be exceeded.
  `feat(presentation): Lakeside's 2D façades and props, operator-accepted (S33-h)`.
- **C4 — Bindings and shots.** §2.1 items 3, 6, 9; AC-h-1, AC-h-3, AC-h-5. `feat(2d): Lakeside's village drawn by
  its own façades (S33-h)`.
- **C5 — The parity test.** §5.4; AC-h-2, AC-h-4. `test(clients): 2D and 3D show the same Lakeside (S33-h)`.
- **C6 — Close-out.** Push; PR; CI; repair; train-ready. `docs(plan): S33-h close-out`.

---

## 10. Requirements this PR places on other PRs

- **R-S29f-h-1 (on S29-f).** The halt sprite and the pier-pavilion prop are bound by tag (`station`, `landmark`),
  so Lakeside draws them without a Lakeside-specific binding.

## 11. Edits to parent documents (owner: the primary session)

| Document | Edit |
| --- | --- |
| `step-33-lakeside-3d.md` §6 | `place.lane` dropped (F-S33h-1); the cap as ruled |

---

## 12. Execution contract

```text
PROJECT / PR:            MineWorld mvp0, S33-h — Lakeside's 2D parity
PRIMARY DESIGN DOC:      .structured-coding/plans/mvp0/pr-s33h-2d-parity.md
WORKTREE / BRANCH:       /Users/yuema137/mineworld-worktrees/impl-s33h, mvp0/pr-s33h, one session
START CONDITION:         per the header (NONE met at 2026-10-18)
APPROVED SCOPE:          §2.1 items 1–10
SPEND:                   OpenAI Images only, ≤ Q-S33h-1's cap; keys sourced, never read
NEVER:                   as pr-s33d §12; reading, printing or copying a key; binding a candidate the operator
                         has not accepted; a world change
MATERIAL STOPS:          the cap reached before every role is accepted; a needed world change
ENDPOINT AUTHORITY:      implementation, commits, push, PR, CI repair: authorized once started;
                         merge: through a merge train under the charter
STOP CONDITION:          train-ready
```

---

## 13. Risks

| Id | Risk | Mitigation |
| --- | --- | --- |
| R-h-1 | The operator rejects every candidate twice | the cap stops spend; the role falls back (I-h-2) and the gap is reported |
| R-h-2 | The parity test is flaky on timing | it compares sets at disclosed moments, not frames |

---

## 14. Operator questions (each with a recommendation)

| Id | Question | Recommendation |
| --- | --- | --- |
| **Q-S33h-1 [operator — spend]** | Lakeside's 2D village needs five new sprites (bakery, boathouse, cottage row, well, lime tree). At OpenAI's price read on 2026-10-18 (`gpt-image-2.5-flare`: $30 per 1M output tokens, $8 per 1M image input), one high-quality 1024 px image with three references costs about $0.09. At most 40 images (four candidates, two rounds) ≈ $3.56. Approve a cap? | **Yes, $8.00**, about twice the estimate, under the standing "call, never read" rule; the run stops at the cap. *Chinese:* 湖边 2D 需要 5 张新图，估计约 3.6 美元，批准上限 8 美元吗？ |

### 14.1 Rulings

(none yet)

---

## 15. Ledger (live during implementation)

| Commit | SHA | Implementation | Validation | Review |
| --- | --- | --- | --- | --- |
| C0 base, audit, price | (ledger) `6ecc7627` | [x] | [x] price re-read 2026-11-28; F-S33h-2 resolved by audit | [x] |
| C1 `ARC-174` | `de027f31` | [x] | N/A (record) | [x] red team 2026-11-29: clears `shown_parity.rs`'s dangling citation |
| C2′ names (§16.3 item 1) | `ab34c89e` | [x] ten `zh_Hans` forms; I-h-1′ diff scan: only the ten `name:` blocks under `worlds/` | [x] `mineworld validate worlds/lakeside` PASS (release build); AC-h-1 en + zh_Hans from the 2D `SHOWN` `named` report (below); `client_2d_many` names test: see AC table | [x] self-review |
| C2′ `[world lakeside]` re-record | `b7b33594` | [x] queue cleared (FE-b #597 on main); recorded on the merge `053bf945` | [x] `ci_parity baseline check` of the record against the spliced section: PASS (6 keys); `ci_parity --self-test` PASS; the full file parses (4 worlds) | [x] self-review: only summaries and `sealed-300s` moved, facts and journal did not (genesis-only change, as expected) |
| C3 sprites (spend) | `634bc43c`, `60e51ca3`, `cd4a93de` | [x] 20 candidates, 5 picks accepted by the operator 2026-11-29 | [x] spend $1.54 from the sidecars (`cost_usd_estimate` sum 1.5436); I-h-4: only `approved` sidecars bound | [x] red team 2026-11-29 |
| C3 `DEP-96` | `d0fada28` | [x] | N/A (record) | [x] self-review |
| C4 bindings and shots | `60e51ca3`, shots in the close-out commit | [x] `clients/2d/shots/lakeside/village/` | [x] AC-h-1, AC-h-5 (below) | [x] |
| C5 parity | `237f7f22` | [x] | see AC table | [x] red team 2026-11-29 |
| C6 close-out | this commit | [x] merge `053bf945`, re-record `b7b33594`, ledger | [x] local (below); remote: recorded in the PR, separately | [ ] independent review of the refresh pending |

Spend: **$1.54** (S33-h) of the project-wide US$100.00 cap; the shared running total is in
`.structured-coding/plans/mvp0/spend-ledger.md` (moved there by the coordinator on 2026-11-29 from
`_planning/SPEND_LEDGER.md`, which §16.3 item 3 names and which now points to it). Mutations: M-h-1 (run, as ruled "5A"), M-h-2
(run, PASS). Findings: F-S33h-1…F-S33h-3.

**Execution, 2026-11-28/29 (worktree `impl-s33h`, branch `mvp0/pr-s33h`, base `origin/main @ 35111b0e`).**

- **Rulings.** "7A" (2026-11-28): the US$8.00 cap is reconfirmed. The coordinator scoped the work to sprites,
  bindings, the Lakeside parity case and `ARC-174`. Lakeside's Chinese place names stay with the operator (#596
  §16.3 item 1). **Superseded 2026-11-29** ("几个问题都按照你的推荐来就行了"): the names go into this PR, and the
  recommended sprite picks are accepted (#596 §16.1, accepted amendment).
- **C0 audit.**
  - Price re-read 2026-11-28 at <https://developers.openai.com/api/docs/pricing>: `gpt-image-2.5-flare` text
    input $5.00, image input $8.00, image output $30.00 per 1M tokens. These are unchanged from A-7.
  - F-S33h-2 resolved without code: `presentation.gd::best_key` picks the most specific key and, among equals,
    the first tag in the place's own order (`ARC-196`). The boathouse (`boathouse, residential`) therefore takes
    `facade:boathouse` once bound.
  - **Bounded correction:** the well is a world furnishing (`worlds/lakeside/places/square.yaml` `kind: well`), and
    the `people` set already binds `furnishing.well` (to `planter`). The well's role is therefore
    `furnishing.well` in the `town` set, not `prop:well`. The lime has no furnishing (only a trunk solid), so it
    is placed as dressing.
- **Budget ruling, 2026-11-29 (operator, relayed by the coordinator), quoted:** "我给你100美元的budget，不需要限制在8美元"
  ("I give you a US$100 budget; no need to stay within $8"). The cap is now **US$100.00 total** for generation,
  replacing Q-S33h-1's $8.00. Spend for quality where it helps, not for its own sake.
- **Spend ledger (per call; the next call is refused when the running total plus that round's worst case, 20 ×
  $0.10, would pass the cap: $8.00 until 2026-11-29, then $100.00).**

  | # | When | Call | Result | Cost | Running total |
  | --- | --- | --- | --- | --- | --- |
  | 1–20 | 2026-11-28 | `batch recipes/lakeside_2d.yaml`, round 1 (20 candidates) | all 401 `expired_secret_key`; nothing generated | $0.00 | $0.00 |
  | 21 | 2026-11-28 | `--only prop_lakeside_well_1` (diagnosis) | 401 `expired_secret_key` | $0.00 | $0.00 |
  | 22 | 2026-11-29 | `--only prop_lakeside_well_1` (re-probe) | 401 `expired_secret_key` | $0.00 | $0.00 |
  | 23–42 | 2026-11-29 | `batch recipes/lakeside_2d.yaml`, round 1, after the operator renewed the key (20 candidates, 1024², quality high, two style references) | 20 produced, 0 failed; sidecars `candidates/lakeside/*.provenance.yaml` | $1.54 (20 × ≈$0.077) | **$1.54** |

  Calls 1–22 failed with an expired key (no cost); the key was never read or printed, and error text was shown with
  any key pattern redacted. The operator renewed the key on 2026-11-29.
- **Round 1 picks (implementer, from `candidates/lakeside/contact_sheet.png`; accepted by the operator on
  2026-11-29, relayed by the coordinator, quoted: "几个问题都按照你的推荐来就行了" — every pending question as
  recommended, including "follow the recommended sprite pick for S33-h"; the five chosen sidecars now read
  `approval.status: approved`, `approved_by: operator`, `approved_date: '2026-11-29'`, commit `cd4a93de`):** bakery `_1` (shop window and awning), boathouse `_1`, cottage row `_3` (gate centred in the
  wall), well `_2`, lime `_2` (rounded crown). Every candidate was usable, so no reroll was needed. They were
  fitted by `mineworld_gen/fit.py` to `art/generated/sib_{building_bakery, building_boathouse, building_cottage_row,
  prop_well, tree_lime}.png` at 64 px per metre. Heights are design values, approximate: bakery 9.0 m, boathouse
  8.0, cottage row 5.0, well with its frame 2.0, lime 12.0. The bakery and the cottage row come out about 6 m wide,
  as S33-d §5.5 gives.
- **Bindings (C4):** the `town` set binds `facade:bakery`, `facade:boathouse`, `facade:cottages`,
  `furnishing.well` (the world furnishing; see the bounded correction above) and `prop:lime-tree`. The square is
  drawn outdoors (`renderer/godot.yaml` `outdoor.square`), with the lime as its dressing at the trunk's place
  (square frame (12 000, 9 000) mm from the opening at (6 000, 400): 6.0 m along, 8.6 m in). Before this, the
  square was drawn as a generic room (a wooden floor with interior fittings) and its well as a planter.
- **Stills (operator review):** `~/mineworld-demos/progress/visual/s33h-lakeside-2d/{before,after}/lakeside_2d_{start,
  lane,square}.png`.
- **Done without spend:** the recipe (`tools/asset_generation/recipes/lakeside_2d.yaml`, dry run: 20 candidates);
  `ARC-174`; the Lakeside parity cases in `shown_parity.rs` (`lakeside_lane_one_world_two_views`, and M-h-1 as
  `lakeside_without_the_bakery_depiction_still_shows_its_doorway`). Results:
- **Parity (local, Godot 4.7.2, macOS, via the slot wrapper).**
  - `lakeside_lane_one_world_two_views` PASS: equal, with 1 place, 7 doorways, 1 person and 6 offers. AC-e-7
    negatives: 3D and 2D, each with doorway 4 → 1 dropped, are named.
  - M-h-1 **FINDING (AC-h-4 escalated):** with the bakery's place entry removed from a copy of the 3D depiction
    (`--slice-depiction-file`), the 3D client **still reports the bakery's doorway**, and the reports are equal.
    Since 16f-b (`ARC-52` point 5) a place the depiction does not draw is drawn plainly from the disclosure, so a
    depiction gap cannot hide a doorway. AC-h-4 as frozen ("the parity test fails naming `bakery`") therefore
    cannot hold. The test now asserts the measured behaviour: the doorway is still shown and the reports are
    equal. The `--drop-doorway` negative, which passed above, is what proves a dropped doorway is caught. This
    goes back to the coordinator as an acceptance change (#596).
  - **Ruled 2026-11-29 (operator, relayed by the coordinator): "5A".** The changed AC-h-4 is accepted. With a
    place removed from the 3D depiction, the 3D client still shows its doorway (`ARC-52` point 5), and the test
    asserts exactly that (`lakeside_without_the_bakery_depiction_still_shows_its_doorway`). AC-h-4 now reads:
    "M-h-1 (the 3D depiction's bakery entry removed) → the 3D client still shows the bakery's doorway and the
    reports stay equal; a dropped doorway is caught by the `--drop-doorway` negative."

**Execution, 2026-11-29 evening (merge with `origin/main @ 1c7b6f40` in `b3902ab1`; the PROVENANCE.md conflict
kept main's `bench_backed_reverse` rows and this PR's Lakeside row).**

| AC | Result (local, macOS arm64, Godot 4.7.2, release server; through the slot wrapper) |
| --- | --- |
| AC-h-1 en | **PASS.** 2D drive from the cottages through the lane, the square, the shore to the pier: the five façades and props draw (stills `clients/2d/shots/lakeside/village/v2d_*.jpg`); the `SHOWN` `named` report on the pier reads `here: "The Pier"`, door `"door to Lake Lane"`. |
| AC-h-1 zh_Hans | **PASS.** Same report, `zh_Hans`: `here: "码头"`, door `"通往湖滨小巷的门"`; run with `[general] language="zh_Hans"`, stills `v2d_lane_zh.jpg`, `v2d_square_zh.jpg`. `client_2d_many::places_are_shown_by_the_authors_names_in_the_selected_language` (Lakeside reads its expected names, forms included, from the place files): **PASS** (1 passed, 28 s; Market Town and Lakeside). |
| AC-h-2 | `shown_parity` Lakeside cases on this head (`cargo test -p mineworld-cli --test shown_parity -- --ignored lakeside`): **PASS** (2 passed,
59 s: `lakeside_lane_one_world_two_views`, `lakeside_without_the_bakery_depiction_still_shows_its_doorway`). Social Café and Market Town cases unchanged from main. Parity is locale-independent (labels are not compared). |
| AC-h-3 | `client_far_field::two_d_clear_colour_is_never_visible` (covers Lakeside, seat `alba`): **PASS** (1 passed, 75 s): zero clear-colour pixels. |
| AC-h-4 | As ruled "5A" (above): PASS at `237f7f22`. |
| AC-h-5 | **PASS.** M-h-2: the `facade:bakery` line deleted from `asset_bindings.yaml` (scratch helper, restored with `git checkout`): the 2D client ran to completion (exit 0, no `ERROR`/`SCRIPT ERROR` line), the bakery drew as the `facade:unknown` townhouse, and `SHOWN` still lists place 1 `drawn_as: facade`. |
| AC-h-6 | **PASS.** $1.54 from the sidecars, within the cap. |

Pack size: `scripts/check_pack_size.py` PASS (2D place art 0.1 MB; 3D 8.4 MB of 10). The 1.9 MB contact sheet was
first kept in `candidates/lakeside/`, as S29-f's station precedent; it was removed from the tree on 2026-12-06 (red-team
nit, coordinator instruction) and lives on the progress page (see the resume entry of 2026-12-06).
Red-team LOW 5 (the `pack != LAKESIDE` branch in `shown_parity.rs`'s `server()`): kept for now as a test-only nit;
a per-world `(pack, seat, roots)` table is the fix when a third world needs a branch.


**Resume, 2026-12-05 (stale-PR refresh; worktree `impl-s33h`; base `origin/main @ 963f0ae5`).**

- **`fast` was red on `e5d4cf04`** at `python3 scripts/check_decision_ids.py`: `docs/decisions/INDEX.md` held a
  hand-written DEP-96 row ("… USD 1.54, five operator-accepted picks") that differs from the row generated from
  `DEP-96.md`'s title. Fixed by `python3 scripts/check_decision_ids.py --write-index` in the merge commit
  `053bf945` (origin/main merged, no conflicts). Remote `fast` on `053bf945`: PASS.
- **C2′ re-record (`b7b33594`).** `ci_parity.py record --profile long --root <root>` with a root holding only
  `worlds/lakeside`, `entities` and `presentation/mineworld-default` (symlinks into this worktree), the release
  build of `053bf945`, Darwin/arm64, 1 081 s; `baseline write` to a scratch copy, then only `[world lakeside]`'s six
  keys spliced in with one `reason S33-h #601` line. Moved: `summary-300`, `summary-1000`, `summary-300s`,
  `sealed-300s` (same line counts). Unchanged: `facts-300s`, `journal-300s`. The attribution to the zh_Hans forms is
  inferred from that pattern (the live tail did not move); no main-only record was made to separate main drift.
- **Local checks on the merge (macOS):** `cargo fmt --all --check` PASS; `cargo clippy -p mineworld-cli
  --all-targets --all-features -D warnings` clean; the `fast` Python checks (decision ids, headings, CI pins, scratch,
  conflict markers, secrets, cast, quit paths, pack size, optional packs, `package.py --self-test`,
  `check_client_rules.py --check-pack presentation/mineworld-default/2D`) PASS.
- **Godot re-run on the merge (macOS, Godot 4.7.2, through `cast-slots/with-slot.sh`), because main moved the
  clients (#657 quit drain and later):** `cargo test -p mineworld-cli --test shown_parity -- --ignored
  --test-threads=1 lakeside`: **PASS** (2 passed, 52 s: `lakeside_lane_one_world_two_views`,
  `lakeside_without_the_bakery_depiction_still_shows_its_doorway`); `--test client_2d_many
  places_are_shown_by_the_authors_names_in_the_selected_language`: **PASS** (1 passed, 26 s). Godot printed its
  known headless `ERROR: Not supported by this display server.` line; the verdicts are the tests' own. AC-h-3's
  far-field test was not re-run (no change on either side touches it).
- **Open review items:** the red-team re-review's two nits (contact sheet committed; `server()`'s
  `pack != LAKESIDE` branch) remain as recorded; neither blocks. The re-record and this merge have not had an
  independent review yet.

**Resume, 2026-12-06 (coordinator instructions after the red-team PASS-WITH-NITS, `_reviews/601-20261206.md`).**

- **Repository weight (red-team nit, fixed in part).** `candidates/lakeside/contact_sheet.png` (1.9 MB) is removed
  from the tree; a byte-identical copy (SHA-1 `6318b328e84197c4bc42a0816f7b35d3be59e6d7`) is on the progress page at
  `mineworld-demos/progress/visual/s33h-lakeside-2d/contact_sheet.png`, and `2D/art/PROVENANCE.md` now points there.
  Kept: the five operator-accepted candidate PNGs (bakery `_1`, boathouse `_1`, cottage row `_3`, well `_2`, lime
  `_2`, 6.9 MB), because they are the sources the fitted `art/generated/sib_*.png` were made from (the provenance
  chain `PROVENANCE.md` and their sidecars cite), and all twenty `.provenance.yaml` sidecars, because AC-h-6's spend
  is summed from them. The fifteen candidates that were not chosen never had their PNGs committed. No LFS pattern
  was added: `.gitattributes` has none that fits (only the cast's `.bin`/`.png`). Caveat: the repository merges
  with merge commits, so the removed blob stays in this branch's history; only the checkout shrinks.
- **Follow-up (not fixed here, as instructed):** `shown_parity.rs`'s `server()` branches on `pack != LAKESIDE`
  with a `LAKESIDE_SEAT` constant. When a third world needs a case, replace it with a per-world
  `(pack, seat, roots)` table.

**Re-record after AD-b, 2026-12-06 (coordinator order: #682 first, then #601).**

- `origin/main @ 31d71760` (after #682 AD-b and #692 bodies v11) merged in `dec09f06`. One conflict,
  `scripts/baselines.txt` `[world lakeside]`: resolved by keeping every `reason` line (main's F-Ni-3 and AD-b, then
  S33-h) with main's keys, then re-recording; never by picking one side's digests.
- `baseline check` of the merged head's record against main's keys: `summary-300`, `summary-1000`, `summary-300s`
  and `sealed-300s` differ (same line counts); `facts-300s` and `journal-300s` equal main's AD-b values. The same
  pattern as the first re-record: only the genesis payload (the zh_Hans forms) moves; the red-team review
  (`_reviews/601-20261206.md`) confirmed the 300-day report differs only in its history fingerprint.
- Record: release build of `dec09f06`, `ci_parity.py record --profile long --root` (Lakeside only), Darwin/arm64,
  220 s, through `cast-slots/with-slot.sh`; `baseline write` to a scratch copy, only Lakeside's six keys spliced in,
  S33-h's reason line updated. `baseline check` against the committed section: PASS; the whole file parses (4 worlds).
- Godot on the merge (slot wrapper): `shown_parity` Lakeside cases 2/2 PASS (53 s); `client_2d_many` place names
  PASS (26 s).

**Coordinator mutation follow-up, 2026-12-06 (M1 survived at `3e69022c`).**

- **M1:** `outdoor.square.dressing[0].role` `"prop:lime-tree"` → `"prop:lime-treex"` in `2D/renderer/godot.yaml`.
  `check_client_rules.py --check-pack presentation/mineworld-default/2D` reported PASS. Cause: the role scan matched
  only `(prop|texture):[a-z_]+`, so no hyphenated role (`prop:lime-tree`, `prop:arcade-pier`,
  `prop:departures-board`, `prop:ticket-window`) was ever checked. Also, `--check-pack` was not run by any CI layer
  (my earlier hand-back said it runs in `fast`; that was wrong).
- **Fix:**
  - `check_client_rules.py` now collects every `role` value of the renderer file, plus role-shaped `prop:`/`texture:`
    literals (`[a-z0-9_-]`), and reports each one the default set does not bind, with its path. The message says
    it is a missing reference, not AC-h-5's `facade:unknown` fallback. Façade roles come from a place's tags, not
    from this file, so AC-h-5's behaviour is unchanged.
  - Four self-test cases: the M1 role is found; a bound hyphenated role passes; an unbound literal is found; a
    renderer without roles passes.
  - `ci_layer.py` `fast` now runs `check_client_rules.py --self-test` and `--check-pack presentation/mineworld-default/2D`.
    This changes CI, so the PR needs one full run on its final head (CLAUDE.md §3.4).
  - The default pack passes with the wider scan, so no existing pack relied on an unbound renderer role.
  - M1 re-planted: FAIL (1 finding, `outdoor.square.dressing[0].role names prop:lime-treex …`); restored: PASS.
  - M1 against the Godot tests (macOS, slot wrapper): `shown_parity::lakeside_lane_one_world_two_views` FAILS, but only
    incidentally. In its `--drop-doorway` negative, the 2D client hits `SCRIPT ERROR: Cannot call method
    'queue_free' on a null value` at `clients/2d/scripts/scene/places.gd:291` (`_rebuild`): an unbound dressing role
    leaves a null in `_dressing`. `lakeside_without_the_bakery_depiction_still_shows_its_doorway` and
    `client_2d_many` place names PASS under M1. The pack check is the intended gate; the null handling in
    `places.gd` is a separate client robustness finding, recorded here and not fixed in this PR.
- **Disclosed gap, zh_Hans removal:** no world declares the languages it supports anywhere (`world.yaml` has no such
  field; `ARC-363` forms are the only record). Rule adopted, test-only (no validator or contract change):
  *every locale that any named place of a world has a form in must have a non-empty form on every named place of
  that world.* Bodies Yard (no forms) passes; Social Café, Market Town and Lakeside have full `zh_Hans` coverage.
  - New `tests/acceptance/tests/place_name_forms.rs`: the scan over every tracked `worlds/*/places/*.yaml`, plus
    a synthetic case test (dropped, empty, full, none). `tests/acceptance` joins every non-empty Rust selection,
    and a `worlds/` change selects the Rust tests that name `worlds`, so it runs on PRs.
  - Mutation: the `zh_Hans` form dropped from `pier.yaml` → FAIL naming `worlds/lakeside/places/pier.yaml: no
    zh_Hans form`; restored: PASS.
  - An empty form was already refused by `mineworld validate` ("a name must be 1 to 64 bytes"); checked by hand.
  - Proposal for later (not done here): if worlds should declare their languages, a `world.yaml` field listing
    locales would let the validator refuse a missing form; it is a `MODULE_SPEC.md` §4.1 change for review.
- **Record-keeping:** the merge commit `dec09f06`'s message says "#693 bodies v11". Main's reason line, and S33-h's
  reason line that cites it, say `#692` (F-Ni-3). The commit message cannot be amended after push; no tracked file
  carries the wrong number.

**Delta review follow-up, 2026-12-06 (`_reviews/601-20261206-delta.md`, coordinator agreed).**

- **R1 (two surviving mutants of the role checker).**
  - Ma: deleting `findings.extend(unbound_roles(...))` from `check_pack`.
  - Mb: removing `-` from `ROLE_LITERAL`.
  - Added `self_test_pack_wiring()`, which runs `check_pack` on a tiny planted pack (an unbound dressing role is
    found; the same pack with the role bound passes). Added cases for an unbound and a bound hyphenated name in a
    plain list (`random.roles`).
  - Ma → self-test FAIL ("check_pack finds an unbound dressing role in a planted pack"). Mb → self-test FAIL ("an
    unbound hyphenated name in a plain list is found"). Restored: PASS.
- **R2 (locale spelling).** `place_name_forms.rs` now reads each `name.forms` key through
  `mineworld_authoring::Locale::parse`, as the loader does, so `zh-Hans` and `zh_Hans` are one locale. A key that
  is no locale is its own finding. Probe: `pier.yaml` written `zh-Hans:` → PASS (was a false FAIL). The dropped-form
  mutation still fails naming `pier.yaml`. A synthetic case covers both.
- **Nits taken.**
  - New `--check-packs` mode checks every tracked `*/2D/renderer/godot.yaml`; `fast` runs it instead of naming one
    pack. Today that is the default pack only.
  - The `ROLE_LITERAL` comment now lists the role kinds the scan does not cover by design: `facade:<tag>`,
    `furnishing.<kind>`, `person:`/`look:`, stateful and directional variants, and roles hard-coded in client
    scripts.
  - It also states that only the default binding set must bind renderer roles. The other sets (`full`, `people`,
    `procedural`) bind people or draw procedurally by design.
- **Not fixed here:** the `places.gd` null-dressing defect (lines 348 and 365 append a null from `_prop`; `_rebuild`
  at 291 then calls `queue_free` on it) is filed as issue #719, with two null guards and a Godot test as the fix.
- This PR changes `fast`, so it needs one full CI run on its final head.

**Full CI run on `1e5b327a` (run 47678535549) red, 2026-12-06: two Lakeside summary fixtures.**

- Failing tests (Linux, macOS, Windows and the removability shards, nothing else):
  - `posture_life::a_world_without_posture_decides_as_before` ("AC-d-6: no-posture lakeside moved against its
    base record").
  - `lakeside_bodies::without_bodies_only_the_doorways_moved`.
- Cause: the zh_Hans forms move the genesis `place-named` payload, so the run summary's `history` fingerprint line
  moves, exactly as `summary-*` and `sealed-300s` moved in `baselines.txt`. I re-recorded the baselines but ran
  only `shown_parity` and `client_2d_many` locally.
- Diff against each fixture: the only moved line is `history … fingerprint …`.
  - Lakeside 3 days no-posture: 8 670 facts, `0da2d26212331058` → `46e2aa8427ea9f7e`.
  - Doorways-only 30 days: 72 996 facts, `5b0088ce1a6f8888` → `40824c96d905aea6`.
  - No day, facts, consult, request or activity line moved; the fact counts are equal.
- Re-recorded as each source prescribes:
  - `posture_life/`: by the test's writer (`MINEWORLD_WRITE_NO_POSTURE=1`). Market Town and Social Café came out
    byte-identical. `SOURCE.md` gains a dated S33-h entry, keeping AD-b's and the earlier ones.
  - `lakeside/doorways-only-30d-seed7.txt`: from the test's own output, with a dated `# reason` line; the earlier
    reason lines are kept.
- Other pins: a search of every tracked fixture and test for the two old fingerprints and for Lakeside summary text
  finds no other. `cargo test -p mineworld-cli --test posture_life --test lakeside_bodies`: 4 + 7 passed.
- The `python (windows-2025, 1/3)` failure in the same run is `clients/agent/tests/test_play_mcp.py::
  test_the_play_test_over_stdio`, Alice in Social Café: `say` answered `refused not_offered`. That is a timing race in
  the agent play test, not Lakeside and not this PR.
- **Lesson:** a change to a world's genesis facts must run every test that pins that world's summary
  (`posture_life`, `lakeside_bodies`, and any fixture carrying a `history … fingerprint` line), not only the
  `baselines.txt` record. Grep the fixtures for the world's old fingerprint before pushing.

**Design review (2026-10-18).** One independent Opus reviewer, verdict REQUEST CHANGES, no blockers; the price
arithmetic confirmed. Applied before the PR opened: M-h-1 names the 3D depiction, not the stub.

---

## 16. Amendment 1 — re-based on PDN and the existing parity test (PROPOSED 2026-11-28; ACCEPTED 2026-11-29)

**Status:** proposed 2026-11-28 by the implementation session; **accepted 2026-11-29** with the operator's rulings
recorded in §16.1. §§0–15 stay visible as frozen; where this section and §§1–14 differ, this section governs. When
it was proposed, nothing was implemented and no image had been generated (spend USD 0.00); progress since then is
recorded in the §15 ledger of the implementation branch (`mvp0/pr-s33h`, #601), not here.

### 16.1 The rulings recorded

Each ruling was given by the operator and relayed by the coordinator; the operator's words are quoted.

| Date | Quoted | Ruling | Effect on this design |
| --- | --- | --- | --- |
| 2026-11-28 | **"7A"** | Ready-queue question 5, the spending reconfirmation: S33-h may spend at most USD 8.00 on OpenAI image generation (Q-S33h-1 unchanged). | Superseded on 2026-11-29 (next row). |
| 2026-11-29 | **"我给你100美元的budget，不需要限制在8美元"** ("I give you a US$100 budget; no need to stay within $8") | The image-generation cap is **USD 100.00 in total**, replacing Q-S33h-1's USD 8.00. The cap is shared by every paid generation call of the project, not S33-h's alone. | §16.3 item 3's stop rule reads USD 100.00 total; I-h-3 and AC-h-6 are judged against it. |
| 2026-11-29 | **"5A"** | AC-h-4 as measured is accepted: with the bakery's entry removed from the 3D depiction, the 3D client still shows the bakery's doorway (`ARC-52` point 5), and the reports stay equal. | AC-h-4 now reads: "M-h-1 (the 3D depiction's bakery entry removed) → the 3D client still shows the bakery's doorway and the reports stay equal; a dropped doorway is caught by the `--drop-doorway` negative." §16.3 item 2's "must fail naming `bakery`" is replaced by this. |
| 2026-11-29 | **"几个问题都按照你的推荐来就行了"** ("follow your recommendation on each question") | (a) The coordinator's recommended sprite picks are accepted at the contact-sheet gate: bakery `_1`, boathouse `_1`, cottage row `_3`, well `_2`, lime `_2` (`candidates/lakeside/contact_sheet.png`). (b) Lakeside's `zh_Hans` place names go into **this PR** (§16.3 item 1's recommendation). | (a) satisfies I-h-4: those five images are operator-accepted and their sidecars record it. (b) resolves §16.3 item 1's coordinator decision: C2′ is in scope here. |

### 16.2 Audit (`origin/main @ 35111b0e`; open PRs #580, #588, #589)

| # | The frozen premise | Repository truth now | Effect |
| --- | --- | --- | --- |
| D-1 | Door labels come from tags through `PLACE_NAME_KEYS`. S33-h adds six `place.*` keys in every locale (§2.1 items 4–5, §5.2). | **PDN (#588, open at the audit; merged since, verified on `origin/main @ 1c7b6f40`; frozen design `pr-pdn-place-display-names.md`, `ARC-363`)** gives every place a world-authored `name:`, including all ten Lakeside places ("Lakeside Bakery", …). `places.gd::_place_name` then reads the `door-names` record or the place's `shown_name` **before** the tag table. | Once PDN lands, the six keys are never read for Lakeside (dead entries, against the catalogue check's intent). Chinese door labels for Lakeside then come from `name: { default, forms: { zh_Hans } }` in `worlds/lakeside/places/*.yaml`. That is world data, which §6 I-h-1 ("no world change") excluded. |
| D-2 | `shown_parity.rs` is new in this PR (§2.1 item 7, §5.4) and `ARC-174` is written by C1. | `tools/cli/tests/shown_parity.rs` **exists** (S14 16e: "One world, two views"). It pauses the clock, runs the 2D client then the 3D client on one seat, and compares places, doorways, people, objects and offers. It has a standing negative (`--drop-doorway`) and cases for Social Café and Market Town (street and inside), but **none for Lakeside**. Its header cites "S33-h's `ARC-174`", yet **`ARC-174` was never written**. | §5.4's new test is redundant. What remains is a Lakeside case, its M-h-1 negative, and the record. |
| D-3 | The 2D lake (§5.3) is S33-a's file plus RL-e0's check, run here. | `presentation/mineworld-default/2D/far_field/lakeside.yaml` exists, and `clients/2d/shots/lakeside/farfield/` holds five shots. C0 confirms that the RL-e0 2D check runs on Lakeside in nightly. | AC-h-3 may already be met. If so, it is re-run, not built. |
| D-4 | The sprites, bindings and the most-specific-tag lookup (§2.1 items 1–3, 6; F-S33h-2). | Unchanged on main: there are no Lakeside 2D sprites or bindings. #589 (open) changes Lakeside's 2D benches only. | Independent of PDN, and implementable now. |

### 16.3 Revised scope (accepted)

1. **Names (replaces §2.1 items 4–5, §5.2, F-S33h-1).** PDN (#588) is merged. Lakeside's Chinese door labels
   become PDN `forms` in its place files (`name: { default, forms: { zh_Hans } }`, the shape Social Café and Market
   Town use). Each form mirrors the world's own English name; English stays authoritative. The six frozen words of
   §5.2 are kept as the heads of the forms:

   | Place file | `name.default` (unchanged) | `forms.zh_Hans` |
   | --- | --- | --- |
   | `bakery.yaml` | Lakeside Bakery | 湖畔面包房 |
   | `boathouse.yaml` | The Boathouse | 船屋 |
   | `cottages.yaml` | Pump Yard Cottages | 泵院小屋 |
   | `square.yaml` | Well Square | 水井广场 |
   | `shore.yaml` | Shingle Beach | 卵石湖岸 |
   | `pier.yaml` | The Pier | 码头 |
   | `lane.yaml` | Lake Lane | 湖滨小巷 |
   | `station.yaml` | Lakeside Halt | 湖畔小站 |
   | `station-platform.yaml` | Lakeside Halt Platform | 湖畔小站站台 |
   | `station-tickets.yaml` | Halt Ticket Window | 小站售票窗口 |

   No `place.*` keys are added. I-h-1 is replaced by **I-h-1′**: "no System or contract change; the only world
   data changed is the `name:` block of the ten files `worlds/lakeside/places/{bakery, boathouse, cottages,
   square, shore, pier, lane, station, station-platform, station-tickets}.yaml`, each gaining exactly
   `forms: { zh_Hans }`". It is checked by a diff scan of `worlds/` at review. The forms enter Lakeside's genesis `place-named` facts (`ARC-363` point 2), so every Lakeside
   key in `scripts/baselines.txt` moves: C2′ re-records `[world lakeside]` only, from a long record of the branch's
   merge with main, with a `reason S33-h` line, and joins the coordinator's baseline re-record queue. No other
   world's section is written.
2. **Parity (replaces §2.1 item 7, §5.4).** Add the Lakeside case to the existing `shown_parity.rs`. M-h-1 is judged
   by AC-h-4 as ruled ("5A", §16.1). C1 writes `ARC-174` (it does not exist on main; `shown_parity.rs`'s header
   already cites it, so writing it in this PR clears that dangling reference) as a record of the existing contract
   and this extension. Parity is locale-independent: the compared sets are place keys, doorway pairs, ids and
   offers, never labels (`shown_parity.rs` header: "Not compared: … a doorway's wording"); the labels in both
   locales are checked by AC-h-1 through `client_2d_many.rs`'s
   `places_are_shown_by_the_authors_names_in_the_selected_language`, which covers Lakeside and reads its expected
   names, forms included, from the place files.
3. **Sprites and bindings (§2.1 items 1–3, 6; C3–C4): independent of PDN.** Before any spend, C0 re-reads
   OpenAI's price and the pipeline's estimate, and C3 keeps a running per-call ledger in §15 (call, role,
   references, `cost_usd_estimate`, running total) as the per-lane detail. The cap of §16.1 is project-wide, so
   the stop rule reads the **project-wide running total** in the shared ledger
   `/Users/yuema137/mineworld-worktrees/_planning/SPEND_LEDGER.md` (owner: the coordinator; every lane with a paid
   call appends to it, the metered LM trial included): the next call or batch is refused when that total plus
   its worst-case estimate would exceed USD 100.00, and after each call or batch S33-h appends its row there. The key is used only through the sourced secrets
   file, never read, printed or copied. Only the five operator-accepted picks (§16.1) are bound; their sidecars
   move from `candidate` to accepted with the ruling quoted.
4. **The lake:** AC-h-3 is re-run and recorded (D-3).

### 16.4 Order

C0 (audit, prices) → C1 `ARC-174` → C3/C4 sprites and bindings, with the operator's contact sheet → C5 the
Lakeside parity cases → C2′ Lakeside `forms` → close-out, with the `[world lakeside]` re-record as the **last** step
before merge: if another Lakeside-moving PR (e.g. #603 S34-c3) lands first, the branch merges main and re-records
again. AC-h-1's "every door
label names its place" is checked after C2′, in both `en` and `zh_Hans`.

### 16.5 Stop conditions (unchanged in kind)

A needed change to a System, a contract or world data beyond the place-name forms; the cap reached before every
role is accepted; any other world's baseline moving. Each stops the dependent action and goes back to the
coordinator.
