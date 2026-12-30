# A save from before `own_home_only`: where this file comes from

`world.sqlite` is one day of `one-home` beside it, written on 2026-12-26 (macOS, arm64) by the `mineworld` binary built
from `origin/main @ 83d5da726`, the base of PR LT-s, where `sleep` is version 3 and its section schema 2.
`tools/cli/tests/sleep_home.rs` copies it and expects this build to refuse it by name.

| File | sha256 |
| --- | --- |
| `world.sqlite` (245 760 bytes) | `d67c59a96d8b1462a56ba91707dfae1f6e0d9bf88887a3ab1656fb068d3c6e21` |

How it was made:

1. `mineworld run tools/cli/tests/fixtures/pre-own-home/one-home --headless --seed 7 --days 1 --save <dir>`: 166 facts.
2. `sqlite3 world.sqlite "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE; VACUUM;"`, so one file holds every
   row. No row was edited.

The first one was a day of `overcome-town`, which configures `needs`. FN-1 (#915) gave that section new fields, and a world's
configuration is compared before the versions of its systems, so `needs` would be named and not `sleep`. This world
configures nothing and has `presence`, `movement` and `sleep` alone. When either of the first two gets a new version, the
save has to be written again from a build with that version and `sleep` 3, or the test has served its purpose and goes.
