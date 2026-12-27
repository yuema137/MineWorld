# PR RI: authorable initial acquaintance, so housemates and spouses start out knowing each other

## DESIGN FROZEN

**Design revision:** r3 (2026-12-22). r2 (head `5e4823ed3`) was marked frozen that day, failed the red team narrowly (F1–F3), and was withdrawn.
**Approved by / evidence:** the operator, 2026-12-22, relayed by the coordinator: Q-RI-1 … Q-RI-5, and then Q-RI-6, yes to all three additions of r3, "freeze
and implement once the red team passes r3". The red team passed r3 (head `433eb7ead`):
`/Users/yuema137/mineworld-worktrees/_reviews/847-r3-20261222.md`, **PASS**. Its nits N1–N5 are folded in (§3.3, §9); two of them are bounded items for the implementation.
**Frozen scope:** §§1–8. §9 (ledger) and the check boxes stay writable.
**Implementation base:** `origin/main` with FR-1 (#861) merged (§3.4). Audited at `8167836a2`; `systems/relationships` is
unchanged from there to `e2a54383c`. FR-1's code was read at `5805d4b8d`.
**Execution contract:** §10. **Lifecycle:** FROZEN, not started; RI-a waits for #861.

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
| **Who reads it** | The LM controller **does not** read the disclosed `acquaintances` record (no reader under `cognition/lm-controller/src`). Its "People I know" section is built from perceived facts alone (`compress/stable.py`): "met on day N" is the first fact that names the person, and a level appears only after a `relationship-changed`. `motivated` reads familiarity and regard. The 2D HUD lists names. The agent client (`clients/agent/.../disclosed.py` `acquaintances`) **drops the whole entry** when any of its numbers, `first_met` included, is not an integer. |
| **`acquaint` with no place** | `may_acquaint` (`interactions.rs`) **permits everything** when the causing fact has no place (`at.is_none_or(…)`). A person section's fact has none. The SDK has `parameters_unplaced` and no unplaced `permits` (`sdk/rust/src/interactions/lookup.rs`). |
| Seeding | An owner's `seed` sees entities but no state (`authoring/src/section.rs`, `Seeding`). A check that needs the configured list belongs in the owner's reduction, during genesis. |
| Precedent | `home` (`ARC-388`): a person section `home: { place }`, seeded at genesis by a section fact, reduced by its owner alone, refused with any other causation. |

Three consequences. If the section's fact were `SystemInternal` and nothing else spoke of the tie, an LM-driven spouse would never
learn that they have a spouse: a mechanism whose effect the Person cannot perceive (`ENGINEERING_RULES.md` §23, E-3). A `first_met` of
"none" would delete the spouse from an agent player's list. And perceiving a genesis fact is **not enough** for an LM person: the
red team ran FR-1's memory code on recorded facts with such a fact added, and the sentence reached the memory section in none of six
renderings, read "someone" for the holder seeded first, and left "People I know" saying "met on day 1 … 0 exchanges". §§3.2–3.3 settle all three.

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
against the base entries; the refusal of the conditional forms is pinned by a test. A later PR that makes `acquaint` regional or
conditional must keep this rule, and T-6 then gains its positive case.

**The lookup (review F3).** The reduction does not call `may_acquaint`, which permits any pair when there is no place. The SDK gains
`permits_unplaced::<S>(read, action, roles)`, the exact counterpart of `parameters_unplaced`: it asks the world's base entries with the
place role unfilled and nothing held, and answers the compiled default when nothing is configured. Its documentation says, as the precedent's does,
that it is right only for an action declared `regional: false`. `may_acquaint` itself is unchanged: its four causes always have a place. `known_at_most` is read as every other read of it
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
  it is biographical, so a biography can open with the ties a person began with. The counterpart does not hear it, and is not
  a participant: how Maria regards Daniel is Maria's to know (`INV-13`), and Daniel's own entry is stated to Daniel. **The fact is
  history, not the channel by which a Person knows of the tie**; that is the standing record of §3.3.
- **`last_contact = genesis` also moves a decision model.** `motivated` reads the newest `last_contact` as "hours since company"
  (`cognition/motivated/src/options.rs`, `last_contact_hours`). Everyone with an authored tie therefore starts at zero hours, where a person who
  knows nobody starts at the loneliest value. That is a modelling choice: people who live together were together last night. T1's
  pre-registration must state it beside the starting levels.
- `RelationshipValues::first_met` becomes `Option<WorldTime>`. A tie formed in the world encodes exactly as today (the
  bare number); only an authored tie encodes `null`. The component's schema stays 1, since no save with an authored tie can
  predate this PR.

### 3.3 What a person is told

**A tie is standing state, so a Person reads it as standing state (review F1).** Three parts, each with its owner:

1. **`relationships` words the entry it discloses.** In the holder's own `acquaintances` record, an entry whose `first_met` is none carries
   `words`, an FR-1 `Wording` (`ARC-396`), computed **at each disclosure from the values as they read then**, fading included. When the level falls,
   the words change. An entry formed in the world carries no `words`, so its record keeps today's bytes. The record is already disclosed to its holder alone.
2. **The LM controller reads that record** (`controller/situation.py` for the observer's own entity only, passed to recall as `RecallQuery.ties`,
   as `anchors` is). "People I know" lists the worded entries ahead of the others, whether or not a fact about the person has been met yet, and the words
   replace "met on day N, " and the level suffix. The rest of the line stays:
   `Daniel Lopez: I already knew Daniel Lopez when day 1 began. I feel close to Daniel Lopez. Last seen day 3, met 5 times, 9 exchanges.`
   The name is resolved when the prompt is built, so seeding order cannot matter. The section's budget (16 lines, 1 600 bytes) is unchanged.
   The reader knows no level, number or relation: it renders whatever `words` the owner gives.
   - **No perceived fact yet:** the line is the owner's words alone, with no "last seen" part.
   - **Crowding.** A tie's line is about 120 bytes, so about 13 fill the section. A household is far below that; a study that authors many ties could push out everybody met in the
     world. So when there are ties, **the people present come first** (`RecallQuery.counterparts`), tied or not, then the other ties, then the rest in today's order. A world without ties keeps today's order.
3. **The genesis fact is worded by the same function** (`word_fact`), with the values it states, for the biography and a dated memory line.

**One reader for two designs.** `pr-talk-regard.md`'s Q-TR-6 (telling a Person how they regard someone between level changes) needs exactly part 2. If it
is ruled yes, `relationships` words more entries and cognition does not change.

**The words** say only the holder's side, and only what the state says (review F2). First sentence: "I already knew {0} when day 1 began."
Second sentence, by the present reading:

| Reads as | Second sentence |
| --- | --- |
| Close | "I feel close to {0}." |
| Friend | "I think of {0} as a friend." |
| Friendly | "I feel friendly towards {0}." |
| Acquaintance, regard > −100 | none. This includes an authored tie of high regard and low familiarity (say 100 / 900), which reads as Acquaintance; accepted |
| Acquaintance, regard ≤ −100 (Friendly's regard, mirrored) | "I do not like {0}." |

There is no "we", because the other direction is the other person's to know. There is no "since long ago" either: how long is not authored. They describe and do not instruct
(E-5), and they name no relation type: `relationships` does not know what a marriage is, and partnership is a later institution (G-LT-2).

**Perception, not persona.** The words follow the owner's state as it changes, are disclosed the same way to every Controller kind, and are fixed
in no persona text (Q-RI-5).

The agent client's `AcquaintanceLine.first_met` becomes `int | None`, where `None` means before the world, and the reader
keeps the entry. The line also carries the owner's `words`, rendered with the names that seat knows, so an outside agent reads the same sentence and not only numbers.

### 3.4 Dependency on FR-1

FR-1 (#861) is ahead in the merge order and introduces `word_fact`. Without it an LM would read
"acquaintance-authored at somewhere, with me", and the disclosed `words` would have no type or reader (`memory/render/worded.py`,
`read`). RI-a therefore starts after FR-1 merges, and adds no plug-in to the cognition registry that FR-5 deletes.

### 3.5 What the town generator (LT-d) then writes

Every member of a household gets a `knows:` entry for every other member, by relationship type:

| Relationship | Level | Basis (all are evidence for the *ordering*; none measures this pack's scale) |
| --- | --- | --- |
| spouse or partner | `close` | 85 % of US adults with a spouse or partner say they are extremely or very close to them, the highest of the relations asked (Pew Research Center, published 2026-04-07. The page gives the survey as 6 871 adults, 16–29 June 2025; the reviewer confirmed the shares but not these two details, so C1 checks them again before they enter a schema text). The spouse is the most often named kin confidant: 30.2 % in 1985 and 38.1 % in 2004, of all respondents, married or not (McPherson, Smith-Lovin & Brashears 2006, *ASR* 71:353, Table 2) |
| adult relative (parent and adult child, siblings) | `friend` | Extremely or very close: 65 % to a parent, 54 % to **at least one** sibling (the same Pew survey). In the 2004 GSS 21.1 % named a parent and 14.1 % a sibling: close, and less so than a spouse |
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

**ARC-400 — An acquaintance may be authored at genesis by the person who holds it, as prior history.** Owner
`relationships`; amends `ARC-28`: an acquaintance is either authored by the holder's section at genesis or reduced
from another pack's fact, never anything else. It has no first meeting in the world: no `became-acquainted`, and `first_met` is
none. The section is directed, and bounded by the world's unconditional `acquaint` rules and by `known_at_most`. The
holder's disclosed entry is worded by this pack while the tie has no first meeting. The number is the next free one on 2026-12-22, checked over `main`,
every remote branch and every local worktree: #871 holds `ARC-398` and #870 `ARC-399`. The record itself is written by RI-a.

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
- **I-RI-5.** An authored tie is told to its holder and to nobody else, in words that state the holder's side only.
- **I-RI-6.** What a Person is told of a standing tie follows the present state: never the values at genesis once they have changed.
- **I-RI-7.** Cognition names no level and no threshold, and a prompt in a world without `knows:` is byte-identical.

## 6. Tests and mutants

| ID | Test (owner: in-process unless said) | Mutant it catches |
| --- | --- | --- |
| T-1 | `knows:` both ways: each holds the authored values and both edges exist. Each `level` gives its table values, and `level()` reads them back as that level | M-1 the section parsed and not reduced; M-2 a level table that disagrees with `level()` |
| T-2 | A one-way entry leaves the other direction empty | M-3 the reduction made symmetric |
| T-3 | Genesis states no `became-acquainted` and no `relationship-changed`; `first_met` is none, `first_met_by` the section fact; the two then talk, and still neither is stated | M-4 a `became-acquainted` for an authored tie; M-5 `first_met = genesis` |
| T-4 | Each refusal of §3.1 by name: self, non-person, duplicate, out of bounds, both forms, half a form, over `known_at_most` | M-6 each check dropped, one at a time; M-7 `regard` silently defaulting |
| T-5 | A forbidden pair (`acquaint`, forbid, by class) is refused at genesis, naming the holder; no save is made | M-8 authoring bypasses the list; **M-16 the reduction reuses `may_acquaint` as written (no place, so permitted)** |
| T-6 | An `acquaint` rule in a region, with `place`, or with `while:` is refused by the decoder (today's grammar). The day one is allowed, this test fails and must state that an authored tie loads under it | M-9 a conditional or place-scoped forbid refusing an authored tie |
| T-7 | Decay from genesis: a value read after `familiarity_decay_days` follows the curve from `last_contact = genesis` | M-10 `last_contact` unset or the epoch |
| T-8 | The fact reaches its holder worded by level and reaches neither the counterpart nor a bystander; the holder's disclosed entry has the same words, and nobody else's record does | M-11 the counterpart admitted; M-12 `SystemInternal` |
| T-9 | Every bundled world: facts and disclosures unchanged; only the composition differs | M-13 an empty section emitting facts |
| T-10 | Agent client: an entry with `first_met: null` is kept and shown as before the world | M-14 the reader dropping it |
| **T-12** | **Two spouses, day 3, the other present and after talk: each one's prompt names the other with the tie, under "People I know", and nowhere says "met on day 1" of them.** Run for both seeding orders. **No prompt says "someone" about the spouse.** A tie with no perceived fact shows the words alone. A tie not yet met by any fact is listed too | **M-17 the holder earlier in file order reads "someone"; M-18 the tie told only by the genesis fact** |
| T-13 | A Close tie at 900/600 takes one declined invitation (−30): at the next observation the words say "a friend", not "close"; with decay configured they follow the faded reading | M-19 words fixed at genesis |
| T-14 | One-way and asymmetric entries: Maria's words follow only Maria's values. No sentence contains "we" | M-20 words built from the counterpart's entry |
| T-16 | 15 authored ties, and a person met in the world who is present: that person has a line | M-22 ties always first |
| T-15 | A world without `knows:`: every recorded prompt fixture is byte-identical | M-21 `words` sent for ties formed in the world |
| T-17 | At `known_at_most: 5`, a person who begins with five ties meets a sixth: the weakest is forgotten with its edge and words; met again, it forms afresh (I-RI-3). Added after review | M-23 a tie from before the world is never evicted |
| T-11 | Real binary: `validate` → create → perceived by each seat → talk → persist → kill → restart → the same acquaintances; `mineworld biography` begins with the tie | M-15 the fact not persisted, or not biographical |

## 7. PR and commit plan

**RI-a (code)**, one PR, size M, four commits. **RI-b (content)** is LT-d's: the generator writes §3.5's entries, in Step
LT, not here.

### C1 `feat(relationships): a person file may state whom its person already knows`

1. **Goal.** The section, the fact and its reduction. First, because everything else reads them.
2. **Scope.** `systems/relationships/src/{section.rs (new), event.rs, component.rs, level.rs, system.rs, codec.rs, lib.rs}`; the
   pack's registration in `systems/installed`; **`sdk/rust/src/interactions/lookup.rs`: `permits_unplaced`** and its test. **Non-goals:** the increments, decay, levels' thresholds, the kernel, the loader.
3. **Implementation.**
   - [x] `AuthoredKnows` with the two exclusive forms, bounds and duplicate check; `SECTION = "knows"`, `CARRIED_BY = [Person]`, `references`
   - [x] the level table in `level.rs`, read by both `level()` and the section
   - [x] `AcquaintanceAuthored` (schema 1, holder-only audience, in `BIOGRAPHICAL`); the pack subscribes to it and emits it
   - [x] the genesis reduction: causation, `acquaint` through `permits_unplaced`, cap; edge and entry together; `first_met: Option`
   - [x] confirm that the configured facts are reduced before the person sections' (`worldpack/src/configure.rs`); if not, the checks run
     when the later of the two arrives, as `ARC-370` does
4. **Validation.** T-1 … T-7. No Gate.
5. **Acceptance.** Each row's observable; M-1 … M-10 and M-16 caught.
6. **Failure cases.** Every refusal stops the load and leaves no save. `known_at_most` lowered below the entries: refused, never evicted at
   genesis. A replay reduces the logged fact and never re-reads the file.
7. **Commands.** `cargo test -p mineworld-relationships -p mineworld-sdk`; `cargo clippy` on the same two with `-D warnings`.
8. **Boundary.** One pack, its registration line and one SDK lookup.

- [x] Implementation · [x] Validation · [x] Review (single ownership; no second copy of the thresholds)

### C2 `feat(relationships,agent): the holder's record words a prior tie; first_met may be before the world`

1. **Goal.** E-3, the world's half: the owner words the tie in the fact and in the disclosed entry.
2. **Scope.** The pack's `wording.rs` (FR-1's shape); `clients/agent/src/mineworld_agent/{disclosed.py, models.py}` and its generated tool
   reference. **Non-goals:** cognition (C3), clients 2D and 3D.
3. **Implementation.** [x] `words` on the agent client's `AcquaintanceLine`; [x] one wording function, used by `word_fact` and by the disclosure; [x] `words` on entries with no first meeting; [x] the wordings fingerprint re-recorded, covering the disclosed words; [x] `first_met: int | None`.
4. **Validation.** T-8, T-10, T-13, T-14. No Gate: no model behaviour is claimed.
5. **Acceptance.** The holder's perceived stream holds the sentence; the counterpart's does not hold the fact.
6. **Failure cases.** An unlearned name renders as the reader's "someone", never as an identifier (G-RI-1).
7. **Commands.** `cargo test -p mineworld-relationships`; `uv run --locked pytest clients/agent`; ruff; pyright.
8. **Boundary.** What a person is told, and one client field.

- [x] Implementation · [x] Validation · [x] Review (the words describe and do not instruct, E-5)

### C3 `feat(cognition): a person's own ties, as the world discloses them, head "People I know"`

1. **Goal.** E-3, the reader's half; the one reader `pr-talk-regard.md` also needs.
2. **Scope.** `cognition/lm-controller/src/mineworld_cognition/{controller/situation.py, controller/consult_inputs.py, memory/scopes/interface.py, memory/scopes/person.py, memory/retrieve.py, compress/stable.py}`.
   **Non-goals:** the L0–L2 sections, ingestion, the renderer registry, budgets, the system message, any level or number in cognition.
3. **Implementation.** [x] the observer's own `acquaintances` entries with `words`, never another entity's; [x] `RecallQuery.ties`; [x] the L3 line and its order (B-1); [x] the genesis fact's line (B-2); [x] the decision log records the ties only when there are any.
4. **Validation.** T-12, T-15, T-16. Gate 1 is not required: no model behaviour is claimed. A study that claims it runs its own.
5. **Acceptance.** Both spouses' day-3 prompts hold the tie, in both seeding orders; every existing prompt fixture is unchanged.
6. **Failure cases.** A malformed `words` is skipped and the line renders as today; more ties than the section holds: people present first, then the record's order, cut by the budget.
7. **Commands.** `uv run --locked pytest cognition/lm-controller` on the touched modules; ruff; pyright.
8. **Boundary.** One reader. No relationship vocabulary enters cognition.

- [x] Implementation · [x] Validation · [x] Review (cognition stays ignorant of what a level is)

### C4 `test(cli),docs: real binary, parity, MODULE_SPEC, ARC-400`

1. **Goal.** The integration checkpoint and the record.
2. **Scope.** `tools/cli/tests/` (one new file); `docs/MODULE_SPEC.md` §4.1; the pack's README; generated `docs/reference`;
   `docs/decisions/ARC-400.md` and `INDEX.md`; the digests I-RI-2 names.
3. **Implementation.** [x] T-11; [x] T-9 against the base build, `home`'s I-H5 precedent; [x] the documents.
4. **Validation.** T-9, T-11.
5. **Acceptance.** Base and head fact logs of every bundled world are equal; only composition digests move, each listed with its reason.
6. **Failure cases.** Any other fact moves: stop (§10).
7. **Commands.** The two named tests of `mineworld-cli`; the documentation generators' `--check`.
8. **Boundary.** No behaviour change.

- [x] Implementation · [x] Validation · [x] Review (English authoritative; mirrors stay mirrors)

**Test ownership.** Static: clippy, ruff, pyright. In-process: T-1 … T-8, T-10, T-12 … T-16. Real binary: T-9, T-11. Gate 1: not
required.

## 8. Operator questions

| ID | Question | Outcome |
| --- | --- | --- |
| **Q-RI-1** | The section in the holder's person file, directed, or a world-level file of pairs? | **Ruled 2026-12-22, as recommended:** the person section. Its entries take a level or explicit values (new since r1: Q-RI-6) |
| **Q-RI-2** | What do housemates start at? | **Ruled 2026-12-22:** spouses Close, adult relatives Friend, roommates Friendly, with cited bases, as the model's own levels (§3.5) |
| **Q-RI-3** | What does genesis state? | **Ruled 2026-12-22:** prior history: no `became-acquainted`, first met before the world. Following the same reason, no `relationship-changed` (§3.2) |
| **Q-RI-4** | May an authored list exceed `known_at_most`? | **Ruled 2026-12-22, as recommended:** refused at load |
| **Q-RI-5** | An interim line in the persona? | **Ruled 2026-12-22, as recommended:** no; the person learns of the tie from the world |
| **Q-RI-6** | **Refreeze as r3?** Three things were added that no earlier question named: (a) the person's own memory section reads their own relationship record, so the LM code changes in one place; (b) the tie is also a genesis fact, seen by its holder alone; (c) an entry may give explicit numbers instead of a level, for "knows well, dislikes" | **Ruled 2026-12-22: yes to all three**; freeze once the red team passes r3. Without (a), a wife's prompt says she met her husband today. (b) gives the biography its opening. (c) is the only way to write a known and disliked person |

## 9. Ledger

- 2026-12-13: draft r1 written from the audit of §2; no implementation.
- 2026-12-22: r2, frozen on the coordinator's instruction with the operator's rulings.
- 2026-12-22: r3, back to draft after the red team's FAIL on r2. Q-RI-1, Q-RI-4 and Q-RI-5 recorded as ruled. `ARC-398` was taken by #871, so this
  record is `ARC-400`. No implementation, $0.

- 2026-12-22: Q-RI-6 ruled yes to all three, relayed by the coordinator.
- 2026-12-22: **frozen** on that approval and the red team's PASS on r3, at the coordinator's instruction. $0.

| Red-team nit on r3 | Disposition |
| --- | --- |
| N1 many ties crowd out everyone else | §3.3's order; **bounded item B-1**, T-16, M-22 |
| N2 the genesis fact can still say "someone" | **Bounded item B-2**: #861's repair covers a person in view at the start and not others. T-12 now forbids "someone" about the spouse in any prompt. The implementer meets it by leaving the fact out of the LM's memory text (the record does its job), or by resolving its name when it is rendered; it may not reorder genesis or name a relationship level in cognition |
| N3 outside agents get no words | §3.3, C2 |
| N4 a tie with no perceived fact | §3.3, T-12 |
| N5 high regard, low familiarity | §3.3's table |
| C1's open item (configuration before sections) | The reviewer read it in `worldpack/src/configure.rs` as already so; C1 still confirms it by a test |

| Red-team item on r2 | Disposition in r3 |
| --- | --- |
| F1 the LM person does not learn of the tie | §3.3: the standing record is worded by its owner and read by the LM controller; C3; T-12 with M-17 and M-18; genesis is not reordered |
| F2 the sentences claim more than the state | §3.3's table: holder's side only, no invented duration, follows the state (I-RI-6); T-13, T-14 |
| F3 the check is not the existing one | §3.1: `permits_unplaced` in the SDK, in C1's scope; M-16 |
| N1 siblings; the survey's details | §3.5 |
| N2 `last_contact` and `motivated` | §3.2 |
| N3 name the additions to the operator | Q-RI-6 |
| N4 holder-only participant and the memory index | §3.2: kept, for `INV-13`; the fact is not the channel |

r1's review:


| Review item | Disposition |
| --- | --- |
| C1 conditional rules | §3.1: only an unconditional forbid refuses; `known_at_most` is resolved with no place; T-6. Found while folding: no conditional `acquaint` rule can be written today |
| C2 no invented first meeting | §3.2: no `became-acquainted`, `first_met` none, `first_met_by` the section fact, `last_contact` genesis; T-3 |
| C2's optional level fact (`relationship-changed` with `how: authored`) | Not taken. It would add a field to a fact every world states. The section fact itself, perceived by its holder and biographical, does that job |
| C3 levels by type, with a basis | §3.5, sources read on 2026-12-22 except where "abstract" is said; "not a measured quantity" in the schema text |
| Added mutants | M-9, M-4, M-7 |
| Correct as found: ownership, direction, load refusals, `ARC-31`, byte identity | Kept. I-RI-2 now names the composition version, which r1 omitted |

**Gaps.** G-RI-1 (corrected in r3): the genesis fact's own line in an LM memory can read "someone", because people are seeded file by file and the line is
stored before the later person's `named` fact. The cause is order, not distance: `named` is public. §3.3's record does not have the problem, and the
biography resolves names when it is written (T-11). G-RI-2: every pair of a type starts at the same level.

| Commit | Implementation | Validation | Review | Evidence |
| --- | --- | --- | --- | --- |
| C1 | [x] | [x] | [x] | `systems/relationships/tests/authored.rs`, 17 tests; mutants M-1 … M-10, M-16, M-23 caught |
| C2 | [x] | [x] | [x] | the same file (T-8, T-13, T-14); `clients/agent/tests/test_info.py` (T-10); M-11, M-12, M-14, M-19, M-21 caught |
| C3 | [x] | [x] | [x] | `cognition/lm-controller/tests/test_standing_ties.py`, 10 tests (T-12, T-15, T-16); M-17, M-18, M-21, M-22 caught |
| C4 | [x] | [x] | [x] | `tools/cli/tests/knows.rs` (T-11); T-9 measured 2026-12-26, below; M-13 and M-15 caught by `genesis_states_one_fact_per_entry_and_nothing_else` |

### 9.1 Execution (2026-12-24)

**T-9, 2026-12-26.** Base and head built on the same main ran Social Cafe, Market Town and Lakeside for two days and Bodies Yard for one, with
one seed. Every fact is the same. In the saves of the three worlds that install `relationships`, the only difference is its declaration
(version 4, and the fact kind it now states); Bodies Yard, without the pack, differs only in the instance number. No person's stored state
differs, so what is disclosed from it can differ only through the record's own code, which
`a_tie_formed_in_the_world_carries_no_words` tests.

Bounded discoveries, none of which changes a frozen name, field, audience or value:

| ID | What | How it was resolved |
| --- | --- | --- |
| DS-RI-1 | C3's file list omits `memory/records.py` and `memory/render/__init__.py`; `memory/scopes/person.py` needed no change | A "People I know" line of a tie that no fact has named yet cites nothing, so a citation may be empty; a check keeps that to this one section. B-2 is met in the renderer: the genesis fact is held but told nowhere of itself, as the record tells it with today's words |
| DS-RI-2 | `permits_unplaced` has no test in the SDK's own crate | An SDK test has no installed pack with a list to ask. Its behaviours (nothing configured, forbidden, and the other direction permitted) are tested through its only caller, as `parameters_unplaced`'s are; M-16 is caught there |
| DS-RI-3 | The decision log gains nothing (C3 item 5) | It already records the observation the ties are read from and the memory lines as told |
| DS-RI-4 | The agent client had kept no name of a person who left | The seat's lexicon keeps the last display name it saw, so the words name an absent spouse; a person never seen named reads "someone" |
| DS-RI-6 | #960 lets a worded fact told to a person raise a thought, and a tie's genesis fact is at the instant of the first observation | It is in `told.LEFT_OUT`: it is how the world began, so it raises no thought |
| DS-RI-5 | M-20 (words built from the counterpart's entry) cannot be planted as one edit | The wording function is given one person's values and has no access to the other's; T-14 tests the two sides against different values |

| Open | What |
| --- | --- |
| OI-RI-1 | **Closed 2026-12-27.** Both saves under `tools/cli/tests/fixtures/visitor-in-flats/` recorded once on the merge with FN-1; `client_3d_undrawn` passes on them |
| OI-RI-2 | `mineworld biography` lists a fact's subjects and participants, and the holder is the only one of both (I-RI-5), so the opening entry shows that there was a tie and not with whom. The command reads the whole history as the host, so a name can come from the payload without touching the audience, but the command decodes no pack's payload itself (`ARC-31`). Proposed follow-up: the owning pack names a fact's further counterparts for this command |
| OI-RI-3 | The nightly's long-run digests (`scripts/baselines.txt`) hold the composition, so `sealed-300s` moves in every world that installs `relationships`. They were last recorded before several merged version changes; recorded once at the next re-record, not here. #1000 recorded them on 2026-12-27 without this change, so they are due once more after it merges |

## 10. Execution contract

This specializes `.claude/skills/structured-coding/prompts/implementation-working-rules.md` and `test-ci-gate-rules.md`, which the
implementation session reads in full.

- **PR:** research-use, RI-a (C1 → C2 → C3 → C4). **Primary design:** this document, r3.
- **Binding documents:** `CLAUDE.md`; `CORE_CONCEPTS.md`; `MODULE_SPEC.md` §§4.1–4.2; `ENGINEERING_RULES.md` §23; `ENGINEERING_STANDARDS.md`;
  `ARC-28`, `ARC-31`, `ARC-86`, `ARC-370`, `ARC-388`, `ARC-396`.
- **Base:** `origin/main` at the session's start, with #861 merged. Re-audit `systems/relationships` if MC-1 has landed.
- **Branch and worktree:** `impl/ri-a-initial-acquaintance`, `/Users/yuema137/mineworld-worktrees/impl-ri-a`; one session.
- **Frozen invariants:** I-RI-1 … I-RI-7; the section's two forms and its refusals; the fact's name, fields and audience; the level table.
- **Validation budget:** package-scoped commands through `cast-slots/with-slot.sh`; no full-workspace run; the base and head
  parity run once each. Real model runs: none. **Spending:** $0.
- **Live documentation:** §7's check boxes and §9. **Handoff:** the lane's section of `research-use/handoff.md`.
- **Endpoint authority:** implementation, local validation and semantic commits under this freeze; pushing the lane's own branch
  and opening the PR under `CLAUDE.md` §3.4 (2026-11-27). Merge is the coordinator's, under §3.4 as amended on 2026-12-13.
- **Post-merge owner:** the implementation session updates this document; the coordinator tells the LT lane that RI-b may start.
- **Stop and return if:** a bundled world's fact log moves; the reduction needs a kernel or loader change; the reader needs a level or a threshold in cognition; FR-1 merges
  without `word_fact`; any frozen name, field or audience must change.
- **Normal stop:** ready for operator review; do not merge.
