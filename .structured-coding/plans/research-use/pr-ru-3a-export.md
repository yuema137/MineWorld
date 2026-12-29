# PR RU-3a — `mineworld export`: a save's facts, requests, entities and state as CSV tables with content hashes

**Lifecycle:** `DRAFT r2 — rt2 review applied (X1–X5); AWAITING RED-TEAM CONFIRMATION AND OPERATOR FREEZE`. Not frozen; it authorizes no code.
**Parent:** [`step-ru-1-3-tooling.md`](step-ru-1-3-tooling.md) §4 (RU-3a); [`overall.md`](overall.md) R-3.1 … R-3.4.
**Audit base:** `origin/main @ a7559b9d7`.
**Open questions that bind this PR:** Q-RUT-7 (`sha2` and `csv`), Q-RUT-8 (payload columns from data),
Q-RUT-9 (crate `tools/research`), Q-RUT-13 (`state` from the newest snapshot).

## 1. Goal

Give a researcher every fact, every request with the world's answer, every entity and the pack-owned
state of a save. Each comes as a typed table that loads without MineWorld, with every row traceable to the
`EventId` or `ActionId` it came from and to its cause. Each table carries a SHA-256 content hash that
identifies its data independently of file bytes (R-3.3).

This replaces batch 1's union of per-person `perceived --json` streams, which cannot see facts whose
audience holds no Person (step §2 E-3).

## 2. Scope and non-goals

**In:**
- New library crate `tools/research` (`mineworld-research`), with modules `table` (canonical table model,
  content hash and CSV writer) and `export` (save reader to tables).
- Subcommand `mineworld export --save DIR --out DIR [--force]`, with its arguments declared in
  `tools/research` or a `tools/cli/src/export.rs`, never inline in `main.rs`.
- `DEP-` records for `sha2` and `csv`.
- A stdlib-only Python reference hasher, `tools/research/reference/content_hash.py`, with `--self-test`.
- `MODULE_SPEC.md` §8.1, the generated `docs/reference/cli.md`, and `docs/HEADLESS_INSTALL.md` (one line).

**Not in this PR:**
- Parquet (RU-3b).
- A manifest (RU-1).
- Experiments (RU-2b).
- Panels, measures or any statistic (overall §1.3).
- Controller memory (R-3.4: `mineworld perceived` and the memory inspector stay the subjective exports).
- Replay to bring state up to the head.
- Generated JSON Schemas for event payloads (Q-RUT-8).

**Unchanged:**
- every file under `kernel/`, `contracts/`, `persistence/`, `server/` and `systems/` (I-RUT-1);
- the save format (`SAVE_FORMAT = 4`, `persistence/src/format.rs:31`);
- every existing command's output;
- AC-8 records.

## 3. Invariants

- **I-3a-1 Read-only.** The save is opened read-only and closed before the command returns, so no handle
  outlives it (the same rule as `tools/cli/src/perceived.rs`, for Windows). It is never resumed or written.
  The command needs no World Pack.
- **I-3a-2 Complete.** `events` has exactly one row per stored fact, and `requests` exactly one row per
  journaled `Dispatch`. Nothing is sampled, deduplicated or filtered by audience.
- **I-3a-3 Traceable.**
  - Every `events` row carries `event_id`, `revision`, `at`, `cause_kind` and `cause_id`, plus
    `cause_system` for a system tick.
  - Every `requests` row carries `action_id` and `revision`.
  - Every `state` and `entities` row carries `as_of_revision`.
- **I-3a-4 Content hash.**
  - It is a function of the table's logical content alone: column names, column types, and rows in
    primary-key order.
  - The same save gives the same hash on every platform and on every invocation.
  - It is independent of the CSV writer's quoting, the file's line endings, and the order rows were
    written in.
- **I-3a-5 Streaming.** The log is read through `PersistenceBackend::revisions_after`, which holds at most
  one decoded block (`persistence/src/backend.rs:151-154`, `ARC-89`). The memory used grows with the number
  of distinct payload columns and fact types, never with the number of facts.
  - **Streaming writers and hashers** (rt2 X1).
    - Rows are pushed in primary-key order. The writer **asserts** that keys strictly ascend, and a
      violation is a named error (this is also the duplicate-key refusal).
    - `events`, `events/<type>` and `requests` arrive in key order from the stream: `EventId` and `ActionId`
      both ascend with revision.
    - Only `entities` and `state`, which are O(world) and read from one snapshot, are sorted in memory.
    - The behavioural hash buffers only the facts of one instant (§5.3).
    - No table is ever held whole.
