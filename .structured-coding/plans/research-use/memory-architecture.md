# Agent memory architecture: audit, literature, target layers

**Lifecycle:** `AGREED DIRECTION` (operator ruling 2026-12-06, §9.1; drafted 2026-12-05). This is direction, not a design.
Each stage of §8 still needs its own PR design and its own `DESIGN FROZEN` approval before any code.
**Siblings:** [`person-model.md`](person-model.md) (PR #673, agreed direction 2026-12-06) owns the four kinds of inner
state and how dispositions change; `social-framework.md` (drafted on `docs/plan-social-framework`) owns Inner state,
Issue, Stance, Agreement and update functions as CORE_CONCEPTS text. This document owns **the depth of kind (iv),
subjective memory**, and the path from memory to a proposed change. It does not restate either sibling.
**Audit base:** `origin/main @ 90fba8b03` (2026-12-05), plus open PR #565 (`mvp0/pr-dialogue-b`) where marked `[#565]`.
**Operator (2026-12-06, translated):** "Before LLMs we could only simulate with simple mathematical models. Now agents,
as long as they have the right memory mechanism, make real social simulation genuinely possible." Earlier: "People
change over time with events and ideas; how do we dynamically update long-term memory and long-term persona?"
**Binding:** [`CLAUDE.md`](../../../CLAUDE.md); [`CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) §5 and INV-4,
INV-11, INV-13, INV-15; `ARC-59`, `ARC-87`, `ARC-98`, `ARC-100`, `ARC-109`, `ARC-152`, `DEP-37`, `DEP-58`;
[`REUSE_POLICY.md`](../../../docs/REUSE_POLICY.md). **Scope rule:** the platform provides structure, provenance and
measurement. It claims no psychological validity; every cognitive-science source below is a design lens, not a
promise that a seat behaves like a person.

---

## 1. Audit: what MineWorld remembers today

### 1.1 The data model (`cognition/lm-controller/src/mineworld_cognition/`)

| Unit | Table (schema 6, `memory/home/schema.py`) | Content | Provenance |
| --- | --- | --- | --- |
| fact envelope | `fact`, `fact_who` | perspective-free envelope of a perceived fact, once per home (`ARC-98`, `ARC-109`) | its `EventId`, digest-verified |
| L0 record | `access` (+ FTS5 `access_text`) | per seat: `gist`, `salience` (`notable`/`ambient`), `mine`, base `importance` 0…1000 | the fact's `EventId` |
| payload anchors | `access_anchor` | places, items, organizations a fact names (S28-d) | per held fact |
| L1 episode | `episodes`, `episode_who` | maximal run at one place, one day, gaps ≤ 1 800 s (`compress/episodes.py`); structural `text`, optional `prose` | `[first, last]` range |
| L2 chapter | `chapters`, `chapter_ranges` | one per simulated week of closed episodes (`compress/chapters.py`) | stored ranges |
| L3 stable fact | `stable` | per counterpart: first/last met, `times_met`, `exchanges`, relationship `level` + the fact that set it | `first`, `last`, `level_event` |
| scope rows | `<scope>_known` | `place`/`item` scopes: per anchor `first`, `last`, `count`, capped `anchors_max` (`memory/scopes/anchored.py`) | newest anchored fact |
| forgotten set | `forgotten` | ≤ 256 sorted disjoint ranges + watermark, each with day and policy that forgot it (S28-b) | ranges over the seat's perceived ids |
| pass log | `retention_passes` | kept/merged/dropped/forced, bytes before/after, model vs fallback decisions | per pass |
| names | `names` | how this seat names an entity | `source_key` |

Every summary line is text plus a citation (`memory/records.py` `Citation`: sorted disjoint Event ID ranges over the
seat's **perceived** sequence). A model may add `prose` beside a summary; it never writes, adds or drops a citation
(`compress/model_summarizer.py`, P4-1). There is **no** table for propositions ("Vera's bag is at the library"),
beliefs, intentions or a self-narrative.

### 1.2 Write, forget, retrieve, restart

- **Written when.** Ingestion (`memory/ingest.py`) takes only the seat's `perceived` stream (INV-13), ascending,
  in one transaction per batch: L0 rows, roll-up of episodes and stable facts, chapters when a week is past, cursor.
  Base importance is a per-event-type table in the renderers (`memory/render/*`), fixed at ingest.
- **Forgotten how** (`ARC-87`, `memory/retention/`, `forgetting/`). Once per simulated day, and early when the seat
  view nears its bound (20 MiB per person by default, raisable), a pure policy sees frozen `MemoryItem`s with
  **host-computed importance** (base + reinforcement `min(200, 2 × exchanges)` with the item's counterparts, cap 1000;
  stable facts `exchanges + 10 × times_met`) and **event-time recency** (`now − last_at`, never time of retrieval).
  It returns keep/merge/drop; the host validates and executes, then applies its own backstop ladder (`bound.py`).
  Default `consolidate`: L0 merges into its episode after `l0_hours = 0` (exact wording lives one day), episodes
  merge into chapters after 8 weeks, chapters drop after 5 years unless they hold a stable fact's founding moment;
  **keepsakes**: the first exchanges per counterpart stay verbatim (`pr-p6c-fgd`). Alternatives: `decay`
  (half-life or hyperbolic), `importance-recency-cap` (Generative Agents' score in integers, seeded tie key),
  `lm-summarise` (a model writes one sentence and a 1–10 importance per group, ≤ `calls_per_sim_day` 4, fallback to
  `consolidate` recorded). Dropped units join the forgotten set; the truth stays in the save (`mineworld perceived`).
- **Retrieved for a decision** (`memory/retrieve.py`). Query = world time, the counterpart speaking, the trigger's
  words, anchors present. Sections in order, each with line and byte budgets: `with` (our exchanges: the first 2 and
  the newest, 6 lines/1 000 B), `L3` (most-met people, 16/1 600), `L2` (newest weeks, 4/800), `L1` (episodes with the
  counterpart, then FTS5 matches ranked by distinct terms matched, recency, first id; 8/1 600), `L0` (notable records
  of the last 86 400 s, 48/1 000); optional `place`/`item` scope sections. Integers only, `bm25()` never read; every
  line ≤ 160 B; the section ≤ 6 000 B whatever the age (`AC-10`). Triggers (`controller/triggers.py`): T1 spoken to,
  T3 a remembered person arrives (cooldown), `complaint`, `upcoming` (a punctual agenda part is near).
- **Citations from the model** `[#565]`. Amendment A2′: the model sees lines **without** tokens and answers recalls
  as quotes; `MemorySection.quoted` resolves a quote deterministically to exactly one shown line, else rejects it.
  §11.20: a quote of my own earlier line is traced through that line's recorded recalls (`SaidFrom`, rebuilt from
  the decision log, capped at 4 096 entries, depth 3, cycle guard) back to another person's line.
- **Survives a restart.** The home file (`<store>/<instance>/memory.sqlite`, never in the save), cursor, every table,
  the creation marker (`ARC-152`) that tells a resumed home from a replay-rebuilt one, and `[#565]` `SaidFrom` from the
  log. Lost: the pending trigger slot and the greeted set (process memory).
- **Deterministic and replayable.** The home is a pure function of the perceived stream and the policy: a rebuild
  from a null cursor is byte-identical (I-S28-5, sampled at 300 days by S28-g S-5); sharing is invisible (C-1).
  **Model-dependent:** speech and its recalls (resolution is deterministic), optional `prose` (validated, citation-
  neutral), `lm-summarise` decisions (replayable only from cassettes; difference visible without them).
- **Inspection** (`inspect/cli.py`, S28-e). `mineworld-memory inspect HOME --seat S recall --at T --trace` prints what
  a consult would read and traces every line to its facts; `access [--event]` explains any id as held, covered,
  forgotten (with policy and day), never-perceived or `incoherent`; `forgotten`; `bytes`; `export`/`import`.

### 1.3 What rule and motivated controllers remember

They have **no memory home**. `rule` keeps one fact: which utterance it answered (`rule-controller/src/lib.rs`). Its
"I remember you. You said …" reply reads `ConversationHistory`, a System-owned projection of `spoke` disclosed only
to its holder (`systems/conversation`, `remembered` 32 lines, `forget_after_days`). `relationships` owns
familiarity, regard, exchanges and activities per counterpart, with `DecayCurve`s and a 150-acquaintance cap: a
reduced, replay-exact memory (CORE_CONCEPTS §5.3 "System-owned person state"). `motivated` reads these through
considerations (`Familiarity` — named `Liking` before 2026-12-06 —, `Regard`, `Lonely`) and is stateless between consults. Rule relays nest quotes so content
dies in about two hops (`social-framework.md` G-SF-2).

### 1.4 Gates and figures

| Gate / figure | Value | Source |
| --- | --- | --- |
| Unretained P4 store, one seat, 100 café days | 19 521 536 B ≈ 195 KB per seat-day | `pr-s10-p4-memory.md` R-P4-4 |
| Perceived rate | ≈ 1 241 facts per person-day (Alice, 100 days) | `pr-s28g-scale-gates.md` G-8 |
| Shared home vs per-seat stores, 12 seats, before retention | 0.257 (target ≤ 0.30) | `pr-s28a-memory-home.md` AC-a-9 |
| Scale gates (nightly, 3 OS) | 12 × 300 days and 100 × 300 days (tiled town): every seat view ≤ bound at every pass, file ≤ physical × `K_FILE` + 8 MiB (`K_FILE` 3.95 provisional), RSS bound, sampled rebuild identical, C-7 (every id held, merged or forgotten) and C-8 (from day 8, L2 non-empty and L3 lists most-met people) at 300 days | S28-g; `tests/test_memory_scale.py` |
| 100 × 300 days | ≈ 37 M perceived facts, ≈ 20 GB wire JSON | S28-g F-S28g-2 |
| Correction and attribution `[#565]` | rubric (a)–(f): after a restart the reply names the corrected place, the original code, not the superseded place, and (e) cites both source lines. Gates 1–8 FAIL or INCONCLUSIVE on (e) with `qwen3.5:4b` (the model cited the trigger, then the line that *mentions* the code instead of the one that *states* it); **gate 9 PASS** with `qwen3.5:9b`, one source reached only through the §11.20 trace; red team PASS | `pr-playable-dialogue-memory.md` §§11.9–11.25 on `mvp0/pr-dialogue-b` |

**Per-seat cost per world day.** Storage: ≈ 195 KB unretained (schema 3), ≈ 0.26 of that shared, bounded at
20 MiB per person for life. Memory needs **zero** model calls. Optional: `lm-summarise` ≤ 4 calls per simulated day;
`embellish` one call per closed episode or chapter (off by default). Consults are trigger-driven; the memory part is
≤ 6 000 B (a gate prompt of 5 863 characters was 2 000 input tokens). Budgets are keyed on **wall** time
(`budget.py`: 20 calls per wall hour, 30 000 tokens per wall day), so the cost per **world** day is undefined in a
fast headless run: a 300-day research run is starved into fallback. That is gap G-11.

### 1.5 Gaps

| Id | Gap | Evidence |
| --- | --- | --- |
| G-1 | No propositions and no revision: a correction exists only as a newer line beside the older one; the model must reconcile them every time | gates 1–9; §1.1 |
| G-2 | **Content dies before it is understood:** `consolidate` merges L0 into structural episode text after one day, keeping only keepsakes. "What Bob told me last week" is gone unless it was a first exchange. Nothing extracts meaning before merging, which is the job consolidation does in CLS theory | `forgetting/consolidate.py` |
| G-3 | Attribution is the model's side task; own-line provenance lives in a rotating log capped at 4 096 | §11.9.1 root cause; `SaidFrom` |
| G-4 | No source type: "I saw", "Bob told me", "I inferred" are indistinguishable (source monitoring) | `L0Record` |
| G-5 | No self-narrative; persona is static at genesis | `systems/persona`; `person-model.md` §1 |
| G-6 | No prospective memory in cognition: promises said in speech are not kept as intentions; only world agendas exist | `triggers.py` `upcoming` |
| G-7 | Importance is structural by kind; no affective salience, no surprise | `render/*` |
| G-8 | Retrieval is lexical + counterpart + anchors; no associative links between memories | `retrieve.py` |
| G-9 | Social memory is storage sharing only; no told-by chain, no reputation, no collective-memory measure | `ARC-98` "shared storage is not shared knowledge" |
| G-10 | Gates check structure (bounds, coherence, determinism), not semantic quality over long horizons except one bounded live gate | §1.4 |
| G-11 | Model budgets keyed on wall time, not world time | `budget.py` |

## 2. Literature (V = checked against the abstract, paper or official page on 2026-12-05; S = secondary)

**Cognitive science, used as design lenses.**
- Atkinson & Shiffrin 1968, [doi:10.1016/S0079-7421(08)60422-3](https://doi.org/10.1016/S0079-7421(08)60422-3) (V-DOI):
  sensory → short-term → long-term with control processes. Maps onto perceived stream → working context → home.
- Baddeley & Hitch 1974, [doi:10.1016/S0079-7421(08)60452-1](https://doi.org/10.1016/S0079-7421(08)60452-1) (V-DOI);
  Baddeley 2000, episodic buffer, [doi:10.1016/S1364-6613(00)01538-2](https://doi.org/10.1016/S1364-6613(00)01538-2) (S):
  a capacity-limited buffer binding working and long-term memory, which is our 6 000 B section.
- Tulving 1972, "Episodic and semantic memory" (S): time- and place-tagged experience vs general knowledge. L0–L2
  are episodic; L3 is a thin semantic layer; propositions are missing (G-1).
- McClelland, McNaughton & O'Reilly 1995, [doi:10.1037/0033-295X.102.3.419](https://doi.org/10.1037/0033-295X.102.3.419)
  (S): complementary learning systems, a fast episodic store consolidated slowly into structured knowledge by replay.
  This is the missing step before merging (G-2).
- Ebbinghaus 1885; Murre & Dros 2015, [doi:10.1371/journal.pone.0120644](https://doi.org/10.1371/journal.pone.0120644)
  (S): forgetting curves, already in `decay`. Underwood 1957, [doi:10.1037/h0044616](https://doi.org/10.1037/h0044616)
  (S): interference, not decay, explains most forgetting, so similar memories compete. This argues for closing
  superseded beliefs explicitly.
- Bartlett 1932, *Remembering* (S): recall is reconstruction toward schemas. Loftus & Palmer 1974,
  [doi:10.1016/S0022-5371(74)80011-3](https://doi.org/10.1016/S0022-5371(74)80011-3) (S): information given after
  the event alters the memory. Together they say a model summary is a reconstruction, never a record, so citations
  must remain the authority.
- Johnson, Hashtroudi & Lindsay 1993, source monitoring, [doi:10.1037/0033-2909.114.1.3](https://doi.org/10.1037/0033-2909.114.1.3)
  (S): people infer a memory's origin from its qualities and misattribute it. This is exactly gate 8's failure.
  Our answer is to record the source structurally, not to infer it (G-3, G-4).
- Brown & Kulik 1977, [doi:10.1016/0010-0277(77)90018-X](https://doi.org/10.1016/0010-0277(77)90018-X); Talarico &
  Rubin 2003, [doi:10.1111/1467-9280.02453](https://doi.org/10.1111/1467-9280.02453) (S): emotion raises confidence and
  vividness, not accuracy. Salience may protect retention (G-7) but must not raise trust in a belief.
- Conway & Pleydell-Pearce 2000, self-memory system, [doi:10.1037/0033-295X.107.2.261](https://doi.org/10.1037/0033-295X.107.2.261)
  (S): autobiographical memory is built on demand from lifetime periods → general events → event-specific knowledge,
  filtered by the working self's goals. That is our L2 → L1 → L0 hierarchy plus a missing goal filter (prospective
  memory, §3 M5).
- McAdams 2001, [doi:10.1037/1089-2680.5.2.100](https://doi.org/10.1037/1089-2680.5.2.100) (V-DOI): identity is an
  evolving internalized life story. That is the self-narrative layer M4.
- Wegner 1987, transactive memory, [doi:10.1007/978-1-4612-4634-3_9](https://doi.org/10.1007/978-1-4612-4634-3_9) (S):
  a group keeps a directory of who knows what. Halbwachs 1925/1950, *On Collective Memory* (1992 tr.) (S): individual
  memory is held within social frameworks. Both feed §5.

**LLM agent memory.**
- Generative Agents, Park et al. 2023, [arXiv 2304.03442](https://arxiv.org/abs/2304.03442) (V): memory stream; score
  = recency (0.995 per game hour **since last retrieval**) + LLM-rated importance + embedding relevance; reflection
  when summed importance > 150; plans. `ARC-87` deliberately chose event-time recency and host importance instead,
  because retrieval-time recency makes the store depend on what was asked.
- MemGPT, Packer et al. 2023, [arXiv 2310.08560](https://arxiv.org/abs/2310.08560) (V), and Letta (Apache-2.0; core
  memory blocks with label, value and limit that are always in context; background "sleep-time"/"Dreaming"
  consolidation; docs read 2026-12-05) (V): the model pages its own context and edits blocks.
- MemoryBank, Zhong et al. 2023, [arXiv 2305.10250](https://arxiv.org/abs/2305.10250) (V): Ebbinghaus decay and
  reinforcement, which `decay` already implements deterministically.
- A-MEM, Xu et al. 2025, [arXiv 2502.12110](https://arxiv.org/abs/2502.12110) (V): Zettelkasten notes linked to related
  notes; a new note may rewrite old ones. We adopt the links, not the rewriting.
- Mem0/Mem0g, Chhikara et al. 2025, [arXiv 2504.19413](https://arxiv.org/abs/2504.19413) (V): an LLM picks ADD / UPDATE /
  DELETE / NOOP per extracted fact. On LoCoMo, J = 66.9/68.4 vs full context 72.9, with > 90 % fewer tokens.
  DELETE loses history, contrary to INV-11 and the forgotten set.
- Zep/Graphiti, Rasmussen et al. 2025, [arXiv 2501.13956](https://arxiv.org/abs/2501.13956) (V): a bi-temporal graph.
  Each edge has `t_valid`/`t_invalid` in event time and created/expired in ingestion time; a contradiction
  **invalidates**, never deletes; the episode subgraph is kept non-lossy beside the semantic one. This is the belief
  shape adopted in §3.
- HippoRAG, Gutiérrez et al. 2024, [arXiv 2405.14831](https://arxiv.org/abs/2405.14831), and HippoRAG 2,
  [arXiv 2502.14802](https://arxiv.org/abs/2502.14802) (V): an index graph plus Personalized PageRank for multi-hop
  recall. A candidate later for G-8. RAPTOR, Sarthi et al. 2024, [arXiv 2401.18059](https://arxiv.org/abs/2401.18059)
  (V): a recursive summary tree. Our L0→L1→L2 tree is the time-ordered, model-free variant.
- CoALA, Sumers et al. 2023, [arXiv 2309.02427](https://arxiv.org/abs/2309.02427) (V; memory split S): working,
  episodic, semantic and procedural memory, with internal actions (retrieve, reason, learn) apart from external ones.
  Our layers follow it, and "learn" is the bounded write of §3.
- Reflexion, Shinn et al. 2023, [arXiv 2303.11366](https://arxiv.org/abs/2303.11366) (V): stored verbal self-reflection.
  Dixit et al. 2026, [arXiv 2605.29463](https://arxiv.org/abs/2605.29463) (V): reflexive agents store confident wrong
  beliefs and act on them, and programmatic signals reduce this. Reflection therefore needs citations and closure.
- Sleep-time compute, Lin et al. 2025, [arXiv 2504.13171](https://arxiv.org/abs/2504.13171) (V): offline inference
  before queries arrive cuts test-time compute about 5×. Our daily retention pass is the natural sleep-time slot.
- AgentSociety, Piao et al. 2025, [arXiv 2502.08691](https://arxiv.org/abs/2502.08691) (V): profile + status + stream
  memory (an event flow and a perception flow of thoughts and attitudes, linked to events). Concordia, Vezhnevets et
  al. 2023, [arXiv 2312.03664](https://arxiv.org/abs/2312.03664) (V): associative memory components; a Game Master
  decides outcomes, which is our System Packs' role.
- Surveys: Zhang et al. 2024, [arXiv 2404.13501](https://arxiv.org/abs/2404.13501) (V); Hu et al., *Memory in the Age
  of AI Agents*, [arXiv 2512.13564](https://arxiv.org/abs/2512.13564) (V: forms, functions, dynamics); Du 2026,
  [arXiv 2603.07670](https://arxiv.org/abs/2603.07670) (V).

**Evaluation and failure modes.** LoCoMo, Maharana et al. 2024, [arXiv 2402.17753](https://arxiv.org/abs/2402.17753)
(V): about 300 turns over up to 35 sessions. LongMemEval, Wu et al. 2024, [arXiv 2410.10813](https://arxiv.org/abs/2410.10813)
(V): extraction, multi-session reasoning, temporal reasoning, **knowledge updates**, **abstention**. MemoryAgentBench,
Hu et al. 2025, [arXiv 2507.05257](https://arxiv.org/abs/2507.05257) (V): adds selective forgetting. HaluMem, Chen et
al. 2025, [arXiv 2511.03506](https://arxiv.org/abs/2511.03506) (V): hallucinations arise in extraction and update and
carry into answers. Homogenization: Chuang et al. 2023, [arXiv 2311.09618](https://arxiv.org/abs/2311.09618) (V),
agents converge on consensus; Wang et al. 2024, [arXiv 2402.01908](https://arxiv.org/abs/2402.01908) (V), groups
flattened; Xiao et al. 2026, [arXiv 2604.24698](https://arxiv.org/abs/2604.24698) (V), persona collapse. **No
benchmark was found for source attribution or belief consistency in long-horizon multi-agent simulation.** §6
therefore defines its own checks, in our gate style.

## 3. Target model of a Person's subjective memory

Principles, all inherited: world truth ≠ subjective memory (INV-4); perception is the only access right (`ARC-98`,
INV-13); every stored unit cites Event IDs, and forgetting or revision **closes** rather than deletes; the host
derives everything deterministically and a model may only **propose** under a budget, with every call recorded
(`ARC-58` cassettes), so replay needs no model and a world with every model removed stays valid; a layer is a memory
scope over `SeatView` (`ARC-100`), not a new framework.

| Layer | Today | Writer | Bound | Evaluation |
| --- | --- | --- | --- | --- |
| **M0 Working context**: the consult's situation + memory section | **exists** (`retrieve.py`, scopes) | host, deterministic | 6 000 B; 160 B per line | goldens, `recall --trace`, `AC-10` |
| **M1 Episodic store**: L0 records, L1 episodes, L2 chapters, forgotten set | **exists** | host; optional model `prose` and `lm-summarise` (budgeted, fallback recorded) | 20 MiB per person; ≤ 256 forgotten ranges | C-7, C-8, scale gates, rebuild identity |
| **M1′ Source type** on each held fact: `witnessed` / `told-by <speaker>` / `read` (notice) / `mine` | **partly** (`mine`, `fact_who` roles) | host, from the envelope and typed payload | one column | attribution checks E-1 |
| **M2 Beliefs** about people, places, items, institutions: `(subject, slot, value, source type, cites, valid_from, closed_by, closed_at)` | **missing** (L3 and anchor counts are the seed) | (a) host extractors per event type, deterministic; (b) model-proposed from speech, quote-anchored, budgeted | per-seat row cap; closed rows age out by policy into the forgotten set | E-1 … E-4 |
| **M3 Person models**: what I believe of each person (traits I ascribe, trust, what they know, what they said of themselves) | **partly**: L3 stable facts, `with` keepsakes; world-truth regard is `relationships`' | M2 rows with `subject = person` + L3 counters | inside M2's cap; 1 summary line per person in M0 | E-2, transactive probes |
| **M4 Self-narrative**: a short versioned story citing episodes and beliefs | **missing** | model under a per-day budget, at the daily pass (sleep-time); a deterministic template otherwise | ≤ N lines × 160 B; versions closed, not deleted | E-4 drift report; citation validity |
| **M5 Prospective memory**: intentions, promises, plans `(what, to whom, due, cites, status)`, closed by a fact | **missing** in cognition; world obligations exist (agenda, shifts, accepted invitations) | host for world-backed ones (read from disclosures); model-proposed from my own `spoke` lines, quote-anchored | open-intention cap; expiry closes | E-5 kept/broken/expired accounting |

Design notes per layer:

- **M2 is the core addition.** It follows Graphiti's shape inside our SQLite home. A new belief on an open `(subject,
  slot)` closes the old one with `closed_by` = the Event ID that caused it; history stays queryable ("on day 12 I
  believed X, until #501 told me Y"). A belief cites the held facts it rests on. When every cited fact has been
  forgotten, the belief survives as semantic memory, marked `sources-forgotten`, and the forgotten set still
  resolves them (Q-MA-4). **Slots** are a closed vocabulary declared in the scope's parameters (`location`,
  `price-of`, `works-at`, `said-about`, `told-me`, …), so contradiction is a key collision, not a model judgment.
- **Extraction before merging (G-2)** is the consolidation step: at the daily pass, *before* `consolidate` merges
  L0, extractors turn the day's records into M2 rows. Host extractors are per event type, beside today's renderers
  (`memory/render/economy.py` etc.), so no new knowledge of pack vocabulary enters the scope interface.
  Model-proposed beliefs (what someone *said*) reuse the A2′ mechanism: each proposal carries a quote that must
  resolve to exactly one held `spoke` line, which becomes its citation; otherwise it is rejected and counted.
- **Retrieval** gains a `beliefs` section: open beliefs about the counterpart and the trigger's subjects, newest
  `valid_from` first. A belief closed within the last day is shown as "no longer: …", which states the correction
  rather than asking the model to infer it.
- **Own-line provenance (G-3).** Move `SaidFrom` from the rotating log into the home: one row per accepted line of
  mine with the recalls its consult resolved. It survives rotation, rebuilds from cassettes, and is bounded by
  retention like L0.
- **Associative links (G-8)** are A-MEM's idea in deterministic form: shared counterpart, place, anchor or belief
  subject is already a join. An embedding scope waits for evidence from E-3 (`DEP-58` "revisit").
- **Salience (G-7).** An integer `surprise` bonus may join host importance when a fact contradicts an open belief.
  It is never a confidence boost (Talarico & Rubin).

## 4. How memory drives change

```text
perceived facts ─► M1 episodes ─► daily pass: extract M2 beliefs ─► reflection (model, budgeted, recorded)
                                                                     │  proposes, citing beliefs/episodes
                                                                     ▼
            M4 self-narrative (subjective, versioned)  ──►  ActionIntent `revise-self` / stance change
                                                                     │  cause = Event IDs the actor perceived
                                                                     ▼
                         owning System Pack (persona, attributes, Issue owner) validates bounds, rate, fields,
                         and that every cited Event ID is in the actor's perceived set ─► `persona-revised` /
                         `trait-changed {because}` fact, or a refusal. The world changes only here.
```

- The owner can check perception: the server computes who perceived each fact, so "the cause must be something you
  perceived" is enforced by the owner, not trusted from cognition. A refused or absent proposal changes nothing.
- **Trigger for reflection:** the daily pass, when the integer sum of the day's new M2 importance exceeds a threshold
  (Generative Agents' 150, in our scale), at most `reflections_per_sim_day` (default 1).
- **Rule and motivated controllers** have no memory home and need none. Their analogue is world-side: a development
  pack's update functions (`social-framework.md` §7: threshold, bounded confidence, decay) over facts the person took
  part in. These are System-owned reductions like `relationships`, replay-exact and free. That pack is the
  deterministic, cheaper substitute for M2 → M4 → proposal, and a world with every model removed still changes.
  Optionally, `motivated` gains considerations over disclosed counters (for example, broken promises toward me
  counted by an Agreement pack). It never gains a private store, because that would be a second account of history.

## 5. Social memory

- **What is shared is facts, never memory.** Gossip is a `spoke` fact. The hearer's M1′ source type becomes
  `told-by <speaker>`, and an M2 belief the hearer forms is `(subject = third party, slot, value, source = told-by
  speaker, cites = that spoke)`. The chain stops at the utterance: the hearer cannot see the speaker's sources
  (INV-13). This is source monitoring by construction.
- **Rumor and diffusion trees are an analyst view, not an agent capability.** Offline, a tool joins all seats'
  `SaidFrom` rows and beliefs by Event ID: who told whom, what mutated, and how many hops until content died (the
  same measure as G-SF-2). This is exported for research (`overall.md` exports), and no seat reads it.
- **Reputation:** if a mechanism reads it (hiring, voting), it is world truth in a System Pack, built from public
  facts and perceived through disclosures or notices. Otherwise it is the hearer's aggregate of M2 `said-about` beliefs
  across sources, which is subjective and may differ per person.
- **Transactive memory:** M3 slot `knows-about <topic>`, formed when someone shows knowledge in a perceived fact.
  Retrieval may suggest "ask Bob". Nothing grants access to Bob's memory.
- **Collective memory of events:** public happenings and notices are stored once per home (`ARC-98`) but held per
  person. A measure (analyst side) gives, for an event E over time, the fraction of persons who hold, merged, forgot
  or believe something about E, and how their beliefs differ (Halbwachs' frameworks become measurable as
  divergence between groups).

## 6. Evaluation: gates for memory quality over hundreds of world days

Same style as C-1 … C-8 and S28-g: each check is a named deterministic test on a scripted backend in per-PR CI at 30
days, and nightly at 300 days on sampled seats. Live-model numbers are **reported**, never gated, inside bounded
operator runs such as the `[#565]` rubric.

| Id | Check | How | Gate |
| --- | --- | --- | --- |
| E-1 | **Attribution accuracy** | every M2 row and every resolved recall cites held or forgotten-but-perceived ids; a planted told-by fact is attributed to its speaker, not to the hearer's own line; live: share of replies whose recalls hit the stating line (gate-8 class) | structural 100 %; live reported |
| E-2 | **Belief consistency** | ≤ 1 open belief per (subject, slot); `closed_at ≥ valid_from`; a closing id is perceived; no belief about an unperceived fact (private-nonce probe, as C4 of #565) | 100 % |
| E-3 | **Retention recall** | planted probes (location, code, price, promise) at day d, queried by `recall --trace` at d + 1, 7, 30, 100, 300, per importance class and policy; LongMemEval abilities mapped to retrieval: extraction, update (the corrected value is open, the old one closed), temporal ("as of day k"), abstention (never-perceived probe yields no line) | curve recorded; update and abstention 100 % |
| E-4 | **Drift report** | per seat: persona and narrative versions with causes; share of M4 sentences whose citations still resolve; claims in replies contradicting open beliefs (the model's own inconsistency vs intended change, `person-model.md` §7); cross-seat homogenization (pairwise lexical overlap of narratives and speech) | exported, not gated |
| E-5 | **Prospective accounting** | every M5 intention ends kept / broken / expired / still open, by a cited fact; no intention outlives its cap | 100 % structural |
| E-6 | **Cost** | bytes per seat-day per layer; model calls and tokens per **world** day per layer; seat view ≤ bound at every pass | bound gates as S28-g |

## 7. Reuse (REUSE_POLICY; reaffirms and extends `DEP-58`)

| Candidate | License / needs | Verdict |
| --- | --- | --- |
| Graphiti / Zep | Apache-2.0; Neo4j, FalkorDB or Neptune; an LLM for extraction and deduplication | **Adopt the method** (bi-temporal validity, closing invalidation, non-lossy episodes beside semantics), **decline the code**: model-written extraction on the ingest path, a graph server, tenant-based sharing |
| Mem0 / Mem0g | Apache-2.0; LLM + embedder + vector store | **Decline**: DELETE contradicts INV-11; writes are model-decided. Its LoCoMo token saving is evidence that a fact layer beats full context, which motivates M2 |
| Letta | Apache-2.0; agent server | **Adopt the methods** (bounded core blocks become M4's size cap; sleep-time consolidation becomes the daily pass), **decline the dependency**: agent-edited blocks are a knowledge channel outside perception |
| A-MEM, HippoRAG | research code | **Reference**: links as joins now; PPR over an entity graph only if E-3 shows multi-hop misses |
| SQLite FTS5 (`DEP-37`) | in use | **Keep**; M2, M3 and M5 are tables in the same home and schema |

Building is limited to tables and extractors inside the existing home, scope interface and retention host. No
framework's execution model takes over transactions, access or determinism.

## 8. Staged path (after MVP-0A; interleaves with `person-model.md` P-1 … P-4)

Order as ruled on 2026-12-06 (§9.1): **MA-3 is the first memory step**, then MA-1, then the rest in table order.

| Stage | Content | Depends on | Size |
| --- | --- | --- | --- |
| MA-0 | this document; operator rulings (§9) | — | doc |
| MA-3 | **First** (ruling 2026-12-06). **World-day budgets** for research runs: consults and tokens per seat per world day beside the wall budgets, plus a headless host in which world time waits for a consult (G-11). Design: [`pr-ma-3-world-day-budgets.md`](pr-ma-3-world-day-budgets.md) | MVP-0A | 2 PRs (see its design) |
| MA-1 | **Own-line provenance in the home** (`said_from` table) + **source type** column (M1′); schema 7, rebuild not migrate | #565 merged | 1 PR |
| MA-2 | **Belief scope v0**: host extractors only (prices from notices, where I saw a person, who works where, relationship level), closing revision, `beliefs` recall section, extraction before `consolidate` merges; E-2, E-3 | MA-1 | 2 PRs, 1 ARC |
| MA-4 | **Told-by beliefs** from speech: model-proposed, quote-anchored, budgeted, cassette-recorded; E-1 live report; reruns the #565 correction scenario against the `beliefs` section | MA-2, MA-3 | 1–2 PRs |
| MA-5 | **Prospective memory**: M5 scope + `intention-due` trigger; world-backed obligations read from disclosures; promises from my own lines; E-5 | MA-4; social-framework Agreements | 1–2 PRs |
| MA-6 | **Reflection → self-narrative (M4)** + drift report export; feeds `person-model.md` P-4 `revise-self` (owner checks perceived causes) | MA-4; P-3 | 2 PRs |
| MA-7 | **Social-memory analytics**: rumor trees, collective-memory curves, homogenization metrics, as research exports | MA-4 | 1 PR |
| MA-8 | 300-day nightly quality gates E-1 … E-6 on sampled seats | MA-2 onward | with each stage |

## 9. Questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-MA-1 | Accept the layers M0–M5 (§3) as memory scopes inside the existing home, with world truth untouched? | **Yes.** It extends `ARC-59/100` without a new framework. |
| Q-MA-2 | Belief slots: a closed vocabulary declared per scope, or free model-chosen keys? | **Closed vocabulary**, plus a `said-about` slot whose value is a quoted line. Free keys make contradiction a model judgment. |
| Q-MA-3 | May a model propose beliefs and intentions (MA-4, MA-5)? | **Yes, off by default**, quote-anchored to one held line, budgeted per world day, recorded; host-only extraction stays the default. |
| Q-MA-4 | When all of a belief's sources are forgotten, keep the belief? | **Keep it**, marked `sources-forgotten`, under the row cap. Semantic memory outlives episodes; provenance still resolves in the save. |
| Q-MA-5 | Extract before merging: should `consolidate` wait for the daily extraction pass? | **Yes**: the pass order becomes extract, then retain. `l0_hours = 0` stays. |
| Q-MA-6 | Reflection cadence: daily (sleep-time) pass, or the Generative Agents importance trigger? | **The daily pass, gated by an importance-sum threshold**, ≤ 1 per world day by default. |
| Q-MA-7 | Embedding retrieval now? | **No.** Add it only if E-3 probes show misses that joins and FTS5 cannot fix; it would need its own `DEP`. |
| Q-MA-8 | Rule and motivated controllers: no memory home, with change through world-side update functions only? | **Yes.** A controller-private store would be a second history (`rule-controller` doc). |
| Q-MA-9 | Budgets per world day for headless research (MA-3)? | **Yes**, beside the wall budgets. Without them a 300-day run's model cost and behaviour are not reproducible. |
| Q-MA-10 | Reputation: a world-truth pack, or subjective only? | **Subjective by default**; a pack only when a mechanism reads it (mirrors Q-PM-6). |
| Q-MA-11 | Are the E-4 drift and homogenization metrics exported for research but never gated? | **Yes.** They measure model behaviour, which the platform reports and does not certify. |

### 9.1 Operator ruling, 2026-12-06

The operator ruled ("都同意", "I agree to all of it"): **Q-MA-1 … Q-MA-11 are answered as recommended.** They are
consolidated with the sibling documents' questions in `social-framework.md` §13 as Q-8, Q-9, Q-12 and Q-13 (branch
`docs/plan-social-framework`, PR #679). Two points were relayed with the ruling:

- **Amendment: MA-3 (budgets per world day) comes first** among the memory stages, right after MVP-0A, ahead of MA-1.
  Reason: headless full-speed runs starve LM seats into the fallback controller (G-11). §8 reflects the new order.
- **Q-12 (consolidating Q-MA-8), stated precisely:** rule and motivated controllers may hold state only as a pure
  function of their own seeded Observations. Such state is rebuilt on replay and never stored.
