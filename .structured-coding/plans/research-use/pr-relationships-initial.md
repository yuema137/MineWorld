# PR RI: authorable initial acquaintance, so housemates and spouses start out knowing each other

## DESIGN FROZEN

**Design revision:** r2 (2026-12-22): r1 (head `72edfd942`) plus the operator's rulings and every item of the red-team
review.
**Approved by / evidence:** the operator, 2026-12-22, relayed by the coordinator, who instructed this freeze:
- **starting levels by relationship type** (Q-RI-2): spouses Close, adult relatives Friend, roommates Friendly, each with
  a cited basis, and stated as the model's own levels rather than measured values;
- **authored ties are prior history** (Q-RI-3): no `became-acquainted` at genesis, and first met is "before the world".

Red team: `/Users/yuema137/mineworld-worktrees/_reviews/847-20261213.md`, PASS-WITH-NITS on r1; C1–C3 and the three
added mutants are folded in (§9). Q-RI-1, Q-RI-4 and Q-RI-5 were not named one by one in the relayed ruling. They stand
as recommended, which the review found correct (§8).
**Frozen scope:** §§1–8. §9 (ledger) and the check boxes stay writable.
**Implementation base:** `origin/main` with FR-1 (#861) merged (§3.4). Audited at `8167836a2`; `systems/relationships` is
unchanged from there to `c97ea23e1`.
**Execution contract:** §10. **Lifecycle:** FROZEN, not started.

**Requested by:** the operator, 2026-12-13, ruling on #844's review item R2 / gap G-LT-9, relayed by the
coordinator: "the relationships pack gets an authorable initial-familiarity section, so housemates and spouses start
out knowing each other. Write it as a short separate PR design: the owner is relationships, with an ARC entry and
operator questions. Don't fold it into #844."

**Relates to:** `ARC-28` (relationships are a `knows` edge with values this pack reduces), `ARC-31` (a section is
owned by one pack), `ARC-86` (decay and the acquaintance cap), `ARC-370` (contradictory genesis content), `ARC-388` (the
`home` pack, the nearest precedent for a person section seeded at genesis), `ARC-396` (FR-1's `Wording`),
`pr-large-towns.md` D-LT-2 and gap G-LT-9.

**Owner:** `relationships` (`systems/relationships`), and nobody else (I-RI-1).

---

## 1. Problem

Step LT's D-LT-2 says a household's members are authored with "initial familiarity between housemates, through the
existing `relationships` section". The LT-c audit (`pr-large-towns.md` §15.1, C0) found that no such section
exists. Today a person comes to know another only by reduction of another pack's fact (`spoke`, `invitation-accepted`,
`invitation-declined`, `group-activity-ended`), and each builds `RelationshipValues::met(at, by)` from zero
(`systems/relationships/src/component.rs`).

So in Larkfield a married couple and their adult children start as strangers. The red team calls this "severe for
realism and for T1", because it is the starting condition of a tie-formation study.

## 2. Audit

| Area | Finding |
| --- | --- |
| Sections | `relationships` authors nothing in a person file. Its only authored input is `configure/relationships.yaml` (the Interaction List: `rules`, `parameters`, `consequences`). |
| State | `Acquaintances` per person: `(counterpart, RelationshipValues { familiarity 0..=1000, regard -1000..=1000, exchanges, activities_shared, first_met, first_met_by, last_contact })`. |
| Edge | `knows`, directed, formed by `world.relate` in `apply` (`system.rs`) together with `became-acquainted`. |
| Levels | Derived, never stored (`level.rs`): Friendly ≥ 300/100, Friend ≥ 600/300, Close ≥ 900/600 (familiarity/regard). A crossing is stated as `relationship-changed`. |
| Cap | `known_at_most` (default 150) evicts the weakest tie, stating `acquaintance-forgotten`. It is scoped by the holder alone (`FIELD_ROLES`), never by place. |
| `acquaint` rule | Declared with roles `actor`, `target`, `regional: false`; the pack does not set `CONDITIONS`. So today a rule with a `place`, in a region, or with `while:` **cannot be written**: the decoder refuses it. Every rule an author can write is unconditional. |
| Decay | Lazy, from `last_contact` (`ARC-86`). |
| Disclosure | `Acquaintances` is disclosed to its holder alone. |
| **Who reads it** | The LM controller **does not** read the disclosed `acquaintances` record (no reader under `cognition/lm-controller/src`): it learns of a tie only from perceived facts. `motivated` reads familiarity and regard. The 2D HUD lists names. The agent client (`clients/agent/.../disclosed.py` `acquaintances`) **drops the whole entry** when any of its numbers, `first_met` included, is not an integer. |
| Seeding | An owner's `seed` sees entities but no state (`authoring/src/section.rs`, `Seeding`). A check that needs the configured list belongs in the owner's reduction, during genesis. |
| Precedent | `home` (`ARC-388`): a person section `home: { place }`, seeded at genesis by a section fact, reduced by its owner alone, refused with any other causation. |

Two consequences for r1's proposal. If the section's fact were `SystemInternal` and no `became-acquainted` were stated, an
LM-driven spouse would never learn that they have a spouse: a mechanism whose effect the Person cannot perceive
(`ENGINEERING_RULES.md` §23, E-3). And a `first_met` of "none" would delete the spouse from an agent player's list.
§3.2 and §3.3 settle both.

## 3. Design

### 3.1 The section: `knows:` in a person file, owned by `relationships`

```yaml
# people/maria-lopez.yaml
knows:
  - { person: daniel-lopez, level: close }
  - { person: ana-lopez,    level: friend }
  - { person: old-rival,    familiarity: 700, regard: -200 }   # the explicit form
```

- **Directed, like the edge.** Each file states what its own person holds about others. A spouse's file states the
  other direction, so asymmetry stays possible and nobody authors another person's mind.
- **Two exclusive forms.** Either `level: close | friend | friendly | acquaintance`, or both `familiarity` (0 … 1 000) and
  `regard` (−1 000 … 1 000). A level means **the lowest values that read as that level**: 900/600, 600/300, 300/100, 0/0.
  One table in `level.rs` states them and `level()` reads the same table, so the two cannot drift. The explicit form
  exists because a level cannot say "knows well, dislikes".
- **No default regard.** An entry giving only one of the two numbers is refused.
- `exchanges` and `activities_shared` start at 0. They count events in the world, and none has happened.
- **These are the model's own levels, not measured quantities.** 900 is this pack's Close familiarity threshold. The section's schema text
  and MODULE_SPEC say so.

**Refused by name:**

| What | Where |
| --- | --- |
| an unknown key; both forms or half of one; a value out of bounds; a counterpart listed twice | decoding, at its line and column |
| a key that is not a declared Person | the loader, through `references` |
| the person themself | `seed` |
| more entries than the holder's `known_at_most` | the genesis reduction, `InvalidGenesisContent` (`ARC-370`), field `knows` |
| a pair an unconditional `acquaint` rule forbids | the genesis reduction, the same |
| the section in a world without `relationships` | the loader (`ARC-31`) |

`mineworld validate` builds the world, so it reports all of them and no save is made.

**Conditional rules and prior history (review C1).** A load is refused only when an **unconditional** forbid matches the
pair, whatever the place and whatever is in force. A place-scoped, regional or `while:` rule governs acquaintances *made
in the world*, never history before it. Today the audit shows that every `acquaint` rule is unconditional, so the check is
the existing one; the refusal of the conditional forms is pinned by a test. A later PR that makes `acquaint` regional or
conditional must keep this rule, and T-6 then gains its positive case. `known_at_most` is read as every other read of it
is: resolved for the holder with **no place**.

### 3.2 Genesis: prior history, not an event

- The section states one fact per entry, `acquaintance-authored { person, counterpart, familiarity, regard }`, at genesis
  only. Any other causation is refused (`authored-after-genesis`). The pack reduces it into `Acquaintances` and the
  `knows` edge, written together as always, with:
  - `last_contact = genesis`, so decay counts from the world's start;
  - `first_met` = **none**, "before the world" (review C2);
  - `first_met_by` = the section fact.
- **No `became-acquainted`.** Nobody met at the world's start.
- **No `relationship-changed` either.** Nothing changed: the level was already so. r1 proposed stating the climb from
  `acquaintance`; that is the same false history as a first meeting.
- **The fact is perceived by its holder alone** (`Visibility::Participants`, with the holder as the only participant), and
  it is biographical. This replaces r1's `SystemInternal`. It is how an LM-driven Person knows who their household is, and
  how a biography can open with the ties a person began with. The counterpart does not hear it: how Maria regards Daniel is
  Maria's to know (`INV-13`), and Daniel's own entry is stated to Daniel.
- `RelationshipValues::first_met` becomes `Option<WorldTime>`. A tie formed in the world encodes exactly as today (the
  bare number); only an authored tie encodes `null`. The component's schema stays 1, since no save with an authored tie can
  predate this PR.

### 3.3 What a person is told

The pack words the fact through FR-1's `word_fact`, as plain description (E-5), by its level:

| Reads as | Wording, first person |
| --- | --- |
| Close | "I have known {0} since long ago; we are close." |
| Friend | "I have known {0} since long ago; {0} is a friend." |
| Friendly | "I have known {0} for some time; we get on." |
| Acquaintance, regard ≥ 0 | "I already know {0}." |
| Acquaintance, regard < 0 | "I already know {0}; we do not get on." |

The sentence states no relation type: `relationships` does not know what a marriage is, and partnership is a later
institution (G-LT-2). `{0}` is a typed reference, so the reader substitutes the name **it has learned**. A name still reaches
a Person only by perceiving its bearer (`naming`). Housemates who begin in the same home perceive each other at the
start; one who begins elsewhere is "someone" until they meet. That limit is recorded as G-RI-1, not patched here.

The agent client's `AcquaintanceLine.first_met` becomes `int | None`, where `None` means before the world, and the reader
keeps the entry.

### 3.4 Dependency on FR-1

FR-1 (#861) is ahead in the merge order and introduces `word_fact`. Without it an LM would read
"acquaintance-authored at somewhere, with me". RI-a therefore starts after FR-1 merges, and adds no plug-in to the
cognition registry that FR-5 deletes.

### 3.5 What the town generator (LT-d) then writes

Every member of a household gets a `knows:` entry for every other member, by relationship type:

| Relationship | Level | Basis (all are evidence for the *ordering*; none measures this pack's scale) |
| --- | --- | --- |
| spouse or partner | `close` | 85 % of US adults with a spouse or partner say they are extremely or very close to them, the highest of the relations asked (Pew Research Center, survey of 6 871 adults, June 2025, published 2026-04-07). The spouse is the most often named kin confidant: 30.2 % in 1985 and 38.1 % in 2004, of all respondents, married or not (McPherson, Smith-Lovin & Brashears 2006, *ASR* 71:353, Table 2) |
| adult relative (parent and adult child, siblings) | `friend` | Extremely or very close: 65 % to a parent, 54 % to a sibling (the same Pew survey). In the 2004 GSS 21.1 % named a parent and 14.1 % a sibling: close, and less so than a spouse |
| roommate | `friendly` | People interact with those housed near them and form lasting friendships with only "a subset" of them (Marmaros & Sacerdote 2006, *QJE* 121:79, abstract). Living together gives familiarity and regular contact, not friendship by default |

- The review cited the spouse as "the alter most often named". The table does not support that as written: *friends* were
  named by more respondents (73.2 % and 50.6 %). The statement above is the one the table supports.
- **A couple is not always close**, and 15 % of those surveyed did not say so. The generator writes the type's level for every
  pair; variation between pairs is a possible later refinement, recorded as G-RI-2.
- **A level's lowest values sit on the threshold.** One declined invitation (−30 regard) takes a Close tie to Friend, and in a
  world that configures decay the reading falls at once and is stated at the next contact. This is the arithmetic of `ARC-28`
  and `ARC-86` applied to history, not a new rule. T1's pre-registration states the starting values, and reads an early
  `relationship-changed` of an authored tie with this in mind.
- The persona still names nobody (I-LT-4).

## 4. Decision record

**ARC-398 — An acquaintance may be authored at genesis by the person who holds it, as prior history.** Owner
`relationships`; amends `ARC-28`: an acquaintance is either authored by the holder's section at genesis or reduced
from another pack's fact, never anything else. It has no first meeting in the world: no `became-acquainted`, and `first_met` is
none. The section is directed, and bounded by the world's unconditional `acquaint` rules and by `known_at_most`. The
number is the next free one on 2026-12-22, checked over `main`, every remote branch and every worktree: `main` holds up to `ARC-397`,
#862 holds `ARC-393` and #861 `ARC-396`. The record itself is written by RI-a.

## 5. Invariants

- **I-RI-1.** `relationships` alone owns `Acquaintances` and `knows`. No other pack writes either.
- **I-RI-2.** A world with no `knows:` section states byte for byte the facts it states today, and its disclosed
  records are byte-identical. The one difference is the genesis **composition**: `relationships` declares one more
  fact, so its `SystemVersion` rises (from 3, or from whatever MC-1 has made it). Digests that include the composition move and are re-recorded; a save made
  by an earlier build is refused by name, as for every version change.
- **I-RI-3.** After genesis an authored tie behaves as one formed by meeting at the same values: it decays, counts toward
  the cap, is ranked for eviction, crosses levels and is disclosed the same way. Only its history differs (`first_met`,
  and no `became-acquainted`). Evicted and met again, it forms afresh with a `became-acquainted`, as `ARC-86` says.
- **I-RI-4.** Authoring never bypasses an unconditional `acquaint` rule or the cap.
- **I-RI-5.** An authored tie is told to its holder and to nobody else.

## 6. Tests and mutants

| ID | Test (owner: in-process unless said) | Mutant it catches |
| --- | --- | --- |
| T-1 | `knows:` both ways: each holds the authored values and both edges exist. Each `level` gives its table values, and `level()` reads them back as that level | M-1 the section parsed and not reduced; M-2 a level table that disagrees with `level()` |
| T-2 | A one-way entry leaves the other direction empty | M-3 the reduction made symmetric |
| T-3 | Genesis states no `became-acquainted` and no `relationship-changed`; `first_met` is none, `first_met_by` the section fact; the two then talk, and still neither is stated | M-4 a `became-acquainted` for an authored tie; M-5 `first_met = genesis` |
| T-4 | Each refusal of §3.1 by name: self, non-person, duplicate, out of bounds, both forms, half a form, over `known_at_most` | M-6 each check dropped, one at a time; M-7 `regard` silently defaulting |
| T-5 | A forbidden pair (`acquaint`, forbid, by class) is refused at genesis, naming the holder; no save is made | M-8 authoring bypasses the list |
| T-6 | An `acquaint` rule in a region, with `place`, or with `while:` is refused by the decoder (today's grammar). The day one is allowed, this test fails and must state that an authored tie loads under it | M-9 a conditional or place-scoped forbid refusing an authored tie |
| T-7 | Decay from genesis: a value read after `familiarity_decay_days` follows the curve from `last_contact = genesis` | M-10 `last_contact` unset or the epoch |
| T-8 | The fact reaches its holder worded by level and reaches neither the counterpart nor a bystander | M-11 the counterpart admitted; M-12 `SystemInternal` |
| T-9 | Every bundled world: facts and disclosures unchanged; only the composition differs | M-13 an empty section emitting facts |
| T-10 | Agent client: an entry with `first_met: null` is kept and shown as before the world | M-14 the reader dropping it |
| T-11 | Real binary: `validate` → create → perceived by each seat → talk → persist → kill → restart → the same acquaintances; `mineworld biography` begins with the tie | M-15 the fact not persisted, or not biographical |

## 7. PR and commit plan

**RI-a (code)**, one PR, size S–M, three commits. **RI-b (content)** is LT-d's: the generator writes §3.5's entries, in Step
LT, not here.

### C1 `feat(relationships): a person file may state whom its person already knows`

1. **Goal.** The section, the fact and its reduction. First, because everything else reads them.
2. **Scope.** `systems/relationships/src/{section.rs (new), event.rs, component.rs, level.rs, system.rs, codec.rs, lib.rs}`; the
   pack's registration in `systems/installed`. **Non-goals:** the increments, decay, levels' thresholds, the kernel, the loader.
3. **Implementation.**
   - [ ] `AuthoredKnows` with the two exclusive forms, bounds and duplicate check; `SECTION = "knows"`, `CARRIED_BY = [Person]`, `references`
   - [ ] the level table in `level.rs`, read by both `level()` and the section
   - [ ] `AcquaintanceAuthored` (schema 1, holder-only audience, in `BIOGRAPHICAL`); the pack subscribes to it and emits it
   - [ ] the genesis reduction: causation, `acquaint`, cap; edge and entry together; `first_met: Option`
   - [ ] confirm that the configured facts are reduced before the person sections' (`worldpack/src/configure.rs`); if not, the checks run
     when the later of the two arrives, as `ARC-370` does
4. **Validation.** T-1 … T-7. No Gate.
5. **Acceptance.** Each row's observable; M-1 … M-10 caught.
6. **Failure cases.** Every refusal stops the load and leaves no save. `known_at_most` lowered below the entries: refused, never evicted at
   genesis. A replay reduces the logged fact and never re-reads the file.
7. **Commands.** `cargo test -p mineworld-relationships`; `cargo clippy -p mineworld-relationships -- -D warnings`.
8. **Boundary.** One pack and its registration line.

- [ ] Implementation · [ ] Validation · [ ] Review (single ownership; no second copy of the thresholds)

### C2 `feat(relationships,agent): the holder is told of a prior tie; first_met may be before the world`

1. **Goal.** E-3: the tie is perceivable by every Controller kind.
2. **Scope.** The pack's `wording.rs` (FR-1's shape); `clients/agent/src/mineworld_agent/{disclosed.py, models.py}` and its generated tool
   reference. **Non-goals:** cognition's renderer registry, prompts, clients 2D and 3D.
3. **Implementation.** [ ] the five sentences; [ ] the wordings fingerprint re-recorded; [ ] `first_met: int | None`.
4. **Validation.** T-8, T-10. No Gate: no model behaviour is claimed.
5. **Acceptance.** The holder's perceived stream holds the sentence; the counterpart's does not hold the fact.
6. **Failure cases.** An unlearned name renders as the reader's "someone" (G-RI-1), never as an identifier.
7. **Commands.** `cargo test -p mineworld-relationships`; `uv run --locked pytest clients/agent`; ruff; pyright.
8. **Boundary.** What a person is told, and one client field.

- [ ] Implementation · [ ] Validation · [ ] Review (the words describe and do not instruct, E-5)

### C3 `test(cli),docs: real binary, parity, MODULE_SPEC, ARC-398`

1. **Goal.** The integration checkpoint and the record.
2. **Scope.** `tools/cli/tests/` (one new file); `docs/MODULE_SPEC.md` §4.1; the pack's README; generated `docs/reference`;
   `docs/decisions/ARC-398.md` and `INDEX.md`; the digests I-RI-2 names.
3. **Implementation.** [ ] T-11; [ ] T-9 against the base build, `home`'s I-H5 precedent; [ ] the documents.
4. **Validation.** T-9, T-11.
5. **Acceptance.** Base and head fact logs of every bundled world are equal; only composition digests move, each listed with its reason.
6. **Failure cases.** Any other fact moves: stop (§10).
7. **Commands.** The two named tests of `mineworld-cli`; the documentation generators' `--check`.
8. **Boundary.** No behaviour change.

- [ ] Implementation · [ ] Validation · [ ] Review (English authoritative; mirrors stay mirrors)

**Test ownership.** Static: clippy, ruff, pyright. In-process: T-1 … T-8, T-10. Real binary: T-9, T-11. Gate 1: not
required.

## 8. Operator questions

| ID | Question | Outcome |
| --- | --- | --- |
| **Q-RI-1** | The section in the holder's person file, directed, or a world-level file of pairs? | **The person section**, as recommended (review: "correct", "right"). Its entries take a level or explicit values, following Q-RI-2 |
| **Q-RI-2** | What do housemates start at? | **Ruled 2026-12-22:** spouses Close, adult relatives Friend, roommates Friendly, with cited bases, as the model's own levels (§3.5) |
| **Q-RI-3** | What does genesis state? | **Ruled 2026-12-22:** prior history: no `became-acquainted`, first met before the world. Following the same reason, no `relationship-changed` (§3.2) |
| **Q-RI-4** | May an authored list exceed `known_at_most`? | **Refused at load**, as recommended |
| **Q-RI-5** | An interim line in the persona? | **No**, as recommended (review: "agreed") |

## 9. Ledger

- 2026-12-13: draft r1 written from the audit of §2; no implementation.
- 2026-12-22: r2, frozen on the coordinator's instruction with the operator's rulings.

| Review item | Disposition |
| --- | --- |
| C1 conditional rules | §3.1: only an unconditional forbid refuses; `known_at_most` is resolved with no place; T-6. Found while folding: no conditional `acquaint` rule can be written today |
| C2 no invented first meeting | §3.2: no `became-acquainted`, `first_met` none, `first_met_by` the section fact, `last_contact` genesis; T-3 |
| C2's optional level fact (`relationship-changed` with `how: authored`) | Not taken. It would add a field to a fact every world states. The section fact itself, perceived by its holder and biographical, does that job |
| C3 levels by type, with a basis | §3.5, sources read on 2026-12-22 except where "abstract" is said; "not a measured quantity" in the schema text |
| Added mutants | M-9, M-4, M-7 |
| Correct as found: ownership, direction, load refusals, `ARC-31`, byte identity | Kept. I-RI-2 now names the composition version, which r1 omitted |

**Gaps.** G-RI-1: a housemate who begins the world elsewhere is unnamed to the holder until they meet (`naming`'s rule).
G-RI-2: every pair of a type starts at the same level.

| Commit | Implementation | Validation | Review | Evidence |
| --- | --- | --- | --- | --- |
| C1 | [ ] | [ ] | [ ] | |
| C2 | [ ] | [ ] | [ ] | |
| C3 | [ ] | [ ] | [ ] | |

## 10. Execution contract

This specializes `.claude/skills/structured-coding/prompts/implementation-working-rules.md` and `test-ci-gate-rules.md`, which the
implementation session reads in full.

- **PR:** research-use, RI-a (C1 → C2 → C3). **Primary design:** this document, r2.
- **Binding documents:** `CLAUDE.md`; `CORE_CONCEPTS.md`; `MODULE_SPEC.md` §§4.1–4.2; `ENGINEERING_RULES.md` §23; `ENGINEERING_STANDARDS.md`;
  `ARC-28`, `ARC-31`, `ARC-86`, `ARC-370`, `ARC-388`, `ARC-396`.
- **Base:** `origin/main` at the session's start, with #861 merged. Re-audit `systems/relationships` if MC-1 has landed.
- **Branch and worktree:** `impl/ri-a-initial-acquaintance`, `/Users/yuema137/mineworld-worktrees/impl-ri-a`; one session.
- **Frozen invariants:** I-RI-1 … I-RI-5; the section's two forms and its refusals; the fact's name, fields and audience; the level table.
- **Validation budget:** package-scoped commands through `cast-slots/with-slot.sh`; no full-workspace run; the base and head
  parity run once each. Real model runs: none. **Spending:** $0.
- **Live documentation:** §7's check boxes and §9. **Handoff:** the lane's section of `research-use/handoff.md`.
- **Endpoint authority:** implementation, local validation and semantic commits under this freeze; pushing the lane's own branch
  and opening the PR under `CLAUDE.md` §3.4 (2026-11-27). Merge is the coordinator's, under §3.4 as amended on 2026-12-13.
- **Post-merge owner:** the implementation session updates this document; the coordinator tells the LT lane that RI-b may start.
- **Stop and return if:** a bundled world's fact log moves; the reduction needs a kernel or loader change; FR-1 merges
  without `word_fact`; any frozen name, field or audience must change.
- **Normal stop:** ready for operator review; do not merge.
