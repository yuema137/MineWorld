# Superstructure: one social ontology over computational social science, sociology and economics

**Lifecycle:** `DRAFT — FOR OPERATOR DECISION`, revision r2 (2026-12-06), which applies `sociology.md` r2 (source
verification). r2 drops `esteem` and `trust` as reserved tie dimensions. Status and prestige are now derived from
behaviour and shared valuations. Rows that rest on unverified Scott and Crawford–Ostrom statements are marked †. Revision r3
(2026-12-06) applies `economics-institutions.md` r2 (its §E.0 status table):
- the author's level is "author, outside Ostrom's levels", not "metaconstitutional";
- Organization entry and exit is re-scoped (now written "Actor entry" and "Actor exit");
- ownership of an Organization is a claim;
- the first concrete case of a default is #728.

Revision r4 (2026-12-06) applies the red-team review `_reviews/731-20261206.md` (F1 to F13, and the nit).
§0 is reduced to eight questions and one bundle.

This document authorizes no code. It edits no specification except
one dated note on `ARC-379` that records the known defect #727. Its §6 is a **proposal** to amend
`docs/CORE_CONCEPTS.md` and `social-framework.md`; nothing in §6 is applied.

**Effort:** `research-use`.

**Parents:**
- [`social-framework.md`](social-framework.md) (AGREED, specification level);
- `docs/CORE_CONCEPTS.md` §§1, 3.2–3.3, 4.6, 9.1–9.3, 11.1, 12.2, 14.1 (`ARC-379`, merged in #684).

**Operator direction (2026-12-06, translated):** "We should draw on existing computational social science,
sociology and economics frameworks and build a superstructure on top of them that covers them all", and "since we
are doing it, do it comprehensively and thoroughly."

**Inputs.** Three research documents of 2026-12-06 in `/Users/yuema137/mineworld-worktrees/_evidence/superstructure/`.
Their citations were still being verified when this draft was written.

| Short name | File | Scope | Gap IDs it uses |
| --- | --- | --- | --- |
| CSS | `css-abm.md` | ODD, ODD+D, MAIA, MoHuB, generative social science, DBO; agent architectures (BDI, normative agents, PECS, Consumat, cognitive architectures, RL, Generative Agents, Concordia, other LLM simulators); platform ontologies; 16 canonical models | GAP-n |
| SOC | `sociology.md` | eight theory families: micro–macro, structure–agency, interaction order, networks–exchange, norms–roles–institutions–stratification, groups–identity–collective behaviour, the person, culture | SG-n |
| ECON | `economics-institutions.md` | game theory, mechanism and market design, micro and information economics, behavioural economics, institutional analysis (North, IAD, rule types, ADICO/IG 2.0, design principles, property rights), political economy, agent-based economics, money and credit | G-n |

**Audit base:** `origin/main @ a7559b9d7`. Branch `docs/plan-superstructure`.
**Related:** defect #727 (Office held through a Relation); research tooling designs #726 (export, overrides, run
manifest, experiment runner).

---

## 0. Operator questions

Eight questions and one bundle, after the red-team review `_reviews/731-20261206.md` §4. Each states the
recommendation and its cost. Every other decision is recorded as a recommendation in the register below; it is
decided by the bundle (Q-9) or follows from Q-1 to Q-8.

| # | Question | Recommendation and cost |
| --- | --- | --- |
| **Q-1** (SD-1) | Is **Resources and claims** one new in-world axis? | **Yes, one axis.** A Resource's holder and its location are separate facts; claims are readings of axis-3 Commitments, not new objects. *Cost:* vocabulary only; code arrives with the commons and credit demonstrations. |
| **Q-2** (SD-4) | How is an Office held (#727)? | **As state of the holder, owned by exactly one System per Office**, in a shape every System's rule check can read; an Actor (a Person or an Organization) may hold an Office. *Cost:* a cross-System SDK contract (class P) plus an amendment of CC§9.3 item 1; no kernel change. |
| **Q-3** (SD-7) | Make norms named world objects that enforce nothing? | **Yes. Rename CC§9.3's "shared statement" to Norm** (a rename of a defined term). A Person may proclaim a Norm by an Assertion. A violable rule is `permit` + detection + consequence. *Cost:* a CORE_CONCEPTS edit; code with the public-goods demonstration. |
| **Q-4** (SD-8) | Ostrom's level names | **The author's level is named "author" and sits outside Ostrom's levels; "constitutional" names the new in-world level.** This flips a word in frozen texts. *Cost:* one documentation PR editing CC§9.3, `social-framework.md` §6.3, `person-model.md` (two places) and a dated note on the frozen GOV-a design (§3.5 lists every line). |
| **Q-5** (SD-16) | Widen the kernel review of Actor entry and Actor exit to every Actor, including Organizations founded and dissolved? | **Yes, after GOV-a.** The kernel gains only generic creation and removal. *Cost:* an architecture review (class K). |
| **Q-6** (SD-17) | Allow System-driven Persons (no Controller consult)? | **Yes, for inner state only.** Every act is still an intent judged by the rules in force, so game and research rules never fork. *Cost:* a sentence in CC§14 and a manifest field. |
| **Q-7** (SD-19) | Keep observation and experiment out of the world ontology? | **Yes.** But define the **activation schedule** in CC§17 as a declared property of the run with semantics, recorded in the manifest and identical on headless, 2D and 3D hosts, because it changes facts. *Cost:* a CC§17 addition; the manifest field is in #726. |
| **Q-8** (SD-21) | The deliberate exclusions (§5) | **Yes.** *Cost:* none. |
| **Q-9** (bundle) | Adopt §6.1's vocabulary as **specification only**, each term implemented at its named first milestone? | **Yes.** Covers SD-2, 3, 5, 6, 9, 10, 11, 12, 13, 14, 15, 18 and 20, with review fixes F1, F5, F9, F13 applied. *Cost:* one CORE_CONCEPTS documentation PR; items marked P in the register need their own ARC when first implemented. |

**Guarantee for every question (F10).** A World that enables none of the packs these concepts would bring is
byte-identical to today: the same facts, snapshots and goldens (AC-8 unchanged). Fixing #728's arrears is the one
proposal that would change today's game facts (Market Town's `wage-unpaid`); it is a separate decision, not part
of Q-9.

### 0.1 Decision register

