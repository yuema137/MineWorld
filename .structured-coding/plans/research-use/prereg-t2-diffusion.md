# Pre-registration — T2: information diffusion through conversation

**Status.** `DRAFT` pre-registration under the approved plan
[`research-plan-social-sim.md`](research-plan-social-sim.md) (APPROVED, operator 2026-12-07). It must be
red-teamed and frozen before the T2 pilots run. No luna call is made until MA-3b (#751) and the `shuffle_people`
PR (G-13) have merged and the coordinator gives the go (plan §9).
**Theme.** T2 of the plan (§4), targeting level 4. The plan's rules bind throughout: §2.1 level-4 conditions, §3.1
common method, §7 budget and stop rules, and the §9 rulings.
**Base.** `origin/main @ 0d446145b`. Worlds and scripts are in
`/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/` (`scripts/make_variants.py`). Per Q-RP-5, world
copies stay in the evidence directory.
**Author.** Delegated Claude subagent, lane `exp-social-1` (batch 2).

---

## 1. Question and interaction channel

How far does something one person knows travel through talk, through whom, and how faithfully? Does it reach
people the schedule never puts next to the source?

A message moves only from a speaker to a listener (or an overhearer, under the place audience). Reach is a
property of the chain of conversations, not of any one person (S-4).

## 2. Setting

| Item | Value |
| --- | --- |
| Worlds | `t2-news-hub`: Market Town, where Alice's persona summary gains one sentence: "She heard this morning that the 6:10 train to Harbor City is cancelled tomorrow." `t2-news-peripheral`: the same sentence on Dev ("He …"). `t2-news-hub-cut`: as hub, with `talk` forbidden in every place (`configure/conversation.yaml` regions). |
| People | 12 (11 seats) |
| Duration | 3 world days from 07:00 on day 0 |
| Token | "Harbor City". It occurs in no rule line, no other persona and no system prompt text (audit, §6). |
| LM | luna (`gpt-5.6-luna`, `reasoning = "off"`). Qwen (`qwen3.5:9b-q4_K_M-mwgate`, untuned) is reported. MA-3b lockstep: `mineworld run … --cognition -- python -m mineworld_cognition --lockstep`. `[recording] mode = "record"`, `[tiers] summarize = "none"`, `[controller] shuffle_people = true`. Budgets as the lockstep design specifies. |
| Scripted | `rule` (the world's `decisions.yaml`) and `motivated` (`cognition/motivated/examples/social-cafe-all-motivated.yaml`), with #689 in effect |

## 3. Arms and seeds

| Arm | World | Seats | Seeds | Role |
| --- | --- | --- | --- | --- |
| A-luna-hub | hub | all 11 luna | pilots 101–102; confirmatory 1…n | primary LM arm |
| A-rule-hub, A-mot-hub | hub | all `rule` / all `motivated` | 1…30 | level 2 (H2.5); exposure and talk-volume reference. **Not** a level-4 comparator: the token is 0 by construction (§4 note) |
| A-cut | hub-cut | all 11 luna | 1…2 | channel-cut sanity check (plan §2.1 4b); 0 by construction for S, so 2 sessions only |
| A-luna-periph | peripheral | all luna | 1…2 | secondary (H2.4), exploratory (2 sessions: the budget trim of §7) |
| A-luna-private | hub, plus `spoke` audience `participants` | all luna | 1…2 | secondary (H2.3), exploratory as above |
| A-qwen-hub | hub | all Qwen | 1…3 | reported (D-5) |
| A-seedluna-hub | hub | Alice luna, others `rule` | 1…n, paired with A-luna-hub | **level-4 comparator** for reach per exposure-hour (H2.1-x): same LM seed, scripted movement and relaying |
| A-nonews | Market Town (no sentence) | all luna | 1…2 | **leakage evidence** with audit (a): the token must occur 0 times (red-team S1) |

**n** is set after the pilots, by the plan's §2.1 item 1 simulation of the sign-flip test. Pilots are A-luna-hub and
A-seedluna-hub, seeds 101–102. A-cut needs no pilot. Both co-primary contrasts compare
A-luna-hub with A-seedluna-hub, so the pilots estimate SD_d for each from these 2 + 2 sessions. **Pilot gate (red-team power note).** The pilots report S per session. If either all-luna pilot has S ≤ 3, the theme
goes back to the operator (longer runs or more sessions) before any confirmatory session: at n = 5 with Δ = 2.5,
every session must reach d_s ≥ 3. **If n > 5, the theme goes back to the
operator before any confirmatory session (ruling Q-RP-4).**

## 4. Outcome definitions (computed on facts, identically in every arm)

Facts come from the union of every person's `perceived --json` (`scripts/run_one.sh`, `extract.py` with text kept
for the token search).
- **Told.** Person p is *told* at the first `spoke` fact whose `listener` is p and whose utterance contains the token
  (case-insensitive "harbor city"). The teller is that fact's speaker.
- **First-hand / second-hand.** p is *first-hand* if their first telling has the seed as speaker; otherwise
  *second-hand*.
- **Reach R(t).** The number of people told by world time t, excluding the seed.
- **Second-hand reach S.** The number of people told second-hand by day 3, never by the seed. **Primary outcome.**
- **Exposure opportunity O.** For each person not yet told: the co-present seconds (same place, by the
  `person-entered-place` timeline) with any already-told person or the seed, until the person is told or the run
  ends. O is the sum over people, in hours. *Reach per exposure-hour* is R(day 3) / O (reported).
- **Second-hand exposure O₂ (red-team S2).** As O, but counting only co-presence with already-told **non-seed**
  people. *Second-hand reach per exposure-hour* is S / O₂. This is the H2.1-x measure, because the seed's own
  first-hand tellings also differ between arms. **When O₂ = 0, the ratio is defined as 0** (red-team F2): no
  already-told non-seed person was ever co-present with anyone untold, so no second-hand telling was possible,
  and S = 0 too.
- **Talk volume.** `spoke` per person-day.
- **Fidelity.** The share of non-seed lines with the token that also contain "cancel".
- **Time to 50 % reach.** The first t with R(t) ≥ 6. If never reached, it is 3 days (censored).
- **Who told whom.** The tree, with depth and branching, as descriptive output.

**Design fact found in phase 1, and what it changes (coordinator, 2026-12-07; refined in drafting).**
- `rule` and `motivated` never read a persona, so in the all-scripted arms the token can never be said. Their S is
  **0 by construction**. A contrast that is 0 by construction is not evidence, so **the plan's scripted contrast
  (§4 T2 H2.1) does not carry level 4 for T2.** It is reported as H2.1-s and decides nothing.
- **The channel-cut arm is also 0 by construction for this outcome.** With `talk` forbidden there is no `spoke`
  fact, so nobody can be "told". A-cut therefore cannot be the evidence either. It stays as a sanity check (H2.1-c):
  the token must appear in no fact. The coordinator's instruction named it as one of the two supports; on drafting
  it turned out to be tautological for S. The red team confirmed the replacement below
  (`_reviews/prereg-t2-20261207.md`). **Plan §2.1 item 4b is therefore met trivially for T2.** T2's actual leakage
  evidence is the no-news arm (A-nonews, 2 sessions) together with audit §6(a): the token occurs only in the seed's
  persona line.
- **The level-4 claim rests on one comparator, seed-only-luna (A-seedluna-hub), through two paired contrasts.**
  - That arm has the identical seed and the identical seed prompts (Alice on luna). Only the **listeners** differ:
    scripted instead of LM.
  - Scripted listeners can relay the news, but only mechanically: rule quotes the newest line of one other speaker
    as "Earlier, <Name> said …", cut at 80 characters. So their S is **not** 0 by construction (batch 1 measured
    this relaying: 0 second-hand reach in 4 hours with one LM seed).
  - **H2.1 (primary).** d_s = S(A-luna-hub) − S(A-seedluna-hub), paired by seed, Δ = 2.5 (at least 3 more people; F1). LM listeners relay to people
    the seed never told, beyond what mechanical relays achieve.
  - **H2.1-x (co-primary).** d_s = second-hand reach per exposure-hour S / O₂ (A-luna-hub) − (A-seedluna-hub), paired by seed, Δ = 0.
    The gain is relaying, not LM people moving differently and so being exposed for more hours.
  - Both are needed. Prompt leakage is controlled by the identical seed prompt in both arms plus the instruction
    audit (§6). Position bias is controlled by `shuffle_people` (§6 c–d).

## 5. Hypotheses, tests, thresholds

All LM contrasts are paired by seed:
- **Test.** The exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ), α = 0.05. **Zeros** (d_s − Δ = 0, possible only for H2.1-x, where Δ = 0, when both ratios are equal) **count against**: they are given a negative sign, so a tie never helps a pass and n never shrinks (red-team F1).
- **Estimate.** A t-interval for the mean of d_s.
- Scripted arms use 30 seeds, with bootstrap intervals (plan §3.1).

