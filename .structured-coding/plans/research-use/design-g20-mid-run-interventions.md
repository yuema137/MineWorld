# Design — G-20: mid-run interventions through Provisions answered by more packs

**Status.** `DESIGN FROZEN (operator, 2026-12-09)`. The operator answered Q-G20-1 … Q-G20-4 one at a time (§7), relayed by
the primary coordinator. Scope, invariants and acceptance are frozen. Implementation is split into three PR designs,
each implemented by the GOV-a lane (not by this lane):
- [`pr-g20-a1-region-while.md`](pr-g20-a1-region-while.md): `while:` on region rule entries, and `conversation`'s opt-in;
- [`pr-g20-a2-produce-permille.md`](pr-g20-a2-produce-permille.md): `employment`'s `produce_permille`, for T5;
- [`pr-g20-b-scheduled-provisions.md`](pr-g20-b-scheduled-provisions.md): ballot-free scheduled enact and repeal in
  `governance`, with an ARC and a schema bump.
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

The design adds two answering packs. A2 stays within GOV-a's grammar. A1 needs the operator's choice between a GOV-a
amendment and a parameter that bends GOV-a's intent (§3.1). A ballot-free scheduler is a separate, optional Phase B.

### 3.1 Phase A: two more packs answer Provisions (no change to the governance pack itself)

**A1. `conversation` lets a Provision forbid talk in a place: two honest options (red-team G20-1).**

Forbidding talk in a place is a **rule**. `conversation` already expresses it through `regions:` entries (T2's
channel-cut uses exactly that). GOV-a excluded `while:` on rules, consequences and regions on purpose
(`pr-gov-a-provisions.md` §3.2). So a mid-run talk ban needs one of two things. The operator chooses.

- **(a) Amend GOV-a: allow `while:` on region entries.**
  - `regions: { cafe: { rules: [ { action: talk, effect: forbid, while: cafe-quiet } ] } }`.
  - The SDK's Interaction List grammar gains `while:` on region rule entries, for packs that opt in. Precedence
    follows GOV-a's rule: a conditional entry whose condition holds wins over an unconditional one of equal
    specificity.
  - **A real GOV-a change:** an amendment to `pr-gov-a-provisions.md` §3.2, a `MODULE_SPEC.md` §4.2 grammar change,
    and an ARC record.
  - There is one mechanism for "talk forbidden here", and it can now be conditional.
- **(b) Accept a parameter that gates `talk`'s availability.**
  - `talk_enabled: bool = true`, looked up with the speaker's place. `talk` is refused `Unavailable` ("talk is not
    allowed here now") while it is false, and the offer says the same.
  - It is conditional through GOV-a's existing `while:` on parameter entries, so there is **no schema change**. But
    it **bends §3.2's exclusion in intent**: it is a rule written as a boolean.
  - **Two mechanisms** then forbid talk in a place: the region rule and the parameter. **Which wins:** talk is
    refused if **either** forbids it. A region rule `forbid` cannot be lifted by `talk_enabled: true`, and
    `talk_enabled: false` forbids even where no region rule exists. `mineworld interactions` would print both, and a
    test pins each combination.
- **Recommendation: (a).**
  - It keeps one mechanism per rule and extends the grammar where the concept lives, instead of adding a disguised
    duplicate. That avoids the change amplification of two ways to say one thing.
  - Its cost is a reviewed GOV-a amendment, but GOV-a is recent and has two users of `while:` at most.
  - (b) is quicker and acceptable only if the operator prefers no GOV-a change now, with the duplication recorded
    as debt.
- **Under either option, the opt-in is as `employment`'s** (`pr-gov-a-provisions.md` §3.3):
  - a types-only link to `mineworld-governance`;
  - subscriptions to `governance-configured`, `provision-enacted` and `provision-repealed`;
  - its own `provision-applied` / `provision-lifted` facts (SystemInternal), caused by the governance facts;
  - one `conversation-provisions` Process holding the conditions in force;
  - unknown `while:` ids refused at genesis.

