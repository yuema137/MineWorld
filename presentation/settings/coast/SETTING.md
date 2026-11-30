coast: San Diego Bay, seen from the mesa above the waterfront (reach 2D 60 m, 3D 100 m); suits a small seaside town or a street near open water

# Setting `coast` — San Diego Bay

A setting is a real place's far field, already cited and reviewed, which any world may choose with
`mineworld far-field <world> --setting coast --into <dir>` (`docs/decisions/ARC-376.md`,
`docs/MODULE_SPEC.md` §6.1.1 "Settings"). Nothing chooses it for a world.

## The place

The waterfront of San Diego, California: the bay to the south-west and west (shoreline about 1.0 km west and
1.2 km south-west of the origin), Point Loma beyond it, the Bankers Hill, Hillcrest, Balboa Park and Golden
Hill mesa tops to the north and east, Mount Soledad to the north-north-west, Cowles Mountain, Mount Helix and
San Miguel Mountain to the east, and the Laguna and Cuyamaca ranges far to the east. Ground about 18 m above
sea level.

## Source of every value

Derived, unchanged except as below, from the reviewed far fields of the world `social-cafe`:

| File | Source |
| --- | --- |
| `2d.yaml` | `presentation/mineworld-default/2D/far_field/social-cafe.yaml` |
| `3d.yaml` | `presentation/mineworld-default/3D/far_field/social-cafe.yaml` |

Regenerate with:

```sh
python3 scripts/far_field_variant.py presentation/mineworld-default/2D/far_field/social-cafe.yaml 0 presentation/settings/coast --setting=coast
python3 scripts/far_field_variant.py presentation/mineworld-default/3D/far_field/social-cafe.yaml 0 presentation/settings/coast --setting=coast
```

The setting differs from its source in exactly three ways, and `tools/cli/tests/far_field_settings.rs`
refuses any other difference, naming the field:

1. `scope.world` is the placeholder `{world}`; `mineworld far-field` writes the chosen world's id.
2. Every slot is `unplaced` (the source's slots are listed below).
3. Every citation (`source`, `datum_source`, `visibility_source`) ends `; setting coast`.

Each value's own citation is carried in the files: the datum (32.7157 N, −117.1611 W, about 18 m), the
visibility (80 km, RL-b Q-RLb-5, Koschmieder at WMO 5 % contrast), every silhouette's summits (NGS
datasheets and GNIS, re-read 2026-10-09) and the bay's shoreline.

## Review record it inherits

- RL-e0 (`.structured-coding/plans/mvp1/pr-rl-e0-far-field-mandatory.md`, merged as #220; `ARC-102`,
  `ARC-103`): the far field made mandatory, the rendered sector-closure check FF-BELOW / FF-ABOVE.
- RL-e0b (`.structured-coding/plans/mvp1/pr-rl-e0b-far-field-polish.md`; `ARC-290`): band ends extended to
  overlap their neighbours (SD-3), the massing ring capped by the street's sightlines (SD-5), and the ID
  render's criteria FF-ORDER, FF-CREST, FF-SEAM, FF-RELIEF, FF-RING and FF-BAY, which this far field passes in
  `tools/cli/tests/client_far_field.rs` (`three_d_far_field_closes_every_open_sector`).
- The same far field is drawn around `market-town` and `bodies-yard` (`scripts/far_field_variant.py --world`).

## Open obligations

- Most heights and distances are **approximate; replaced by RL-e (USGS 3DEP)**, as each `source` says. When
  RL-e replaces them in `social-cafe`'s files, the drift test fails until this setting is regenerated, so the
  correction reaches every world that chose `coast`.

## Reach and the source world's extent

| | 2D | 3D |
| --- | --- | --- |
| `boundary.reach_m` | 60 m (from the centre of the hub's extent) | 100 m (from the scene origin) |

The source world's extent, for guidance (not a check): `social-cafe`'s near construction reaches
|x| ≈ 50 m from the street's centre (RL-e0 audit A-3, `pr-rl-e0-far-field-mandatory.md` §2, from
`street.gd:122-144`), from which RL-e0 set `reach_m = 60` (its Appendix B.1); the 3D file's 100 m also
holds the station, compressed to the street's west end at 68 m (S29-c). A world whose places reach farther from the
origin than the reach may show a gap or a wall at its extremes: judge it by the review stills, at every
extreme (ON-c1 §4.5). `mineworld far-field` prints the reach and does not check it against the world.

## What it suits

A world by the sea or a bay: a small seaside town, a waterfront street, a harbour quarter. Not a world that
needs its own station or landmark in the far field: a town (`settlement: { kind: town }`) is refused,
because a setting has no slot layout for it.

## The source's slot texts

Both slots of the source are filled with `social-cafe`'s station, so the setting stores them `unplaced`:

- `station`: filled, place `station`, bearing 270°, 68 m, footprint 60 m — "Santa Fe Depot, San Diego (NRHP
  72000248; HABS CA-1965; waiting room 51.8 × 16.8 m, step-29 §2.2), compressed from 790 m to the street's
  west end so that it is reachable on foot (Q-S29-1); bearing and distance of the hall's centre from the scene
  origin, as S29-d computes it from S29-a's frames (F-S29d-5)".
- `landmark`: filled, place `station`, bearing 270°, 68 m, footprint 60 m — "The station is the town's
  landmark (step-29 SD-S29-3, Q-S29-1); …" (the same depot).

With the slots unplaced, the massing ring is continuous at 270°, where the source keeps the depot's footprint
clear.
