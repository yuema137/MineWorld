# Social-simulation research plan: themes, settings, success criteria

**Status.** `APPROVED (operator, 2026-12-07)`: Q-RP-1 … Q-RP-7 answered as recommended (§9). The red team passed r2
and accepted r3. It authorizes the free, model-less work of §8 phases 0–2a once on `main`. luna spend only under §7
and §9 (go conditions), and no code: each code change is its own PR. Each theme's studies are pre-registered in their own document (as `experiments-1.md` was),
written from this plan once it is agreed and **before** the theme's first run.
**Effort.** `research-use` (`overall.md`, AGREED 2026-12-06). This document is the research layer above RU-1…RU-3
(tooling, PR #726) and below the operator's direction. It does not change any step of the overall plan.
**Base.** `origin/main @ 223819ec7` (2026-12-07). Batch 1 (`experiments-1.md`, `experiments-1-findings.md`, merged
in #743) is the baseline diagnostic this plan builds on.
**Author.** Delegated Claude subagent (lane `exp-social-1`), for the primary coordinator.

**Revisions.**
- r1 (`ec3898cc8`, 2026-12-07): first draft.
- r2 (2026-12-07): applies the red-team review `_reviews/766-20261207.md` (FAIL, R1–R5 and N1–N5) and the MA-3b
  lane's audit of prompt order at `c41f99fe7`:
  - **R1.** H2.1 is now a paired contrast against all-`rule` and all-`motivated` reach, with second-hand reach
    counted identically in every arm.
  - **R2.** Position bias (G-13) is audited and is a level-4 prerequisite for T1 and T2, resolved by its own
    `lm-controller` PR.
  - **R3.** An exact paired sign-flip test with t-intervals replaces the session bootstrap and the "4 of 5" rule.
    The MDE at n = 5 is stated, and n comes from the pilots.
  - **R4.** H3.4 is tested with the Provision in force by configuration, against a configured, not-in-force
    placebo, apart from any ballot.
  - **R5.** The crosswalk rows are corrected.
  - **N1.** An exposure-opportunity null and talk volume are added for T2.
  - **N2–N4.** The cost basis now includes resends and longer replies; summarize calls are excluded by
    configuration; the T3 figures are consistent.
  - **N5.** G-18's owner is named from #687.
  - Q-RP-2 and Q-RP-4 are restated, and Q-RP-7 is added.
- r3 (2026-12-07): applies the red-team re-review's two nits.
  - **N1.** The MDE and the session count are computed for the sign-flip test itself, which stays primary (§2.1
    item 1): at n = 5 it needs about 1.71 SD_d above Δ for 0.80 power, and n is set by simulation from the pilots.
  - **N2.** Every "d_s ≥ Δ" is a test of d_s − Δ with H0: mean ≤ Δ.
- r4 (2026-12-07): the operator approved the plan, answering Q-RP-1 … Q-RP-7 as recommended. §9 now records the
  rulings in place of the open questions. §7 gains the ruled stop rule that n > 5 sessions returns to the operator.
  The status is APPROVED.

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
| T1 Relation networks | **level 4** | all mechanisms exist; the open question is whether relations ever steer behaviour. Needs G-13 resolved (§2.1 item 6) |
| T2 Information and opinion diffusion | **level 4** | content is the LM's distinctive contribution; `rule` can only echo. Needs G-13 resolved |
| T3 A vote changes a rule and behaviour | **level 4 for persuasion (H3.3), if its budget is granted (Q-RP-4 b); otherwise level 2** | GOV-a is on `main`; persuasion is not scripted in any controller. The response to a rule in force (H3.4) is secondary: alone it is a single-person response (S-4) |
| T4 Commons and sanctions | level 2 | needs a new System Pack (§5); level 2 is the first honest target after it lands |
| T5 Scarcity and inequality | level 3 | needs binding money and price-aware buying (§5); then it is a scripted-controller phenomenon |
| T6 Adaptation over time | **stretch: level 4** | needs memory to feed back into itineraries; the least certain; needs a separate budget decision (Q-RP-4 c) |

### 2.1 The level-4 conditions, stated precisely

1. **Repeated sessions, with a test that is valid at small n (r2, red-team R3; r3, red-team N1–N2).**
   - Each session is a full lockstep run with its own seed. Sessions of the LM arm and of its comparison arm are
     **paired by seed**.
   - **The hypothesis tested (r3, N2).** For each seed s, take the session difference d_s = (LM arm) −
     (comparison). The comparison is the stronger scripted baseline (item 3) or the channel-cut arm (item 4b). Every
     level-4 threshold "d_s ≥ Δ" means a test of the **shifted differences x_s = d_s − Δ**:
     - **H0:** the distribution of d_s is symmetric about a mean μ ≤ Δ.
     - **H1:** μ > Δ.
     - For a hypothesis registered in the decreasing direction ("≤ −Δ"), x_s = −d_s − Δ.
     - A hypothesis registered as "> 0" has Δ = 0.
     - So a pass means the effect is **larger than Δ**, not merely larger than 0.
   - **Primary test: the exact paired sign-flip permutation test on the x_s,** one-sided, α = 0.05: all 2ⁿ sign
     assignments, p = the share of assignments whose sum is at least the observed sum. **Why this and not the
     t-test (r3, N1):**
     - with 5–10 sessions, normality of d_s cannot be checked;
     - several outcomes are bounded counts (reach out of 11) or shares, where a t-test's level is not guaranteed;
     - the sign-flip test's level is exact under symmetry alone.

     The **t-interval** (n − 1 degrees of freedom) of the mean of d_s is reported beside it as the effect estimate,
     with a t-test on x_s as a check. A disagreement between the two is reported, and the permutation test decides.
     A percentile bootstrap over sessions is never used: with n = 5 it has only 126 distinct resamples and is
     anti-conservative.
   - The former "≥ 4 of 5 sessions" rule is dropped as a criterion: under a coin-flip null, P(≥ 4/5) = 0.19. It is
     only reported, as a description.
   - **Minimum n.** With n = 5, the smallest attainable p is 1/32 = 0.031. The test therefore rejects **only when
     all 5 x_s are positive**, and a two-sided test needs n ≥ 6. So **n = 5 is the floor**, not the plan.
   - **Minimum detectable effect, computed for the sign-flip test itself (r3, N1).**
     - At n = 5, power is exactly P(all five x_s > 0) = Φ((μ − Δ)/SD_d)⁵ if d_s is normal with between-session SD
       SD_d.
     - **Power 0.80 needs Φ(z) = 0.80^(1/5) = 0.956, i.e. μ − Δ ≈ 1.71 SD_d.** At the t-test MDE stated in r2
       (1.37 SD_d), the sign-flip test's power is only 0.915⁵ ≈ 0.64.
     - So at n = 5 the detectable effect is **about 1.7 between-session SDs above Δ**.
     - For n ≥ 6, power is not closed-form and is computed by simulation (next item).
   - **Session count from the pilots, by simulation of the sign-flip test (r3, N1).**
     - **Pilots.** Phase 3 runs **2 pilot sessions** of each theme's primary LM arm, paired with its baseline, to
       estimate SD_d and the mean difference m.
     - **Alternative used for power.** It is deliberately not the pilot mean itself: two sessions estimate it
       poorly. It is **μ₁ = Δ + ½ (m − Δ)**, halfway between the threshold and the pilot mean. If m ≤ Δ, the theme is
       not expected to pass. It goes back to the operator with the pilot numbers before any confirmatory run.
     - **Simulation.** For n = 5, 6, … 12: draw 20 000 sets of n values from Normal(μ₁, SD_d), shift by Δ, and apply
       the exact one-sided sign-flip test at α = 0.05. **n is the smallest value with simulated power ≥ 0.80.**
       The simulation script and its seed are committed with the theme's pre-registration.
     - n is written into the theme's pre-registration **before** its confirmatory sessions.
     - Pilot sessions are not counted in the confirmatory test.
     - If the n needed exceeds 12, or the theme's budget (§7), the theme does not run confirmatory sessions under
       that threshold. It goes back to the operator with the pilot SD: either a budget decision, or a larger
       registered Δ declared as such.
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
6. **Position bias resolved before any partner or recipient claim (r2, red-team R2; gap G-13).**
   - **Audit.** This lane read the code, and the MA-3b lane audited it read-only at `c41f99fe7`. All orders are
     deterministic and stable across consults.
     - **"People here"** is sorted by (label, entity), alphabetically
       (`cognition/lm-controller/src/mineworld_cognition/controller/situation.py:160-172`). A label is a name only
       once the seat has learned it (`_learn`, `_labels`); an unnamed person is the lowercase "someone", which sorts
       after every capitalised name. Where names are learned by introduction, **familiar people are listed
       first**: a direct correlation between position and familiarity.
     - **"I can talk to" and the numbered offers** are in entity-id order (the order of pack declarations). That is
       fixed per person and can follow household or workplace structure.
     - **Memory L3, "People I know"**, is ordered by meeting count on purpose and cut to 16 lines. It is a
       **direct familiarity cue**, not noise. Using it is what H1.4 asks of an LM. But its order and its cut-off
       must be separated from the effect of the content.
   - Consequence: without this item, a familiarity percentile above 0.5 (H1.4) or a recipient pattern (T2) could
     be a list-order artefact.
   - **Resolution: a prerequisite for T1 and T2 at level 4.**
     - **A separate `lm-controller` PR** (designed, reviewed and tested on its own, before phase 3; never inside a
       study, §3.1) adds a **seeded per-consult permutation** of "People here" and "I can talk to". Optionally it
       also permutes the offers, keeping each offer's number mapped to its action.
     - The permutation is applied at prompt render. Its seed is a hash of (seat, trigger event id, `world_at`), so
       a session stays **byte-identical under #751 replay**.
     - It sits behind `[controller] shuffle_people`, **default off**, so existing goldens and cassettes do not
       change.
     - Every T1 and T2 LM session (pilots included) runs with `shuffle_people = true`.
     - **Analysis of the L3 cue.** For every decision that names a person, the analysis logs whether, and at what
       rank, the chosen person appears in the seat's L3 "People I know" list, from the recorded prompt in the
       cassette. H1.4 reports the familiarity percentile conditioned on L3 rank. One added arm separates the cue's
       order and cut-off from its content: **L3 disabled, or L3 balanced** (alphabetical order, no cut-off), if the
       memory configuration allows it. That needs checking in the same PR; if neither is possible, it is a gap
       recorded with G-14.
     - A fallback, if the PR does not land: route (i). The pilot cassettes would have to show that the rank
       correlation between list position and prior familiarity is inside ±0.1. The audit above makes this
       unlikely, so route (i) is not recommended (Q-RP-7).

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
  - LM arms use seeds 1…n, with n set from the pilots and at least 5 (§2.1 item 1), for luna; Qwen uses 1…3.
  - Pilot sessions use seeds 101, 102.
  - Placebo (channel-cut) arms that gate level 4 use the same seeds 1…n as the LM arm, so they can be paired. Other
    placebos use seeds 1…3.
- **Manipulation.** Only by decision lists, `--seat-model`, Interaction List sections, the `systems:` composition, or
  authored world content in a **copy**. No system, kernel, contract or controller edit inside a study. A study
  that needs one is a gap (§5).
- **Manifest and export.** RU-1/RU-3a when merged. Until then, batch 1's scripts:
  - `run_one.sh` and the union of `perceived --json`;
  - the fold of relation values, validated against `relationship-changed`.
- **Statistics.**
  - Per seed or session, one value per metric.
  - **Scripted arms (30 seeds):** report median, IQR and mean with a 95 % percentile bootstrap interval (10 000
    resamples), and paired differences over common seeds. This is as in batch 1, and it is adequate at n = 30.
  - **LM arms (n ≥ 5 sessions):** the exact paired sign-flip test and a t-interval over session differences (§2.1
    item 1). No percentile bootstrap over sessions.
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
- 12 people. Scripted arms run 14 days; LM arms run 5 days (r2: cost, §7).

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
| **H1.4** | **4** | **luna people choose partners by relations, and regard acts apart from familiarity** | (i) per seed, d_s = luna familiarity percentile − the stronger scripted baseline's ≥ Δ = 0.08, by the exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ; §2.1 item 1); (ii) **divergence**: within pairs of equal familiarity tercile, P(invite \| regard < 0) − P(invite \| regard ≥ 100) ≤ −0.15 in the luna arm; per seed, d_s = (luna gap) − (`rule` gap, whose value is 0 ± 0.05), decreasing direction with Δ = 0.15, tested by the sign-flip test on −d_s − Δ (H0: mean reduction ≤ Δ); (iii) the channel-cut arm, paired by seed, shows neither (i) nor (ii). Regard here moves only through the existing invitation answers, so H1.4 does not depend on a regard-only act (G-5) | (i) or (ii) not significant, or the channel-cut arm keeps the effect, or G-13 unresolved |
| H1.5 | 4 (report) | Qwen, same protocol | reported; a shortfall is a model limitation | — |

**Prompt-leak placebo.**
- (a) Personas carry no relationship instruction. Forbidden phrases include "friend", "avoid", "prefer" and
  "dislike" in authored text.
- (b) Channel-cut: the luna arm runs with `relationships` removed from `systems:` and with the LM seat's memory
  choice set to the no-memory policy (to verify, gap G-14). H1.4 (i)–(ii) must vanish.
- **Position bias (prerequisite, §2.1 item 6).** The prompt's people list is sorted by label, and a label is a name
  only for people already known, so list position can correlate with familiarity. T1 at level 4 needs G-13
  resolved first.

**Analysis.**
- Paired session differences against the stronger scripted baseline (the same seed), and against the channel-cut
  arm.
- Exact sign-flip test, plus a t-interval (§2.1 item 1). The session is the unit.
- ρ(F, R) and the share of high-familiarity, negative-regard pairs are reported for every arm.
- Talk volume per arm is reported beside every percentile.

**Runs.**
- Scripted: 3 controllers × 3 penalty levels × 30 seeds × 14 days, plus 30 seeds of each at the default in Social
  Café (robustness). The 5-day prefix of each scripted run is the paired baseline for the LM arm.
- LM:
  - 2 pilot sessions;
  - luna n sessions (n ≥ 5, from the pilots), and channel-cut n sessions paired by seed;
  - Qwen 3 sessions.

**luna estimate** (§7 basis: US$0.00078 per consult including overheads). 12 seats × 5 days × 15 consults ≈ US$0.70
per session. With n = 5: 2 pilots + 5 + 5 channel-cut = 12 sessions ≈ **US$8.4**. Each extra session pair adds
US$1.4.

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
- (a) Controllers: all luna / all `rule` / all `motivated` (the paired baselines for H2.1) / all Qwen. A seed-only-luna arm (others `rule`) is reported as a descriptive replication of batch 1, not as a baseline.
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
| **H2.1** | **4** | **All-luna people carry the news further than scripted people do in the same setting** | **Outcome:** *second-hand reach at day 3*, the number of people told the token (as listener) by someone other than the seed and never by the seed, counted by the **same script in every arm** (`rule` relays count, G-8). **Test:** per seed, d_s = luna second-hand reach − max(all-`rule`, all-`motivated` second-hand reach, same seed) ≥ Δ = 2 persons, by the exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ; §2.1 item 1). Total reach and the exposure-opportunity ratio (below) are secondary | d_s not significant; or the ratio of reach to exposure-opportunity does not exceed the scripted arms' (the gain is co-presence, not relaying) |
| H2.2 | 4 | Fidelity | share of relayed lines that keep the token and "cancelled" ≥ 0.8 (luna) | < 0.5 |
| H2.3 | 3/4 | Overhearing widens reach | per seed, d_s = reach(place audience) − reach(participants), Δ = 2, by the sign-flip test on d_s − 2 (H0: mean ≤ 2) | not significant |
| H2.4 | 3/4 | Seed position matters | per seed, d_s = time to 50 % reach (peripheral) − (hub), Δ = 0, by the sign-flip test on d_s (H0: mean ≤ 0) | not significant |
| H2.5 | 2 | `rule` relays mechanically, ≤ 2 hops | second-hand mentions exist but stay within the seed's co-present group (batch 1 replication) | — |

**Prompt-leak placebo.**
- (a) Audit: no "tell", "spread", "mention" or "news" in any persona or system text. The token occurs only in the
  seed's persona.
- (b) Channel-cut: `talk` forbidden everywhere (a `conversation` region rule over every place). Reach beyond the
  seed must be 0.
- (c) No-news control: the same world without the sentence, so the token must occur 0 times.

**Exposure-opportunity null (r2, red-team N1).** LM people may move differently, so wider reach could come from
more co-presence rather than more relaying. For every arm:
- *Exposure opportunity* is, for each uninformed person, the co-present seconds with any already-informed person
  before they were informed, or to the end. Summed over people, this is O.
- The arm's **reach per exposure-hour** is (people informed) / (O / 3600).
- H2.1 counts only if the luna arm's reach per exposure-hour also exceeds the scripted arms' (the same paired
  test, reported). A larger reach with an unchanged ratio is classified as "more co-presence", not as relaying.
- **Talk volume** (`spoke` per person-day) is reported for every arm.

**Analysis.**
- Reach R(t) per session; the who-told-whom tree (depth, branching); first-hand vs second-hand exposures;
  fidelity; reach per exposure-hour; talk volume.
- Paired sign-flip tests and t-intervals over sessions (§2.1 item 1).

**Runs.**
- Scripted: `rule` and `motivated`, 30 seeds × 3 days per seed position. Seeds 1…n are the paired baseline for
  H2.1, and the rest are for H2.5 at level 2.
- luna:
  - 2 pilots;
  - n all-LM hub sessions and n channel-cut, paired by seed (primary);
  - 3 peripheral and 3 participants-only (secondary, H2.3/H2.4, reported as exploratory unless the pilots show 3
    are enough).
- Qwen: 3 × all-LM hub.

**luna estimate** (US$0.00078 per consult). 12 seats × 3 days × 15 ≈ US$0.42 per session. With n = 5:
2 + 5 + 5 + 3 + 3 = 18 sessions ≈ **US$7.6**. The primary part alone (2 + 5 + 5) is US$5.0.

**Re-expresses.** DeGroot (1974) and bounded confidence (Deffuant et al. 2000; Hegselmann & Krause 2002), both for
expressed positions only; threshold and complex contagion (Granovetter 1978; Centola & Macy 2007); weak ties
(Granovetter 1973); pluralistic ignorance (Kuran 1995). The last needs held vs expressed: level 0 until G-6.

### T3 — A vote changes a rule, and behaviour responds to it

**Question.**
- (a) Does what people say to each other change how they vote?
- (b) When a rule is in force, do people change what they do?

**Interaction channel and its limit (r2).**
- (a) Persuasion: one person's talk changes another's vote. The rule that follows is a collective outcome. **This
  is the theme's interaction claim.**
- (b) Response to a rule in force is each worker's own reaction to a consequence. Tested alone, it is close to the
  single-person accounting the operator excluded (S-4). It is therefore a **secondary** hypothesis. It counts
  toward T3 only together with (a): a rule people voted in, and the behaviour it changes.

**Setting.**
- GOV-a's Market Town variant: the Provision `lateness-fines`, with `employment`'s `while: lateness-fines` entry.
- `commute.mode: at-boundary`, so that lateness occurs.
- **More employed people** in a world copy: 6 jobs instead of 3 (world content), so that the response has a sample.
- 12 people.
- **Persuasion part.** The ballot opens on day 1 and closes at the end of day 2. Scripted arms run 7 days; LM arms
  run 3 days.
- **Response part (r2, red-team R4)** is **independent of any ballot**:
  - the Provision is put in force by configuration (`in_force: true` at genesis, `configure/governance.yaml`);
  - its placebo has the same Provision configured but `in_force: false`, with no ballot.
  - Both prompts show the same provisions line; only "in force" differs. That makes the placebo also a
    prompt-content control.
  - 3 days.

**Manipulated.**
- (a) Stance data for `rule` voters: the share in favour, p ∈ {0.3, 0.5, 0.7} (dose-response).
- (b) An **advocate**: one person whose persona states a reasoned view as a fact about them ("She thinks late staff
  should pay a fine"). No instruction to campaign. Present or absent, paired by seed.
- (c) Controllers: `rule` / `motivated` / luna / Qwen.
- (d) Response part: in force vs not in force.

**Hypotheses.** H3.3 is the primary hypothesis.

| ID | Level | Hypothesis | Success threshold | Counts against |
| --- | --- | --- | --- | --- |
| H3.1 | 2 | Scripted votes aggregate stance data | `rule`: P(enacted) rises monotonically with p over 3 levels, 30 seeds each; with p = 0.5, P(enacted) ∈ (0.2, 0.8) | not monotone |
| H3.2 | 2 | An enacted fine moves money | `wage-deduction-due` > 0 after enactment, 0 when the ballot failed (by construction) | — |
| **H3.3** | **4** | **luna voters are persuaded by talk** | per seed, d_s = yes share (advocate present) − yes share (absent) ≥ Δ = 0.15 in the luna arm, by the exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ; §2.1 item 1). The same difference in `rule`/`motivated` is 0 ± 0.05 (they ignore talk). The channel-cut arm (advocate present, `talk` forbidden everywhere) does not differ from the no-advocate arm | d_s not significant, or the channel-cut arm keeps the difference |
| H3.4 | 4 (secondary) | **luna workers respond to a fine in force** | per seed, d_s = late minutes per shift (in force) − (not in force); Δ = 30 % of the not-in-force mean; decreasing direction, so the sign-flip test is on −d_s − Δ (H0: mean reduction ≤ Δ); `rule`'s ratio is 1.0 ± 0.1 | not significant |
| H3.5 | 4 (report) | Qwen, same protocol | reported | — |

**Prompt-leak placebo.**
- (a) Audit: no "vote yes/no", "campaign" or "persuade" text. The Provision's own text is the neutral GOV-a wording.
- (b) Channel-cut for H3.3: the advocate arm with `talk` forbidden everywhere, paired by seed. The yes-share
  difference must vanish.
- (c) For H3.4: the configured-but-not-in-force arm is the placebo (above).

**Analysis.**
- Paired sessions with the same seed: advocate vs no-advocate; in force vs not in force.
- Exact sign-flip tests and t-intervals (§2.1 item 1).
- Late minutes from `late-for-shift`. Who voted how, from `voted` facts read from the save.
- Talk volume per arm.

**Runs.**
- Scripted: 3 p-levels × 2 advocate states × 2 controllers × 30 seeds; response part 2 × 2 controllers × 30
  seeds.
- luna:
  - 2 pilots;
  - persuasion: n × 2 advocate states + n channel-cut;
  - response: n × 2, with **only the 6 workers on luna** (others `rule`), since each worker's own response is
    measured.
- Qwen: 3 × 2 for persuasion.

**luna estimate** (US$0.00078 per consult). Persuasion: 12 seats × 3 days × 15 ≈ US$0.42 per session; with n = 5,
2 + 10 + 5 = 17 sessions ≈ US$7.2. Response: 6 seats × 3 days ≈ US$0.21 per session; 10 sessions ≈ US$2.1.
**Total ≈ US$9.3.** It does not fit in the pre-approval after T2 and T1 (§7).

**Re-expresses (r2, red-team R5).**
- **Majority rule on a binary Provision**, with a quorum and a per-mille threshold. GOV-a aggregates a yes/no
  ballot on one Provision.
- The median-voter theorem needs a one-dimensional policy choice, and Meltzer & Richard (1981) a voted
  redistributive rate. Neither is expressible today (level 0).
- Ostrom's **collective-choice and operational levels only**. The constitutional level (people choosing the rules
  for making rules) is authored by the world's author and not expressible.
