# PR RU-1 — Run manifest: `run --manifest FILE`, `mineworld reproduce`, and a three-platform check

**Lifecycle:** `DRAFT r2 — rt2 review applied (M1, M2); AWAITING RED-TEAM CONFIRMATION AND OPERATOR FREEZE`. Not frozen; it authorizes no code.
**Parent:** [`step-ru-1-3-tooling.md`](step-ru-1-3-tooling.md) §4 (RU-1); [`overall.md`](overall.md) R-2.1, R-2.3.
R-2.2 is RU-1b (Q-RUT-11).
**Audit base:** `origin/main @ a7559b9d7`.
**Depends on:**
- RU-3a: crate `tools/research`, `sha2`, canonical JSON;
- RU-2a: configuration overrides are inputs.

**Binding questions:** Q-RUT-9, Q-RUT-12, Q-RU1-1 (§2.1).

## 1. Goal

Every headless run can write one JSON manifest. From the manifest alone (plus a checkout of the same
framework version), the run is re-executed and verified: `mineworld reproduce`. The part of the manifest that
must be equal across platforms is separated from the part that describes this machine. AC-8's existing
three-platform instrument proves the separation on macOS, Linux and Windows. This replaces batch 1's
hand-written manifest.

Reproduction on the **same build** is proof. Reproduction on a **different or unrecorded build** is evidence,
not proof: `reproduction` deliberately omits the commit (I-RUT-5), so a difference there could come from the
code as well as from the run. `reproduce` therefore reports which case it is in (I-1-5, rt2 M1).

## 2. Scope and non-goals

**In:**
- `tools/research/src/manifest.rs`: the type, canonical JSON, the pack content hash, the digest, and
  verification of inputs.
- `run --manifest FILE`.
- `mineworld reproduce MANIFEST [--world DIR] [--packs DIR]... [--configure KEY=FILE]...`.
- A refactor of `tools/cli/src/run.rs` so the run returns its outcome to its caller (printing is unchanged).
- `scripts/ci_parity.py`: a `run-manifest` key.
- An `ARC-` record.
- `MODULE_SPEC.md` §8.1 and the generated `docs/reference/cli.md`.

**Not in this PR:**
- LLM provenance (RU-1b).
- Experiments (RU-2b).
- Export hashes inside the manifest. RU-2b adds an `exports` block that names RU-3a's `tables.json` hashes.
- Manifests for `server` runs.
- Any change to the save format or to what `run` prints without `--manifest`.

### 2.1 Q-RU1-1 (operator, with a recommendation)

How does a binary know its commit and whether its tree was dirty (R-2.1)?

**Recommendation:** use `option_env!("MINEWORLD_BUILD_COMMIT")` and `option_env!("MINEWORLD_BUILD_DIRTY")`.
`scripts/package.py` (which already reads the commit, `package.py:610`), the Dockerfile and the CI layers set
them. A build without them records `commit: "unrecorded"`. In every case the manifest also records
`binary_sha256`, the SHA-256 of the running executable, which identifies the build exactly on that platform.

A `build.rs` that runs `git` is rejected for two reasons:
- its dirty flag goes stale, because Cargo does not rerun the script on an unrelated edit;
- it fails where `.git` is absent, as in the Docker build context.

## 3. Invariants

- **I-1-1 Two parts.**
  - `reproduction`, `resolved` and `outcome` hold no host path, no wall-clock time, no instance id and no
    platform name (I-RUT-5).
  - `environment` holds all of those.
  - `digest` is SHA-256 over the canonical JSON of the first three blocks only.
- **I-1-2 Inputs by content.** Every file the run read is named by its SHA-256:
  - the World Pack directory;
  - each Entity Pack or Presentation Pack resolved from a pack root;
  - each configuration override file;
  - the decision list.

  The pack content hash covers every regular file below the pack directory:
  - sorted by `/`-separated relative path;
  - dot directories excluded, as the loader excludes them (`read.rs` step 4d);
  - each entry is `path ‖ 0x00 ‖ u64 BE length ‖ bytes`.

  A symbolic link is refused, never followed.

  Hashes are over bytes. The repository's worlds are LF on every platform (`.gitattributes`
  `* text=auto eol=lf`), but a World Pack kept outside the repository and checked out with CRLF on Windows
  hashes differently from the same pack with LF. That is a true difference of input, and the manifest
  reports it, not hides it (rt2 M2).
