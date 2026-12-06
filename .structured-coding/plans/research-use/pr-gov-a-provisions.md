# PR GOV-a — Provisions: a vote that changes a rule, answered by its owner

**Lifecycle:** `DRAFT, questions ruled 2026-12-06; freeze pending red-team re-review of r2` (operator ruling: every
open question answered as recommended, `social-framework.md` §13.1). Not frozen; the coordinator freezes it. Revision r2 (2026-12-06): applies red-team review `_reviews/679-20261206.md`
(H1 terms, H2 unknown ids refused at genesis and precedence stated, M2 non-vacuous acceptance, M4 wording). Implementation needs the operator's `DESIGN FROZEN` header and a filled
execution contract (`CLAUDE.md` §3.1). Nothing here is authorized yet.
**Effort:** `research-use`. **Direction:** [`person-model.md`](person-model.md) stage P-1, which the operator
ruled to come first after MVP-0A (§9.1 there). **Ontology:** [`social-framework.md`](social-framework.md), where
this PR is the first instance of shape (c), collective choice, and of a Provision (§§6.2, 7).
**Audit base:** `origin/main @ 963f0ae5`. Branch `docs/plan-social-framework`.
**Order:** after the errand fix [`../mvp0/pr-s35-ni-food-errand.md`](../mvp0/pr-s35-ni-food-errand.md).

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
- **I-GA-2.** A world without `governance` and without `while:` produces byte-identical facts, snapshots and
  goldens.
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
