# Pre-registration — T3: a vote changes a rule, and behaviour responds

**Status.** `DRAFT` pre-registration under the approved plan [`research-plan-social-sim.md`](research-plan-social-sim.md)
(APPROVED 2026-12-07).
- Per §9 Q-RP-4, the **persuasion confirmatory sessions** (H3.3) need the operator's budget decision, taken after
  T2's pilots.
- The **pilots and the response part** are in the pre-approval.
- No luna call is made before #751 and #768 merge and the coordinator gives the go.

**Base.** `origin/main @ 0d446145b`. Worlds come from `_evidence/exp-social-2/scripts/make_variants.py`; decision lists
from `scripts/gen_decisions.py`.
**Author.** Delegated Claude subagent, lane `exp-social-1` (batch 2).

---

## 1. Questions and interaction channel

- **(a) Persuasion: the theme's interaction claim.** Does what people say to each other change how they vote?
- **(b) Response: secondary.** When the fine is in force, do workers become more punctual?
  - On its own, (b) is close to single-person accounting (S-4).
  - It counts toward T3 only as the behavioural half of "a rule people voted in, and the behaviour it changes".

## 2. Worlds

| World | What it is |
| --- | --- |
| `mt-jobs` | Market Town with 6 jobs. The original Alice (café), Felix (store) and Ivan (newsstand), plus Bob (newsstand 11:00–16:00), Carol (store 07:00–12:00) and Erin (café 13:00–18:00). Each new shift lies inside the person's routine time at that place; same wage; no production. |
| `mt-jobs-ballot` | `mt-jobs` governed as GOV-a's test variant does: `governance` enabled; everyone but the visitor and the wanderer tagged `resident`; `configure/employment.yaml` with `{ while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }`; a ballot on `lateness-fines` (electorate `resident`, quorum 3, pass 501 ‰) opening day 1 at 07:00 for 2 400 minutes. |
| `mt-jobs-ballot-advocate` | As above. Grace's persona gains a fact about her: "She thinks late staff should pay a fine." Grace is a voter without a job. |
| `mt-jobs-resp` | `mt-jobs` governed, with **the response workaround** (§3): a ballot of three jobless voters (Dev, Grace, Hana; tag `voter`), day 0 at 07:30, for 120 minutes. |

Commute is `at-boundary` in every arm (decision lists), so lateness occurs. 12 people.

## 3. Workaround for #769 (to be swapped when fixed)

The plan's H3.4 calls for the Provision **in force by configuration** (`in_force: true` at genesis), against a
configured-but-not-in-force placebo.

