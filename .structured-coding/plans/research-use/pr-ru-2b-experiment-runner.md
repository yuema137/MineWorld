# PR RU-2b — `mineworld experiment`: one file, arms by configuration, common seeds, a run list, resume

**Lifecycle:** `DRAFT r2 — rt2 review applied (E1–E3, seed nit); AWAITING RED-TEAM CONFIRMATION AND OPERATOR FREEZE`. Not frozen; it authorizes no code.
**Parent:** [`step-ru-1-3-tooling.md`](step-ru-1-3-tooling.md) §4 (RU-2b); [`overall.md`](overall.md) R-1.1 … R-1.5.
**Audit base:** `origin/main @ a7559b9d7`.
**Depends on:**
- RU-2a: `--configure`;
- RU-1: `--manifest`, `reproduce`, `tools/research`;
- RU-3a: `export`.

**Binding questions:** Q-RUT-3 (L4 arms are separate base packs), Q-RUT-4 (merge patch), Q-RUT-5′ (content
seeds stated in every file), Q-RUT-6 (seed rule), Q-RUT-9 (crate).

## 1. Goal

A researcher writes one YAML file: base World Pack, arms, replicates, seeds, horizon, exports. Then:
- `mineworld experiment plan` validates every arm and writes the expanded run list;
- `run` executes it, in parallel if asked;
- after any interruption, `run` again finishes it without redoing verified work;
- the result is a directory of ordinary runs, each with its manifest and export, plus one index table.

Nothing here simulates. Every run is a child `mineworld run --headless` of an ordinary pack (I-RUT-2).

## 2. Scope and non-goals

**In:**
- `tools/research/src/experiment/{file.rs, plan.rs, seeds.rs, merge.rs, execute.rs, verify.rs}`.
- `mineworld experiment plan|run|status FILE [--out DIR] [--jobs N]`.
- One writer per save, enforced in `persistence` for `run` and `server` alike (§5.5), with an `ARC-` record.
- An `ARC-` record for the experiment format.
- `json-patch` promoted from a dev-dependency of `mineworld-cli` to a dependency of `tools/research`, which
  the binary links. Its Cargo comment (`tools/cli/Cargo.toml:84-86`, citing `DEP-15`) says the crate is
  "never a dependency of the server or the binary", so C1 appends a **dated `DEP-15` note**, and updates the
  comment, amending that sentence: the RFC 7396 `merge` function is used by the
  experiment runner, in `tools/research/src/experiment/merge.rs` only, and the server still does not
  depend on it (rt2 E3).
