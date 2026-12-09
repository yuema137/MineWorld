# PR GOV-a — Provisions: a vote that changes a rule, answered by its owner

**Lifecycle:** `DESIGN FROZEN 2026-12-06` (operator approved in the primary session, "都同意": every open
question answered as recommended, `social-framework.md` §13.1; the red team confirmed r2 freezable,
`_reviews/679-20261206.md` and its r2 re-check). Scope, invariants and acceptance are frozen; the execution contract,
progress, evidence and bounded discoveries stay writable. Implementation starts in a fresh session.
Revision r2 (2026-12-06) applied red-team review `_reviews/679-20261206.md` (H1 terms, H2 unknown ids refused at
genesis and precedence stated, M2 non-vacuous acceptance, M4 wording). The decision record for `while:` takes the next
free id at or after `ARC-380` (`ARC-378` and `ARC-379` are taken).

---

## 1. Outcome

In a Market Town variant, run headless with no model:

1. A ballot on the Provision `lateness-fines` opens.
2. Residents vote, each from their own disclosed situation and a seeded draw.
3. The ballot closes and is aggregated.
4. If the Provision is enacted, `employment` applies an entry that it declared in advance (`deduction_enabled: true`),
   and late workers then pay fines through `economy`. If not, nothing changes.

Whether a Provision is enacted differs across seeds and across stance data. The run survives a restart mid-vote and
replays byte for byte. The kernel and the contracts are untouched.

**Not in scope:** offices, elections, Offices, values chosen by voters, constitutional change at run time,
`rule` or `motivated` seats proposing ballots, persuasion, and any LM-only behaviour.

## 2. Audit (what the design rests on)

| Fact | Source |
| --- | --- |
| How a pack answers another pack's fact. `economy` links `mineworld-happenings` **for its published event types only**, with no system dependency. It subscribes with `.subscribing_to::<HappeningBegan>()` and `<HappeningEnded>`. It states its own `prices-adjusted` and `prices-restored`, caused by those facts. A non-empty `price_modifiers` requires `happenings` to be enabled, refused by name otherwise. A kind id `economy` does not know "never matches". | `systems/economy/Cargo.toml` l.25–28; `src/system.rs` l.10, 202–220, 396–432; `src/configuration.rs` l.18–24; `ARC-88` note of 2026-10-15 |
| `economy` holds the answered modifiers in a `price-book` Process and reduces the adjustments into `Shop` | `systems/economy/src/book.rs`, `lib.rs` l.42–47 |
| `employment`'s numbers are an Interaction List section. `deduction_enabled` (default false), `per_late_minute` 0 … 10 000, `cap_per_shift`, scoped by `actor`, `target` and `place`. | `systems/employment/src/interactions.rs`; `ARC-287` |
| The section grammar is closed: "Every key is optional and no other key is accepted". The configured section is one genesis fact, and editing it is refused at resume as drift. A second file beside a section is forbidden. | `MODULE_SPEC.md` §4.2; `ARC-63`; `ARC-88` ("forbids a second file beside a section") |
| Deduction path. `late-for-shift` (to the employee and the manager). With no manager, `wage-deduction-due` is stated at once. With a manager, it waits for `penalize`. Then `economy` moves the money. Market Town's three jobs (Alice, Felix, Ivan) have **no** manager. | `ARC-287` items 1–5; `worlds/market-town/people/*.yaml` |
| The employee is disclosed their own `Employment`, including `late` (shift instants of recent latenesses, at most 20). `rule` reads `employment` by slug, as JSON, with no crate link. | `systems/employment/src/component.rs` l.292–305, 399–440; `cognition/rule-controller/src/boss.rs` |
| Market Town's rule seats are punctual (AC-Nc3-4: 0 late). `commute.mode: at-boundary` makes them late. | #677 evidence; `tools/cli/tests/punctuality.rs` l.11 |
| CLI variants are built by copying a checked-in world into a scratch directory and rewriting files | `punctuality.rs` `crowded_commute_town`, `begins_resume.rs` |
| Resume is by age: `run --save DIR --days N` resumes an existing save. `replay` re-executes and verifies. | `docs/reference/cli.md` |
| Complete affordances let any controller attempt an action from the observation alone | `ARC-34`; `CORE_CONCEPTS.md` §15.2 |

## 3. Design

### 3.1 `governance` System Pack (new, `systems/governance/`)

```text
configure   configure/governance.yaml   provisions and scheduled ballots (a plain ARC-61 file, like happenings')
provides    propose { provision, change }  complete, one offer per provision with no open ballot, to a proposer
            vote { ballot, choice }      complete, two offers (yes, no) per open ballot, to an eligible voter
                                         who has not voted; target-less, requires nothing of space
emits       governance-configured        genesis, the resolved file; SystemInternal
            ballot-opened                { ballot, provision, change, closes_at, proposer? }; Public
            voted                        { ballot, voter, choice }; the voter only (secret ballot)
            ballot-closed                { ballot, yes, no, outcome: passed | failed | no-quorum }; Public
            provision-enacted              { provision, ballot }; Public; caused by ballot-closed
            provision-repealed             { provision, ballot }; Public; caused by ballot-closed
owns        one `provisions` Process        the configuration and each provision's state (in force or not), from facts
            one `ballot` Process         per open ballot: tallies and who voted; wakes at closes_at
discloses   provisions                     to every Person: each provision's id, title and whether it is in force
            ballots                      to an eligible Person: open ballots, closes_at, whether I voted
depends on  nothing
```

```yaml
# configure/governance.yaml
provisions:
  lateness-fines:
    title: Fines for lateness        # display only; no System reads it
    in_force: false                  # at genesis
    electorate: { tag: resident }    # Persons carrying this tag; omitted = every Person
    proposers:  { tag: resident }    # who may `propose`; omitted = the electorate
    quorum: 3                        # votes cast, 1 … 10 000
    pass_permille: 501               # yes × 1 000 ≥ pass_permille × (yes + no), 1 … 1 000
    voting_minutes: 720              # 15 … 43 200
ballots:                             # scheduled by the author (the constitutional level)
  - { provision: lateness-fines, change: enact, day: 0, at: "18:00" }
```

- **Validation at load**, by name with line and column:
  - an unknown provision in `ballots`;
  - `change: enact` of a provision in force at that point of the schedule, or `repeal` of one not in force;
  - two ballots on one provision whose voting windows overlap;
  - a bound exceeded.
