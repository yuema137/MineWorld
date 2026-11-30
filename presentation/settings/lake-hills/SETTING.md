lake-hills: Lake Cuyamaca's north shore, a mountain lake ringed by hills (reach 2D 80 m, 3D 80 m); suits a lakeside village or a quiet place by inland water

# Setting `lake-hills` — Lake Cuyamaca

A setting is a real place's far field, already cited and reviewed, which any world may choose with
`mineworld far-field <world> --setting lake-hills --into <dir>` (`docs/decisions/ARC-375.md`,
`docs/MODULE_SPEC.md` §6.1.1 "Settings"). Nothing chooses it for a world.

## The place

The north shore of Lake Cuyamaca (Cuyamaca Reservoir), San Diego County, California, at about 1 407 m: the
lake to the south (85°→250°), Stonewall Peak (Cush-pii) straight across the water, Cuyamaca Peak to the
south-west, North Peak behind, and the rim of the Cuyamaca Mountains around. The site (32.991981 N,
116.569022 W) was chosen by `tools/far-field/lakeside/derive.py` from USGS NHD and 3DEP data
(`ARC-143`).

## Source of every value

Derived, unchanged except as below, from the reviewed far fields of the world `lakeside`:

| File | Source |
| --- | --- |
| `2d.yaml` | `presentation/mineworld-default/2D/far_field/lakeside.yaml` |
| `3d.yaml` | `presentation/mineworld-default/3D/far_field/lakeside.yaml` |

Every number in those files comes from `tools/far-field/lakeside/derive.py profile`, which runs offline
from the committed cache of the USGS reads (NHD, GNIS, 3DEP through the Elevation Point Query Service);
`tools/far-field/lakeside/SOURCE.md` records every candidate site, the chosen point and each value's
derivation. Regenerate the setting with:

```sh
python3 scripts/far_field_variant.py presentation/mineworld-default/2D/far_field/lakeside.yaml 0 presentation/settings/lake-hills --setting=lake-hills
python3 scripts/far_field_variant.py presentation/mineworld-default/3D/far_field/lakeside.yaml 0 presentation/settings/lake-hills --setting=lake-hills
```

The setting differs from its source in exactly three ways, and `tools/cli/tests/far_field_settings.rs`
refuses any other difference, naming the field:

1. `scope.world` is the placeholder `{world}`; `mineworld far-field` writes the chosen world's id.
2. Every slot is `unplaced` (the source's slots are listed below).
3. Every citation (`source`, `datum_source`, `visibility_source`) ends `; setting lake-hills`.

## Review record it inherits

- `ARC-143` and PR S33-a (`.structured-coding/plans/mvp0/pr-s33a-setting-far-field.md`, frozen 2026-10-18):
  the setting is a real place, in presentation only, derived reproducibly from public data; the lake lies
  south in both files, and the two files' water bodies are the same body (AC-FF-4, comparing `kind` and
  `level_m`).
- S33-d (`ARC-177`): Lakeside, drawn from its depiction file, closes every open sector and passes the ID
  render's criteria (`ARC-290`) in `tools/cli/tests/client_far_field.rs`
  (`three_d_lakeside_far_field_closes_every_open_sector`).

## Open obligations

- The visibility range is RL-e0's 80 km, marked approximate until the IMPROVE network's Agua Tibia (AGTI1)
  mean is read (`ARC-143`, "Limitation accepted").
- The Laguna Mountains sit at or just below the near crest on their bearings at the cached sample spacing, so
  the far layer names none of them (`ARC-143`).

## Reach and the source world's extent

| | 2D | 3D |
| --- | --- | --- |
| `boundary.reach_m` | 80 m (from the centre of the hub's extent) | 80 m (from the scene origin) |

The source world's extent, for guidance (not a check): `lakeside`'s farthest halt floor corner lies 45.0 m
from the lane's centre, the cottages reach 23 m north and the platform's north end 44 m
(`tools/far-field/lakeside/SOURCE.md`, "reach_m check" and rule (d)). A world whose places reach farther from
the origin than the reach may show a gap or a wall at its extremes: judge it by the review stills, at every
extreme (ON-c1 §4.5). `mineworld far-field` prints the reach and does not check it against the world.

Near water: the lake's shore is at 81 m in the 2D file, so in 2D a world whose land rectangle reaches the
south may meet the lake almost at once.

## What it suits

A world by inland water among hills: a lakeside village, a cabin, a camp, a small resort. Not a world that
needs its own station or landmark in the far field: a town (`settlement: { kind: town }`) is refused,
because a setting has no slot layout for it.

## The source's slot texts

Both slots of the source are filled with `lakeside`'s own places, so the setting stores them `unplaced`:

- `station`: filled, place `station`, bearing 90°, 19 m, footprint 8 m — "the halt's waiting room at the
  lane's east end (worlds/lakeside/places/station.yaml:17-18; Q-S33a-1), its floor centre in the step-33 scene
  frame, derive.py profile's slot row (tools/far-field/lakeside/SOURCE.md). The San Diego, Cuyamaca and
  Eastern Railway (1889-1916) ended at Foster; the line is carried to the lake here, a stated departure from
  history (Q-S33-2)".
- `landmark`: filled, place `pier`, bearing 167°, 13.3 m, footprint 20 m — "the pier's floor centre
  (worlds/lakeside/places/pier.yaml; pr-s33b section 5.3) in the step-33 scene frame, derive.py profile's slot
  row (tools/far-field/lakeside/SOURCE.md)".

With the slots unplaced, the massing ring keeps no footprint clear for a halt or a pier that the choosing
world does not have.
