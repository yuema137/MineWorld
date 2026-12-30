# Market Town as the build before Nightlife N2 left it: where these files come from

Both files were written by the `mineworld` binary built from `origin/main @ bdb83457` — the base of PR N2
(`.structured-coding/plans/mvp0/pr-nightlife.md` §12), before `sleep-until` and `morning_minute` existed — on
2026-11-27, macOS arm64, from `worlds/market-town` at that commit. `tools/cli/tests/sleep_until.rs` reads them.

| File | sha256 | What |
| --- | --- | --- |
| `world.sqlite` | `7c0ef090d23f736c1bdfa872a2eae4af89f8c1f74bd685c3d642dcd02fe11140` (999 424 bytes) | A genesis-only Market Town save (220 facts): its `sleep-interactions-configured` fact and its `sleep` v1 composition are the earlier build's own bytes. N2-I14: the N2 binary refuses it by name as configuration drift |
| `run-seed-7-days-2.txt` | `49f3ebf05d79b3f8e5c3df6f0e04afbe250b6e7c9ce0cf8b2254b125a3dcc692` | `mineworld run worlds/market-town --headless --seed 7 --days 2`'s summary without its first line (the save path), its `history` line (a fingerprint of every fact, which the changed configuration fact moves) and its `wall` line. N2-I1b: the N2 binary prints the same lines |

How `world.sqlite` was made:

1. `cargo build -p mineworld-cli --bin mineworld` at `bdb83457`.
2. `mineworld server worlds/market-town --listen 127.0.0.1:7974 --invite presave-token --save <dir> --stop-on-stdin-eof < /dev/null`:
   the server created the save, began the world and stopped at once on the closed standard input (no tick ran).
3. `sqlite3 world.sqlite "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE; VACUUM;"` so one file holds every
   committed row (a physical compaction; no row changed); the `-shm` and `-wal` files removed.

How `run-seed-7-days-2.txt` was made: `mineworld run worlds/market-town --headless --seed 7 --days 2 --save <dir>` at
`805498ce` (re-recorded 2026-11-28: `origin/main` after #564 begins Market Town at 07:00, `ARC-371`, which moves
every resident's day; first recorded at `bdb83457`, sha256 `24788467…`); its stdout with the three lines named above
removed. `world.sqlite` is still the `bdb83457` save: a save from before #564 and before N2 is the harder case for
N2-I14, and the N2 binary still refuses it by the drift on `sleep`.

**Hand edits: none.** A re-recording is a reviewed change: update the hashes and say why.

**Re-recorded 2026-11-30 (`fix/n2-followups`, base `origin/main @ 73730c9d`).** #551 (residents sit), #605
(bodies v10) and #639 (the rest band leaves activity members alone) moved every resident's day after the 2026-11-28
recording, so the golden failed (day 1 revision 3395 / facts 4775 recorded, 3625 / 5074 printed). Since no binary
without `sleep-until` exists on main any more, the base is now **this commit's own build with the `sleep-until` offer
withheld** (a local, uncommitted build), then `mineworld run worlds/market-town --headless --seed 7 --days 2 --save
<dir>`, its stdout with the three lines named above removed. The withholding patch, verbatim — the one line, the last
of `offered()` in `systems/sleep/src/offer.rs` (line 109 at `73730c9d`):

```diff
-    vec![sleep, until]
+    { let _ = until; vec![sleep] }
```

The same run of the unmodified build printed the identical 85 compared lines (N2-I1b holds on `73730c9d`: offering
`sleep-until` changes no decision); its sha256 was `b828f37d…`, superseded by the re-recording below.

**Re-recorded 2026-12-01 (`fix/wake-spread-goldens`, base `origin/main @ 4dd0fdd9`).** #656 (operator ruling 2026-11-30:
Market Town's residents wake at seeded times across 06:00–09:00, `needs.wake_spread_minutes: 180` in its
`decisions.yaml`) moved every resident's day, so the golden failed (day 1 revision 3625 / facts 5074 recorded,
3355 / 4709 printed); #656 was merged with this red, by mistake. Re-recorded by the same withheld-offer method on
this commit: a local, uncommitted build with `offered()` returning `vec![sleep]`, then `mineworld run
worlds/market-town --headless --seed 7 --days 2 --save <dir>`, its stdout with the three lines named above
removed. The unmodified build printed the identical 84 compared lines (N2-I1b holds on `4dd0fdd9`: offering
`sleep-until` changes no decision); its sha256 is the one in the table. One line fewer than before: the run no
longer has a rejected `walk-to`.

