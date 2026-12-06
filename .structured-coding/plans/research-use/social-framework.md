# Social framework: actors, relations, institutions, interaction shapes, change

**Lifecycle:** `AGREED (operator 2026-12-06), specification level`, revision r2. The operator ruled every question of
§13 (§13.1). Its §§3–8 text enters `CORE_CONCEPTS.md` through the documentation PR of Q-22; code still needs a frozen
PR design per step.
- This document authorizes no code and edits no specification.
- §§3–8 hold proposed specification text. If the operator agrees, a documentation PR moves that text into
  [`docs/CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) and records one ARC decision.

**Parents:** [`person-model.md`](person-model.md) (agreed direction, 2026-12-06) and `overall.md` (research-use,
#667).

**Instances designed:**
- [`pr-gov-a-provisions.md`](pr-gov-a-provisions.md), shape (c);
- [`../mvp0/pr-s35-ni-food-errand.md`](../mvp0/pr-s35-ni-food-errand.md), the derived agenda (§9).

**Inputs folded:**
- theory coverage (#681, `theory-coverage.md`, TC-1 … TC-10);
- memory architecture (#680, `memory-architecture.md`, M0–M5);
- red-team review `_reviews/679-20261206.md`.

**Audit base:** `origin/main @ 963f0ae5`. Branch `docs/plan-social-framework`.

**Revisions:**
- r1 (2026-12-06): first draft.
- r2 (2026-12-06):
  - renamed Measure to **Provision** and Position to **Office** (review H1);
  - corrected the ADICO Condition row (M1);
  - folded TC-1 … TC-10 and M0–M5;
  - **Commitment** replaces the "must" deontic;
  - **Assertion** replaces quoted relays.

**Operator direction (2026-12-06, translated):**
- "When we define modules, types and concepts they must be generic and flexible. Even if unused now, define them
  completely up front; the MVP can use a subset. […] It need not be strict or fine-grained, but it must be
  structured and complete."
- "A person's itinerary should not be nailed down; it should be decided by needs. This should be the same for the
  game and for social simulation."

---

## 1. Complete up front, without premature abstraction

| Level | What it is | Rule for entering it |
| --- | --- | --- |
| **S (specification)** | a defined term in `CORE_CONCEPTS.md` with the shape every pack modelling it must follow | operator agreement; costs no code |
| **C (contract or SDK code)** | a type or helper in `contracts/` or `sdk/` | only when at least two existing packs repeat the concept (`CLAUDE.md` §4 item 11) |
| **P (pack)** | state, actions and facts in one System Pack | when a world needs the mechanism |

- The ontology is complete at level **S** now. It reaches level C only where the repository already repeats the
  concept. Today that is the Relation contract (`contracts/src/relation.rs`), Process, ActionIntent and Event,
  the Interaction List and extension catalogs. Shape (b) Agreement is the next candidate (§7).
- The kernel learns none of it (INV-12). Each piece of state keeps one owning System (INV-7).

## 2. The axes that span the space

| Axis | Question | Concept family | § |
| --- | --- | --- | --- |
| Who | who acts | **Actors**: Person, Organization; **Resource** as vocabulary | 3 |
| State | what an actor is like inside | **Inner state**, four kinds | 4 |
| Relation | how actors stand to each other | **Relation** with ends, lifecycle and values; **Commitment** | 5 |
| Rule | what is permitted, owed, and how that changes | **Institution**: Offices, rules-in-use, Provisions, procedures | 6 |
| Protocol | the shape of a social act | **Interaction shapes**: act, Agreement, Collective choice, joint Process; **Assertion** | 7 |
| Change | how any of the above changes | **Event with a cause**; **update function** | 8 |

**Why these suffice** (an argument, not a proof):
- **Coleman 1990.** macro → micro is the Observation; micro → micro is the Controller; micro → macro is facts,
  aggregated by Collective choices and markets. Each arrow has one home.
- **Hedström 2005, DBO.** Desires are inner-state kinds (ii) and (iii). Beliefs are kind (iv). Opportunities are
  affordances (`CORE_CONCEPTS` §15.2).
- **Ostrom 2005, IAD.**
  - The action situation is a Place, a Process and its affordances.
  - Rules-in-use are §6.1.
  - The levels are §6.3.
- **Role theory** (Merton 1957). A role is an Office plus its rules, held through a Relation.
- **The 73 theory primitives of #681.** The checker found 40 covered, 27 partial and 6 missing at r1. r2 adds the
  slots that close the partial and missing rows except TC-8 (§10).

**Deliberately out of scope:**
- the meaning of language; an utterance's text is never read by a System, whereas an Assertion (§7) is
  structured;
- culture as an entity;
- a norm registry as world truth;
- macro aggregates stored as state;
- a "group" primitive beside Organization;
- game-theoretic solvers;
- psychological or sociological validity (S-3).

## 3. Actors and Resources (proposed text: CORE_CONCEPTS §4.6)

> **Actors.** Persons and Organizations are the only entities that act. An Organization acts through a seat: a
> Person holding one of its Offices, or a Controller seated for it.
>
> **Resource** (vocabulary). A Resource is any quantity an actor controls that one owner System holds as a Component
> and moves only by its own facts: money (`economy`), goods (`inventory`), skill (an `evolving` attribute), a
> credential. A pack may *declare* its quantities as Resources (id, unit, transferable or not). Social capital is
> derived from Relations and is never stored. Converting one Resource into another is an Agreement whose two
> transfers belong to two owners (`ARC-26`). There is no generic wallet.

## 4. Inner state (proposed text: CORE_CONCEPTS §4.7)

> A Person's inner state comes in four kinds. Each has a world-truth owner and may have a subjective counterpart
> (INV-4):
>
> | Kind | Examples | World-truth owner | Changes |
> | --- | --- | --- | --- |
> | (i) stable traits | identity, `fixed` attributes, the authored persona | `attributes`, `persona` | never |
> | (ii) dispositions | `evolving` attributes, a persona revision, a **Stance** on an **Issue** | `attributes`; `persona`; the Issue's pack | an accepted proposal citing a cause |
> | (iii) fast states | needs, affect | `needs`; an affect pack | lazily, from facts and time |
> | (iv) memory | episodes, beliefs, a self-narrative, intentions | none: Controller-side | the memory policy |
>
> An **Issue** is a declared subject on which a Person may hold a Stance. Its pack names it by a qualified id and
> declares its **value fields**: a level, a nominal choice, or several, plus optional per-Person parameters such as
> certainty or susceptibility (TC-6).
>
> A **Stance** is a Person's **held** value on one Issue, owned by the Issue's pack and private to the holder by
> default. *Expressing* a Stance is a separate act (an Assertion, §7) with an audience. Others perceive what was
> expressed, never what is held, so preference falsification is representable.

**Memory (kind iv)** is specified by [`memory-architecture.md`](memory-architecture.md) (#680), not here:
- layers M0 (working context), M1 (episodes) and M1′ (source type: witnessed / told-by / read / mine);
- M2 beliefs with provenance and validity, closed and never deleted;
- M3 person models, M4 a self-narrative, M5 prospective memory.

Two alignments with this document:
1. **Told-by beliefs and Assertion.** An M2 belief with source `told-by <speaker>` is formed from a perceived
   Assertion (§7) or, for LM seats, from a quoted line. The world records only that it was said.
2. **M5 intentions and Commitment.** A **Commitment** (§5) is world truth: owed, owned by a pack, ended by a fact.
   An M5 intention is subjective: what I mean to do, including keeping a Commitment. M5 reads Commitments from
   disclosures; a promise made only in speech stays an intention until a pack records it.

**Deterministic Controller state (TC-10).** Any Controller kind may keep state for learning, tit-for-tat or
expectations, provided the state is a **pure function of its own seeded Observations**. It is then rebuilt on
replay and never stored as a second history; this reconciles #681 TC-10 with #680 Q-MA-8 (§13, Q-12). A changed
disposition that others must see is world truth through an update function (§8).

## 5. Relations, Commitments (proposed text: additions to CORE_CONCEPTS §9)

> A Relation type declares two **ends**, each with a label in the declaring pack's vocabulary (`employer` /
> `employee`; `partner` / `partner` when undirected). Its **lifecycle** is three facts the owner states: *formed*,
> *changed*, *dissolved*, each citing its cause. Values on an edge are a Component keyed by the edge, owned by the
> declaring System and reduced from facts.
>
> **Relation values are several independent dimensions, never one scalar** (operator, 2026-12-06: "familiarity and
> feeling must be separate; there are people you know well but don't like"). The owning pack declares each
> dimension: its name, range and default for someone not yet known, and the facts that move it. Each dimension is
> reduced from its own facts and fades by its own curve. At least these are distinguished wherever a pack models
> them:
> - **familiarity**: how well the other is known, never negative;
> - **regard**: liking, a signed valence (the `relationships` pack's existing name; "affect" names only a
>   Person's mood, a fast state);
> - **trust**, or another evaluative dimension, only where a pack needs one.
>
> A named level ("friend") may be *derived* from the dimensions for display or a prompt. It is never stored as a
> dimension and never replaces one.

**What `relationships` keeps today** (`systems/relationships/src/component.rs`, `level.rs`; `ARC-28`, `ARC-86`):
- Per directed pair, it keeps:
  - **`familiarity`**, 0 … 1 000, moved by `spoke`, `invitation-accepted` and `group-activity-ended`;
  - **`regard`**, −1 000 … 1 000, a signed valence: +50 on an accepted invitation, −30 on a declined one, +20
    per shared activity;
  - exchange and activity counts, `first_met` and `last_contact`.
- Each value decays by its own curve, so the two dimensions are already independent: **regard is the
  liking dimension**, under the name CORE_CONCEPTS §9.1 adopts (`ARC-379`, review 684 H1).
- Two places conflate them:
  1. The stated levels (`level.rs`: acquaintance → friendly → friend → close) require *both* to be high. A person
     known well and disliked (familiarity 900, regard −500) reads as a plain `acquaintance`. No level says
     "disliked".
  2. `motivated` names its familiarity consideration `Liking` (`considerations.rs`), which is a misnomer. It also
     scores an unknown person 1 000 on both (G-SF-4).
- There is no trust dimension.
>
> A **Commitment** is what an accepted Agreement, or an Office held, leaves owed. It records:
> - a *debtor* and a *creditor*;
> - *what* is owed (an act, a transfer, presence at a Place);
> - *by when*.
>
> It is owned by the pack that formed it and may record *breached* (a partial failure, or final as the owner declares) and ends by one fact: *fulfilled*,
> *waived* (by the creditor), *expired*, or *ended in default* (CORE_CONCEPTS §9.2, `ARC-379`). A
> breach's consequence is the owner's Or-else (§6.1). A Commitment is the one home for obligations, contracts,
> debts, promises a pack records, and terms of office. A favour with no term and no enforcer is recorded only if a
> pack chooses to.

| Relation type | Ends | Owner today | Formed by |
| --- | --- | --- | --- |
| `knows` | knower → known | `relationships` | reduction of `spoke`, invitations, activities |
| `employed-by` | employee → employer | `employment` | genesis only |
| `member-of` | member → Organization | none | an Agreement or an Office |
| `partner-of` | partner ↔ partner | none | an Agreement |
| `holds` | Person → Office | none | a Collective choice or an appointment |
| `owns` | Organization → Place, Person → Item | `economy` (shop operator), `inventory` | genesis, trade |

Commitments that already exist in code, though not by that name:
- a shift (`employment`; its breach is `late-for-shift`);
- a punctual agenda part (`ARC-280`);
- an accepted invitation's activity (`group-activity`).

## 6. Institutions (proposed text: CORE_CONCEPTS §9.1)

> An **Institution** is a declared, named set of rules that applies to a set of actors. It consists of:
> - **Offices**: named slots a Person holds through a `holds` Relation, such as manager, member, mayor or voter;
> - rules-in-use;
> - parameters;
> - **procedures** that fill Offices and change rules (Collective choices, §7).
>
> An Institution is world content enforced by System Packs. It is **not an Entity**. An Organization may operate
> one; a law may have none. An Institution may also declare (TC-5, vocabulary only):
> - relations between its Offices (supervises, appoints, may veto);
> - **nesting**, where an inner Institution's Provisions may only narrow the outer one's bounds;
> - Provisions that change what an owner discloses, which the owner declares like any parameter.

### 6.1 Rules-in-use against ADICO (Crawford & Ostrom 1995)

| ADICO | MineWorld today | Gap |
| --- | --- | --- |
| Attribute | Interaction List selectors: entity class, implicit class, roles `actor` / `target` / `object` / `place` | selecting by **Office held** (classes are fixed during play) |
| Deontic | `permit` / `forbid` | obligation → **Commitment** (§5), not a deontic |
| aIm | an action type the owner declares | — |
| Condition | **spatial only**: `place` and regions. `economy`'s `during:` is *not* Interaction List grammar; it lives in economy's `ARC-61` file (`price_modifiers`) | **while a Provision is in force** (§6.2) |
| Or else | **the owner's facts and code** (`late-for-shift` → `wage-deduction-due`). Interaction List `consequences` entries tune only audience, biography and knobs; they are not sanctions | — |

**Informal norms (TC-2) stay out of world truth.** Nobody enforces them (INV-6); they are Controller policy and
memory. Two things make them observable from facts:
- **acts that cite a perceived prior fact as their object**: reproach, praise, report, retaliate. The owner
  checks only that the actor's Observation contained that Event ID;
- optional **shared statements** that an author seeds as pack data: ADICO without Or-else, disclosed to an
  audience, granting and forbidding nothing.

### 6.2 Provisions

> A **Provision** is a named, author-declared change to rules-in-use or parameters that is either *in force* or
> not. The Institution's procedure pack declares it. Its effect is declared by **each owner pack in its own
> configuration**, as entries that apply while it is in force, within that owner's bounds. Enactment and repeal
> are facts; the owner answers them with facts of its own that cite them. A Provision grants nothing the owner did
> not declare.

This generalises `ARC-88`, where `happenings` announces and `economy` answers its own `price_modifiers`.

### 6.3 Levels (Ostrom)

| Level | Who decides | MineWorld |
| --- | --- | --- |
| Constitutional | the world author | Institutions, Offices, Provisions, procedures, owners' bounds |
| Collective choice | Persons through a procedure | enact or repeal Provisions; fill Offices |
| Operational | Persons acting | ActionIntents judged by rules in force; Commitments kept or breached |

Changing the constitutional level at run time is out of scope.

## 7. Interaction shapes (proposed text: CORE_CONCEPTS §12.2)

> Every social act instantiates one of four shapes: a pattern of ActionIntents, facts and a Process, stated in each
> pack's own vocabulary. A shape is not a contract type.

| Shape | Steps | Outcome | Existing instances |
| --- | --- | --- | --- |
| **(a) Act** | one intent → one fact; may cite a perceived fact as object (TC-2) | a fact others react to | `talk`, `give`, `penalize`, `eat`, notices `post` |
| **(b) Agreement** | a *proposal* to a counterparty → accepted / declined / withdrawn / expired | on acceptance: a Relation formed or changed, a transfer, and/or a **Commitment** | `economy` haggling (15 min, ≤ 8 per seller); `group-activity` invitations (30 min) |
| **(c) Collective choice** | opened → deliberation (shapes a and d) → *submissions* (ballots, preference lists, bids) → **aggregation rule** (vote, deferred acceptance, clearing) → outcome | a set of: Relations formed, Offices filled, Provisions in or out of force, transfers | none (first: GOV-a) |
| **(d) Joint Process** | a Process with several participants, started and ended by its owner; it declares **participant labels** (interviewer / candidate) and discloses its **situation type** to participants (TC-9) | facts at its end | group activity, shift, conversation |

> An **Assertion** (TC-4) is an act (shape a) whose payload is a structured statement in a pack's vocabulary: about
> a fact (by Event ID), a Stance, an Entity's attribute or a Relation. It has the audience of speech. Its owner
> records **that it was said**, never that it is true, so lies and errors are representable and traceable (INV-4).
> Spoken text may carry an Assertion alongside the line.

**Reputation** is then one of two things:
- subjective: a Person's beliefs formed from Assertions and acts (#680 M2/M3);
- institutional: a Component an owner pack keeps about an actor (a rating, breached Commitments, a licence) with a
  declared audience.

No world-truth reputation exists unless a pack owns one.

**Terminology.**
- "offer" means an affordance (§15.2), so shape (b) starts with a *proposal*.
- `attribute-change-proposed` is a System-to-System proposal, not shape (b).
- Matching (Roth; Gale–Shapley) is shape (c) widened, not a fifth shape (TC-7).
- "part" is a schedule term and "frame" is spatial, hence *participant label* and *situation type*.

**Level C:**
- **Shape (b).** Two instances exist, so write the shape now. Extract an SDK helper (expiry, cap, lifecycle,
  Commitment formation) at the third instance. Then refold `economy` and `group-activity` onto it as a refactor
  that changes no byte: the same fact type ids, payloads, audiences and codes, proven by their goldens and by
  `mineworld replay` on saved worlds.
- **Shape (c)** gets code in `governance` and moves to the SDK at its second instance.
- **Assertion** gets code with the first pack that needs it, which is the relay fix G-SF-2.

## 8. Change (proposed text: an addition to CORE_CONCEPTS §11)

> Every change to inner state, a Relation, a Commitment or the rules in force is an Event that cites its cause
> (INV-15).
>
> An **update function** is a pure, integer, catalog-listed function (`ARC-62`) that a pack applies to facts it hears,
> in order to propose or state a change. Examples:
> - a threshold (Granovetter);
> - bounded confidence (Deffuant; Hegselmann–Krause);
> - `DecayCurve`.
>
> Rule worlds change only through update functions, seeded and byte-reproducible. A language model changes world
> truth only through a bounded ActionIntent its owner validates. Removing every model leaves every update function
> working.

**Population entry and exit (TC-8)** waits for the A-1 kernel architecture review (`overall.md` §5). The intended
shape is:
- birth or arrival from declared data, forming `parent-of` Relations;
- exit (death, departure) that keeps the Person in history;
- owners answer an exit by their own facts: estates move through `inventory` and `economy`, Relations dissolve,
  Offices are vacated.

A household is an Organization.

## 9. The agenda is derived, not authored

> What a Person does next is a Controller's decision from (1) **motivation**, inner-state kinds (ii) and (iii), and
> (2) **Commitments**: a shift, an accepted invitation's time and place, a term of office. An authored routine is,
> at most, a set of Commitments (its `punctual` parts) and habits (its other parts, with a preference weight). It is
> not an itinerary. Games and simulation use the same Controllers and Systems, so this holds for both.

**Audit (today):**
- **Fixed at genesis.** The routine (`schedule`, cyclic `agenda-changed`) and the job are fixed at genesis.
- **`rule`** follows its agenda in 90 of 100 consults. Its precedence (`ARC-286`) is asleep → due commute → eat
  held food → fetch → social.
- **What fetch reaches** (`fetch.rs` rows 7–9): only an **adjacent** shop doorway, or out of a one-door place.
  This holds even though `shop-stock`, `ways` (the 32 nearest places) and multi-door `walk-to` are disclosed.
- **`motivated`** (#677) scores food offers here and doors to adjacent places only.
- **Hence F-600-1.** A hungry resident whose agenda passes no café never eats.

**The smallest step** is designed as `../mvp0/pr-s35-ni-food-errand.md`:
- a shared pure *nearest food source* function used by both `rule` and `motivated`;
- no contract change;
- bounded by what `ways` discloses (32 places);
- it moves the Market Town goldens and #670's checklist numbers, which are re-recorded in that PR;
- it comes ahead of GOV-a.

## 10. Coverage

**Note.** Friendship, dating and enmity differ by their **dimension values** (familiarity, regard, trust) and the
Commitments they carry. They are **not different Relation types by default**. A separate type, such as
`partner-of`, exists only when a pack forms it by an Agreement and owns its lifecycle.

| Phenomenon | Shape | Relation / Institution / inner state | Existing instance | Missing |
| --- | --- | --- | --- | --- |
| Attitude change | (a) Assertions heard → update function | Stance (held vs expressed) | `trait-changed` path | Issue pack; update functions |
| Friendship | (a), (d) | `knows`: familiarity and regard both high | `relationships` | — |
| Enmity | (a), including acts citing facts (reproach, retaliate) | `knows`: familiarity any, regard negative | `relationships` (regard < 0) | a derived level for it (G-SF-8) |
| Dating | (b) ask out; (d) dates with labels | regard high and rising, plus Commitments for dates; a `partner-of` edge only if a pack forms one | invitations | partnership pack |
| Marriage | (b) proposal; optionally (c) registry | `partner-of` + Commitment; Institution | — | same pack |
| Hiring | (b) | `employed-by` formed + shift Commitment | — | run-time hire |
| Firing | (a) by an Office holder | `employed-by` dissolved | — | same |
| Promotion | (a) or (c) | `holds` manager | `manages: true` (genesis) | Offices |
| Running for office | (c): candidacies, ballots, plurality | `holds` + term Commitment | — | elections (after GOV-a) |
| Voting on policy | (c) | Provision in force; owner entries | — | **GOV-a** |
| Joining an organization | (b) or (c) | `member-of` | — | membership pack |
| Trade | (b) / (a) buy | transfers of Resources | `economy` | — |
| Lending | (b), then a Commitment until repaid | debt Commitment | — | credit pack |
| Gossip, reputation | (a) Assertion | subjective M2; or an owner's rating | LM free text only | Assertion code |
| Peer sanction | (a) citing a fact | — | — | acts citing facts |
| Birth, death, migration | — | entry and exit | — | A-1 review (TC-8) |

## 11. Shared-layer gaps

| ID | Gap | Placement |
| --- | --- | --- |
| G-SF-1 | F-600-1: hunger never leads far | `pr-s35-ni-food-errand.md`, before GOV-a |
| G-SF-2 | `rule`'s replies nest quotes and kill relays in about 2 hops (`act.rs:119-139`, `paced.rs:420-437`; #678) | **Assertion**: pass on a structured statement of the original fact, not a quoted reply |
| G-SF-3 | `motivated` silent in Market Town (#678 §2) | #600 class; diagnose first |
| G-SF-4 | `motivated` prefers strangers (`settings.rs:271`, `considerations.rs:247-249`) | operator default (§13 Q-11) |
| G-SF-5 | no obligation records | **Commitment** (§5) |
| G-SF-6 | selectors cannot name an Office held | with Offices (elections) |
| G-SF-7 | no Person enters or leaves mid-run | A-1 kernel review (TC-8) |
| G-SF-8 | `relationships`' levels conflate familiarity and regard: a well-known, disliked person is a plain `acquaintance`; `motivated`'s `Liking` reads familiarity | derive levels per dimension; rename the consideration (with G-SF-4) |

## 12. Inputs status

| Input | Status in r2 |
| --- | --- |
| #681 theory coverage | TC-1 … TC-10 folded at level S: TC-1 and TC-5 as vocabulary; TC-8 deferred to A-1. Its "not proposed" list is kept in §2. |
| #680 memory architecture | referenced from §4, not duplicated; aligned on M5 ↔ Commitment and told-by ↔ Assertion |
| Red-team 679-20261206 | H1, H2, M1, M2, M3 and M4 addressed here and in GOV-a r2 |

## 13. Consolidated operator questions

Sources:
- this document (SF);
- `pr-gov-a-provisions.md` (GA);
- `../mvp0/pr-s35-ni-food-errand.md` (Ni);
- `theory-coverage.md` (#681, TC);
- `memory-architecture.md` (#680, MA).

The questions fall into three classes, which differ in cost.

### A. Specification vocabulary (cheap, reversible)

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-1 (Q-SF-1, Q-TC-1) | Adopt the six axes (§2) and TC-1 … TC-10 at level S, as one CORE_CONCEPTS documentation PR plus one ARC? | **Yes.** TC-1 and TC-5 as vocabulary only; TC-8 waits for the A-1 review. |
| Q-2 (Q-SF-2) | The terms: Resource, Inner state, Issue, Stance (held / expressed), Commitment, Institution, Office, Provision, Agreement, Collective choice (submission, aggregation rule), Assertion, update function, Relation end, participant label, situation type? | **Yes.** Rejected for collisions: Measure (#667's research term), Position (spatial), role, offer, topic (`notices`), part (schedule), frame (spatial), post (`notices`), policy (Controller policy). |
| Q-3 (Q-SF-4) | An Institution is content, not an Entity? | **Yes.** |
| Q-4 (Q-TC-3, Q-SF-8) | Commitment is the single home of obligations, contracts, debts and terms, instead of a "must" deontic? | **Yes.** |
| Q-5 (Q-TC-5) | Informal norms stay out of world truth; add acts that cite perceived facts, and seeded shared statements? | **Yes.** |
| Q-6 (Q-TC-2) | Matching is shape (c) widened, not a fifth shape? | **Yes.** |
| Q-7 (Q-SF-5) | The agenda is derived from motivation and Commitments, and a routine is Commitments plus habits? | **Yes.** |
| Q-8 (Q-MA-1, 2, 4, 6, 7, 11) | Memory: layers M0–M5 in the existing home; belief slots from a closed vocabulary; keep a belief whose sources are forgotten; a daily reflection pass gated by importance; no embeddings yet; drift metrics exported, never gated? | **Yes to all.** |
| Q-9 (Q-MA-10) | Reputation is subjective by default, and a pack only when a mechanism reads it? | **Yes.** |
| Q-10 (Q-TC-8) | Add an ODD export and declared outcome variables to `overall.md` RU-3? | **Yes.** |

### B. Controller and pack defaults (no public contract)

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-11 (Q-SF-7) | Unknown-person default, restated 2026-12-06: **an unknown person has familiarity 0 and neutral regard (0)**, in `motivated` and every reader? | **Yes.** It stops inverting homophily. |
| Q-12 (Q-TC-6 vs Q-MA-8) | Controller state for `rule` and `motivated`: #681 allows it, #680 refuses a store | **Allow state only as a pure function of the Controller's own seeded Observations, rebuilt on replay and never stored.** Both concerns hold. |
| Q-13 (Q-MA-3, 5, 9) | Models may propose beliefs and intentions (off by default, quote-anchored, budgeted); extract before consolidating; budgets per world day? | **Yes.** |
| Q-14 (Q-SF-6, Q-Ni-4) | Errand fix ahead of GOV-a, with re-recorded Market Town goldens and #670 numbers? | **Yes.** |
| Q-15 (Q-Ni-1, 2, 3) | Rank food by `ways`; shops only; reuse `base.eat`? | **Yes.** |
| Q-16 (Q-GA-2 … 6, 8, 9) | Governance as a plain ARC-61 file with the electorate by tag; secret ballot; the fine decided at `late-for-shift`; scheduled ballots plus LM/human proposals; quorum and a per-mille threshold; final votes; a stance from own lateness plus one attribute? | **Yes.** |

### C. Public contract change (needs an ARC)

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-17 (Q-GA-1) | Generic `while: <condition>` on Interaction List parameter entries, opt-in per pack? | **Yes.** It is the only grammar change, and every later owner reuses it. |
| Q-18 (Q-GA-10) | `while:` precedence: specificity first, then condition? | **Yes.** |
| Q-19 (Q-GA-11) | Unknown `while:` ids refused at genesis through `governance-configured`? | **Yes.** It fails closed. |
| Q-20 (Q-SF-3) | Agreement SDK helper at the third instance, with `economy` and `group-activity` refolded byte-identically? | **Yes.** |
| Q-21 (Q-TC-4) | Assertion as a contract when its first pack needs it, starting with the relay fix G-SF-2? | **Yes.** Level S now. |
| Q-22 (Q-GA-7) | The CORE_CONCEPTS level-S documentation PR lands before GOV-a C1? | **Yes.** |

### D. Kernel (needs an architecture review)

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-23 (Q-TC-7, A-1) | Review entry and exit of Persons mid-run (birth, death, migration, inheritance, kinship)? | **Yes, after GOV-a.** It is the only family that needs a kernel effect. |

### 13.1 Operator ruling, 2026-12-06

The operator ruled ("都同意", "all agreed"): **Q-1 … Q-23 are answered as recommended**, with one amendment
proposed by the primary coordinator and accepted by the operator:

- **From Q-13, model budgets per world day become their own early step, directly after MVP-0A.** Headless runs at
  full speed currently starve LM seats into the fallback controller. The memory lane (`memory-architecture.md`,
  #680) designs it.

A further operator point, the same day: "Familiarity and feeling must be separate; there are people you know well
but don't like." It is recorded in §5 (Relation values are several independent dimensions), in §10 (friendship,
dating and enmity differ by dimension values) and in G-SF-8. Q-11 is restated as: an unknown person has
familiarity 0 and neutral regard.

Consequences:
- `pr-gov-a-provisions.md` and `../mvp0/pr-s35-ni-food-errand.md` have every open question ruled. Their freeze
  waits for the red team's re-review of r2.
- The level-S text goes into `CORE_CONCEPTS.md` by the documentation PR of Q-22, before GOV-a C1.

