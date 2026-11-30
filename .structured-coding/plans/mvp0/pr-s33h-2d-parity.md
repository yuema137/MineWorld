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
| C0 … C6 | — | [ ] | [ ] | [ ] |

Spend: $0.00 of the cap. Mutations: M-h-1, M-h-2 (none run yet). Findings: F-S33h-1…F-S33h-3.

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