- An example experiment under `tools/research/examples/` (the #678 range sweep).
- `MODULE_SPEC.md` §8.1 and the generated reference.

**Not in this PR:**
- statistics or a panel;
- remote or cluster execution;
- LLM arms (RU-1b);
- Parquet (RU-3b);
- adaptive designs, samplers (SALib rows enter as an explicit list), or early stopping;
- any change to `run`'s or `server`'s semantics beyond the writer lock.

## 3. The experiment file (version 1; strict, unknown keys refused)

```yaml
experiment: conversation-range          # an id; also the default output folder name
version: 1
world: ../../worlds/market-town          # base World Pack, relative to this file
packs: [../../entities]                  # pack roots, as --packs
days: 3
pace: 900                                # optional; run's default otherwise
seeds:
  master: 7                              # derived seeds by Q-RUT-6; or `list: [7, 8, 9, 10, 11]`
  replicates: 5
  content: [happenings.seed]             # REQUIRED (Q-RUT-5′), may be []: section.path leaves that vary per replicate
arms:                                    # explicit list; the first is the reference by convention only
  - name: baseline
  - name: cafe-ban
    configure:
      conversation: {file: arms/cafe-ban.yaml}      # whole-file replacement
  - name: l4-no-relationships
    world: ../../worlds/market-town-norel             # Q-RUT-3: an L4 arm is its own base pack
grid:                                    # optional: crossed with every listed arm
  range:
    configure: conversation
    path: range
    values: [1500, 3000, 6000, 12000]
decisions:                               # optional, per arm or top level: {file: …} or {merge: {…}}
  merge: {models: {rule: {parameters: {}}}}
exports: [events, requests, entities, state]     # RU-3a tables, per run; [] for none
saves: keep                              # or drop-after-export (Q-RUT-16; batch 1 B-4: a 300-day save is about 1.5 GB)
stride: 30                               # optional, passed to run (a scaled world needs e.g. 100; B-3)
```

Rules:
- **Override form.** `configure.<key>` is `{file: PATH}` or `{merge: MAPPING}`. A merge is an RFC 7396
  merge patch over the base pack's `configure/<key>.yaml`, or over `{}` if the key is not configured. A grid
  factor is a merge patch on one `path`.
- **Arm names.** A grid arm's name is `<listed-arm>,<factor>=<value>,…`, in factor declaration order. The
  directory slug is lowercase `[a-z0-9.=,-]`, and two arms with the same slug are refused.
- **Expansion order.** Listed arms in file order × grid product in factor order × replicates 1..R. This
  order is the run list's order.
- **Seeds.** Every arm uses the same seed list (common random numbers), unless an arm states its own
  `seeds:`.
  - `seeds.content` is **required** (Q-RUT-5′). It may be `[]`. A file without it is refused, naming the
    key.
  - Each listed path receives `seed(r, path)` (Q-RUT-6, derived per path) through a merge patch on that
    section. If the arm already sets that path, the experiment is refused (ambiguous).
  - `plan` lists, and records in `plan.json`, **every configured leaf named `seed`** in every arm's World Pack
    that the experiment holds fixed, with its value. For example: "`weather.seed = 19` fixed for all 150
    runs".
- **L4 arms are audited (rt2 E2).** For every arm with its own `world:`, `plan` compares that pack with
  the base pack file by file, by content hash. It records in `plan.json`, and prints, every added, removed
  and changed file. An unintended difference in an unrelated file is then visible before any run.

## 4. Invariants

- **I-2b-1 Validate all before any.** `plan` and `run` build every distinct arm's effective inputs, then read
  each through `read_with_overrides` and resolve its decisions. Each check is equivalent to `mineworld
  validate` plus `mineworld decisions` with the same flags. Any refusal refuses the experiment, naming the
  arm, the key and the bound. In that case nothing under `<out>/runs/` is created.
- **I-2b-2 Inputs are files.** Every merge result is written to `<out>/arms/<slug>/configure/<key>.yaml` or
  `decisions.yaml`, as canonical JSON (JSON is YAML; the loader reads it through `serde-saphyr`). These are
  the files passed as `--configure` and `--decisions`. An arm's run can therefore be re-run by hand with the
  command line in its `run.json`.
- **I-2b-3 Plan identity.**
  - `plan.json` holds, for each run: the experiment file's SHA-256, every arm's input hashes, and the run
    list (id, arm, replicate, seed, content seeds, exact argv without the binary path).
  - `plan_sha256` covers all of it.
  - `run` on an existing `<out>` with a different `plan_sha256` is refused. It is never merged.
- **I-2b-4 Done means verified.** A run counts as done only if all of the following hold:
  - its `manifest.json` parses;
  - its `digest` recomputes;
  - its `outcome.fact_log_sha256` equals a fresh stream of its save;
  - its `reproduction` block matches the plan's argv inputs (seed, days, input hashes);
  - each requested export's `tables.json` hashes recompute from the files.

  With `saves: drop-after-export`, the save is deleted only after the manifest and the export are verified.
  Such a run is done on its manifest `digest` and its export hashes alone, and `index.json` marks that
  weaker verification per run (Q-RUT-16).
  Anything else is not done. A run with a save but no valid manifest is resumed by the same `run` command
  (RU-1 A-5: a resume equals an uninterrupted run). Its partial export is deleted and redone.
- **I-2b-5 One writer per save.** A child that cannot take its save's writer lock exits with a named error.
  The runner reports that run as `busy`, never as done, and exits non-zero after the others finish.
- **I-2b-6 No result from the runner's own state.** `index.csv` is built from the verified runs' manifests and
  `tables.json` only, never from in-memory bookkeeping, so a resumed experiment's index equals an
  uninterrupted one's.

## 5. Design notes

### 5.1 Output layout

```text
<out>/experiment.yaml    copy of the file as read
<out>/plan.json          the run list and plan_sha256
<out>/arms/<slug>/       materialized configure/*.yaml and decisions.yaml
<out>/runs/<slug>/r01/   run.json (argv, seed), run.log, save/, manifest.json, export/
<out>/index.csv          one row per run: run_id, arm, replicate, seed, one column per grid factor,
                         manifest digest, fact_log_sha256, and one sha256 column per exported table
<out>/index.json         index.csv's columns, types and content_sha256 (RU-3a's hash rule)
```

### 5.2 Execution

- Children are `std::env::current_exe()` processes: `run … --save runs/<id>/save --manifest
  runs/<id>/manifest.json`, then `export --save … --out runs/<id>/export`.
- Up to `--jobs N` run at once (default 1). Each is a plain `std::process::Child` on a thread. No async
  runtime.
- Children's stdout and stderr go to `run.log`.
- Each child gets its own process, so `WorldInstanceId`'s process-local counter and any global state cannot
  couple runs.

### 5.3 Status

`experiment status` prints counts of done, incomplete, busy and pending runs, and the first failing run's log
tail. It writes nothing.

### 5.4 Ctrl-C

Ctrl-C reaches the whole foreground process group, so running children stop the same way a `run` does today
(its save is crash-consistent). The runner exits non-zero after the children exit.

### 5.5 Writer lock (in `persistence`, for every writer: rt2 E1)

**Owner.** `persistence` owns the save, so it owns the rule that a save has one writer.
- `SqliteBackend::create(dir, …)` and a new `SqliteBackend::open_for_write(dir, …)` take `dir/writer.lock`
  with `std::fs::File::try_lock` (stable since Rust 1.89; the workspace pins 1.97.1). The backend holds the
  lock for its lifetime and releases it on drop.
- If the lock is held, the call refuses with `PersistError::SaveBusy { path }`, "another process is writing
  this save".
- `SqliteBackend::open` stays the **reader** constructor and takes no lock, so readers keep working beside a
  live writer (`tools/cli/src/history.rs` relies on this for the server's `perceived` backfill).

**Callers that change to the writer constructor:**
- `run` resume (`tools/cli/src/run.rs:363`);
- `server` resume (`tools/cli/src/serve.rs:512`);
- the two `create` call sites (`run.rs:347`, `serve.rs:543`) are covered by `create` itself.

**Callers that stay readers:** `inspect`, `perceived`, `biography`, `replay` (`main.rs:923`, which verifies
and never commits), `run`'s own post-run `Fingerprint::of_save` (`run.rs:530`), and every test that only
reads.

**Why.** A runner killed alone (`kill -9`) leaves its children running. A resume then gets `SaveBusy` for
those runs instead of double-writing a save. `server --save` is protected by the same rule in the same PR.

**The extra file.** `writer.lock` stays in the save directory after the writer exits (it is empty). C1
confirms that it is tolerated by:
- `inspect`, `perceived` and `replay`, which open `world.sqlite` by name;
- `scripts/check_scratch.py`, which judges scratch directories, not save contents;
- `ci_parity.py`, which hashes SQLite tables;
- the Windows save-move tests (step-12 §17.14).

An `ARC-` record ("one writer per save, enforced by persistence") is part of C1.

## 6. Acceptance (relations that can fail)

- **A-1 (expansion).**
  - 3 listed arms × 5 replicates (`seeds.master: 7`) gives 15 runs in the documented order.
  - Each seed equals the Q-RUT-6 literal, computed independently by `python3 hashlib` and recorded in the
    test.
  - Arm-independent: replicate r has one seed in every arm.
- **A-2 (fail closed).** One arm with `conversation.range` outside its bound refuses `plan` and `run`, naming
  the arm, `conversation` and the bound. `<out>/runs/` does not exist afterwards.
- **A-3 (kill and resume).**
  - Start a 15-run experiment of Market Town, 2 days, `--jobs 2`.
  - Once 3 to 10 runs are done, kill the runner's process group: SIGKILL on Unix, `TerminateProcess` on
    the job on Windows (the Windows half may be NOT RUN locally, with the reason).
  - Run it again: it completes, and re-executes no run that was done (each done run's `manifest.json` mtime
    and inode are unchanged).
  - The final `index.csv` content hash **equals** that of the same experiment run uninterrupted into
    another directory.
- **A-4 (runner killed alone).** Kill only the runner, start `run` again at once, and the orphaned children
  still hold their locks: those runs are reported `busy`, and nothing else is corrupted. Once the orphans
  exit, `run` again completes, and A-3's equality holds.
- **A-5 (negative control).** An arm changing only the currency symbol (`economy` configuration) gives an
  `events/spoke` hash **equal** to the baseline's for every replicate. Its `events` hash **differs**,
  because configuration is a genesis fact. The #678 measurement (byte-identical `spoke` rows) is
  reproduced by the tool.
- **A-6 (dose effect visible).**
  - The 4-level range grid produces 4 distinct `events/spoke` hashes at seed r1.
  - Each arm's `mineworld interactions --configure …` shows its range (manipulation check, #678 §5 item 1).
  - The tool does not judge effect size.
- **A-7 (plan identity).** Editing one value in the experiment file and running `run` on the same `<out>`
  is refused, naming `plan_sha256`. Two `plan` invocations of the same file write byte-identical
  `plan.json`.
- **A-8 (portable).** The index's `fact_log_sha256` column for the 15-run experiment is equal on a second
  operating system. This runs on CI's `windows-2025` runner through a test target the `platforms` layer
  already runs, or is recorded NOT RUN with the reason. It is required before RM-1, not for this PR's merge.
- **A-9 (fixed seeds visible, Q-RUT-5′).**
  - With `seeds.content: []`, `plan` prints and records `happenings.seed = 7` and `weather.seed = 19` as fixed
    for all runs.
  - With `seeds.content: [happenings.seed]`, only `weather.seed` is listed as fixed, and the 5 replicates
    get 5 distinct `happenings` seeds, each equal to the `seed(r, "happenings.seed")` literal.
  - Mutation that must make A-9 FAIL: listing only the configure files the experiment overrides.
- **A-10 (L4 drift visible, rt2 E2).** An L4 arm whose pack differs from the base in the removed System and
  its sections, **and** in one unrelated file (a changed comment in `configure/needs.yaml`), is reported with
  both differences in `plan.json` and on stdout.

## 7. Commit plan

### C1 — experiment file, merge, seeds, writer lock

1. **Goal.** The deterministic, local parts, plus the lock that makes resume safe.
2. **Scope.**
   - `experiment/file.rs` (strict serde types), `merge.rs` (RFC 7396 through `json_patch::merge`),
     `seeds.rs`.
   - `persistence/src/sqlite.rs` (`create` locks, the new `open_for_write`, `PersistError::SaveBusy`), and
     the writer call sites `tools/cli/src/run.rs:363` and `tools/cli/src/serve.rs:512` (§5.5).
   - `tools/research/Cargo.toml`: `json-patch`. `docs/decisions/DEP-15.md`: a dated note. The
     `tools/cli/Cargo.toml` comment is updated.
   - `docs/decisions/ARC-<next>.md`: one writer per save.
3. **Implementation.**
   - [ ] File types, with unknown keys refused and paths relative to the file.
   - [ ] Merge into canonical JSON.
   - [ ] The Q-RUT-6 seed function.
   - [ ] Lock in `persistence` per §5.5. The backend holds the `File` and drops it with the backend.
   - [ ] `seeds.content` required; `seed(r, path)` per Q-RUT-6.
4. **Validation.**
   - [ ] Unit: seeds are checked against literal values from `hashlib`.
   - [ ] Unit: merge with RFC 7396 appendix A's examples as literals.
   - [ ] Unit: a file with an unknown key, two arms with one slug, or a content path set by an arm is
     refused.
   - [ ] Integration: two `run --save S` at once: the second exits non-zero with `SaveBusy`. The same for
     `server --save S` while a `run` holds S, and for `run` while a `server` holds it.
   - [ ] Integration: `inspect`, `perceived` and `replay` of S succeed while a writer holds S, and after
     it exits with `writer.lock` left behind. `check_scratch.py` passes on the test scratch.
   - [ ] Check that `ci_parity.py record` output is unchanged by the lock file (A-6 of RU-1, re-run).
5. **Acceptance.** As in item 4. Mutation that must turn a test red: putting the arm index in the seed hash.
6. **Failure and edge cases.**
   - A filesystem without advisory locks: `try_lock` returns `Unsupported`, and the writer constructor
     refuses with that reason rather than continuing unlocked.
   - A file without `seeds.content` is refused, naming the key.
7. **Commands and evidence.** `cargo test -p mineworld-research`; `cargo test -p mineworld-cli --test
   run_lock`.
8. **Commit boundary.** Local logic and the lock.
   - [ ] Review: check the lock is released on every exit path, including errors and panics. Check that every
     writing call site uses the writer constructor (`git grep "SqliteBackend::open("` reviewed one by one)
     and no reader does.

### C2 — plan: expansion, materialized arms, validation before any run

1. **Goal.** I-2b-1 … I-2b-3, A-1, A-2, A-7, A-9 and A-10.
2. **Scope.** `experiment/plan.rs`, `tools/cli/src/experiment.rs` (`plan` subcommand).
3. **Implementation.**
   - [ ] Expand the run list.
   - [ ] Materialize arm inputs.
   - [ ] Validate each distinct arm in-process, by the same functions `validate` and `decisions` call.
   - [ ] Write `plan.json` last.
4. **Validation.**
   - [ ] Integration: A-1, A-2, A-7, A-9 and A-10 on Market Town and a scratch L4 copy.
5. **Acceptance.** A-1, A-2 and A-7. Mutation that must make A-2 FAIL: validating lazily per run.
6. **Failure and edge cases.**
   - A missing base pack is refused before expansion.
   - An L4 arm's pack is validated like the base pack.
   - A grid factor whose `configure` key is not enabled in an arm's world is refused for that arm, by name.
7. **Commands and evidence.** `cargo test -p mineworld-cli --test experiment`.
8. **Commit boundary.** Planning only; nothing executes.
   - [ ] Review: walk the expansion order against §3's rules, and check no `HashMap` iteration reaches
     `plan.json`.

### C3 — run, verify, resume, index

1. **Goal.** I-2b-4 … I-2b-6, A-3 … A-6.
2. **Scope.**
   - `experiment/execute.rs` and `verify.rs`.
   - The `run` and `status` subcommands.
   - The `index.csv` and `index.json` writer, which reuses RU-3a's table model.
3. **Implementation.**
   - [ ] Worker pool.
   - [ ] A child per run, then an export child.
   - [ ] `verify_done`.
   - [ ] Resume.
   - [ ] Build the index from the verified files.
   - [ ] `status`.
4. **Validation.**
   - [ ] **Gate 2 (real lifecycle):** A-3 and A-4, with real process kills. Bounded: Market Town, 2 days,
     15 runs, `--jobs 2`, ≤ 10 minutes wall time, through `with-slot.sh`.
   - [ ] Integration: A-5 and A-6.
5. **Acceptance.** A-3 … A-6. Mutations that must make a relation FAIL:
   - `verify_done` accepting a manifest without recomputing the save digest (A-3: truncate one done run's
     save, and resume must redo it);
   - building the index from in-memory state (A-3 equality after resume).
6. **Failure and edge cases.**
   - A child that exits non-zero leaves its run incomplete with its log. The runner continues the others,
     then exits non-zero and names the run.
   - A full disk is reported as the child's error.
   - An export failure leaves the run incomplete.
7. **Commands and evidence.** `cargo test -p mineworld-cli --test experiment -- --ignored` for the Gate 2 kill
   test. It is ignored by default because it spawns 15 runs. It runs in an existing layer, decided at freeze
   with the CI owner. The wall time is recorded.
8. **Commit boundary.** Execution.
   - [ ] Review: check every path that marks a run done goes through `verify_done`, and every child is
     waited on before the runner exits.

### C4 — example, decision record, specification

1. **Goal.** Make the format citable and show it on #678's range sweep.
2. **Scope.**
   - `tools/research/examples/conversation-range/{experiment.yaml, arms/cafe-ban.yaml}`.
   - `docs/decisions/ARC-<next>.md` (experiment format: the borrowed semantics, merge patch, seed rule, the
     rejected options of step §3).
   - `MODULE_SPEC.md` §8.1 and the generated `docs/reference/cli.md`.
   - `tools/research/README.md`.
3. **Implementation.**
   - [ ] Write the files.
   - [ ] `check_decision_ids.py --write-index`.
4. **Validation.**
   - [ ] `mineworld experiment plan tools/research/examples/conversation-range/experiment.yaml` succeeds in
     the test.
   - [ ] The doc checks pass.
5. **Acceptance.** The example plans and validates, and the record names every rejected option.
6. **Failure and edge cases.** N/A, documentation.
7. **Commands and evidence.** As in item 4.
8. **Commit boundary.** Documentation and example.
   - [ ] Review: check the example uses only configuration (no YAML patch of entity data, Q-RU-2).

## 8. Test ownership declaration

- **Unit:** file parsing, merge, seeds, expansion order, slug uniqueness.
- **Integration:** plan validation and refusals, negative control, dose.
- **Gate 2:** real kill and resume, and the orphaned-child lock.
- **Gate 1:** NOT REQUIRED.
- **CI:**
  - `mineworld-cli` is selected, so the Godot lane runs too (dual-platform C-1).
  - The ignored kill test is assigned to a layer at freeze.
  - No `milestone` label.

## 9. Execution ledger and evidence

Empty until the design is frozen.

## 10. Execution contract

As in [`pr-ru-3a-export.md`](pr-ru-3a-export.md) §10, with these values:

- **Invariants:** I-RUT-1 … I-RUT-6 and I-2b-1 … I-2b-6.
- **Base:** `main` after RU-1 has merged.
- **Handoff file:** `handoff-ru-2b.md`.
- **Validation budget:** the Gate 2 kill test is at most 10 minutes per run and at most 3 attempts.