Classes:
- **V**: specification vocabulary, cheap and reversible;
- **P**: a public contract change, needing its own ARC and a PR design when first implemented;
- **K**: kernel, needing an architecture review;
- **T**: research tooling, outside world truth (#726).

| # | Class | Recommendation (r4) | Asked as |
| --- | --- | --- | --- |
| SD-1 | V | One new axis, Resources and claims (§3.4). | Q-1 |
| SD-2 | V | Resource widened: a quantity with one owning System, an optional **holder** (an Actor) and an optional **location** (a Place, an Item, or World scope). A commons stock has a location and no holder. | Q-9 |
| SD-3 | V | **claim** and **liability** are the two readings of a Commitment of a transfer, not new objects. **Arrears**: the open claim after a breach that is not final. **Default**: a final breach (CC§9.2's "ended in default"). **Share**: a Resource held by an Actor that carries entitlements to an Organization's distributions, residual assets and votes (equity); it is not a Commitment reading. **Entitlement**; **issuer** (§3.4). | Q-9 |
| SD-4 | **P** | Office held as state of the holder; one owning System per Office; other procedures emit Events its owner answers (INV-7); holders may be Persons or Organizations. Emergent informal roles are **A** (Controller-side). Reclassified from V to P because rule selectors (SD-20) read holdings in every System. | Q-2 |
| SD-5 | V | No new reserved tie dimension; dependence and power derived; status derived from behaviour and valuations (r2). | Q-9 |
| SD-6 | V | **prerogative**: an Office's ability to change others' normative situation. | Q-9 |
| SD-7 | V | Three layers; **Norm** renames "shared statement"; **sanction**, **detection**; valuation Issues whose subjects include Norms, Institutions and Provisions; monitoring and graduated consequence (§3.5). | Q-3 |
| SD-8 | V | Author outside the levels; in-world constitutional level; every affected text listed (§3.5). | Q-4 |
| SD-9 | V | Parametric Provision. | Q-9 |
| SD-10 | V | Commitment widened: plural parties, four sources, conditional, assignable. | Q-9 |
| SD-11 | V | Four shapes with declared properties. | Q-9 |
| SD-12 | V / **P** | Act sub-kinds: Assertion (widened subjects, grounds, the speaker's own emotion), sanction, pledge. **No "expression" term** (F1). Information artefact: V when named in its owner's own action payload; P when another pack must name it. | Q-9 |
| SD-13 | V | Emotion (event-caused, optional target); social category; identification; higher-order beliefs; Organization inner state. | Q-9 |
| SD-14 | V / **P** | Disclosure and published statistic: V. Public announcement: P, because each perceiver's Observation must carry the audience, which no Event envelope discloses today. | Q-9 |
| SD-15 | V | Coleman reading; influence channel declared per World. | Q-9 |
| SD-16 | K | Actor entry and Actor exit for every Actor. | Q-5 |
| SD-17 | V | System-driven Person, inner state only (§3.8). | Q-6 |
| SD-18 | V / **P** | Neighbourhood as an audience: V (`Visibility::Entities` exists). As a perception scope: P. | Q-9 |
| SD-19 | V + T | Activation schedule: a CC§17 run property (V). Observation and experiment: tooling (T). | Q-7 |
| SD-20 | P | Relational selectors. | Q-9 |
| SD-21 | V | Exclusions (§5). | Q-8 |

---

## 1. Method

**Verdicts** (as in the inputs):

| Code | Meaning |
| --- | --- |
| **C** | covered: a named home in CORE_CONCEPTS |
| **CC** | covered by composition: two or more named concepts express it; the composition is stated |
| **A** | expressible but awkward: only by stretching a defined term or by leaving it to Controller policy, with no shared world object an analyst can set or measure |
| **N** | not expressible |

**Columns.** "Today" is the verdict against main (`ARC-379`). "Proposed" is the verdict if §0's recommendations are
adopted.

**Corrections.** Where this synthesis disagrees with an input, the row says *corrected* and gives the reason.

**Unverified sources.** A dagger † marks a row whose source claim rests on an abstract, a secondary source or memory
in its input, and was not yet verified at drafting. CSS marks ODD+D, MoHuB, Consumat II and PECS this way; SOC and
ECON mark their own "known text" or secondary rows.

**No decision rests only on a † row.** Every SD in §0.1 is supported by at least one verified source row or by
MineWorld's own invariants.

**Strictness rule** (from SOC, adopted). "A System could compute that" is not coverage. Controller memory is
coverage only for a concept that is, by its theory's own definition, a private mental state.

---

## 2. Unified crosswalk

The three inputs' rows are merged and de-duplicated: one table per source framework family, and one row per
primitive that a family treats as fundamental. Rows the inputs agree on are stated once.

### 2.1 Model-description standards and meta-models (CSS §A.1)

| Framework | Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- | --- |
| ODD | entities, state variables, scales | Entity types; Components; WorldTime; Places | C | C | — |
| ODD | process overview and scheduling | Systems, Processes, update functions; **activation order is host pacing** | A | CC | SD-19: activation schedule as a run property, recorded |
| ODD | sensing | Observation (INV-13) | C | C | stronger than the source |
| ODD | adaptation, objectives, learning, prediction | Controller policy; deterministic Controller state (CC§4.6 rule 3) | C | C | analysis view via Controller trace (SD-19) |
| ODD | collectives | Organization; emergent groups unnamed | A | CC | Organization formed by a System rule (SD-16); derived collectives on the analyst side |
| ODD | observation | none in CC | A | CC | SD-19, as tooling |
| ODD | stochasticity, initialization, input data, submodels | seeds; genesis; World Pack data; Systems | C | C | input series stay World Pack data |
| ODD+D † | decision model, temporal aspects, uncertainty | Controller kinds | C | C | — |
| ODD+D † | observation of internal decision variables | not exported | N | CC | Controller trace (SD-19, P later) |
| MAIA | collective structure (agents, roles, attributes) | Actor, Office, attributes | C | C | roles = social positions (SD-4) |
| MAIA | constitutional structure (roles, norms, dependencies, objectives) | Office, rules-in-use; Norms unnamed | A | CC | SD-7 Norm; dependence derived (SD-5). Role objectives stay Controller-side (corrected: CSS called this a gap; it is a deliberate boundary) |
| MAIA | violable norms with detection | `forbid` makes violation impossible | A | C | SD-7: permit + detection + consequence |
| MAIA | physical structure (open or fenced resources, composition) | Places, Items; a located stock with no holder has no home | N | C | SD-2, SD-3 entitlement; composition of Items stays pack-level |
| MAIA | operational structure (action situations, plans, order) | Places + Processes + affordances; plans Controller-side | CC | CC | plan order is the activation schedule, a CC§17 run property (SD-19, V) |
| MAIA | evaluative structure | none | N | CC | SD-19 outcome variables |
| MoHuB † | goals and needs, knowledge, assets, options, perception, selection | needs catalog, memory, Resource, affordances, Observation, Controller | C | C | — |
| MoHuB † | biophysical environment and its dynamics | no unowned stock | N | C | SD-2 plus a lazily evolving value |
| Generative social science | heterogeneous, autonomous, locally interacting, bounded agents in explicit space | Persons, Controllers, Places, perception | C | C | — |
| Generative social science | generative sufficiency test | experiment runner (#726) | CC | CC | tooling |
| Generative social science | system dynamics (ODE stocks and flows) | integer lazy values | N | N | out on purpose (§5); hybrids with integer stocks are CC after SD-2 |
| Generative social science | microsimulation (transitions per individual) | no entry or exit | N | C | SD-16 |
| Analytical sociology | DBO; Coleman's boat; interdependent beliefs | needs and dispositions; memory; affordances; §3.8 | C | C | SD-15 makes the reading explicit |

### 2.2 Agent architectures and LLM simulators (CSS §A.2)

| Framework | Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- | --- |
| BDI | beliefs, desires, intentions | memory; needs and dispositions; memory M5 intentions | C | C | intentions are subjective; Commitments are world truth |
| Normative agents (BOID, EMIL) | obligations, norm salience, norm recognition | Commitment; Norm unnamed; salience Controller-side | A | CC | SD-7 Norm; SD-10 imposed Commitments; salience exported by Controller trace |
| PECS † | physical, emotional, cognitive, social state | needs; mood only; memory; Relations | A | C | SD-13 emotion |
| Consumat † | needs satisfaction, uncertainty, repetition, imitation, deliberation, social comparison | needs catalog; Controller policy | CC | CC | satisfaction and uncertainty exported by Controller trace |
| Cognitive architectures (CLARION, ACT-R, Soar) | modules inside the agent | Controller internals | CC | CC | out of world truth by design |
| RL agents | reward, value, policy, learning | Controller state; reward is the Controller's valuation of facts | CC | CC | payoff valuation stays Controller-side (§5) |
| Generative Agents | memory stream, reflection, planning | memory M0–M5 (#680) | C | C | — |
| Concordia | Game Master resolves actions; components; simultaneous engines | Systems resolve; Controllers propose; sealed rounds | CC | C | a model referee is declined (`DEP-46`); simultaneous engine = sealed batch Collective choice (SD-11) |
| Concordia, AgentSociety | questionnaires and interviews to agents | none | N | CC | probe (SD-19) |
| OASIS, S³ and similar | posts, comments, likes, recommender systems | notices; no generic object | A | C | information artefact (SD-12); a recommender is a System that decides an audience |

### 2.3 Platform ontologies (CSS §A.3)

| Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- |
| agents, breeds and species | Persons with Controllers; tags | C | C | non-human agents out (§5) |
| patches, value layers, property layers, globals | none: Resource is Actor-held | N | C | SD-2: Resources located at Places or at World scope |
| links, networks | Relations | C | C | — |
| neighbours, in-radius | each System recomputes | A | C | SD-18 neighbourhood |
| hatch and die; birth and death | none | N | C after K | SD-16 |
| schedule (ask, random order, synchronous) | host lattice | A | CC | SD-19 plus SD-11 |
| BehaviorSpace and data collectors | #726 | CC | CC | tooling |

### 2.4 Sociology (SOC §§A.1–A.8)

| Family | Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- | --- |
| Micro–macro | macro condition; situational, action-formation and transformational mechanisms | Components, Institutions, Relation graph; Observation; Controller; reductions and aggregation | CC | C | SD-15 |
| Micro–macro | corporate actor | Organization | C | C | — |
| Micro–macro | Weber's action types; bounded rationality | Controller policy over needs, values, mood and habits | CC | CC | — |
| Micro–macro | Elster's norm and emotion mechanisms † | no Norm; no event-caused emotion | A / N | C | SD-7, SD-13. Elster is cited from memory in SOC r2 |
| Micro–macro | relative deprivation, reference group | perceivable attributes | A | CC | social category (SD-13) |
| Structure–agency | allocative and authoritative resources | Resource; Office prerogative | CC | C | SD-2, SD-6 |
| Structure–agency | rules: normative and interpretive schemes | regulative only | A / N | CC | SD-7 layers; Scott's three-pillar reading rests on snippets † |
| Structure–agency | duality of structure; morphogenesis | Institutions constrain, Collective choices change them | A | CC | SD-8 in-world constitutional level; SD-16 founding |
| Structure–agency | field, habitus, capitals, conversion | Institution + Resource at stake; dispositions; Resource; Agreement | CC | C | symbolic capital = recognition derived from behaviour and valuations (SD-5, SD-7) |
| Structure–agency | doxa, symbolic violence | none | N | A | partly a valuation Issue (SD-7); doxa as unquestioned belief stays Controller-side. *Corrected:* SOC's N is right today; the proposal reaches A only |
| Interaction order | co-presence, encounter, regions | Places, joint Process, SpatialRequirement | C | C | — |
| Interaction order | performance; expressed self | Stance held vs expressed | CC | C | an Assertion of a Stance, which may differ from the held one (CC§4.6); no new term (F1) |
| Interaction order | face, deference, demeanour † | no named Act | N / A | CC | deference is an Act (an Assertion or a pack's deference Act) whose recipients and frequency are observable; a pack may keep a deference value, but none is reserved (SD-5, r2). *Corrected:* r1 claimed C via a stored esteem; Goffman is cited from memory |
| Interaction order | frame, definition of the situation, keying | situation type; contests unnamed | A | CC | Assertion about a situation type (SD-12) |
| Interaction order | emotional energy, ritual symbols | none | N | CC | emotional energy = a declared need (needs catalog); a symbol = an Item or information artefact that a valuation Issue concerns |
| Interaction order | status beliefs; ACT's EPA meanings of culturally shared labels (identities, behaviours, emotions, settings); power-and-prestige order | none | N | A | *Lowered in r4 (F11).* Valuation Issues over labels (SD-7) hold each Person's EPA sentiments as Stances. ACT also needs a **shared cultural dictionary** and **deflection** minimisation. The dictionary can be author-seeded pack data; deflection is Controller policy. Derived status from behaviour covers the power-and-prestige order. *Corrected (SOC r2):* EPA attaches to labels, not ties; ACT's mood matches our affect |
| Networks–exchange | ties, strength, bridges, holes, closure, homophily, balance, foci | Relations, dimensions, Places | C / CC | C | status homophily uses derived status |
| Networks–exchange | negotiated, reciprocal and generalized exchange | Agreement; Acts | C / CC | C | — |
| Networks–exchange | diffuse obligation (Blau) | memory only | A | CC | a pledge without a term (SD-10), recorded only if a pack chooses |
| Networks–exchange | power-dependence, balancing operations (Emerson 1962, verified) | unnamed | A | C | SD-5. Dependence includes motivational investment (needs, dispositions) as well as Resources and alternatives |
| Networks–exchange | institutional or system trust | Relation to a non-Entity impossible | A | CC | trust as a Stance on an Issue about the Institution (SD-7 valuation); SOC's SG-3 non-Entity ends declined (§3.3) |
| Norms–roles | formal, relational and situational positions | Office, Relation end, participant label | C | C | family name *social position* (SD-4) |
| Norms–roles | role set, role conflict | derivable; unnamed | A | CC | role conflict = overlapping Commitments of one Person |
| Norms–roles | Bicchieri norm; empirical and normative expectations | none; memory | A | CC | Norm (SD-7); expectations as higher-order beliefs (SD-13; #680 M2) |
| Norms–roles | informal sanction; metanorm | acts citing facts, unnamed | CC | C | SD-12 sanction |
| Norms–roles | C&O rule, norm, strategy † | rule = ADICO with owner code as Or-else; norm = "shared statement" | C / A | C | SD-7. That a norm lacks the Or-else clause rests on secondary sources, and one review disagrees †. The Norm definition (§6.1) stands on its own: a statement that enforces nothing |
| Norms–roles | collective acceptance as constitutive (Searle) | none | N | A | *Lowered in r4 (F11).* A continuous Collective choice over standing Stances (SOC SG-4.2) can keep a pre-declared Provision in force by acceptance, but it cannot constitute a new status function, consistent with the constitutive-statement row (§2.7). Partial expression: its outcome is a Provision in force |
| Norms–roles | joint commitment; we-mode | bilateral only | A | C | plural parties (SD-10) |
| Norms–roles | institutionalization (Berger & Luckmann) | none | N | A | formalizing a Norm into a Provision needs the Provision pre-declared by the author. *Corrected:* SOC hoped for more; open-ended invention stays out (§5) |
| Norms–roles | bureaucracy; formal vs informal organization | Office and Institution data; derived | C | C | — |
| Norms–roles | class, status, party; prestige | Resource distribution; no status concept; Organizations | CC / N | CC | status derived (SD-5); valuations (SD-7) |
| Groups–identity | social category, identification, salience, prototype | perceivable attributes only | A / N | C | SD-13 |
| Groups–identity | collective action, free riding, thresholds, critical mass | Acts, Collective choice, update functions | CC | C | public announcement (SD-14) for visible participation |
| Groups–identity | social movement organizations | cannot be founded mid-run | A | C after K | SD-16 |
| Groups–identity | repertoires of contention | the Interaction List | C | C | — |
| Groups–identity | public compliance vs private acceptance | held vs expressed Stance | C | C | — |
| Groups–identity | legitimacy, procedural justice | Stance on an Issue about the Institution | A | CC | valuation Issues |
| The person | self, identity standards, life course, socialization | self-narrative; dispositions; update functions; no entry | A | CC / C after K | SD-13, SD-16 |
| The person | event-caused emotion (ACT, verified: self-referential); object-directed emotion (appraisal, Kemper †); felt vs displayed (Hochschild †) | none | N | C | SD-13, SD-12 |
| Culture | schemas, cultural emergent properties, toolkits | none as world objects | N / A | A | Norms and valuations cover the declarative part; schemas as cognition stay Controller-side (§5) |

### 2.5 Game theory, mechanism design, social choice (ECON §§A.1–A.2)

| Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- |
| players, actions, strategies | Actors, affordances, Controller policy | C | C | — |
| information sets, imperfect information | Observation | C | C | stronger than the source |
| common knowledge of the game | rules never reach clients | N | C | SD-14 disclosure of rules and payoffs; public announcement |
| payoffs | owners' consequence Events moving Resources; valuation by the Controller | CC | CC | utility stays Controller-side (§5) |
| simultaneous-move and repeated games | sealed Collective choice; Controller state | CC | C | SD-11 per-participant outcomes |
| coalitions, cooperative games | unanimity Collective choice only | A | C | multi-party Agreement (SD-11) |
| evolutionary games | Controller rebinding; no births | A | C after K | SD-16 |
| mechanism (message space, outcome function; Hurwicz 1960) | Collective choice | C | C | SD-11 timing, visibility, revisability |
| auctions (sealed, English, Dutch, double), call markets | posted price exists; others unnamed | A | C | standing proposals; continuous Collective choice (SD-11). Strengthened in ECON r2: the AI Economist trades through a continuous double auction |
| matching, clearinghouses | Collective choice (Q-6) | C | C | — |
| voting rules, agenda setting, value voting | binary switch only (GOV-a) | A | C | parametric Provision (SD-9) |
| contracts, incentive pay, insurance | no conditional Commitment | N | C | SD-10 |

### 2.6 Micro, information and behavioural economics (ECON §§A.3–A.4)

| Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- |
| endowments, budgets, prices | wallets, holdings, asks | C | C | — |
| production functions, capital goods, depreciation | `items-produced` from nothing | A | CC | **recipe** stays pack vocabulary (§5). *Corrected:* ECON asks for a defined term; one producing pack is not yet two |
| public goods, externalities, club goods | Acts; no unowned stock; no selector by membership | A | C | SD-2, SD-20 |
| hidden information, signalling, screening | private attributes, Assertions | C | C | — |
| hidden action, principal–agent | INV-13; conditional Commitment missing | A | C | SD-10 |
| search frictions | movement and Places | C | C | — |
| reference dependence, loss aversion, present bias, social preferences, learning (EWA) | Controller policy | CC | CC | forgone payoffs need disclosure (SD-14) |
| experiment instructions | prose only | N | C | rule disclosure (SD-14) |

### 2.7 Institutional analysis (ECON §A.5)

| Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- |
| North: institutions vs organizations; formal and informal | Institution vs Organization; Norm | CC | C | SD-7 |
| IAD action situation: participants, positions, actions, outcomes, control, information, costs and benefits | Actors, social positions, affordances, owners' Events, aggregation, disclosure, Resource transfers | C / CC | C | — |
| Position rule (create positions; seven rule types per Ostrom 2010 p. 652 and Fig. 4) | author-declared Offices | C (author) / N (in-world) | C / A | in-world creation of new Offices stays A (SD-4 option 1 boundary) |
| Boundary rule (eligibility, entry, exit, succession) | tags; procedures | A | C | SD-20 relational selectors; vacancy and succession via procedures |
| Choice rule | permit/forbid; Commitment | A | C | SD-20 |
| Aggregation rule | Collective choice | C | C | — |
| Information rule | disclosures, visibility | CC | C | SD-14 |
| Payoff rule | owners' consequences | A | CC | stays code by design. The Institution lists which owner parameters it governs. *Corrected:* ECON's "no declarative payoff rule" is a deliberate boundary (Provisions grant nothing an owner did not declare) |
| Scope rule (limits on outcomes, quotas) | owners' bounds; no stock | A | C | SD-2 plus owner checks |
| Levels: operational, collective-choice, constitutional, metaconstitutional | constitutional mis-mapped to the author | A / N | C | SD-8 (r3): the author is outside the levels; metaconstitutional (cultural constraint) is the normative and cultural-cognitive layers, not the author |
| ADICO Attribute, Deontic, aIm, Condition, Or-else; IG 2.0 object, and Context (activation conditions, execution constraints), with Or-else as a link to another statement (IG 2.0 Codebook; ECON r2) | selectors (tags), permit/forbid, action, place/region/`while:`, owner code; roles; parameters | A / C | C | SD-20 selectors; SD-7 detection; temporal and state conditions stay owner code |
| constitutive statement ("X counts as Y in C") | Office holding, entity classes, Provision in force | A | A | no general constitutive form; status functions stay owner code (§5) |
| design principles 1–8 | — | 1, 6, 7: A / N | 1, 6: C; 7: C after K | 1 by SD-2 and SD-20; 6 (adjudication) by a **dispute**, a Collective choice with judge Offices whose outcome is the owner's breach Event (SD-11); 7 by SD-16 |
| property rights bundle; Hohfeld positions | `owns` only; Commitment; permit | N / A | C | SD-3 entitlement; SD-6 prerogative |
| Williamson governance structures; Simon's authority relation | Agreements, Commitments, Organizations | CC / A | C | imposed Commitments by prerogative (SD-10) |
| Greif: self-enforcing institutions; Person-to-Person agency | Controllers, Assertions; no proxy | A | A | a seat for another Person's affairs stays out until a pack needs it (§5) |

### 2.8 Political economy and policy (ECON §A.6)

| Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- |
| median voter, tax and transfer by vote | binary Provisions | A | C | SD-9 |
| parties, lobbies, agencies | Organizations; no founding | A | C after K | SD-16 |
| budgets, public debt | wallets; no liability | N | C | SD-3 claims and issuer |
| statistics, accountability | none | N | C | published statistic (SD-14) |
| elections and offices | Collective choice + Office | C (S) | C | SD-4 resolves holding |

### 2.9 Agent-based and stock-flow-consistent economics; money and credit (ECON §§A.7–A.8)

| Primitive | MineWorld home | Today | Proposed | Notes |
| --- | --- | --- | --- | --- |
| households, firms, banks, government | Persons, Organizations | C | C | — |
| firm entry, bankruptcy | none | N | C after K / CC | SD-16 for entry and exit. *Corrected (ECON r2):* the SFC benchmarks keep firms fixed and revive defaulted ones, which is CC once SD-3 default and assignment exist |
| balance sheets, liabilities, net worth | money only; no liabilities | N | C | SD-3 |
| credit money, deposits, loans | money only from genesis `funded` | N | C | SD-3 issuer: a loan creates a matching deposit and repayment destroys money (Bank of England 2014 Q1 bulletin, ECON r2 [V]) |
| arrears: an unpaid wage (#728) | `wage-unpaid` and `deduction-unpaid` move nothing and leave nothing owed | N | C | §3.4 *Default*: a breach that is not final leaves the claim open (arrears); a default ends the Commitment "in default" and keeps the claim in history. **#728** is the first concrete case, a design gap on main |
| ownership of an Organization (equity): dividends; ownership passing to creditors on default | `owns` edge only | N | C | SD-3: a **share** is a Resource held by Persons or Organizations, carrying entitlements to distributions, residual assets and votes; on default, shares may pass to creditors (§3.4) |
| transaction-flow matrix | `money-transferred` | CC | C | a **flow category** on transfers is pack vocabulary (ECON G-16), not ontology |
| several currencies | one currency (`ARC-111`) | N | N | known boundary |
| order books, posted prices, labour-market matching | asks; nothing else | A | C | SD-11 |

---

## 3. The superstructure

### 3.1 The axes, revised

Six axes become **seven in-world axes**, plus one **out-of-world companion** that is tooling, not ontology.

| # | Axis | Question | Concept family | Change from `ARC-379` | Required by |
| --- | --- | --- | --- | --- | --- |
| 1 | Who | who **exists** and acts | Actor; Actor entry and Actor exit; System-driven Person | widened from "who acts" | CSS (population, all platforms), SOC (SG-4, SG-6), ECON (G-1, re-scoped in r2: coalitions, new collective entities, birth–death dynamics) |
| 2 | State | what an Actor is like inside | inner state (four kinds); emotion; identification; Organization inner state | additions | SOC (SG-5, SG-7, SG-12), CSS (PECS, BOID) |
| 3 | Relation | how Actors stand to each other, and what they owe | Relation ends, lifecycle and dimensions; social position; Commitment | derived dependence, power and status (no new reserved dimension, r2); widened Commitment | SOC (SG-1, SG-8, SG-9, SG-11), ECON (G-3, G-11, G-13) |
| 4 | **Resources and claims** (new) | what is held, by whom or where, by what entitlement, and what is owed | Resource (widened); claim and liability; entitlement; issuer | **new axis**; Resource moves here from Who | ECON (Holdings, G-2, G-7), CSS (Environment, GAP-3), SOC (capitals) |
| 5 | Rule | what is permitted, owed and sanctioned, and how rules change | regulative (Institution); normative (Norm, sanction, detection); cultural-cognitive (valuation Issues); four levels | three layers; levels corrected | all three |
| 6 | Protocol | the shape of a social act | Act (with Assertion, sanction, pledge), Agreement, Collective choice as a mechanism, joint Process; information artefact | properties declared; Act sub-kinds named | ECON (G-5, G-11), CSS (GAP-8, GAP-10), SOC (SG-11, SG-14) |
| 7 | Change | how and why any of it changes | caused Event; lazily evolving value; update function; influence channel; Coleman's boat | reading made explicit | CSS (GAP-13), SOC (F1) |
| — | Observation and experiment (companion) | what is measured and varied | outcome variable, probe, Controller trace, arm, replicate, run manifest | **tooling (#726)**, not CORE_CONCEPTS. The **activation schedule** moved out of this row in r4: it is a CC§17 run property (§3.8) | CSS (GAP-2, GAP-5, GAP-6) |

**Information** is not an axis (SOC C.2 and ECON C.2 agree; CSS treats it as space and contact). It is served by
Event visibility, Observation and disclosure, made explicit by SD-14. **Space and contact** stays in the primitives
(CC§6), with neighbourhood added (SD-18).

### 3.2 Axis 2, State: what is added

- **Emotion.** An event-caused fast state with a **cause** (the Event appraised) and an optional **target** (an
  Entity, or a cited Event), owned by the System that models it and evolving lazily. *Affect* stays the mood
  (CC§4.6), which matches affect control theory's mood.
  - The cause is verified for ACT (event-caused, self-referential emotions, SOC r2).
  - The optional target serves appraisal theory and Kemper, cited from memory †.
- **Showing an emotion (F1).** No new "expression" term: CC§4.6 already makes expressing a Stance an Assertion,
  which may differ from what is held. Showing an emotion is likewise an **Assertion whose subject is the speaker's own
  emotion**, and it need not match the felt one (Hochschild †). Held versus shown therefore uses one mechanism for
  Stances and emotions.
- **Social category** (compound term; "category" alone is an attribute value kind). A declared predicate over
  attributes and Relations, with derived membership that is never stored and is optionally perceivable. It is not an
  Entity and not an Actor.
- **Identification.** A Person's identification with a social category (strength, salience) is a disposition,
  kind (ii).
- **Higher-order beliefs.** These are beliefs about another Actor's Stance or expectation: memory slots (#680 M2). They
  give Bicchieri's normative expectations a declared shape without making them world truth.
- **Organizations as holders of inner state.** Kinds (ii) and (iii) apply to an Organization where a System declares
  them (goals, aspiration levels, identity); memory (iv) is its seat's.

### 3.3 Axis 3, Relation: dimensions, positions and Commitment

**Dimensions** (SD-5, r2). These are what a System uses when it models a tie value; nothing new is reserved:

| Name | Meaning | Status |
| --- | --- | --- |
| familiarity | how well one knows the other | defined (CC§9.1) |
| regard | liking, signed | defined (CC§9.1) |
| trust, or another evaluative dimension | as CC§9.1 already says: only where a System needs it | unchanged; not newly reserved (primary sources not verified) |
| **dependence** | derived: A's dependence on B, from A's motivational investment in what B can provide (needs, dispositions) and from A's alternatives (Emerson 1962, verified) | derived, never stored |
| **power** | derived: B's power over A is A's dependence on B | derived, never stored |

Rejected as dimensions:
- kinship: it is Relation **types** (`parent-of`, `partner-of`), formed at entry or by Agreement (SD-16);
- authority: the word is taken by INV-9, and the concept is an Office's **prerogative** (SD-6).

**Status** (r2). Status, prestige and a power-and-prestige order are **derived**, never stored on a tie, from two
sources:
- **behaviour**: who receives opportunities to perform, which evaluations they receive, and how much influence they
  have, all countable from Events;
- **shared valuations**: valuation Issues over attribute values, identities, behaviours and Offices (SD-7).

This follows expectation-states theory, Weber and affect control theory as verified in SOC r2. A System may still
keep a stored deference value for a model that needs one (Gould, Kemper †). If so, it declares it as its own
dimension; the framework reserves no name for it.

`esteem` is noted as the candidate name for such a stored value, so that two packs do not coin two words. It is not
reserved.

**Social position, and #727** (SD-4). Three kinds of position exist today, each with a precise scope:
- **Office**: standing, in an Institution;
- **Relation end**: in a tie;
- **participant label**: in one joint Process.

ECON judges the three terms precise; SOC wants one family name. Both are right. Keep the three terms, and name the
family **social position**, a compound always written whole. Bare "position" stays spatial (`LocalPosition`), and
"role" stays the Interaction List's.

For how an Office is held, the two options are judged against what the surveys need:

| Need | Option 1: holding is state of the holder, owned by the procedure's System (optionally also a Relation to an operating Organization) | Option 3: Office as an Entity kind (contracts change) |
| --- | --- | --- |
| informal roles, role conflict | declared roles: a Norm with a social-position selector; emergent roles: A (Controller-side); conflict = overlapping Commitments | same; the Entity adds nothing |
| Offices that relate (supervises, appoints, may veto) | Institution data between declared Offices | Relations between Office Entities: natural, but heavier |
| IAD position rule (create a position) | author-declared Offices only; creating a new Office at run time stays awkward | in-world creation once the A-1 review allows creating Entities |
| IAD boundary rule; vacancy; succession | eligibility by relational selector (SD-20); vacancy = no holder; succession = a procedure; an Office's history derived from Events | the same, plus an Office's own components |
| one family name | *social position* covers Office, Relation end, participant label | the same name; Office alone becomes an Entity, so the family is heterogeneous |
| kernel and contract cost | none | an `EntityType` variant: a contracts change and an architecture review |

**Recommendation (r4, F4):** option 1 now, with four commitments.
1. **Amend CC§9.3 item 1.** Proposed text:
   > **Offices**: named slots in the Institution. An Actor **holds** an Office as state of that Actor, owned by
   > exactly one System for that Office, formed and ended by that System's Events, each citing its cause. Another
   > procedure that fills or vacates the Office emits an Event that the owning System answers (INV-7). Holding an
   > Office is not a tag, because tags are fixed during play, and it is not a Relation, because an Office is not an
   > Entity. Where an Organization operates the Institution, the owning System may also express holding as a
   > Relation from the holder to that Organization, whose value names the Office.
2. **One owning System per Office's holding** (INV-7). Elections, appointments and resignations by other procedures
   reach it as Events.
3. **Class P, not V.** Rule selectors (SD-20) are evaluated inside each owner System's `permits` check (the
   Interaction List SDK). So the shape in which holdings are read is a cross-System SDK contract.
4. **Holders.** A Person or an Organization may hold an Office; for example, a firm may be a member of a chamber.

**Emergent informal roles are A.** A role that arises from practice, with no declared Office, lives in Controller
policy and in other Persons' beliefs. It is not "a Norm with a selector": a Norm must name a declared social
position.

Option 3 applies only if a world needs Offices created at run time with state of their own. That question belongs
to the A-1 review (SD-16), not here.

**Commitment, widened** (SD-10). All three inputs converge on this.
- **Parties.** Debtor and creditor may be **sets of Actors**, with a declared rule for waiving: joint, or any one
  party. This covers SOC's joint commitment.
- **Sources.** A Commitment may arise from:
  - an accepted Agreement;
  - an Office held;
  - a **pledge**, a unilateral Act whose creditor is a named Actor or the audience;
  - **imposition** by a Provision in force (a statute, a tax) or by an Office's prerogative (a directive).
- **Conditional.** The obligation may be due only if a declared fact occurs, or a declared state holds by the due
  time, as evaluated by the owner from world truth. Its "what" may be a formula over those facts, taken from the
  owner's update functions. This covers incentive pay, insurance and threats (a threat is a conditional pledge).
- **Assignment.** The creditor end of a Commitment to transfer may pass to another Actor by an Agreement.
- **Unchanged.** The endings (fulfilled, waived, expired, ended in default), breach separate from ending, and one
  owning System.

### 3.4 Axis 4, Resources and claims (new)

One axis, not two (SD-1). The commons (CSS), the property-rights bundle and the balance sheet (ECON), and the
capitals (SOC) all share one discipline: a quantity has one owning System and changes only by its owner's Events. Its **dynamics** (regrowth, decay, production) belong to axis 7 as lazily evolving values and update
functions, so a separate "Environment" axis would split one concept in two.

| Term | Proposed meaning | Required by |
| --- | --- | --- |
| **Resource** (widened, F8) | a quantity owned by one System and moved only by its Events, with an optional **holder** (an Actor who controls it) and an optional **location** (a Place, an Item, or World scope). A commons stock has a location and no holder; a wallet has a holder and no location | CSS GAP-3, ECON G-7, SOC capitals |
| **claim** / **liability** | the two readings of a Commitment of a transfer (axis 3), **not new objects**: an asset of its creditor, an obligation of its debtor | ECON G-2 |
| **arrears**; **default** (F13a) | arrears: the open claim after a breach that is not final. Default: a final breach, which ends the Commitment "in default" (CC§9.2) | ECON G-2; #728 |
| **entitlement** | one of five named rights over a Resource or an Entity: **access**, **withdrawal**, **management**, **exclusion**, **alienation** (Schlager and Ostrom). Held by an Actor through a Relation or an Office, read by the owner's checks | ECON G-7, A.5.6 |
| **issuer** | an Actor whose issuance creates money, matched by its own liability; redemption or repayment destroys it (Bank of England 2014) | ECON G-2, D-7 |
| **share** (equity, F13b) | a Resource held by an Actor that carries entitlements to an Organization's distributions, residual assets and votes. It is not a Commitment reading: it has no amount owed and no due time. Dividends are transfers the Organization's owner System declares per share; on default, shares may pass to creditors by assignment | ECON r2 |

**Invariant (F8).**
- Every transfer has a source and a destination.
- Every claim is the creditor's reading of a Commitment whose debtor reads it as a liability.
- Money is conserved by `economy`'s single writer **except** at issuance and redemption by an issuer. Those are the
  only non-conserving moves, and each changes the issuer's liabilities one for one.

**What issued money is (F8; recommended).** Under the one-currency rule (`ARC-111`):
- **Base money** stays `economy`'s wallet Resource.
- **Bank money** is a **claim on the issuing bank** (a deposit): a Commitment of the bank to transfer base money on
  demand, conditional on a withdrawal. Paying with bank money is **assignment** of that claim.
- So a bank failure can destroy deposits, which is the core stock-flow-consistent dynamic. A government-only model
  (SIM) works with either reading.
- A deposit is denominated in the one currency; it is not a second currency.

**Default.** A payment that cannot be made is a **breach** of the Commitment to transfer (CC§9.2):
- If the owner declares the breach not final, the Commitment stays open and its unpaid amount is **arrears**: the
  creditor's claim and the debtor's liability remain, to be paid later.
- If the owner declares it final, the Commitment **ends in default**. The claim stays in history and may be
  assigned to creditors, as when ownership of a defaulted Organization passes to them.
- Either way, a failed payment never leaves nothing.

**#728** is the first concrete case. Today `economy`'s `wage-unpaid` and `deduction-unpaid` record that nothing
moved and leave nothing owed. Fixing it belongs to `economy` once Commitments of transfer are recorded. That fix would
**change Market Town's facts**, so it is its own decision (F10), not part of this vocabulary.

**Reconcile CC§7.** CC§7 says an abstract quantity with no instances is "a count, not a Resource in the sense of
§3.3". With the widened definition, the proposed text becomes: such a count is not an *Item instance*; when a System
owns it, it is a Resource.

### 3.5 Axis 5, Rule: three layers and four levels

The three layers take their names from Scott's regulative, normative and cultural-cognitive pillars. That
attribution was verified only through secondary sources †. The layers are justified on MineWorld's own terms: what
Systems enforce, what persons expect and sanction, and what persons value. They do not rely on Scott.

| Layer | Contents | Enforced by | Defined terms |
| --- | --- | --- | --- |
| regulative | Institution: Offices, rules-in-use, Provisions (switch or parametric), procedures | owning Systems | existing, plus parametric Provision (SD-9) |
| normative | **Norm** (renames CC§9.3's "shared statement", F2): a statement of who may, must or must not do what, under which condition, without a consequence (Crawford–Ostrom's norm form †), author-seeded or **proclaimed** by an Assertion with a deontic subject (a change to CC§9.3, which today allows only author seeding); enforces nothing. **Sanction**: an Act citing a perceived Event, with valence and optional cost. **Detection**: an owner's Event that a breach was observed, possibly by a seeded draw | informally, by Persons' sanctions | Norm, sanction, detection (SD-7) |
| cultural-cognitive | **valuation**: an Issue whose subject is a declared attribute value, an Office, an action type, a social category, **a Norm, an Institution or a Provision** (F2), so that status beliefs, sentiments, tastes, private endorsement of a Norm, legitimacy and institutional trust are Stances | nobody: distributions of Stances | Issue widened (no new term) |

A **violable rule** is `permit`, plus detection, plus the owner's consequence. `forbid` means a rule that cannot be
broken (INV-10). This answers CSS GAP-8a and MAIA. A Norm is **formalized** by enacting a Provision that the author
declared, so Norm and Provision are designed to be convertible.

**Monitoring and graduated consequences (F12).**
- **Reports become detection.** A member's **report** is an Assertion citing a perceived breach. It becomes the
  owner's **detection** only after the owner checks that the reporter was in the cited Event's audience.
  Participant monitoring (Ostrom's design principle 4) is therefore expressible.
- **Graduated consequences.** A graduated consequence is **owner configuration**: a schedule from the count of a
  holder's prior breaches to a consequence (warning, fine, exclusion), with parameters an analyst can set. A
  declarative, cross-pack sanction schedule is a stated gap (A): each owner keeps its own.

**Nit corrected.** Informal norms are enforced by nobody because no System owns them. CC§9.3 cites INV-6 for this,
which is wrong: INV-6 says a Controller owns no state. The proposed CORE_CONCEPTS PR drops that citation.

**Levels** (SD-8; ECON A.5.3). The words "author" and "constitutional" are used as follows:

| Ostrom level | Who decides | MineWorld |
| --- | --- | --- |
| operational | Persons acting | Intents judged by the rules in force |
| collective choice | Persons through a procedure | enact or repeal Provisions; fill Offices; set parametric values |
| constitutional (**new in-world**) | Persons through a procedure | a procedure's own parameters (electorate selector, quorum, threshold, proposers, choice among author-declared aggregation rules) are Provisions answered by the procedure's own System |
| *author (outside Ostrom's levels)* | the World's author, from outside the world | which Institutions, Offices, Provisions, procedures and owners' bounds exist. Frozen while a World runs. Not Ostrom's metaconstitutional level, which is cultural constraint inside the society (McGinnis 2020 §6.4) |

**Texts that use the old level names (F3).** Each must change in one documentation PR if Q-4 is accepted:

| Text | Line(s) | Today | Change |
| --- | --- | --- | --- |
| `docs/CORE_CONCEPTS.md` §9.3 | levels table ("constitutional \| the World's author"); "The constitutional level does not change while a World runs." | constitutional = author | rename the row to "author (outside the levels)"; add the in-world constitutional row; the sentence becomes "The author's level does not change while a World runs." |
| `social-framework.md` §6.3 | :243–247 | same table and sentence | same edit |
| `person-model.md` | :138–139 ("the world author is constitutional"), :237 ("Ostrom's constitutional level") | author = constitutional | "the world author, outside Ostrom's levels" |
| `pr-gov-a-provisions.md` (**frozen**) | :26 ("constitutional change at run time" out of scope), :77 (ballots "scheduled by the author (the constitutional level)") | author = constitutional | not edited. A **dated note** records that "constitutional" there means the author's level under the old naming, and that GOV-a's scope is unchanged |

The alternative, if the operator prefers not to flip a word in frozen texts, is "author level" and "in-world
constitutional level", always written whole.

**Selectors** (SD-20). A rule's Attribute may name an end of a Relation type, an Office held, or a social category,
evaluated at the decision instant. This is a public contract change to the Interaction List.

### 3.6 Axis 6, Protocol: four shapes with declared properties

No fifth shape. All three inputs reach this independently (CSS D.2, SOC C.3, ECON C.3).

| Shape | Declared properties (proposed) | Markets, games and other forms it covers |
| --- | --- | --- |
| Act | sub-kinds: **Assertion** (subjects: an Event, a Stance, an attribute, a Relation, **a deontic statement**, **the speaker's own emotion**; may cite **grounds**), **sanction**, **pledge**; may cite a perceived Event | gossip, deference, reproach, threats, public promises |
| Agreement | **addressee**: named, or **standing** to a declared class (first acceptor, or up to a quantity); **parties**: two or more, concluding when all accept or by a declared quorum | posted prices (economy's ask is the first standing proposal), vacancies, bargaining, coalitions, Dutch auctions |
| Collective choice | a **mechanism** (Hurwicz): submissions are the message space, the aggregation rule is the outcome function. Declares **timing** (batch at close, or continuous on each submission), **visibility** (sealed or open), **revisability**, and **outcome kind** (collective, or per participant) | votes, elections, sealed and English auctions, call markets, continuous double auctions, clearinghouses, simultaneous-move games, synchronous update rounds, adjudication (a **dispute**), acceptance by standing Stances |
| joint Process | participant labels; situation type | work, courtship, terms, rituals, a trial |

**Information artefact** (SD-12). A pack-owned, non-Entity object with an owner, a lifecycle stated by Events, and
a visibility, which an Act may name by typed id. Examples: a post, a document, a ballot, a contract text, a problem
in the garbage-can model. `notices` already keeps such records under pack vocabulary. The word "record" was
declined: it collides with "fact record" and `ComponentRecord`.

**Contract class (F5).**

| Item | Fits existing contracts (V)? | Needs a contract change (P)? |
| --- | --- | --- |
| an information artefact named in an intent | yes, in its owner's own action payload, a typed id the owner decodes | yes, if another pack must name it: a shared typed id |
| a public announcement whose audience is disclosed | only by the owner putting the audience list in its own payload | yes, for a general form: the Observation or Event envelope must carry the audience |
| a neighbourhood used as an audience | yes: `Visibility::Entities` with the computed set | yes, for a neighbourhood used as a perception scope |

### 3.7 Information (formalized, not an axis)

- **Disclosure**: the owner-declared mapping from a System's state and Events to observers. It is already used as a
  verb throughout CC. Rules, parameters in force and payoff mappings may be disclosed as structured data, so
  experiment instructions are world data rather than prose.
- **Public announcement**: an Event whose audience is itself disclosed to every member of the audience, so mutual
  knowledge is derivable without omniscience. The general form is class P (F5).
- **Published statistic**: an Event stating a value computed from world truth by a declared update function, with an
  audience. It is a fact that was published, not a state that is true; this is how agents react to aggregates.
  Macro aggregates as world state stay out.

### 3.8 Axis 7, Change: the macro–micro–macro reading

| Arrow | MineWorld mechanism |
| --- | --- |
| macro → micro (situational) | Institutions in force, Resource distributions and Relations reach a Person only through disclosure: Observation, affordances, public announcements, published statistics |
| micro → micro (action formation) | the Controller: rule, scored, LM, human, RL. Swappable with structure held fixed (INV-1) |
| micro → macro (transformational) | owners reducing Events; Agreements; Collective choices (mechanisms); update functions |

- **Influence channel** (SD-15, CSS GAP-13). Whether others change a Person's held state directly, through an
  owner's update function citing the contact, or only through the Person's Controller after perceiving Assertions,
  is declared per World. They are different models.
- **Who exists** (SD-16) moves to axis 1, but its changes are caused Events like any other.
- **System-driven Person (SD-17, F6).** A System-driven Person has no Controller consult. Systems' update functions
  may change only its **inner state** (§3.2). **Invariant:** every act of a System-driven Person, such as moving,
  buying or speaking, is an `ActionIntent` submitted on its behalf by a declared rule and judged by the rules in
  force (the Interaction List's permit and forbid, SpatialRequirements), exactly as for any Person. No update
  function performs an act. Game and research rules therefore never fork (`CLAUDE.md` §1.1).
- **Activation schedule (SD-19, F7).** This is proposed text for CC§17, as a declared property of the run, not of
  the world. It states:
  1. when each seated Person's Controller is consulted (cadence; per-seat profile);
  2. the order of consults within one instant (fixed, or shuffled with a declared seed);
  3. the order in which intents submitted at the same instant are judged (arrival order, or a seeded shuffle).

  It changes facts (Schelling's random-sequential activation, intra-instant order), so it is:
  - recorded in the run manifest;
  - selectable per arm;
  - identical on headless, 2D and 3D hosts at equal settings.

  No System reads it (CC§17 rule 1); hosts apply it. Synchronous update remains a sealed batch Collective choice
  (SD-11).
- **Rounding.** Every update function declares its scale and rounding rule (CSS GAP-9). Docking against a float
  reference is the replication evidence, not a framework change.

---

## 4. Completeness argument, per source family

- **ODD / ODD+D.** Every element has a home after SD-16, SD-19 and Controller trace. *Basic principles* and
  *emergence* stay with the analyst. ODD+D's rows rest on secondary sources (†).
- **MAIA.** Every structure has a home after SD-2, SD-7 and SD-19. Role objectives and plan order stay
  Controller-side and in the run, by design.
- **MoHuB †.** Every element has a home after SD-2.
- **Generative social science.** Everything except pure system dynamics (§5).
- **Analytical sociology.** Every primitive, with SD-15 making the boat explicit.
- **Agent architectures.** Every primitive is a Controller-side concept by design. Exportable after SD-19.
- **LLM simulators.** Every primitive except a model referee that mutates the world (declined, `DEP-46`). Probes
  after SD-19.
- **Platform ontologies.** Every primitive after SD-2, SD-16 and SD-18. Non-human agents are mapped to Items and
  located Resources (§5).
- **Sociology.** Every primitive has a home except:
  - doxa and schemas as cognition (A, Controller-side);
  - open-ended institutionalization (A: only pre-declared Provisions);
  - general constitutive status functions (A).
- **Game theory and mechanism design.** Every primitive. Equilibrium and welfare concepts stay with the analyst.
- **Micro, information and behavioural economics.** Every primitive. Production recipes stay pack vocabulary until a
  second producing pack exists.
- **Institutional analysis.** Every primitive except in-world creation of new Offices (A), constitutive statements
  in general (A), and Person-to-Person agency (A).
- **Political economy.** Every primitive after SD-9, SD-14 and SD-16.
- **Agent-based economics, money and credit.** Every primitive after SD-3 and SD-16, except several currencies (N,
  `ARC-111`).

**Plainly, what main cannot express today, before any of §0 is adopted:**
- Actor entry and Actor exit;
- unowned stocks;
- liabilities and credit;
- conditional or plural Commitments;
- Norms as objects;
- violable rules with detection;
- object-directed emotion;
- status as a derived quantity (behaviour plus shared valuations);
- social categories;
- in-world value choice and constitutional change;
- disclosure of rules to participants;
- standing proposals, continuous mechanisms and multi-party Agreements as named forms;
- relational selectors;
- declared activation schedules.

Most of these are vocabulary. Only Actor entry and Actor exit need the kernel (SD-16).

**Completeness-only terms (F11).** These terms have no row in §7's replication family. They are proposed for
completeness of the ontology, not because a listed demonstration needs them:
- emotion;
- conditional and plural Commitment;
- assignment;
- information artefact (except garbage can, §7 #15, which uses it);
- System-driven Person (except large-population variants);
- the influence channel.

### 4.1 Five hard cases, worked

These follow the red-team's hand mappings (`_reviews/731-20261206.md` §1), updated to r4. Each ends with what
remains awkward.

**(a) A commons with a participant-amendable rule set and graduated sanctions** (Ostrom, Gardner & Walker 1994).
- *Resource and access:*
  - the fish stock is a Resource located at the lake Place, with no holder, owned by the harvest System;
  - regrowth is a lazily evolving value;
  - members hold a **withdrawal** entitlement through a member Office.
- *Rules:*
  - the quota is a **parametric Provision**, set by a Collective choice;
  - the quota ballot's threshold and electorate are set at the in-world **constitutional** level;
  - over-quota harvest is `permit` + **detection** + the owner's consequence;
  - a member's report citing a perceived breach becomes detection after the audience check;
  - the escalation of penalties is a **graduated consequence** in the owner's configuration;
  - a contested fine is a **dispute**.
- *Remains awkward:* adding a *new* monitoring rule or sanction schedule in-world. Only author-declared Provisions
  can be switched or parameterized (§5).

**(b) A bank that creates money by lending, with default** (stock-flow consistent).
- *Mapping:*
  - the bank is an Organization and an **issuer**;
  - a loan is an Agreement leaving a Commitment of the borrower to the bank (the bank's claim, the borrower's
    liability);
  - the matching deposit is a Commitment of the bank to pay base money on demand, conditional on a withdrawal: the
    depositor's claim;
  - paying with deposits is **assignment** of that claim;
  - interest is a formula "what";
  - a borrower's final breach is **default**, which ends the loan in default;
  - a bank failure ends its deposits in default, so deposits are destroyed;
  - base money stays `economy`'s wallet Resource, and issuance and redemption are the only non-conserving moves.
- *Remains awkward:* a central bank and reserve requirements are owner configuration of a banking pack, with no
  vocabulary of their own. Several currencies stay out (`ARC-111`).

**(c) Status from interaction** (expectation states).
- *Mapping:*
  - valuation Issues over perceivable attributes hold status beliefs as Stances;
  - status is derived from behaviour (who gets to perform, who is evaluated, who is deferred to), countable from
    Events;
  - turn-taking is a joint Process.
- *Remains awkward:* performance expectations about one *specific* Person ("B is competent") are not a valid
  valuation subject. They are first-order beliefs in memory (#680 M3), visible to analysts only through a
  Controller trace (§0.1 SD-19). **CC, slightly awkward.** The tie-based variant (Gould) needs a pack-declared
  deference value (§7 #10b).

**(d) Pluralistic ignorance** (Centola, Willer & Macy 2005; Kuran 1995). This is the worked case where MineWorld
leads.
- *Mapping:*
  - an author seeds a **Norm** ("drinkers must praise the brew"), or a Person proclaims it by an Assertion with a
    deontic subject;
  - each Person's **private endorsement** is a Stance on a **valuation Issue whose subject is that Norm**: held,
    owned by the Issue's System, private by default;
  - public endorsement is an **Assertion** of a Stance on that Issue, which may differ from the held one
    (falsification);
  - **false enforcement** is a **sanction** citing a perceived deviation (an Assertion of the opposite view);
  - each Person's estimate of what others privately hold is a **higher-order belief** in memory (#680 M2);
  - a cascade is an update function, or a Controller policy, on the expressed Stance (Assertion), driven by
    perceived expressed Stances (Assertions) and sanctions, with the *held* Stance unchanged;
  - the analyst measures the gap between held and expressed Stances from world truth, which no participant can see
    (INV-13).
- *Remains awkward:* nothing at the concept level once Norm, valuation over a Norm and sanction exist. The
  higher-order belief is subjective, so for rule Controllers it is Controller state (exportable by a trace).

**(e) Schelling segregation and a threshold cascade.**
- *Schelling mapping:*
  - Places as lattice cells;
  - a relocation Act, judged by the Interaction List like any act;
  - a **neighbourhood** over the Place graph used as the audience of each cell's composition (`Visibility::Entities`);
  - a perceivable attribute or a social category;
  - the satisfaction threshold as Controller policy;
  - the **activation schedule** (random-sequential, seeded) declared for the run and recorded.
- *Cascade mapping:*
  - a participation Act;
  - a **published statistic** of participation (V), or a **public announcement** (P);
  - a threshold update with distinct sources over a Relation-type neighbourhood.
- *Remains awkward:*
  - a large-population variant with System-driven Persons still submits each relocation as an intent (SD-17), so
    it pays the Interaction List's cost per act;
  - neighbourhood as a *perception* scope is P.

## 5. Out on purpose

| Excluded | Why |
| --- | --- |
| utility, payoff valuation, equilibrium and welfare as world truth | they are a Controller's or an analyst's evaluation, not facts (Smith's induced value; ECON C.4) |
| informal norms as enforced world rules | no System enforces them (INV-7: only owning Systems change state). A Norm is an object that enforces nothing |
| continuous system dynamics (ODEs) | integer, byte-reproducible replay (CC§11.1). Hybrids with integer stocks are expressible |
| non-human Actors (animals, pathogens) | INV-1 and Observation are built around Persons. Non-human populations are Items or located Resources changed by Systems (CSS GAP-7 option a) |
| in-world invention of Systems, actions or unforeseen rules | INV-10. Participants choose within author-declared bounds, including the constitutional level of SD-8 |
| a "group" Entity beside Organization | formal groups are Organizations; informal ones are derived; social categories are predicates |
| macro aggregates stored as state | derived; published statistics are facts that were published |
| culture as an entity; schemas as world objects | culture is the distribution of dispositions, Stances, Norms and valuations |
| Person-to-Person agency (proxies), several currencies, production recipes as defined terms | no second instance yet; pack vocabulary first |
| any claim that an expressible model is realistic | S-3 of `overall.md`; the operator's ruling of 2026-12-05 |

---

## 6. Proposed amendment (NOT APPLIED)

> **Proposal only.** Nothing below is in `docs/CORE_CONCEPTS.md`. Terminology law applies (`CLAUDE.md` §2.1 rule
> 3). Every term was checked against `CORE_CONCEPTS.md`, `MODULE_SPEC.md`, `ARCHITECTURE.md`, the decision records
> and the research-use documents. Rejected words are listed with their collision.

### 6.1 New or changed defined terms

"First milestone" is where the term would first be given code.

| Term | Definition (proposed text) | Motivating frameworks | First milestone |
| --- | --- | --- | --- |
| Resource (changed, CC§3.3) | A **Resource** is a quantity owned by one System, which holds it as a Component and moves it only by its own Events. It has an optional **holder** (an Actor who controls it) and an optional **location** (a Place, an Item, or World scope). | IAD, Sugarscape, MAIA, MoHuB, platforms | commons demonstration (§7 #3) |
| claim; liability | For a Commitment whose "what" is a transfer, the creditor's reading is a **claim** and the debtor's a **liability**. They are readings of one Commitment, not separate objects. | SFC, contracts, public finance | credit or SFC demonstration |
| entitlement | An **entitlement** is one named right over a Resource or an Entity (access, withdrawal, management, exclusion, alienation), held by an Actor through a Relation or an Office and read by the owner's checks. | Schlager & Ostrom; Hohfeld | commons |
| issuer | An **issuer** is an Actor whose issuance of money creates a matching liability of its own; redemption destroys it. Bank money is a claim on the issuer, paid by assignment (§3.4). | money and credit; Bank of England 2014 | SFC (SIM) |
| arrears; default | **Arrears** is the open claim after a breach that is not final. **Default** is a final breach, which ends the Commitment in default (CC§9.2). | SFC, contracts, #728 | credit |
| share | A **share** is a Resource held by an Actor that carries entitlements to an Organization's distributions, residual assets and votes. | corporate finance, SFC | credit or firm demonstration |
| status (derived) | Derived from behaviour and shared valuations (§3.3), never stored on a tie. No tie dimension is reserved for it. | expectation states, Weber, ACT (verified); Goffman, Gould † | status demonstration |
| dependence; power | Derived, never stored (§3.3); dependence includes motivational investment. "Power" has only this meaning. | Emerson 1962 (verified), Blau | analysis tooling |
| prerogative | The ability an Office confers to change others' normative situation: appoint, impose a Commitment, set a parametric value, veto. | Hohfeld, Simon, Weber | elections |
| social position | The family of Office, Relation end and participant label. Always written whole. | role theory, IAD | with SD-20 |
| Commitment (changed, CC§9.2) | §3.3: plural parties, four sources (Agreement, Office, pledge, imposition), conditional due, assignable creditor end. | Gilbert, contract theory, insurance, statutes | GOV-a's successors; credit |
| pledge | An Act that forms a Commitment unilaterally, its creditor a named Actor or the audience. A threat is a conditional pledge. | promises, vows, coercion | norms demonstration |
| Norm (**renames** CC§9.3's "shared statement") | A statement of who may, must or must not do what, under which condition, without a consequence. Seeded by an author or proclaimed by an Assertion (proclamation is a change to CC§9.3). Owned by a System, disclosed to an audience, enforcing nothing. A Norm may be the subject of a valuation Issue. | Crawford & Ostrom †, Bicchieri, Elster, EMIL | norms demonstration |
| sanction | An Act that cites a perceived Event, with a declared valence and an optional cost to the sanctioner. | Axelrod 1986, Fehr & Gächter | public goods |
| detection | An owner's Event stating that a breach was observed, possibly by a seeded draw. | MAIA, civil violence, IAD | public goods, commons |
| parametric Provision | A Provision that declares a parameter slot (a field and a sub-range of the owner's bounds) whose value a procedure or an Office's prerogative chooses. | median voter, AI Economist, IAD | tax vote (§7 #6) |
| levels (changed, CC§9.3) | Operational, collective choice and constitutional (in-world: a procedure's own parameters); the World's author sits outside these levels. | Ostrom 2010, McGinnis 2020 | constitutional ballot in the commons |
| activation schedule (CC§17) | A declared property of the run: consult cadence per seat, order of consults within an instant, and order of judging same-instant intents. Recorded in the run manifest and identical across hosts. No System reads it. | ODD scheduling, NetLogo, Concordia engines | Schelling (§7 #8) |
| Collective choice (changed, CC§12.2) | A Collective choice declares its timing (batch or continuous), submission visibility (sealed or open), revisability, and outcome kind (collective or per participant). It is a mechanism in Hurwicz's sense; "mechanism" stays descriptive, not a defined term, because `overall.md` uses it for a swappable pack choice. | Hurwicz, market design, Concordia | auctions, games |
| standing proposal | An Agreement's proposal addressed to a declared class rather than to one counterparty. | posted price, vacancies, order books | labour market |
| emotion | An event-caused fast state with a cause and an optional target, owned by its System, evolving lazily. Distinct from affect (mood). | ACT (verified); appraisal theory, Elster, Kemper †; PECS † | norms (shame, anger) |
| social category; identification | §3.2. | social identity theory, Weber's status groups | homophily, intergroup |
| information artefact | §3.6. | OASIS, garbage can, notices | garbage can |
| disclosure; public announcement; published statistic | §3.7. | game theory, Chwe, El Farol, macro ABM | El Farol |
| neighbourhood | A derived relation over a declared space, computed by one owning System, usable as an audience or a perception scope. | all lattice and network models | Schelling |
| Actor entry; Actor exit (F9: bare "entry" collides with `JournalEntry`, `StoredRevision.entry`, "entry point" and decision-list entries) | An Actor coming into or leaving the active population by an owning System's caused Event. An exited Actor stays in history. | microsimulation, Sugarscape, ecology of organizations | after A-1 |
| System-driven Person | A Person with no Controller consult, whose inner state Systems' update functions may change, and whose every act is an intent submitted for it by a declared rule and judged by the rules in force. Declared per Person or population. | microsimulation, epidemics, voter models | large-population replications |

**Rejected words:**
- "stock": would shadow Resource;
- "record": fact record, `ComponentRecord`;
- "authority": INV-9;
- "role": Interaction List;
- "position" (bare): `LocalPosition`;
- "holdings": the `holdings:` section and record;
- "standing" (bare): MODULE_SPEC uses it, so it is always written *standing proposal*;
- "display": presentation;
- "expression" as a defined term: it duplicated Assertion (F1);
- "environment": CI vocabulary in the decision records; the axis is named "Resources and claims" instead;
- "claim" as an adjudication act: taken by claim/liability, so adjudication is a *dispute*;
- "Measure", "Position": rejected earlier (`ARC-379`);
- "competence": an SDT need in the needs catalog, so an Office's ability is a *prerogative*;
- "mechanism" as a defined term: `overall.md` uses it for a swappable pack choice, so it stays descriptive.

### 6.2 Changes to `social-framework.md`

These are proposed, not applied:
- §2: the axes table becomes §3.1's table.
- §5: the `holds | Person → Office` row is removed (#727). Derived dependence, power and status are added (SD-5, r2).
- §6: the three layers and four levels.
- §7: shape properties and Act sub-kinds.
- §10: new coverage rows for the replication family (§7).
- §11: gaps closed or reclassified.

### 6.3 What a first milestone would implement

The first post-GOV-a milestones would give code, in order, to:
1. Norm, sanction and detection, plus a sealed Collective choice with per-participant outcomes: the public-goods
   demonstration.
2. Widened Resource, entitlement and the parametric Provision: the commons demonstration.
3. The valuation layer (valuation Issues) and derived status: the expectation-states status demonstration.

Everything else stays at level S until a demonstration needs it.

---

## 7. Expressibility programme: the replication family

These are de-duplicated from CSS §B and §E, SOC §D and ECON §D, ordered by feasibility on main. They are handed to
the experiments lane (`experiments-1.md`) as the **replication** family of its coverage map. Re-expression uses §3's
revised concepts. Each row's "Needs" column is what main lacks to run it.

| # | Model or phenomenon (sources) | Re-expression | Needs | Nominated by |
| --- | --- | --- | --- | --- |
| 1 | Public goods with peer punishment, then a voted sanctioning institution (Fehr & Gächter 2000; Ostrom covenants) | sealed batch Collective choice with per-participant outcomes; sanction citing a perceived contribution; Provision enacting a fine | contribution pack; pay Act; sanction; disclosure of contributions; GOV-a | CSS #1, ECON D-1, SOC D-1 |
| 2 | Bounded confidence and DeGroot, held vs expressed (Deffuant 2000; Hegselmann & Krause 2002) | Issue + Stance; update function; Assertions of Stances (expressed may differ from held); influence channel declared; synchronous via sealed batch | Issue pack; catalog entry; declared rounding | CSS #2 |
| 3 | A commons under an amendable rule set (Ostrom, Gardner & Walker 1994) | located Resource (no holder) with regrowth; withdrawal entitlement; detection; parametric quota; constitutional ballot | SD-2, SD-3, SD-8, SD-9; harvest pack | ECON D-2, CSS (CPR) |
| 4 | Iterated prisoner's dilemma tournament with Controller rebinding (Axelrod 1984) | sealed Collective choice per pair; Controller swap as the ecological step | game pack | CSS #3 |
| 5 | Threshold and complex contagion on a seeded network (Granovetter 1978; Centola & Macy 2007; Watts 2002) | Assertions relayed over Relations; threshold update function with distinct sources; public announcement of participation | relay fix (G-SF-2); network generator | CSS #4, SOC D-4, D-5 |
| 6 | Tax and transfer adopted by vote (Meltzer & Richard 1981) | parametric Provision; plurality or median aggregation; economy tax and transfer | SD-9; tax rules | ECON D-6 |
| 7 | El Farol and the minority game (Arthur 1994) | weekly sealed choice; published statistic; learning Controllers | round pack; published statistic | CSS #5 |
| 8 | Schelling segregation and homophily (Schelling 1971; McPherson et al. 2001) | relocation Act; neighbourhood; perceivable attribute; social category | lattice generator; neighbourhood; activation schedule recorded | CSS #6, SOC D-3 |
| 9 | Pluralistic ignorance and unpopular norms (Centola, Willer & Macy 2005; Kuran 1995) | a Norm; private endorsement as a Stance on a valuation Issue about the Norm; public expression as an Assertion that may differ; sanction; higher-order beliefs (§4.1 case d) | Norm, valuation over a Norm, sanction; #680 M2 | SOC D-8 |
| 10a | Status from expectation states (Berger et al. 1977; Ridgeway 1991) | valuation Issues over perceivable attributes; status derived from who performs, is evaluated and is deferred to | SD-7 valuation layer only | SOC D-2 (r2 split) |
| 10b | Status hierarchy from deference ties (Gould 2002 †) | a pack-declared stored deference value moved by deference Acts | a pack dimension; no framework change | SOC D-2 (r2 split) |
| 11 | Structural balance and triadic closure (Heider 1946; Feld 1981) | signed regard; Assertions about Relations; Places as foci | Assertion code | SOC D-6, D-7 |
| 12 | Labour market with search and bargaining (Diamond–Mortensen–Pissarides) | standing proposals (vacancies); Agreement over the wage; `employed-by` formed at run time | run-time hiring; standing proposals | ECON D-3 |
| 13 | Double auction, zero-intelligence vs motivated, against posted offers (Smith 1962; Gode & Sunder 1993) | continuous open mechanism; posted-price arm exists | continuous Collective choice; induced values | ECON D-4 |
| 14 | Ultimatum and trust games in everyday encounters (Güth 1982; Berg et al. 1995) | Agreement over a split; pay Act; trust measured as an act (sending money) | pay Act; a pack trust value only if the study needs one | ECON D-5 |
| 15 | Garbage-can organizational choice (Cohen, March & Olsen 1972) | Collective choice over information artefacts | information artefact | CSS #8 |
| 16 | Sugarscape trade and credit, without reproduction (Epstein & Axtell 1996) | located Resources; Agreement (MRS bargaining); Commitments as loans | SD-2, SD-3; lattice | CSS #7 |
| 17 | SIM stock-flow-consistent model (Godley & Lavoie 2007) | issuer; claims; flow categories | SD-3; government Organization | ECON D-7 |
| 18 | AI Economist town (Zheng et al. 2022) | located Resources; recipes; planner Office's prerogative setting parametric rates; RL Controllers | SD-2, SD-6, SD-9; RL Controller | ECON D-8 |
| 19 | Epstein civil violence (Epstein 2002) | detection; Office (police); jail Process; legitimacy Stance | detection; Offices | CSS |
| 20 | Ethnocentrism, Artificial Anasazi, demographic microsimulation | entry and exit with inheritance; households as Organizations | **SD-16 (kernel)** | CSS |

Rows 1, 2, 4, 5 and 10b need only packs over today's concepts plus GOV-a. Rows 3, 6, 9 and 10a need §6's vocabulary
given code; 10a needs only the valuation layer. Row 20 waits for the A-1 review.
