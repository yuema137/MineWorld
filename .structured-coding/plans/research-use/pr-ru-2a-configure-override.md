# PR RU-2a — `--configure KEY=FILE`: a run-level Interaction List section in place of the pack's file

**Lifecycle:** `DRAFT r2 — rt2 nits applied; AWAITING RED-TEAM CONFIRMATION AND OPERATOR FREEZE`. Not frozen; it authorizes no code.
**Parent:** [`step-ru-1-3-tooling.md`](step-ru-1-3-tooling.md) §4 (RU-2a), Q-RUT-2; [`overall.md`](overall.md) R-1.2 (a).
**Audit base:** `origin/main @ a7559b9d7`.
**Requirement sources:**
- experiment batch 1, gap E-1 (step §2);
- simulation-demo audit #678 §6 item 5: "A run-level section override, in the manner of `--decisions`, so that
  a lever does not require copying the World Pack".

## 1. Goal

Let one invocation configure a System Pack from a file outside the World Pack, with exactly the validation,
seeding and resume checks that the pack's own `configure/KEY.yaml` gets. A batch-2 arm then becomes a flag,
not a copied pack. It is shared-skeleton behaviour (`ARC-378`). It is not research-specific: a game host can
use it the same way.

## 2. Scope and non-goals

**In:**
- `worldpack`: a typed set of configuration overrides that the reader accepts.
- CLI: one flattened argument group, `--configure KEY=FILE` (repeatable), on `run`, `validate`,
  `interactions`, `decisions`, `replay` and `server`.
- `MODULE_SPEC.md` §4.2 and §8.1.
- The generated `docs/reference/cli.md`.
- An `ARC-` record.

**Not in this PR:**
- Merge patches and sweeps (RU-2b writes ordinary files and passes them here).
- Overriding entity data (people, places, items: Q-RU-2 rules it out).
- Enabling or disabling System Packs (Q-RUT-3).
- Overriding `world.yaml`.
- Framework keys (`classes`, `packages`): refused in this PR, so that an arm cannot change the licence
  policy or the class scheme by flag.

**Unchanged:**
- with no `--configure`, every command's behaviour and output is byte for byte what it was (AC-8 records
  unchanged);
- the save format;
- the kernel and contracts.

## 3. Invariants

- **I-2a-1 Same path.** An override's text is decoded by the same owner decoder
  (`owner.decode_configuration`, `worldpack/src/configure.rs:167-169`), checked against the same classes
  and bounds, and seeded into the same genesis facts as a pack file. Nothing gets around validation.
- **I-2a-2 Equivalence.** For any pack P, key K and file F, the following two are the same:
  - a run of P with `--configure K=F`;
  - a run of a copy of P with `configure/K.yaml := F`, and K listed in `configure:` if it was not listed.

  They give the same facts.
- **I-2a-3 Recorded.** An override reaches world state only through genesis configuration facts, so the
  fact log and the fingerprint record it.
- **I-2a-4 Resume consistency.** A resume or replay whose effective configuration differs from the save's
  genesis is refused by the existing drift check (`worldpack/src/configure.rs:581` `check_configuration`; `run.rs`
  `Begun::new` calls it). The flag is "never saved" in the same sense as `--decisions`: a resume must be
  given it again, and is refused if it is not.
- **I-2a-5 Allowed keys.** K must be an enabled, configurable System Pack of the world (rule 4c of
  `read.rs`). If K is not in `configure:`, the override appends it after the listed keys. It is refused by
  name if:
  - K is a framework key;
  - K is a system that is not enabled;
  - K is a system that is not configurable;
  - K is given twice.
- **I-2a-6 Attachments.** A `data/` path that an override names resolves under the World Pack root, exactly
  as it would from the pack's file (`configure.rs:212-231`). The override file's own directory is not a
  data root. That keeps the pack the unit of data.

## 4. Source audit

