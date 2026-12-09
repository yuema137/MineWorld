# Design — G-20: mid-run interventions through Provisions answered by more packs

**Status.** `DRAFT` design, for the operator's freeze. **It authorizes no code.** Nobody implements it before a
`DESIGN FROZEN` header is set by the operator.
**Effort.** `research-use`. Gap G-20 was found while pre-registering T6 (`prereg-t6-adaptation.md` §2).
**Base.** `origin/main @ 0d446145b`: GOV-a (#706, `pr-gov-a-provisions.md`, DESIGN FROZEN 2026-12-06, `ARC-380`) is
merged.
**Author.** Delegated Claude subagent, lane `exp-social-1`, for the primary coordinator.

---

## 1. Problem

The research plan's T6 calls for a **randomized mid-run perturbation**: on day 7, talk is forbidden at the café, or
the café's production halves. That would make adaptation a causal test rather than an observational association.

On `main` this cannot be expressed:
- **Configuration is genesis-only.** The Interaction List is one genesis fact per pack. Editing it at resume is
  refused as drift (`MODULE_SPEC.md` §4.2). Entity data (a job's `produces`) is genesis state too.
- **Provisions are the one mid-run rule change, and only `employment` answers them.**
  - GOV-a gave the Interaction List a generic `while: <condition>` key, on **parameter entries only**, for packs
    that opt in.
  - `employment` is the only pack that opts in (`systems/employment/src/provisions.rs`). `conversation` and
    production do not.
- **A Provision is enacted only by a ballot.** A "scheduled, ballot-free" change does not exist. Batch 2 used a
  workaround: three scripted voters whose stance makes the ballot certain (`prereg-t3-vote.md` §3).

## 2. Requirement (what T6 needs, and nothing more)

1. At a world time fixed by the author or by the experiment arm, a named change starts to apply:
   - (a) talk forbidden in one place;
   - (b) one employer's production scaled down.
2. The change is a fact in the save with a cause, so `replay` reproduces it and the analysis can time it.
3. On and off arms differ **only** in whether the change happens, paired by seed.
4. A world that does not use it is byte-identical to today's.

## 3. Design

The design reuses GOV-a's contract unchanged, and adds two answering packs. A ballot-free scheduler is a separate,
optional Phase B.

### 3.1 Phase A: two more packs answer Provisions (no change to governance)

**A1. `conversation` answers Provisions with a place-scoped parameter.**
- **New parameter** in conversation's section: `talk_enabled: bool = true`, looked up with the speaker's place.
  Its roles are actor, target and place, as conversation's existing parameters.
- **Validation.** `talk` is refused `Unavailable` with the detail "talk is not allowed here now" when
  `talk_enabled` is false for the speaker's place at that instant. The offer says the same.
- **Why a parameter and not a rule.** GOV-a deliberately allows `while:` only on parameter entries. "Rules,
  consequences and regions cannot carry `while:`" (`pr-gov-a-provisions.md` §3.2). A parameter keeps GOV-a's
  grammar as frozen.
- **Opt-in, exactly as `employment` does** (`pr-gov-a-provisions.md` §3.3):
  - a types-only link to `mineworld-governance`;
  - subscriptions to `governance-configured`, `provision-enacted` and `provision-repealed`;
  - its own `provision-applied` / `provision-lifted` facts (SystemInternal), caused by the governance facts;
  - one `conversation-provisions` Process holding the conditions in force;
  - unknown `while:` ids refused at genesis.
- Example world file:

  ```yaml
  # configure/conversation.yaml
  parameters:
    - { while: cafe-quiet, place: cafe, talk_enabled: false }
  ```

**A2. `employment` scales production by a parameter.**
- **New parameter** in employment's section: `produce_permille: u32 = 1000, 0 ..= 2000`, looked up with actor =
  employee and place = workplace.
- At shift end, each `produces` count is multiplied by `produce_permille / 1000` (integer arithmetic, rounded down).
  This is in addition to today's proration by time present.
- `employment` already answers Provisions, so `{ while: short-shifts, place: cafe, produce_permille: 500 }` needs
  no new machinery.
- **Why a parameter and not the entity data.** `produces` is genesis entity data, which cannot change mid-run (and
  research-use Q-RU-2 already ruled that sweepable values move into the Interaction List).

**A3. The shared answering code** (one decision, two options).
- Two packs now repeat the same "hear governance, keep the in-force set, check ids at genesis" logic.
- **Recommended:** extract it from `employment/src/provisions.rs` into a small helper in `mineworld-sdk`
  (`interactions::conditions`), used by both packs. Each pack still states its own facts, so INV-7 holds (each
  pack owns its conditions Process).
- **Alternative:** copy the code into `conversation`, and extract on the third user.
- The recommendation follows ENGINEERING_STANDARDS "observe the repeated concept, then abstract": this is the
  second occurrence.

**How an experiment schedules the change in Phase A.**
- It uses GOV-a's existing ballot, as the batch-2 workaround does: a ballot on `cafe-quiet` at day 7, 07:00.
- The electorate is three dedicated voters (a tag only they carry) with stance 2000 ‰ in the on arm and −1000 ‰ in
  the off arm.
- That is contract-compliant today. Its cost is three scripted voters per world, and a ballot that appears in every
  prompt.

### 3.2 Phase B (optional): a scheduled, ballot-free change in `governance`

- **Additive key** in `configure/governance.yaml`:

  ```yaml
  scheduled:
    - { provision: cafe-quiet, change: enact, day: 7, at: "07:00" }
  ```

- governance opens no ballot. At the instant, its existing `provisions` Process states `provision-enacted`
  (or `-repealed`), caused by the schedule's Process wake rather than by `ballot-closed`.
- **Contract change.** `provision-enacted`'s payload today carries `ballot`. A scheduled enactment has no ballot, so
  the field becomes optional (`ballot?`), or a cause variant `{ scheduled }` is added.
  - This is a change to a **public event schema of a frozen design** (GOV-a, `ARC-380`). It needs an amendment to
    `pr-gov-a-provisions.md`, an `ARC` record, and a schema version bump for `provision-enacted`.
  - Answering packs (`employment`, and `conversation` from A1) read only `provision`, so they are unaffected.
- **Why optional.** Phase A already gives T6 a causal arm. Phase B only removes the three-voter scaffolding and the
  ballot line from prompts, which is a cleaner treatment.

### 3.3 What is not proposed

- `while:` on rules or regions. That would be a larger grammar change, and GOV-a excluded it on purpose.
- Changing entity data mid-run.
- Any kernel change.
- Re-configuration at resume.

## 4. Owners and contract changes

| Part | Owner | Contract change | Touches frozen GOV-a? |
| --- | --- | --- | --- |
| A1 `talk_enabled` and the Provisions opt-in | `systems/conversation` | new parameter in conversation's section (additive, default `true`, so pack version bump only); new SystemInternal facts `provision-applied` / `provision-lifted` owned by conversation | **No**: uses GOV-a's `while:` on parameter entries, as designed for any opting-in pack |
| A2 `produce_permille` | `systems/employment` | new parameter in employment's section (additive, default 1000) | **No** |
| A3 shared helper | `mineworld-sdk` (`interactions::conditions`), refactoring `employment/src/provisions.rs` | none public (internal helper) | No |
| B scheduled changes | `systems/governance` | new optional key `scheduled:`; `provision-enacted` payload `ballot` becomes optional, schema version bump | **Yes**: an amendment to `pr-gov-a-provisions.md` and an ARC |

The dependency direction is unchanged: answering packs link governance's published types only, with no system
dependency (the `economy` ← `happenings` pattern, `ARC-88`).

## 5. Acceptance (for the eventual PR designs)

1. **A1.** In a world with `{ while: cafe-quiet, place: cafe, talk_enabled: false }` and the certain ballot at day 7:
   - every `talk` in the café after enactment is refused, with 0 `spoke` there after that instant;
   - talk elsewhere is unaffected;
   - the save replays byte for byte;
   - with the ballot failing, behaviour is identical to the arm without the entry.
2. **A2.** With `produce_permille: 500` in force from day 7, the café's `items-produced` per full shift halves from
   then on. Before then, and in the off arm, they are unchanged.
3. **No-use identity.** Worlds without the new entries produce byte-identical fact logs to today's, for the
   shipped worlds and seeds.
4. **Genesis refusal.** An unknown `while:` id is refused at genesis, in both packs.
5. **B, if frozen.** A scheduled enact states `provision-enacted` at the instant with no ballot, and answering packs
   apply it. GOV-a's existing tests still pass, with the payload change versioned.

## 6. What T6 does with it

If A1 or A2 lands before T6's confirmatory runs, `prereg-t6-adaptation.md` adds a **perturbation arm** as the
**primary causal test**, and the observational measure becomes secondary (§10 of that document):
- on and off at day 7, paired by seed, luna and scripted;
- outcome: the change in café time share and in whom people meet, days 8–14 against days 1–7.

## 7. Questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-G20-1 | Approve Phase A (A1 + A2) for PR designs? | **Yes.** No GOV-a change; it closes T6's causal gap. |
| Q-G20-2 | A3: extract the shared answering helper now (two users), or copy and extract later? | **Extract now**, as part of A1. |
| Q-G20-3 | Phase B (scheduled, ballot-free changes; amends frozen GOV-a)? | **Later**, only if the three-voter scaffolding proves to confound (for example, if voters' ballot talk shows up in the outcome). |
| Q-G20-4 | Order relative to T6 | Run T6's observational version as pre-registered. Run the perturbation arm when A1 merges, as a separate confirmatory block within the US$95 budget. |
