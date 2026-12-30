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
| `market-town/world.sqlite` | `0b10a06a470984a54bab58c5fa233075529abff5e270cdc64135c09638bc691c` | 1 515 520 |
| `social-cafe/world.sqlite` | `087b268520b498cab426506ccb2c4dc22d9dcd4bb79cd14c2c77b15924e4768c` | 745 472 |

How each was made, `<world>` being `market-town` or `social-cafe`:

1. `cargo build -p mineworld-cli --bin mineworld`.
2. `mineworld server worlds/<world> --listen 127.0.0.1:0 --invite mksave-token --town --seed 0 --packs entities
   --packs presentation/mineworld-default --save <dir>`, with no client. After 80 s of wall time it was stopped by
   SIGINT, which is the graceful stop. The town's paced controllers drove every seat, `visitor` included. The world
   was at day 1 07:15.
3. `<dir>/world.sqlite` was copied here. The graceful stop left a single file: no `-wal` or `-shm`.

**To record them again, checkpoint before copying** (since 2026-12-24). A graceful stop can leave `world.sqlite-wal`, and then
`world.sqlite` alone lacks what is in it. After the server has exited:

```sh
sqlite3 <dir>/world.sqlite "PRAGMA wal_checkpoint(TRUNCATE);"   # must print 0|0|0
ls -l <dir>                                                     # world.sqlite-wal is absent or 0 bytes
cp <dir>/world.sqlite tools/cli/tests/fixtures/visitor-in-flats/<world>/world.sqlite
```

Copy `world.sqlite` only: no `-wal` or `-shm` belongs in the fixture folders. Then run `PRAGMA integrity_check;` on a second
copy, never on the fixture itself (opening it may write), and run the reader by hand: `cargo test -p mineworld-cli --test
client_3d_undrawn -- --ignored --test-threads=1`. Tried on a server killed with its log unfolded: copied before the checkpoint
the file has no `facts` table, copied after it all 119 facts are there.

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

