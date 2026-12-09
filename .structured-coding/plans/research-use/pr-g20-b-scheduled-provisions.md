# PR G20-B — scheduled, ballot-free enact and repeal of Provisions (`governance`)

**Lifecycle.** `DRAFT PR design` under [`design-g20-mid-run-interventions.md`](design-g20-mid-run-interventions.md)
(DESIGN FROZEN, operator 2026-12-09, Q-G20-3/4: "我们要做就做完善" ("if we do it, we do it completely"), Phase B now).
It needs its own freeze before implementation. **Implemented by the GOV-a lane.** It is an **amendment to frozen
GOV-a** (`pr-gov-a-provisions.md`, `ARC-380`), with an ARC and an event schema bump.
**Base.** `origin/main @ 0d446145b`.
**Author.** Delegated Claude subagent, lane `exp-social-1`.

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
  - `scheduled:` and `ballots:` may both name a provision. Their instants must differ; equal instants are refused at
    load.
  - At most `ENTRIES_MAX` entries.
- **Event schema.** `provision-enacted` and `provision-repealed` (`ProvisionChanged`) carry `ballot` today.
  - A scheduled change has no ballot, so `ballot` becomes **optional**, and a new field `by: ballot | schedule`
    names the cause kind.
  - **`EventSchemaVersion` 1 → 2** for both event types. A decoder of version 1 facts reads them as `by: ballot`.
  - Answering packs read only `provision`, so `employment` and A1's `conversation` are unaffected.
- **Process.** Governance's existing `provisions` Process is due at the next scheduled instant. On waking, it states
  the change, caused by the Process, and reschedules for the next entry. A change that makes no difference (enacting
  what is in force) is stated as `ballot-passed-over`-style `scheduled-change-passed-over { provision, change,
  reason }`, so the schedule is auditable.
- **ARC.** The next free id at or after `ARC-384`, after A1's if A1 takes it first, records the amendment, citing
  `ARC-380`. The `pr-gov-a-provisions.md` text gains an amendment section.
- **Baseline effect** (GOV-a lane audit): only governance-enabled worlds are affected. No shipped baseline moves.

## 3. Acceptance

1. **Scheduled enact and repeal.**
   - `provision-enacted { by: schedule }` is stated at the instant, then `provision-repealed { by: schedule }`.
   - `employment`'s and (with A1) `conversation`'s answers follow from them.
   - The save replays byte for byte.
2. **Version compatibility.** Saves written before the bump decode, read as `by: ballot`, and replay unchanged.
3. **Validation.** At load, these are refused by name:
   - an undeclared provision;
   - an instant at or before genesis;
   - a scheduled change at the same instant as a ballot on the same provision.
4. **No-op change.** Enacting a Provision already in force states `scheduled-change-passed-over` with its reason,
   and no `provision-enacted`.
5. **No-use identity.** Worlds without `scheduled:` produce byte-identical fact logs except for the schema version
   on the two event types; governance-free worlds are byte-identical.

## 4. Commit plan

- **C1.** Configuration and validation, the Process schedule, and the new `passed-over` fact.
- **C2.** The event schema v2 with `by`, and v1 decoding.
- **C3.** Acceptance tests 1–5, the ARC, the GOV-a amendment text, and the reference docs.

## 5. Not in scope

- Proposals.
- Offices.
- Changing the aggregation.
- A1 (region `while:`).
- Mid-run changes to parameter *values*: the values are still the ones the author wrote under `while:`.
