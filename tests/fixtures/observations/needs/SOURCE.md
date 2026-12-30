# Recorded observations of needs, sleep and lateness: where they come from

Frozen evidence for N-e's readers, panels and agent view (`.structured-coding/plans/mvp0/pr-s35-ne-presentation.md`
§5). Each file is one `Observation` as a seat received it from the real `mineworld server` built from
`mvp0/pr-s35-ne-2d` at `c1f781ea` (the base is `mvp0/pr-s35-nc @ 036f7fbb`, with N-a, N-b, LE-a/b/c and N-c). The
JSON is the observation the client holds, serialised from the wire type with its keys in the order the
protocol's Rust struct gives them. The expected values in the tests are written by hand from these files, never
read from the code under test.

| File | What it is | sha256 |
| --- | --- | --- |
| `market-town-night.json` | Market Town with the packs (`tools/cli/tests/fixtures/needs.rs` copy), `--town`, at 02:32 on day 1; seat 8 is asleep since 02:25 with its alarm at 09:11, hungry at `peckish` and tired (`tired`), and its agenda's next part is coffee at 07:00 | `739439a10bda84b1d4cf8dfb63445fae7707316ca7784adade0b3b19aad60075` |
| `commute-late.json` | commute-town with the packs; seat 8 (Ben) is held by the recorder from genesis and never moved; at 12:00 on day 1 his shift at the bakery, which began at 07:30, is over and he never came: one `late-for-shift` with `absent: true`, `late_by: 16200`, `count: 1`, `level: notice`, told to him by employer 12; he is `famished` and `exhausted`; his agenda's next part is work at the bakery at 07:30 on day 2, punctual | `b08de02b101112846d665e4ca2ad9b0b0a7492b4e042d8c6c73642ad63c64127` |
| `commute-sleeper.json` | commute-town with the packs and sleep permitted at the class `bakery-floor` (the bakery's tag `bakery`), written into the recorder's copy; Ana (seat 7) walked home to the bakery and slept there from 00:05 on day 1 for 60 minutes; Ben (seat 8) walked in and his first observation with Ana in the room shows her asleep since 315 s with no alarm (the alarm is only the sleeper's), and his own needs `ok` and `tired` | `42ac37c034f1b43ce467af47c940d5f9a19deff40b98449e6e813fc9482510e3` |

**Recorder.** `tools/cli/tests/needs_fixtures.rs`, three `#[ignore]` tests, run by hand, once:

```sh
MINEWORLD_WRITE_FIXTURES=1 cargo test -p mineworld-cli --test needs_fixtures -- --ignored --test-threads=1
```

Each recorder starts the binary as `mineworld server <copy> --solo --time-scale 300 --cadence 1 --hold 0`
(`--town` for the first only; `--solo` is the flag that lets the clock run above 24 times the day, and it listens
on loopback only). The recorded run reached 02:30 on day 1 in about 30 wall seconds for Market Town and about
150 for the commute recording. The first recorder picks the first seat whose own `asleep` (with an alarm),
`needs` and `agenda.next` are in view at 02:30; the others are disconnected and released.

**Deviations from the plan's §5 (recorded, not hand-edited):**

- `commute-late.json`: the plan had Ben walk to the bakery late. The recorder does nothing and he never comes,
  so the fact is the absent form of `late-for-shift` (its own `late_by` is the whole shift). Both forms are the
  same event; the absent one reaches the observer at the shift's end without a walk.
- `market-town-night.json`: no seat asleep at 02:30 in the run was a worker whose next part was punctual, so the
  recorder asks for the next part only. The punctual next part is in `commute-late.json` (Ben's work at 07:30).

**Hand edits: none.** A recording that cannot reach a must-contain item is not replaced by an edited file; each
item above was found in the recorded observation.

A re-recording that changes these files is a reviewed change: update the hashes and say why.

## `market-town-food-energy.json` (PR FE-a, `ARC-370`; added 2026-11-27)

| File | What it is | sha256 |
| --- | --- | --- |
| `market-town-food-energy.json` | A **synthetic** food-energy copy of Market Town made by `tools/cli/tests/fixture/needs.rs::food_energy` (2 000 kcal a day, every needs person at 1 500 kcal at genesis, each item's unitless amount reused as synthetic kcal for "1 serving (synthetic)" of 100 g — test values, not retail or nutrition claims), `--town`, observed at 06:00 on day 1 by the first seat told a reserve: seat 10 (Alice), schema-2 `needs` record, `hunger_model: food-energy`, reserve 1 346 of 2 000 kcal, bar 673 of 1 000, words `ok` and `tired` (812), next part `walk` at place 3 at 14:00 | `154c05dc6db6f3f0790577ef990bf9f8f8500f0ca5be4ce7a083505f82d1d709` |

Recorded by `record_market_town_food_energy` in `tools/cli/tests/needs_fixtures.rs` from the real binary built at the
FE-a branch (`mvp0/pr-fe-a-food-energy`, head `2c930100` plus the C4 working tree), in 74 wall seconds:

```sh
MINEWORLD_WRITE_FIXTURES=1 cargo test -p mineworld-cli --test needs_fixtures -- --ignored --test-threads=1 record_market_town_food_energy
```

The earlier three recordings are schema 1 and are kept byte-identical. The rows for this file in `rows.*.txt` and
`rows3d.*.txt` were written by hand from the recording. **Hand edits: none.**

**Re-recording of 2026-12-13 (PS-1, #848 red team C2 / F-PS1-14).** The recorder was run again on the PS-1 branch
(merged with `origin/main` of that day) so the files carry `needs`' `felt` list with the server's words:

- `commute-late.json`: re-recorded; the same must-contain items (Ben at 12:00 on day 1, `famished` and
  `exhausted`, the absent `late-for-shift`, the punctual next part), now with `felt`; new hash above.
- `market-town-food-energy.json`: the recorder reached a different state (another seat, other levels), so the file
  was **not** replaced: kept as recorded before PS-1 (no `felt`).
- `market-town-night.json`, `commute-sleeper.json`: their recorders fail on the current worlds for reasons
  unrelated to PS-1 ("no seat was asleep at 02:30 with its needs, sleep and agenda in view"; "the manifest names
  classes"), so they stay as recorded before PS-1. Repairing those recorders is a named follow-up.

Readers show the server's words for `felt` and the slugs for a record without it, so the hand-written row oracles
show the natural words for `commute-late` and the slugs for the three older recordings.

## `felt-hunger.json` (PR FN-1, `ARC-401`; added 2026-12-24)

| File | What it is | sha256 |
| --- | --- | --- |
| `felt-hunger.json` | hal in the test world of `systems/consumption/tests/needs_world/`, with `hunger_feeling: meal-swells`, an ebb of 315 and a learning speed of 1 000, observed at 22:48 on day 0 after one loaf at 12:03: level `hunger` 950, `felt_hunger` 650, word `hungry`, 100 of 2 000 kcal, `exhausted`. The level alone would say `famished`, so a reader that takes the word from the level is seen | `6f4ae2add1cac32de50fb58ed29538f6f0f17dfcf5e5ae6f0e8372cc5bcee6c0` |

Unlike the files above it is not recorded from the server binary: it is the observation the kernel's own observe path
discloses in that world, serialised from the wire type. `the_recorded_observation_is_what_the_world_discloses` in
`systems/consumption/tests/needs_felt_hunger.rs` works the numbers out by hand and compares the file on every run. To
write it again:

```sh
MINEWORLD_WRITE_FIXTURES=1 cargo test -p mineworld-consumption --test needs_felt_hunger
```

Written again 2026-12-24 after main gained #871: a place in the `ways` record now carries its `tags` (previous
`f56c9483…`). Nothing else moved.

Written again 2026-12-29 for `ARC-419`: hal is told of his own state (`own-state`, one sentence of `inventory`; previous
`aadf21a2…`). Nothing else moved.

The rows for it in `rows.*.txt` and `rows3d.*.txt` were written by hand. **Hand edits: none.**