- **Validation at genesis:** a scheduled instant before genesis is refused as an authored-genesis error, by name
  (the `ARC-370` pattern).
- **`propose`** is refused `ballot-open` while that provision has an open ballot, and refused `PermissionDenied`
  outside the proposers.
- **`vote`** is refused as follows:
  - `PermissionDenied` outside the electorate;
  - `already-voted` (votes are final);
  - `NoSupportedInteraction` once the ballot has closed.
- **Closing.** At `closes_at` the ballot Process wakes and states `ballot-closed`. If it passed, it then states
  `provision-enacted` or `provision-repealed`. Voters who did not vote abstain, and abstentions do not count toward the
  quorum.
- **Integers only;** no draw anywhere in the pack.

- **Amended 2026-12-09 (`ARC-385`, PR G20-B, operator Q-B-1).** A Provision may also be enacted or repealed
  by the author's schedule, with no ballot: `scheduled:` in `configure/governance.yaml`. `provision-enacted` and
  `provision-repealed` are schema 2, `{ provision, ballot?, by: ballot | schedule }`, and `governance` is version 2;
  a change that makes no difference states `scheduled-change-passed-over`. The text above about ballots is
  otherwise unchanged.

### 3.2 Conditional parameter entries: `while:` (a shared, generic addition to §4.2)

Provisions cannot be declared in employment's section without a grammar change, because the grammar is closed
(§2). The smallest generic change is one optional key on **parameter entries only**:

```yaml
# configure/employment.yaml
parameters:
  - { deduction_enabled: false }
  - { while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }
```

- **Meaning.** `while: <condition>` means the entry applies only while the condition holds. A *condition* is an
  opaque id. The **owner pack** says which facts make it hold, so the SDK never learns the word "provision".
- **Opt-in.** A pack opts in by declaring, in `InteractionSection`, that it answers conditions. A `while:` key in a
  section whose owner does not opt in is refused at load, at its line and column. Rules, consequences and regions
  cannot carry `while:`, which keeps this version small.
- **Amended 2026-12-09 (`ARC-384`, PR G20-A1, operator ruling Q-G20-1 = (a)).** A region's rule entries of an
  owner that answers conditions may also carry `while:`. World-level rules, consequences and a region's parameter
  entries still cannot. The text below about rules is superseded only in that respect; the original wording is
  kept.