**A2. `employment` scales production by a parameter.**
- **New parameter** in employment's section: `produce_permille: u32 = 1000, 0 ..= 2000`, looked up with actor =
  employee and place = workplace.
- At shift end, each `produces` count is multiplied by `produce_permille / 1000` (integer arithmetic, rounded down).
  This is in addition to today's proration by time present.
- `employment` already answers Provisions, so `{ while: short-shifts, place: cafe, produce_permille: 500 }` needs
  no new machinery.
- **Why a parameter and not the entity data.** `produces` is genesis entity data, which cannot change mid-run (and
  research-use Q-RU-2 already ruled that sweepable values move into the Interaction List).
- **Stock ownership (red-team N1).** `employment` only **computes** the count. The produced items are stated as
  `inventory`'s `items-produced` fact, which `employment` emits through `produce`
  (`systems/employment/src/lib.rs`, ARC-26), and `inventory` owns the employer's stock. `economy` sells from it.
  A2 changes only the count `employment` passes, so no other pack's state is written by `employment`.
- **A2 is a true parameter**: it scales an amount. It is within GOV-a's grammar in letter and in intent.

**A3. The shared answering code** (one decision, two options).
- Two packs now repeat the same "hear governance, keep the in-force set, check ids at genesis" logic.
- **Recommended (red-team G20-2): copy the code into `conversation` now, and extract at the third user.** A helper
  in `mineworld-sdk` would be public SDK surface for third-party packs, a commitment made at two users. A2 needs no
  new machinery, so `conversation` is the second user.
- If extraction is wanted now, it goes **beside governance's published types**, as an internal module of the crate
  the answering packs already link. It does not go into the SDK.
- Either way, each pack states its own facts and owns its own conditions Process (INV-7).

**How an experiment schedules the change in Phase A.**
- It uses GOV-a's existing ballot, as the batch-2 workaround does: a ballot on `cafe-quiet` at day 7, 07:00.
- The electorate is three dedicated voters (a tag only they carry) with stance 2000 ‰ in the on arm and −1000 ‰ in
  the off arm.
- That is contract-compliant today. Its cost is three scripted voters per world, and a ballot that appears in every
  prompt.
- **What the treatment is (red-team G20-3).** Both arms show the same ballot, and only its result differs. The
  treatment is therefore **an announced mid-run rule change**, not a silent one. LM people may react to the
  announcement before any refusal. Experiments report an **anticipation measure**: the café waking-time share
  between enactment and the first refused `talk` there. Phase B would remove the ballot but not the announcement,
  because a refusal or the offer still says it.

### 3.2 Phase B: a scheduled, ballot-free change in `governance` (in scope, ruling 2026-12-09)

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
- **In scope (ruling Q-G20-3/4, 2026-12-09).** Phase B removes the three-voter scaffolding and the
  ballot line from prompts, which is a cleaner treatment.

### 3.3 What is not proposed

- `while:` on rules generally. Only region rule entries are considered, and only under option (a) of A1, as a GOV-a
  amendment for the operator to rule on.
- Changing entity data mid-run.
- Any kernel change.
- Re-configuration at resume.

## 4. Owners and contract changes

