# Recorded observations, one per place: where they come from

These are the input to 3D-UP T-4, the coverage audit (`.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md`
§5, C3). Each `<world>.json` is a JSON array of `Observation`s, exactly as the real `mineworld server` sent them. It
holds one observation for every place of the world: the first seat's own first observation, then the one in which it
arrived in each other place. There is one file for every directory under `worlds/` and one for the CLI's
`commute-town` test world.

**Recorder.** `tools/cli/tests/layout_coverage.rs`, the test `every_place_has_a_recorded_observation`:

```sh
MINEWORLD_WRITE_FIXTURES=1 cargo test -p mineworld-cli --test layout_coverage -- --test-threads=1
```

The recorder starts `mineworld server <world> --packs entities --packs presentation/mineworld-default` on a still
world (no `--town`). It joins the world's first seat and walks that seat into every place by the world's own route
(`walk-to` the place, which the world walks, `ARC-391`; the recorder waits until the walk ends; the server runs at
`--time-scale 24` so a walk across town takes seconds of wall time). It keeps the observation in which the seat
arrived. Without the variable, the same test checks that every place of every such world has a recorded
observation; it reads only the files and starts no server.

**Readers.**

- The 3D client's `--slice-layout-audit` (`clients/3d-spike/scripts/slice/slice_probe_layout_audit.gd`) feeds each
  observation to `SliceLayout`, offline, in the scene the world's depiction builds. It feeds each place both as the
  seat's first place and after a neighbour's observation. This is the ignored test
  `every_recorded_place_is_drawn_by_the_3d_layout_both_ways`.
- The 2D client's `scripts/harness/layout_audit.gd` feeds the same observations to its town layout, for the 2D
  column.

Recorded 2026-12-13 on macOS arm64 by the 3D-UP-1 branch (`impl/3d-undrawn-shell`, base `origin/main` `a11ce4e4e`).
The recorder reported 2 places for bodies-yard, 10 for lakeside, 9 for market-town, 9 for social-cafe and 6 for
commute-town.

**Ported off `walk-step`** (red team N4 on #854) by RP-a (#845), which removes the action: the recorder asks `walk-to`
and waits for the world's walk (`Client::walk_ended`). The files above are not re-recorded by the port. Its verification run (2026-12-14, RP-a after its merge with
main `92ea967a3`) recorded the same place counts as above: 2, 10, 9, 9 and 6; its output was discarded.

**Hand edits: none.** A re-recording that changes these files is a reviewed change; say why in the commit.