- **I-3a-6 Canonical JSON is explicit.** Every JSON cell (`payload_json`, `visibility`, intents, outcomes,
  `state.payload_json`) is written by an explicit canonicalizer: keys sorted recursively, no whitespace,
  integers as written. It never relies on `serde_json`'s map order, which a `preserve_order` feature
  enabled anywhere in the dependency graph would change.

## 4. Source audit

| Read | Finding | Consequence |
| --- | --- | --- |
| `persistence/src/backend.rs:41-58, 133-199` | `revisions_after` streams `StoredRevision { revision, at, action_id, entry, facts }` in revision order. `latest_snapshot(at_most)` and `head()` exist. | One pass gives events, with their revision, and requests. No change to persistence. |
| `persistence/src/input.rs:46-109` | `JournalEntry { input: WorldInput::{Genesis, Dispatch{intent, at}, Advance{until}}, outcome: Outcome::{Began, Dispatched(ActionResult), Advanced{..}, Fault(String)} }` | `requests` comes from `Dispatch` entries and their `Dispatched` or `Fault` outcome. `Genesis` and `Advance` rows give no request. |
| `persistence/src/format.rs:1-31` | Rows are `serde_json` encodings (`DEP-5`). Snapshots are zstd frames of JSON (`snapshot_json`). | Decode with `format::decode` and `format::snapshot_json`. |
| `contracts/src/event.rs:268-287, 383-394` | `EventEnvelope { id, at, event_type, subjects, participants, place, caused_by: Causation::{Action, Process, Event, SystemTick{system}, WorldGenesis}, payload: EventRecord{event_type, schema_version, payload: Vec<u8>}, visibility, provenance{emitted_by, controller_decision} }` | These are the envelope columns. The payload bytes are JSON (`server/src/protocol/fact.rs:123`, `PayloadForm::Json`). Bytes that are not JSON are exported with `payload_json` null and `payload_form = not_json`, never dropped. |
| `kernel/src/snapshot.rs:58-73`, `kernel/src/entities.rs:181-186`, `contracts/src/entity.rs:189-196` | A snapshot holds `entities: { next_id, entities: BTreeMap<EntityId, Entity{id, key, entity_type, tags, lifecycle, metadata}> }` and `components: Vec<ComponentRecord>`. | `entities` and `state` come from the newest snapshot. No kernel change. |
| `persistence/src/world.rs:19, 331`, `server/src/runtime.rs:241, 262` | A persisted world snapshots every 64 revisions (`DEFAULT_SNAPSHOT_INTERVAL`). Only the server writes a final checkpoint; `run` does not. | `as_of_revision` lags the head by at most 63 revisions. `tables.json` states `head_revision`, `snapshot_revision` and `lag_revisions`, and the command warns when the lag is greater than 0 (rt2 X3). |
| `tools/cli/src/perceived.rs`, `tools/cli/src/history.rs` | `perceived` streams facts through the audience rule. `with_saved_facts` is crate-private to `tools/cli`. | Export does not reuse them: it applies no audience rule. The oracle relation V-3 uses `perceived --json` as an independent instrument. |
| A real `perceived --json` line (`_trial-a-final/neg/alice.jsonl`, the `spoke` fact 1050) | Ids are decimal strings. An entity reference is `{"entity":"20","entity_type":"person"}`. The payload is nested under `payload.payload`. | The flattening rule of §5.2 is written against this real shape. |
| `Cargo.lock` | No `sha2`, `csv` or `parquet`. `sha1` is present only through tungstenite. | Two new dependencies, each with a `DEP-` record. |
| `tools/cli/src/main.rs` (959 lines) | Every subcommand's arguments are declared inline, except `perceived` (`PerceivedArgs`). | This PR follows the `perceived` pattern, so `main.rs` grows by about 5 lines. |

## 5. Design

### 5.1 Output directory

