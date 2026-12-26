# A save from before `own_home_only`: where this file comes from

`world.sqlite` is one day of `tools/cli/tests/worlds/overcome-town`, written on 2026-12-24 (macOS, arm64) by the
`mineworld` binary built from `origin/main @ 83d5da726`, the base of PR LT-s, where `sleep` is version 3 and its section
schema 2. `tools/cli/tests/sleep_home.rs` copies it and expects this build to refuse it by name.

| File | sha256 |
| --- | --- |
| `world.sqlite` (520 192 bytes) | `ee89f8ad9553cd798462814ec051f57ceac5f96629f8f0bee70e052941b966ba` |

How it was made:

1. `mineworld run tools/cli/tests/worlds/overcome-town --headless --seed 7 --days 1 --save <dir>`: 382 facts.
2. `sqlite3 world.sqlite "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE; VACUUM;"`, so one file holds every
   row. No row was edited.