| ID | Level | Hypothesis | d_s and Δ | Counts against |
| --- | --- | --- | --- | --- |
| **H2.1 (primary)** | 4 | LM listeners relay the news to people the seed never told | d_s = S(A-luna-hub) − S(A-seedluna-hub), paired by seed; **Δ = 2.5**, i.e. at least 3 more people (S is an integer, so no d_s equals Δ; F1) | not significant |
| **H2.1-x (co-primary)** | 4 | The gain is relaying, not movement | d_s = S / O₂ (A-luna-hub) − S / O₂ (A-seedluna-hub), paired by seed; Δ = 0; R / O reported beside it (S2) | not significant: the gain is co-presence |
| H2.1-c | — (sanity check) | Channel-cut: no telling without talk | the token appears in no fact of A-cut (0 by construction for S, so not evidence) | any occurrence |
| H2.1-s | — (report only) | Scripted contrast of plan §4 | S(A-luna-hub) − max(S(A-rule-hub), S(A-mot-hub)); the latter two are 0 by construction | not evidence (§4 note) |
| H2.2 | 4 | Fidelity | share ≥ 0.8 in A-luna-hub (session mean) | < 0.5 |
| H2.3 | 3/4 (exploratory) | Overhearing widens reach | d_s = R(A-luna-hub) − R(A-luna-private), Δ = 2.5 | not significant |
| H2.4 | 3/4 (exploratory) | Seed position matters | d_s = T50(peripheral) − T50(hub), Δ = 0 | not significant |
| H2.5 | 2 | `rule` relays attributions mechanically | in A-rule-hub, attributed third-party mentions ("Earlier, <Name> said …") exist and stay ≤ 2 hops (batch-1 replication, `scripts/diff_r.py`) | — |

