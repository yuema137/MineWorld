# Recorded observations: where they come from

Frozen real evidence for the view tests (pr-s27c-player-library.md F-S27c-3; test rules §25). Each file is one
`Observation` exactly as the real server sent it to a seat, written by `record.py`. Expected values in the
tests are read from these files, never from the code under test.

| File | What it is | sha256 |
| --- | --- | --- |
| `market-town-start.json` | the visitor's first observation, in the café at genesis: 4 people, 21 offers | `ae66089886aba9487fd2cc1bf16ee461ec07d24357f487ffccd137bc9babd6c9` |
| `market-town-walking.json` | the visitor's, after `walk-to` the street and one `walk-step`: its own `walking` disclosed, 22 offers | `2205e581b04a9d58ef687c854f162a3d558fc9b61a8ecac82d20514c017735ae` |
| `market-town-street.json` | the wanderer's, joined at 13:46 on day 1 while the town walked it: the street, with passages to all five places, 7 offers | `d753865a1d3422267c6d541572fea88616186a1b996fe0bf986e4043cc1746f6` |

**Source.** Recorded 2026-10-14 from the `mineworld` binary built (`cargo build -p mineworld-cli`) on branch
`mvp0/pr-s27c` at `f8e30c6`, whose `server/`, `systems/`, `worlds/` and `tools/` are identical to
`origin/main @ f772a18`. Command, from the repository root:

```sh
MINEWORLD_BIN=<target>/debug/mineworld uv run --locked python clients/agent/tests/fixtures/record.py
```

It runs `mineworld server worlds/market-town --town --agent alice --listen 127.0.0.1:0` for the first two,
then the same with `--time-scale 300 --pace 1` until `/status.at` passes 13:40 for the third.

**The café "at its busiest seeded hour" (step-27 R-S27-3) was not reached.** At `--time-scale 300 --pace 1`
the town's controllers had walked the wanderer only as far as the street by 13:46, and no recorded hour put
more people in the café than genesis does (Alice, Bob, the visitor and the wanderer). The genesis café is
therefore the densest recorded market-town observation (≈ 25 KiB as the server sends it); the size cap is
also exercised by a synthetic crowd built from it (`recorded.py` `crowd`: 200 people, things and offers).

A re-recording that changes these files is a reviewed change: update the hashes and say why.

## Sit-point observations (S34-d2, `pr-s34d-npcs-agents-sit.md` C1, AC-d-10)

Written by `record_sit_points.py` (first named `record_seats.py`), read by `test_sit_points_view.py`.

| File | What it is | sha256 |
| --- | --- | --- |
| `social-cafe-sit-points.json` (first named `social-cafe-seats.json`, same bytes) | the visitor's first observation in the Social Café café, the wanderer already seated on the café's first sit point: 9 sit points, 9 `sit` offers (all refused `too_far_away`), 20 offers | `585da86b87f3e3041681b2e75f564d35e4da47cb1cf4d4326ba3bbfce6b0bbbb` |
| `social-cafe-seated.json` | the wanderer's, just after sitting: its own `posture-state`, a `stand` offer and no `sit` offer, 12 offers | `9a152fd0093af1ef14cbf02636df9fe082bccab36fe89f25c99e2e061b10d154` |
| `renamed-sit-points.json` | the visitor's first observation on the renamed-sit-points variant of Social Café (`tests/sit_points_variant.py`): the same 9 points under keys `point-NN` and groups `renamed-group-N`, 20 offers | `83c56d0efa4beae6cfd739411816b0ccd380bb9b61578ab581a2464ea0b0abeb` |

**Re-recorded 2026-11-29 (review N-1)** with a clean debug build of this branch (`mvp0/pr-s34d2` at `ec610563`,
which merges `origin/main` with #580; no uncommitted change): `social-cafe-sit-points.json` and
`social-cafe-seated.json` came out byte-identical to the first recording; `renamed-sit-points.json` replaces
`renamed-seats.json`, whose keys (`seat-NN`) and groups (`renamed-seats-N`) called sit points seats.

**Source.** Recorded 2026-11-29 with the debug `mineworld` binary of the S34-d1 worktree
(`mvp0/pr-s34d1` at `916bcb96`, which merges `origin/main @ 392b3e99`, plus uncommitted changes under
`cognition/` only; binary sha256 prefix `943007452de51830`). Its `server/`, `systems/`, `worlds/social-cafe`,
`tools/cli/src`, `persistence/`, `kernel/` and `contracts/` are identical to `origin/main @ 73e0f91a`, this branch's
base; the server runs without `--town`, so no controller acts. Command, from the repository root:

```sh
MINEWORLD_BIN=<target>/debug/mineworld uv run --locked python clients/agent/tests/fixtures/record_sit_points.py
```

It runs `mineworld server worlds/social-cafe --listen 127.0.0.1:0` (no town): the wanderer walks to the café's
first disclosed sit point by its `at`, stepping until the `sit` offer for it is available, and sits; then the
visitor joins. A second server on the renamed-sit-points variant gives the visitor's first observation there.

**Note, 2026-12-13 (RP-a, `ARC-391`).** These files were recorded before walks took world time. Since RP-a the
server offers no `walk-step` (the world strides every walk itself), discloses `walking.speed_mm_s` and tells a
person their own `gait`. The recordings are kept as recorded — the view tests read them as a server's frames, and
the renderer ignores an action it does not know — and are re-recorded with `record.py` (which no longer sends a
`walk-step`) when a view test needs the new records. A re-recording updates the hashes above.