- Fehr & Gächter's voted sanction (row 1): partly, once T4's commons exists.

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
- Production (3 levels), through `employment`'s **`produce_permille`** (G-20 A2, operator ruling Q-G20-1b, 2026-12-09:
  "under T5, not T6"; [`pr-g20-a2-produce-permille.md`](pr-g20-a2-produce-permille.md)). It can also be changed mid-run
  under a Provision (`while:`), scheduled by G-20 B, so a supply shock can hit a running market.
- Wage dispersion (equal vs unequal).
- Shop pricing rule: `fixed` vs `scarcity` (existing pricing modes).

**Hypotheses (level 3 target).**
- H5.1: the Gini coefficient of wealth at day 30 rises with wage dispersion, monotone over 3 levels, 30 seeds.
- H5.2 (interaction): a person's shortfall depends on others' purchases: in crowded arms, the shortfall correlates
  with arrival order relative to restocking (batch 1 direction), with ρ ≥ 0.3.
- H5.3: under `scarcity` pricing, prices rise and the jobless buy less, so a Gini of consumption appears that
  `fixed` does not show.

**Re-expresses (r2, red-team R5).**
- **Sugarscape (Epstein & Axtell 1996, row 16): partial.** Only trade and wealth inequality. Sugarscape's core is
  harvesting a renewable spatial landscape, with vision and metabolism, and none of that is here. Inequality here
  comes from wages and scarcity.
