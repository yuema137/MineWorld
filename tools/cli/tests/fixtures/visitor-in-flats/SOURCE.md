# The visitor in The Flats: where these saves come from

These are 3D-UP T-1's save fixtures (`.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md` §5, C3). Each is a
save of a bundled world in which the seat `visitor` stands in `apartments` (The Flats), the place the 3D client did
not draw before 3D-UP-1. A 3D launch on either save, as `visitor`, must reach its first view drawn: it must print
`in the The Flats` without `(not drawn by this slice)` and `placed where the world says you are`. A hosted run with a
join delay is not used: it reintroduces the race these saves pin (§1.2).

Both were written on 2026-12-13, on macOS arm64, by the `mineworld` binary built from the 3D-UP-1 branch
(`impl/3d-undrawn-shell`) at base `origin/main` `a11ce4e4edb712d11feb6d2fdbc190f9a125f464`. That branch changes
no server code, so the binary is the base's. The worlds were `worlds/<world>` at that commit.

| File | sha256 | Bytes |
| --- | --- | --- |
| `market-town/world.sqlite` | `9614f58fe0080b245ae84f15acf59e87a1d9b41b02ab4f40f3f92078044e1c02` | 1 912 832 |
| `social-cafe/world.sqlite` | `5c746b38dbf0b86fa8adfdaf808167a6fb5d8e4e452767e07e3f1e3c73d9d93a` | 1 187 840 |

How each was made, `<world>` being `market-town` or `social-cafe`:

1. `cargo build -p mineworld-cli --bin mineworld`.
2. `mineworld server worlds/<world> --listen 127.0.0.1:0 --invite mksave-token --town --seed 0 --packs entities
   --packs presentation/mineworld-default --save <dir>`, with no client. After 80 s of wall time it was stopped by
   SIGINT, which is the graceful stop. The town's paced controllers drove every seat, `visitor` included. The world
   was at day 1 07:15.
3. `<dir>/world.sqlite` was copied here. The graceful stop left a single file: no `-wal` or `-shm`.

How the visitor's place was checked: `mineworld biography worlds/<world> --save <dir> --person visitor`. Its last
entries, in both saves, are at `apartments`: `became-acquainted at apartments` at 07:09:00 (Social Café) and
07:14:24 (Market Town), and `group-activity-started at apartments` at 07:15:00 (both).

**Hand edits: none.** A later binary may refuse these saves as configuration drift. If it does, they are
re-recorded by the steps above, and this file's hashes are updated in a reviewed change that says why.

## Re-recorded 2026-12-22 (PR FR-1, red-team B4 of `_reviews/861-20261214.md`)

The saves above no longer resumed on the FR-1 branch merged with `main` @ `bf0ec80c5`: Market Town's was refused as
configuration drift on `needs` (PS-1 #848 changed its configuration fact) and Social Café's because `movement` is
v4 (LT-a #851); FR-1's own declaration changes (`ARC-396`, internal kinds) would refuse both as well. They were
re-recorded by the steps above, unchanged, with the `mineworld` debug binary built from `impl/fr1-worded-facts` at
`4ee7d3f7c` (macOS arm64), 80 s of wall time each, both stopped by SIGINT with exit 0 and a single file left.
Where the visitor stands: `mineworld perceived <world> --save <dir> --person visitor --json` ends, in both saves,
with the visitor's `arrived` at place 1 (`apartments`, The Flats) at day 1 07:10:12; in Social Café the biography's
last entries are `became-acquainted at apartments` at 07:15:00. `client_3d_undrawn`'s T-1 tests pass on both
(`cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored --test-threads=1 t1_`: 2 passed). Hand edits:
none.

| File | sha256 | Bytes |
| --- | --- | --- |
| `market-town/world.sqlite` | `ee1adf14fa7f19ec82e970c6dc654280b419a15949c4aaeee3ad7085df157c17` | 1 511 424 |
| `social-cafe/world.sqlite` | `e0140d9d98d4ca16e2019797c0b0ae019634ea922966ff0fdda6106ae56e87df` | 741 376 |

## Re-recorded 2026-12-22, second time (PR FR-1, the merge of `main` @ `e2a54383c`)

CC-d (#862) raised `conversation`'s version, so the saves above are refused by a build that has it. They were re-recorded
by the same steps with the `mineworld` debug binary built from `impl/fr1-worded-facts` at `71d5000b8` (macOS arm64), 80 s
of wall time each, both stopped by SIGINT with exit 0. This time a `-wal` and a `-shm` were still there after the exit;
`mineworld perceived <world> --save <dir> --person visitor --json`, the check of where the visitor stands, opened the
save and folded them in, and the single file left was copied. In both saves it ends with the visitor entering place 1
(`apartments`, The Flats). Hand edits: none.

| File | sha256 | Bytes |
| --- | --- | --- |
| `market-town/world.sqlite` | `e35c91b7ba429c89576b2c041257b616214c366d973968ac43b86a297a9e17a6` | 1 511 424 |
| `social-cafe/world.sqlite` | `c62b61e2104009339e055d9e077e529aa45b7d8c79dc5e3b08644859711a316d` | 741 376 |
