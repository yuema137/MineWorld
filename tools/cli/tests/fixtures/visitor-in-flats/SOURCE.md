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
| `market-town/world.sqlite` | `7a418b42da0efc8563e54b907594faaf06d1f77a07ef6dba3e84061514083ed0` | 1 523 712 |
| `social-cafe/world.sqlite` | `4f93980bfdbfdfce08d477ed502ebb86aac99f04e87666f78521fb18e5267cc1` | 745 472 |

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