```text
<out>/tables.json          format version, source (save path as given, instance, pack id, fact count,
                           head_revision, snapshot_revision, lag_revisions, genesis_last_event_id G);
                           per table: file, primary key, columns [{name, type}], rows, content_sha256,
                           and for events tables content_sha256_after_genesis; per fact type: inferred
                           column set and every schema_version seen (rt2 X4)
<out>/events.csv           one row per fact: envelope columns + payload_form + payload_json
<out>/events/<type>.csv    one per fact type: event_id, revision, at, schema_version + flattened payload columns
<out>/requests.csv         revision, at, action_id, actor, action_type, target, intent_json, outcome_kind,
                           outcome_code, outcome_json   (one row per request, refusals included: batch 1 B-2c)
<out>/entities.csv         as_of_revision, entity_id, key, entity_type, lifecycle, tags
<out>/state.csv            as_of_revision, entity_id, component_type, payload_json
```

An existing non-empty `<out>` is refused unless `--force` is given. `--force` replaces only the files this
command writes.

### 5.2 Columns and types

- Column types: `int64`, `string`, `bool`, `json` (canonical JSON text). Every column may be null.
- Envelope columns of `events`:
  - `event_id`, `revision`, `at`, `schema_version` — `int64`;
  - `event_type`, `emitted_by` — `string`;
  - `controller_decision` — `int64`;
  - `cause_kind` — one of `action`, `process`, `event`, `system_tick`, `world_genesis`;
  - `cause_id` — `int64`, null for a system tick or genesis;
  - `cause_system` — `string`;
  - `subjects`, `participants` — `string`: space-separated decimal ids, in stored order;
  - `place` — `int64`;
  - `visibility` — `json`;
  - `payload_form` — `json` or `not_json`;
  - `payload_json` — `json`.
- Flattening for `events/<type>.csv`:
  - The payload object's leaves are named by their key path joined with `.`.
  - An entity reference `{entity, entity_type}` becomes two columns, `<path>.entity` (`int64`, parsed
    from the decimal string) and `<path>.entity_type` (`string`).
  - Arrays are one `json` cell.
  - A leaf's type is `int64` if every non-null value is a JSON integer or an **id field**;
    `bool` if every one is a boolean; `string` if every one is a string; otherwise `json`.
  - An **id field** is exactly one of two things (rt2 X4):
    - the `entity` member of an `{entity, entity_type}` reference object;
    - a key in the fixed list `ID_KEYS` in `export.rs`, initially empty, extended only by a reviewed change
      that names the owning pack's field.

    A string that merely looks numeric (a locker code "9106") stays `string`, in every save.
  - Columns are sorted by name.
  - The column set is collected in a first streaming pass, and rows are written in a second (I-3a-5).
  - Payload columns are therefore a property of this save's data. Two saves may differ in optional columns
    (Q-RUT-8). `payload_json` in `events.csv` is always complete.

### 5.3 The content hash (normative; the Python reference implements exactly this)

```text
H = SHA-256 of
    "mineworld-table\0" ‖ "1\0"                               format version
    ‖ for each column: name ‖ "\0" ‖ type ‖ "\0"
    ‖ "\0"                                                     end of header
    ‖ for each row, in ascending primary-key order:
          for each cell: null  → 0x00
                         int64 → 0x01 ‖ decimal ASCII ‖ 0x00
                         bool  → 0x02 ‖ "0" or "1"
                         string or json → 0x03 ‖ u64 big-endian byte length ‖ UTF-8 bytes
          ‖ 0x1E                                               end of row
```

Primary keys:
- `events`: `event_id`.
- `events/<type>`: `event_id`.
- `requests`: `action_id`.
- `entities`: `entity_id`.
- `state`: (`entity_id`, `component_type`).

**Behavioural hash (batch 1 B-5, Q-RUT-17, rt2 X2).** Every events table also carries
`content_sha256_after_genesis`. It applies the same byte rule to the rows with `revision > 1`, with these
changes.

- **Ids rebased, not dropped.** Let G be the last `EventId` recorded at revision 1. Then:
  - `event_id` is written as `event_id − G`;
  - an event-caused row's `cause_id` is written as `cause_id − G` when `cause_id > G`;
  - when `cause_id ≤ G` (the cause is a genesis fact), it is written as the string `genesis:` followed by
    the SHA-256 of that genesis fact's canonical `payload_json`. The genesis facts' payload hashes are
    held in memory: there are O(world) of them.
  - The column becomes `string`.
  - `revision` is dropped. Action ids are unchanged: `run` allocates them from 1, independent of genesis.