**Re-recorded 2026-12-24 by FR-1 (#861) on its merge with main `5b9cbc329` (#845).** The 2026-12-23 saves were refused: "the
save's composition differs at position 1", `movement`, whose two configuration facts FR-1 declares internal (`ARC-396`); the
version stays v5. Build: the `mineworld` debug binary of `impl/fr1-worded-facts` at `2360037ed`, macOS arm64. Steps, for
`<world>` `market-town` and `social-cafe`: `mineworld server worlds/<world> --listen 127.0.0.1:0 --invite mksave-token --town
--seed 0 --time-scale 12 --packs entities --packs presentation/mineworld-default --save <dir>`, no client, SIGINT after 80 s
of wall time, exit 0, a single file left, copied here. Checked with `mineworld perceived worlds/<world> --save <dir> --person
visitor --json`, run before the copy: in both saves the visitor's last `person-entered-place` is `apartments` at 07:08:27.
T-1 passes on both (`cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored --test-threads=1 t1_`: 2 passed).
Hashes above (previous `d0004f45…`, `1b25865b…`). Hand edits: none. FR-1's own recordings of 2026-12-22, made before #845,
are replaced by this one and are not listed.

**Re-recorded 2026-12-24 by MT-2 (#871) on its merge with main `a66b44637` (#910).** The saves of the same day were refused:
"system 'group-activity' is v4 here, but the save was written by the older v3" (`sent-invitations`, F-MT2-9). Build: the
`mineworld` debug binary of `impl/mt2-drive-occasions` at `55c00b482`, macOS arm64. Same command as FR-1's above, SIGINT
after 80 s, exit 0. Market Town's stop left a single file. **Social Café's left `world.sqlite-wal` and `-shm` beside it**, and
`world.sqlite` alone was then incomplete ("database disk image is malformed"). `mineworld perceived` on that save folded
them into one file, and that file was copied. The steps above now checkpoint first. Both pass SQLite's `integrity_check`. In both
saves the visitor's last `person-entered-place` is `apartments` at 07:08:27. `client_3d_undrawn`, run by hand on these two
files (`-- --ignored --test-threads=1`): 3 passed. Hashes above (previous `4e0cfd93…`, `380ca0d0…`). Hand edits: none.
**No CI job runs the reader of these saves** (`client_3d_undrawn` is `#[ignore]`d): run it by hand whenever a system's
version changes.

**Market Town re-recorded 2026-12-24 by FN-1 (#915) on its merge with main `b86282874`.** Its save was refused: `needs` is v5
(`ARC-401`). Social Café installs no `needs`, so its save stands. Build: the `mineworld` debug binary of
`feat/fn1-felt-hunger` at `3754b229c`, macOS arm64. Same command as MT-2's, SIGINT after 80 s, exit 0; the checkpoint printed
`0|0|0` and left `world.sqlite-wal` at 0 bytes, and `world.sqlite` alone was copied. `integrity_check` on a second copy: ok. The
visitor's last `person-entered-place` is `apartments` at 07:08:27. `client_3d_undrawn`, by hand on both saves: 3 passed. Hash
above (previous `f050f2d5…`). Hand edits: none.

**Both re-recorded 2026-12-27 by RI-a (#979) on its merge with main `eaeb8ba07` (#915).** `relationships` is v4 (`ARC-400`), and both worlds
install it. Build: the `mineworld` debug binary of `impl/ri-a-initial-acquaintance` at `aaf5920a7`, macOS arm64. Same command as MT-2's, SIGINT
after 80 s, exit 0; for each the checkpoint printed `0|0|0` and left `world.sqlite-wal` at 0 bytes, and `world.sqlite` alone was copied.
`integrity_check` on a second copy: ok. In both the visitor's last `person-entered-place` is `apartments` at 07:08:27. `client_3d_undrawn`, by
hand on both saves: 3 passed. Hashes above (previous `78c94ea1…`, `fa7dafa5…`). Hand edits: none.

**Market Town re-recorded 2026-12-29 for LT-s (#977), the last pull request of its sitting.** Its save would be refused: `sleep` is v4
(`ARC-416`). Social Café installs no `sleep`, so its save stands. Build: the `mineworld` debug binary of this pull request joined with
those merged before it in the same sitting, #1087 included, on main `204ae6ecb`, macOS arm64. Same command as FR-1's, `--time-scale 12`
included, SIGINT after 80 s, exit 0; the checkpoint printed `0|0|0` and left `world.sqlite-wal` at 0 bytes, and `world.sqlite` alone was
copied. `integrity_check` on a second copy: ok. The visitor's last `person-entered-place` is `apartments` at 07:08:27. Hash above
(previous `3dc38725…`). Hand edits: none.

**Both re-recorded 2026-12-29 by #1105 on its merge with main `df6277eb3` (#977).** The saves are refused: `bodies` is v14 (`ARC-75`
amendment 3), and both worlds install it. Build: the `mineworld` release binary of `fix/920-round-people`, for the first time on Linux
x86-64 (Ubuntu 24.04), not on macOS. Same command as FR-1's, `--time-scale 12` included, SIGINT after 80 s, exit 0; for each the
checkpoint printed `0|0|0` and left a single file, and `world.sqlite` alone was copied. `integrity_check` on a second copy: ok. In both
the visitor's last `person-entered-place` is `apartments` at 07:06:11, read from the save's own facts (entity 20). The 07:08:27 that
earlier entries give is Erin's. Hashes above (previous `d633c25a…`, `95b33535…`). Hand edits: none.

**Market Town re-recorded 2026-12-29 by the usual meal times a run may give (`ARC-401` item 8) on its merge with main `1e2a0cd5b`.** Its save is refused:
`needs` is v6. Social Café installs no `needs`, so its save stands. Build: the `mineworld` debug binary of `feat/fn6-usual-meals` at `c8b2d622f`, macOS
arm64. Same command as FR-1's, `--time-scale 12` included, SIGINT after 80 s, exit 0; the checkpoint printed `0|0|0` and left `world.sqlite-wal` at
0 bytes, and `world.sqlite` alone was copied. `integrity_check` on a second copy: ok. The visitor's last `person-entered-place` is `apartments` at 07:06:11,
read from the save's own facts (entity 20). It also begins with the café counter of #1187, which is on main since the save before it: 6 facts differ by that.
Hash above (previous `9104ffc8…`). Hand edits: none.
