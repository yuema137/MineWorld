# Person model: motivation, evolving persona, memory, institutions

**Lifecycle:** `AGREED DIRECTION (operator 2026-12-06)`. The operator ruled every question of §9 as recommended,
with one change to the stage order (§9.1). This is direction, not a design: each step still needs its own PR
design and its own `DESIGN FROZEN` approval before any code.
**Parent:** [`overall.md`](overall.md) (research-use, draft #667), which names this document as the sibling that owns
*what* evolves in a Person and *which* institution mechanisms exist (§6 there). How settings are expressed,
swapped, seeded, reproduced and observed stays with `overall.md`.
**Audit base:** `origin/main @ 963f0ae5` (2026-12-05). Drafted in worktree
`/Users/yuema137/mineworld-worktrees/plan-person-model`, branch `docs/plan-person-model`.
**Operator question (2026-12-06, translated):** "There are several layers of interaction: how people interact
with each other; how people affect each other's life and work; and how people interact with mechanisms, e.g. can
people vote on policy? Should we give people motivation, not just a static persona schema? People change over time
with events and ideas. How do we dynamically update long-term memory and long-term persona?"
**Binding:** [`CLAUDE.md`](../../../CLAUDE.md), [`VISION.md`](../../../docs/VISION.md) §§1.2, 7.2–7.3,
[`CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) §§2, 4, 5, [`MODULE_SPEC.md`](../../../docs/MODULE_SPEC.md)
§§3, 4.2, 5. Scope rule S-3 of `overall.md`: the platform guarantees that a setting can be expressed, swapped,
seeded, reproduced and observed. Whether it is realistic is the researcher's job.

---

## 1. What exists today (audit)

| Pack | Static, authored | Changes during a run | Owner | What a controller reads |
| --- | --- | --- | --- | --- |
| `persona` (`ARC-74`) | `summary`, `traits` (≤ 8), `speech` | nothing: one `persona-authored` at genesis | `persona` | its own persona, in its observation; `rule` and `motivated` ignore it |
| `attributes` (`ARC-120`, `ARC-123`) | 93 `core` attributes (`entities/person-attributes`), sampled per population profile | an `evolving` plain trait, via `attribute-change-proposed` → `trait-changed {from, to, because}`. **No in-tree pack proposes**; only the fixture `tests/acceptance/tests/newcomers/arrivals.yaml` does | `attributes` (plain traits); a specialised owner for views | own values by facet (`decision`, `prompt`); others' only if `perceivable` |
| `needs` (`ARC-284/286/370`) | start levels; rates, restorers and `hunger_model` in `configure/needs.yaml` | hunger (a unitless deficit, or a kcal reserve under `hunger_model: food-energy`, `ARC-370`) and tiredness: lazy, no facts while rising | `needs` (`Needs { hunger, tiredness }`: two needs fixed in code) | own levels and words, the rates in force, what each carried kind would nourish |
| `relationships` (`ARC-28`, `ARC-86`) | decay curves, parameters | familiarity, regard per counterpart, reduced from `spoke`, invitation and activity facts | `relationships` | own regard and familiarity |
| `conversation` | — | bounded `ConversationHistory` | `conversation` | own history |
| `employment` (`ARC-38`, `ARC-287`) | `job` fixed at genesis (employer, wage, shift, manager) | shifts, lateness, `wage-due`, `wage-deduction-due` | `employment` | own employment; a manager's late staff |
| `economy` | wallets, asks, shops, prices | wallets, asks, prices, proposals, happening-driven `price_modifiers` | `economy` (only mover of money) | own wallet, offers |
| `schedule` | `routine` | `agenda-changed` each boundary (cyclic) | `schedule` | own agenda |
| `group-activity`, `notices`, `happenings` (`ARC-88`) | topics, kinds, calendars | invitations, activities, posted notices, happenings | each pack | perceived facts and offers |
| controllers `rule`, `motivated` (`ARC-282`, `ARC-286`), LM | policy data / curves / prompt | `rule`, `motivated`: **no state** between consults | cognition | the Observation only (INV-13) |
| controller memory (`ARC-59/87/98/100/109`) | memory policy | L0 records → L1 episodes → L2 weekly chapters → L3 stable facts per counterpart; host importance, recency, bounded forgotten set | the seat's memory home, outside the save | its own perceived history |

**(a) Motivation today.** `motivated` (`cognition/motivated/src/considerations.rs`) is a stateless utility scorer:
each offered option's score is a product of per-mille considerations with a compensation factor, then a seeded draw
in the top band. The considerations are: the ATUS hour curves (`Sociable`, `Rested`/`Restless`, `HungryHour`,
`WorkHour`, `ShopHour`, `LeisureHour`); `Lonely` (hours since last contact); `Familiarity` (named `Liking` before 2026-12-06, #686), `Regard` (relationships);
`Late`, `Departure`, `Unhurried` (agenda); `Dry` (weather); `Settled`; `Strictness` (a manager's penalty);
`Hungry`, `Sated`, `Tired`, `Wakeful`, `Pressure` (needs, two-process sleep); and `Attribute(i)` (an authored table
from one's own disclosed attribute value to a weight on one option). There is no goal, no desire that persists, and
no value system. Its rhythm acceptance AC-DLb-4 is a recorded FAIL, and all-motivated seats never eat (#600).

**(b) What changes over months, besides needs, money, inventory, relationships and memory.** Practically nothing.
Persona, job, wage, routine and every Interaction List parameter are fixed at genesis. The machinery for change
exists only for plain traits (`trait-changed` with cause, CORE_CONCEPTS §4.5 "Mutability"), and nothing uses it.
`mood`, `health`, skills growth and values are listed in CORE_CONCEPTS §4.2–4.3 but owned by no pack.

**(c) One Person changing another's work or life.** Yes, through a few facts:
`penalize` (manager) → `wage-deduction-due` → economy's `money-transferred` (`ARC-287`); an employee's absence →
less `items-produced` for the employer; `buy`, haggling (`price-proposed` …), `set-price`, `give` move goods and
money; `talk`, `invite`, `accept`/`decline-invitation` → `relationship-changed` (a decline costs −30 regard by
default); a posted notice (e.g. prices) informs every subscriber. There is no hiring, firing, promotion, lending,
persuasion that changes anyone's traits or opinions, or any change to another's routine.

**(d) Collective choice.** None. No vote, proposal or office exists. The Interaction List is one genesis fact
`<pack>-interactions-configured`; editing it is refused at resume as drift (MODULE_SPEC §4.2 "At run time"). The
**only precedent** for a run-time change of a pack's behaviour by another pack's fact is `economy`'s
`price_modifiers` (`ARC-88`): `economy` states its own `prices-adjusted`, caused by `happening-began`, with values
its own section declared in advance. VISION §7.2 already states the rule for institutions: "a law constrains other
Systems only through their own declared configuration and events". §4 below builds on exactly that.

## 2. Literature (what each source teaches us, not a claim of validity)

Verified against the arXiv/ACL abstract page unless marked *(secondary)* or *(known text, not re-read)*.

**Persona: static versus evolving.**
- Park et al., *Generative Agents*, UIST 2023, [arXiv 2304.03442](https://arxiv.org/abs/2304.03442): memory stream,
  retrieval = recency (decay 0.995/game hour) + importance + relevance, reflection when summed importance of recent
  events exceeds 150 (verified in the HTML full text). Reflections are memories, so the self-view changes; nothing
  bounds or versions it.
- Park et al. 2024, [arXiv 2411.10109](https://arxiv.org/abs/2411.10109): interview-grounded agents of 1,052 people;
  GSS accuracy 72.8 % combined vs 79.5 % human test-retest; no gain on incentivised economic games. Rich static
  grounding helps answers, not behaviour over time.
- Li et al., *Evolving Agents*, [arXiv 2404.02718](https://arxiv.org/abs/2404.02718): agents reflect on behaviour to
  form new traits that drive new behaviour; ten agents, several simulated days.
- Qi et al., *Dynamic Persona Coherence*, ACL 2026, [2026.acl-long.1336](https://aclanthology.org/2026.acl-long.1336/):
  separates time-invariant identity from history-dependent state in an L/M/S model (long-term identity, mid-term
  meaning/stress, short-term affect), with a critic and a drift suppressor. Its layers match §3 (i)–(iii).
- Drift: Li et al., COLM 2024, [arXiv 2402.10962](https://arxiv.org/abs/2402.10962): significant instruction drift
  within eight rounds, linked to attention decay. [arXiv 2412.00804](https://arxiv.org/abs/2412.00804): larger models
  drift more and personas did not stabilise them *(secondary: search abstract)*. Chuang et al.,
  [arXiv 2311.09618](https://arxiv.org/abs/2311.09618): LLM agents converge to scientific consensus unless prompted
  with confirmation bias. **The tension:** model inconsistency looks like change. MineWorld must tell them apart (§6).

**Motivation and needs.**
- Maslow 1943 *(known text)*. Critiques: Wahba & Bridwell 1976, *OBHP* 15(2) — partial support for a hierarchy
  *(secondary)*; Tay & Diener 2011, *JPSP* 101(2), 123 countries — needs predict well-being, order matters little
  *(secondary)*. Lesson: needs as a set yes, a fixed hierarchy no.
- Self-Determination Theory, Ryan & Deci 2000, *Am. Psych.* 55(1) *(known text)*: autonomy, competence,
  relatedness, no ordering.
- BDI, Rao & Georgeff 1995 *(known text)*: beliefs, desires, intentions (commitment); a controller-side structure.
- Theory of Planned Behavior, Ajzen 1991, *OBHDP* 50(2) *(known text)*: attitude + subjective norm + perceived
  control → intention.
- D2A, Wang et al., [arXiv 2412.06435](https://arxiv.org/abs/2412.06435): desire-driven activity choice (social
  interaction, personal fulfilment, self-care) "inspired by the Theory of Needs", in Concordia.
- Humanoid Agents, Wang et al., EMNLP demo 2023, [arXiv 2310.05418](https://arxiv.org/abs/2310.05418): basic needs
  (hunger, health, energy), emotion, closeness — the nearest analogue to our `needs` + `relationships`.
- AgentSociety, Piao et al., [arXiv 2502.08691](https://arxiv.org/abs/2502.08691) (>10k agents): emotions on six
  0–10 scales, Maslow-ordered needs reprioritised by events, attitudes 0–10 per topic, TPB-based plans; memory =
  static profile + dynamic status + event/perception streams (verified in HTML full text).
- Yan et al., [arXiv 2508.08726](https://arxiv.org/abs/2508.08726): motivation, action-planning and learning modules
  from Social Cognitive Theory; up to 75 % lower deviation from human data than baselines (their claim).
- MotiveBench, Yong et al., Findings ACL 2025, [arXiv 2506.13065](https://arxiv.org/abs/2506.13065): Maslow + Reiss
  profile; models weakest on "love & belonging", over-rational *(secondary: search abstract)*.

**Agent memory.**
- MemoryBank, Zhong et al., [arXiv 2305.10250](https://arxiv.org/abs/2305.10250): Ebbinghaus-style fading and
  reinforcement by elapsed time and significance — what `ARC-87` already does deterministically.
- MemGPT/Letta, Packer et al., [arXiv 2310.08560](https://arxiv.org/abs/2310.08560): OS-style memory tiers; the
  model pages its own context.
- A-MEM, Xu et al., NeurIPS 2025, [arXiv 2502.12110](https://arxiv.org/abs/2502.12110): Zettelkasten notes; a new
  memory may rewrite old notes' attributes (model-driven consolidation).
- Mem0, Chhikara et al., [arXiv 2504.19413](https://arxiv.org/abs/2504.19413): an LLM picks ADD/UPDATE/DELETE/NOOP
  per fact (verified in HTML). DELETE loses history — contrary to our forgotten-set rule.
- Zep/Graphiti, Rasmussen et al., [arXiv 2501.13956](https://arxiv.org/abs/2501.13956): bi-temporal edges
  (`t_valid`/`t_invalid` plus ingestion times); a contradiction **closes** the old fact instead of deleting it
  (verified in HTML). This is the belief-revision shape that fits INV-11.
- Surveys: *Memory in the Age of AI Agents* [arXiv 2512.13564](https://arxiv.org/abs/2512.13564); *From Human
  Memory to AI Memory* [arXiv 2504.15965](https://arxiv.org/abs/2504.15965) *(both secondary: abstracts only)*.
  Common taxonomy: episodic / semantic (consolidated) / procedural, plus a self-model.

**Person–institution interaction.**
- GovSim, Piatti et al., NeurIPS 2024, [arXiv 2404.16698](https://arxiv.org/abs/2404.16698): commons survival
  below 54 % for the best models; communication and universalisation reasoning help.
- Artificial Leviathan, Dai et al., [arXiv 2406.14373](https://arxiv.org/abs/2406.14373): agents with drives move
  from Hobbesian conflict to a social contract and a sovereign.
- AI Economist, Zheng et al., [arXiv 2004.13332](https://arxiv.org/abs/2004.13332): two-level RL, a planner sets
  taxes for learning workers — institution as a controller of parameters.
- LLM Voting, Yang et al., AIES 2024, [arXiv 2402.01766](https://arxiv.org/abs/2402.01766): LLM votes are less
  diverse than humans', sensitive to ballot method and option order; personas reduce some bias.
- Ostrom: Crawford & Ostrom 1995, *APSR* 89(3), the ADICO grammar (Attribute, Deontic, aIm, Condition, Or else)
  *(secondary for details)*; Ostrom 2005, *Understanding Institutional Diversity*: rules-in-use of seven types
  (position, boundary, choice, aggregation, information, payoff, scope) and three levels — operational,
  collective-choice, constitutional *(known text, not re-read)*. **Our vocabulary:** an Interaction List section is
  operational rules-in-use; a governance pack is a collective-choice arena; the world author is constitutional.

**Computational and analytical sociology.**
- Coleman 1990, *Foundations of Social Theory*: macro → micro → macro ("Coleman's boat") *(known text)*.
- Hedström 2005, *Dissecting the Social*: DBO — desires, beliefs, opportunities as the micro-foundation
  *(secondary)*. In MineWorld: O = the Observation's affordances (exists), B = controller memory (exists),
  D = the missing piece.
- Mechanism templates *(known texts)*: Schelling 1971 segregation; Granovetter 1978 thresholds; Axelrod 1997
  culture dissemination; Deffuant et al. 2000 / Hegselmann–Krause 2002 bounded confidence; Epstein & Axtell 1996
  Sugarscape. Each is a small deterministic update rule — exactly the shape of an extension-catalog entry.

## 3. Layers of interaction, mapped to contracts

| Layer | Meaning | Existing contracts | Gaps |
| --- | --- | --- | --- |
| L-A person ↔ person | meet, talk, invite, give, trade, haggle | `conversation`, `group-activity`, `item-transfer`, `economy`, `relationships` | influence on beliefs or dispositions; trust beyond `regard` |
| L-B person → others' life and work | one act changes another's outcomes | `penalize` → deduction; trade; regard; notices | hiring and firing, promotion, lending, care, reputation that others can read |
| L-C person ↔ institution | follow, use, change rules | Interaction List (fixed per run); happenings → `price_modifiers` | propose, vote, enact; offices; a run-time change of a pack parameter |

All three keep one rule: a Person acts by an ActionIntent; the owning System decides; the change is a fact.

## 4. The Person's inner model (proposal)

Four kinds of state, each with one home. "World truth" lives in a System Pack and the fact log; "subjective"
lives in the controller's memory home (INV-4).

| Kind | Examples | World-truth owner | Subjective counterpart | Update, rule controller | Update, LM controller |
| --- | --- | --- | --- | --- | --- |
| (i) stable authored traits | identity, `fixed` attributes, persona `summary`/`speech` | `attributes`, `persona` | — | never | never |
| (ii) slow dispositions, values, public stances | `evolving` attributes (Big Five, values), a persona revision, a stance on an issue | `attributes` (traits); `persona` (text, versioned); an issue-owning pack (stances) | beliefs about others, private opinions | a **development** pack proposes a change from counted facts by a catalog rule (e.g. threshold, bounded confidence); owner accepts, cites the cause | the seat may submit a bounded `revise-self` intent after reflection; the owner validates bounds, rate and fields |
| (iii) fast states | needs, mood | `needs` (catalog, §5); an optional `affect` pack | felt words | lazy levels from facts, as `needs` today | same facts; prompt shows owner's words |
| (iv) memory | L0 episodes; L1–L3 consolidated summaries; a **self-narrative** | none (biography is a derived view) | memory home (`ARC-59/87/109`) | structural summariser, deterministic | bounded reflection writes L3 self-narrative citing Event IDs; contradictions close old beliefs (Zep-style) |

Principles:

1. **Only (i)–(iii) are world truth, and only through owners.** A model never writes them; it may only submit an
   intent, as it already does for speech. A `revise-self` refused or absent leaves the Person unchanged.
2. **Every change is a fact with a cause** (INV-15): `trait-changed {because}` exists; `persona-revised {version,
   fields, because}` would be the persona equivalent. A Person's persona at instant t is a replay of these facts.
3. **Self-narrative is subjective; persona is truth.** The narrative is the seat's story about itself and may be
   wrong. It affects the world only through a `revise-self` intent the owner accepts.
4. **Belief revision closes, never deletes.** A superseded belief keeps its Event IDs and gets a closing citation,
   like the forgotten set (CORE_CONCEPTS §5.3). Mem0-style DELETE is not adopted.
5. **Determinism and no-model validity.** Rule and `motivated` worlds change dispositions only through a
   development pack's integer catalog rules from facts, so the run is byte-reproducible. LM reflection reaches the
   world only as intents → facts; replay reads facts and needs no model; reflection calls are recorded
   (`ARC-58` cassettes) and budgeted (`ARC-87` per-day call bound). Remove every model and dispositions still evolve
   by the rule path or stay fixed — both valid worlds.
6. **Controller replaceability (INV-1).** All world-truth layers survive a controller swap. Only the subjective
   memory belongs to a seat; a new controller starts from perception, as today.

## 5. Motivation as pluggable packs

**Needs become a catalog, not a hierarchy.** Today the set of needs is fixed in code: hunger (unitless or a kcal reserve, `ARC-370`) and tiredness. Proposal: `needs` reads a
**need declaration** as data — id, range, rise per hour awake/asleep, the facts that restore it and by how much
(it already restores from `items-consumed` and sleep facts), its words. A world can add `social` (restored by
`spoke`, `group-activity-ended`), `esteem` (by an upward `relationship-changed`, a paid `wage-due`), `autonomy`,
`competence`. Hunger and tiredness become the two default declarations, so existing worlds are byte-identical.
Code-level restoration rules (e.g. food energy, `ARC-370`) stay possible as extension-catalog entries (`ARC-62`).

**Controllers read needs generically.** `motivated` maps any disclosed need id to options through a data table
(need → option → response curve), as `Attribute(i)` does today, instead of named enum variants. No ordering exists in
`needs`. **Prepotency** (Maslow's "lower needs first") is a controller parameter, not a pack rule.

**Desire is the missing D of DBO.** Optional: a goal or desire is controller-side state (BDI intention) or, when a
mechanism must see it (e.g. "applies for a job"), an intent to the owning pack. No `goals` world pack is proposed.

**The same slots express several theories:**

| Theory | needs catalog | controller parameters | dispositions (ii) |
| --- | --- | --- | --- |
| Maslow | physiological, safety, belonging, esteem | prepotency order on | — |
| SDT | autonomy, competence, relatedness | no order; weights | development rule: satisfaction → trait |
| DBO / TPB | desires as needs | B = memory, O = affordances; subjective norm = relationship-weighted stances | attitude = stance |
| Humanoid Agents / AgentSociety | hunger, energy, health + emotions | needs-reprioritising curves | mood via `affect` |

None is privileged; each is a composition (`overall.md` I-RU-2).

## 6. Institutions people can change

**Smallest mechanism.** A `governance`-like System Pack owns proposals, ballots and enacted provisions. It
provides `propose`, `vote`. (An Organization seat could later propose, as `ARC-88`'s WE-b director, a Controller Pack, only proposes happenings; nothing closes a vote but its time.) It emits
`provision-enacted {provision}` and `provision-repealed {provision}`. It knows nothing about wages or prices.

The **owner** pack declares, in its own Interaction List section, entries conditioned on a provision — the same
shape as `price_modifiers: [{ during: market-day, … }]`:

```yaml
# configure/employment.yaml
parameters:
  - { deduction_enabled: false }
  - { while: provision.lateness-fines, deduction_enabled: true, per_late_minute: 5 }
```

On `provision-enacted`, `employment` states its own `parameters-adjusted`, caused by that fact, and applies the
pre-declared entry within its own bounds. Single ownership holds: governance owns the decision; employment owns
the rule. No pack writes another's state, and the kernel learns no word.

**What a world author fixes** (Ostrom's constitutional level): which provisions exist, which pack values each sets,
and the aggregation rule (majority, quorum, who may vote — `rules` with classes). A provision whose values are
**free** (voters choose a number) is a later extension: the provision carries a value, the owner checks it against
its declared bound and refuses outside it.

**Gaps to close first:** an owner pack's conditional entries keyed to a non-happening fact (generalise
`ARC-88`'s `during:`); the dependency direction (how `employment` hears `governance` with a types-only crate link and no system dependency, as `economy`
hears `happenings`); resume semantics (enacted provisions are facts, so resume equality holds; the *section* is
unchanged, so it is not drift).

## 7. Deliberately not proposed

- No claim that any needs set, development rule or LM reflection is psychologically valid (S-3). Our defaults cite
  sources; validity is the researcher's.
- No Maslow hierarchy, Big Five dynamics, or emotion model in any pack's code.
- No model writing world state; no memory DELETE; no persona held in operator configuration.
- No kernel change; no new CORE_CONCEPTS term until a contract must name one (`provision`, `stance` would be pack
  vocabulary).
- No goals/BDI world pack; no political system beyond propose–vote–enact.

**Drift versus intended change.** Intended change is a versioned fact (`trait-changed`, `persona-revised`) with a
cause; everything else an LM says that contradicts the current persona version is drift. A tool can then report
(1) the persona timeline with causes, and (2) behaviour-versus-version divergence per seat — a drift indicator the
researcher interprets. The world never "absorbs" drift silently.

## 8. Staged path

| Stage | When | Content | Size |
| --- | --- | --- | --- |
| P-0 | now | this document; operator rulings (§9.1) | doc |
| P-1 | **first after MVP-0A** (ruling §9.1) | **governance minimum**: propose/vote/enact + one owner (`employment` deductions) with entries that apply while a provision is in force; Market Town variant "vote on lateness fines" | 2–3 PRs, one ARC |
| P-2 | after P-1 | **needs catalog** in `needs` (two defaults, byte-identical) + `motivated` reads needs generically; one world adds `social` | 1–2 PRs |
| P-3 | after P-2 | **development** pack: catalog rules proposing `trait-changed` from facts (threshold, bounded confidence); `persona-revised` | 2 PRs |
| P-4 | long-term | LM reflection → self-narrative (L3), `revise-self` intent, belief closing; `affect` pack; stances and opinion dynamics; offices, elections, free-valued provisions | effort-sized |

Stage names in §§4–7 and §9's table use the original numbering (governance was "P-2", the needs catalog "P-1");
the table above is authoritative for order.

## 9. Questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-PM-1 | Accept the four-kind inner model (§4), with world truth only through owners and every change a caused fact? | **Yes.** It is today's INV-4/INV-15 applied to persona. |
| Q-PM-2 | Needs as a declared catalog with no built-in hierarchy (§5)? | **Yes.** Maslow and SDT become compositions; prepotency is a controller parameter. |
| Q-PM-3 | May an LM seat change its own persona/traits via a bounded `revise-self` intent? | **Yes, later (P-4), off by default**, bounded by fields, bytes and rate, recorded. |
| Q-PM-4 | Governance by pre-declared provisions in the owner's section (§6), free values later? | **Yes.** Smallest change; mirrors `ARC-88`. |
| Q-PM-5 | First step after MVP-0A: needs catalog (P-1) or governance (P-2)? | **P-1 first**: smaller, fixes the "motivation" gap and #600's neighbourhood; P-2 next. **Ruled otherwise: governance first (§9.1).** |
| Q-PM-6 | Opinions/stances: world truth in an issue-owning pack, or only controller memory? | **Both, split:** stances that a mechanism reads (votes) are world truth; private beliefs stay subjective. |
| Q-PM-7 | Should a drift report (§7) be part of `overall.md`'s export (RU-3)? | **Yes, as one export table**, no judgement attached. |
| Q-PM-8 | Mood: an `affect` pack now, or wait? | **Wait** until a mechanism or study reads it (P-4). |

### 9.1 Operator ruling, 2026-12-06

The operator ruled ("我觉得都按照你的建议", "I think all as you recommended"): **Q-PM-1 … Q-PM-8 are answered as
recommended**, with one change, proposed by the primary coordinator and accepted by the operator:

- **Q-PM-5 is reversed: governance comes first.** The minimal "vote on lateness fines" becomes the first step after
  MVP-0A, ahead of the needs catalog, because it is the first demonstration whose outcome arises from interaction
  between people and with an institution. §8's table reflects the new order.

*Terminology (2026-12-06, red-team H1):* the governance concept is a **Provision**, not a "measure", because
`overall.md` (#667) uses *measure* for a researcher's measurement. Its PR design (`pr-gov-a-provisions.md`) and the ontology it instantiates (`social-framework.md`) are drafted in a
follow-up PR.