- **Order.** Rows are hashed in stream order. Rows sharing one `at` are buffered and sorted by rebased
  `event_id` before hashing. World time never decreases along the log, so the buffer holds one instant's
  facts. In practice that order is already ascending, and the sort guards a writer change.
- **Scope of the claim.** Equality is claimed **per table**. Two arms whose genesis differs (a placebo
  configuration) and whose behaviour is equal get equal behavioural hashes for the fact types whose
  payloads do not embed configuration text or raw `EventId`s. A price notice carrying the currency symbol
  still differs, so `events` as a whole is not claimed equal. A-3b uses `events/spoke`.

### 5.4 CSV

- RFC 4180 with `\n` line endings on every platform.
- The header row holds the column names.
- Null is written as an empty unquoted field. An empty string is written as `""`. The `csv` writer runs with
  `QuoteStyle::Necessary` plus explicit quoting of empty strings. C1 proves that the reference reader keeps
  the difference.

## 6. Acceptance (relations that can fail)

- **A-1 (count).** `events.csv` row count = the fact count `inspect` reports = the `history … facts` line of
  the `run` that made the save. All three are taken from a real Market Town save of 3 days at seed 7.
- **A-2 (cause closure).** For every `events` row:
  - `cause_kind = action` ⇒ `cause_id` ∈ `requests.action_id`;
  - `cause_kind = event` ⇒ `cause_id` < `event_id` and `cause_id` ∈ `events.event_id`;
  - `cause_kind = world_genesis` ⇒ `revision = 1`;
  - every entity id referenced by an `events` row with `revision ≤ snapshot_revision` (in `subjects`,
    `participants`, `place`, or an `*.entity` payload column) is in `entities.entity_id` (rt2 X3).

  This is the same rule as `mineworld inspect` AC-9 (`tools/cli/src/inspect.rs` header), computed
  independently from the exported files.
- **A-3 (superset of the per-person view).**
  - Let U be the union, deduplicated by id, of `perceived --json` over every Person.
  - U ⊆ `events`.
  - For `spoke`, U = `events/spoke` exactly (a `spoke` always has its speaker and listener in the
    audience).
  - At least one fact type exists with rows in `events` and none in U. Batch 1 names
    `nourishment-assigned` (step §2.1 B-2a); its row count in `events` is > 0, and in U it is 0.
- **A-3b (behavioural hash, B-5).** Compare a Market Town run at seed 7 with a copy whose only change is
  the currency symbol:
  - `content_sha256_after_genesis` of `events/spoke` is **equal**;
  - `content_sha256` of `events` **differs**.

  Mutation that must make A-3b FAIL: keeping `event_id` unrebased in the behavioural hash.
- **A-3c (causal structure kept, rt2 X2).** Take one unit-level fixture: two event streams with identical
  `spoke` payloads and instants, in which one reply's `cause_id` points at a different earlier utterance.
  Their behavioural hashes **differ**. Mutation that must make A-3c FAIL: dropping `cause_id` from the
  behavioural hash.
- **A-4 (independent hash).** For every table, the Python reference recomputes `content_sha256` from the CSV
  file and `tables.json` alone, and gets the value `tables.json` states.
- **A-5 (determinism).**
  - Two exports of one save give equal `tables.json` files, apart from the save path as given.
  - Two saves from two runs with the same pack and seed give equal hashes for every table.
  - Seeds 7 and 8 give different `events` hashes.
- **A-6 (memory bound).** A 300-day Market Town save exports with peak resident memory ≤ 256 MiB (release
  build, measured with `/usr/bin/time -l` on macOS). The fact count and wall time are recorded. A run above
  the bound is a FAIL that goes back to design, never a raised bound. This covers every table and both
  hashes. Mutation that A-6 must catch: buffering all `events` rows before hashing or writing. That variant
  is measured at 30 and 300 days, and its peak memory must grow with days while the streaming build's does
  not (rt2 X1).
- **A-7 (loads elsewhere).**
  - `pandas.read_csv` loads every table with the declared types.
  - An R `read.csv` load is recorded if R is present; otherwise it is NOT RUN, with the reason.
