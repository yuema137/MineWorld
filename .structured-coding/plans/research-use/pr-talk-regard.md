# PR TR: talk changes regard, and time in contact, not a count of lines, builds familiarity

## DRAFT r1 — not frozen

**Status:** a draft for the red team and for the operator's rulings on §9. Nothing here authorizes implementation.
**Requested by:** the coordinator, 2026-12-22, after the v2.2 biographies: in eight Haiku sessions nobody's relationship
ever changed level, although people talked hundreds of times.
**Audit base:** `origin/main @ c97ea23e1`, with #862 (CC-d) read at `7930438b8`. Worktree
`/Users/yuema137/mineworld-worktrees/design-regard`, branch `docs/pr-design-talk-regard`.
**Owner:** `relationships`, alone. **Decision record:** `ARC-399` (proposed; #847 takes `ARC-398`).
**Depends on:** CC-d (#862, hard: a line's real duration). **Composes with:** MC-1
([`pr-mc1-conversation-world.md`](pr-mc1-conversation-world.md), frozen, not started) and
[`mt-conversation.md`](mt-conversation.md) §4.2; #847 (prior ties).
**Binding:** `ENGINEERING_RULES.md` §23 (E-2, E-3, E-6, E-7); `ARC-28`, `ARC-86`, `ARC-393`.

---

## 1. Audit

### 1.1 The cause, in code

| Fact | Familiarity | Regard | Source |
| --- | --- | --- | --- |
| `spoke` | +10 each way | **nothing** | `system.rs` `changes`; `SPOKE_FAMILIARITY` |
| `invitation-accepted` | | +50 each way | |
| `invitation-declined` | | −30, the inviter's only | |
| `group-activity-ended` | +50 each way | +20 each way | |

`level.rs` needs regard ≥ 100 for Friendly. People who only talk stay at regard 0, so they can never be more than
acquaintances, however long they talk.

### 1.2 The sessions (measured)

The eight sessions of report v2.2 (three days; 12 or 30 people; every seat Haiku), under
`_evidence/exp-v2/sessions/`. Each export repeats a fact once per person who perceived it, so facts are deduplicated by
id and put in id order. The counts equal each session's `counts.tsv`. Scripts and outputs: `_scratch/regard/{facts,audit,silence,whatif}.py`,
`*.out`. Pairs are unordered, and familiarity is what today's rule gives (10 a line, no decay configured).

| Session | Lines | Pairs who talked | Familiarity: median / max | Pairs ≥ 300 | ≥ 600 | ≥ 900 | `relationship-changed` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| mt1-mt-s101 | 536 | 25 | 120 / 890 | 4 | 3 | 0 | 0 |
| mt1-mt-s102 | 556 | 16 | 225 / 1 000 | 7 | 4 | 2 | 0 |
| mt1-mt-s103 | 462 | 15 | 180 / 970 | 6 | 3 | 1 | 0 |
| mt1-mt-s104 | 383 | 24 | 75 / 790 | 4 | 2 | 0 | 0 |
| mt1-mt-s105 | 451 | 15 | 130 / 1 000 | 5 | 1 | 1 | 0 |
| mt1-lf30-s101 | 868 | 48 | 100 / 650 | 10 | 2 | 0 | 0 |
| mt1-lf30-s102 | 834 | 42 | 115 / 950 | 9 | 3 | 1 | 0 |
| r0-s101 | 240 | 13 | 110 / 650 | 2 | 1 | 0 | 0 |
| **All** | **4 330** | **198** | **120 / 1 000** | **47** | **19** | **5** | **0** |

- **Confirmed.** No session has an accepted or declined invitation or a finished group activity, so regard is 0 for all 396
  directed ties. 47 pairs had the familiarity for Friendly, and 5 had it for Close.
- **The contrast.** The three rule-driven baselines (`rule-s101` … `s103`) have 171 `relationship-changed`, 281 accepted and 107
  declined invitations and 278 group activities. The gap shows only where people talk and do nothing else.

### 1.3 Familiarity is wrong too, in the other direction

At CC-d's 193 words a minute, a line in these sessions lasts 6.2 s on average (approximate: words split at spaces, not CC-d's
segmenter). Ten points a line is then about **5 800 familiarity an hour**. A pair reaches 300 after about three minutes of
speech, and 1 000 after about ten. Hall (§2) puts the first step, acquaintance to casual friend, near **50 hours** together. So
today's familiarity is a count of exchanges, roughly a thousand times faster than the evidence on time.

The conversation's extent is no better a clock. Before CC-d it is the host's cadence: the same measure has a median of 24 s in the
12-second-stride world and 120 s in the 60-second one, while the speech per pair is alike (`ARC-393`'s own reason).

### 1.4 What the frozen MC-1 rule would do to the same sessions

MC-1 lowers the last speaker's regard by 10 when a conversation ends by silence and "the addressee spoke no line after
`last_line`". `last_line` is the last line *of either person*, so that condition always holds. **Every** silence is an unanswered
line, apart from the asleep case:

| Of 704 closings | Count |
| --- | --- |
| by silence | 358 |
| … that MC-1 would call `unanswered` | 358 |
| … in which the addressee **had** spoken earlier in that conversation | 271 (76 %) |
| … in which the addressee never said a word | 87 |

Somebody always speaks last, so an exchange that trails off after "See you" counts as being ignored. With this design's rate for
talk, MC-1 as written leaves **189 of 396** directed ties below zero after three days. Counting only the 87 real non-answers
leaves 58. This is Q-TR-3. It is a finding against a frozen design, raised and not worked around.

Two smaller findings on the same document: `relationships` does not answer conditions (`CONDITIONS` is unset), so MC-1's "`while:`
scoping as today" and T-3's `while: provision` entry cannot be written yet; and its "a `relationship-changed` fact, as
`declined_regard` emits one" holds only when a level is crossed.

## 2. Evidence

"Read" means the paper's own text was read on 2026-12-22. "Abstract" and "secondary" mean only that much was reached.

| Source | What it says | Used for |
| --- | --- | --- |
| Hall 2019, *J Soc Pers Relat* 36(4):1278, doi 10.1177/0265407518761225 *(abstract; hours from the University of Kansas release)* | More hours together go with closer friendship, and predict change over 9 weeks. 40–60 h to a casual friend, 80–100 h to a friend, over 200 h to a good friend. Hours working together count for less. Some kinds of everyday talk predict closeness | familiarity's rate (§3.2) |
| Reis, Maniaci, Caprariello, Eastwick & Finkel 2011, *JPSP* 101:557 *(read)* | Strangers talking live like each other more the more they talk. Study 1: 129 s against 394 s of taking turns, attraction 3.55 against 4.17 of 7 (d = 0.91). Study 2: one to eight free chats of 10–15 min, about 2.93 rising to 3.84 (read off Figure 1), linear trend p < .03. Each partner had to contribute at least six times, "to keep it from becoming one-sided". Mediated by responsiveness, comfort and knowledge | regard's rate, and that the talk is two-sided |
| Sprecher, Treger, Wondra, Hilaire & Wallpe 2013, *JESP* 49(5):860 *(secondary)* | Strangers who took turns disclosing liked each other more than those where one spoke and one listened | only reciprocated talk builds regard |
| Collins & Miller 1994, *Psychol Bull* 116:457 *(read)* | Disclosure and liking: we like those who disclose to us (d = 0.281; 0.272 in strong experiments), and we like those we have disclosed to (d = 0.317, k = 5). Varied, and some studies find the opposite | direction, for both the speaker and the listener. A gap for depth (§8) |
| Zajonc 1968, *JPSP* monograph *(secondary)*; Montoya et al. 2017, *Psychol Bull* 143(5):459 *(abstract)* | Exposure raises liking; over 268 curves the slope is positive and the quadratic term negative | diminishing gains |
| Norton, Frost & Ariely, reply in *JPSP* 2011 *(secondary)* | Dispute that familiarity breeds liking in everyday life | why the zero arm is mandatory |
| Baumeister et al. 2001, *Rev Gen Psychol* 5(4):323 *(abstract)* | Bad events weigh more than good ones, close relationships included | losses are events, larger than the gain of a short talk |

No source gives a magnitude on this pack's scale. §3.2's conversions are modelling choices and are labelled so.

## 3. Design

### 3.1 Two properties of contact

```yaml
# configure/relationships.yaml, a world that opts in
parameters:
  - { spoke_familiarity: 0, talk_familiarity_per_hour: 6, talk_regard_per_hour: 150 }
```

| Parameter | Default | Bound | Meaning |
| --- | --- | --- | --- |
| `talk_familiarity_per_hour` | **0** | 0 … 10 000 | what an hour of speech between the two, whoever speaks, adds to familiarity, each way |
| `talk_regard_per_hour` | **0** | 0 … 10 000 | what an hour of **reciprocated** speech adds to regard, each way, from neutral |

Both are scoped by `actor`, `target` and `place`, as `spoke_familiarity` is. `spoke_familiarity` stays: a world may use either, and
one that opts in sets it to 0. The compiled default stays 10.

**The clock is speech.** On each `spoke` of duration `d = until − at` (CC-d), for the holder:

```text
familiarity  += talk_familiarity_per_hour × d / 3 600
reciprocated  = 2 × min(seconds I have spoken to them, seconds they have spoken to me)
regard       += talk_regard_per_hour × Δreciprocated / 3 600 × (1 000 − max(regard, 0)) / 1 000
```

- **What happened between the two decides.** A monologue adds familiarity and no regard until the other speaks. Silence and waiting add nothing.
  No rule mentions a friend, a level or a rate of friendship (E-6).
- **Diminishing gains.** The last factor slows regard as it nears its bound. Talk repairs a negative regard at the rate from neutral.
- **Independent of the host.** Durations come from the words. The same lines give the same values at any pace.
- **Whole integers.** An added second is a fraction of a point, so the entry keeps the two totals and two remainders:
  `talk: { mine_s, theirs_s, familiarity_rest, regard_rest }`. It is absent from the encoding until a rate applies, and is never disclosed
  (it is bookkeeping; the disclosed values are whole).
- The totals run over the whole acquaintance, not per conversation: an answer given tomorrow reciprocates today's story. Sprecher et al. found that
  pairs who swapped roles later did not fully catch up, so this is slightly generous to turn-taking across conversations.

### 3.2 The reference values, and where they come from

| Value | Derivation | Honest limit |
| --- | --- | --- |
| **6 familiarity an hour** | Friendly's familiarity threshold, 300, at Hall's 50 h. Friend's 600 then falls at 100 h (Hall: 80–100) and Close's 900 at 150 h (Hall: over 200, so early) | Hall counts hours *together*, and speech is only part of them. Counting speech alone makes acquaintance slower than Hall's |
| **150 regard an hour** | Reis Study 2: a least-squares slope of 0.09 of a 7-point scale per chat, chats of 12.5 min, one scale point taken as 2 000 ÷ 6 = 333 regard: about 145 | Taking the scale as neutral-to-high instead of dislike-to-like halves it, hence the 75 arm. Study 1's intimate questions gave some twenty times more. 1.5 h of evidence is extrapolated |

The two rates differ because the evidence does: liking moves within minutes, friendship takes weeks. Levels need both, so **familiarity is the
gate and regard is the direction**.

### 3.3 How regard falls

Talk itself never lowers regard: no source read supports a loss from talking as such. Regard falls by what people do, and by time:

| Cause | Owner of the fact | Change | As reciprocated speech, near neutral |
| --- | --- | --- | --- |
| a line left unanswered (MC-1) | `conversation` | −10 | 4 min |
| walked away from (MC-1) | `conversation` | −15 | 6 min |
| an invitation declined | `group-activity` | −30 | 12 min |
| no contact (`ARC-86`, opt-in) | — | fades toward 0 | — |

An accepted invitation (+50) equals 20 min. These entries keep their owners, values and authored labels; this design adds none and
changes none. Being ignored outweighs a short chat and not an evening together, which is the direction Baumeister et al. give.
The sizes remain authored, so §6's arms apply.

### 3.4 What this will and will not show

Applied to the same journals (`whatif.py`; arithmetic, not a run, and people would behave differently):

- Regard would move for every pair in which both spoke. Over three days: median +2.9, 90th percentile +14.5, maximum +26.6.
- Speech-based familiarity would reach at most 1.25 points: the busiest pair spoke for about 12 minutes in three days.
- **There would still be no `relationship-changed`.** Nobody becomes a friend after 12 minutes of speech, and the rule should not say so.

So the design makes the outcome *visible as a value*, not as a level. Experiments must read familiarity and regard themselves: T1's
script already folds both from the facts, and gains this rule. A study of levels needs weeks of world time, prior ties (#847), or both.
Raising a rate until short runs produce friends would be the target rate E-6 forbids.

### 3.5 Decay while people talk

A contact first re-bases the values at their faded reading (`ARC-86`), and a curve may round down by a point each time (`power` does for any elapsed
second). With gains of a fraction of a point per line, that rounding would erase them. Where a talk rate applies, a line less than an hour after
the last contact therefore does not re-base: two people in the middle of an evening are not forgetting each other. Longer gaps re-base as
today. The forgiven fading is at most one hour's for each such contact.

## 4. What stays byte-identical

- **A world that sets neither parameter:** every fact, value, disclosed record and stored entry is unchanged. No bundled world has a
  `configure/relationships.yaml`, so none has a configured fact to grow. A world that does have one gains two fields in that fact's payload.
- The genesis composition changes, because `relationships`' version rises, as for FG-a. Digests that include it are re-recorded with that one
  reason.
- `level.rs`, the five existing increments, decay, the cap, the `knows` edge and every fact type: unchanged.

## 5. Invariants

- **I-TR-1.** Only `relationships` writes these values, reducing published facts. `conversation` does not learn what regard is.
- **I-TR-2 (removal).** Both rates at 0 is exactly today.
- **I-TR-3 (cadence).** The same lines give the same values whatever the pace, stride or host.
- **I-TR-4 (no target).** No rule, parameter or test refers to how many ties, friends or crossings there should be.
- **I-TR-5 (same rule for all).** Nothing depends on who drives a Person, or on what a line's text means. No model judges a conversation.
- **I-TR-6 (replay).** Values are a function of the logged facts. A resume at any line gives the uninterrupted values.

## 6. Sensitivity arms (binding on any pre-registration that reads regard)

| Arm | `talk_regard_per_hour` | Event entries | Asks |
| --- | --- | --- | --- |
| Reference | 150 | defaults | |
| Half | 75 | defaults | does the conclusion survive the scale choice? |
| **Zero talk effect** | **0** | defaults | is the finding only this rule? |
| **Zero effect** | **0** | all 0 | regard stays 0; any "regard" finding here is an artefact |

- For people driven by an LM, the arms can be computed from **one** session's facts, because regard does not reach them until a level is crossed (G-TR-1). For `motivated`
  and `drive`, which read it, each arm is its own run.
- A result that is just the rule read back ("pairs who talk more like each other more") is an input, not a finding. The pre-registration says which
  outcome is not implied by the rule.
- Values are never tuned on a study's outcome (E-6). A later calibration names its target and holds out its evaluation.

## 7. Tests and mutants

| ID | Test (in-process unless said) | Mutant it catches |
| --- | --- | --- |
| T-1 | Ann speaks 60 s, Bob 60 s: both gain regard for 120 s and familiarity for 120 s, by hand-computed integers | M-1 counts lines, not seconds; M-2 a factor of 2 lost |
| T-2 | Ann speaks 10 min, Bob nothing: familiarity rises, regard stays 0; then Bob speaks 1 min: regard for 2 min | M-3 `max` or a sum in place of `min` |
| T-3 | 600 lines of 1 s equal one exchange of the same total | M-4 remainders dropped |
| T-4 | The same lines at paces of 60 s and 300 s: equal values | M-5 the conversation's extent used as the clock |
| T-5 | Regard 900 gains a tenth of what regard 0 gains; −200 gains the neutral amount; never past 1 000 | M-6 the diminishing factor missing, or above 1 |
| T-6 | Talk, then a decline: regard falls and the level is stated; more talk raises it again | M-7 talk's gain overwriting an event's loss |
| T-7 | Both rates at 0: entries byte-equal to the base build's, no `talk` key; every bundled world's facts unchanged (real binary) | M-8 the ledger written when off |
| T-8 | Each bundled curve, a one-day constant: 100 lines within an hour never end below where they began; a two-hour gap fades | M-9 re-basing on every line; M-10 never re-basing |
| T-9 | Actor, target and place scoping; `acquaint` forbidden adds nothing | M-11 the counterpart's rate used for the holder |
| T-10 | Real binary: talk → persist → kill mid-conversation → resume → values equal to the uninterrupted run; the ledger is not disclosed | M-12 the ledger not stored; M-13 disclosed |
| T-11 | With MC-1 merged: talk, an ignored line and a walk-out in one log sum as §3.3 says | M-14 an entry applied twice |

**Integration checkpoint:** T-10 and T-11 on two scripted people. **Ownership:** static, in-process and real binary. No model run is needed,
because no model behaviour is claimed.

## 8. Plan, non-goals and gaps

One PR, size S, after CC-d. If MC-1 is on `main` by then, the version rises once on top of it; if not, T-11 moves to MC-1.

- **C1 `feat(relationships): talk time builds familiarity, and reciprocated talk builds regard (opt-in)`** — `interactions.rs` (two parameters, their
  sources and "modelling choice" in the schema text), `component.rs` (the ledger, remainders), `system.rs` (`spoke`'s change, §3.5). T-1 … T-6, T-8, T-9.
  - [ ] Implementation · [ ] Validation · [ ] Review
- **C2 `test(cli),docs: parity, resume, MODULE_SPEC, ARC-399`** — T-7, T-10, T-11; MODULE_SPEC §4.2 with §6's rule; README; generated reference.
  - [ ] Implementation · [ ] Validation · [ ] Review

Each commit's full eight-section checklist and the execution contract are written at freeze, once §9 is ruled.

**Non-goals.** New levels or thresholds; judging a line's content or tone; co-presence without talk; changes to `conversation`, a Controller or a prompt.

**Rejected.** Regard per line (rewards many short lines). An LM scoring each conversation (E-2, E-8, and a world must run with no model). A random
"did they get on" draw (an outcome, not a property). The conversation's extent as the clock (§1.3).

**Gaps.**
- **G-TR-1.** An LM-driven Person is told of a tie only when a level is crossed: no reader in the LM controller uses the disclosed values. So between crossings
  regard changes without the Person perceiving it (E-3), and it cannot influence what an LM person does. Wording one's own regard is a
  worded-facts (FR) item, separate from this rule.
- **G-TR-2.** Depth. The evidence is about *what* is disclosed, and here a minute about the weather equals a minute about a loss. MC-2's `talk.about`
  states a topic, not depth.
- **G-TR-3.** Hours at work count like any others, though Hall found they count for less. A world can scope the rate by `place`.
- **G-TR-4.** Similarity and personality match, which also drive liking, are not modelled.

## 9. Operator questions

| ID | Question | Recommendation |
| --- | --- | --- |
| **Q-TR-1** | The rule: familiarity from seconds of speech; regard only from reciprocated speech, with diminishing gains; falls only from events and fading? | **Yes** |
| **Q-TR-2** | The reference rates: 6 familiarity and 150 regard an hour? | **Yes**, as modelling choices with the half and zero arms. They are real-life rates, so **a three-day run will still show no level change**. Read the values; study levels over weeks or from prior ties. The alternative, a compressed clock, is a game-tempo setting and would have to be declared as one |
| **Q-TR-3** | Amend the frozen MC-1 so that a line counts as unanswered only when the addressee said **nothing** in that conversation? | **Yes.** As written, every conversation that trails off counts as being ignored: 358 of 358 silences, 271 of them after both had spoken. The cost: a question ignored in mid-conversation goes unrecorded |
| **Q-TR-4** | Which worlds switch it on? | **Research worlds only, by their own configuration.** The bundled playable worlds keep today's rule until a play test compares the two |
| **Q-TR-5** | Count time spent together without talking, and the length of a shared activity? | **Not in this PR.** Hall's hours include it, so it is the natural next step, but it needs its own measure of who is *with* whom rather than merely in the same room. Activities keep their flat entries |
| **Q-TR-6** | Tell an LM-driven Person how they regard someone, between level changes (G-TR-1)? | **Yes, as a separate worded-facts item**, before any study claims that regard shapes LM behaviour |

## 10. Ledger

- 2026-12-22: r1 written from the audit of §1. No implementation, no model run, $0.
