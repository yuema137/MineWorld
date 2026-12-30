# PR G20-B — scheduled, ballot-free enact and repeal of Provisions (`governance`)

**Status.** `DESIGN FROZEN (operator, 2026-12-09)`, relayed by the coordinator after red-team PASS at `ab6191f28`.
Decision: **Q-B-1 accepted**, the governance 1 → 2 documented save break (§2.1). Scope, invariants and acceptance are
frozen. Progress and evidence stay writable.

**Lifecycle.** PR design (frozen; see Status) under [`design-g20-mid-run-interventions.md`](design-g20-mid-run-interventions.md)
(DESIGN FROZEN, operator 2026-12-09, Q-G20-3/4, Phase B now).
Its own freeze is the Status above. **Implemented by the GOV-a lane.** It is an **amendment to frozen
GOV-a** (`pr-gov-a-provisions.md`, `ARC-380`), with an ARC and an event schema bump.
**Base.** `origin/main @ 0d446145b`.

---

## 1. Outcome

An author or an experiment schedules a Provision change at a world time, with no ballot:

```yaml
# configure/governance.yaml
provisions:
  cafe-quiet: { title: The café is quiet, in_force: false, quorum: 1, pass_permille: 501, voting_minutes: 15 }
scheduled:
  - { provision: cafe-quiet, change: enact, day: 7, at: "07:00" }
```

At day 7 07:00, `provision-enacted` is stated, caused by the schedule. Every answering pack applies it as it applies a
ballot's enactment. The T6 perturbation then needs no voter scaffolding. The change is still announced, because the
provisions line, the refusals and the offers say it; T6 measures that with its anticipation measure.

## 2. Contract changes

- **Configuration.** A new optional key, `scheduled:`, in `configure/governance.yaml`: a list of
  `{ provision, change: enact | repeal, day, at }`.
  - Validation is the same as for scheduled ballots: day ≤ `DAY_MAX`, `at` a time of day, strictly after genesis
    (D-GA-3), and the provision declared.
  - `scheduled:` and `ballots:` may both name a provision. A scheduled change on a provision is refused at load,
    by name, when its instant falls within a scheduled ballot's window on the same provision, from opening to
    closing inclusive. That covers equal instants and a change that would race the ballot's result.
  - **Two entries for the same provision at the same instant are refused** at load, by name (red-team B-N2).
  - **Order at one instant (B-N2).** Entries for different provisions at one instant are applied in **list order**.
    The Process applies, at one wake, first what GOV-a already does at that instant (ballot openings), then the
    scheduled changes due, in list order. Each fact is sequenced in that order.
  - At most `ENTRIES_MAX` entries.
  - `GovernanceConfigured` gains `scheduled`, omitted from the encoding when empty.
- **Event schema.** `provision-enacted` and `provision-repealed` (`ProvisionChanged`) carry `ballot` today.
  - A scheduled change has no ballot, so `ballot` becomes **optional**, and a new field `by: ballot | schedule`
    names the cause kind.
  - **`EventSchemaVersion` 1 → 2** for both event types.
  - Answering packs read only `provision`. Their declarations name governance's event types by id, never by
    schema version (audit F-G20-1 item 1), so `employment`'s and A1's `conversation`'s declarations and versions
    are unchanged.
- **Process.** Governance's existing `provisions` Process is due at the next scheduled instant. On waking, it states
  the change, caused by the Process, and reschedules for the next entry. A change that makes no difference (enacting
  what is in force) is stated as `ballot-passed-over`-style `scheduled-change-passed-over { provision, change,
  reason }`, so the schedule is auditable.
  - `ProvisionsState` gains a cursor `next_change`, beside GOV-a's `next_scheduled`.
  - **Restart (B-N2).** The Process's next wake is a kernel schedule entry. It is in every snapshot's `time`
    (`ScheduleSnapshot`, `kernel/src/snapshot.rs`) and restored by `Schedule::restore` (`kernel/src/world.rs`). The
    cursor is in the Process's record. A resumed world therefore wakes at the same instant, with the same cursor, as
    an uninterrupted one.
