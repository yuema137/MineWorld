# Commute Town from before G20-A2: where this file comes from

`world.sqlite` (sha256 `dce4428e7bb379c8b178cd153b1aff0910edb71bb5978679cac15d77e684b5aa`, 102 400 bytes) is a
genesis-only save of `tools/cli/tests/worlds/commute-town`, which configures `employment`. It was written by the
`mineworld` binary built from `research/pr-g20-a1-region-while @ 94488cea5` — the last build before G20-A2's
`produce_permille`, with the same composition for this world, which enables neither `governance` nor anything G20-B
changed — on 2026-12-09, macOS arm64. `produce_permille.rs` reads it (`pr-g20-a2-produce-permille.md` §3.1,
`ARC-386`):
- its `employment-interactions-configured` payload is byte-identical to the one this build seeds;
- it resumes and replays under this build.

How it was made:

1. `cargo build -p mineworld-cli --bin mineworld` at `94488cea5`.
2. `mineworld server tools/cli/tests/worlds/commute-town --listen 127.0.0.1:7976 --invite presave-token --save <dir>
   --stop-on-stdin-eof < /dev/null`: the server created the save, began the world and stopped at once.
3. `sqlite3 world.sqlite "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE; VACUUM;"`; the `-shm` and
   `-wal` files removed.

It depends on Commute Town's content and on the composition staying as at `94488cea5`. A change to either is a
reviewed re-recording that says why. **Hand edits: none.**