- **A-8 (no new authority).** `git diff --stat` touches nothing under `kernel/`, `contracts/`,
  `persistence/`, `server/` or `systems/`.

## 7. Commit plan

### C1 — crate `tools/research`: table model, content hash, CSV writer, dependency records

1. **Goal.** The normative table model and hash of §5.3–§5.4, testable without a save. It is a commit of its
   own because every later table and RU-3b depend on it.
2. **Scope.**
   - New `tools/research/{Cargo.toml, README.md, src/lib.rs, src/table.rs}`.
   - Root `Cargo.toml`: add the member and `[workspace.dependencies]` entries for `sha2` and `csv`, each
     with a comment naming its `DEP-`.
   - `docs/decisions/DEP-<next>.md` (`sha2`) and `DEP-<next+1>.md` (`csv`), numbered at merge time per
     `docs/DECISIONS.md` §3.
   - Regenerate `docs/decisions/INDEX.md`.
   - Non-goal: no save reading.
3. **Implementation.**
   - [ ] `Column { name, ty: ColumnType }` and `Cell` (null, int64, bool, string, json).
   - [ ] **Streaming** `TableWriter::create(path, name, primary_key, columns)`:
     - `push(row)` writes the CSV row and feeds the hasher;
     - `push` asserts that the primary key strictly ascends, and a violation is a named error;
     - `finish() -> TableSummary { rows, content_sha256 }`.
     There is no `Table { rows }` type that holds rows (rt2 X1, X5).
   - [ ] `SortedTable`, for the O(world) tables `entities` and `state` only: it collects, sorts, then
     drives a `TableWriter`.
   - [ ] `BehaviouralHasher`: the rebasing of §5.3 and the one-instant buffer.
   - [ ] A canonical JSON function, with keys sorted recursively (I-3a-6).
   - [ ] Two `DEP-` records: options compared (step §3), the choice, why not our own, the isolating
     interface (named only in `tools/research/src/table.rs`), and the limitation accepted.
4. **Validation.**
   - [ ] Unit: hashes of three tiny tables are checked against literal hex values computed by `python3 -c
     'import hashlib…'` from the §5.3 byte string, with the command recorded beside the test. The tables
     have a null, an empty string, a negative integer and a non-ASCII string. This is the independent
     oracle (test rules §25).
   - [ ] Unit: pushing a smaller or equal key after a larger one is refused (the order assertion).
   - [ ] Unit: `SortedTable` gives the same hash for rows inserted in reverse order.
   - [ ] Unit: A-3c (rebased cause ids keep causal structure), and a genesis-cause token for a fixture with
     G = 5.
   - [ ] Unit: two tables that differ only by null versus `""` in one cell have different hashes, and their
     CSV files differ.
   - [ ] Unit: canonical JSON of `{"b":1,"a":{"d":2,"c":3}}` equals the literal `{"a":{"c":3,"d":2},"b":1}`.
   - [ ] Static: `cargo fmt`, `cargo clippy -p mineworld-research -D warnings`,
     `python3 scripts/check_decision_ids.py`.
5. **Acceptance.** All unit relations hold. Mutations, each of which must turn a test red:
   - removing the order assertion;
   - dropping `cause_id` from the behavioural hash (A-3c);
   - writing null and `""` identically;
   - relying on map order for JSON.
6. **Failure and edge cases.**
   - A duplicate primary key refuses the table, naming the key. It is a defect, never silently kept.
   - A non-UTF-8 string cannot occur (Rust `String`). JSON that is not an object is kept as a `json` cell.
7. **Commands and evidence.** `cargo test -p mineworld-research` (counts and wall time recorded), plus the
   static checks above.
8. **Commit boundary.** A crate and two decision records. No CLI.
   - [ ] Review: compare the hash code with §5.3 byte for byte, and check that the `DEP-` records name every
     rejected option.

### C2 — export: save to tables (two streaming passes)

1. **Goal.** Build `events`, `events/<type>`, `requests`, `entities`, `state` and `tables.json` from a save.
2. **Scope.**
   - `tools/research/src/export.rs`, with a submodule for flattening if it grows past roughly 400 lines.
   - Dependencies on `mineworld-persistence`, `mineworld-contracts` and `mineworld-kernel` (snapshot types
     only).
   - Non-goal: no CLI. The library returns tables and source metadata.