**Re-recorded 2026-12-01 for FE-b (#597, on FE-d #620 and main `da197e76`, head `2bd31e69`).** FE-b's real-food content and FE-d's
portions move every Market Town resident's day. Same withheld-offer method on this commit: a local, uncommitted build
with `offered()` returning `vec![sleep]`, then the same 2-day seed-7 run with the three lines removed. The unmodified
build printed the identical 86 compared lines (N2-I1b holds on FE-b); its sha256 is the one in the table.

**Re-recorded 2026-12-05 for AD-b (`mvp0/pr-ad-b-meal`, on main `963f0ae5`, head `2c32ba15`).** A meal is now a `meal`
Process (`action-duration` D-AD-2, consumption v3): each meal states `meal-ended` at its end, a new advance row, so the
day lines move (revision / facts: day 1 2646 / 3814 → 2661 / 3842, day 2 5255 / 7298 → 5301 / 7365) and one line is added,
`facts meal-ended 67`; the 67 extra facts are exactly the meal ends, and every other compared line is unchanged, so no
decision moved. Same withheld-offer method on this commit: a local, uncommitted build (separate target directory)
with `offered()` returning `vec![sleep]`, then the same 2-day seed-7 run with the three lines removed. The unmodified
build printed the identical 87 compared lines (N2-I1b holds on AD-b); its sha256 is the one in the table.

**Re-recorded 2026-12-07 for AD-a (#683, action-duration D-AD-1; `mvp0/pr-ad-a-conversation` at `d4bf64fa`, a merge
with main after #601).** Every conversation now ends with a `conversation-ended` fact, so each day's revision and fact
counts move and one line is added, `facts conversation-ended 173` (here as many as `conversation-started`; not a rule: a
run may end with a conversation open); every consult, request and activity line is unchanged, so no decision moved. Same
withheld-offer method on this commit: a local, uncommitted build with `offered()` returning `vec![sleep]`, then the same
2-day seed-7 run with the three lines removed. The unmodified build printed the identical 88 compared lines (N2-I1b holds
on AD-a); its sha256 is the one in the table (previous `3a60fb22…`).

**Re-recorded 2026-12-09 for F-Ni-4 (#733, bodies v12: R2 makes room for an idle person hemmed in by idle people;
`fix/giveway-sleeper` after its merge with main `cf9beafd`).** Day 1 is unchanged. On day 2 at 15:02:08 the run has its
first chained give-way (in the café, a person in a walker's corridor and a neighbour who stood outside it move at one
instant), and the day-2 counts follow from there: `gave-way` 222 → 226, `stopped-short` 66 → 68, and the walks,
conversations, sits and per-person activity that come after. Same withheld-offer method on this commit: a local,
uncommitted build with `offered()` returning `vec![sleep]`, then the same 2-day seed-7 run with the three lines removed.
The unmodified build printed the identical 88 compared lines (N2-I1b holds on #733); its sha256 is the one in the table
(previous `06bacfbc…`).

**Re-recorded 2026-12-09 for HOME-b (`mvp1/pr-home-b-worlds` on main `672c2003`, after HOME-a #808; `ARC-388`).** Market
Town now enables `home`, and its ten residents and the visitor have a `home:` section, so genesis gains 11
system-internal `housed` facts: both day lines' fact counts move by exactly 11 (3925 → 3936, 7562 → 7573; revisions
unchanged) and one line is added, `facts housed 11`; every consult, request, fact-type and activity line is unchanged, so
no decision moved (the 30-day normalized fact comparison, pr-home-pack.md §18, shows the same for the whole log). Same
withheld-offer method on this commit: a local, uncommitted debug build with `offered()` returning `vec![sleep]`, then
the same 2-day seed-7 run with the three lines removed. The unmodified build printed the identical 89 compared lines
(N2-I1b holds on HOME-b); its sha256 is the one in the table (previous `9adde17b…`).

**Re-recorded 2026-12-13 (PR RP-b1, `ARC-392`, branch `impl/rp-b1-cadence` at `a3012f456`).** Initiative chances are
world-time rates on one joint roll (operator ruling A), and an addressed seat is consulted one world second after the
line. Both move every resident's day. The lines were captured by the same command, with the same three lines removed,
from this branch's binary; the sha256 is the table's (previous `e3491fc3…`). The world.sqlite save is unchanged,
and the test's drift refusal (N2-I14) is unaffected.

**Re-recorded 2026-12-13 (PR CC-d, `ARC-393`, branch `impl/cc-d-speaking-time`, merged with main `8131701a0`).** A
line takes speaking time, its speaker holds the floor, silence counts from its end, and an addressed seat's reply
consult falls at the line's end: every resident's day moves (talk 347 lines in two days; none refused `Busy`). The
lines were captured by the same command, with the same three lines removed, from this branch's binary; the sha256 is
the table's (previous `d8d41bf8…`). The world.sqlite save is unchanged. Its conversation v7 composition is now refused
by name with the sleep drift (N2-I14), which the refusal test still asserts.

**Re-recorded 2026-12-22 (PR RP-a, `ARC-391`, branch `impl/rp-a-walking-speed` at its merge with main after CC-d,
`efd1b15a7`).** A walk is movement's world-time Process (a stride a world second at 1.34 m/s), `walk-step` is gone and no
seat is consulted for a stride, so every resident's day moves: consults 6 697 → 2 542 (the 4 258 `walk-step` requests
leave), walks 587 → 603, lines 347 → 400, `stopped-short` 80 → 34. Captured by the same command from this branch's
binary, the same three lines removed; the sha256 is the table's (previous `b5b23794…`). The world.sqlite save is
unchanged.

**Re-recorded 2026-12-23 (PR RP-a after merging main `3402ec52d` and #877, #873's fix; at `042c23dc8`).** A line is answerable from the instant it ends, so `rule` answers lines it used to miss:
lines 400 → 425, consults 2 542 → 2 570, walks 603 → 603. Against main's file, `relationship-changed` goes 0 → 19 (16
before #877): accepted activities go 26 → 37 and most of these facts are caused by an activity ending, so pairs reach
"friendly" within the two days; main's own three-day file has 13. Captured by the same command, the same three
lines removed; the sha256 is the table's (previous `0b2022f1…`). The world.sqlite save is unchanged.

**Re-recorded 2026-12-24 (PR MT-2 #871, `ARC-398`).** A run now prints one `occasions` line for each seat, so the file gains
eleven lines; every other line is unchanged and no decision moved. Captured by the same command from a binary built at
`763cba136`, the same three lines removed; the test passes at `872935878`. The sha256 is the table's (previous
`7939d0f3…`). The world.sqlite save is unchanged. It holds `group-activity` 3, which this build no longer reads (it is 4);
the test expects a refusal and still finds the sleep drift named.

**Re-recorded 2026-12-29 (PR #1105, `ARC-75` amendment 3; bodies v14).** A route goes round a person as the round body they
are and no longer round a square, so people take other ways, meet at other times, and every resident's day moves: consults
2 570 → 2 504, lines 425 → 361, walks 603 → 605, `arrived` 4 402 → 4 647, `gave-way` 269 → 206; no walk is refused `no-route` any more
(2 before). Captured by the same command from this branch's binary, the same three lines removed; the sha256 is the
table's (previous `4e58d55a…`). The world.sqlite save is unchanged.

**Re-recorded 2026-12-29 (PR #1187 with #1204, #1169; world data only).** The café's stools face its drinks ledge and the
ledge is 250 mm deep, no longer 340, so people take other ways round them, and every resident's day moves: facts 8 036 → 8 138, walks
605 → 608, `gave-way` 206 → 243, `stopped-short` 28 → 47, lines 361 → 358. With `places/cafe.yaml` of the two towns taken back and
nothing else, the test passes against the file before, so no code of this change moves it. Captured by the same command from this
branch's code on Linux x86-64, the same three lines removed; the sha256 is the table's (previous `75ecbe45…`). The world.sqlite
save is unchanged.
