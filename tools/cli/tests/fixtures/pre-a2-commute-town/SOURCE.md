# Commute Town from before G20-A2: where this file comes from

`world.sqlite` (sha256 `d63c529bcfef1463ce339309d8a08e4fbaba462d03b262a1027d9cff85459c04`, 110 592 bytes) is a
genesis-only save of `tools/cli/tests/worlds/commute-town`, which configures `employment`. It was written by the
`mineworld` binary built from `main @ c6f63234a`, which knows no `produce_permille`; this world enables neither
`governance` nor anything else G20-B changed. Written on 2026-12-26, macOS arm64. `produce_permille.rs` reads it
(`pr-g20-a2-produce-permille.md` §3.1, `ARC-386`):
- its `employment-interactions-configured` payload is byte-identical to the one this build seeds;
- it resumes and replays under this build.

How it was made:

1. `cargo build --locked -p mineworld-cli --bin mineworld` at `c6f63234a`.
2. `mineworld server tools/cli/tests/worlds/commute-town --listen 127.0.0.1:7976 --invite presave-token --save <dir>
   --stop-on-stdin-eof < /dev/null`: the server created the save, began the world and stopped at once.
3. `sqlite3 world.sqlite "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE; VACUUM;"`; the `-shm` and
   `-wal` files removed.

It depends on Commute Town's content and on the composition staying as at `c6f63234a`. A change to either is a
reviewed re-recording that says why. **Hand edits: none.**

**Re-recorded 2026-12-26.** The first recording (2026-12-09, `94488cea5`) predates new versions of packs this world enables.