**Level-4 verdict for T2** requires all of the following. Otherwise the theme is graded at the highest level whose
conditions hold.
- H2.1 and H2.1-x, both significant. H2.1-s and H2.1-c do not count as evidence;
- the prompt audit (§6);
- every LM save replaying from its cassette;
- G-13 in effect.

Qwen's results are reported beside luna's; a Qwen-only shortfall is a model limitation.

## 6. Prompt-leak audit (plan §2.1 4a)

A script scans every recorded prompt in every cassette:
- **(a)** The token appears only in the seed's own persona line. In everyone else's prompts it appears only inside
  perceived speech or memory.
- **(b)** None of these phrases appears in any persona or system text: "tell", "spread", "mention", "news", "pass
  on", "let people know", "inform".
- **(c)** Every T2 session's controller configuration has `shuffle_people = true` **for every seat** (red-team
  N1 on #768).
  - The switch is set per session: all seats on, or all off.
  - The per-seat override is used only in checks, never in a study arm, because a mixed world confounds the switch
    with seat identity.
- **(d)** #768 shuffles "People here" and "I can talk to", but **not** the numbered offers, which keep category-then-
  target order (red-team F3). The route here is a covariate. T2's telling act is `say` to someone in "I can talk
  to", which #768 does shuffle. For every LM decision that names a person (`say` to, or a numbered person-targeted
  offer such as invite), the analysis records the chosen item's **list position** from
  the recorded prompt in the cassette. That position is a covariate: H2.1's tellings are reported with the
  distribution of listener positions, and a telling rate that tracks position flags a residual order effect.

