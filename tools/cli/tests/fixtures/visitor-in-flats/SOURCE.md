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
| `market-town/world.sqlite` | `d0004f45cc15fab09ec7f22e288ffe87df84b9b10383bc3459992fd503f80ef9` | 1 523 712 |
| `social-cafe/world.sqlite` | `1b25865b821939fd1437986b4d1801029b0037c550bd440a4a49bda1cd15a3d6` | 745 472 |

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

**Re-recorded 2026-12-14 by RP-a (#845) on its merge with main `92ea967a3`.** The earlier saves were refused: Social
Café's by `movement` v3 → v4 (RP-a's save break, `ARC-391`), Market Town's already on main by configuration drift on
`needs` (PS-1 #848's three-process sleep pressure). Same steps, with `--time-scale 12` added to step 2: since RP-a the
bundled worlds default to real time (Q-RP-1 B), and 80 wall seconds at 12× reach the same 07:15 as before. Checked
with `mineworld perceived … --person visitor`: in both saves the visitor's last `person-entered-place` is `apartments`
at 07:06:11, and the head is at 07:15:25. The graceful stop left a single file. Hashes above (previous `9614f58f…`,
`5c746b38…`).

**Re-recorded 2026-12-22 by RP-a (#845) on its merge with main after LT-a and CC-d (`efd1b15a7`).** The 2026-12-14
saves were refused: `movement` is v5 (LT-a's v4 and RP-a's stride clock) and `conversation` is v8 (CC-d). Same steps,
with `--time-scale 12`. Checked with `mineworld perceived … --person visitor`: in both saves the visitor's last
`person-entered-place` is `apartments` at 07:08:27. The graceful stop left a single file. Hashes above (previous
`7a418b42…`, `4f93980b…`).

**Re-recorded 2026-12-23 by RP-a (#845) after merging main `3402ec52d` and #877 (at `042c23dc8`).** The 2026-12-22 saves were
not refused; they were recorded again so that every recording of this PR is by one build. Same steps, with
`--time-scale 12`. Checked with `mineworld perceived … --person visitor`: in both saves the visitor's last
`person-entered-place` is `apartments` at 07:08:27. Hashes above (previous `df0467ac…`, `c098e1b3…`).