| Read | Finding | Consequence |
| --- | --- | --- |
| `worldpack/src/read.rs:192-330` | `read_with(root, roots)`: manifest, requirements, then `configure::read(&root, &manifest.configure, &systems)` at :227, then data, content and `check_references`. | Overrides enter at :227. `read_with` keeps its signature. A new `read_with_overrides(root, roots, &ConfigureOverrides)` is the general form, and `read_with` calls it with an empty set. The 17 non-test callers (`git grep 'read_with('`) are untouched. |
| `worldpack/src/configure.rs:160-188` | `read(root, keys, systems)`: `resolve_keys`, `classes`, `read_files(root, &owners, decode)`, `check_nothing_undeclared`, `check_requires`, `check_default_requires`, attachments, `check`. | `read_files` takes each file through `file(root, key)` (:60). An override replaces that one source of text. `resolve_keys` gains the appended keys. `check_nothing_undeclared` is unchanged (it checks the pack's own directory). |
| `worldpack/src/configure.rs` header | Configurations are seeded as genesis facts and compared at resume. | I-2a-3 and I-2a-4 need no new mechanism. |
| `tools/cli/src/main.rs:466-500` | `PackDirs` and `DecisionFlags` are flattened `clap::Args` groups, each with a conversion method. | A `ConfigureFlags` group follows the same pattern, declared in a module, not inline. |
| `tools/cli/src/main.rs:855, 922`, `run.rs:102`, `interactions.rs:55`, `decisions.rs:146`, `serve.rs:192` | Every one reads the pack through `read_with`. | Each changes from `read_with(world, &roots)` to `read_with_overrides(world, &roots, &configure)`. |
| `worlds/market-town/world.yaml`, `configure/` | `conversation` is enabled but not configured (the audit's copies added it to `configure:`). | Integration case: an appended key. |
| #678 §2 | The range 1 500 / 3 000 / 6 000 / 12 000 arms and the café-ban arm were built as copies, with measured `spoke` counts. | V-2's equivalence oracle uses the same lever. |

## 5. Acceptance (relations that can fail)

- **A-1 (equivalence, I-2a-2).** The following two runs give **equal** fingerprints and equal `spoke` content:
  - Market Town at seed 7, 3 days, `--configure conversation=F`, where F sets `range: 1500`;
  - a scratch copy of Market Town with F as `configure/conversation.yaml` and `conversation` appended to
    `configure:`.

  Both fingerprints **differ** from the baseline's. The fingerprint is the `history` line; the content is
  RU-3a's `events/spoke` hash once RU-3a has merged, and otherwise the sorted `spoke` lines of `inspect
  --last`.
- **A-1b (equivalence, more cases; rt2 nit).** The same equality holds:
  - for **replacing an already listed key**: `--configure happenings=H` with `seed: 8`, against a copy whose
    `configure/happenings.yaml` has `seed: 8`;
  - for **a key whose configuration names a `data/` attachment**: `--configure weather=W`, a copy of
    Market Town's `weather.yaml` with `seed: 20`, whose `record.data` still resolves under the pack root
    (I-2a-6), against the copy with the same file.

  Each pair must have an equal fingerprint. The `happenings` pair must also differ from the baseline. The
  `weather` pair need not: with `source: record` the seed draws only the days the record lacks, so a
  baseline-equal result there is not a failure.
- **A-2 (manipulation check).** `mineworld interactions worlds/market-town --configure conversation=F --json`
  shows the resolved range as 1500. Without the flag it shows the default.
- **A-3 (refusals before any write).** Each case below exits non-zero naming the key (and the bound, or the
  file), and no save directory is created:
  - a value outside its bound;
  - an unknown field;
  - a key that is not enabled;
  - `classes`;
  - a key given twice;
  - a missing file.
- **A-4 (resume).**
  - Run 1 day with `--save S --configure conversation=F`, then resume to 3 days without the flag: refused
    as drift, naming `conversation`.
  - Resume with the flag: it completes, and its fingerprint equals an uninterrupted 3-day run with the flag.
- **A-5 (replay).** `mineworld replay … --configure conversation=F` reproduces the save. Without the flag it
  is refused as drift.
- **A-6 (no-flag parity).** For every world, `run` without `--configure` prints the same summary as the base
  commit. This is measured by `scripts/ci_parity.py record` on the base and on the head: G-5 of `compare`
  holds for the same platform.

## 6. Commit plan

### C1 — `worldpack`: configuration overrides

1. **Goal.** The loader accepts overrides with I-2a-1, I-2a-5 and I-2a-6. It comes first, so the CLI
   change is a thin layer on top.
2. **Scope.**
   - `worldpack/src/configure.rs` (`read` gains an overrides parameter; `read_files` takes text from an
     override when one is present).
   - `worldpack/src/read.rs` (`read_with_overrides`, and `read_with` delegating to it).
   - `worldpack/src/lib.rs` (export `ConfigureOverrides`).
   - `worldpack/src/error.rs`: new refusals `OverrideKeyNotConfigurable`, `OverrideKeyFramework`,
     `OverrideKeyTwice` and `OverrideUnreadable`, each naming the key and the path.
3. **Implementation.**
   - [ ] `ConfigureOverrides` (an ordered map from `ConfigurationKey` to `PathBuf`), with `new` refusing
     duplicates.
   - [ ] `resolve_keys` merges the appended keys after the manifest's keys, in flag order.
   - [ ] `read_files` reads the override path instead of `file(root, key)`. The error names the override
     path.
   - [ ] The pack keeps a record of the effective sources (key → path, override or pack), for RU-1's
     manifest.
4. **Validation.**
   - [ ] Unit in `worldpack/src/configure/tests.rs` (existing test module):
     - a refusal for each I-2a-5 case;
     - an appended key is resolved after the listed keys;
     - an attachment named by an override resolves under the pack root.
   - [ ] Unit: an empty override set gives a `WorldPack` equal to `read_with`'s for Market Town and Social
     Café. Equality is compared on `interactions` JSON and on genesis facts.
5. **Acceptance.** All unit relations hold. Mutation that must turn a test red: ignoring overrides for keys
   absent from `configure:`.
6. **Failure and edge cases.** A missing override file is refused before any other check, so the error is
   about the file and not a later consequence. An override whose `requires:` names a disabled system is
   refused by the existing `check_requires`.
7. **Commands and evidence.** `cargo test -p mineworld-worldpack`.
8. **Commit boundary.** The loader only.
   - [ ] Review: check every existing caller of `configure::read` (load, tests, `compare`) for a missing
     overrides argument.

### C2 — CLI: `--configure` on six commands

1. **Goal.** Expose the override on every command that reads a pack to run, inspect, validate or resume a
   world.
2. **Scope.**
   - `tools/cli/src/configure_flags.rs` (`ConfigureFlags`, parsing `KEY=FILE`).
   - `main.rs`: flatten the group into six variants, and pass the overrides through.
   - `run.rs`, `interactions.rs`, `decisions.rs`, `serve.rs`, and `main.rs` `validate`/`replay`: switch
     to `read_with_overrides`.
   - `run`'s header line gains `; configure KEY=FILE…` only when overrides are given (A-6 keeps the no-flag
     header).
3. **Implementation.**
   - [ ] Parse and refuse a malformed `KEY=FILE`.
   - [ ] Thread the overrides through.
   - [ ] Add the header clause.
4. **Validation.**
   - [ ] `tools/cli/tests/configure_override.rs`: A-1, A-1b and A-2 … A-5, real runs, release or opt-level-1 binary.
   - [ ] A-6: `ci_parity.py record` with the base commit's binary and the head's, then `compare`, both on
     macOS, recorded locally. The full three-platform comparison is CI's milestone/nightly job and is not
     required here.
5. **Acceptance.** A-1 … A-6. Mutations that must make a relation FAIL:
   - skipping `check_configuration` on resume (A-4);
   - not appending the key (A-1).
6. **Failure and edge cases.** A relative FILE is resolved against the current directory (the same as
   `--decisions`). A FILE equal to the pack's own file is accepted, and its run equals the baseline.
7. **Commands and evidence.** `cargo test -p mineworld-cli --test configure_override --test reference`,
   through `with-slot.sh`.
8. **Commit boundary.** The CLI and its tests.
   - [ ] Review: check every pack-reading command for one that was missed (`attributes`, `attributes_resolve`, `biography`, `perceived`, `packs` and `far-field` also call `read_with`; they read keys, identities or presentation, never a configuration, and are deliberately excluded, with reasons recorded), and check `serve.rs` hosts a world with
     overrides exactly as `run` does.

### C3 — specification and decision record

1. **Goal.** Record the rule where agents read it.
2. **Scope.**
   - `docs/MODULE_SPEC.md` §4.2: a dated note that a configuration may be supplied by `--configure` with
     I-2a-1 … I-2a-6.
   - `docs/MODULE_SPEC.md` §8.1: the command lines.
   - `docs/decisions/ARC-<next>.md`: run-level configuration overrides, with options A and B of Q-RUT-2 and
     the reasons.
   - Regenerate `docs/reference/cli.md`.
3. **Implementation.**
   - [ ] Write the three texts.
   - [ ] `check_decision_ids.py --write-index`.
4. **Validation.**
   - [ ] `check_doc_headings.py`, `check_decision_ids.py`, and `cargo test -p mineworld-cli --test
     reference`.
5. **Acceptance.** The checks pass, and §4.2's note names all six invariants.
6. **Failure and edge cases.** N/A, documentation only.
7. **Commands and evidence.** As in item 4.
8. **Commit boundary.** Documentation only.
   - [ ] Review: check that the record says why framework keys are refused.

## 7. Test ownership declaration

- **Unit:** override resolution and refusals.
- **Integration / Gate 2:** real runs for A-1, A-4 and A-5, and the parity record for A-6.
- **Gate 1:** NOT REQUIRED.
- **CI:**
  - `worldpack` has a wide reach, so impact selection runs most of the suite and the Godot lane.
  - Expected and accepted: the change is to a loader every host uses.

## 8. Execution ledger and evidence

Empty until the design is frozen.

## 9. Execution contract (to be filled at freeze)

The fields are as in [`pr-ru-3a-export.md`](pr-ru-3a-export.md) §10, with these values for this PR:

- **SCOPE:** §2.
- **INVARIANTS:** I-RUT-1 … I-RUT-6 and I-2a-1 … I-2a-6.
- **HANDOFF FILE:** `handoff-ru-2a.md`.