- **ARC.** The next free id at or after `ARC-384`, after A1's if A1 takes it first, records the amendment, citing
  `ARC-380`. The `pr-gov-a-provisions.md` text gains an amendment section.

### 2.1 Compatibility: old governance saves are refused (red-team B-R1, option (a))

From audit F-G20-1 (`pr-g20-a1-region-while.md` §4.1):

- **Governance goes from version 1 to 2.** Its declaration emits a new fact type,
  `scheduled-change-passed-over` (item 1), and its event and Process encodings change. Under item 3, every save of
  a world that enables `governance`, written by an earlier build, is refused by `run`, `replay` and `serve` with
  `PersistedSystemOutdated` (governance saved 1, running 2), and left unchanged. This is a **documented save
  break**, as with bodies v11 / v12.
- **Replay of a version-1 history is not attempted.** Replay re-executes and compares byte for byte, so a build that
  states `provision-enacted` at version 2 cannot reproduce a recorded version-1 fact. The composition check refuses
  such a save before replay begins.
- **No v1 decoding shim unless a read-only tool needs one.** Old saves are opened only by `inspect` and the history
  export, which never resume (item 6). C2 audits whether either decodes `ProvisionChanged` with its type:
  - if neither does, no version-1 decoder is written (CLAUDE.md §4.12, no early compatibility debt);
  - if one does, the decoder reads version 1 as `by: ballot` for that tool only, and no resuming path uses it.
- **Which saves break.** Item 7 says no shipped world enables governance. The governance-enabled worlds are:
  - the `governed()` variant (`tools/cli/tests/variants/mod.rs`, used by `governance_vote.rs`), which builds its
    saves in-test, so nothing committed breaks;
  - the worlds of `systems/governance/tests/` (`configuration.rs`, `governance.rs`, `persisted.rs`), also built
    in-test;
  - the evidence variants `_evidence/exp-social-2/worlds/` mt-jobs-ballot, mt-jobs-ballot-advocate,
    mt-jobs-ballot-cut, mt-jobs-ballot-advocate-cut and mt-jobs-resp. Their saves stay replayable with the build
    they record (`BUILD_COMMIT`);
  - any user world enabling governance.
- **Baseline keys.** No world in `scripts/baselines.txt` enables governance, so no baseline key moves. No committed
  test pins a governance digest or prints `governance v1`.

## 3. Acceptance

1. **Scheduled enact and repeal.**
   - `provision-enacted { by: schedule }` is stated at the instant, then `provision-repealed { by: schedule }`.
   - `employment`'s and (with A1) `conversation`'s answers follow from them.
   - The save replays byte for byte.
2. **Save break, pinned (§2.1).** A save of the `governed()` world written by the base build (`0d446145b`) is:
   - refused by `run` and by `replay` with `PersistedSystemOutdated` naming `governance` (saved 1, running 2);
   - left with every committed row and the manifest unchanged;
   - still readable by `inspect`.

   The fixture is committed with a `SOURCE.md`, as `pre-fe-save` is.
3. **Validation.** At load, these are refused by name:
   - an undeclared provision;
   - an instant at or before genesis;
   - a scheduled change within a scheduled ballot's window on the same provision (equal instants included);
   - two scheduled entries for the same provision at the same instant.
4. **No-op change.** Enacting a Provision already in force states `scheduled-change-passed-over` with its reason,
   and no `provision-enacted`.
5. **No-use identity.**
   - **Governance-free worlds** (all four baseline worlds) are byte-identical: facts, snapshots, every key in
     `scripts/baselines.txt`, and the printed composition.
   - **Governance worlds without `scheduled:`** (the list in §2.1) have the same facts in the same order. They differ
     only in:
     - the schema version and the `by: ballot` field of `provision-enacted` / `provision-repealed`;
     - governance's version in the composition;
     - `ProvisionsState`'s cursor.

     Their `governance-configured` payload is byte-identical (`scheduled` omitted when empty). None carries a
     baseline key.
