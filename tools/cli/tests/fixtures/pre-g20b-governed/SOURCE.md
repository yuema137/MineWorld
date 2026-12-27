# A governed Market Town from before G20-B: where this file comes from

`world.sqlite` (sha256 `432c23c3367fcaf8261d1903c1b4c408ef9a6b9af225676ecbf06e7fc2fc1e6c`, 1 056 768 bytes) is a
genesis-only save of the `governed()` Market Town variant (`tools/cli/tests/variants/mod.rs`, with
`governance_vote.rs`'s `GOVERNANCE` and `EMPLOYMENT`, `configure:` ending governance, employment). It was written by
the `mineworld` binary built from `main @ c6f63234a` — `governance` v1, before G20-B — on 2026-12-26, macOS arm64.
`governance_vote.rs` `a_save_from_before_g20b_is_refused_by_name_and_left_as_it_was` reads it
(`pr-g20-b-scheduled-provisions.md` §3.2, `ARC-385`, Q-B-1): `run` and `replay` of this build refuse it with
`PersistedSystemOutdated` naming `governance` (saved 1, running 2), every row stays as it was, and `inspect` still
reads it.

How it was made:

1. `cargo build --locked -p mineworld-cli --bin mineworld` at `c6f63234a`.
2. The variant written from `worlds/market-town` with the edits of `variants::governed` and the test's own two constants.
3. `mineworld server <world> --listen 127.0.0.1:7975 --invite presave-token --save <dir> --stop-on-stdin-eof <
   /dev/null`: the server created the save, began the world and stopped at once (no tick ran).
4. `sqlite3 world.sqlite "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE; VACUUM;"` so one file holds
   every committed row; the `-shm` and `-wal` files removed.

The fixture depends on Market Town's configuration and content, and on the version of every pack it enables, staying as at
`c6f63234a`. A change to any of them makes the test name another system or drift: re-record it then with a build from
just before G20-B, reviewed, and say why. **Hand edits: none.**

**Re-recorded 2026-12-26.** The first recording (2026-12-09, `94488cea5`) predates six packs' new versions, so the save was
refused for another pack than `governance`.
