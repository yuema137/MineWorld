# Social theory coverage of the unified framework

**Lifecycle:** `DRAFT — REVIEW INPUT, NOT A DESIGN`. This document authorizes no code and edits no specification.
It stress-tests the six-axis framework of `social-framework.md` (branch `docs/plan-social-framework`, PR #673)
against social theory and computational social science, and proposes additions to that framework. Accepted
additions move into `social-framework.md` (and from there into `CORE_CONCEPTS.md`) by that document's own path.
**Parents:** `social-framework.md` (DRAFT, read at `3d45e5fe8`), `person-model.md` (AGREED DIRECTION 2026-12-06),
`overall.md` (research-use, scope rule S-3 and gap A-1).
**Audit base:** `origin/main @ 90fba8b03`. Branch `docs/plan-theory-coverage`.
**Binding:** [`CLAUDE.md`](../../../CLAUDE.md), [`VISION.md`](../../../docs/VISION.md) §1.2,
[`CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) §§2, 4, 5, 8–15.

**Operator direction (2026-12-06, translated):** "Read more sociology and computational sociology, and strive for
the framework to be complete and flexible. Before LLMs we could only build simple mathematical models. Now agents,
given the right memory mechanism, make it genuinely possible. We want to build exactly that."

**Scope rule (S-3, unchanged).** The platform guarantees that a setting, interaction or institution can be
*expressed, swapped, seeded, reproduced and observed*. It does not guarantee realism. The test below is therefore
"can a pack author express this concept without a framework edit", never "is this theory true". The kernel stays
ignorant (INV-12): every addition below is level S (specification) or P (pack), never kernel vocabulary, except
where §3 TC-8 names the already-known kernel question A-1.

**Status vocabulary.** COVERED: expressible by the framework as drafted (including "derived": computed from facts and
Relations, never stored, per `social-framework.md` §2). PARTIAL: expressible only with a workaround, a missing slot or
an LM-only path. MISSING: no element of the framework can express it.

**Source key.** A link means the abstract or full-text page was opened for this review. *(known text)* means a
canonical book or article cited from the standard account, not re-read for this review. *(secondary)* means the
claim comes from a citing paper or search summary, not the source itself.

---

## 1. Primitives each tradition needs

| Tradition | Sources | Primitive concepts it needs |
| --- | --- | --- |
| Rational choice, bounded rationality | Simon 1955, *QJE* 69(1) *(known text)*; Coleman 1990, *Foundations of Social Theory* *(known text)* | actor; interest; resource; control over resources; transfer of control (exchange, authority, trust); corporate actor; norm as a transfer of rights to control an action; satisficing under limited information |
| Analytical sociology | Hedström 2005, *Dissecting the Social* *(known text)*; Hedström & Swedberg 1998 *(known text)*; Elster 2007, *Explaining Social Behavior* *(known text)* | desires, beliefs, opportunities (DBO); mechanism as a reusable micro → macro pattern; adaptive preferences, precommitment, emotions as mechanisms |
| Symbolic interactionism, roles | Mead 1934 *(known text)*; Goffman 1959, 1974 *(known texts)*; Merton 1957 *(known text)* | self from reflected appraisal; generalized other; front and back stage; audience; frame (definition of the situation); role set; role as expectations attached to a position |
| Identity theory | Stryker 1980 *(known text)*; Burke & Stets 2009, *Identity Theory* *(known text)* | identities tied to positions; salience hierarchy; commitment (number and strength of ties that depend on an identity); identity standard compared with perceived appraisal (a control loop) |
| Affect control theory | Heise 1979, 2007 *(known texts)*; Interact simulator *(known text)* | culture-wide EPA sentiment dictionary for identities and behaviours; transient impressions; deflection; situated identity of each participant |
| Exchange theory | Homans 1958 *AJS*; Blau 1964; Emerson 1962 *ASR* 27(1) *(known texts)* | reciprocity; diffuse unspecified obligations (Blau); dependence = value of what B gets from A ÷ availability of alternatives; power as dependence; balancing operations |
| Networks | Granovetter 1973 *AJS* 78(6), 1978 *AJS* 83(6), 1985 *AJS* 91(3) *(known texts)*; Burt 1992 *(known text)*; McPherson, Smith-Lovin & Cook 2001, *Annu. Rev. Sociol.* 27 *(known text)*; Centola & Macy 2007, [*AJS* 113(3)](https://repository.upenn.edu/asc_papers/590) *(secondary: abstract)* | tie; tie strength (time, intensity, intimacy, reciprocity); bridge; structural hole and knowledge of others' ties; homophily (status and value); triadic closure; embeddedness; threshold; complex contagion (several distinct sources) |
| Social capital | Bourdieu 1986, "The Forms of Capital"; Coleman 1988 *AJS* 94 suppl.; Putnam 2000 *(known texts)* | capital as resources reachable through ties; closure; generalized trust; civic association membership |
| Status | Berger, Cohen & Zelditch 1972 *ASR* 37(3); Ridgeway 1991 *(known texts)* | diffuse and specific status characteristics; performance expectations; power-and-prestige order inside a task group; status beliefs that spread through encounters |
| Authority, institutions | Weber, *Economy and Society* *(known text)*; North 1990 *(known text)*; Ostrom 1990, 2005 *(known texts)*; Crawford & Ostrom 1995 *APSR* 89(3) *(known text)*; DiMaggio & Powell 1983 *ASR* 48(2) *(known text)*; Searle 1995, *The Construction of Social Reality* *(known text)*; Jensen & Meckling 1976 *(known text)*; Cohen, March & Olsen 1972 *ASQ* 17(1) *(known text)* | office; legal-rational, traditional, charismatic authority; legitimacy as belief; hierarchy of offices; rules of the game vs players; ADICO; seven rule types (position, boundary, choice, aggregation, information, payoff, scope); three levels; eight design principles (boundaries, congruence, collective choice, monitoring, graduated sanctions, conflict resolution, right to organize, nesting); isomorphism (coercive, mimetic, normative); status function "X counts as Y in C" with deontic powers; principal, agent, hidden action, monitoring, incentive; choice opportunities, problems, solutions, participants |
| Stratification, fields | Bourdieu 1984, 1986 *(known texts)*; Blau & Duncan 1967 *(known text)*; Granovetter 1974, *Getting a Job* *(known text)*; Gale & Shapley 1962; Roth & Sotomayor 1990; Roth 2008 *(known texts)*; Becker 1973 *JPE* 81(4); Kalmijn 1998 *Annu. Rev. Sociol.* 24 *(known texts)* | economic, cultural (embodied, objectified, institutionalized), social, symbolic capital; conversion between capitals; field with its stakes; habitus; class position; intergenerational mobility; vacancy; information through contacts; two-sided preferences; stable matching; clearinghouse; exploding offers and unraveling; household production; assortative mating |
| Norms, influence, diffusion | Bicchieri 2006 *(known text)*; Axelrod 1986 *APSR* 80(4), 1997 *JCR* 41(2) *(known texts)*; DeGroot 1974 *JASA*; Friedkin & Johnsen 1990; Deffuant et al. 2000; Hegselmann & Krause 2002 *JASSS* 5(3) *(known texts)*; Rogers 1962 *(known text)*; Kuran 1995 *(known text)* | empirical and normative expectations; conditional preference to conform; peer sanction and meta-norm (sanctioning non-sanctioners); opinion as scalar, vector or nominal features; influence weights; stubbornness / anchoring to an initial opinion; confidence bound; adoption; expressed versus private preference (falsification) |
| Collective action | Olson 1965; Marwell & Oliver 1993; Granovetter 1978 *(known texts)* | public good; contribution; selective incentive; critical mass; production function; threshold distribution; assurance (conditional participation) |
| Political behaviour | Downs 1957; Campbell et al. 1960; Fiorina 1981 *(known texts)*; LLM voting: Yang et al., [arXiv 2402.01766](https://arxiv.org/abs/2402.01766) (via `person-model.md`) | issue positions on dimensions; party identification as attachment; retrospective evaluation of an office holder's term; turnout cost; campaign; deliberation; ballot and aggregation rule |
| Life course, demography | Elder 1994 *SPQ* 57(1) *(known text)*; Ryder 1965 *ASR* 30(6) *(known text)* | life event; transition and its timing; trajectory; cohort; linked lives; birth, death, migration; household formation and dissolution; inheritance |
| Generative social science, ABM | Schelling 1971 *J. Math. Sociol.*; Epstein & Axtell 1996; Epstein 1999 *Complexity* 4(5); Gilbert & Troitzsch 2005 *(known texts)*; Grimm et al. 2020, [ODD second update, *JASSS* 23(2) 7](https://jasss.soc.surrey.ac.uk/23/2/7.html); Ghorbani et al. 2013, [MAIA, *JASSS* 16(2) 9](https://jasss.soc.surrey.ac.uk/16/2/9.html) | environment with renewable resources; metabolism; vision; reproduction, death, inheritance; cultural tags; seeded stochasticity; scheduling; observation of outputs; MAIA's five structures (§5) |
| LLM-era simulation | Park et al. 2023, [arXiv 2304.03442](https://arxiv.org/abs/2304.03442); Park et al. 2024, [arXiv 2411.10109](https://arxiv.org/abs/2411.10109); Piao et al., AgentSociety, [arXiv 2502.08691](https://arxiv.org/abs/2502.08691); Vezhnevets et al., Concordia, [arXiv 2312.03664](https://arxiv.org/abs/2312.03664), and its entity-component follow-up [arXiv 2507.08892](https://arxiv.org/abs/2507.08892) *(secondary: search summary)*; Gao et al. survey, [arXiv 2312.11970](https://arxiv.org/abs/2312.11970) | memory stream and reflection; persona grounding; Game Master that resolves natural-language actions into outcomes; component-built agents; needs, emotions, attitudes per topic (AgentSociety) |
| Critiques of LLM simulation | Wang, Morgenstern & Dickerson, [arXiv 2402.01908](https://arxiv.org/abs/2402.01908) (flattening and misportraying identity groups); Argyle et al. 2023, *Political Analysis* *(known text)*, and its critics *(secondary)*; Larooij & Törnberg 2025, [arXiv 2504.03274](https://arxiv.org/abs/2504.03274) (critical review of generative ABM; validation) *(secondary: abstract)*; homogenization in silicon samples, [arXiv 2409.02601](https://arxiv.org/html/2409.02601v3) *(secondary: search summary)*; LLM consensus drift, Chuang et al., [arXiv 2311.09618](https://arxiv.org/abs/2311.09618) (via `person-model.md`) | variance and subgroup heterogeneity; modal-answer bias; prompt and analytic-choice sensitivity; persona leakage into the outcome variable; validation against human data; mechanism plausibility |

**Concordia's Game Master, in MineWorld terms.** Concordia lets a model-driven Game Master decide what a
natural-language action does. MineWorld deliberately does not: an ActionIntent is typed, and the owning System
decides (INV-6, INV-10). The Game Master's useful role (narrate, check plausibility, ground in a space) maps to
Systems plus Observations; its *generative* role (an LLM inventing consequences) is outside world truth. This keeps
"remove every model and the world is valid" true. Its component-built agents are what MineWorld's Controller plus
memory home already are.

---

## 2. Coverage matrix

Axes: **A** Actors · **I** Inner state (i traits, ii dispositions/Stances, iii needs/affect, iv memory) · **R**
Relations · **N** Institutions · **P** Protocol shapes (a act, b Agreement, c Collective choice, d joint Process) ·
**C** Change (caused Event, update function). "Ctl" = Controller policy. TC-n points to §3.

| # | Primitive | Element | How, in one line | Status |
| --- | --- | --- | --- | --- |
| 1 | Individual actor | A | Person, controlled by any Controller (INV-1) | COVERED |
| 2 | Corporate actor | A | Organization acting through a seat (`ARC-88`) | COVERED |
| 3 | Interest, desire | I ii–iii | needs catalog plus dispositions; Coleman's "interest in an event" = what a Ctl scores | COVERED |
| 4 | Opportunity | Observation | affordances (`CORE_CONCEPTS` §15.2) | COVERED |
| 5 | Belief | I iv | subjective memory (§5.3) | COVERED |
| 6 | Decision rule, satisficing | Ctl | `rule`, `motivated`, LM; bounded by the Observation (INV-13) | COVERED |
| 7 | Agent state across decisions (learning, tit-for-tat, adaptation) | I iv | memory home exists for LM seats; `rule` and `motivated` keep no state between consults | PARTIAL → TC-10 |
| 8 | Mechanism | C | update functions in a catalog; Ctl policies | COVERED |
| 9 | Resource and control | (none generic) | each owner pack holds a quantity (money in `economy`, goods in `inventory`); no shared notion of "a resource an actor controls" | PARTIAL → TC-1 |
| 10 | Capital types and conversion | I, R, packs | economic = wallet; embodied cultural = evolving attribute; objectified = Item; institutionalized = Position or credential; social = derived from R; conversion = Agreement across two owners | PARTIAL → TC-1 |
| 11 | Exchange | P a, b | `give`; trade and haggling as Agreements | COVERED |
| 12 | Diffuse reciprocity (Blau) | R values, I iv | `regard` moves on acts; no record of "B owes A a favour" | PARTIAL → TC-3 |
| 13 | Power-dependence | derived | from needs, resources held and alternatives in Observations | COVERED (derived) |
| 14 | Tie, tie strength | R | Relation plus `familiarity`, `regard` values (`relationships`) | COVERED |
| 15 | Network structure (bridges, holes, closure, embeddedness) | derived | computed from Relations at export | COVERED (derived) |
| 16 | Knowing others' ties (brokerage) | Observation | third-party Relations are not disclosed; only LM gossip carries them | PARTIAL → TC-4 |
| 17 | Homophily | I i–ii, Ctl | `perceivable` attributes and expressed Stances read by Ctl | COVERED |
| 18 | Triadic closure, introduction | P a, d | a pack's `introduce` act or a group activity | COVERED (pack) |
| 19 | Social capital | derived, I ii | from Relations and memberships; generalized trust as a disposition | COVERED (derived) |
| 20 | Trust (placing resources before return) | P b, R | an accepted Agreement whose return is later; trust level as a Relation value | PARTIAL → TC-3 |
| 21 | Status characteristic | I i | diffuse: `perceivable` attribute; specific: evolving attribute (skill) | COVERED |
| 22 | Performance expectation, power-and-prestige order | I iv, P d | beliefs in memory; turn-taking inside a joint Process is pack policy | PARTIAL → TC-9 |
| 23 | Reputation (third-party-visible) | (none) | only dyadic `regard`; no record others can read or that an institution keeps | MISSING → TC-4 |
| 24 | Information transmission, gossip, testimony | P a | utterances are text that no System reads (§2 out of scope), so a rule Ctl cannot pass a fact on | MISSING → TC-4 |
| 25 | Self, reflected appraisal (Mead) | I iv | self-narrative in memory (L3) | COVERED |
| 26 | Role (expectations attached to a position) | N, R | Position plus rules-in-use, held via `holds` | COVERED |
| 27 | Participant role in a situation | P d | a Process has participants but no labelled parts (interviewer / candidate, host / guest) | PARTIAL → TC-9 |
| 28 | Identity and its salience | N, I ii | identities = Positions held and Relation ends; no salience slot | PARTIAL → TC-6 |
| 29 | Front and back stage, audience | Place, Event `Visibility` | who perceives an act is the emitter's declared audience | COVERED |
| 30 | Expressed versus private stance | I ii | a Stance is one value; no difference between what is said and what is held | MISSING → TC-6 |
| 31 | Frame, definition of the situation | P d, Place | the Process type and Place imply it; nothing shares it as a declared, disclosed value | PARTIAL → TC-9 |
| 32 | Affect, sentiment (ACT EPA) | I iii | `affect` pack deferred (Q-PM-8); EPA dictionary would be pack data | PARTIAL |
| 33 | Institution, rules-in-use (ADICO) | N | §5, §5.1 of `social-framework.md` | COVERED |
| 34 | Constitutive rule, status function | N, owner pack | an owner's action → fact semantics *is* "X counts as Y in C" (a vow in a registry counts as marriage) | COVERED |
| 35 | Obligation ("must") | N | pack Processes only (G-SF-5) | PARTIAL → TC-3 |
| 36 | Contract, promise, debt | P b | an Agreement ends at acceptance; what remains owed is not a record | PARTIAL → TC-3 |
| 37 | Office, Position | N | Position held through `holds` | COVERED |
| 38 | Authority (Weber's three types; Coleman's authority relation) | N, R | legal-rational: Position by procedure; traditional: Position by kinship rule; charismatic: following by `regard` | COVERED |
| 39 | Hierarchy between Positions (bureaucracy) | N | Positions are slots, not Entities; "supervises" between slots is not stated | PARTIAL → TC-5 |
| 40 | Legitimacy | I ii | a Stance on an Issue that names an Institution | COVERED |
| 41 | Formal sanction (or-else) | N | owner's consequence facts (`wage-deduction-due`) | COVERED |
| 42 | Graduated sanction | N | owner parameters keyed to prior-violation counts | COVERED |
| 43 | Informal norm | Ctl | Ctl policy (`social-framework.md` §5.1); no shared statement agents can perceive | PARTIAL → TC-2 |
| 44 | Peer (informal) sanction, meta-norm | P a | no act can *cite another fact as its object* ("reproaches B for X") | MISSING → TC-2 |
| 45 | Collective-choice procedure | P c | open → deliberate → aggregate → enact | COVERED |
| 46 | Rule levels (Ostrom) | N | constitutional = author, collective = Measures, operational = intents | COVERED |
| 47 | Information rules (who may know what) as changeable | N | each pack's disclosure is fixed code; a Measure cannot change it | PARTIAL → TC-5 |
| 48 | Monitoring | N, Event `Visibility` | a Position holder in the audience of the facts | COVERED |
| 49 | Nested institutions | N | an Institution scoped inside another is not stated | PARTIAL → TC-5 |
| 50 | Principal-agent, delegation | P b, Observation | INV-13 gives hidden action by construction; the mandate needs a Commitment | PARTIAL → TC-3 |
| 51 | Organizational field, isomorphism | N, A | Organizations would need to see others' Measures in force | PARTIAL → TC-5 |
| 52 | Field (Bourdieu) | N, TC-1 | Institution with its Positions plus the resource that is at stake in it | PARTIAL → TC-1 |
| 53 | Habitus | I ii, C | dispositions sampled by origin at genesis, then moved by update functions | COVERED |
| 54 | Group with membership | A, R | Organization plus `member-of`; categories (class, ethnicity) derived from attributes | COVERED |
| 55 | Class position, mobility | derived | from employment, resources; intergenerational needs births | PARTIAL → TC-8 |
| 56 | Matching market (two-sided) | P b, c | decentralised = many Agreements with expiry; centralised clearinghouse has no outcome kind "Relations formed" | PARTIAL → TC-7 |
| 57 | Vacancy, search, referral | P a, `notices` | posted notice; referral needs TC-4 | COVERED |
| 58 | Attitude, opinion (scalar) | I ii | Stance `level` on an Issue | COVERED |
| 59 | Multi-feature or nominal culture; certainty; stubbornness | I ii | a Stance has one `level`; Axelrod's features, Deffuant's uncertainty, Friedkin–Johnsen's anchor need more | PARTIAL → TC-6 |
| 60 | Adoption threshold, complex contagion | C | update function counting distinct perceived sources | COVERED |
| 61 | Normative and empirical expectations (Bicchieri) | I iv | LM memory; rule Ctl has no memory (row 7) | PARTIAL → TC-10 |
| 62 | Public good, collective action | P a, d | contribution acts; a joint Process that starts when k have committed (assurance) | COVERED |
| 63 | Vote, election, candidacy, campaign | P c, d | (c) fills a Position; candidacy is a proposal; a campaign is acts in a Process | COVERED |
| 64 | Party identification | I ii, R | a Stance on an Issue naming a party Organization, or `member-of` | COVERED |
| 65 | Deliberation | P c | the deliberation phase: talk among participants | COVERED |
| 66 | Retrospective evaluation | I iv | memory of facts during an office holder's term | COVERED |
| 67 | Life event, trajectory | C, biography | facts with causes; biography is derived (§5.2) | COVERED |
| 68 | Age, timing of transitions | A | birth information plus WorldTime | COVERED |
| 69 | Cohort | derived | grouping by birth information; new cohorts need entry | PARTIAL → TC-8 |
| 70 | Birth, death, migration | (none) | no System can create or retire a Person mid-run (A-1) | MISSING → TC-8 |
| 71 | Inheritance | (none) | needs a death fact that an estate's owners can answer | MISSING → TC-8 |
| 72 | Household | A, R, Place | Organization (`family` already listed in §8) + co-residence + shared wallet | PARTIAL → TC-8 |
| 73 | Kinship | R | `parent-of` Relations formed at birth, never dissolved; kin terms derived | PARTIAL → TC-8 |

**Counts (73 rows):** COVERED 40 (of which derived 3, needing only a pack 1), PARTIAL 27, MISSING 6.

The MISSING rows share one root each: TC-4 (reputation, testimony), TC-2 (peer sanction), TC-6 (expressed versus
held stance) and TC-8 (life and death, inheritance). Most PARTIAL rows are one missing *slot* on an existing
concept, not a missing concept.

---

## 3. Gaps and proposed additions

Each addition is a generic concept at level S in `social-framework.md`'s sense. None is a theory hard-coded, none
enters the kernel, and each reaches level C only when two packs repeat it.

**TC-1 Resource (rows 9, 10, 52).** *Needed by* Coleman, Bourdieu, exchange theory, Sugarscape, Ostrom's
common-pool resources. *Proposal:* "A **resource** is any quantity an actor controls that an owner System holds as
a Component and moves only by its own facts. Money, goods, skill and credentials are resources of different owners."
This is vocabulary for what already exists, so that a pack can *declare* its quantities as resources (id, unit,
transferable or not). Two consequences: (1) social capital stays derived (rows 15, 19); (2) **conversion** between
capitals is an Agreement whose two transfers belong to two owners. Conversion needs the existing cross-owner pattern
(one pack states, the other answers by its own fact, `ARC-26`). No generic "capital" component is proposed: a
universal wallet would be a God object.

**TC-2 Informal norms and peer sanctions (rows 43, 44).** *Needed by* Bicchieri, Axelrod's norms game, Coleman's
norms, Ostrom's norms and shared strategies, Elster. *Proposal:* (a) keep the sibling's position that an informal norm
is not world truth: nobody enforces it, and it lives in Ctl policy and memory. (b) Add **acts that cite a prior fact
as their object**: an act's payload may carry an `EventID` the actor perceived (reproach, praise, report, retaliate).
The owner checks only that the actor's Observation contained that fact. This is shape (a) with an object, so a peer
sanction, a meta-sanction and a public complaint become countable facts, and norm emergence is observable from facts
alone. (c) An author may *seed* a norm as a declared **shared statement** in a pack's data (ADICO without Or-else,
disclosed to an audience), which Ctls may read. It grants and forbids nothing.

**TC-3 Commitment (rows 12, 20, 35, 36, 50).** *Needed by* Coleman's trust, Blau's diffuse obligation, principal-
agent theory, contracts, debts, marriage vows, terms of office, Ostrom's "must". It is also required by
`social-framework.md` §8: an agenda derived from obligations needs obligations to be records. *Proposal:* "A
**Commitment** is what an accepted Agreement leaves owed: debtor, creditor, what, by when, owned by the pack that
formed it, ended by *fulfilled*, *breached*, *released* or *expired* facts." Obligations that come from a Position
(a shift, a term) are Commitments whose creditor is the Organization. A diffuse favour is a Commitment with no
term and no enforcer, recorded only if a pack chooses to. Level S now; level C when the third Agreement-forming
pack arrives (Q-SF-3's trigger). This answers G-SF-5 without a "must" deontic in the Interaction List: a must is
a Commitment plus the owner's Or-else on breach.

**TC-4 Assertion and reputation (rows 16, 23, 24, 57).** *Needed by* Granovetter's job information, Burt,
gossip and reputation models, Coleman's information channels, rumour diffusion, status-belief spread. Today only an
LM seat passes information on, through free text, so every information-diffusion mechanism is LM-only and cannot be
replayed without cassettes. *Proposal:* (a) an **Assertion**: an act whose payload is a structured statement in a
pack's vocabulary (about a fact by `EventID`, a Stance, an Entity's attribute, or a Relation), with the listener
audience of speech. The owner records *that it was said*, never that it is *true*: lies and errors are allowed and
traceable, which keeps INV-4. A rule Ctl can now gossip. Text speech may carry an Assertion alongside the line.
(b) **Reputation** is then one of two things: *subjective* (each Person's memory of Assertions and acts) or
*institutional*, a **record** an owner pack keeps about an actor (a rating, a list of breached Commitments, a
licence) with a declared audience. No world-truth "reputation score" exists unless a pack owns one.

**TC-5 Institutional structure slots (rows 39, 47, 49, 51).** *Needed by* Weber's bureaucracy, Ostrom's
information and scope rules, design principle 8 (nesting), DiMaggio & Powell. *Proposal:* an Institution may
declare (1) **relations between its Positions** (supervises, appoints, may veto) as constitutional data; (2)
**nesting**: an Institution scoped within another, whose Measures may only narrow the outer one's bounds; (3)
**disclosure entries conditioned on a Measure** (an owner's disclosure is itself an owner-declared parameter, so
"publish all wages" is a Measure the owner answers); (4) "Measure in force" facts are disclosable to other
Organizations, which makes mimetic isomorphism expressible.

**TC-6 Stance shape (rows 28, 30, 59).** *Needed by* Axelrod's culture model (nominal features), Deffuant
(uncertainty), Friedkin–Johnsen (stubbornness), Downs (multi-dimensional space), identity salience, Kuran's
preference falsification, Goffman. *Proposal:* the Issue declaration declares its Stance **value fields**: one or
more of scalar level, nominal choice, and per-Person parameters such as certainty or susceptibility. A Stance has a
**held** value (owned, private to the Person by default) and, separately, the facts of **expressing** it (shape (a)
with an audience). Others perceive the expressed value, not the held one. A salience is a disposition field on an
identity or an Issue. LM rationale text stays in memory.

**TC-7 Matching is a Collective choice, not a fifth shape (row 56).** *Needed by* Roth, Gale–Shapley, Becker,
labour and marriage markets, school choice. Decentralised matching is already shape (b) with expiry (exploding
offers and unraveling are expressible from expiry and timing). A centralised clearinghouse is shape (c): participants
*submit* (preference lists instead of ballots), a declared **aggregation rule** (deferred acceptance, a top-trading
cycle, plurality, an auction's clearing rule) maps submissions to an outcome. *Proposal:* widen shape (c)'s outcome
from "a Measure in or out of force; a Position filled" to "**a set of Relations formed, Positions filled, Measures
in or out of force, or transfers**", and call the inputs *submissions*. Auctions and price formation fall in the
same family. A fifth shape would duplicate (c)'s lifecycle.

**TC-8 Population change: entry, exit, kinship and households (rows 55, 69–73).** *Needed by* Elder, Sugarscape,
demography, cohort analysis, intergenerational mobility, inheritance, Becker. This is gap A-1 (`overall.md`
§5): `World::create_entity` / `destroy_entity` are host-only. *Proposal at level S, design deferred to the A-1
architecture review:* (1) **entry**: a System may cause a Person to come into the world (birth, immigration)
from declared genesis data, and the fact cites its cause (`parent-of` Relations are formed by the same fact);
(2) **exit**: a Person may *leave* (death, emigration). An exited Person stays in history, keeps its id, and is
never deleted (INV-11; §5.3); whether death and emigration differ is pack vocabulary. (3) Other owners answer an
exit with their own facts: an estate's goods and money move by `inventory` and `economy` (inheritance), Relations
are dissolved by their owners, Positions are vacated. (4) A **household** is an Organization (§8 already lists
family) with a co-residence Place and optionally a shared wallet; it forms and dissolves like any membership.
(5) Kinship Relations are formed at entry or by Agreement (adoption, marriage) and kin terms (cousin) are derived.

**TC-9 Situation structure (rows 22, 27, 31).** *Needed by* Goffman frames, ACT's situated identities,
expectation states, interviews, dates, trials, classes. *Proposal:* a joint Process declares **participant parts**
(labelled like Relation ends: interviewer / candidate; host / guest), and its **type is disclosed** to
participants as the shared frame. "What kind of situation this is" is then a fact all participants perceive alike.
A frame that a participant privately holds differently is memory. Turn order and speaking rights inside the Process
are the owner's policy, which is where a power-and-prestige order can be expressed.

**TC-10 Deterministic Controller state for non-LM Controllers (rows 7, 61).** *Needed by* almost every classic
ABM: reinforcement learning, tit-for-tat, imitation of the best neighbour, Axelrod's evolutionary norms game,
Bicchieri's expectation updating. `rule` and `motivated` are stateless by policy today. *Proposal:* the memory
home (`ARC-59/87`) is available to **every** Controller kind, not only LM seats. A deterministic Controller's state
must be a pure function of its seeded Observations, so replay rebuilds it without a store (it is subjective,
INV-4/INV-6). Alternatively, the slow part can be world truth through a development pack (`person-model.md` P-3).
Both should be allowed: learning is subjective; changed dispositions are truth.

**Examined and not proposed.** Culture as an entity (it is the distribution of dispositions and Stances, derived);
field as a new primitive (TC-1 + Institution suffices); a "group" primitive beside Organization (a formal group is
an Organization, an informal one is derived from Relations); a norm registry as world truth (contradicts INV-6 and
the sibling's §5.1); kernel vocabulary for any of the above (INV-12).

---

## 4. What LLM agents change

**Classic assumptions that become unnecessary.**

| Classic simplification | Why it was needed | What an LM seat allows | Framework element |
| --- | --- | --- | --- |
| Fixed decision rule per agent type | rules had to be written by hand | context-dependent choice among typed affordances | Ctl swap (INV-1); same Observation |
| Scalar opinion | update maths needed a number | reasons, arguments, framing in text | Stance for mechanisms, memory for rationale (TC-6) |
| No language | no way to generate or read speech | persuasion, gossip, deliberation, negotiation | `conversation`; Assertion (TC-4) keeps it structured |
| No memory or a tiny state | state space explosion | episodic memory, reflection, self-narrative | memory home L0–L3, forgotten set |
| Homogeneous agents | parameters had to be sampled from few dimensions | rich personas (Park 2024's interviews) | attributes sampler + `persona` |
| No situation semantics | frames were not computable | an agent reads "this is an interview" | TC-9 frame disclosure |

**New problems.**

| Problem | Evidence | Framework element that addresses it |
| --- | --- | --- |
| Drift and inconsistency look like change | `person-model.md` §2 (arXiv 2402.10962) | versioned persona facts (`persona-revised`, `trait-changed {because}`); drift report (Q-PM-7) |
| Homogenization, modal answers, flattened groups | Wang et al. 2402.01908; silicon-sample critiques *(secondary)*; Yang et al. 2402.01766 | mixed populations of Ctl kinds per arm; attribute sampling gives variance that does not depend on the model; export per-seat variance |
| Consensus bias | Chuang et al. 2311.09618 | opinion change only through owner-validated update functions or bounded intents; LM-only and rule-only arms can be compared |
| Prompt and analytic sensitivity | Larooij & Törnberg 2504.03274 *(secondary)*; silicon-sample critiques *(secondary)* | prompts are versioned pack data and part of the manifest; an arm may vary only the prompt |
| Persona leakage into the outcome (Argyle's critics) | *(secondary)* | the experimenter declares which attributes a seat's prompt facet sees (`decision` vs `prompt` facets, `ARC-120`) |
| Cost | model calls per agent per tick | per-day call bound (`ARC-87`); mix LM seats with rule seats |
| Reproducibility | model nondeterminism | recorded cognition (`ARC-58` cassettes); replay reads facts and needs no model; seeds for everything else |
| Model invents consequences (Game Master style) | Concordia design | INV-6/INV-10: only Systems decide outcomes |
| Validity of mechanism | Larooij & Törnberg *(secondary)* | out of scope (S-3), but every model-free arm of the same world is a baseline the researcher can run |

The operator's claim, restated precisely: LM seats let the *micro* layer carry language, memory and situational
meaning, which classic models had to drop. The *macro* layer (institutions, relations, resources, change rules)
must still be typed world truth, because that is what is reproduced, swapped and observed. Memory is the hinge:
it is where an LM seat's interpretation lives, and it never leaks into truth except through an intent.

---

## 5. ODD and MAIA cross-check

**ODD (Grimm et al. 2020).** Does a World Pack plus the framework state every element?

| ODD element | Where in MineWorld | State |
| --- | --- | --- |
| 1 Purpose and patterns | an experiment manifest (`overall.md` RU-2) | not part of a World Pack; the manifest must carry it |
| 2 Entities, state variables, scales | World Pack entities; pack Components; WorldTime, Place grid | yes; scales are implicit in packs, should be exported |
| 3 Process overview and scheduling | Systems, Processes, consult cadence | yes, but the per-tick order across Systems needs an exportable description |
| 4 Design concepts: basic principles, emergence, adaptation, objectives, learning, prediction, sensing, interaction, stochasticity, collectives, observation | Ctl policy (adaptation, objectives, prediction), Observation (sensing), shapes (interaction), seeds (stochasticity), Organizations (collectives), export (observation) | learning needs TC-10; basic principles and emergence are prose the researcher writes |
| 5 Initialization | genesis facts, attribute sampler, seed | yes |
| 6 Input data | happenings, weather, calendars as data | yes |
| 7 Submodels | update functions, Ctl policies, owners' rules | yes; each catalog entry needs a citable description |

*Finding:* every ODD element has a home. Elements 1, 3 and 4 need an **ODD export**: a generated document from
the manifest, the installed packs and the catalog entries, so that a MineWorld experiment is described in ODD form
without hand-writing it. This belongs to `overall.md`'s observation guarantee (RU-3), not to the framework.

**MAIA (Ghorbani et al. 2013).** MAIA is the closest prior art: an ABM meta-model built on IAD.

| MAIA structure | Concepts | MineWorld |
| --- | --- | --- |
| Collective | agent (properties, values, belongings, information, decision criteria) | Person, Organization; inner state; resources (TC-1); memory; Ctl |
| Constitutional | role (entry condition, objective, capability, dependency), institution as rule / norm / shared strategy in ADICO | Position + selector rules; Institution; norms and shared strategies (TC-2c); role dependency = Position relations (TC-5) |
| Physical | physical components with affordances, composition, connection | Place, Item, furnishings, doorways, affordances |
| Operational | action arena, action situation, entity action with pre/post-condition, plan (atomic, sequence, alternative, loop), role enactment | world; Place + Process + affordances; intent with SpatialRequirement and owner checks; plans are Ctl-side (BDI); role enactment = acting from a held Position |
| Evaluative | outcome variables, validation variables, constraints, scope relations | export of facts (RU-3); no declared outcome variables yet |

*Finding:* MineWorld plus TC-2, TC-5 covers MAIA's first four structures. MAIA's **evaluative structure** is a real
gap of the research-use plan: an experiment should *declare* its outcome variables as queries over facts, so that
they are reproducible and comparable across arms. Recommend adding this to `overall.md` RU-3, not to the framework.

---

## 6. Expressiveness test list (later "can it express X" worlds)

Each is a tiny world plus at most one new pack. Passing means: the world runs headless with rule Ctls, replays
byte for byte, and its outcome is computed from exported facts alone. None is a demo plan.

| # | Phenomenon | Exercises | Gaps it depends on |
| --- | --- | --- | --- |
| X-1 | Schelling segregation: residents move house when too few neighbours share a perceivable attribute | residence Relation, homophily, movement | none |
| X-2 | Granovetter riot threshold: a protest (joint Process) grows by thresholds over perceived participants | update functions, perceived counts, assurance | none |
| X-3 | Axelrod's norms game: defect, observe, punish defectors, punish non-punishers | peer sanction citing a fact, Ctl state | TC-2, TC-10 |
| X-4 | Bounded-confidence opinion dynamics with expressed versus held Stances | Stance fields, expression acts | TC-6 |
| X-5 | Commons governance: harvesters vote a quota (Measure), monitor, sanction gradually | Institution, Measure, (c), monitoring | gov-a; TC-3 |
| X-6 | Job search through contacts versus a posted board, then a stable-matching clearinghouse arm | Assertion, notices, (b) with expiry, (c) with matching aggregation | TC-4, TC-7 |
| X-7 | Reputation and trust: lend, repay or default; gossip spreads; lenders stop lending to defaulters | Commitment, Assertion, records | TC-3, TC-4 |
| X-8 | Sugarscape-lite with birth, death and inheritance across two generations | entry, exit, kinship, estate transfer | TC-8 (A-1) |

Each also has an LM arm, which tests the §4 claims (variance, drift) against the rule arm of the same world.

---

## 7. Open questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-TC-1 | Adopt TC-1…TC-10 as level-S additions to `social-framework.md` (specification only, no code)? | **Yes for TC-2, TC-3, TC-4, TC-6, TC-7, TC-9, TC-10; yes as vocabulary only for TC-1 and TC-5; TC-8 waits for the A-1 review.** |
| Q-TC-2 | Matching: widen shape (c) (TC-7) rather than add a fifth shape? | **Widen (c).** One lifecycle, several aggregation rules (vote, deferred acceptance, clearing). |
| Q-TC-3 | Commitment as the single home of obligations, contracts, debts and terms (TC-3), replacing a "must" deontic (G-SF-5, Q-SF-8)? | **Yes.** It makes "agenda = needs + obligations" (§8 of the sibling) concrete without a deontic engine. |
| Q-TC-4 | Structured Assertions, so that rule Controllers can pass information and gossip (TC-4)? | **Yes, at level S now; code with the first pack that needs it (likely X-6 or X-7).** Without it, every diffusion study is LM-only and needs cassettes to replay. |
| Q-TC-5 | Informal norms stay out of world truth; only peer acts citing facts and optional seeded shared statements are added (TC-2)? | **Yes.** Matches INV-6 and the sibling's §5.1, and still makes norm emergence observable. |
| Q-TC-6 | Memory home for every Controller kind, with deterministic Ctl state rebuilt on replay (TC-10)? | **Yes.** Without it most classic ABMs (learning, tit-for-tat) cannot be hosted by rule Controllers. |
| Q-TC-7 | Prioritise the A-1 architecture review (entry and exit), since birth, death, migration, cohorts, inheritance and kinship all depend on it? | **Yes, after gov-a.** It is the only MISSING family that needs a kernel effect. |
| Q-TC-8 | Add an ODD export and declared outcome variables (MAIA's evaluative structure) to `overall.md` RU-3? | **Yes.** It is the cheapest way to make every MineWorld experiment describable in the field's standard form. |
