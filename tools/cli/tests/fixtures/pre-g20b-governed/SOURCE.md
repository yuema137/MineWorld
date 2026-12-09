# A governed Market Town from before G20-B: where this file comes from

`world.sqlite` (sha256 `9d56a9f55d22e14e2a1d0d7c0df86b78220ff7e1fd28cf71632172e3f1cff2b0`, 1 032 192 bytes) is a
genesis-only save of the `governed()` Market Town variant (`tools/cli/tests/variants/mod.rs`, with
`governance_vote.rs`'s `GOVERNANCE` and `EMPLOYMENT`, `configure:` ending governance, employment). It was written by
the `mineworld` binary built from `research/pr-g20-a1-region-while @ 94488cea5` — G20-A1, `governance` v1, the build
just before G20-B — on 2026-12-09, macOS arm64. `governance_vote.rs`
`a_save_from_before_g20b_is_refused_by_name_and_left_as_it_was` reads it (`pr-g20-b-scheduled-provisions.md` §3.2,
`ARC-385`, Q-B-1): `run` and `replay` of this build refuse it with `PersistedSystemOutdated` naming `governance`
(saved 1, running 2), every row stays as it was, and `inspect` still reads it.

How it was made:

1. `cargo build -p mineworld-cli --bin mineworld` at `94488cea5`.
2. The variant written by `_evidence/gov-a/make_fixture.py` (the same edits as `variants::governed`) from
   `worlds/market-town`.
3. `mineworld server <world> --listen 127.0.0.1:7975 --invite presave-token --save <dir> --stop-on-stdin-eof <
   /dev/null`: the server created the save, began the world and stopped at once (no tick ran).
4. `sqlite3 world.sqlite "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE; VACUUM;"` so one file holds
   every committed row; the `-shm` and `-wal` files removed.

The drift check runs before the composition check, so the fixture depends on Market Town's configuration and content
staying as at `94488cea5`. A change to either makes the test name another system or drift: re-record it then,
reviewed, and say why. **Hand edits: none.**