6. **Order at one instant.** Two scheduled changes for different provisions at one instant are stated in list order.
   Swapping them in the list swaps the facts' sequence and nothing else.
7. **Restart exactly at a scheduled instant.** The world begins at 07:00 (ARC-371), so `--days 1` stops at day 2,
   07:00. With an entry at day 2 07:00:
   - run `--days 1`, then resume to day 3;
   - run one second short of that instant, then resume to day 3;
   - in both cases the history equals the uninterrupted `--days 2` run's, byte for byte, and the save replays.

## 4. Commit plan

- **C1.** Configuration and validation, the Process schedule and cursor, and the new `passed-over` fact.
- **C2.** The event schema v2 with `by`, governance `SystemVersion` 1 → 2 with its doc line, and the read-only-tool
  audit of §2.1, which decides whether a v1 decoder is written.
- **C3.** Acceptance tests 1–7, the base-build governance fixture, the ARC (recording the save break), the GOV-a
  amendment text, and the reference docs.

## 4a. Operator question (Q-B-1)

**Answered 2026-12-09: accepted** (operator, relayed by the coordinator).

Accept the documented save break of §2.1: every save of a world enabling `governance` written before this PR is
refused by name. No shipped world and no baseline key is affected.

**Recommendation: yes.** Option (b), keeping version 1 for ballots, is impossible with one schema version per event
type, and replaying version-1 facts cannot reproduce. The evidence saves stay replayable with their recorded build.

## 5. Not in scope

- Proposals.
- Offices.
- Changing the aggregation.
- A1 (region `while:`).
- Mid-run changes to parameter *values*: the values are still the ones the author wrote under `while:`.

---

## 6. Execution ledger (writable; GOV-a lane, 2026-12-09)