- **I-1-3 Compiled packs by identity.** System Packs and Controller Packs compiled into the binary are named
  by id and version (`InstalledSystemRecord` in the save's manifest, `persistence/src/format.rs:39-48`) and by
  `framework_version`. The `environment` records `binary_sha256` and the commit. A changed bundled pack whose
  version was not raised is detected by `outcome`, not by `reproduction`. That limitation is recorded in the
  `ARC-` record.
- **I-1-4 Fact digest.** `outcome.fact_log_sha256` is SHA-256 over every fact's stored encoding in `EventId`
  order. The bytes are the same as those FNV-1a reads in `run.rs` `Fingerprint::add_fact` and `of_save`. The
  existing FNV line is unchanged.
- **I-1-5 Reproduce is fail-closed, with a three-way verdict.** It first prints the manifest's
  `environment.commit` and `binary_sha256` beside the current build's. The verdict is exactly one of:
  - **PASS**: the outcome is equal;
  - **FAIL (same build)**: the outcome differs and both builds are identical, by binary hash or recorded
    commit;
  - **INCONCLUSIVE (different or unrecorded build)**: the outcome differs and the builds differ or cannot be
    compared.

  An equal outcome on a different build is PASS, reported with "different build" beside it.
 `reproduce` verifies every input hash first. A mismatch is refused,
  naming the file or pack and both hashes, before any world is built. It then re-runs in memory and compares
  `outcome`. A difference exits 1, naming the first differing field. It never "updates" the manifest.
- **I-1-6 No behaviour change without the flag.** `run` without `--manifest` prints the same summary.
  `ci_parity.py` records without the new key stay byte-identical. The key is added in its own record section,
  so `compare` of old records is unaffected.

## 4. Source audit

| Read | Finding | Consequence |
| --- | --- | --- |
| `tools/cli/src/run.rs:64-227` | `run(&RunRequest) -> Result<(), String>` prints and returns nothing. `RunRequest` holds world, seed, days, save, roots, pace, stride and decisions. `Tally.history` is FNV over facts. `Fingerprint::of_save` streams a save's facts. | Refactor to `run_world(&RunRequest) -> Result<RunOutcome, String>` (head revision, fact count, FNV, SHA-256), with `run()` printing from it. `RunRequest` gains `configure` (RU-2a). |
| `tools/cli/src/run.rs:278-290` | A created save gets `WorldInstanceId::allocate()`, which comes from time, pid and a counter (`server/src/protocol/summary.rs:38-48`). | The instance id goes in `environment`. `ci_parity.py:376` already pops `instance` for the same reason. |
| `tools/cli/src/decisions.rs:145-150` | `resolve(&pack, &args)?.json(pack.id())` is a document with a `digest`. | `resolved.decisions` = that document, unchanged. |
| `tools/cli/src/interactions.rs:54-100` | The resolved Interaction List is built from the assembled world's genesis configuration facts (`section.configured`), plus classes. | Extract `interaction_document(&WorldPack) -> Value` (no printing), and call it from both `interactions` and the manifest. |
| `tools/cli/src/packs.rs:360` (`resolve`) | It prints every requirement and the pack that met it, with its source. | The manifest takes the same resolution from `worldpack`'s requirement API, without printing. |
| `persistence/src/format.rs:31-48` | `SAVE_FORMAT = 4`; `Manifest { instance, pack, composition }`. | `reproduction.save_format` and `resolved.composition`. |
| `scripts/ci_parity.py` header and :376 | It records every world: `validate`, 300 days in memory, 30 days with `--save` and the save's bytes. `compare` needs Darwin arm64, Linux x86_64 in a container, and Windows x86_64. | The `run-manifest` key is added to the 30-day `--save` step (`--manifest` written to a temporary file; the record keeps `digest` and the canonical JSON of the three blocks). |
| `scripts/package.py:610` | `"commit": git("rev-parse", "HEAD")` | It also exports `MINEWORLD_BUILD_COMMIT` and `MINEWORLD_BUILD_DIRTY` to the `cargo build` it runs (Q-RU1-1). |

## 5. The manifest (version 1)

```json
{
  "manifest_version": 1,
  "reproduction": {
    "command": "run", "framework_version": "0.1.0", "save_format": 4,
    "world": {"id": "market-town", "content_sha256": "…"},
    "requirements": [{"id": "modern-goods", "version": "0.2.0", "type": "entity", "content_sha256": "…"}],
    "configure": [{"key": "conversation", "source": "override", "content_sha256": "…"}],
    "decisions": {"source": "pack|file|none", "content_sha256": "…|null", "seat_models": ["alice=motivated"]},
    "seed": 7, "days": 3, "pace": 900, "stride": 30, "saved": true
  },
  "resolved": {"composition": [["presence", 3], …], "interaction_list": {…}, "decisions": {…}},
  "outcome": {"head_revision": 7948, "facts": 10917, "fact_log_sha256": "…", "fnv1a64": "8bfc7be4ef486b30"},
  "digest": "sha256 of canonical {reproduction, resolved, outcome}",
  "environment": {"os": "macos", "arch": "aarch64", "binary_sha256": "…", "commit": "…|unrecorded",
                  "dirty": "true|false|unrecorded", "instance": "…", "world_path": "…", "pack_roots": ["…"],
                  "configure_paths": {"conversation": "…"}, "decisions_path": "…", "save": "…",
                  "started_utc": "…", "wall_seconds": 1.6}
}
```

`configure` lists **every** configured key, with its source (`pack` or `override`) and the hash of the text
that was read, so an arm's difference is visible without opening a file. The file is canonical JSON on one
line, with keys sorted.

## 6. Acceptance (relations that can fail)

- **A-1 (three platforms).**
  - For every world under `worlds/`, the canonical `{reproduction, resolved, outcome}` written by the 30-day
    `--save` run is byte-equal on macOS, Linux and Windows: `ci_parity.py compare` G-5 over the
    `run-manifest` key.
  - This runs in the PR's one full CI run (the PR changes a CI script), and then at milestones and nightly.
- **A-2 (reproduce).** `mineworld reproduce m.json` on the same machine prints `PASS` and exits 0 for:
  - Market Town at seed 7, 3 days;
  - the same with `--configure conversation=F`;
  - the same with `--decisions D`.
- **A-3 (tamper refused before running).** For each item below, `reproduce` exits non-zero, names the item and
  both hashes, and builds no world (no `run` header line is printed):
  - one byte of `worlds/market-town/configure/needs.yaml` changed in a scratch copy;
  - one byte of a `modern-goods` file changed in a scratch copy of the pack root (Lakeside requires it);
  - one byte of the override file F changed;
  - one byte of the decision list D changed.
- **A-4 (outcome sensitivity).** Editing the manifest's `seed` from 7 to 8 makes `reproduce` exit 1, naming
  `outcome.fact_log_sha256` first. Mutation check: if `reproduce` compared `reproduction` with itself,
  nothing would fail.
- **A-5 (resume equals uninterrupted).** A run killed after day 1 and resumed to day 3 with the same flags
  writes a manifest whose `digest` equals that of an uninterrupted 3-day run. This also checks step-08 HD-7's
  claim through the manifest.
- **A-6 (no-flag parity).** `ci_parity.py record` on base and head, on one platform, is identical except for
  the new key.
- **A-7 (no path or time in the digest).** Running the same 3-day command from two different working
  directories, with the pack copied to two different paths, gives equal `digest` values and different
  `environment` blocks.

## 7. Commit plan

### C1 — `tools/research` manifest model

1. **Goal.** The manifest type, the pack content hash (I-1-2), canonical JSON and the digest (I-1-1), with no
   CLI.
2. **Scope.** `tools/research/src/manifest.rs`, `tools/research/src/content.rs` (directory hash).
3. **Implementation.**
   - [ ] Serde types for §5, with `manifest_version` checked on read.
   - [ ] `pack_content_sha256(dir)`: sorted walk, dot directories skipped, symbolic links refused.
   - [ ] `digest()`.
   - [ ] `verify_inputs(&Manifest, &Locations) -> Result<(), Mismatch>`.
4. **Validation.**
   - [ ] Unit: the directory hash of a three-file fixture is checked against a literal computed by
     `python3` from I-1-2's byte rule (the command is recorded).
   - [ ] Unit: a dot directory does not change the hash, a symbolic link is refused, and renaming a file
     changes the hash.
   - [ ] Unit: the digest ignores every `environment` field. Fuzz each `environment` field to two values;
     the digest is unchanged.
5. **Acceptance.** The unit relations hold. Mutations that must turn a test red:
   - including `environment` in the digest;
   - sorting paths with the platform separator `\`.
6. **Failure and edge cases.**
   - An unreadable file is refused by name.
   - A non-UTF-8 path is refused. A World Pack path is ASCII by loader rule.
7. **Commands and evidence.** `cargo test -p mineworld-research`.
8. **Commit boundary.** The model only.
   - [ ] Review: compare the walk order and the byte layout with I-1-2 on paper.

### C2 — `run` returns its outcome, and `--manifest`

1. **Goal.** Make the outcome available without parsing stdout, and write the manifest.
2. **Scope.**
   - `tools/cli/src/run.rs`: `run_world` and `RunOutcome`. `Tally` adds SHA-256 beside FNV, over the same
     bytes.
   - `tools/cli/src/interactions.rs`: extract `interaction_document`.
   - `tools/cli/src/manifest_cmd.rs`: build the manifest from the request, the pack, the resolved decisions
     and the outcome.
   - `main.rs`: one `--manifest` argument on `Run`.
3. **Implementation.**
   - [ ] The refactor, with no change to printed text.
   - [ ] Collect the input content hashes: world, resolved requirements, configure sources (RU-2a's
     effective source record) and the decision file.
   - [ ] Write the manifest atomically: a temporary file, then rename.
4. **Validation.**
   - [ ] Integration: A-5 and A-7.
   - [ ] Integration: the summary is byte-identical with and without `--manifest`, apart from the absent
     file.
5. **Acceptance.** A-5 and A-7. Mutation that must make A-7 FAIL: putting `world_path` in `reproduction`.
6. **Failure and edge cases.**
   - A run that fails writes no manifest.
   - An existing manifest file is replaced only after the run succeeds.
   - A run whose effective decisions name an `lm` seat records the resolved fallback chain, as
     `decisions --json` already does. LLM provenance itself waits for RU-1b.
7. **Commands and evidence.** `cargo test -p mineworld-cli --test run_manifest`, through `with-slot.sh`.
8. **Commit boundary.** `run` and the writer.
   - [ ] Review: check every `println!` in `run.rs` is still reached in the same order, with the same text.

### C3 — `mineworld reproduce`

1. **Goal.** Re-execute from the manifest and compare (I-1-5).
2. **Scope.** `tools/cli/src/reproduce.rs`, plus one `main.rs` variant.
3. **Implementation.**
   - [ ] Read the manifest.
   - [ ] Resolve locations: the manifest's `environment` paths unless relocated by flags.
   - [ ] `verify_inputs`, then `run_world` in memory with the recorded parameters.
   - [ ] Compare `outcome`, print the build comparison, then the three-way verdict of I-1-5 and the first
     differing field.
4. **Validation.**
   - [ ] Integration: A-2, A-3 and A-4.
5. **Acceptance.** A-2 … A-4. Mutation that must make A-3 FAIL: skipping `verify_inputs` for Entity Packs
   resolved from roots. The INCONCLUSIVE verdict is shown by changing the manifest's
   `binary_sha256` and `commit` and editing `seed`: the result is INCONCLUSIVE, not FAIL.
6. **Failure and edge cases.**
   - A manifest of another version is refused.
   - A missing input path is refused, naming the flag that relocates it.
   - A manifest from a newer framework version is refused, naming both versions.
7. **Commands and evidence.** `cargo test -p mineworld-cli --test run_manifest`.
8. **Commit boundary.** The command.
   - [ ] Review: check the order of operations. No world may be built before every hash is checked.

### C4 — three-platform proof, documents

1. **Goal.** Meet A-1 and A-6 with the AC-8 instrument, and record the decision.
2. **Scope.**
   - `scripts/ci_parity.py` (`record` writes the `run-manifest` key; `--self-test` covers it).
   - `scripts/package.py` and `Dockerfile`: export the build commit variables (Q-RU1-1).
   - `docs/decisions/ARC-<next>.md` ("A run manifest separates what must reproduce from where it ran").
   - `MODULE_SPEC.md` §8.1 and the generated `docs/reference/cli.md`.
3. **Implementation.**
   - [ ] The new key.
   - [ ] The self-test cases: present, absent, and unequal across two synthetic platforms.
   - [ ] The documents.
4. **Validation.**
   - [ ] `python3 scripts/ci_parity.py --self-test`.
   - [ ] A-6 locally on macOS.
   - [ ] **A-1 in CI**: the PR's one full run on its final head. Its `ac8` job compares the three platforms.
     Record its run id and the verdict, PASS, FAIL or INCONCLUSIVE, from the job log, not from its exit code.
5. **Acceptance.** A-1 and A-6.
6. **Failure and edge cases.**
   - A platform whose manifest differs is a FAIL. Diagnose it with `ci_parity.py diff`, never by excluding
     the field.
   - A field proven to be platform-dependent goes back to design (I-1-1), not into `environment`
     unreviewed.
7. **Commands and evidence.** The above, plus the CI run id.
8. **Commit boundary.** CI scripts and documents.
   - [ ] Review: check that every `reproduction` field is derived from inputs (I-RUT-5), one by one.

## 8. Test ownership declaration

- **Unit:** directory hash, canonical JSON, digest exclusion, version refusal.
- **Integration / Gate 2:** real runs for A-2 … A-5 and A-7; CI's three-platform record for A-1.
- **Gate 1:** NOT REQUIRED.
- **CI:**
  - The PR changes `scripts/ci_parity.py`, so it gets a full run on its final head (CI ruling 2026-11-27).
  - It is not labelled `milestone`.

## 9. Execution ledger and evidence

Empty until the design is frozen.

## 10. Execution contract

As in [`pr-ru-3a-export.md`](pr-ru-3a-export.md) §10, with these values:

- **Invariants:** I-RUT-1 … I-RUT-6 and I-1-1 … I-1-6.
- **Base:** `main` after RU-3a and RU-2a have merged.
- **Handoff file:** `handoff-ru-1.md`.