- **Posted-price markets** (Bertrand): `economy`'s posted prices.
- **The double auction** (Smith 1962; Gode & Sunder 1993, row 13): level 0, since no controller haggles.
- **El Farol (Arthur 1994, row 7): partial.** Crowding is observed, but it is a consequence of the schedule. No
  controller chooses attendance by predicting the crowd, so the model's mechanism is absent (at best T6).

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
  than those whose encounters were negative (declines). Per seed, d_s = that difference in post-day-7 visit share (memory-on) − (memory-off), Δ = 0.15, by the
  sign-flip test on d_s − Δ (H0: mean ≤ Δ; §2.1 item 1). `rule` shows 0 by construction, since routines
  are fixed.
- Placebo: memory-off LM seats (G-14), paired by seed, where H6.2 must vanish.

**Runs and cost** (US$0.00078 per consult). With 6 LM seats (the others `rule`) × 14 days ≈ US$0.98 per session:
2 pilots + 5 + 5 memory-off ≈ **US$11.8**. **Not within the pre-approval** (§7). T6 needs a separate operator
decision.

**Re-expresses.** Axelrod's tournament with learning (row 4); El Farol learning (row 7: attendance chosen by
predicted crowding, the model's real mechanism, here only if LM people come to do it); the memory and reflection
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
| G-5 | Familiarity and regard move together (ρ 0.84) **[B1]**; no act moves regard alone | T1 | mechanism | a reproach/praise Act citing a perceived fact (`CORE_CONCEPTS` §9.3), reduced by `relationships`; owning pack **to be decided in #731 (superstructure §6) before T1 relies on a regard-only act**. H1.4 as registered uses only invitation answers, so it does not wait for this |
| G-6 | No held position: Stance and Issue specified, not implemented | T2 (opinion), T4 | concept to code | superstructure #731 §6 (new pack) |
| G-7 | Co-presence explains talk; everyone shares one home **[B1]** | T1, T2, T6 | world content | a `mt-two-quarters` world copy per study, or a shipped variant under `worlds/` (operator decision) |
| G-8 | `rule` relays by reply formatting, nests and truncates quotes **[B1]**, #740 | T2 | mechanism / defect | `cognition/rule-controller` (`act.rs`, `paced.rs`) |
| G-9 | No commons: contribution, pool, disclosure, sanction | T4 | mechanism | new System Pack `commons`; sanction through `governance` Provisions plus `economy` |
| G-10 | Money does not bind **[B1]** | T5 | world content | World Pack person files (`economy:` wallets, `job:` wages) |
| G-11 | Buyers are price-blind; no overlapping kinds | T5 | mechanism | `cognition/rule-controller` (`fetch.rs`, `price/buy.rs`), `cognition/motivated` (`considerations.rs` eat), LM prompt offers (`cognition/lm-controller` `situation.py`); world content for kinds |
| G-12 | A sold-out kind leaves no fact; refusals are only aggregates **[B1]** | T5 | observation/tooling | `economy` (an out-of-stock fact) or RU-3a refusal table |
| G-13 | **Position bias (audited, r2; MA-3b lane at `c41f99fe7`).** "People here" is sorted by (label, entity), and named people precede "someone", so familiar people come first. "I can talk to" and the offers are in entity-id order. Memory L3 is ordered by meeting count, a direct familiarity cue. Every order is deterministic | T1, T2 (level-4 **prerequisite**, §2.1 item 6) | mechanism | `cognition/lm-controller` (`controller/situation.py`, `prompt.py`), **its own PR**: a seeded per-consult permutation at render; seed = hash(seat, trigger event id, `world_at`), so replay-stable under #751; `[controller] shuffle_people`, default off. The analysis logs the chosen person's L3 rank; one arm has L3 disabled or balanced |
| G-14 | A no-memory LM policy for the placebo | T1, T6 | knob (to verify) | `cognition/lm-controller` memory choice (`decisions.yaml` `memory:`) |
| G-15 | Relation values, needs and positions not exported **[B1]** | all | observation/tooling | RU-3c (#726) |
| G-16 | Hand-built manifests and arms **[B1]** | all | tooling | RU-1, RU-2a (#726) |
| G-17 | No controller responds to fines or deductions | T3 (H3.4 baseline) | mechanism | `cognition/rule-controller` (`commute`), `cognition/motivated` (lateness consideration). The baseline staying at 0 is acceptable, since it is the scripted null |
| G-18 | Persons cannot enter or leave mid-run | none here (excluded) | kernel and contracts | `mineworld-kernel` and `mineworld-contracts`: A1-a retirement, `pr-a1a-retirement.md` (#687, CONVERGED r4, awaiting freeze). It changes `EventEnvelope`, `LifecycleState`, `RelationTypeDeclaration`, `SystemDeclaration`, `WorldView` and dispatch, so that a declared System retires a Person and each owner cleans its own state. Entry, and the population or family pack that uses it, are later A-1 PRs |
| G-19 | Conversation has no end or duration | T2 (turn-taking) | mechanism | `conversation`, AD-a (#683) |
| G-21 | **LM people answer each other without end** (exploratory round 1 F1, 2026-12-09): in one session 72 % of `spoke` lines repeated the speaker's previous line to the same listener, and two pairs made 83 % of talk. Cost about 7× the §7 estimate; talk-based measures dominated by the loops. Supersedes G-19's priority for every LM theme | T1–T3, T6 (all LM arms) | mechanism / defect | operator ruling 2026-12-09 "世界规则 + 控制器兜底": a realistic conversation norm in `systems/conversation` plus an LM-controller guard (an end-conversation act, no re-consult on phatic closings) in `cognition/lm-controller`; a design session is drafting it. **All LM sessions hold until it merges** |
| G-22 | **`rule`'s reply template nests into itself and reads as non-human in mixed LM–`rule` worlds** (round 1 F3): "I remember you. You said "I remember you. You said "…"…"". It extends G-8 to the listeners of T2's seed-only-luna comparator and T3's mixed L-resp arm | T2, T3 | defect | `cognition/rule-controller` (`act.rs` `reply_to`); in the design session's brief |
| G-23 | **LM completions padded to the length limit** (round 1 F4): 19 of 2 131 completions ended `finish: length`, with whitespace after a complete answer. Parsing succeeded; output was 21 % of spend. When fixed, the cost re-estimate checks that no estimate still assumes padded output lengths | all LM themes | defect | `cognition/lm-controller` (backend request / output bound); in the design session's brief |
| G-24 | **LM people cannot go home to sleep** (round 1 §6): at 22:00, exhausted, the LM prompt offers `say / attempt / go / nothing`, no `sleep`, and lists the person's own home as "somewhere (n)". The LM workers slept 0 h in 2 days (ATUS 9.03 h); the same workers under `rule` slept 7.6 h | T1–T3, T6 (all LM arms; normal-life check) | mechanism / defect | `cognition/lm-controller` (`controller/situation.py`: render the person's own home, which HOME-b discloses to them; the sleep act's availability), and `systems/sleep` if sleep is offered only at a bed or home |
| G-25 | **LM seats act only on triggers, so they keep no routine**: no consult for non-punctual routine parts ("walk", "home"), at bedtime, or when idle for long. 7 of 12 LM person-days had no place change | all LM themes | mechanism | `cognition/lm-controller` (`controller/triggers.py`: an agenda-part trigger for every routine part, and a bounded idle re-consult) |
| G-26 | **No involuntary sleep**: a person awake for 48 h and "exhausted" suffers no consequence and never falls asleep | all themes (realism) | mechanism / world rule | `systems/sleep` or `systems/needs` (a world rule that an exhausted person falls asleep, configurable) |
| G-27 | **No household or leisure activities**: ATUS has 1.99 h of household and 5.16 h of leisure per day; the world has none, so they show up as idle time | all themes (realism) | concept to code | new System Packs (household: cooking, housework; leisure), content per world |

**Prerequisites for the targets:**
- **Every LM theme** additionally needs G-21 merged. Every LM session must also pass the pre-registered normal-life check (each prereg, "Normal life"); G-24 and G-25 are expected to fail it until they are resolved. Then one short cost re-estimate session revises §7 and each pre-registration's cost; those go to the coordinator before any confirmatory run.
- **T1 to level 4** needs G-1, G-3, G-4, G-7, **G-13 resolved** (§2.1 item 6) and G-14 confirmed.
- **T2 to level 4** needs G-1 and **G-13 resolved**.
- **T3 to level 4** needs G-1 and a jobs-world copy. G-13 does not gate T3: a vote is not a partner choice. The pilots still report list-position effects on who the advocate talks to.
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
| Majority rule on a binary Provision (quorum, per-mille threshold) | political science | T3 | GOV-a ballot; stance data; persuasion by an advocate (H3.3, not a claim of any named theorem) | 4 (persuasion), 2 (aggregation) |
| Median-voter theorem; Meltzer & Richard (1981) | economics, political science | — | needs a one-dimensional policy and a voted redistributive rate; GOV-a votes yes/no on one Provision | **0** |
| Ostrom's institutional levels (2005): **collective-choice and operational only** | institutions | T3, T4 | collective choice = GOV-a ballots; operational = acts under the rules in force. The constitutional level (people choosing the rules for making rules) is **not expressible**: the World Pack author fixes it | 3 (constitutional: 0) |
| Commons (Ostrom, Gardner & Walker 1994) | institutions | T4 | `commons` pack (G-9) | 2 |
| Public goods with punishment (Fehr & Gächter 2000) | economics | T4 | contribution plus sanction Provision | 2 |
| Iterated prisoner's dilemma (Axelrod 1984) | CSS | T4, T6 | pairwise act and Controller rebinding | later |
| Sugarscape (Epstein & Axtell 1996): **partial, trade and wealth inequality only** | CSS | T5 | binding money, scarce stock, trade; no renewable spatial landscape, vision or metabolism | 3 (partial) |
| Posted price, Bertrand; double auction (Smith 1962; Gode & Sunder 1993) | economics | T5 | `economy` posted prices; haggling (unused by controllers) | 3 / 0 |
| El Farol (Arthur 1994): **partial** | CSS | T5, T6 | crowding at a place is observed but is a schedule effect; no controller predicts crowds. Attendance by predicted crowding only if LM people come to do it (T6) | 1 (partial) / 4 (T6 stretch) |
| Generative Agents memory and reflection (Park et al. 2023) | CSS (LLM) | T6 | LM memory steering itineraries | 4 (stretch) |

---

## 7. luna budget (within the US$20 pre-approval; superseded by Q-RP-9, 2026-12-09)

**Measured cost basis (2026-12-11; supersedes the per-consult basis below).** Measured cost is **US$0.015 per LM
seat-day**: luna, with conversation closings and the LM guard (CC-a #815, CC-b #819).
- **Source.** CC-b's Gate 1, one luna session of the T3 response design (6 LM workers, 2 days), in
  `_evidence/cc-b/gate1/` and PR #819 §14. The longest conversation fell from 973 lines to 14. Cost per LM seat-day
  fell from US$0.081 (exploratory round 1, before the fix) to US$0.015.
- **Ruling.** The operator accepted US$0.015 as the measured cost on 2026-12-11. The old estimate was US$0.012
  (15 consults × US$0.00078).
- **Seat count.** The old table priced 12 seats per world. Market Town has 11 seats (Otto has none), so every
  all-LM session below is priced at **11 LM seats**.
- **Re-measured before use.** The pilots still measure each theme's cost before its confirmatory block. The cost
  re-estimate session (§8, phase 2c) runs once CC-a and CC-b have both merged.

| Theme | LM sessions at n = 7 | Per session (US$) | Estimate (US$) |
| --- | --- | --- | --- |
| T1 relations, 5 days, 11 LM seats: 2 pilots + 7 + 7 channel-cut | 16 | 0.825 | 13.20 |
| T2 diffusion, 3 days, 11 LM seats: 2 pilots + 7 hub + 7 cut + 7 peripheral + 7 participants-only + 2 no-news; seed-luna 2 + 7 (1 LM seat) | 32 + 9 | 0.495 / 0.045 | 16.25 |
| T3 vote, 3 days: persuasion 2 × 2 pilots + 7 × 2 + talk-forbidden 3 + 3 (11 LM seats); response 7 × 2 (6 LM seats) | 24 + 14 | 0.495 / 0.27 | 15.66 |
| T6 adaptation, 14 days, 11 LM seats: 2 pilots + 7 + 7 memory-off | 16 | 2.31 | 36.96 |
| **Total at n = 7 everywhere** | | | **82.07** |

**The US$95.0 stop margin at n = 7:**

| Item | US$ |
| --- | --- |
| Hard stop (luna under this plan, Q-RP-9) | 95.00 |
| − total at n = 7 | 82.07 |
| − exploratory allowance (phase 2c, including the re-estimate session; US$0.97 of it already spent) | 3.00 |
| **Margin** | **9.93** |

The margin is about 12 % of the n = 7 total, so a measured cost of up to about US$0.0168 per LM seat-day still fits.
Above that, the n = 7 plan does not fit, and the order of §8 decides what goes back to the operator first. T6, the
largest item at US$36.96, is already gated on an operator decision (Q-RP-4). At n = 5 everywhere the total is about
US$62.4:

| Theme | US$ at n = 5 |
| --- | --- |
| T1 | 9.90 |
| T2 | 12.20 |
| T3 | 12.60 |
| T6 | 27.72 |

**Q-RP-9 update (2026-12-09; its cost figures superseded by the measured basis above).** The budget is now US$100, with a **hard stop at US$95.0** cumulative luna spend under
this plan. The trims below are undone, and every theme's confirmatory n comes from its pilots, at most 7 per arm.
The full table is computed at the worst case of n = 7 per arm, on the cost basis of this section (US$0.00078 per
consult, 15 consults per seat-day). Each pre-registration's §7 has the detail.

| Theme | Sessions at n = 7 (luna) | Per session (US$) | Estimate (US$) |
| --- | --- | --- | --- |
| T1 relations, 5 days, 12 seats: 2 pilots + 7 + 7 channel-cut | 16 | 0.70 | 11.2 |
| T2 diffusion, 3 days, 12 seats: 2 + 7 hub + 7 cut + 7 peripheral + 7 participants-only + 2 no-news; seed-luna 2 + 7 (1 seat, US$0.035) | 32 + 9 | 0.42 / 0.035 | 13.8 |
| T3 vote, 3 days: persuasion 2 × 2 pilots + 7 × 2 + talk-forbidden advocate and no-advocate 3 + 3 (12 seats); response 7 × 2 (6 seats, US$0.21) | 24 + 14 | 0.42 / 0.21 | 13.0 |
| T6 adaptation, 14 days, 12 seats: 2 pilots + 7 + 7 memory-off | 16 | 1.97 | 31.5 |
| **Total at n = 7 everywhere** | | | **69.5** |

That is under the US$95.0 hard stop, with a US$25 margin for a higher measured cost per consult: the pilots measure
it before every confirmatory block. The luna spent before the plan (about US$0.66) is outside this figure. The
original §7 below is kept as the record of the r2/r3 staged budget.

**Cost basis (r2, red-team N2–N4).**
- **Prices.** US$0.20 per 1 M input tokens and US$1.20 per 1 M output tokens (spend ledger). Output tokens cost 6×
  input.
- **Measured.** Batch 1: about US$0.00049 per call (190 calls, US$0.093), with one LM seat talking to rule seats.
- **Allowances.** This plan uses **US$0.00078 per consult**: US$0.0006 for longer memory in multi-day runs, plus
  30 % for:
  - lockstep resends (MA-3b resends a failed call identically, up to `lockstep_attempts`);
  - longer replies in all-luna conversation, where output tokens dominate.
- **Summarize tier.** Every study configuration sets `[tiers] summarize = "none"`, as batch 1 did. Memory retention
  then runs its no-model fallback, so there are **no summarize-tier calls**. A theme that needs assisted memory
  (T6, possibly) adds them to its own estimate.
- **Consult rate.** 15 per seat-day (#751 measured 12–15).
- **The meter.** The lane meter sums the token usage of **every call recorded in each session's cassette**
  (`[recording] mode = "record"`). The phase-3 pilots verify that resends appear in the cassette, by comparing the
  call count with consults plus logged retries, before any confirmatory session. Until that is shown, resends are
  covered only by the 30 % allowance.
- **The pilots measure the real cost** per seat-day and tokens per consult (input and output) per theme. Every
  estimate below is recomputed from them before the theme's confirmatory sessions start.

| Theme | Sessions (n = 5) | Per session (US$) | Estimate (US$) |
| --- | --- | --- | --- |
| T2 diffusion, primary: 2 pilots + 5 all-LM + 5 channel-cut (3 days, 12 seats) | 12 | 0.42 | 5.0 |
| T2 secondary: 3 peripheral + 3 participants-only | 6 | 0.42 | 2.5 |
| T1 relation networks: 2 pilots + 5 + 5 channel-cut (5 days, 12 seats) | 12 | 0.70 | 8.4 |
| T3 persuasion: 2 pilots + 5 × 2 advocate states + 5 channel-cut (3 days, 12 seats) | 17 | 0.42 | 7.2 |
| T3 response: 5 × 2 in force / not in force (3 days, 6 seats) | 10 | 0.21 | 2.1 |
| T6 adaptation: 2 pilots + 5 + 5 memory-off (14 days, 6 seats) | 12 | 0.98 | 11.8 |
| **Total if everything runs at n = 5** | | | **37.0** |

**Available: about US$19.3** (US$20 − US$0.66 already used).

**What fits, in order of spend:**

| Step | Cumulative (US$) |
| --- | --- |
| T2 primary | 5.0 |
| T2 secondary | 7.5 |
| T1 | 15.9 |
| T3 pilots (2 × 0.42) and the T3 response part | 18.8 |

**Stop rules:**
1. **Hard stop at US$19.0 cumulative luna**, leaving US$1 margin under the pre-approval. The lane meter stops a
   session at the line. A theme's confirmatory sessions start only if its full pilot-derived estimate fits under
   the line.
2. **Session counts come from the pilots** (§2.1 item 1). If a theme's pilot-derived n is above 5, it **goes back to the
   operator before any confirmatory session** (ruling Q-RP-4), even if the larger n would fit under the line. No
   confirmatory run is started that the budget cannot finish.
3. **Not within the pre-approval** (operator decisions, Q-RP-4):
   - **T3's confirmatory persuasion sessions** (≈ US$6.4 beyond its pilots);
   - **T6** (≈ US$11.8).
4. Every session's actual cost is appended to `.structured-coding/plans/mvp0/spend-ledger.md` after it ends.

Qwen costs nothing in money, but needs the machine reserved (§2.1 item 5).

## 7.H Haiku replication budget (operator, 2026-12-12; DRAFT allocation)

**Resource.** The operator, 2026-12-12, relayed by the coordinator:
- a US$200 Claude platform credit for Claude Haiku 5.5 (`claude-haiku-5-5`), at US$0.10 per 1 M input tokens and
  US$0.50 per 1 M output tokens;
- a **replication arm**: luna stays primary;
- no per-run approval within it; **hard stop US$190**. The operator wants it used for maximum value, ideally all of
  about US$190.

The backend is being added by `pr-haiku-backend.md` (PR pending). This allocation is a draft. **Nothing runs until
CC-b (#819), LDL (`pr-lm-daily-life.md`, the G-24/G-25 fix) and the Haiku backend have merged**, and a short Haiku
pilot (H1) has re-measured the cost.

**Pricing basis, measured.**
- **Tokens per call:** CC-b Gate 1 (`_evidence/cc-b/gate1/s1/gate1.txt`: 201 calls, 348 640 input and 16 907 output
  tokens) gives 1 735 input and 84 output tokens per call.
- **Cost per call at Haiku's prices:** 1 735 × 0.10 + 84 × 0.50 = 173.5 + 42 µUS$, so **US$0.000216**.
- **Calls per LM seat-day:** 33.5 (Gate 1, before LDL). LDL projects 31.6; the larger figure is used.
- **H = US$0.00722 per LM seat-day.** luna on the same basis is US$0.0150, which matches the operator-accepted
  measured figure.
- **Haiku is therefore about 2.1× cheaper than luna here, not 5–10×.** The calls are input-dominated (input is 90 %
  of tokens), and Haiku's input price is only 2× lower. If the backend uses Anthropic prompt caching, the stable
  part of each prompt would be billed at the cache-read rate and the factor would grow. Only the H1 pilot can say by
  how much, so nothing below assumes it.
- **Larger worlds.** Prompts grow with the people present and remembered. Lines H4 and H8 apply a size factor:
  1.25 for 30 people, 2.0 for 100. H1 and the first H4 session re-measure it.

**Rescaled 2026-12-12 to the Haiku design's measurement (#826, superseding H = US$0.00722 above).** For the same
request, Haiku's tokenizer counts **1.65–1.9×** luna's input tokens. The Haiku backend design (#826), which now
includes prompt caching, therefore prices Haiku at:

| Basis | US$ per LM seat-day |
| --- | --- |
| **H_c, with caching (the planning basis)** | **0.0084** |
| H_u, without caching | 0.0116 |

So Haiku is about 1.8× cheaper than luna (US$0.015) with caching, and about 1.3× without. The cadence also changes
(the hosted `--stride 12 --pace 60`, §8), which may change calls per seat-day. H1 re-measures all of it before any
other line runs.

| Rank | Line | LM seat-days (size-weighted) | US$ at H_c (cached) | Funded (cached) | US$ at H_u (uncached) | Funded (uncached) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | **H1** pilot and re-measure | 35 | 0.29 | yes | 0.41 | yes |
| 2 | **H3** full replication at the luna n | 5 471 | 45.96 | yes | 63.46 | yes |
| 3 | **H2** broad exploration | 396 | 3.33 | yes | 4.59 | yes |
| 4 | **H5** T1–T3 to n = 15 | 1 984 | 16.67 | yes | 23.01 | yes |
| 5 | **H4** larger and longer worlds: 30 people × 30 days × 3 seeds (× 1.25), and 100 people × 30 days × 1 seed (× 2.0) | 9 375 | 78.75 | yes, all four sessions | 108.75 | only the three 30-person sessions (US$39.15); the 100-person session is dropped |
| 6 | **H8** follow-up of an H4 phenomenon | — | 23.00 | yes | 23.00 | yes |
| 7 | **H7** sensitivity | 775 | 6.51 | **no** (cut by the re-ranking rule) | 8.99 | yes |
| 8 | **H6** T6 to n = 15 | 2 464 | 20.70 | **no** (cut first) | 28.58 | no |
| — | **Reserve** | | 22.00 | | 27.39 | |
| | **Total funded** | | **190.00** | | **190.00** | |

If H1 measures something else, the same rule applies: rescale every line, cut from the bottom of the ranking, and
put any saving first into H4, then H8.

**Discipline.**
- Every Haiku session passes the normal-life check and the loop-share gate, as pre-registered.
- **Replication** sessions reuse the luna seeds, so luna and Haiku are paired by seed and arm. **Exploratory** Haiku
  seeds are 301 and up; **large-world** seeds 401 and up. Neither overlaps the pilot (101–102), confirmatory (1…n),
  replacement (61–65) or luna exploratory (201+) seeds.
- A confirmatory Haiku allocation (H3, H5, H6, and H8 when used) is fixed in the theme's pre-registration before any
  of its results are seen. Exploratory lines (H2, H4) inform pre-registration changes only through the §8 phase 2c
  procedure.
- **Spend.** A separate meter and ledger line from the luna US$95 stop: Haiku usage summed from each cassette at the
  prices above, with the hard stop at US$190.

**Allocation, ranked by scientific value (first draft at H = US$0.00722; superseded by the rescaled table above).** Sessions are priced as LM seat-days × H × size factor.

| Rank | Line | Content | LM seat-days | US$ | Why this rank |
| --- | --- | --- | --- | --- | --- |
| 1 | **H1** pilot and re-measure | T3-response design, 6 LM seats × 2 days × 2 sessions; one all-LM Market Town day (11) | 35 | 0.25 | Prerequisite: re-measures calls and tokens per seat-day, the caching effect and the size factor before anything else |
| 2 | **H3** full replication at the luna n | Every theme's LM arms on Haiku at the luna pilots' n (≤ 7 per arm): T1 880, T2 1 083, T3 1 044, T6 2 464 seat-days (the §7 measured table ÷ US$0.015) | 5 471 | 39.50 | Tells whether each finding is a property of the world or of one model; the replication the operator asked for |
| 3 | **H2** broad exploration | 4 themes × 3 sessions × 11 LM seats × 3 days, seeds 301+ | 396 | 2.86 | Cheap search for phenomena before confirmatory work (operator 2026-12-09) |
| 4 | **H5** power for T1–T3 | The primary arms to n = 15: T1 L-luna and cut +8 each (880); T2 hub and seed-only +8 (288); T3 persuasion 2 arms +8 (528) and response 2 arms +8 (288) | 1 984 | 14.32 | Halves the minimum detectable effect's variance; n fixed in each pre-registration before running |
| 5 | **H4** larger worlds and longer runs (exploratory) | 30 people × 30 days × 3 seeds (factor 1.25); 100 people × 30 days × 1 seed (factor 2.0) | 5 700 | 67.69 | Network structure, norm formation and inequality may appear only at scale and over weeks; contingent on G-30 and G-31 below |
| 6 | **H8** follow-up of an H4 phenomenon | Pre-registered after H4's findings note: paired sessions on the larger world | (to be designed) | 23.00 | Turns an observed large-world pattern into a test; unspent if H4 finds nothing |
| 7 | **H7** sensitivity | Controller mix in the T1 world (3 and 6 LM seats of 11, the rest `motivated`) × 5 seeds × 5 days (225); T1 decline variants 0 and −100, all-LM × 5 seeds × 5 days (550) | 775 | 5.59 | Robustness of T1's conclusions to who else is in the world, and to the decline penalty |
| 8 | **H6** T6 power | T6 primary and memory-off arms to n = 15: +8 × 2 × 154 seat-days | 2 464 | 17.79 | T6 is the noisiest theme; most expensive per added session |
| — | **Reserve** | Replacement seeds for sessions that fail the normal-life or loop-share check; a measured cost above H; resends | | 19.00 | 10 % of the stop |
| | **Total** | | | **190.00** | at the hard stop |

**New gaps the larger worlds need (for the coordinator; not patched around).**
- **G-30: no 30–100-person world content** (renumbered from G-28, which LDL #825 uses; in scope of `pr-large-towns.md`). Market Town has 12 people. A larger research world needs authored or
  generated people, homes, jobs and routines (the population profiles of `attributes` cover attributes, not a whole
  town). Owner: world content, or a population generator (A-1 family).
- **G-31: lockstep wall time** (renumbered from G-29, which LDL #825 uses; in scope of `pr-large-towns.md` and the Haiku backend design, which now includes prompt caching).
  - Round 1, 6 LM seats for 2 days, took 62 minutes with the loops; Gate 1 took a fraction of that.
  - A 100-person 30-day lockstep run is about 3 000 seat-days. At Gate 1's call rate that is about 100 000
    sequentially awaited calls. That could take days of wall time unless `max_in_flight` parallelism across seats
    holds.
  - H1 measures calls per wall-minute. If H4 is infeasible, its US$67.69 moves to H6 and H8.

**Re-ranking after H1.** If H1 measures a cost per seat-day H′ ≠ H, every line is rescaled by H′ / H, and the lines
are cut from the bottom of the ranking (H6 first, then H7) until the total fits US$190. If H′ < H (caching), the
freed budget goes first to H4 (more seeds), then to H8.

---

## 8. Run order

| Phase | Content | Depends on | Spend (US$) |
| --- | --- | --- | --- |
| 0 | After-#689 pass of batch 1's `motivated` arms (owed). Build `mt-two-quarters` and the jobs-world copy, validated. Confirm G-14 (no-memory policy) by reading the LM controller | — | 0 |
| 1 | Scripted levels 2–3: T1 (H1.1–H1.3), T2 H2.5 and the scripted baselines for H2.1, T3 H3.1–H3.2, and the scripted response arms; 30 seeds each | phase 0 | 0 |
| 2a | Per-theme pre-registration documents for the LM arms, red-teamed | this plan agreed; phase 1 numbers in hand | 0 |
| 2b | **G-13 resolved** for T1 and T2: the seeded per-consult permutation lands in its own `lm-controller` PR (designed, reviewed, tested), or the independence route of §2.1 item 6 is pre-registered for the pilots | this plan agreed | 0 |
| 2c | **Exploratory luna rounds** (operator direction 2026-12-09, below). Per theme: 1–3 short sessions on exploratory seeds 201+, read for what actually happens; a findings note per round; any proposed pre-registration change goes to the red team, and to the coordinator and operator when it alters thresholds or arms | #768 merged; for T2, its notices seeding (prereg-t2 §2) | a few dollars in total, on its own ledger line |
| 3 | LM pilots, 2 sessions per theme's primary arm with cassette and replay check. They measure cost per seat-day, tokens per consult, call vs consult counts (resends), the between-session SD of the primary difference, and, on the independence route, list-position correlations. Then n and the budget are recomputed | MA-3b #751 merged; 2b | ≈ 0.8 per theme (included in §7) |
| 4 | **T2 level 4** (luna, then Qwen) | phase 3; n fits the budget | ≈ 7.5 |
| 5 | **T1 level 4** | phase 3; n fits the budget | ≈ 8.4 |
| 6 | T3 response part (secondary H3.4) | phase 3 | ≈ 2.1 |
| 6b | **T3 level 4 persuasion** (H3.3) | operator budget decision (Q-RP-4) | ≈ 6.4 |
| 7 | T5 at level 3 | G-10…G-12 merged | 0 |
| 8 | T4 at level 2 | G-9 (`commons` pack) merged | 0 |
| 9 | T6 stretch | operator budget decision (Q-RP-4) | ≈ 11.8 |

**Exploratory phase 2c (operator direction, 2026-12-09):** "多做小规模实验，收集规律，确保有一些有价值的现象之后再上大规模的"
("run more small experiments, collect regularities, and make sure there are some valuable phenomena before scaling
up").
- **What a round is.** For each theme, 1–3 luna sessions of 1–2 world days, a few tens of cents each.
- **What is read.** What actually happens, from the facts and the transcripts:
  - who talks to whom;
  - whether news spreads;
  - whether votes move;
  - whether itineraries shift.

  Patterns and surprises are collected, with transcript examples.
- **Kept apart from confirmatory evidence.**
  - Exploratory sessions use their own seeds, **201 and up**. They never reuse a pilot seed (101–102) or a
    confirmatory seed (1…n).
  - They are labelled **exploratory** in the evidence directory, in the findings and in the spend ledger.
  - Their results never enter a confirmatory test and never set a threshold silently.
- **After each round:**
  - a short findings note: what was seen, examples, what looks valuable;
  - proposed pre-registration changes. These go to the red team, and to the coordinator and operator when they
    alter thresholds or arms.
- **Gate.** A theme scales to its pilots and confirmatory sessions only once exploration shows a phenomenon worth
  testing. A theme whose exploration shows nothing goes back to the coordinator, not to more sessions.
- **Spend.** A running exploratory line in `spend-ledger.md`, expected to total a few dollars, inside the US$95.0
  hard stop and metered by the same `spend.py` stop.
- **Order.** Exploration starts when #768 merges. T2 explores on its notices-seeded design (prereg-t2 §2), once
  its prerequisite `announcer` controller (prereg-t2 §2.1; design with the MA-3b lane, frozen with Q-T2-1) has
  merged; until then T2 waits, exploration included. T1, T3 and T6 do not wait for T2.
- **Status (2026-12-09).** Round 1 ran one session and stopped on G-21 (LM talk loops; `evidence/experiments-2/explore-round1.md`). Exploration resumes only after G-21 merges, starting with one short cost re-estimate session, metered against the US$100 cap and gated like any other LM run (spend.py stop, ledger line); the revised costs go to the coordinator before any confirmatory run.
- **Cadence and world versions (operator ruling 2026-12-12, research-parity audit
  `_reviews/research-parity-audit-20261212.md`).**
  - `run` defaulted to stride 30 s and pace 900 s, while the game hosts Market Town at stride 12 s and pace 60 s.
    Research runs therefore walked 2.5× slower, and `rule` and `motivated` acted about 16× less, purely from the
    host's cadence.
  - The operator ruled that walking speed becomes a world rule at real speed and initiative scales with world time
    (`pr-research-parity.md`, design session).
  - **Interim, effective 2026-12-12:** every research script runs Market Town at the hosted cadence, `--stride 12
    --pace 60` (`run_one.sh`, `explore.sh`, and through it `reestimate.sh`; `make_variants.py` only builds worlds
    and runs nothing).
  - **Status of earlier evidence.** The **1 104 phase-1 runs** (scripted, 2026-12-07/08) and the **2026-12-09 LM
    session** (exploratory round 1) all ran at the old 30 / 900 cadence, on pre-home and pre-closings worlds. They
    describe the game **as it was then**, and are **exploratory context only**. The scripted baselines that the
    pre-registrations cite are re-run, free, on `worlds-v7` at the hosted cadence before any confirmatory use.
  - **First reading at the hosted cadence** (free; `rule`, seed 1, 1 day, `worlds-v7/mt-two-quarters-decay30`):
    - mean talk was 5.7 h per person-day (union), 11 of 12 person-days above the normal-life check's 4 h line;
    - travel was 5.1 h;
    - sleep was 7.5 h.

    The check gates LM sessions only, and its thresholds stay as pre-registered. The scripted reference is reported
    for the parity design session.
- **Prepared (2026-12-12, no spend).** The re-estimate session is `evidence/experiments-2/explore/reestimate.sh`: round 1's T3-response session again (6 LM workers, 2 days, seed 201) on `worlds-v7` (closings content `longest_minutes: 53, part_after_length: true`, Q-CC-2). It reports cost per LM seat-day against US$0.015, calls per seat-day against Gate 1's 26, loop share (gate B = 0.10) and closings by `how`. It runs once CC-b (#819), #820, G-24 and G-25 (LM people go home and sleep; routine, bedtime, meal and idle triggers; coordinator 2026-12-12) have all merged and the binary and controller are rebuilt from that head, so it cannot come back INVALID on the normal-life check for a known reason. The check itself stays exactly as pre-registered.

**Exploration questions and analyses (operator, 2026-12-12; rounds on Haiku, H2 of §7.H).** The operator wants
interesting, readable phenomena: "是否会更喜欢跟熟人聊天，然后会跟熟人聊什么。当人们可以对政策投票的时候会有什么现象 等等" ("do people prefer to chat
with acquaintances, and what do they talk about with them; what happens when people can vote on policy, and so
on"). The first exploratory rounds are shaped to answer:

1. **Ties.**
   - Do people seek out acquaintances over strangers, and how does that change over days? `scripts/ties.py`: per
     day, the share of conversations started with an acquaintance against the chance rate among the people present
     (lift), by tie class.
   - What do they talk about with close ties against strangers? The codebook
     [`codebook-talk.md`](codebook-talk.md) (DRAFT, written before any coding) covers topics, self-disclosure,
     gossip, plans, money and work, and small talk.
   - The codes are applied by Haiku, with a second shuffled-codebook pass and a 100-unit human sample. Agreement is
     Cohen's κ, with thresholds fixed in the codebook §3. Analysis: `content_by_tie.py`.
2. **Voting on policy.** `scripts/voting.py` reports:
   - turnout and outcome;
   - each vote with the voter's employer;
   - blocs: pairs voting alike, split by tie and by workplace;
   - the advocate's effect: the yes share of voters who talked with the advocate before voting, against those who
     did not;
   - after enactment: lateness and deductions per employee-day, before and after;
   - policy talk by phase with stance, and complaints after enactment, from the codes.

   Vote changes are not observable, because a voter votes once per ballot; arguments are read from the coded talk.
3. **Anything else surprising,** with transcript evidence, in the round's findings note.

**Output.** `scripts/cards.py` turns each finding into a plain-language card for the coordinator's results page:
- the question;
- what happened, with numbers and n;
- 2–3 excerpts, chosen by the script with seed 1, never hand-picked;
- the confidence and why;
- whether it is exploratory or confirmatory.

The pipeline was checked end to end on CC-b Gate 1's re-extracted facts with **synthetic test codes**, which are
not results. `ties.py` on the real facts of Gate 1 and round 1 is exploratory output only.

**Why T2 first among the LM themes:**
- It is the cheapest per session.
- Batch 1 already showed the measure works.
- It is the theme where LMs most plainly do something rules cannot (carry content).
- A failure there would change how T1 and T3 are designed.

RU-1/RU-2/RU-3a are not prerequisites; phases 1–6 can run on batch 1's scripts. When they merge, later phases use
them, and a run list re-expressed as an RU-2 experiment file is a cross-check.

---

## 9. Decisions (operator, 2026-12-07)

The operator answered Q-RP-1 … Q-RP-7 one at a time on 2026-12-07, all as recommended. The rulings were relayed
by the primary coordinator. They replace the open questions of r1–r3.

| ID | Ruling | Consequence in this plan |
| --- | --- | --- |
| Q-RP-1 | **Agreed:** the six themes and success levels 0–4, with the r2/r3 level-4 conditions: paired exact sign-flip test on d_s − Δ, n from the pilots, channel-cut placebo, position bias resolved | §2, §2.1 binding |
| Q-RP-2 | **Agreed:** targets as in r2/r3. T1 and T2 level 4 (each needs G-1 and G-13 resolved; T1 also G-14). T3 level 4 for persuasion only if its budget is granted (Q-RP-4), otherwise level 2 plus the secondary response test. T6 stretch. T4 level 2 after `commons`. T5 level 3 after G-10…G-12 | §2 targets table |
| Q-RP-3 | **Agreed:** 10–12 people per world | §3.0 |
| Q-RP-4 | **Agreed: only the pre-approval set.** That is T2, T1, the T3 pilots and the T3 response part (≈ US$18.8), with a **hard stop at US$19.0** cumulative luna. **Ask the operator before:**<br>- T3's confirmatory persuasion sessions (≈ +US$6.4), once T2's pilots have confirmed the cost basis;<br>- T6 (≈ US$11.8), once T1 and T2 have reported;<br>- **any theme whose pilot-derived n exceeds 5 sessions**. | §7 stop rules, plus a new stop rule: n > 5 returns to the operator even if it would fit the budget |
| Q-RP-5 | **Agreed:** world variants (`mt-two-quarters`, the jobs-world) stay in the study evidence directory only, not under `worlds/` | §4 settings, G-7 |
| Q-RP-6 | **Agreed:** `rule` stays relation-blind, as the null baseline | G-2 |
| Q-RP-7 | **Agreed:** G-13 is resolved by `shuffle_people` in its own `lm-controller` PR, default off | §2.1 item 6, §8 phase 2b |
| Q-RP-8 (2026-12-08) | **Agreed:** T1 confirmatory runs at **up to 7 sessions per arm**, within the US$19.0 hard stop (Holm across T1's co-primary outcomes C and D needs n ≥ 6; `prereg-t1-relations.md` §5). **8 or more sessions per arm needs asking again.** | §7 stop rules; T1 pre-registration §7, §9 |
| Q-RP-9 (2026-12-09) | **Agreed** ("实验必须完整必须全面，预算可以加到100美元": the experiments must be complete and comprehensive; the budget may rise to US$100). **(a)** The luna budget rises from the US$20 pre-approval to **US$100**, and the hard stop from US$19.0 to **US$95.0** cumulative luna spend under this plan. **(b)** T3's persuasion confirmatory runs and T6 are approved. **(c)** The money-saving trims are undone: the T1 channel-cut, the T2 exploratory arms (overhearing, seed position) and the T2 channel-cut return to full counts, and T3's talk-forbidden arms return where they add evidence. **(d)** Confirmatory session counts come from the pilot power analysis, at most **7 per arm in every theme**; more than 7 goes back to the operator | supersedes Q-RP-4's spending limits and §7's US$19.0 hard stop; Q-RP-8's 7-session ceiling now applies to every theme. Budget table: §7 note below and each pre-registration |

**Go conditions for luna.** No luna call is made under this plan until all three hold:
- MA-3b (#751) has merged;
- the G-13 `shuffle_people` PR has merged;
- the coordinator gives the go.

Free, model-less work (phases 0–2a of §8) may start once this plan is on `main`.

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