3. **Implementation.**
   - [ ] `open_read_only(save)` checks the manifest's format (refused with `PersistError` on a mismatch, as
     `inspect` does).
   - [ ] Pass 1: `revisions_after(GENESIS-1)` collects each fact type's flattened column set and types.
   - [ ] Pass 2 builds the rows:
     - envelope rows;
     - per-type rows;
     - request rows from `Dispatch` with `Dispatched` or `Fault`.
   - [ ] `latest_snapshot(head)` gives `entities` and `state` with `as_of_revision`.
   - [ ] Per fact type, record the inferred column set and every `schema_version` seen (rt2 X4).
   - [ ] `tables.json` assembly.
4. **Validation.**
   - [ ] Unit:
     - flattening the recorded real `spoke` payload (the `_trial-a-final` line, copied as a fixture under
       `tools/research/tests/fixtures/`) gives the columns `p.listener.entity`, `p.listener.entity_type`,
       `p.speaker.entity`, `p.speaker.entity_type` and `p.utterance`, with the expected types;
     - an array leaf becomes one `json` cell.
   - [ ] Integration (real lifecycle): build the release binary, run Market Town for 3 days at seed 7 with
     `--save`, and export through the library. Relations A-1 and A-2.
5. **Acceptance.** A-1 and A-2 on the real save. Mutations that must make them FAIL:
   - stopping pass 2 one revision early (A-1);
   - labelling `Causation::Event` as `action` (A-2).
6. **Failure and edge cases.**
   - A save of another format is refused.
   - A save being written by a server: the stream is one read transaction (`backend.rs:151-153`). The export
     covers that prefix and `tables.json` states its head.
   - A non-JSON payload gives `payload_form = not_json`, and the row is kept.
   - A save without a snapshot cannot happen (genesis writes one). If it did, the error is a named refusal.
7. **Commands and evidence.** `cargo test -p mineworld-research`. The integration test's run time is
   recorded.
8. **Commit boundary.** The library only.
   - [ ] Review: check every `Outcome` and `WorldInput` variant against its handling (no silent `_ =>`), and
     that A-3's audience-free facts are not filtered anywhere.

### C3 — `mineworld export` and the oracle relations

1. **Goal.** A user-facing command and the relations that compare it with independent instruments.
2. **Scope.**
   - `tools/cli/src/export.rs` (`ExportArgs`, following `perceived::PerceivedArgs`).
   - `main.rs`: one variant and one dispatch arm.
   - `tools/cli/Cargo.toml`: the `mineworld-research` dependency.
   - `tools/cli/tests/export.rs`.
   - `MODULE_SPEC.md` §8.1.
   - Regenerate `docs/reference/cli.md` with `mineworld reference --out docs/reference`.
3. **Implementation.**
   - [ ] Argument parsing.
   - [ ] Refusal of a non-empty `--out` without `--force`.
   - [ ] Write the files.
   - [ ] Print one line per table: `<table> <rows> rows sha256 <hex>`.
   - [ ] Print `warning: state and entities are as of revision S, N revisions before the head H` when
     `lag_revisions > 0` (rt2 X3).
4. **Validation.**
   - [ ] Integration: A-3 against `mineworld perceived --json` run as a subprocess for every Person of
     Market Town.
   - [ ] Integration: A-5 with two fresh saves at seed 7 and one at seed 8.
   - [ ] Integration: A-3b with a scratch copy of Market Town whose `configure/economy.yaml` changes only
     `currency.symbol`.
   - [ ] Integration: `--out` refusal and `--force`.
   - [ ] `cargo test -p mineworld-cli --test reference`, so the regenerated reference matches.
5. **Acceptance.** A-3 and A-5. Mutation that must make A-3 FAIL: filtering facts through `perceived_by`
   for any audience.
6. **Failure and edge cases.**
   - A missing save directory is refused by name.
   - An unwritable `--out` is refused before anything is read.
7. **Commands and evidence.** `cargo test -p mineworld-cli --test export --test reference`, run through
   `with-slot.sh`.
8. **Commit boundary.** The command, its tests and its specification text.
   - [ ] Review: check `main.rs` growth (≤ 10 lines), and that the help text names every table.