**Branch** `research/pr-g20-b-scheduled`, stacked on G20-A1 (#796). It is merged with main once A1 lands. **ARC**
`ARC-385`.

### C1 + C2 — configuration, Process, event schema 2, version (`feat(governance): …`)
- [x] Implementation:
  - `ScheduledChange`; `RawChange` / `scheduled:` and its validation (`scheduled_changes`: undeclared, day bound,
    the same provision at one instant, within a ballot's window from opening to closing inclusive); `ENTRIES_MAX`.
  - `GovernanceConfigured.scheduled`, skipped when empty.
  - `ProvisionChanged { provision, ballot?, by }` at schema 2, with `by_ballot` / `by_schedule`;
    `ScheduledChangePassedOver` with `NoChange`.
  - `ProvisionsState.next_change` (serde default) and `next_wake`. `open_scheduled` applies the changes due, in
    list order, after the ballots due.
  - The genesis check covers `scheduled[i]`.
  - `SystemVersion` 1 → 2.
- [x] Read-only-tool audit (§2.1): no crate outside `systems/` links `mineworld-governance`, and neither `inspect`
  nor the history export decodes `ProvisionChanged` with its type. So no version-1 decoder is written.
- [x] Validation: the governance, employment and conversation crate tests pass. The one call site of the old
  `ballot()` (a governance test) now reads `Some(…)`.
- [x] Review: a file without `scheduled:` states the same `governance-configured` bytes. Answering packs read only
  `provision`.

### C3 — acceptance, fixture, docs (`test(governance): …`)
- [x] Validation:
  - `systems/governance/tests/scheduled.rs`, 5 pass:
    - enact at 02:00 and repeal at 04:00 with `by: schedule`, no ballot, Public, caused by the Process; the records
      follow;
    - the no-op reasons `not-in-force` and `already-in-force`;
    - list order at one instant, swapped by swapping the list;
    - refusals: undeclared, same instant twice, within the window at 01:00 / 01:10 / 01:15 against a 01:00–01:15
      ballot, not after genesis;
    - a restart exactly at the instant and one second short, byte for byte.
  - Mutants: the change never waking fails 3; the no-op check removed fails 1.
  - `systems/conversation/tests/provisions.rs`: `a_scheduled_change_is_answered_as_a_ballots` passes.
  - CLI `governance_vote`, 9 pass, including:
    - `a_scheduled_change_is_answered_and_survives_a_restart_at_its_instant`: enact at day 1, 07:00 — exactly where
      `--days 1` stops — and repeal at day 3, 07:00. Employment answers once each, fines fall only between, the
      resumed history is byte-identical, and both saves replay.
    - `a_save_from_before_g20b_is_refused_by_name_and_left_as_it_was`: the committed fixture is refused by `run`
      and `replay` with "system 'governance' is v2 here, but the save was written by the older v1". Every row is
      unchanged; `inspect` still reads it and says `governance v1`.
    - The GOV-a arms' outcomes are unchanged (§3.5: the same facts in the same order; they differ only in `by` and
      in the schema version).
  - Baselines: no baseline world composes `governance`, and B changes only the governance crate, so no key moves.
    Not re-recorded.
- [x] Docs: ARC-385, the MODULE_SPEC §4.1 file block and facts table, the GOV-a amendment, regenerated reference.

### Bounded discoveries
- **D-B-1 (which build writes the fixture).** The fixture is written by G20-A1's build (`94488cea5`), not by
  `0d446145b` as §3.2 said. A save from before A1 would be refused for `conversation` (5 against 6) before
  `governance` is reached, and the claim under test is governance's own break. `SOURCE.md` records it.
- **D-B-2 (genesis code).** A scheduled change at or before genesis reuses `ballot-not-after-genesis`, with field
  `scheduled[i]`, rather than a new code.

### Not run locally
The full workspace suite. CI is the gate.

### C4 — brought onto main (2026-12-24)

G20-A1 is on main (#796), so B's three commits were applied alone to `origin/main @ b86282874`, on the branch
`impl/g20-b-on-main`. The first two applied without a conflict; in the third both sides had added tests at the end of
`systems/conversation/tests/provisions.rs`, and all are kept.

What no longer fitted, and what was done:

- [x] **Wording (`ARC-396`, after this freeze).** The pack's sentence for `provision-enacted` and `-repealed` named a
  ballot. A scheduled change has none, so its sentence ends at the instant and claims no vote.
  `scheduled-change-passed-over` is a new kind that a Person perceives, so it is worded, and the samples and
  `wordings.fingerprint` cover the three.
- [x] **`motivation` answers Provisions too (since MT-1).** It reads only `provision`, so it needs no change.
- [x] **How §3.2 is shown.** The committed fixture `pre-g20b-governed` went stale twice, by new versions of other packs of
  that town, and after this PR no build could write it again. It is removed. The test writes a save of
  `tests/worlds/ballot-room` with this build and sets only `governance` back to version 1 in the manifest. What §3.2
  claims is unchanged. (2026-12-27)
- [x] §1 says that the provisions line announces the change. Since FR-1 (§6.3) a language-model seat reads no such
  line. What reaches a Person now: the worded fact at the instant, refusals and offers, and, where the employer has an
  `announce_topic`, the staff notice, which employment posts for a scheduled change as for a ballot's. The test of that
  notice for a scheduled change comes with G20-A2's staff notice (`ARC-386` note, 2026-12-26).
- [x] **Told, or left out (`cognition`, since #960).** `scheduled-change-passed-over` is in `LEFT_OUT`
  (`controller/told.py`): nothing changed, so it is no reason to think. `provision-enacted` and `-repealed` are told
  whether a ballot or the schedule made them.
- [x] **Ballots and changes on one provision** are read together at load (review of 2026-12-27). Before, a ballot after a
  scheduled change was refused with a false reason.

**ENGINEERING_RULES §23.** A scheduled change is a world rule (class (a)): it is declared by the author, applies to every
Person and chooses for nobody. Its effect reaches everybody as a plain fact, with no reminder and no announcement before
the instant. Anticipation is therefore not possible unless the author gives a notice of their own.

Validation since 2026-12-24: on `95a891434`, every test of `mineworld-governance`, `-employment` and
`-installed-systems`, `provisions` of `-conversation`, `governance_vote` and `reference` of `-cli`, and clippy pass. The
pull request states what ran on its later heads.