- **Precedence: specificity first, then condition.** The existing order is unchanged: levels (bounds, `default`,
  `extends`, the world's section, a region), then the entry naming most roles. Only between entries of **equal
  specificity** at the same level does a conditional entry whose condition holds win over an unconditional one.
  So `{ actor: alice, deduction_enabled: false }` keeps Alice exempt while `lateness-fines` is in force. An author
  who wants the Provision to reach her writes `{ while: lateness-fines, actor: alice, … }`. A conditional entry
  whose condition does not hold is ignored. Two conditional entries of equal specificity, with different
  conditions, that overlap and disagree on a field are refused at load (`AmbiguousEntries`), because the loader
  cannot prove that the two conditions never hold together. A test pins each case.
- **Bounds.** Values are decoded against the owner's bounds at load. An enacted Provision can therefore only switch
  on values the author wrote and the owner accepted.
- **Lookup.** The resolution is still the genesis fact. Lookup takes, in addition, the set of conditions that hold.
  With an empty set it returns exactly what it returns today.
- **Precedent.** `economy`'s `during:` is the same idea in an `ARC-61` file. Folding it into `while:` is a later
  option and not part of this PR.

### 3.3 `employment` answers (the `ARC-88` pattern, reused)

- **Hearing.** `employment` has a **types-only crate link** to `mineworld-governance`, for `GovernanceConfigured`,
  `ProvisionEnacted` and `ProvisionRepealed`, and no system dependency (exactly `economy` ← `happenings`). It
  subscribes to all three. The section's `while:` ids are its conditions.
- **Requirement.** A section that names any `while:` requires `governance` to be enabled, refused by name (the
  §4.2 "a section may require systems" rule).
- **Answering.** On `provision-enacted` for a provision its section names, `employment` states its own
  `provision-applied { provision }`, caused by that fact. On `provision-repealed` it states `provision-lifted`. Both facts
  are `SystemInternal`. For a provision its section does not name, it states nothing, so worlds without `while:` are
  byte-identical.
- **State.** One `employment-provisions` Process holds the conditions in force, reduced from `provision-applied` and
  `provision-lifted`. The lateness code passes that set to the lookup.
- **When a parameter counts.** The parameters in force **at the instant of `late-for-shift`** decide whether that
  lateness costs money (Q-GA-4). An open lateness keeps the bound computed then.
- **Unknown ids are refused at genesis** (review H2; a typo in an experiment arm must never make a treatment
  silently inert). `governance-configured` is a published genesis fact carrying every declared provision id.
  When `employment` has reduced both it and its own `employment-interactions-configured`, it checks every `while:`
  id of its section against the declared ids. An undeclared id is an invalid authored genesis, refused by name
  (file, entry, id, and the nearest declared ids) through the domain-neutral kernel error of `ARC-370`, so no save
  is created. If governance's fact can be reduced after employment's section, the check runs at the second of the
  two; implementation audits the genesis order and records it. `mineworld validate` reports the same refusal
  earlier, from the files.

### 3.4 How each seat decides a vote

- **`rule`: a stance as data.** It lives in `decisions.yaml` under `models: { rule: { parameters: { governance:
  … } } }` and is decoded with positioned refusals, as for `ARC-282`:

  ```yaml
  governance:
    stances:
      - provision: lateness-fines
        base: 500                       # per mille, probability of voting yes on `enact`
        per_own_lateness: -150          # per lateness in my disclosed `employment.late`
        attribute: { id: core.conscientiousness, per_level: [-200, -100, 0, 100, 200] }
  ```

  1. Compute p = clamp(0, 1 000, base + Σ adjustments).
  2. Vote yes iff `mix(seed, observer, ballot) mod 1 000 < p`. This uses the bedtime-offset pattern of
     `needs.rs`, so no Draw is consumed and other bands are unchanged.
  3. On `repeal`, the comparison is inverted.
  4. A provision with no stance entry gets no vote (abstain).
  5. A seat votes at its first consult after `ballot-opened` while awake, after a due commute and before eating and
     social. It votes from anywhere.
  6. `per_own_lateness` reads the `late` list **at the vote's consult**. The vote therefore depends on when the seat
     consults: deterministic headless, and wall-dependent when hosted, like every consult (review note).

- **`motivated`.** It uses the same pure stance function, exported from `rule-controller` the way `commute` is.
  There is one new option, `Vote`, scored `base.vote` (1 000), so it votes promptly. The yes/no comes from the
  stance, not from scoring.
- **LM seat.** The prompt carries the disclosed `provisions` and `ballots`, and the offers include both `vote`
  choices. The model decides. Nothing votes for it, and the fallback `rule` votes only if the seat is handed back.
  Its calls are recorded (`ARC-58`).
- **Human and MCP seats** see the same disclosures and offers. No client rule is involved.
- **Discussion.** It uses existing `talk` only. LM and human seats perceive `ballot-opened` and may talk about it.
  `rule` and `motivated` stances read only their own data in this PR. Persuasion is a later update function
  (`social-framework.md` §7).

### 3.5 Invariants

- **I-GA-1.** No kernel or `contracts/` change. `git diff --stat origin/main -- kernel contracts` is empty.
- **I-GA-2** (amended 2026-12-06 by operator ruling; original wording kept below; condition restored after the
  red-team re-check). A world without the `governance` pack and without `while:` produces byte-identical facts,
  printed summaries and goldens other than composition digests. (No world can have `while:` without
  `governance`: a section naming it requires governance and is refused at load otherwise, and no other pack
  opts into conditions; tested in C4 and C6.) Composition digests (snapshots, the genesis
  journal row, sealed blocks, and the baseline keys that digest them) move only for worlds that enable a pack whose
  declaration changed — here Market Town, because `employment` becomes version 3 — and are re-recorded with a reason
  line (precedent #605, #692). Ruling, relayed by the coordinator on D-GA-5: the operator, on the list item "#706
  D-GA-5, accept that Market Town's `journal-300s` and `sealed-300s` move because `employment` becomes version 3;
  re-record them with a reason line; amend I-GA-2's wording", answered "我觉得这些可以都按建议" ("I think these can all
  follow the recommendation").
  *Original (frozen 2026-12-06):* A world without `governance` and without `while:` produces byte-identical facts,
  snapshots and goldens.
- **I-GA-3.** Only `employment` changes employment's behaviour, and only to values its section declared within its
  bounds.
- **I-GA-4.** Every vote, closing, enactment and answer is a fact with a cause. Replay needs no model.
- **I-GA-5.** Every decision is integer and seeded. `governance` draws nothing.

## 4. Commit plan

### C1 — docs: ARC record, MODULE_SPEC, the pack's spec
- **Goal:** the contract text before code (`CLAUDE.md` §2.2).
- **Scope:**
  - a new `docs/decisions/ARC-NNN.md` ("Provisions: a governance pack; conditional parameter entries answered by
    their owner");
  - `MODULE_SPEC.md` §4.2 (`while:` and the term *condition*) and §4.1 (`configure/governance.yaml`);
  - `docs/DECISIONS.md` index.
  - Depends on the level-S text of `social-framework.md` (Q-GA-7).
- **Steps:**
  - [ ] Write the ARC record with the options considered: generic `while:`, per-field twin parameters, or values
    carried by governance.
  - [ ] Write the §4.2 grammar, precedence and refusals.
  - [ ] Write the §4.1 file format.
- **Validation:** [ ] `mineworld reference --check` unaffected; [ ] link check.
- **Acceptance:** every rule of §3.2–3.3 is stated once in MODULE_SPEC, and the ARC record cites `ARC-63` and
  `ARC-88`.

### C2 — sdk: `while:` conditional parameter entries
- **Scope:**
  - `sdk/rust/src/interactions/` (`decl.rs` opt-in, `section.rs` decode, `resolve.rs` precedence and ambiguity,
    `lookup.rs` with a set of conditions in force, `schema.rs`);
  - the regenerated `docs/reference/interaction-list.md` and schemas.
  - No pack opts in yet.
- **Steps:**
  - [ ] Opt-in flag, default off.
  - [ ] Decode `while` on parameter entries and refuse it elsewhere.
  - [ ] Precedence level.
  - [ ] Lookup overload; the existing lookup is unchanged.
  - [ ] Schema.
- **Validation** (`sdk/rust/tests/interactions.rs`):
  - [ ] a held condition overrides and an unheld one is ignored;
  - [ ] a non-opted pack's `while` is refused at line and column;
  - [ ] `while` in a rule, consequence or region is refused;
  - [ ] equal-specificity disagreement gives `AmbiguousEntries`;
  - [ ] out-of-bound values are refused;
  - [ ] parity: every existing section resolves identically (current test suite and goldens).
- **Acceptance:**
  - no pack's behaviour changes;
  - a planted mutation (ignoring the condition set) fails the override test.

### C3 — `governance` pack
- **Scope:**
  - `systems/governance/` (configuration, Processes, actions, facts, disclosures, README);
  - `systems/installed/` (two lines).
- **Steps:**
  - [ ] Configuration types and load refusals.
  - [ ] `provisions` and `ballot` Processes.
  - [ ] `propose` and `vote` with complete offers and refusal codes.
  - [ ] Closing and aggregation.
  - [ ] Disclosures.
  - [ ] An integer-only scan test, as in `happenings`.
- **Validation** (through the real World Pack loader in `systems/governance/tests/`):
  - [ ] a ballot passes, fails, and fails on quorum, each with exact tallies;
  - [ ] secret ballot: `voted` reaches the voter only;
  - [ ] every refusal (`already-voted`, `PermissionDenied`, `ballot-open`, closed) writes no fact;
  - [ ] repeal after enactment;
  - [ ] overlapping windows are refused at load;
  - [ ] resume with an open ballot equals the uninterrupted run.
- **Acceptance:** the facts and audiences are as in §3.1, and a mutation of `pass_permille` (≥ replaced by >)
  fails the tie test.

### C4 — `employment` answers provisions
- **Scope:**
  - `systems/employment/` (`Cargo.toml` types-only dependency, `system.rs` subscriptions, the new
    `provisions` Process, `interactions.rs` opt-in, `lateness.rs` lookup with the set, two facts);
  - a `SystemVersion` raise;
  - the README.
- **Steps:**
  - [ ] Opt in.
  - [ ] Subscribe.
  - [ ] Answer with `provision-applied` and `provision-lifted`, or with nothing when the section does not name the
    provision.
  - [ ] Pass the in-force set to the lateness lookup at the instant of `late-for-shift`.
  - [ ] Require `governance` when the section names any `while:`.
  - [ ] Refuse an undeclared `while:` id at genesis (§3.3).
- **Validation:**
  - [ ] a lateness before enactment gives no deduction; one after gives `wage-deduction-due` and `economy`'s
    `money-transferred`; one after repeal gives none;
  - [ ] a section with `while:` and no `governance` is refused by name;
  - [ ] a `while:` id the governance file does not declare is refused at genesis, with no save created;
  - [ ] precedence: an actor-scoped unconditional entry beats a held unscoped conditional one, and a held
    conditional beats an unconditional entry of equal specificity;
  - [ ] byte parity of Market Town and Social Café goldens (I-GA-2).
- **Acceptance:** each deduction's cause chain reads `late-for-shift` → `wage-deduction-due`, with
  `provision-applied` earlier in the log.

### C5 — controllers vote
- **Scope:**
  - `cognition/rule-controller/` (a new `governance.rs`, the policy decode, the precedence slot);
  - `cognition/motivated/` (the `Vote` option and `base.vote`);
  - regenerated `docs/reference/decisions.md`.
  - The LM renderer only if the generic renderer does not already show the records and offers (audit first).
- **Steps:**
  - [ ] The stance function, pure.
  - [ ] The rule band.
  - [ ] The motivated option.
  - [ ] Inertness when no ballot is disclosed.
- **Validation:**
  - [ ] stance arithmetic on its boundaries;
  - [ ] same seed gives the same votes, a different seed gives different votes;
  - [ ] no ballot means identical decisions (draw-index parity);
  - [ ] an LM seat votes from a recorded cassette with no live model.
- **Acceptance:** with no `governance`, every existing controller test and golden is unchanged.

### C6 — acceptance: the Market Town vote variant (CLI)
- **Scope:** `tools/cli/tests/governance_vote.rs`. The scratch variant copies `worlds/market-town`, then:
  - enables `governance`;
  - adds `configure/governance.yaml` (§3.1) and `configure/employment.yaml` (§3.2);
  - tags residents;
  - uses a decision list with workers on `commute: { mode: at-boundary }`, so they are late, and stance arms
    `yes-all`, `no-all` and `mixed`.
- **Acceptance (headless, `rule` and `motivated` seats, 4 days):**
  - **Every arm, every seed:** `ballot-closed` has `yes + no ≥ quorum`. A `no-quorum` outcome fails the test,
    and the per-arm tallies are asserted and recorded (review M2).
  - **AC-GA-1:** `yes-all` gives `outcome: passed` and `provision-enacted` on seeds {1, 7, 42}. `no-all` gives
    `outcome: failed` (not `no-quorum`) and no `provision-enacted`.
  - **AC-GA-2:** `mixed` gives at least one `passed` and at least one `failed` seed (not `no-quorum`) among
    {1, 3, 7, 11, 42}. The fixture's
    `base` is fixed after a recorded pilot, never tuned in code.
  - **AC-GA-3:** in enacted runs, no `wage-deduction-due` comes before `provision-applied`, at least one comes after,
    and each has a matching `money-transferred` or `deduction-unpaid`. In failed runs there are none.
  - **AC-GA-4:** `--save`, run to day 1 with the ballot open across midnight, then resumed to day 4, gives facts
    byte-identical to an uninterrupted 4-day run, for one enacted and one failed seed.
  - **AC-GA-5:** `mineworld replay` verifies both saves.
  - **AC-GA-6:** I-GA-1 holds on the PR diff.
  - **Mutation:** making employment ignore `provision-applied` fails AC-GA-3.
- **Evidence** to record: test names, counts, wall time, seeds and tallies per arm.

## 5. Failure and edge cases

| Case | Handling |
| --- | --- |
| A `while:` id that no provision declares | refused at genesis by name; `validate` reports it earlier |
| `governance` removed while the section names `while:` | refused at load by name |
| Ballot open across a save boundary | Process state comes from facts; covered by AC-GA-4 |
| Every voter asleep or absent | `no-quorum`; nothing enacted |
| Enact of a provision already in force (via `propose`) | `propose` is not offered and is refused `provision-in-force` |
| Editing `configure/governance.yaml` after a save | drift, refused at resume, as for every configuration |
| A lateness open when the provision is repealed | its bound was fixed at `late-for-shift` (Q-GA-4) |

## 6. Open questions for the freeze

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-GA-1 | Generic `while:` in the shared section grammar (§3.2), rather than per-field twin parameters in `employment`? | **Generic.** One ARC; every later owner reuses it. |
| Q-GA-2 | Governance configuration as a plain `ARC-61` file, with the electorate by tag? | **Yes**, following the `happenings` precedent. An Interaction List section for `governance` comes later, if needed. |
| Q-GA-3 | Secret ballot: `voted` audience the voter only, tallies public? | **Yes.** Research export still reads every fact. |
| Q-GA-4 | Parameters in force at `late-for-shift` decide the fine? | **Yes.** It is causal and simple. |
| Q-GA-5 | Only scheduled ballots, plus LM or human `propose`; `rule` and `motivated` never propose in this PR? | **Yes.** |
| Q-GA-6 | Aggregation: votes cast, quorum, and a `pass_permille` threshold only? | **Yes.** Other rules (plurality, unanimity) later, as catalog entries. |
| Q-GA-7 | Must `social-framework.md` level-S text land in CORE_CONCEPTS before C1? | **Yes**, as a separate documentation PR, so "Provision" is defined. |
| Q-GA-8 | Votes are final (no change of vote)? | **Yes** for this PR. |
| Q-GA-9 | The rule stance reads one's own lateness and one attribute only? | **Yes.** It is data; worlds add terms later. |
| Q-GA-10 | Precedence of `while:`: specificity first, then condition (§3.2)? | **Yes.** It keeps the one existing precedence rule; an author targets an exempted actor explicitly. |
| Q-GA-11 | Unknown `while:` ids refused at genesis via `governance-configured` (§3.3)? | **Yes.** Fail closed: a typo cannot make an experiment arm silently inert. |

## 7. Execution contract and live ledger (writable)

**Lifecycle:** `IMPLEMENTED — AWAITING REVIEW` (PR open; red-team review and the coordinator's planted mutations
pending). Not merged.

```text
PROJECT / PR          GOV-a — Provisions (research-use effort)
PRIMARY DESIGN DOC    this file; parents social-framework.md (§13.1), CORE_CONCEPTS.md (#684)
IMPLEMENTATION BASE   main ae2286097 (#684 merged); branch research/pr-gov-a-provisions;
                      worktree /Users/yuema137/mineworld-worktrees/impl-gov-a (one session)
ENDPOINT AUTHORITY    implementation, local validation, semantic commits, push of the feature branch, PR
                      creation and CI repair: authorized (coordinator dispatch; CLAUDE.md §3.4 grants of
                      2026-11-27). Merge: never by this session. Baseline re-record: STOPPED (see D-GA-5).
VALIDATION BUDGET     touched crates only (fmt, clippy -D warnings, their tests), the C6 scenario, one
                      base-vs-branch parity run; no local full workspace suite (Rule 12, R-LOAD-1)
HANDOFF               this section (no separate handoff.md, so no second tracking document in the effort)
```

Commits (one per planned commit, in plan order; SHAs in the PR body, since a commit cannot carry its own):

### C1 — docs: ARC-380, MODULE_SPEC, index, CHANGELOG
- [x] Implementation: `docs/decisions/ARC-380.md` (options a–e, cites `ARC-63`, `ARC-88`, `ARC-370`, `ARC-379`);
  `MODULE_SPEC.md` §4.1 `configure/governance.yaml`, §4.2 vocabulary row *condition*, the rules-in-use bullet,
  the `while:` subsection (meaning, opt-in, precedence, ambiguity, bounds and lookup, owner duties), the refusal
  list; `docs/decisions/INDEX.md` by `check_decision_ids.py --write-index`; a CHANGELOG line (saves of a world
  enabling `employment` need the build that made them).
- [x] Validation: `python3.12 scripts/check_decision_ids.py` → "280 decision ids, all distinct; index current"
  (ARC-380 was free on main b8932ac0d; #687 asks ARC-381). `mineworld reference --check docs/reference` passes on
  the final head (regenerated in C5b). Links written by hand checked to exist (no link-check script in the tree).
- [x] Review: every rule of §3.2–3.3 stated once in MODULE_SPEC §4.2; wording uses *Provision* and *condition*
  only (no *Measure*, *Position*); the §4.2 bullet that said "not part of this grammar until a decision record adds
  it" now cites the record that adds it.

### C2 — sdk: `while:` conditional parameter entries
- [x] Implementation: `sdk/rust/src/interactions/condition.rs` (`Condition`, grammar, `PATTERN`);
  `InteractionSection::CONDITIONS` (default false); `Fields::clear`; `ParamEntry.condition` (skipped when none);
  `section.rs` decodes `while` on parameter entries only, refusing it in rules, consequences, regions and in a
  non-opted pack's section at the decoder's position; `resolve.rs` `fold_conditional` (per level: a later
  level's unconditional entry with the same selectors clears the fields it sets; same-level, same-key entries
  combine or are ambiguous) and `conditional_ambiguity`; `Resolution.conditional` (skipped when empty),
  `parameters_while` (stable sort by `(specificity, conditional)`), `Resolved::conditions`; `lookup.rs`
  `parameters_while`, `parameters_unplaced_while`, `conditions`; `schema.rs` `while` property for opted packs
  outside regions.
- [x] Validation: `cargo test -p mineworld-sdk` all green (lib 18, `tests/conditions.rs` 9, `tests/interactions.rs`
  IB-6 property test 1 over 10 000 sections, others). `tests/conditions.rs`: held overrides / unheld ignored /
  nothing held = `parameters()`; non-opted refusal at line 2; `while` in rule, consequence, region refused at
  line 1; out-of-bound and misnamed refused; specificity beats a held unscoped conditional; held conditional
  beats equal specificity in either written order; a region's unconditional entry takes its fields back;
  `AmbiguousEntries` for different conditions, different selectors and same condition; encoding of a section
  without `while` has no new key and a conditional one round-trips.
  Mutations (planted, then restored): `held.contains(c)` → `true` fails 3 tests; `(specificity, conditional)` →
  `(specificity, !conditional)` fails 2 tests. fmt and clippy `-D warnings` clean.
- [x] Review: with `CONDITIONS = false` everywhere no pack's decoding, resolution, encoding or lookup changes
  (the conditional list is empty, the sort key is equal for every unconditional entry and the sort is stable).
  `named_classes` already walks conditional entries, so `ClassUndefined` covers them.

### C3 — `governance` pack
- [x] Implementation: `systems/governance/` (`ids`, `configuration`, `event`, `action`, `process`, `component`,
  `rules`, `system`, README); two lines in `systems/installed/`; Cargo.lock gains the crate.
- [x] Validation: `cargo test -p mineworld-governance` — unit 1, `configuration.rs` 4, `governance.rs` 6,
  `persisted.rs` 1, `no_float.rs` 1, all pass; `cargo test -p mineworld-installed-systems` passes. Exact tallies:
  passed (2, 1), failed (1, 2), no-quorum (2, 0); tie at 500 ‰ (2, 2) passes; `voted` visible to the voter only;
  refusals `PermissionDenied`, `already-voted`, `ballot-open`, closed (`NoSupportedInteraction`),
  `provision-in-force`, non-proposer each write no fact; repeal after enactment (ballot 2 proposed by bo);
  overlapping windows, an unknown provision, an inapplicable change, a bound and an unknown key refused at load
  through the real World Pack loader; a ballot not after genesis refused at genesis; a save stopped with the
  ballot open and two votes cast resumes to the uninterrupted facts byte for byte. Mutation `≥` → `>` in
  `Outcome::of` fails the unit test and `a_tie_at_the_threshold_passes`. clippy clean.
- [x] Review: the pack writes only its two Processes; offers and records read; `ballot-closed` → enactment only
  when the change still applies; ballot numbers allocated from Process state so a resume continues them.

### C4 — `employment` answers provisions
- [x] Implementation: `systems/employment/src/provisions.rs` (`employment-provisions` Process with the declared
  ids and the conditions in force; `provision-applied`, `provision-lifted`; the undeclared-id check;
  `nearest`); `interactions.rs` opts in, `requires` governance when an entry names `while:`, and every lookup
  passes the in-force set (`parameters_while`); `system.rs` declaration (+2 emitted, +5 subscribed) and
  `SystemVersion` 3; types-only `mineworld-governance` link.
- [x] Validation: `tests/provisions.rs` 5 pass: Carol late 11:00 before the enactment costs nothing, Dave absent
  12:00 after it costs 600 (`wage-deduction-due` caused by his `late-for-shift`; `provision-applied` earlier, caused
  by `provision-enacted`, SystemInternal), Bob and Dave absent on day 1 after the repeal cost nothing; precedence
  both ways (actor-scoped exempt entry beats the held unscoped one; a `while:` entry naming the role reaches it);
  an unnamed provision is not answered; an undeclared id refused at genesis in both genesis orders naming
  `lateness-fines` as nearest; `requires`. All employment and economy tests pass. Mutation: `provision-applied`
  not folded (in-force set never grows) fails 2 tests.
- [x] Review: employment never reads governance's Processes (only its published facts); economy is untouched and
  still alone moves money; the in-force set is read at `late-for-shift` (complaint, consequences), so an open
  lateness keeps its bound.

### C5 — controllers vote
- [x] Implementation: `rule-controller/src/governance.rs` (policy decode with bounds, `Stance::permille`,
  `votes_yes`, `chosen`, `vote`, `is_governance`); `RuleParameters.governance`; the vote band in `paced.rs` after a
  due commute and before eating; `offered.rs` never draws `vote`/`propose`; `motivated`: `Choice::Vote`,
  `base.vote` 1 000, no consideration, `governance` parameter, enumeration excludes governance offers; LM
  (`situation.py`, `prompt.py`): `Offer.detail` and `Situation.governance` lines, both left out of the log when
  empty.
- [x] Validation: `cargo test -p mineworld-rule-controller` 106 pass (5 new: arithmetic and clamping, decode
  refusals, votes by stance once and only with one, seeded votes with both choices among 20 seats and a different
  seed differing, no ballot = identical decisions); `cargo test -p mineworld-motivated` 58 pass (2 new);
  `uv run pytest tests/test_governance.py tests/test_leave_early.py tests/test_controller_choice.py` 22 pass —
  the LM seat votes `no` from a recorded answer, with no model; ruff, ruff format, pyright clean on the touched
  files. The LM tests that start a real server were INCONCLUSIVE locally (no built server binary on that
  path): 31 tests, not the 7 first recorded here (corrected after the red-team review of #706); CI's python
  matrix owns them.
- [x] Review: no world without `governance` discloses `ballots` or offers `vote`, so every rule and motivated
  decision there is unchanged (confirmed by the parity run below); the stance consumes no Draw.

### C5b — docs(reference): regenerated
- [x] `mineworld reference --out docs/reference`: `configure.md` and `schema/configure-governance.schema.json`
  (new file), employment's schema (`while`), `decisions.md` and its schema (`governance`, `base.vote`), README.

### C6 — acceptance: the governed Market Town (CLI)
- [x] Implementation: `tools/cli/tests/governance_vote.rs`; `variants::governed` (governance enabled and
  configured, employment's section, residents tagged; `configure:` order chosen by the test).
- [x] Validation (`cargo test -p mineworld-cli --test governance_vote`, 4 tests, 4 days each, seeds as listed):
  - every arm, every seed: one `ballot-closed`, yes + no ≥ 3, never `no-quorum`.
  - AC-GA-1: yes-all seeds 1, 7, 42 → (9, 0) passed, enacted; no-all → (0, 9) failed, nothing enacted.
  - AC-GA-2 (pilot recorded 2026-12-06 with base 500, per_own_lateness 0, then fixed as `MIXED_BASE`; with
    nine voters at p = 0.5 each seed passes with probability 1/2 (yes ≥ 5 of 9), so five seeds show both
    outcomes with probability 1 − 2 × (1/2)^5 ≈ 0.94: the arm is evidence, not tuning):
    seed 1 (5, 4) passed; 3 (5, 4) passed; 7 (3, 6) failed; 11 (5, 4) passed; 42 (3, 6) failed.
  - AC-GA-3: enacted runs: deductions after `provision-applied` 5 / 7 / 6 (yes-all 1, 7, 42), 5 / 7 / 7 (mixed
    1, 3, 11), each caused by a `late-for-shift` and answered by `money-transferred` or `deduction-unpaid`;
    failed runs: none.
  - AC-GA-4 and AC-GA-5: yes-all seed 1 and no-all seed 1 stopped at day 1 (ballot open, closes day 1 09:00),
    resumed to day 4: facts, journal, snapshots and sealed blocks equal to the uninterrupted save
    (`assert_same_history`); `mineworld replay` verifies all four saves.
  - refusals: an undeclared `while:` id refused by `run` (code `while-undeclared`) in both `configure:` orders,
    no save made, `validate` refuses it; governance left out → `validate` refused naming governance.
  - wall time: 23 s, 15 s, 13 s, 1 s on Darwin/arm64 (test profile).
- [x] Review: the test links no governance or employment crate (facts read as JSON, `ARC-35` item 3).

### Invariants
- I-GA-1: `git diff --stat origin/main -- kernel contracts` empty on the final head (checked before push).
- I-GA-2: base (ae2286097) vs branch, seed 7, 10 days, `mineworld run --save`: market-town, social-cafe and
  bodies-yard printed lines and `facts` table EQUAL; `sealed` EQUAL for social-cafe and bodies-yard and DIFFERS for
  market-town (`_evidence/gov-a/parity-result.txt`, `parity.sh`). Lakeside not run locally (needs `--packs`) and
  does not enable employment. See D-GA-5.
- I-GA-3/4/5: by construction and the tests above (only employment changes its parameters, from its own section;
  every vote, closing, enactment and answer is a caused fact; no float, no draw in governance).

### Bounded discoveries and decisions
- **D-GA-1 (genesis order).** Configuration facts are seeded in `configure:` order, an author's choice, so either
  of `governance-configured` and `employment-interactions-configured` may come first. Employment checks at the
  second (the Process holds governance's declared ids; the section's ids are read from its component). Tested in
  both orders (C4) and through the CLI (C6).
- **D-GA-2 (`InvalidGenesisContent.subject`).** The kernel error needs an `EntityKey`; no entity is to blame for an
  undeclared id or an early ballot, so `subject` is the id itself (a legal key by grammar). Recorded in ARC-380. No
  kernel change.
- **D-GA-3 (a ballot at the genesis instant).** A Process cannot be due at the instant it starts, so a scheduled
  ballot must open strictly after genesis; one at or before it is refused (the design said "before").
- **D-GA-4 (run-time pass-over).** A scheduled ballot whose provision has an open (proposed) ballot, or whose change
  no longer applies after an earlier ballot failed, opens nothing. The load check reads the schedule as though
  every earlier ballot passed. *Revised in review round 1 (coordinator ruling):* the pass-over is no longer silent —
  the pack states `ballot-passed-over { provision, change, entry, reason: already-open | change-not-applicable }`,
  Public, caused by the provisions Process; MODULE_SPEC §4.1 lists it with the other governance facts and ARC-380
  names it. A governance-owned event type only; no kernel or contracts change.
- **D-GA-5 (STOP: composition-carrying baselines).** `employment`'s declaration now subscribes to governance's three
  facts and emits two, and its version is 3 (C4's frozen scope). The kernel's composition, which every snapshot and
  the genesis journal row carry, therefore changes for every world that enables employment (Market Town only).
  Facts and printed summaries are byte-identical (I-GA-2 evidence), but the market-town keys of
  `scripts/baselines.txt` that digest the composition (journal-300s, sealed-300s; precedent: #605 bodies v10,
  #692 bodies v11) will move in the nightly. I-GA-2's "snapshots and goldens" cannot hold literally for Market
  Town under C4's own scope. **Not re-recorded**: the lane brief says a moved key is a defect, not something to
  re-record away, so the decision is the coordinator's (accept the composition move and re-record market-town's
  composition keys with a reason line, as #605 did; or amend I-GA-2's wording to "facts and summaries").
- **D-GA-6 (`mineworld-attributes-model` in `rule-controller`).** The stance's attribute term needs the rank of a
  disclosed level; the model crate's `Disclosed` is the one reader (as `motivated` and `employment` use it). An
  edge to an existing workspace crate, not a new dependency.
- **D-GA-7 (LM renderer).** Audit: the generic renderer showed two identical "vote" offers and no ballot. It now
  adds each governance offer's choice and ballot and a line per provision and open ballot; both are omitted when
  empty, so existing logs and goldens are unchanged.
- **D-GA-8 (tests location).** C2's tests are a new `sdk/rust/tests/conditions.rs` (the existing
  `tests/interactions.rs` is the IB-6 property test); decoding is driven through `serde_json`, which reports line
  and column like the loader's YAML decoder.

### New debt (disposition)
- `sdk/rust/src/interactions/resolve.rs` 501 → 628 lines (past ~500): conditional folding lives beside the level
  folding it mirrors; split only if a second dimension arrives. `section.rs` 1 013 → 1 062 (existing debt, +49).
- `situation.py` 565 → 627, `motivated/src/options.rs` 561 → 575, `employment/src/system.rs` 480 → 495: small
  growth; the logic went to new modules (`provisions.rs`, `governance.rs`).
- The undeclared-id check is per owner (review r2 residual): lift into the SDK when a second owner opts in.

### Not run locally
The full workspace suite (CI on the exact head is the gate); the long-profile parity record and the nightly
baselines; the LM tests that need a real server binary (31, CI's python matrix).

### Review round 1 (red team `_reviews/706-20261206.md`; coordinator rulings, 2026-12-06)
Verdict on 6bf204bdf: FAIL until R1, then PASS-WITH-NITS. Done in one push, with origin/main merged (faf89e396:
#677, #690, #659; one conflict in `motivated/src/parameters.rs`, resolved as `eat` from main plus `vote`, 18
options).
- [x] **R1, residents vote from their own disclosed situation, end to end.**
  - Implementation: `governance_vote.rs::r1_each_voter_votes_from_its_own_disclosed_lateness`, an arm with base
    1 000 and `per_own_lateness` −1 000, run twice on seed 1: Felix a `rule` seat, then a `motivated` seat.
    `rule-controller` `governance_tests.rs::the_attribute_term_reads_my_disclosed_level` drives the attribute term
    through `Disclosed` from a schema-3 `traits` block.
  - Validation: per voter, from the save's `voted` facts, every voter with its own `late-for-shift` before its
    vote voted no and every other voted yes. 9 voters in each run; Felix (#15, late on day 0 under the boundary
    commute) voted no as `rule` and as `motivated`, everyone else yes. PASS.
  - Mutation "`own()` ignores the record" (`Own::default()`): the R1 CLI test FAILS, and so do 2 rule-controller
    tests (the attribute term and the lateness-seeded one). Restored.
  - Limitation: Market Town enables no `attributes` pack, so the attribute term is covered by the unit test
    over a disclosed block, not by the CLI arm.
- [x] **AC-GA-2 as evidence.** The pilot's probability is recorded next to it (≈ 0.94 for a fair coin over five
  seeds). After the merge the outcomes are unchanged: passed on 1, 3, 11, failed on 7, 42.
- [x] **Item 2, pass-over is a fact** (D-GA-4 above).
  - Validation: `governance.rs::a_scheduled_ballot_that_opens_nothing_is_a_fact_with_its_reason` covers both
    reasons. `already-open`: Ada proposes at 00:30 and the 01:00 scheduled ballot is passed over, only one
    `ballot-opened`. `change-not-applicable`: the enactment closes `no-quorum` and the 03:00 repeal is passed
    over, entry 0. governance tests 14 pass.
- [x] **Item 3, the in-force set fails closed.**
  - Implementation: `provisions::in_force` returns `Result`; `parameters`, `complaint` and `consequences`
    propagate it, so a lateness cannot be reduced over an unreadable record. `admit` refuses `PreconditionFailed`.
    A perception (offers, `late_staff`) shows nothing rather than failing.
  - Validation: `provisions.rs::an_unreadable_in_force_record_is_an_error_not_an_empty_set` corrupts the
    `employment-provisions` state in a snapshot, restores it, and Carol's late arrival is refused with
    `ProcessNotRunning`. Planting the old `.ok().flatten()` turns it red. Employment and economy tests pass.
- [x] **Item 4, parity fails closed and Lakeside runs.**
  - Implementation: `_evidence/gov-a/parity.sh` reports NOT RUN, exit 1, for a world whose run or save fails
    on either side, and passes `--packs entities --packs presentation/mineworld-default`.
  - Validation: re-run against main as merged (c6a1cd3ef) vs the branch, seed 7, 10 days. market-town lines
    and facts EQUAL, sealed DIFFER (D-GA-5); social-cafe, lakeside (31 793 facts on both sides) and bodies-yard
    lines, facts and sealed EQUAL. `_evidence/gov-a/parity-result.txt`.
- [x] **Item 5, `while:` in reference lists.** The frozen design says "parameter entries only" and never "the
  world's section only", so the spec sentence is amended (MODULE_SPEC §4.2): accepted on the world's section and
  on an owner's compiled reference lists, which are written in code; never in a region.
- [x] **Nits recorded, not fixed.**
  - D-GA-7 keys on the bare action names `vote`/`propose`; the SDK `check_conditions` helper and the duplicated
    Levenshtein go to issue #710.
  - `section.rs` (1 013 → 1 062), `resolve.rs` (501 → 628) and `situation.py` (565 → 627) are growth in
    existing debt: issue #711.
  - Ledger corrected: 31 LM tests were INCONCLUSIVE locally, not 7.
- [x] **CI on 6bf204bdf:** removability shards (3d 2/6, lm 2/6) failed `client_text::the_catalogs_are_complete_and_consistent`:
  the shared catalogs lacked `action.vote` and `action.propose` (codes a System Pack sends). Added to `en.po` and
  `zh_Hans.po`; `messages.pot` regenerated (`MINEWORLD_WRITE_POT=1`); `cargo test -p mineworld-acceptance --test
  client_text` 6 pass. D-GA-9: a new action type needs its client catalog entries.
- [x] **D-GA-5 baselines, ruled 2026-12-06 evening.** The operator accepted the recommendation
  ("我觉得这些可以都按建议", relayed by the coordinator). I-GA-2 is amended in §3.5, dated, with the original wording
  kept.
  - Steps: merged origin/main (06f38b417, then a76ed0a93). Recorded the long profile on a76ed0a93 through the
    heavy-job slot (`ci_parity.py record --profile long`, 2 922 s, Darwin/arm64). Ran `baseline write` into a
    scratch copy and spliced only Market Town's moved key into `scripts/baselines.txt`
    (`_evidence/gov-a/splice.py`, which refuses if any other key moved). Every existing reason line is kept, and
    one is added.
  - Keys: only `sealed-300s` moved, `93c990a5…` → `40aa4eb8…`. The genesis composition lives in sealed block 1.
    `journal-300s` did not move, against the expectation of two keys.
  - `summary-300`, `summary-1000`, `summary-300s` and `facts-300s` are unchanged.
  - `baseline check` PASS for all four worlds (bodies-yard, lakeside, market-town, social-cafe).
- [x] **D-GA-10 (found by the first long record, fixed).**
  - Finding: the first record (on 06f38b417) also moved Market Town's `summary-300` and `summary-1000`. The only
    differing line was the in-memory header, `decisions a2a0e779…` (main) vs `8127dd90…` (branch): `run` digests the
    decision list's canonical encoding, and `RuleParameters` serialized an empty `governance` block.
  - Fix: the block is left out of the encoding when it has no stance, as are motivated's `governance` and
    `base.vote` at its default (plain comments, so the generated reference is unchanged). The header is main's
    again, so no decision list without governance digests differently.
  - Why the earlier evidence missed it: the round-1 parity script drops the header line.
  - Validation: on the merged base `a7559b9d7` and on the branch, the 1-day header reads `a2a0e779a366a6e1`. The
    second record leaves every summary key equal.
- [x] **Fixtures that pin Market Town.**
  - Searched `tools/cli/tests/fixtures`: `posture_life/market-town-seed-7-3-days.txt` (posture_life),
    `pre-n2-market-town/` (sleep_until) and `pre-fe-save/` (food_energy) are the Market Town ones. The other
    pinned fingerprints are Social Café, Lakeside or attributes fixtures.
  - `cargo test -p mineworld-cli --test posture_life --test sleep_until --test food_energy` passes unchanged, so
    no fixture needed re-recording and no day, consult, request or activity line moved.
- Local validation on this round:
  - `cargo test` passes for governance, employment, economy, rule-controller, motivated and
    `mineworld-cli --test governance_vote` (5 tests).
  - `mineworld reference --check` is current; `check_decision_ids.py` is current; fmt and clippy
    `-D warnings` are clean on the touched crates.

### Review round 3 (red team re-check of 69610b609: PASS-WITH-NITS, one question)
- [x] **Q1.** The amended I-GA-2 had dropped "and without `while:`". I restored the condition rather than widening
  the claim. A world cannot have `while:` without `governance`: the section then requires governance and is
  refused at load, and no other pack opts into conditions (C4 `a_section_naming_while_requires_governance`;
  C6 refusal test). The wording now reads "goldens other than composition digests".
- [x] **D-GA-10 pinned by fast tests.**
  - `rule-controller` `a_rule_block_without_governance_encodes_as_before_arc_380`: the default `rule` block encodes
    exactly the pre-ARC-380 keys `boss`, `commute`, `needs`, `pricing`; one stance adds `governance`.
  - `motivated` `a_motivated_block_without_governance_encodes_as_before_arc_380`: no `governance` key and no
    `base.vote` at the default; `vote: 900` or one stance appears.
  - CLI `market_towns_decision_digest_is_unchanged_by_arc_380`: Market Town's 1-day `run` header ends
    `decisions a2a0e779a366a6e1 (11 rule)`, main's value.
  - Planted: removing the rule block's `skip_serializing_if` fails the rule unit test and the CLI pin. Removing
    `base.vote`'s fails the motivated unit test; the CLI pin does not catch it, because Market Town has no
    motivated seat. Both restored.
- [x] **Nits.**
  - `DEFAULT_VOTE` is the one constant, used by `Settings::with_table` and the encoding test.
  - `GovernancePolicy::is_empty` compares with `Default` as a whole.
  - `parity.sh` keeps the run header and normalises only the save path. It was not re-run (the base binary is
    deleted for disk); the long record's in-memory summaries, which include the header, stand as that evidence.
  - Ledger D-GA-10 now attributes the digests correctly: main `a2a0e779…`, branch `8127dd90…` before the fix.