### C4 — the Python reference hasher, the memory bound, documentation

1. **Goal.** Make the hash recomputable without MineWorld (A-4, A-7), and measure A-6.
2. **Scope.**
   - `tools/research/reference/content_hash.py` (stdlib only: `csv`, `json`, `hashlib`) with
     `--self-test`.
   - `scripts/ci_layer.py`: add the self-test to the `fast` layer, beside the other `--self-test` scripts.
   - `tools/research/README.md`: how to load the tables in pandas and R, and how to verify a hash.
   - `docs/HEADLESS_INSTALL.md`: one line naming `mineworld export`.
3. **Implementation.**
   - [ ] A reader that parses each CSV with `tables.json`'s types, then computes §5.3.
   - [ ] The self-test checks the three literal tables of C1 by the same literal values.
4. **Validation.**
   - [ ] A-4 on the C3 save. Every table's hash recomputed in Python is equal to the value in
     `tables.json`.
   - [ ] A-7 with pandas from the uv environment. Record whether R is present.
   - [ ] **Gate 2 (A-6):**
     - claim: peak RSS ≤ 256 MiB;
     - owner: real lifecycle;
     - command: `mineworld run worlds/market-town --headless --seed 7 --days 300 --save S`, then
       `/usr/bin/time -l mineworld export --save S --out D`;
     - evidence: max RSS, facts, wall time;
     - counterfactual: a build that collects all facts into a `Vec` before writing shows RSS growing with
       days. Measure it at 30 and 300 days, and record it only if it is cheap.
5. **Acceptance.** A-4, A-6 and A-7 are recorded as PASS, FAIL or NOT RUN with reasons.
6. **Failure and edge cases.** The Python reader refuses a `tables.json` of another format version.
7. **Commands and evidence.** `python3 tools/research/reference/content_hash.py --self-test`,
   `python3 tools/research/reference/content_hash.py D`, and the Gate 2 command above. All numbers go into
   §9 of this document.
8. **Commit boundary.** The reference tool, its self-test wiring and the docs.
   - [ ] Review: check that the Python implementation was written from §5.3, not translated from the Rust
     line by line, and that both handle the empty-string case the same way.

## 8. Test ownership declaration

- **Unit:** hash bytes, canonical JSON, null versus empty string, and flattening (C1, C2).
- **Integration / Gate 2:** a real run → save → export, A-1 … A-5, and the A-6 memory bound.
- **Gate 1:** NOT REQUIRED. No LLM-facing semantics change.
- **Static:** fmt, clippy, `check_decision_ids.py`, `check_doc_headings.py`, and `ruff`/`pyright` if the
  reference script falls under a uv member. It does not: it is a stdlib script, run with `python3`.
- **CI impact:**
  - `tools/research` is a new package, and `mineworld-cli` is selected (C3).
  - Impact selection therefore also runs the Godot lane (dual-platform C-1, unchanged by ruling).
  - `fast` gains one self-test.

## 9. Execution ledger and evidence

Empty until the design is frozen.

## 10. Execution contract (to be filled at freeze)

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld — research-use RU-3a, `mineworld export` |
| PRIMARY DESIGN DOC | this file |
| RELATED / BINDING DOCS | `step-ru-1-3-tooling.md`, `overall.md`, `CLAUDE.md`, `docs/ENGINEERING_STANDARDS.md`, `docs/REUSE_POLICY.md`, `docs/DECISIONS.md` §3 |
| IMPLEMENTATION BASE | `origin/main` at freeze (unresolved until then) |
| APPROVED SCOPE | §2 |
| FROZEN INVARIANTS | I-RUT-1 … I-RUT-6, I-3a-1 … I-3a-6 |
| SEQUENCE | C1 → C4 |
| VALIDATION BUDGET | Targeted tests are unrestricted. Real runs: Market Town ≤ 300 days, release build, through `with-slot.sh`. No local full-workspace suite (`R-LOAD-1`). No model call and no spending. |
| PUBLICATION | push the feature branch and open a PR (operator grant 2026-11-27); never force-push and never push `main` |
| MERGE | primary coordinator, per `CLAUDE.md` §3.4, after red-team review and a planted mutation caught |
| HANDOFF FILE | `.structured-coding/plans/research-use/handoff-ru-3a.md` |
