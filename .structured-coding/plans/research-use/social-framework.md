# Social framework: actors, relations, institutions, interaction shapes, change

**Lifecycle:** `DRAFT — PROPOSED EXTENSION OF CORE_CONCEPTS.md`. This document authorizes no code and edits no
specification. §§2–7 hold proposed specification text. If the operator agrees, a documentation PR moves that
text into [`docs/CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) and records one ARC decision.
**Parents:** [`person-model.md`](person-model.md) (agreed direction, 2026-12-06) and `overall.md` (research-use,
#667). **First instance:** [`pr-gov-a-measures.md`](pr-gov-a-measures.md) (DRAFT).
**Audit base:** `origin/main @ 963f0ae5`. Branch `docs/plan-social-framework`.

**Operator direction (2026-12-06, translated):**

> "When we define modules, types and concepts they must be generic and flexible. Even if unused now, define them
> completely up front; the MVP can use a subset. How can one framework cover the evolution of people's thoughts,
> needs, personality and political attitudes, and their interaction with social institutions, social things and
> other people, even running for office, hiring, marriage and dating? It need not be strict or fine-grained, but
> it must be structured and complete."
>
> "A person's itinerary should not be nailed down; it should be decided by needs. This should be the same for the
> game and for social simulation."

---

## 1. How "complete up front" and "no premature abstraction" fit together

A concept may sit at one of three levels:

| Level | What it is | Rule for entering it |
| --- | --- | --- |
| **S (specification)** | a defined term in `CORE_CONCEPTS.md`, with a shape every pack that models the thing must follow | when the operator agrees to this document. It costs no code. |
| **C (contract or SDK code)** | a type or helper in `contracts/` or `sdk/` | only when at least two existing packs already repeat the concept (`ENGINEERING_STANDARDS` §§ on premature abstraction; `CLAUDE.md` §4 item 11) |
| **P (pack)** | state, actions and facts in one System Pack | when a world needs the mechanism |

So the ontology is **complete at level S now**. It reaches level C only where the repository already shows the
repeated concept. The kernel learns **none** of it (INV-12; `VISION.md` §7.3 item 1). Each piece of state keeps one
owning System (INV-7).

What exists at C today: `Relation` and `RelationTypeDeclaration` (`contracts/src/relation.rs`: typed, directed or
undirected, owned by the declaring System, one edge per type per ordered pair); `Process`; `ActionIntent` and
`Event`; the Interaction List (`MODULE_SPEC.md` §4.2); extension catalogs (`ARC-62`).

## 2. The axes that span the space (completeness argument)

Every social phenomenon the operator listed answers six questions. The framework has exactly one concept family
for each question:

| Axis | Question | Concept family | Section |
| --- | --- | --- | --- |
| Who | who acts and who is acted on | **Actors**: Person, Organization | §3 |
| State | what an actor is like inside, now | **Inner state** in four kinds | §3 |
| Relation | how actors stand to each other | **Relation** with ends, lifecycle and owned values | §4 |
| Rule | what is permitted, required and how it changes | **Institution**: Positions, rules-in-use, Measures, procedures | §5 |
| Protocol | the shape of a social act | **Interaction shapes**: act, agreement, collective choice, joint Process | §6 |
| Change | how any of the above changes over time | **Event with a cause**; **update functions** in catalogs | §7 |

Space, time and things already have their own families (Place, `CORE_CONCEPTS` §§6, 17; Item §7). The framework
does not repeat them.

**Why these six suffice.** This is an argument, not a proof.
- **Coleman's boat** (Coleman 1990). Macro conditions (Institutions, Relations) reach a Person only as an
  Observation: disclosed rules, offers and facts. That is macro → micro. A Controller turns that into an
  ActionIntent: micro → micro. The fact that results, alone or aggregated by a collective choice, changes Relations
  and Institutions: micro → macro. Each arrow has exactly one home.
- **Hedström's DBO** (Hedström 2005). Desires are inner state kinds (ii) and (iii) of §3. Beliefs are memory,
  kind (iv). Opportunities are the Observation's affordances, which already exist (`CORE_CONCEPTS` §15.2).
- **Ostrom's IAD** (Ostrom 2005). The *action situation* is a Place, a Process and its affordances. *Rules-in-use*
  are an Institution's rules. The *operational, collective-choice and constitutional* levels are §5.3.
- **Role theory** (Merton 1957 *(known text)*). A role is a Position plus the rules attached to it, held through a
  Relation. It is not a property of the Person.

**Deliberately out of scope:**
- the meaning of language (an utterance is text that a System never reads);
- culture as an entity;
- legal reasoning;
- macro aggregates stored as state (they are always derived from facts);
- game-theoretic solvers;
- psychological or sociological validity (S-3 of `overall.md`).

## 3. Actors and inner state (proposed text: CORE_CONCEPTS §4.6, "Inner state")

> **Actors.** The only entities that act are Persons and Organizations (`CORE_CONCEPTS` §§4, 8). An Organization
> acts through a seat: a Person holding a Position in it, or an Organization seat (the WE-b director rule,
> `ARC-88`).
>
> **Inner state** is a Person's state that is not position, possessions or relations. It comes in four kinds. Each
> kind has a world-truth owner (a System) and may have a subjective counterpart (Controller memory, INV-4):
>
> | Kind | Examples | World-truth owner | Changes |
> | --- | --- | --- | --- |
> | (i) stable traits | identity, `fixed` attributes, the authored persona | `attributes`, `persona` | never |
> | (ii) dispositions | `evolving` attributes (personality, values), a persona revision, a **Stance** on an **Issue** | `attributes`; `persona`; the pack that owns the Issue | by an accepted proposal citing a cause |
> | (iii) fast states | needs, affect | `needs`; an affect pack | lazily, from facts and time |
> | (iv) memory | episodes, consolidated summaries, self-narrative | none: Controller-side | by the memory policy (`ARC-59/87`) |
>
> An **Issue** is a declared subject on which a Person may hold a Stance. It is named by a qualified id and
> declared by the pack that owns Stances on it. A **Stance** is a Person's position on one Issue: a `level` value
> in the attribute sense of §4.5, owned by that pack, and changed only like an `evolving` attribute. A private
> opinion that no mechanism reads is memory, not a Stance.

**Gap.** No pack owns Issues or Stances today. `motivated` reads one's own attributes (`Attribute(i)`), so a Stance
modelled as an evolving attribute is readable without new controller code.

## 4. Relations with ends, lifecycle and values (proposed text: an addition to §9)

> A Relation type declares two **ends**, each labelled in the declaring pack's vocabulary (`employer` / `employee`;
> `partner` / `partner` for an undirected type). A relation's **lifecycle** is three facts the owner states:
> *formed*, *changed* (its values moved) and *dissolved*. Each fact cites its cause. Values on an edge are a
> Component keyed by the edge, owned by the declaring System and reduced from facts (`relationships`, `ARC-28`).

| Relation type | Ends | Owner today | Formed by |
| --- | --- | --- | --- |
| `knows` | knower → known | `relationships` | reduction of `spoke`, invitations, activities |
| `employed-by` | employee → employer | `employment` | genesis only |
| `member-of` | member → Organization | none | an agreement (§6 b) or a Position |
| `partner-of` | partner ↔ partner | none | an agreement |
| `holds` | Person → Position (§5) | none | a collective choice or an appointment |
| `owns` | Organization → Place, Person → Item | `economy` (shop operator), `inventory` | genesis, trade |

The Relation contract already has edges, direction and an owner. What is new here is only the end labels and the
lifecycle facts, both at level S.

## 5. Institutions (proposed text: new CORE_CONCEPTS §9.1)

> An **Institution** is a declared, named set of rules that applies to a set of actors. It consists of:
>
> 1. **Positions**: named slots that a Person may hold through a `holds` Relation (manager, member, mayor,
>    voter). A Position is not a tag: a tag is authored and fixed during play (`MODULE_SPEC` §4.2, "Classes are
>    fixed during play"), while holding a Position is a Relation with a lifecycle.
> 2. **Rules-in-use**: who may, must or must not do what, under which conditions, and with what consequence.
> 3. **Parameters**: the numbers those rules read, typed and bounded by the owning pack.
> 4. **Procedures**: how Positions are filled and how rules or parameters change, as collective choices (§6 c).
>
> An Institution is **not an Entity**. It is world content plus the System Packs that enforce it. An
> Organization (an Entity with a wallet, places and members) may *operate* an Institution, as a company operates
> employment's rules. A law may have no Organization of its own.

### 5.1 The Interaction List is already a partial ADICO

Crawford and Ostrom (1995) split an institutional statement into Attribute, Deontic, aIm, Condition and Or-else.
The existing contracts map onto it as follows:

| ADICO | MineWorld today | Gap |
| --- | --- | --- |
| Attribute (who) | Interaction List selector: an entity class or implicit class (`actor`, `target`) | selecting by **Position** held (it is dynamic, classes are fixed) |
| Deontic | `permit` / `forbid` | **must** (obligation). Today an obligation is pack code with a Process: the shift (employment), a punctual agenda part (`ARC-280`) |
| aIm (action) | an action type the owner declares | — |
| Condition | `place`, region, `during:` a happening (`economy`, `ARC-88`) | **while a Measure is in force** (§5.2) |
| Or else | the owner's consequence facts (`late-for-shift` → `wage-deduction-due`) | — |

ADICO also distinguishes **norms** (no or-else) and **shared strategies**. In MineWorld a norm is a Controller
policy (`rule`'s data, `motivated`'s curves), not world truth. That is correct by INV-6: nobody enforces it.

### 5.2 Measures

> A **Measure** is a named, author-declared change to rules-in-use or parameters that is either *in force* or
> *not in force*. A Measure is declared by the Institution's procedure pack (for example `governance`). Its
> effect is declared **by each owner pack in its own configuration**, as entries that apply while the Measure is
> in force, within that owner's bounds. Enacting and repealing a Measure are facts. The owner answers those facts
> with facts of its own that cite them. No pack writes another pack's state, and a Measure grants nothing the
> owner did not declare.

This is the `ARC-88` pattern generalised: `happenings` announces; `economy` answers its own `price_modifiers`.

### 5.3 Levels (Ostrom)

| Level | Who decides | MineWorld |
| --- | --- | --- |
| Constitutional | the world author | which Institutions, Positions and Measures exist; procedures; owners' bounds |
| Collective choice | Persons through a procedure | enacting and repealing Measures; filling Positions |
| Operational | Persons acting | ActionIntents judged by the rules in force |

Changing the constitutional level at run time is out of scope.

## 6. Interaction shapes (proposed text: new CORE_CONCEPTS §12.2)

> Every social act instantiates one of four shapes. A shape is a pattern of ActionIntents, facts and a Process. It
> is not a contract type: each pack states its own actions and facts in its own vocabulary.

| Shape | Steps (facts) | Outcome | Existing instances |
| --- | --- | --- | --- |
| **(a) Act** | one intent → one fact | a fact others may react to | `talk`, `give`, `penalize`, `eat`, `post` (notices) |
| **(b) Agreement** | a *proposal* to a counterparty → *accepted* / *declined* / *withdrawn* / *expired* | on acceptance: a Relation formed or changed, or a transfer | `economy` haggling (`price-proposed` → `proposal-accepted`, 15 min, ≤ 8 per seller); `group-activity` (`invited` → `invitation-accepted`, 30 min) |
| **(c) Collective choice** | *opened* → deliberation (shape a and d among participants) → *aggregated* by a declared rule → *enacted* or *failed* | a Measure in or out of force; a Position filled | none (first: `pr-gov-a-measures.md`) |
| **(d) Joint Process** | a Process with several participants, started and ended by its owner | facts at its end that others reduce | group activity, the shift, a conversation; later a courtship or a term of office |

Terminology check: "offer" already means an affordance (`CORE_CONCEPTS` §15.2), so shape (b) uses *proposal*.
`attribute-change-proposed` is a System-to-System proposal, not a shape (b) step; it keeps its name. "Joint
Process" is a Process; it adds no term.

**Level C, now justified for shape (b) only.** Two packs already repeat it: open proposals with expiry, a cap, and
accept / decline / withdraw. Recommended path:
1. Write the shape as specification now.
2. Extract a small SDK helper (expiry, per-holder cap, lifecycle) when a **third** instance arrives (hiring,
   dating or lending).
3. Fold `economy` and `group-activity` onto that helper as a refactor that changes no byte: the same fact type
   ids, payloads, audiences and codes. The evidence would be their golden replays and `mineworld replay` on saved
   worlds.

Shapes (a) and (d) need no code. Shape (c) gets its code in `governance`, its first instance, and moves to the
SDK only when a second instance appears (elections).

## 7. Change (proposed text: an addition to §11)

> Every change to inner state, to a Relation or to rules in force is an Event that cites its cause (INV-15). An
> **update function** is a pure, integer, catalog-listed function (`ARC-62`) that a pack applies to facts it hears
> in order to propose or state a change. Examples: a threshold (Granovetter), bounded confidence
> (Deffuant / Hegselmann–Krause), and decay (the existing `DecayCurve`). Rule and scored worlds change only
> through update functions, so the change is seeded and byte-reproducible. A language model changes world truth
> only through a bounded ActionIntent that the owner validates (`person-model.md` §4). Removing every model
> leaves every update function working.

## 8. A Person's agenda is derived, not authored

> **Agenda.** What a Person does next is a Controller's decision from two sources:
> 1. **motivation**: inner state of kinds (ii) and (iii);
> 2. **obligations** that come from Relations and Institutions: a shift from `employed-by`, an accepted
>    invitation's time and place, a term of office.
>
> An authored routine is, at most, a set of obligations (its `punctual` parts) and habits (its other parts, which
> carry a preference weight). It is not an itinerary. The same rule holds for game and simulation, because both
> use the same Controllers and Systems.

### 8.1 Audit of today

- **Fixed at genesis.** `schedule` owns `Routine` from the person file, and the `routine` Process states
  `agenda-changed` at each boundary, every day alike. `employment`'s `job` is also fixed. The schedule moves nobody
  (`systems/schedule/README.md`).
- **`rule`** follows its agenda with probability 90 per consult (`FOLLOWS_AGENDA`, `cognition/rule-controller/
  src/agenda.rs`). Its precedence (`ARC-286`) is: asleep → due commute (a punctual part only) → eat held food →
  **fetch** → social. Needs already override a non-punctual agenda part for eating held food and for fetching.
- **What fetch does today** (`fetch.rs` steps 7–9): it walks only to an **adjacent** doorway's shop-tagged place,
  or out of a one-door place. This is despite `economy` disclosing `shop-stock` (every shop and what it stocks)
  and `movement` disclosing `ways` (doorway count and length to the 32 nearest places), and `walk-to` planning
  routes through any number of doorways (`ARC-75`, `ARC-281`).
- **`motivated`** (with #677): hunger raises `eat`/`buy` offers *here* and `Door` options to *adjacent* eat-,
  shop- or work-tagged places (`door_considerations`). The only long-range move is `Commute` to the agenda.
- **Hence F-600-1 (#677).** A hungry resident whose agenda never passes a café never finds food (Dev every day;
  Bob and Erin after day 1). Nothing nearby offers food, and nothing far away is ever chosen.

### 8.2 Smallest step: "hungry → go find food" in the shared layer

- **A shared pure function** in `cognition/rule-controller` beside `commute` (which `motivated` already uses):
  *nearest food source* = the nearest `shop-stock` place that stocks a kind that nourishes me (from `needs`'
  `kinds`), ranked by `ways` (doors, then length, then `PlaceId`). It reads disclosures only and names no place.
- **`rule`:** in fetch step 7, when no adjacent doorway qualifies, `walk-to` that place, subject to the existing
  `errand_fits` check (it never makes a punctual part late).
- **`motivated`:** a new option, `Errand(place)`, scored `base.eat` × `hungry` × the ATUS eating hour, also gated
  by `errand_fits`. It walks with `walk-to` as `Commute` does.
- **No world contract changes.** No client or game-only rule is involved. A world without `needs`,
  `shop-stock` or `ways` is byte-identical (I-Nc-1).
- **Recommendation: do it before the governance PR**, as a small MVP-0 fix of the #600 family (Q-SF-6). It is
  1–2 commits and lets Market Town's AC-Nc3-3 pass. Turning routines into habits with weights is the longer
  step, after the needs catalog.

## 9. Coverage

| Phenomenon | Shape | Relation / Institution / inner state | Existing instance | Missing |
| --- | --- | --- | --- | --- |
| Attitude change | (a) facts → update function | Stance on an Issue (ii) | `trait-changed` path (no proposer) | Issue pack; a catalog of update functions |
| Friendship | (a), (d) | `knows` values | `relationships` | — |
| Dating | (b) ask out → accept; (d) dates | `partner-of` (courting) | invitations (shape) | a partnership pack |
| Marriage | (b) proposal; optionally (c) a registry | `partner-of` (married); Institution "marriage" | — | same pack plus Positions |
| Hiring | (b) employer proposes → applicant accepts | `employed-by` formed | penalize (a) only | a run-time hire in employment or a labour-market pack |
| Firing | (a) by a Position holder, under rules | `employed-by` dissolved | — | same |
| Promotion | (a) or (c) | `holds` manager | `manages: true` (genesis) | Positions |
| Running for office | (c) election fills a Position | `holds` office; term as (d) | — | elections (after gov-a) |
| Voting on policy | (c) | Measure in force; owner entries | — | **gov-a** |
| Joining an organization | (b) or (c) | `member-of` | — | a membership pack |
| Trade | (b) / (a) buy | transfer | `economy` buy and haggle | — |
| Lending | (b) then (d) the loan's term | a debt edge with values | — | a credit pack (L4, `overall.md` §2.3) |

## 10. Shared-layer gaps to place (from #677 and #678)

| ID | Gap | Layer | Placement |
| --- | --- | --- | --- |
| G-SF-1 | F-600-1: hunger never leads far (§8.1) | controllers, shared | small PR (§8.2), before gov-a |
| G-SF-2 | `rule`'s reply nests quotes. Each hop quotes the line heard plus the lowest-id speaker's newest line, cut at 80 characters with a 26-character prefix, so content dies in about 2 hops (`act.rs:119-139`, `paced.rs:420-437`; #678 §2) | shape (a), Controller policy | a pass-on band that quotes the innermost original line (#678 item 4) |
| G-SF-3 | `motivated` is silent in Market Town (#678 §2) | Controller | #600 class: diagnose first |
| G-SF-4 | `motivated` prefers strangers: no acquaintance record scores 1 000, familiarity 0 scores 400 (`settings.rs:271`, `considerations.rs:247-249`) | Controller policy | needs an operator default (Q-SF-7) |
| G-SF-5 | No obligation deontic ("must") in rules-in-use | §5.1 | specification now; code with the first pack that needs it |
| G-SF-6 | Interaction List selectors cannot name a Position held | §5.1 | with Positions (elections) |

## 11. Open questions

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-SF-1 | Accept the six axes and their families (§2) as a CORE_CONCEPTS extension at level S? | **Yes.** One documentation PR plus one ARC record. |
| Q-SF-2 | New defined terms: Inner state, Issue, Stance, Institution, Position, Measure, Agreement, Collective choice, update function, end (of a Relation). Any to rename? | **Accept as listed.** Avoid "role" (it collides with Interaction List roles and role tags), "offer" (affordance) and "topic" (`notices`). |
| Q-SF-3 | Shape (b): extract an SDK helper now or at the third instance? | **At the third instance**, then refold `economy` and `group-activity` with no byte change. |
| Q-SF-4 | An Institution as world content (no Entity), with an Organization optionally operating it? | **Yes.** |
| Q-SF-5 | "Agenda is derived" (§8): adopt as specification now, with routines read as obligations plus habits? | **Yes as specification.** Code: §8.2 now; weighted habits after the needs catalog. |
| Q-SF-6 | Schedule the §8.2 errand fix before gov-a? | **Yes.** It is small, MVP-0-scoped, and fixes AC-Nc3-3. |
| Q-SF-7 | `motivated`'s stranger default (G-SF-4): should an unknown person score like familiarity 0? | **Yes.** Unknown = 0 familiarity, so homophily is not inverted. |
| Q-SF-8 | Obligations ("must") as a deontic in the Interaction List? | **Not yet.** Keep obligations as pack Processes until two packs repeat the shape. |
