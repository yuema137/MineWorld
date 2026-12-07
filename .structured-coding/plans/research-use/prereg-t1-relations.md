# Pre-registration — T1: relation networks, and familiarity and regard diverging

**Status.** `DRAFT — ON HOLD` (coordinator, 2026-12-07): H1.4's level-4 outcome is being redesigned, and the operator
chooses among the red-team options (`_reviews/770-20261207.md`). Only the smaller points R1, N1 and N2 are applied here.
This is a pre-registration under the approved plan [`research-plan-social-sim.md`](research-plan-social-sim.md)
(APPROVED 2026-12-07). It is to be red-teamed and frozen before the T1 pilots. No luna call is made until MA-3b
(#751) and the `shuffle_people` PR (#768, G-13) have merged and the coordinator gives the go.
**Theme.** T1, targeting level 4. The plan's §2.1, §3.1, §7 and §9 bind throughout.
**Base.** `origin/main @ 0d446145b`. Worlds are built by `_evidence/exp-social-2/scripts/make_variants.py` (Q-RP-5:
copies only). The fold of relation values, decay included, is `scripts/analyse.py`. It reproduces every
`relationship-changed` crossing of the relationships pack, decay included (fold_check 1 on batch-1 30-day decay
runs).
**Author.** Delegated Claude subagent, lane `exp-social-1` (batch 2).

---

## 1. Question and interaction channel

Do relations, once formed, change who people seek out? And can one come to know a person well while thinking
poorly of them?

A tie is the product of two people's acts. A partner choice that reads relations makes each person's future
contacts depend on how others treated them before.

## 2. Setting

| Item | Value |
| --- | --- |
| World | `mt-two-quarters-decay30`: Market Town with a second home, `cottages` (doorway at street x −9000). Bob, Dev, Felix, Hana, Otto and the wanderer live there; the others live in `apartments`. `relationships` decay has a 30-day half-life for both values. Decline-penalty variants: `-decl0` (declined_regard 0) and `-decl100` (−100); the default is −30. |
| People | 12 (11 seats) |
| Duration | scripted 14 days; LM 5 days (plan §7) |
| LM | luna; Qwen reported. MA-3b lockstep and record mode; `summarize = "none"`. **`shuffle_people = true` for every seat in every LM session.** The switch is set per session (all seats on, or all off), never mixed within a world; the per-seat override is used only in checks (red-team N1 on #768). |
| Scripted | `rule`, and `motivated` after #689 |

## 3. Arms and seeds

| Arm | World | Seats | Seeds | Role |
| --- | --- | --- | --- | --- |
| S-rule-d{30,0,100} | decay30 at each decline level | all `rule` | 1…30 | H1.1 (relation-blind null) |
| S-mot-d{30,0,100} | same | all `motivated` | 1…30 | H1.2, H1.3 |
| S-sc-rule, S-sc-mot | Social Café (shipped) | all `rule` / all `motivated` | 1…30, 14 days | robustness |
| L-luna | decay30 (decline −30) | all luna | pilots 101–102; confirmatory 1…n | H1.4 |
| L-cut | decay30 without `relationships`, LM memory off (if G-14 confirms a no-memory policy) | all luna | 1…n, paired | channel-cut placebo |
| L-qwen | decay30 | all Qwen | 1…3 | reported |

**If G-14 cannot turn memory off (red-team N1 on #770),** L-cut keeps the L3 "People I know" familiarity cue and is not a
channel cut. It is then **invalid and not run.** In its place:
- H1.4(iii) is dropped;
- the level-4 claim rests on (i) and (ii) against the stronger scripted baseline, together with the covariate
  analyses: the effect must survive conditioning on list position **and** on L3 rank;
- the theme is reported as "level 4 without a channel-cut placebo". That limitation is stated in the verdict.

Scripted baselines for H1.4 are the **first 5 days** of S-rule-d30 and S-mot-d30, for seeds 1…n (the same seeds).
**n comes from the pilots** (plan §2.1 item 1). If n > 5, the theme goes back to the operator (Q-RP-4).

## 4. Outcomes (on facts, the same script in every arm)

- **Partner-choice percentile.** For each greeting (a `spoke` that is neither a reply nor a recall line), the
  chosen listener's mid-rank among everyone in the speaker's place at that instant, by the speaker's **prior
  folded familiarity**. Separately, the same by regard. Values are read with decay at that instant, as the
  relationships pack would read them.
  - **One script for every arm (red-team N2 on #770).** A greeting is a `spoke` that is neither a reply nor a
    recall line, classified from its text by `scripts/extract.py` (recall flag 0 and quote depth 0) exactly as in the
    scripted arms. LM replies and LM lines quoting earlier talk are excluded the same way. The cassette is used only to
    attach covariates (list position, L3 rank), never to choose which lines count.
- **Divergence measure.** Within directed pairs of the same familiarity tercile (computed per session), the
  difference P(invite | regard < 0) − P(invite | regard ≥ 100). Invitations come from `invited`; regard is the
  value folded at the instant of the invitation.
- **Network.** Friendly ties (both directions at least friendly), isolates, clustering against the co-presence
  null, repeat share, distinct pairs, ρ(F, R), and talk volume.
- **Position covariates (#768, R-766-6).**
  - For every LM decision that names a person (a `say` target or a numbered person-targeted offer such as
    invite), the chosen item's **list position** is taken from the recorded prompt in the cassette.
  - Also recorded is the chosen person's **rank in memory L3 "People I know"** (ordered by meeting count, and cut
    at 16).
  - H1.4 is reported with and without conditioning on list position and on L3 rank. An effect that disappears once
    list position is conditioned on is a residual order artefact.

## 5. Hypotheses

Tests follow plan §2.1.
- **LM contrasts:** exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ), paired by seed, with a t-interval.
- **Scripted arms:** 30 seeds with bootstrap intervals.

| ID | Level | Hypothesis | Test and threshold | Counts against |
| --- | --- | --- | --- | --- |
| H1.1 | 2 | `rule` is relation-blind in the new world | percentile in [0.48, 0.52], bootstrap CI inside [0.46, 0.54], at every decline level | outside |
| H1.2 | 3 | `motivated` prefers known partners, and the decline penalty acts | percentile ≥ 0.55 (CI lower bound > 0.52) at every level. P(re-invite \| declined) is monotone over the decline levels 0 > −30 > −100 (3 levels, CIs not overlapping in that order) | percentile ≤ 0.52, or not monotone |
| H1.3 | 3 | Ties beyond co-presence | `motivated`: friendly-tie clustering − co-presence null ≥ +0.05, CI excluding 0; `rule` ≤ 0 | ≤ 0 |
| **H1.4 (primary)** | 4 | luna chooses partners by relations, and regard acts apart from familiarity | (i) d_s = luna percentile − max(rule, motivated) percentile, Δ = 0.08. (ii) Divergence: d_s = (luna gap) − (the stronger scripted gap, i.e. the more negative of the rule and motivated gaps, same seed; red-team R1 on #770), decreasing, Δ = 0.15, tested on −d_s − Δ. (iii) In L-cut, neither (i) nor (ii) holds (paired, its interval includes the scripted value) | (i) or (ii) not significant; L-cut keeps the effect; the effect disappears when conditioned on list position |
| H1.5 | 4 (report) | Qwen, same protocol | reported; a Qwen-only shortfall is a model limitation | — |

**Note from analysis development (2026-12-07): the scripted divergence gap is not 0.**
- On batch-1 Market Town data, the divergence measure for `rule` is **+0.10 and +0.17** (seeds 1–2), not the 0 the
  plan's text assumed. `rule` invites uniformly among people **within its 3 m invite reach**, but the measure's
  opportunity set is everyone in the place, because positions are not facts (G-15).
- Pairs with negative regard (earlier declines) are pairs that were often within reach of each other, so they stay
  over-represented among invitees.
- **H1.4(ii) therefore uses the paired difference from `rule`, never `rule` = 0.** The rule gap is reported per seed
  as the baseline. The plan's "0 ± 0.05" is withdrawn for this measure.

**Note from phase 0 (the after-#689 pass, 30 seeds × 3 worlds).**
- `motivated` now prefers known partners strongly: percentile 0.81–0.85. Removing `relationships` returns it to
  0.49–0.51.
- So `motivated` is the **stronger scripted baseline** for H1.4(i).
- luna must therefore beat a percentile of about 0.85 by 0.08. That is near the ceiling, and it is stated here so
  that a null is not misread.
- The red team should confirm whether H1.4(i)'s comparison stays "max(rule, motivated)" (the plan's rule) or
  becomes luna against `rule` with `motivated` reported. The plan's rule is kept unless changed before the freeze.

## 6. Prompt-leak audit

- Personas carry no relationship instruction. Forbidden phrases in persona or system text: "friend", "avoid",
  "prefer", "dislike", "like", "trust".
- The audit script checks every cassette, and `shuffle_people = true` for all seats.

## 7. Cost and stop rules

- About US$0.70 per 5-day, 12-seat session.
- Pilots 2 + 5 + 5 cut = US$8.4 at n = 5 (plan §7).
- Recomputed from the pilots. n > 5, or a cost above the estimate, returns to the operator.

## 8. What this does not show

- Relations driven by anything but talk, invitations and activities: there is no regard-only act (G-5, which #731
  is to decide).
- Real friendship (S-3).
- More than 5 days of LM behaviour.

## 9. Phase-1 status

Scripted arms S-* are queued in phase 1 (`list-phase1.txt`). Results will be recorded here.
