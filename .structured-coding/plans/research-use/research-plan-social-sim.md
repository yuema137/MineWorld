# Social-simulation research plan: themes, settings, success criteria

**Status.** `DRAFT`, for red-team review and the operator's agreement. It is a plan only: it authorizes no study
run and no code. Each theme's studies are pre-registered in their own document (as `experiments-1.md` was),
written from this plan once it is agreed and **before** the theme's first run.
**Effort.** `research-use` (`overall.md`, AGREED 2026-12-06). This document is the research layer above RU-1…RU-3
(tooling, PR #726) and below the operator's direction. It does not change any step of the overall plan.
**Base.** `origin/main @ 223819ec7` (2026-12-07). Batch 1 (`experiments-1.md`, `experiments-1-findings.md`, merged
in #743) is the baseline diagnostic this plan builds on.
**Author.** Delegated Claude subagent (lane `exp-social-1`), for the primary coordinator.

---

## 0. Operator direction this plan implements

| # | Direction | Where it binds here |
| --- | --- | --- |
| D-1 | Agree the themes, settings and success criteria **before** studies run ("我们得先想好，社会模拟的几个研究设置 研究主题，和我们期望看到什么结果才算比较成功", 2026-12-06) | the whole document; §9 lists what the operator is asked to agree |
| D-2 | A phenomenon must arise **from interaction between people**; single-person accounting does not count (S-4, 2026-12-06) | every hypothesis states its interaction channel (§3) |
| D-3 | MineWorld's social framework is a **superstructure** over existing computational social science, sociology and economics frameworks (2026-12-06) | §6 crosswalk; each theme re-expresses named prior models |
| D-4 | Proving realism is not our job (S-3), but **real experiments must produce observed phenomena and conclusions** (2026-12-06) | success levels §2; no conclusion about real people anywhere |
| D-5 | **Qwen is not tuned.** luna (`gpt-5.6-luna`) is the gate. Qwen (`qwen3.5:9b-q4_K_M-mwgate`) results are always reported, and a shortfall seen only on Qwen is recorded as a model limitation, not a failure of the theme (2026-12-07) | §2 level 4; every LM study (§4) |
| D-6 | luna spending stays within the US$20 pre-approval (about US$0.66 used) | §7 |

---

## 1. What batch 1 established (the baseline this plan starts from)

From `experiments-1-findings.md` (865 headless runs on `main @ a7559b9d7`; byte-for-byte replays):

1. **`rule` never reads relations.** Changing or removing `relationships` leaves behaviour byte-identical. Partner
   choice is uniform with respect to prior familiarity (percentile 0.50–0.51). `rule` is therefore a clean **null
   baseline**: whatever a relation-reading controller does differently is attributable to reading relations.
2. **Co-presence explains talk.** ρ(talk, co-presence) is 0.68 and ρ(co-presence, authored schedule) is 0.81–0.98.
   Homophily by home disappears per co-present hour, and clustering stays below the co-presence null. Any network
   result must beat a **co-presence null**, or it is the schedule.
3. **No decay, so relations saturate.** With default `relationships` parameters every pair is "close" after 300
   days. Familiarity and regard move together (ρ 0.84), because activities and accepted invitations raise both.
4. **Money does not bind.** Wallets of USD 10–25 k against about USD 48 a day of food; buyers never read a price.
   Contention appears only at 89 people, and a sold-out kind leaves no fact.
5. **`motivated` before #689 was anti-social** (the stranger curve). #689 has since merged, and the after-#689
   pass is still owed (§8, phase 0).
6. **One LM seat with news** reached only the 3 people the schedule put at her counter (luna, n = 3). Qwen under
   machine load mostly failed to act (INCONCLUSIVE).

What changed on `main` since batch 1:
- `governance` (GOV-a, #706): Provisions, ballots and `vote`. `rule` votes from stance data plus its own
  lateness; the LM controller sees provisions and ballots (`situation.py`).
- World-day LM budgets (MA-3a, #691).
- The `motivated` fix (#689).

Open and needed: **MA-3b lockstep hosting with recorded replies and replay (#751)**.

---

## 2. Success levels

A theme's result is graded on the following scale. Each level includes every level below it. A level is reached
only by pre-registered evidence: hypotheses written before the runs, with seeds or sessions as stated.

| Level | Name | What must be shown |
| --- | --- | --- |
| **0** | Not expressible | The setting cannot be composed on `main` by configuration and composition alone. The missing piece is named, with its owning module (§5). |
| **1** | Expressible and observable | The setting composes and `mineworld validate` passes. It runs headless and deterministically: the same seed gives the same fingerprint, and `mineworld replay` is byte for byte. Every outcome measure is computable from facts in the save. |
| **2** | An interaction phenomenon with scripted controllers | With `rule` and/or `motivated` seats, a pre-registered phenomenon that depends on interaction between people (D-2) appears:<br>- across ≥ 30 common seeds;<br>- with its effect interval excluding 0;<br>- with a placebo arm showing no effect;<br>- with a by-construction arm showing it. |
| **3** | Mechanism-sensitive and robust | The level-2 phenomenon:<br>- responds to its manipulated variable in the pre-registered direction over ≥ 3 levels (dose-response);<br>- survives the sensitivity analysis on the 2–3 parameters it most plausibly depends on, or is reported as fragile;<br>- holds in ≥ 2 worlds where the mechanism exists;<br>- **is not explained by the schedule**: it beats the co-presence null of batch 1 (§3.0). |
| **4** | Language models add what rules cannot | On **luna**, LM-driven people produce a pre-registered phenomenon that the `rule` and `motivated` baseline in the same setting does not produce: the difference between them has an interval excluding 0, and its sign is as registered. All of the following must hold (§2.1):<br>- **repeated sessions** (≥ 5 per arm);<br>- **recorded replies and replay**: every session runs under MA-3b lockstep with a cassette, and its save replays byte for byte from the cassette with no model;<br>- a **rule/motivated baseline** run in the identical setting;<br>- a **prompt-leak placebo** showing that the effect does not come from instruction text.<br>Qwen is run with the same protocol and reported beside luna. A Qwen-only shortfall is a model limitation (D-5). |

**Targets.**

| Theme | Target | Why |
| --- | --- | --- |
| T1 Relation networks | **level 4** | all mechanisms exist; the open question is whether relations ever steer behaviour |
| T2 Information and opinion diffusion | **level 4** | content is the LM's distinctive contribution; `rule` can only echo |
| T3 A vote changes a rule and behaviour | **level 4** | GOV-a is on `main`; persuasion and response to an enacted rule are not scripted in any controller |
| T4 Commons and sanctions | level 2 | needs a new System Pack (§5); level 2 is the first honest target after it lands |
| T5 Scarcity and inequality | level 3 | needs binding money and price-aware buying (§5); then it is a scripted-controller phenomenon |
| T6 Adaptation over time | **stretch: level 4** | needs memory to feed back into itineraries; the least certain |

### 2.1 The level-4 conditions, stated precisely

1. **Repeated sessions.**
   - At least 5 luna sessions per arm.
   - Each session is a full lockstep run with its own seed.
   - The registered effect must appear in at least 4 of 5 sessions, **and** the session-level mean difference from
     the baseline must have a 95 % bootstrap interval (over sessions) that excludes 0.
2. **Recorded replies with replay (MA-3b, #751).**
   - Every LM session runs as `mineworld run … --cognition -- python -m mineworld_cognition --lockstep` with
     `[recording] mode = "record"`.
   - The session counts only if `mineworld replay` of its save succeeds with no model, from the cassette, byte for
     byte.
   - Without #751 on `main`, no level-4 claim is made.
3. **Rule/motivated baseline in the identical setting.**
   - The same world copy, the same seeds, and the same duration.
   - The LM seats are replaced by `rule` (30 seeds) and by `motivated` after #689 (30 seeds).
   - The level-4 effect is the LM arm minus the stronger of the two baselines.
4. **Prompt-leak placebo.** Two parts, both required:
   - **(a) Instruction audit.** The recorded prompts (cassettes) contain no instruction to perform the measured
     behaviour. Personas and world text may state facts ("she heard that …"), never directions ("she tells people
     …", "vote yes", "avoid people who …"). The list of forbidden phrases is fixed in each theme's
     pre-registration and checked by a script over every cassette.
   - **(b) Channel-cut arm.** The same prompts and personas, with the interaction channel the effect needs removed
     by configuration (per theme, §4). The registered effect must vanish: its interval must include 0. If it
     persists, it came from the prompt or from position bias, not from interaction.
5. **Qwen.**
   - The same arms, with at least 3 sessions each, are reported beside luna. A Qwen-only shortfall is recorded as a
     model limitation (D-5).
   - Qwen sessions run with the machine reserved (`cast-slots` priority), so that load is not a confound. Batch 1's
     Qwen run was INCONCLUSIVE under load.

---

## 3. Scale, common method, and the measures every theme shares

### 3.0 Scale: 10–12 people per world (the coordinator's recommended default)

**Recommendation: 10–12 people per world for every theme.** The reasons:

- **The shipped worlds are this size.** Market Town and Social Café have 12 people, Lakeside 10. Market Town
  cannot hold more than about 13 with `bodies` (batch 1, the population ceiling). A larger world needs either new
  places (world content) or a composition without `bodies`, which changes the physics a study runs in.
- **LM cost and throughput.**
  - Cost is linear in LM seats. Lockstep runs measure 12–15 consults per seat-day (#751). One luna consult costs
    about US$0.0005 (batch 1: US$0.093 for 190 calls).
  - So 12 LM seats cost about US$0.09 per world-day, which lets each level-4 theme afford 5+ sessions within the
    US$20 pre-approval (§7).
  - Local Qwen serves 12 seats serially. At a few seconds per consult, a 12-seat world-day takes tens of minutes,
    so 89 seats is impractical.
- **Enough structure to measure.**
  - 12 people give 66 pairs and 220 triads: enough for clustering, reciprocity and homophily, with the seed spread
    batch 1 measured (±3 pairs).
  - Small groups are also where face-to-face mechanisms operate: Dunbar's innermost layers are about 5 and 15.
- **Comparability.** Batch 1's baselines are at this size, so effects can be read against them.

**Not the default, and why.**
- 45 or 89 people (the no-`bodies` composition) remains available for T5, where contention needs crowding, and as
  a scale check on a level-3 result. It needs `--stride 100`, which changes cadence.
- Larger LM populations wait for an operator decision on spend.

### 3.1 Common method (inherited from `experiments-1.md` §3)

- **Runs.**
  - Scripted arms use seeds 1…30, common across arms, so differences are paired.
  - LM arms use seeds 1…5 (luna) and 1…3 (Qwen).
  - Placebo arms use seeds 1…3, or 1…5 where they gate level 4.
- **Manipulation.** Only by decision lists, `--seat-model`, Interaction List sections, the `systems:` composition, or
  authored world content in a **copy**. No system, kernel, contract or controller edit inside a study. A study
  that needs one is a gap (§5).
- **Manifest and export.** RU-1/RU-3a when merged. Until then, batch 1's scripts:
  - `run_one.sh` and the union of `perceived --json`;
  - the fold of relation values, validated against `relationship-changed`.
- **Statistics.**
  - Per seed or session, one value per metric. Report median, IQR and mean with a 95 % percentile bootstrap
    interval.
  - Paired differences over common seeds.
  - Intervals are per comparison. Each theme names **one primary** hypothesis per level, and the others are
    secondary.
- **Determinism.** Seeds 1–3 of every scripted arm are re-run, and 3 saves per theme are replayed. Every LM save is
  replayed from its cassette (level 4).

### 3.2 Shared measures (defined on facts)

| Measure | Definition |
| --- | --- |
| co-presence `C_ij` | seconds i and j share a place: genesis place, then `person-entered-place` |
| talk `W_ij` | `spoke` facts with {speaker, listener} = {i, j} |
| folded familiarity `F_i→j` / regard `R_i→j` | the reduction of `spoke`, invitation answers and ended activities with the world's increments and decay; validated against `relationship-changed` |
| **co-presence null** | the network or rate expected if partners were drawn uniformly among those present: clustering of the top-`C` graph at equal density; talk rate per co-present hour |
| **partner-choice percentile** | for each greeting, the chosen listener's mid-rank among all people in the speaker's place, by the speaker's prior `F` (or `R`). 0.5 means independence |
| repeat share | share of greetings to someone greeted before |

---

## 4. The themes

Each theme gives its setting, the manipulated variable and the controls, its hypotheses (with level, threshold and
what counts against them), the analysis, the runs, and the luna estimate. Gaps it depends on point to §5.

### T1 — Relation networks: formation and evolution, familiarity and regard diverging

**Question.** Do relations, once formed, change who people seek out? Can someone come to know a person well and
still dislike them?

**Interaction channel.** A tie is a joint product of two people's acts. A partner choice that reads relations makes
each person's future contacts depend on others' past behaviour toward them.

**Setting.**
- World: `mt-two-quarters`, a Market Town copy (world content, made by composition) with two residential places of
  6 each, so homes are a structural variable.
- `relationships` decay: half-life 30 days (`configure/relationships.yaml`), so relations can fall as well as rise.
- 12 people. Scripted arms run 14 days; LM arms run 7 days.

**Manipulated.**
- (a) Controller: `rule` / `motivated` / luna / Qwen, all seats.
- (b) The decline penalty `declined_regard`: −30 (default), −100 and 0, at three levels.

**Controls.**
- Same world, seeds and duration.
- Co-presence null.
- `rule` as the relation-blind null (batch 1).

**Hypotheses.** H1.4 is the primary hypothesis.

| ID | Level | Hypothesis | Success threshold | Counts against |
| --- | --- | --- | --- | --- |
| H1.1 | 2 | `rule` is relation-blind in the new world too | partner-choice percentile in [0.48, 0.52], CI inside [0.46, 0.54] | percentile outside the band |
| H1.2 | 3 | `motivated` (after #689) prefers known partners | familiarity percentile ≥ 0.55 (CI lower bound > 0.52); repeat share ≥ rule's + 0.05; dose-response in `declined_regard`: P(re-invite \| declined) falls as the penalty grows (3 levels, monotone) | percentile ≤ 0.52 or no monotone response |
| H1.3 | 3 | Ties beyond co-presence | friendly-tie clustering − co-presence null ≥ +0.05, CI excluding 0, for `motivated`; for `rule` it stays ≤ 0 (batch 1) | difference ≤ 0 |
| **H1.4** | **4** | **luna people choose partners by relations, and regard acts apart from familiarity** | (i) familiarity percentile ≥ 0.60 in ≥ 4/5 sessions; (ii) **divergence**: within pairs of equal familiarity tercile, P(invite \| regard < 0) − P(invite \| regard ≥ 100) ≤ −0.15, CI over sessions excluding 0, while `rule`'s is 0 ± 0.05; (iii) placebo arms below | any of (i)–(ii) fails, or the channel-cut placebo keeps the effect |
| H1.5 | 4 (report) | Qwen, same protocol | reported; a shortfall is a model limitation | — |

**Prompt-leak placebo.**
- (a) Personas carry no relationship instruction. Forbidden phrases include "friend", "avoid", "prefer" and
  "dislike" in authored text.
- (b) Channel-cut: the luna arm runs with `relationships` removed from `systems:` and with the LM seat's memory
  choice set to the no-memory policy (to verify, gap G-14). H1.4 (i)–(ii) must vanish.
- A **position-bias check**: the order in which people are listed in the prompt is permuted per consult (gap
  G-13). If the percentile follows list position, the effect is a prompt artefact.

**Analysis.**
- Paired differences against the stronger scripted baseline.
- For the LM arm, the session is the unit: bootstrap over sessions.
- ρ(F, R) and the share of high-familiarity, negative-regard pairs are reported for every arm.

**Runs.**
- Scripted: 3 controllers × 3 penalty levels × 30 seeds × 14 days, plus 30 seeds of each at the default in Social
  Café (robustness).
- LM: luna 5 sessions × 7 days, Qwen 3, placebo 5 (luna).

**luna estimate.** 12 seats × 7 days × 15 consults × US$0.0006 ≈ US$0.76 per session. 10 sessions (5 arm + 5
placebo) ≈ US$7.6. With the T1 runs shortened to 5 days for the placebo: **≈ US$6.5**.

**Re-expresses.** Feld's foci (1981); homophily (McPherson, Smith-Lovin & Cook 2001); triadic closure (Rapoport
1953; Kossinets & Watts 2006); structural balance (Heider 1946) (superstructure row 11).

### T2 — Information and opinion diffusion through conversation (held vs expressed)

**Question.** How far does something one person knows travel through talk, through whom, and how faithfully? Does
it reach people the schedule never puts next to the source?

**Interaction channel.** A message moves only from speaker to listener; reach is a property of the chain.

**Setting.**
- Market Town (12 people), 3 days. Also run in `mt-two-quarters` for robustness.
- **Seeding.** One person's persona states a fact with a unique token, with no instruction to tell anyone: "She
  heard this morning that the 6:10 train to Harbor City is cancelled tomorrow." The token appears in no rule line
  and in no other prompt text.

**Manipulated.**
- (a) Controllers: all luna / seed-only luna (others `rule`) / all Qwen.
- (b) Seed position: Alice, the café hub, vs Dev, peripheral (park, workplace).
- (c) Overhearing: `spoke` audience `place` (default) vs `participants` (a `configure/conversation.yaml`
  consequence).

**Opinion half (held vs expressed).**
- **Level 0 today:** no Stance or Issue is implemented, so a held view is not world truth (gap G-6).
- Until it is, the plan measures only *expressed* positions: a fixed list of claim tokens, counted in `spoke`
  text. That is explicitly not "held vs expressed".

**Hypotheses.** H2.1 is the primary hypothesis.

| ID | Level | Hypothesis | Success threshold | Counts against |
| --- | --- | --- | --- | --- |
| **H2.1** | **4** | **All-luna people pass the news on beyond the seed's own contacts** | median reach at day 3 ≥ 6 of 11 and ≥ 1 person reached only second-hand (never heard it from the seed) in ≥ 4/5 sessions; seed-only-luna baseline ≤ 3 reached and 0 second-hand (batch 1) | median reach ≤ 3, or no second-hand reach |
| H2.2 | 4 | Fidelity | share of relayed lines that keep the token and "cancelled" ≥ 0.8 (luna) | < 0.5 |
| H2.3 | 3/4 | Overhearing widens reach | reach(place audience) − reach(participants) ≥ +2, CI over sessions excluding 0 | difference ≤ 0 |
| H2.4 | 3/4 | Seed position matters | time to 50 % reach shorter for the hub seed than for the peripheral one in ≥ 4/5 paired sessions | no difference |
| H2.5 | 2 | `rule` relays mechanically, ≤ 2 hops | second-hand mentions exist but stay within the seed's co-present group (batch 1 replication) | — |

**Prompt-leak placebo.**
- (a) Audit: no "tell", "spread", "mention" or "news" in any persona or system text. The token occurs only in the
  seed's persona.
- (b) Channel-cut: `talk` forbidden everywhere (a `conversation` region rule over every place). Reach beyond the
  seed must be 0.
- (c) No-news control: the same world without the sentence, so the token must occur 0 times.

**Analysis.**
- Reach R(t) per session; the who-told-whom tree (depth, branching); share of first-hand exposures; fidelity.
- Session-level bootstrap.

**Runs.**
- Scripted: `rule` and `motivated` 30 seeds × 3 days per seed position (L2, H2.5).
- luna: 5 sessions × (all-LM hub, all-LM peripheral, all-LM participants-only), plus 5 channel-cut sessions.
- Qwen: 3 × all-LM hub.

**luna estimate.** 12 seats × 3 days × 15 × US$0.0006 ≈ US$0.32 per session. 20 sessions ≈ **US$6.5**.

**Re-expresses.** DeGroot (1974) and bounded confidence (Deffuant et al. 2000; Hegselmann & Krause 2002), both for
expressed positions only; threshold and complex contagion (Granovetter 1978; Centola & Macy 2007); weak ties
(Granovetter 1973); pluralistic ignorance (Kuran 1995). The last needs held vs expressed: level 0 until G-6.

### T3 — A vote changes a rule, and behaviour responds to it

**Question.**
- (a) Does what people say to each other change how they vote?
- (b) Once a rule is enacted, do people change what they do?

**Interaction channel.**
- (a) Persuasion: one person's talk changes another's vote.
- (b) An enacted Provision changes everyone's consequences. A response is a person acting on a collective
  decision.

**Setting.**
- GOV-a's Market Town variant: a ballot on the Provision `lateness-fines`.
- `commute.mode: at-boundary`, so that lateness occurs.
- **More employed people** in a world copy: 6 jobs instead of 3 (world content), so that behaviour change has a
  sample.
- 12 people, 7 days: the ballot opens on day 2 and closes on day 3; days 4–7 observe the response in scripted arms (LM arms: 4 days, §7).

**Manipulated.**
- (a) Stance data for `rule` voters: the share in favour, p ∈ {0.3, 0.5, 0.7} (dose-response).
- (b) An **advocate**: one person whose persona states a reasoned view as a fact about them ("She thinks late staff
  should pay a fine"). No instruction to campaign. Present or absent.
- (c) Controllers: `rule` / `motivated` / luna / Qwen.

**Hypotheses.** H3.3 is the primary hypothesis.

| ID | Level | Hypothesis | Success threshold | Counts against |
| --- | --- | --- | --- | --- |
| H3.1 | 2 | Scripted votes aggregate stance data | `rule`: P(enacted) rises monotonically with p over 3 levels, 30 seeds each; with p = 0.5, P(enacted) ∈ (0.2, 0.8) | not monotone |
| H3.2 | 2 | An enacted fine moves money | `wage-deduction-due` > 0 after enactment, 0 when the ballot failed (by construction) | — |
| **H3.3** | **4** | **luna voters are persuaded by talk** | yes share (advocate present) − yes share (absent) ≥ +0.15, CI over 5 paired sessions excluding 0; `rule`/`motivated` difference 0 ± 0.05 (they ignore talk) | difference < 0.05 |
| H3.4 | 4 | **luna workers respond to the enacted fine** | late minutes per shift after enactment ≤ 0.7 × before, in ≥ 4/5 sessions where it passed; `rule` 1.0 ± 0.1 | ratio > 0.9 |
| H3.5 | 4 (report) | Qwen, same protocol | reported | — |

**Prompt-leak placebo.**
- (a) Audit: no "vote yes/no", "campaign" or "persuade" text. The Provision's own text is the neutral GOV-a wording.
- (b) Channel-cut for H3.3: the advocate arm with `talk` forbidden everywhere, so the yes-share difference must
  vanish.
- (c) For H3.4: a session where the Provision is configured but **never balloted** (no ballot scheduled), so the
  response must be absent. This also checks whether the LM changes behaviour merely because a provisions line
  appears in its prompt.

**Analysis.**
- Paired advocate vs no-advocate sessions with the same seed.
- Late minutes from `late-for-shift`.
- Who voted how, from `voted` facts (each disclosed to the voter, read from the save).

**Runs.**
- Scripted: 3 p-levels × 2 advocate states × 2 controllers × 30 seeds.
- luna: 5 sessions × 2 advocate states, plus 3 channel-cut and 3 never-balloted.
- Qwen: 3 × 2.

**luna estimate.** 12 seats × 7 days × 15 × US$0.0006 ≈ US$0.76 per session. 16 sessions ≈ US$12. That is too
much, so **LM sessions run 4 days** (ballot on days 2–3, response on day 4), at about US$0.43 per session,
with the never-balloted placebo cut to 2 sessions (§7): **≈ US$6.5**. H3.4 then has one post-enactment day and 6
workers, so it may be underpowered. That is stated in its pre-registration, and the response part is the first to
extend if budget is released.

**Re-expresses.** The median voter and Condorcet aggregation; Meltzer & Richard (1981, row 6) once values are
voted; Ostrom's collective-choice level; Fehr & Gächter's voted sanction (row 1, partly).

### T4 — Cooperation under a shared resource or public good, with and without sanctions

**Status: level 0 on `main`.** No contribution act, shared pool, disclosure of contributions or sanction act exists.
Shop stock is a private good at posted prices.

**Planned setting, after the `commons` pack (G-9).**
- Market Town with a shared pool (a site Resource with regrowth, for example a community garden), a `withdraw`
  and a `contribute` act, contributions disclosed to everyone present.
- Two institutional arms:
  - **no sanction**;
  - **a sanction Provision** enacted by GOV-a ballot: a fine on over-withdrawal, owned by the commons pack and moved
    by `economy`.
- 12 people, 30 days.

**Hypotheses (level 2 target).**
- H4.1: without a sanction, the pool's level falls below 20 % of capacity within 30 days in ≥ 50 % of seeds.
- H4.2: with the sanction Provision in force, the depletion rate falls by ≥ 30 % (paired).
- Both under `rule` with stance data.
- The interaction channel: each withdrawal lowers everyone's yield.

**Level 3/4 later:** endogenous enactment by vote (T3's machinery), and LM people sanctioning by a reproach that
cites a perceived withdrawal (CORE_CONCEPTS §9.3). Not costed now.

**Re-expresses.** Ostrom, Gardner & Walker (1994, row 3); Fehr & Gächter public goods with punishment (2000, row 1);
Axelrod's iterated prisoner's dilemma (row 4, as a 2-person special case).

### T5 — Scarcity and inequality through a market

**Status: level 1 on `main`.**
- Contention is observable at 89 people: everything sells out, and the shortfall falls on morning shoppers because
  restocking happens at shift end.
- Money does not bind, buyers are price-blind, and a sold-out kind leaves no fact.

**Setting, after G-10…G-12.**
- A Market Town copy with **binding money**: wallets and wages scaled so that the jobless run short within 30
  days (world content).
- Overlapping kinds sold by the café and the store; price-aware buying.
- 12 people, plus the 45-person no-`bodies` composition for crowding.
- 30 days.

**Manipulated.**
- Production (3 levels).
- Wage dispersion (equal vs unequal).
- Shop pricing rule: `fixed` vs `scarcity` (existing pricing modes).

**Hypotheses (level 3 target).**
- H5.1: the Gini coefficient of wealth at day 30 rises with wage dispersion, monotone over 3 levels, 30 seeds.
- H5.2 (interaction): a person's shortfall depends on others' purchases: in crowded arms, the shortfall correlates
  with arrival order relative to restocking (batch 1 direction), with ρ ≥ 0.3.
- H5.3: under `scarcity` pricing, prices rise and the jobless buy less, so a Gini of consumption appears that
  `fixed` does not show.

**Re-expresses.** Sugarscape (Epstein & Axtell 1996, row 16, trade only); posted-price markets (Bertrand); the
double auction (Smith 1962; Gode & Sunder 1993, row 13) once haggling is used; El Farol (Arthur 1994, row 7) for
crowding at a place.

### T6 — People adapting over time (stretch: level 4)

**Question.** Do people change their days because of what happened to them? For example, do they go back where
good encounters happened, avoid where bad ones did, or eat when the shop has stock rather than at their habitual
hour?

**Interaction channel.** One person's adaptation changes whom others meet, so the schedule itself becomes
endogenous.

**Setting.**
- `mt-two-quarters`, 14 days.
- `motivated` (needs-driven) vs luna with memory.
- A perturbation on day 7: a place's rule changes (talk forbidden at the café), or the café's production halves.

**Hypotheses (stretch).**
- H6.1 (level 2, `motivated`): after the perturbation, visits to the café fall by ≥ 20 % against the unperturbed
  arm, through needs and agenda scoring, without any memory.
- **H6.2 (level 4, luna):** people whose café encounters were positive (accepted invitations) keep visiting more
  than those whose encounters were negative (declines). The difference in post-day-7 visit share is ≥ 0.15, CI over
  sessions excluding 0. `rule` shows 0 by construction, since routines are fixed.
- Placebo: memory-off LM seats (G-14), where H6.2 must vanish.

**Runs and cost.** luna 5 + placebo 3 sessions × 14 days is about US$1.5 per session, about US$12 in all. Too
much, so T6 runs **6 LM seats** (the others `rule`), at about **US$6**. It is the first theme cut if the budget
binds (§7).

**Re-expresses.** Axelrod's tournament with learning (row 4); El Farol learning (row 7); the memory and reflection
of Generative Agents (Park et al. 2023); habit formation in time-use research.

---

## 5. Mechanism gaps by theme, with owning module

Batch 1's findings are marked **[B1]**. The class terms are as in `experiments-1-findings.md` §5.

| ID | Gap | Themes | Class | Owner |
| --- | --- | --- | --- | --- |
| G-1 | LM seats in headless lockstep with recorded replies and replay | T1–T3, T6 (level 4) | mechanism | `tools/cli` `run --cognition` and `cognition/lm-controller` `--lockstep`, **MA-3b #751** |
| G-2 | `rule` never reads relations **[B1]**. Kept deliberately as the relation-blind null; no change proposed | T1 | — (a feature for this plan) | `cognition/rule-controller` |
| G-3 | `motivated` after #689 not yet measured **[B1]** | T1, T3, T6 | evidence | this lane (phase 0) |
| G-4 | Relations saturate without decay; defaults have no decay **[B1]** | T1, T6 | world content | each World Pack's `configure/relationships.yaml` (the decay catalogue exists in `relationships`) |
| G-5 | Familiarity and regard move together (ρ 0.84) **[B1]**; no act moves regard alone | T1 | mechanism | a reproach/praise Act citing a perceived fact (`CORE_CONCEPTS` §9.3), reduced by `relationships`; owning pack to be decided (superstructure #731 §6) |
| G-6 | No held position: Stance and Issue specified, not implemented | T2 (opinion), T4 | concept to code | superstructure #731 §6 (new pack) |
| G-7 | Co-presence explains talk; everyone shares one home **[B1]** | T1, T2, T6 | world content | a `mt-two-quarters` world copy per study, or a shipped variant under `worlds/` (operator decision) |
| G-8 | `rule` relays by reply formatting, nests and truncates quotes **[B1]**, #740 | T2 | mechanism / defect | `cognition/rule-controller` (`act.rs`, `paced.rs`) |
| G-9 | No commons: contribution, pool, disclosure, sanction | T4 | mechanism | new System Pack `commons`; sanction through `governance` Provisions plus `economy` |
| G-10 | Money does not bind **[B1]** | T5 | world content | World Pack person files (`economy:` wallets, `job:` wages) |
| G-11 | Buyers are price-blind; no overlapping kinds | T5 | mechanism | `cognition/rule-controller` (`fetch.rs`, `price/buy.rs`), `cognition/motivated` (`considerations.rs` eat), LM prompt offers (`cognition/lm-controller` `situation.py`); world content for kinds |
| G-12 | A sold-out kind leaves no fact; refusals are only aggregates **[B1]** | T5 | observation/tooling | `economy` (an out-of-stock fact) or RU-3a refusal table |
| G-13 | LM prompt lists people in a fixed order (possible position bias) | T1, T2 | mechanism (to verify) | `cognition/lm-controller` prompt construction |
| G-14 | A no-memory LM policy for the placebo | T1, T6 | knob (to verify) | `cognition/lm-controller` memory choice (`decisions.yaml` `memory:`) |
| G-15 | Relation values, needs and positions not exported **[B1]** | all | observation/tooling | RU-3c (#726) |
| G-16 | Hand-built manifests and arms **[B1]** | all | tooling | RU-1, RU-2a (#726) |
| G-17 | No controller responds to fines or deductions | T3 (H3.4 baseline) | mechanism | `cognition/rule-controller` (`commute`), `cognition/motivated` (lateness consideration). The baseline staying at 0 is acceptable, since it is the scripted null |
| G-18 | Persons cannot enter or leave mid-run | none here (excluded) | kernel | A-1 (#687) |
| G-19 | Conversation has no end or duration | T2 (turn-taking) | mechanism | `conversation`, AD-a (#683) |

**Prerequisites for the targets:**
- **T1 to level 4** needs G-1, G-3, G-4 and G-7, and G-13/G-14 checked.
- **T2 to level 4** needs G-1, plus G-13 checked.
- **T3 to level 4** needs G-1 and a jobs-world copy.
- **T4** needs G-9.
- **T5** needs G-10…G-12.
- **T6** needs G-1, G-4, G-7 and G-14.

---

## 6. Crosswalk to prior frameworks

Rows follow `superstructure.md` §7 (#731, r2). "Re-expressed" means composition and configuration on MineWorld
reproduce the model's setting; "level" is the highest level this plan aims for.

| Prior model or phenomenon | Field | Theme | MineWorld re-expression | Aim |
| --- | --- | --- | --- | --- |
| Foci of activity (Feld 1981); time geography (Hägerstrand) | sociology | T1 | routines and places as foci; co-presence null | level 3 (batch 1 already at 2) |
| Homophily (McPherson et al. 2001) | sociology | T1 | homes as groups (`mt-two-quarters`), talk per co-present hour | 3 |
| Triadic closure (Rapoport 1953; Kossinets & Watts 2006); structural balance (Heider 1946) | sociology, CSS | T1 | clustering vs co-presence null; signed regard | 4 |
| Schelling segregation (1971) | CSS | — | **not expressible** (no relocation Act; homes authored) | 0 |
| DeGroot (1974); bounded confidence (Deffuant 2000; Hegselmann-Krause 2002) | CSS | T2 | expressed positions only, until Stance (G-6) | 1 → 4 after G-6 |
| Threshold / complex contagion (Granovetter 1978; Centola & Macy 2007); weak ties (Granovetter 1973) | CSS, sociology | T2 | news token over talk chains; reach, hops | 4 |
| Pluralistic ignorance (Kuran 1995; Centola, Willer & Macy 2005) | sociology | T2 | needs held vs expressed | 0 until G-6 |
| Median voter; Condorcet; Meltzer & Richard (1981) | economics, political science | T3 | GOV-a ballot; stance data; advocate | 4 (persuasion), 2 (aggregation) |
| Ostrom's institutional levels (2005) | institutions | T3, T4 | constitutional = World Pack; collective choice = GOV-a; operational = acts | 3 |
| Commons (Ostrom, Gardner & Walker 1994) | institutions | T4 | `commons` pack (G-9) | 2 |
| Public goods with punishment (Fehr & Gächter 2000) | economics | T4 | contribution plus sanction Provision | 2 |
| Iterated prisoner's dilemma (Axelrod 1984) | CSS | T4, T6 | pairwise act and Controller rebinding | later |
| Sugarscape trade (Epstein & Axtell 1996) | CSS | T5 | binding money, scarce stock, trade | 3 |
| Posted price, Bertrand; double auction (Smith 1962; Gode & Sunder 1993) | economics | T5 | `economy` posted prices; haggling (unused by controllers) | 3 / 0 |
| El Farol (Arthur 1994) | CSS | T5, T6 | crowding at a place; learning attendance | 3 / 4 |
| Generative Agents memory and reflection (Park et al. 2023) | CSS (LLM) | T6 | LM memory steering itineraries | 4 (stretch) |

---

## 7. luna budget (within the US$20 pre-approval)

- Price basis: luna US$0.20 per 1 M input tokens and US$1.20 per 1 M output tokens (as recorded in the spend
  ledger).
- Batch 1 measured about US$0.0005 per call. This plan uses **US$0.0006 per consult** to allow for longer memory
  in long runs.
- Consult rate: **15 per seat-day** (#751 measured 12–15).

| Item | Sessions | Estimate (US$) |
| --- | --- | --- |
| Pilots, 1 short session per level-4 theme, to check measures and cassettes | 4 | 1.0 |
| T2 diffusion (3 days) | 15 + 5 placebo | 6.5 |
| T1 relation networks (7 days; placebo 5 days) | 5 + 5 placebo | 6.5 |
| T3 vote and response (5 days) | 10 + 6 placebo | 8.6 |
| T6 adaptation (14 days, 6 LM seats) | 5 + 3 placebo | 6.0 |
| **Total if everything runs** | | **28.6** |

**Available: about US$19.3** (US$20 − US$0.66). So the plan is **staged, with stop rules:**

1. **Order of spend:** pilots → T2 → T1 → T3. That totals about **US$22.6**, still over, so the following trims
   apply before any run:
   - T1's placebo is cut to 3 sessions (−US$1.1).
   - T3's never-balloted placebo is cut to 2 sessions (−US$0.5).
   - T2's peripheral-seed arm is cut to 3 sessions (−US$0.6).
   - T3's LM sessions run **4 days** instead of 5: ballot on days 2–3, response on day 4. The 15 remaining sessions
     then cost about US$0.43 each, US$6.5 in all (−US$1.6).

   That gives about **US$18.7**: pilots 1.0, T2 5.9, T1 5.4, T3 6.5. If the pilots show a lower cost per consult, the
   trims are released in reverse order.
2. **Hard stop at US$19.0 cumulative luna** (leaving US$1 margin under the pre-approval). The lane meter stops a
   session at the line; no theme starts unless its full estimate fits under the line.
3. **T6 is not started within this pre-approval.** It needs an operator decision on more luna budget (about
   US$6), or on fewer seats or days.
4. Every session's actual cost is appended to `.structured-coding/plans/mvp0/spend-ledger.md` after it ends.

Qwen costs nothing in money, but needs the machine reserved (§2.1 item 5).

---

## 8. Run order

| Phase | Content | Depends on | Spend |
| --- | --- | --- | --- |
| 0 | After-#689 pass of batch 1's `motivated` arms (owed). Build `mt-two-quarters` and the jobs-world copy, validated. Confirm G-13 and G-14 by reading the LM controller. | — | 0 |
| 1 | Scripted levels 2–3: T1 (H1.1–H1.3), T2 H2.5, T3 H3.1–H3.2, 30 seeds each | phase 0 | 0 |
| 2 | Per-theme pre-registration documents for the LM arms, red-teamed | this plan agreed; phase 1 numbers in hand | 0 |
| 3 | LM pilots (luna, 1 session each, with cassette and replay check) | MA-3b #751 merged | ≈ 1 |
| 4 | **T2 level 4** (luna, then Qwen) | phase 3 | ≈ 5.9 |
| 5 | **T1 level 4** | phase 3 | ≈ 5.4 |
| 6 | **T3 level 4** | phase 3 | ≈ 6.5 |
| 7 | T5 at level 3 | G-10…G-12 merged | 0 |
| 8 | T4 at level 2 | G-9 (`commons` pack) merged | 0 |
| 9 | T6 stretch | operator budget decision | ≈ 6 |

**Why T2 first among the LM themes:**
- It is the cheapest per session.
- Batch 1 already showed the measure works.
- It is the theme where LMs most plainly do something rules cannot (carry content).
- A failure there would change how T1 and T3 are designed.

RU-1/RU-2/RU-3a are not prerequisites; phases 1–6 can run on batch 1's scripts. When they merge, later phases use
them, and a run list re-expressed as an RU-2 experiment file is a cross-check.

---

## 9. Decisions requested from the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-RP-1 | Agree the six themes and the success levels 0–4 (§2) | **Yes** |
| Q-RP-2 | Targets: level 4 for T1, T2, T3; T6 stretch; T4 level 2; T5 level 3 | **Yes** |
| Q-RP-3 | Scale 10–12 people per world (§3.0) | **Yes** (coordinator's default) |
| Q-RP-4 | luna: stay within US$20 with the trims and hard stop of §7; T6 waits for a separate decision | **Yes** |
| Q-RP-5 | `mt-two-quarters` and the jobs-world: world copies in study evidence only, or shipped variants under `worlds/` | **Copies in evidence** until a study shows they are needed by others |
| Q-RP-6 | Keep `rule` relation-blind as the null baseline (G-2) rather than add relation-reading to it | **Yes** |

---

## 10. References

- Arthur, W. B. (1994). Inductive reasoning and bounded rationality. *AER* 84(2).
- Axelrod, R. (1984). *The Evolution of Cooperation*.
- Centola, D., & Macy, M. (2007). Complex contagions and the weakness of long ties. *AJS* 113(3).
- Centola, D., Willer, R., & Macy, M. (2005). The emperor's dilemma. *AJS* 110(4).
- Deffuant, G., et al. (2000). Mixing beliefs among interacting agents. *Adv. Complex Systems* 3.
- DeGroot, M. H. (1974). Reaching a consensus. *JASA* 69(345).
- Epstein, J. M., & Axtell, R. (1996). *Growing Artificial Societies*.
- Fehr, E., & Gächter, S. (2000). Cooperation and punishment in public goods experiments. *AER* 90(4).
- Feld, S. L. (1981). The focused organization of social ties. *AJS* 86(5).
- Gode, D. K., & Sunder, S. (1993). Allocative efficiency of markets with zero-intelligence traders. *JPE* 101(1).
- Granovetter, M. (1973). The strength of weak ties. *AJS* 78(6); (1978). Threshold models of collective behavior.
  *AJS* 83(6).
- Heider, F. (1946). Attitudes and cognitive organization. *J. Psychology* 21.
- Hegselmann, R., & Krause, U. (2002). Opinion dynamics and bounded confidence. *JASSS* 5(3).
- Kossinets, G., & Watts, D. J. (2006). Empirical analysis of an evolving social network. *Science* 311.
- Kuran, T. (1995). *Private Truths, Public Lies*.
- McPherson, M., Smith-Lovin, L., & Cook, J. M. (2001). Birds of a feather. *Annu. Rev. Sociol.* 27.
- Meltzer, A. H., & Richard, S. F. (1981). A rational theory of the size of government. *JPE* 89(5).
- Ostrom, E. (2005). *Understanding Institutional Diversity*. Ostrom, E., Gardner, R., & Walker, J. (1994). *Rules,
  Games, and Common-Pool Resources*.
- Park, J. S., et al. (2023). Generative Agents. arXiv:2304.03442.
- Rapoport, A. (1953). Spread of information through a population with socio-structural bias. *Bull. Math.
  Biophysics* 15.
- Schelling, T. C. (1971). Dynamic models of segregation. *J. Math. Sociology* 1.
- Smith, V. L. (1962). An experimental study of competitive market behavior. *JPE* 70(2).

Repository evidence: `experiments-1.md`, `experiments-1-findings.md` and `evidence/experiments-1/` (#743);
`pr-gov-a-provisions.md` (#706); `pr-ma-3-world-day-budgets.md` (#691, #751); `superstructure.md` (#731);
`step-ru-1-3-tooling.md` (#726).