| Part | Owner | Contract change | Touches frozen GOV-a? |
| --- | --- | --- | --- |
| A1 talk ban by Provision, and the Provisions opt-in | `systems/conversation` (and, for option (a), the Interaction List grammar in `mineworld-sdk` interactions) | (a): `while:` allowed on region rule entries for opting-in packs, a grammar change; (b): a new parameter `talk_enabled` (additive, default `true`). Both: new SystemInternal facts `provision-applied` / `provision-lifted` owned by conversation | **(a) Yes**: an amendment to `pr-gov-a-provisions.md` §3.2, MODULE_SPEC §4.2 and an ARC. **(b) No schema change, but it bends §3.2's exclusion of `while:` on rules**, and two mechanisms then forbid talk (either forbids) |
| A2 `produce_permille` | `systems/employment` computes the count; `inventory` owns the stock (`items-produced`) | new parameter in employment's section (additive, default 1000) | **No**: a true parameter |
| A3 shared answering code | copied into `systems/conversation` now; extracted at the third user, beside governance's published types if ever | none | No |
| B scheduled changes | `systems/governance` | new optional key `scheduled:`; `provision-enacted` payload `ballot` becomes optional, schema version bump | **Yes**: an amendment to `pr-gov-a-provisions.md` and an ARC |

The dependency direction is unchanged: answering packs link governance's published types only, with no system
dependency (the `economy` ← `happenings` pattern, `ARC-88`).

## 5. Acceptance (for the eventual PR designs)

1. **A1.** In a world whose conversation section forbids talk in the café while `cafe-quiet` holds (option (a): a
   region rule with `while:`; option (b): `talk_enabled: false` with `while:`), and the certain ballot at day 7:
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

If **A1** lands before T6's confirmatory runs, `prereg-t6-adaptation.md` adds a **perturbation arm** as the **primary
causal test** (red-team G20-4), and the observational measure becomes secondary (§10 of that document):
- the café talk ban on and off at day 7, paired by seed, luna and scripted; an announced rule, with the anticipation
  measure;
- outcome: the change in café time share and in whom people meet, days 8–14 against days 1–7.

A2 (halved production) tests needs-driven relocation, which `motivated` already does by construction. It is a
**secondary** arm in T6, or belongs to T5 (scarcity), where contention for food is the interaction.

## 7a. Operator rulings (2026-12-09, relayed by the coordinator)

| ID | Ruling | Consequence |
| --- | --- | --- |
| Q-G20-1 | **(a)**: amend GOV-a to allow `while:` on region rule entries | A1 is a GOV-a amendment (MODULE_SPEC §4.2, `pr-gov-a-provisions.md` §3.2, an ARC). Option (b) (`talk_enabled`) is not built |
| Q-G20-1b | **Approve `produce_permille`, under T5, not T6** | A2 is its own PR. T5 lists it as its mechanism; T6 no longer has a production arm |
| Q-G20-2 | **Copy the answering code into `conversation` now, extract it at the third user, never into the public SDK** | A1 copies `employment/src/provisions.rs`, including #774's genesis fix |
| Q-G20-3 / Q-G20-4 | **"我们要做就做完善"** ("if we do it, we do it completely"): **do Phase B now** as well, not later | B is its own PR. With A1 and B, T6's perturbation is a scheduled, ballot-free change: the voter scaffolding goes. The announcement remains (refusals and offers say it), and the anticipation measure stays |

The recommendations in §7 below are kept as the record of what the operator was asked.

## 7. Questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-G20-1 | A1: (a) amend GOV-a to allow `while:` on region rule entries, or (b) accept a `talk_enabled` parameter (no schema change; two mechanisms; either forbids)? | **(a)**: one mechanism per rule, extended where the concept lives; (b) only if no GOV-a change is wanted now, recorded as debt |
| Q-G20-1b | Approve A2 (`produce_permille`) for a PR design, as T6's secondary arm or T5's? | **Yes**, within GOV-a |
| Q-G20-2 | A3: copy the answering code into `conversation` and extract at the third user? | **Yes** (red-team G20-2); never into the public SDK at two users |
| Q-G20-3 | Phase B (scheduled, ballot-free changes; amends frozen GOV-a)? | **Later**, only if the three-voter scaffolding proves to confound (for example, if voters' ballot talk shows up in the outcome). |
| Q-G20-4 | Order relative to T6 | Run T6's observational version as pre-registered. Run the perturbation arm when A1 merges, as a separate confirmatory block within the US$95 budget. |