On `main @ 0d446145b` that is **silently inert** (issue #769). `employment` never applies its `while:` entry to a
Provision in force at genesis. Pilot: 16 `late-for-shift`, 0 `provision-applied`, 0 `wage-deduction-due`.

**Workaround, for the pilots and until #769 is fixed:**
- A ballot of three jobless voters (Dev, Grace, Hana) opens on day 0 at 07:30 and closes at 09:30.
- In the **on** arm their stance base is 2 000 ‰. They always vote yes, so the fine is in force from about 09:30 on
  day 0.
- In the **off** arm their base is −1 000 ‰. They always vote no, so the fine is never in force.
- Both arms show the same provisions line and the same ballot in every prompt; only the outcome differs.
- The workers whose response is measured never vote, so their behaviour cannot set the outcome.

Pilot (`rule`, seed 1, 3 days):
| Arm | `provision-enacted` | `wage-deduction-due` | `late-for-shift` |
| --- | --- | --- | --- |
| on | 1 | 15 | 16 |
| off | 0 | 0 | 16 |

Identical lateness under `rule` is what the scripted null predicts.

**When #769 is fixed**, the arms switch to the plan's design: `in_force: true` vs `in_force: false`, with no ballot.
- The switch is recorded here as a deviation, with the commit.
- Sessions run under the workaround stay valid, and are reported as such.
- The first ~2.5 hours of day 0 (the ballot) are excluded from H3.4's lateness counts **in both designs**, so the
  two remain comparable.

## 4. Arms and seeds

| Arm | World | Seats | Decision list | Seeds | Days |
| --- | --- | --- | --- | --- | --- |
| S-ballot-{rule,mot}-p{300,500,700} | ballot | all scripted | `t3-<model>-p<base>` | 1…30 | 7 |
| S-advocate-{rule,mot}-p500 | ballot-advocate | all scripted | `t3-<model>-p500` | 1…30 | 7 |
| S-resp-{on,off}-{rule,mot} | resp | all scripted | `t3-resp-<on/off>-<model>` | 1…30 | 3 |
| L-persuade-{adv,noadv} | ballot-advocate / ballot | all luna | stance not used by LM | pilots 101–102; confirmatory 1…n (operator decision) | 3 |
| L-persuade-cut | ballot-advocate with `talk` forbidden | all luna | — | 1…n (sanity, see §5) | 3 |
| L-resp-{on,off} | resp | the 6 workers on luna; voters and others scripted | `t3-resp-<on/off>-rule` for the scripted seats | 1…5 each, paired | 3 |
| Q-persuade | ballot / advocate | all Qwen | — | 1…3 each | 3 |

**LM settings:**
- `shuffle_people = true` for every LM seat in a session (#768 N1).
- MA-3b lockstep and record mode; `summarize = "none"`.
- Every chosen person-targeted offer's list position is recorded (#768 R-766-6).

## 5. Hypotheses

Tests follow plan §2.1: the exact one-sided sign-flip test on d_s − Δ, paired by seed, with a t-interval.

| ID | Level | Hypothesis | Test and threshold | Counts against |
| --- | --- | --- | --- | --- |
| H3.1 | 2 | Scripted votes aggregate stance data | P(enacted) monotone in p over 300/500/700 (30 seeds each, bootstrap CIs ordered); P(enacted \| p = 500) ∈ (0.2, 0.8) | not monotone |
| H3.2 | 2 | An enacted fine moves money | `wage-deduction-due` > 0 in every enacted run, 0 in every failed run | any exception |
| **H3.3 (primary)** | 4 | luna voters are persuaded by talk | d_s = yes share (advocate) − yes share (no advocate), paired by seed, Δ = 0.15. Scripted: the same difference is 0 ± 0.05 (they ignore persona and talk) | not significant |
| H3.3-c | — (sanity) | No persuasion without talk | the advocate arm with `talk` forbidden: its yes-share difference from no-advocate is reported. The advocate's own vote still differs, so it is **not 0 by construction**. Its interval must include 0 after the advocate's own vote is excluded | the difference persists without talk |
| H3.4 | 4 (secondary) | luna workers respond to a fine in force | d_s = late minutes per worker-shift (on) − (off), excluding day 0 until 10:00, decreasing, Δ = 30 % of the off mean; tested on −d_s − Δ. Scripted ratio 1.0 ± 0.1 | not significant |
| H3.5 | 4 (report) | Qwen, same protocol | reported | — |

**Measurement of yes share.** `voted` is disclosed only to the voter, so the union of `perceived --json` streams
contains every vote. The yes share is the share of cast votes with `choice = yes`. The advocate's own vote is
excluded from H3.3 and H3.3-c, so persuasion is measured on the **other** voters.

## 6. Prompt-leak audit

- Forbidden phrases in persona or system text: "vote", "campaign", "persuade", "convince", "should vote".
- The advocate's sentence states her view as a fact about her, and is checked against that list.
- The Provision's text is GOV-a's neutral title, "Fines for lateness".

## 7. Cost

- Pilots: 2 × (adv + noadv) at about US$0.42 per session = US$1.7. **This exceeds the plan's US$0.84 for T3
  pilots,** because persuasion needs paired advocate and no-advocate pilots to estimate SD_d.
- Response (6 LM seats, 3 days, about US$0.21 per session): 5 + 5 = US$2.1.
- So T3 within the pre-approval is US$3.8, against the plan's US$2.9.
- With T2 at US$6.1 and T1 at US$8.4, the pre-approved total is **US$18.3**, still under the US$19.0 hard stop.
- The confirmatory persuasion sessions (≈ US$6.4) await the operator's decision.

## 8. What this does not show

- The median-voter theorem or Meltzer–Richard: there is no one-dimensional or redistributive vote (level 0).
- Persuasion among people with held positions: there is no Stance (G-6).
- Long-run compliance: only 3 days.

## 9. Phase-1 status

Scripted arms S-* are queued in phase 1 (`list-phase1.txt`). Results will be recorded here.
