# PR G20-A1 — `while:` on region rule entries, and `conversation` answers Provisions

**Lifecycle.** `DRAFT PR design` under [`design-g20-mid-run-interventions.md`](design-g20-mid-run-interventions.md)
(DESIGN FROZEN, operator 2026-12-09, Q-G20-1 = (a), Q-G20-2). It needs its own freeze before implementation
(CLAUDE.md §3.1). **Implemented by the GOV-a lane.** It **starts after #774** (employment's genesis in-force fix for
#769), because the answering code is copied with that fix.
**Base.** `origin/main @ 0d446145b`. The audit below is the GOV-a lane's code audit, relayed 2026-12-09.
**Author.** Delegated Claude subagent, lane `exp-social-1`.

---

## 1. Outcome

A world can forbid an action in a place **while a Provision is in force**:

```yaml
# configure/conversation.yaml
regions:
  cafe: { rules: [ { action: talk, effect: forbid, while: cafe-quiet } ] }
```

When `cafe-quiet` is enacted (by ballot, or by B's schedule), `talk` in the café is refused and not offered. When it
is repealed, talk returns. Worlds without `while:` on rules decide exactly as before.

## 2. Contract change (an amendment to frozen GOV-a)

- **Grammar.** `MODULE_SPEC.md` §4.2 and `pr-gov-a-provisions.md` §3.2:
  - `while:` becomes accepted on **region rule entries** of packs that declare `CONDITIONS = true`.
  - **World-level rules stay refused**, as do consequences.
  - A `while:` on a rule of a pack that does not answer conditions is refused at load, at its line and column, as
    for parameters today.
- **ARC.** The next free id at or after `ARC-384` records the amendment, citing `ARC-380`.
- **SDK** (`sdk/rust/src/interactions/`):
  - `RuleEntry` gains an optional `condition: Option<Condition>`, omitted from the encoding when absent, so existing
    configured-section bytes are unchanged.
  - The resolution key becomes **(action, selectors, condition)**.
  - New functions: `rule_effect_while`, `permits_while` and `ruling_while`. Each takes the set of conditions that
    hold, as `parameters_while` does. The existing `permits` and `rule_effect` are `…_while` with the empty set.
  - **Precedence.** Specificity first, unchanged. At equal specificity, a **held** conditional rule beats an
    unconditional one. Among held conditional rules of equal specificity that disagree, **forbid wins**. A
    conditional rule whose condition does not hold is ignored.
  - **The level take-back** (a region narrowing the world) treats conditional rules the same way it treats
    conditional parameter entries: only held ones take part.
  - `schema.rs` emits `while` on region rule entries only where `CONDITIONS` is true.

## 3. `conversation` answers Provisions (ruling Q-G20-2: copied, not extracted)

- `CONDITIONS = true` in conversation's `InteractionSection`.
- A **types-only** link to `mineworld-governance`, for `GovernanceConfigured`, `ProvisionEnacted` and
  `ProvisionRepealed`. There is no system dependency (the `economy` ← `happenings` pattern, `ARC-88`).
- **Requirement.** When any region rule carries `while:`, the section requires `governance` enabled, refused by name
  otherwise (the §4.2 "a section may require systems" rule).
- **Copied answering code**: a new `systems/conversation/src/provisions.rs`, copied from
  `systems/employment/src/provisions.rs` **after #774**, with these parts:
  - hear the three governance facts;
  - state conversation's own `provision-applied` / `provision-lifted` (SystemInternal), caused by them;
  - keep one `conversation-provisions` Process holding the conditions in force;
  - apply a Provision in force at genesis (#774's fix);
  - refuse undeclared `while:` ids at genesis by name (as GOV-a §3.3).
- **Validation and offers.** `talk` validates and is offered through `permits_while`, with the conversation's
  in-force set at that instant. The refusal is `PermissionDenied` with the place, as a region rule refusal is today.
- **Extraction** waits for the third user (ruling Q-G20-2), and never goes into the public SDK.

## 4. Baseline effect: an operator question (Q-A1-1)

- Conversation's declaration change (`CONDITIONS`, the types link) changes the genesis composition. The GOV-a lane's
  audit expects **`sealed-300s`, and possibly `journal-300s`, to move in all four shipped worlds**, while facts and
  summaries stay identical.
- This is the same class as GOV-a's D-GA-5 (a declaration change that moves composition digests with no behavioural
  change).
- **Q-A1-1 (to the operator via the coordinator):** accept the moved `sealed-300s` / `journal-300s` baselines,
  regenerated in this PR with a recorded note, given that every fact log and summary is byte-identical?
- **Recommendation: yes,** under the D-GA-5 precedent:
  - the PR shows, for each shipped world and its baseline seeds, that facts and summaries are identical and only
    the listed digests move;
  - any other moved digest stops the PR.

## 5. Acceptance

1. **Grammar.**
   - `while:` on a region rule of conversation is accepted.
   - On a world-level rule, or in a pack without `CONDITIONS`, it is refused at load with line and column.
   - A section with `while:` but no `governance` enabled is refused by name.
2. **Precedence**, each case pinned by a test:
   - an unconditional permit against a held conditional forbid of equal specificity: forbid;
   - a held conditional permit against an unconditional forbid: permit;
   - two held conditionals disagreeing: forbid;
   - a more specific unconditional entry beats a less specific held conditional;
   - a non-held conditional is ignored.
3. **Behaviour.** In Market Town with the café rule under `cafe-quiet` and a ballot that passes at day 2, 07:00:
   - 0 `spoke` in the café between enactment and a later repeal;
   - talk elsewhere is unchanged;
   - `talk` is not offered in the café while the condition holds;
   - the save replays byte for byte;
   - with the ballot failing, the fact log equals that of the same world without the `while:` entry.
4. **Genesis in force.** With `in_force: true` at genesis (after #774), talk in the café is refused from the first
   instant.
5. **No-use identity.** Shipped worlds' fact logs and summaries are byte-identical to `main`. Only the digests named
   in §4 move, as ruled.
6. **Unknown ids.** An undeclared `while:` id is refused at genesis by name, with no save created.

## 6. Commit plan (each with implementation, deterministic validation and LLM review as separate items)

- **C1.** SDK: `RuleEntry.condition`, the resolution key, the `…_while` lookups, precedence and the level
  take-back; schema; the ARC; the MODULE_SPEC §4.2 text.
- **C2.** `conversation`: `CONDITIONS`, the types link, the requirement, copied `provisions.rs`, and talk validation
  and offers via `permits_while`.
- **C3.** Acceptance tests 1–6, baseline regeneration under Q-A1-1, and the docs.

## 7. Not in scope

- `while:` on world-level rules or consequences.
- Extraction of the shared code.
- Scheduling, which is B.
- Production, which is A2.