Any violation voids the session.

## 7. Runs, cost and stop rules

- luna at US$0.00078 per consult (plan §7): about US$0.42 per 3-day, 12-seat session.
- Pilots: 2 all-luna sessions (US$0.84) and 2 seed-luna sessions (1 LM seat, about US$0.035 each: US$0.07), so
  that SD_d is estimated for both co-primary contrasts.
- Confirmatory at n = 5: 5 all-luna = US$2.1; 5 seed-luna = US$0.18; A-cut 2 sessions (sanity only) = US$0.84.
- Secondary arms, cut to 2 + 2 by the budget trim (coordinator, 2026-12-07): US$1.68.
- A-nonews (2, red-team S1): US$0.84.
- **About US$6.6 in all.**

**Budget table after the trim** (new luna spend under the plan; hard stop US$19.0, on top of the about US$0.66
spent before the plan):

| Item | Estimate (US$) |
| --- | --- |
| T2: pilots, primary, seed-luna comparator, cut 2, secondary 2 + 2, no-news 2 | 6.6 |
| T1: pilots 2 + 5 + 5 cut (plan §7) | 8.4 |
| T3: pilots 2 + response part (plan §7) | 2.9 |
| **Total** (with T3 at 3.8, prereg-t3-vote.md §7) | **18.8** |

The trims are the T2 secondary arms (H2.3, H2.4; exploratory), from 3 + 3 to 2 + 2 sessions, and the channel-cut
arm, from n to 2 sessions, since it is a sanity check, not evidence. With A-nonews at 2 sessions (red-team S1) the total is US$18.8, a margin of about US$0.25 under the hard stop. If
the pilots' measured cost per consult is higher than the basis, the operator is asked before the confirmatory
sessions; no session is added without the operator. The seed-luna comparator,
now co-primary, is cheap (1 LM seat). If the pilots raise the cost basis, the next trim is T1's channel-cut arm, and
any further change goes to the operator.
- After the pilots, measured cost, tokens per consult, call vs consult counts (resends) and SD_d are recorded here
  before any confirmatory session.
- Qwen: 3 sessions with the machine reserved (`cast-slots` priority); no money.
- **Stop:** n > 5, or a cost above the estimate, returns to the operator (§9 Q-RP-4).

## 8. What this does not show

- Spread among people who hold opinions: there is no Stance or Issue (G-6), so it is news, not opinion.
- Anything about real people's rumour spreading (S-3).
- Spread beyond 3 days or in other worlds, unless run later.

## 9. Phase-1 status (scripted arms, run 2026-12-07 on `0d446145b`)

Each arm ran 30 seeds × 3 days with faults 0. Evidence: `evidence/experiments-2/results/phase1-t2-*.tsv`.

| Arm | `spoke` / 3 days | distinct pairs | token "Harbor City" in any fact | attributed third-party mentions told (pairs) |
| --- | --- | --- | --- | --- |
| A-rule-hub | 380 [349, 402] | 38.2 | **0 in 30/30** | 36.2, of which 16.3 before any direct contact |
| A-mot-hub | 58 [53, 62] | 17.0 | **0 in 30/30** | 6.7, of which 4.1 before direct contact |
| A-rule-peripheral | identical to hub, seed by seed (rule ignores personas) | | 0 | |
| A-mot-peripheral | 58 [52, 62]; differs from hub in a few seeds (world ids differ; under investigation, not a T2 measure) | | 0 | |

- **H2.5 holds.** `rule` relays attributions mechanically. Scripted people never carry the token, as §4 states, so
  S = 0 by construction in every scripted arm.
- Talk volume under `motivated` after #689 is about 1/7 of `rule`'s. Exposure opportunity in any LM arm will be
  read against these volumes.
