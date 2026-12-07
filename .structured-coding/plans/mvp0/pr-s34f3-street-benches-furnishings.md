# PR S34-f3 — the street benches as world furnishings, drawn at run time

## Lifecycle

```text
Design revision:        revision 0 (2026-12-01)
Status:                 DRAFT -- NOT FROZEN. Not approved; no implementation is authorized by this file.
Origin:                 PR S34-f (#608) §15 session 12, coordinator decision 5 (the street art does not follow the
                        world's bench definitions; not contained in S34-f) and the coordinator's decision (a) of
                        2026-12-01 (write it as a separate draft design; #608 does not wait on it)
Audit base:             mvp0/pr-s34f-3d-sit-stand @ 5a3dd49c
Execution contract:     §10 (to be filled at freeze)
```

**Effort:** `mvp0` · **Step:** [`step-34-posture.md`](step-34-posture.md) (AC-S34-9's generated variant) ·
**Depends on:** S34-f (#608) merged (the zone-derived bench row: standards, back setback, back posts) ·
**Records:** none expected (no new dependency); a dated note on `ARC-307` if the furnishings catalogue gains a kind.

**In one sentence.** Social Café's and Market Town's two street benches are today untyped solids in the world plus a
hand copy of them baked into the street GLB; this PR makes them world furnishings of a bench-row kind, so the 3D client
draws them at run time from the disclosure (as Lakeside's station benches already are), the drawn bench follows the
world, and the generated variant of AC-34f-4 can move them.

---

## 1. Gap (audited 2026-12-01)

| # | Fact | Where |
| --- | --- | --- |
| G-1 | The two benches are two entries of `body: solids`, labelled only by a YAML comment (`# benches`); they carry no kind and no `furnishing:` link | `worlds/social-cafe/places/street.yaml` (`solids`, "benches"); Market Town shares the file |
| G-2 | The drawn benches come from the constant table `BENCHES` in the street's place-art builder: a hand copy of the two solids and their six sit points | `tools/presentation/social_cafe/builders/streetscape.gd` (`BENCHES`, `_seating_and_bins`, `_layout`) |
| G-3 | That builder runs only at export time, under the shared `export_place_art.gd`, which "knows no world"; the art builders cannot read the world's block-YAML place files (the client reads the JSON subset of YAML only: `pack.gd`, `depiction_file.gd`) | `tools/presentation/export_place_art.gd`; `clients/3d-spike/scripts/pack/pack.gd` |
| G-4 | The benches are baked into `social-cafe-street.glb` with every other street piece | `presentation/mineworld-default/3D/assets/places/social-cafe-street/` |
| G-5 | Furnished benches already exist and are drawn at run time: `bench.station` / `bench.platform` (`piece: bench_row`) in `furnishings.yaml`, placed by `body: furnishings` entries with a linked solid (`furnishing: <key>`), drawn by `SliceFurnishings` → `StationPieces.furnishing`, which takes the disclosed sitters and lays out standards, back setback and back posts from the measured zones (`bench_layout`) | `presentation/mineworld-default/3D/furniture/furnishings.yaml:88-89`; `worlds/social-cafe/places/station.yaml:42-46`; `worlds/lakeside/places/pier.yaml:44-48`; `clients/3d-spike/scripts/slice/furnishings.gd`; `clients/3d-spike/scripts/station/pieces.gd` |
| G-6 | The generated variant (`tools/presentation/sit_point_variant.py`) moves every furnished seat group with its sit points; the street benches are not furnishings, so they stay, and their depiction rows come back byte-equal (S34-f §15 session 10) | `tools/presentation/sit_point_variant.py`, its test |
| G-7 | C6's depiction tool writes a row with `prop: ""` where no furnishing lies on a point's facing line (the street benches) | `tools/presentation/sit_point_depictions.py` |

**Consequence (recorded as a known AC-34f-4 gap in S34-f's readiness table):** the variant cannot move the street
benches until this PR lands; AC-34f-4's variant moves the café's seat groups only.

## 2. Scope

**In:**
1. `worlds/social-cafe/places/street.yaml`: the two bench solids become two `body: furnishings` entries (keys
   `bench.street-north`, `bench.street-south`, or as the world's naming rules say) of a bench-row kind, at the same
   boxes and seat height, each with its solid linked by `furnishing:`. Market Town shares the file.
2. `presentation/mineworld-default/3D/furniture/furnishings.yaml`: the street benches use an existing kind
   (`bench.platform`: `piece: bench_row`, `style: timber`, the street art's own style) unless the seat height or
   footprint needs its own kind (Q-f3-1).
3. `streetscape.gd`: `BENCHES`, the bench drawing in `_seating_and_bins`, `_layout` and `bench_clearance` are deleted
   (the bins stay); `source.gd`'s SCALE rows for the street bench move to the furnishing piece's own probe rows
   (`station/pieces_probe.gd`) or are dropped where the furnishing path already checks them (Q-f3-2). The street
   GLB is re-exported without the benches.
4. C6's tool: the street rows become furnished rows (`prop` = the furnishing key); regenerated for both worlds.
5. `sit_point_variant.py`: no code change expected (it moves furnished seat groups); its test gains the street
   benches moving.
6. Fixtures that pin the street: the S34-B seat fixture (`tools/cli/tests/fixtures/seat-surfaces.json`), any
   snapshot of the street's disclosure.

**Out:** any server, contract or System change; the bench-row piece itself (S34-f owns its zone-derived layout); the
station halls' sit points (S34-c3); Lakeside.

## 3. Design

- **World data is the authority** (I-S34-8, `ARC-307`): a bench's place, extent and seat height are the world's; the
  client draws what the world discloses. The server already discloses `body: furnishings` (it does for the station's
  bench rows); no new disclosure field.
- **One drawing path.** `SliceFurnishings` draws the street benches like every furnished bench row, passing the
  disclosed sitters to `StationPieces.furnishing`, so their standards, back setback and back posts come from the
  measured zones at run time (S34-f decisions D-s4-2, D-s6-1, decision 4). The baked copy and its constant go away,
  so the drawn bench cannot drift from the world again.
- **The variant** then moves a street bench with its three sit points by one seeded translation under the world's
  load rules, as it moves a table with its chairs; the client draws it where the world puts it; C6's tool writes its
  rows on the copy. No per-seed place-art export.
- **Seat height.** The street benches' seat is 0.45 m (`streetscape.gd` `BENCH_SEAT_M`; ADA 2010 §903.5); the
  furnishing's solid height is 840 mm (the back). The piece takes the seat height from the kind or the furnishing
  (Q-f3-1); no number is typed in the client.

## 4. Invariants

| Id | Invariant |
| --- | --- |
| I-f3-1 | No server, contract or System change (`git diff --stat` over `systems/`, `contracts/`, `kernel/`, `server/` empty) |
| I-f3-2 | No world, place or key name in client code or tools; the benches are found as furnishings, by kind |
| I-f3-3 | The drawn bench is the world's: its footprint is the furnishing's solid, its seat height the kind's or the world's |
| I-f3-4 | No interpenetration: S34-f's `--sit-points` items 1-5 hold on the street benches as before |
| I-f3-5 | The street's other pieces are unchanged (the re-exported GLB differs only by the two benches) |

## 5. Acceptance criteria

| Id | Criterion | Worlds |
| --- | --- | --- |
| AC-f3-1 | The street benches are drawn from the disclosure: removing one from the world data removes it from the drawing, with no art change | Social Café and Market Town |
| AC-f3-2 | `--sit-points` items 1-3 and 5 pass on the street benches (345 rows per world as today, or the new count, recorded) | Social Café, Market Town |
| AC-f3-3 | The generated variant moves both street benches with their sit points (seeds 1 and 2), and `--sit-points` items 1-3 and 5 pass on the copies | Market Town variant |
| AC-f3-4 | Item 4 (no clipping over the played clips) on the street benches is no worse than before this PR | Social Café, Market Town |
| AC-f3-5 | `streetscape.gd` holds no bench table; the street GLB holds no bench | repository (`git grep`) |

## 6. Planted mutations

| Id | Mutation | Must turn red |
| --- | --- | --- |
| X-f3-1 | move one street bench furnishing 0.20 m in the world data but not its sit points | AC-f3-2 item 2 (pelvis over the seat), naming the key |
| X-f3-2 | a copy of the old `BENCHES` drawing left in the street art | AC-f3-5 |

## 7. Commit plan

Each commit tracks Implementation, Validation and Review separately.

### C1 — The benches become furnishings (world data, catalogue)
- [ ] Implementation: §2 items 1-2.
- [ ] Validation: the server loads both worlds (its load rules); AC-f3-1.
- [ ] Review: I-f3-1, I-f3-3.

### C2 — The baked copy removed; street art re-exported
- [ ] Implementation: §2 item 3.
- [ ] Validation: AC-f3-5; I-f3-5 (the GLB's node list differs by the benches only).
- [ ] Review: no SCALE row lost without a replacement (Q-f3-2).

### C3 — Depictions, variant, fixtures
- [ ] Implementation: §2 items 4-6.
- [ ] Validation: C6's and the variant's tests; `client_sit_checks`; AC-f3-2, AC-f3-3; X-f3-1 red, reverted.
- [ ] Review: I-f3-2.

### C4 — Item 4 on the street benches
- [ ] Validation: AC-f3-4, run alone (no other windowed job), as S34-f's item 4 runs.

## 8. Risks

| Risk | Mitigation |
| --- | --- |
| The street's disclosure changes (solids → furnishings), so a snapshot or AC-13 evidence that pins it moves | Audit at C1; regenerate only fixtures whose input is the street's world data, and record each |
| The run-time bench differs from the baked one (style, slat count) | Both are `StationPieces.bench_row` with the timber style; the still is re-rendered at S34-f's camera |
| World-data rules (S34-c) for furnishings and sit points | The change follows S34-c's frozen rules; anything else goes to the operator |

## 9. Operator questions (each with a recommendation)

| Id | Question | Recommendation |
| --- | --- | --- |
| Q-f3-1 | Reuse `bench.platform` for the street benches, or add a `bench.street` kind? | **Reuse** `bench.platform` if its seat height and style match (0.45 m, timber); a new kind only if a value differs |
| Q-f3-2 | The street art's SCALE rows for the bench (seat height, clear of sitters): keep them for the furnished bench? | **Move** them to the furnishing path's own probe (`station/pieces_probe.gd`) so every furnished bench row is checked, not only the street's |
| Q-f3-3 | This is world data shared by two worlds, under S34-c's rules: approve it as a world-data change outside S34-f's scope? | **Yes**, as its own small PR after #608 |

## 10. Execution contract

To be filled at freeze. Not authorized.
