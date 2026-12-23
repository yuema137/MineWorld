# PR TR: talk changes regard, and time in contact, not a count of lines, builds familiarity

## DRAFT r2 — not frozen

**Status:** r2 folds in the red-team review (PASS-WITH-NITS, C1–C4 and N1–N5: `/Users/yuema137/mineworld-worktrees/_reviews/870-20261222.md`)
and the operator's rulings of 2026-12-22, relayed by the coordinator (§9). Nothing here authorizes implementation.
**Ruled:** the clock is real speaking time, slow and realistic, with no level change in three days accepted; research worlds only, with half-rate
and off arms; "unanswered" means the addressee said nothing in the whole conversation. Then, with r2's numbers shown: the
reference rate and its arms (Q-TR-2), no cap but limited claims (Q-TR-7), and what counts as a walk-out (Q-TR-8). Q-TR-5 and Q-TR-6 have not been asked and are outside this PR.
The red team's re-review of r2 is outstanding, so this is not frozen.
**Requested by:** the coordinator, 2026-12-22, after the v2.2 biographies: in eight Haiku sessions nobody's relationship
ever changed level, although people talked hundreds of times.
**Audit base:** `origin/main @ e2a54383c` (CC-d, #862, merged); the sessions predate it. Worktree
`/Users/yuema137/mineworld-worktrees/design-regard`, branch `docs/pr-design-talk-regard`.
**Owner:** `relationships`, alone. **Decision record:** `ARC-399` (proposed; #871 holds `ARC-398`, #847 takes `ARC-400`).
**Depends on:** CC-d (#862, on `main`: a line's real duration). **Composes with:** MC-1
([`pr-mc1-conversation-world.md`](pr-mc1-conversation-world.md), frozen, not started) and
[`mt-conversation.md`](mt-conversation.md) §4.2; #847 (prior ties).
**Binding:** `ENGINEERING_RULES.md` §23 (E-2, E-3, E-6, E-7, E-8); `ARC-28`, `ARC-86`, `ARC-393`.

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
id and put in id order. The counts equal each session's `counts.tsv`. Scripts and outputs: `_scratch/regard/{facts,audit,silence,whatif,round2,nonanswer}.py`,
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

MC-1 r2 lowers the last speaker's regard by 10 when a conversation ends by silence and "the addressee spoke no line after
`last_line`". `last_line` is the last line *of either person*, so that condition always holds. **Every** silence is an unanswered
line, apart from the asleep case:

| Of 704 closings | Count |
| --- | --- |
| by silence | 358 |
| … in which a member had already left the place before the silence closed (MC-1: `departed`) | 26 |
| … in which the addressee was asleep at the last line | 1 |
| … that MC-1 r2 would therefore call `unanswered` | about 330 |
| … in which the addressee **had** spoken earlier in that conversation | 271 (76 %) |
| … in which the addressee never said a word | 87 |

Somebody always speaks last, so an exchange that trails off after "See you" counts as being ignored. **`departed` has the same defect:** of the 26
who left before the silence closed, 19 left after both had spoken, and MC-1 r2 calls each a walk-out (−15 regard, +60 balance). MC-1's own T-1 ("Bob answering → none")
contradicts its D-MC1-1, so this repairs an inconsistency rather than reopening a ruling.

Directed ties below zero after three days, of 396 (`round2.py`), at §3.2's reference talk rate and with MC-1's −10 and −15:

| Rule | Ties below zero |
| --- | --- |
| MC-1 r2 as written | 135 |
| unanswered = the addressee never spoke; every departure a walk-out | 52 |
| both amended (§3.6) | about 39 |

The cost of the ruled criterion: 18 of the 271 last lines contain a question, so at most that many real questions go unrecorded.

**None of the 87 non-answers was a choice to stay silent.** `nonanswer.py` reads each addressee's decision log for the line that went unanswered:

| What the addressee's Controller did | Count |
| --- | --- |
| was asked about the line; both attempts failed the host's checks, so it fell back | 35 |
| was asked, and the seat's daily call budget was spent | 18 |
| was asked at that moment about someone else's line; this line was in its input but was never put to it as something said to it | 34 |
| considered the line and chose to do nothing | **0** |

Across all eight sessions a consult about a line ended in a chosen silence 8 times, against 3 400 acts. So in these runs "being ignored" is an artefact of
the host, not of people, and any regard it takes away would be too. §6 makes this a condition. This is evidence about the sessions, not a reason to look
behind the Controller in a world rule: the world cannot know why nobody answered (I-TR-5).

Two smaller findings on the same document: `relationships` does not answer conditions (`CONDITIONS` is unset), so MC-1's "`while:`
scoping as today" and T-3's `while: provision` entry cannot be written yet; and its "a `relationship-changed` fact, as
`declined_regard` emits one" holds only when a level is crossed.

## 2. Evidence

"Read" means the paper's own text was read on 2026-12-22. "Abstract" and "secondary" mean only that much was reached.

| Source | What it says | Used for |
| --- | --- | --- |
| Hall 2019, *J Soc Pers Relat* 36(4):1278, doi 10.1177/0265407518761225 *(abstract; hours from the University of Kansas release)* | More hours together go with closer friendship, and predict change over 9 weeks. 40–60 h to a casual friend, 80–100 h to a friend, over 200 h to a good friend. Hours working together count for less. Some kinds of everyday talk predict closeness | familiarity's rate (§3.2) |
| Reis, Maniaci, Caprariello, Eastwick & Finkel 2011, *JPSP* 101:557 *(read)* | Strangers talking live like each other more the more they talk. Study 1: 129 s against 394 s of taking turns, attraction 3.55 against 4.17 of 7 (d = 0.91). Study 2: one to eight free **typed** chats (AOL Instant Messenger, asked to last about 15 min; about 525 words a transcript, Table 2), about 2.93 rising to 3.84 (read off Figure 1), linear trend p < .03. Liking and wish for friendship are anchored "neutral [or dislike]" to "an exceptional amount"; similarity and closeness start at the bottom. Each partner had to contribute at least six times, "to keep it from becoming one-sided". Mediated by responsiveness, comfort and knowledge | regard's rate, and that the talk is two-sided |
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
  - { spoke_familiarity: 0, talk_familiarity_per_hour: 6, talk_regard_per_hour: 330, activity_familiarity: 6 }
```

| Parameter | Default | Bound | Meaning |
| --- | --- | --- | --- |
| `talk_familiarity_per_hour` | **0** | 0 … 10 000 | what an hour of speech between the two, whoever speaks, adds to familiarity, each way |
| `talk_regard_per_hour` | **0** | 0 … 10 000 | what an hour of **reciprocated** speech adds to regard, each way, from neutral |
| `talk_continues_minutes` | 60 | 0 … 1 440 | a line this soon after the last contact continues it, and does not re-base the fading (§3.5). **A modelling choice**, without a source; inert while both rates are 0 |

All three are scoped by `actor`, `target` and `place`, as `spoke_familiarity` is. `spoke_familiarity` stays: a world may use either, and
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
- **Independent of the host.** Durations come from the words. The same lines give the same values at any pace. They do depend on the world's own
  `words_per_minute` (60 … 600), which is a rule of that world.
- **A line is credited in full when it is said**, as `spoke` states its whole duration then. A listener who leaves half-way through is credited with all of it; at a
  mean line of 6 seconds this is negligible, and the alternative needs a second fact.
- **Whole integers.** An added second is a fraction of a point, so the entry keeps the two totals and two remainders:
  `talk: { mine_s, theirs_s, familiarity_rest, regard_rest }`. It is absent from the encoding until a rate applies, and is never disclosed
  (it is bookkeeping; the disclosed values are whole). `discloses` sends the stored record as it is, so C1 must **strip `talk` there explicitly**.
- The totals run over the whole acquaintance, not per conversation: an answer given tomorrow reciprocates today's story. Sprecher et al. found that
  pairs who swapped roles later did not fully catch up, so this is slightly generous to turn-taking across conversations.

### 3.2 The reference values, and where they come from

**Familiarity: 6 an hour.** Friendly's familiarity threshold, 300, is placed at Hall's 50 hours. Friend's 600 then falls at 100 h (Hall: 80–100) and Close's 900
at 150 h (Hall: over 200, so early). Hall counts hours *together*, and speech is only part of them, so counting speech alone is slower than Hall. **This is a
calibration** in the sense of E-6: Hall 2019 is the target, and MODULE_SPEC records it. A study may therefore never report how long people took to reach a level as a finding.

**Regard: a range, not a number.** r1's 150 an hour was wrong. It divided by the chats' 12.5 minutes, but the chats were typed, and this rule's clock is speech computed from words:
525 words at 193 a minute are 2.7 minutes. It also read a scale that starts at neutral as if it started at dislike. Redone, near neutral:

| Evidence | One scale point = 1 000 ÷ 6 = 167 (scale starts at neutral, as anchored) | One point = 2 000 ÷ 6 = 333 (scale starts at dislike) |
| --- | --- | --- |
| Reis Study 2: slope 0.0905 a chat, 2.7 min of speech a chat | **about 330 an hour** | about 670 |
| Reis Study 1: +0.62 between 129 s and 394 s of prompted personal questions, spoken | about 1 400 | about 2 800 |

Assumptions, each a modelling choice: the seven steps are equal and spread over this pack's whole half-scale; typed words count as spoken ones; the composite (similarity,
liking, wish for friendship, closeness) stands for regard; strangers in a laboratory stand for a town. **Reference: 330**, the anchored reading of the freer and longer study. The arms are
165, 330, 660 and 1 400 (§6): they span the anchored readings of both studies. 2 800, the least supported combination, is outside them, and a report says so.

**What the rule does over weeks.** From neutral, at 330 an hour, regard passes 100 / 300 / 600 after 0.3 / 1.1 / 2.8 hours of reciprocated speech and 950 after 9 (at 165: 0.6 / 2.2 / 5.6 / 18;
at 1 400: 0.1 / 0.3 / 0.7 / 2.1). Friendly by familiarity needs 50 hours. So over weeks **every pair that keeps talking, and suffers no losses, sits near the top of regard, and its level becomes a clock of
hours talked.** That is a property of the rule, not a discovery about people.

**The limit of the evidence: 22 minutes** of reciprocated speech for a pair (Study 2's eight chats), worth +114 regard at 330. Nothing read supports the curve beyond it. Hence
a binding rule rather than a hidden cap: a study reports each pair's reciprocated minutes, and **may not interpret regard, or a level that depends on it, for a pair beyond 22 minutes** except as the
rule's own extrapolation. Its report says in plain words that long-run results rest on an assumption (Q-TR-7, ruled).

The two rates differ because the evidence does: liking moves within minutes, friendship takes weeks. Levels need both, so **familiarity is the
gate and regard is the direction**.

### 3.3 How regard falls

Talk itself never lowers regard: no source read supports a loss from talking as such. Regard falls by what people do, and by time:

| Cause | Owner of the fact | Change | As reciprocated speech, near neutral |
| --- | --- | --- | --- |
| a conversation in which the other never said a word (MC-1, amended) | `conversation` | −10 | 1.8 min |
| walked out on (MC-1, amended) | `conversation` | −15 | 2.7 min |
| an invitation declined | `group-activity` | −30 | 5.5 min |
| no contact (`ARC-86`, opt-in) | — | fades toward 0 | — |

An accepted invitation (+50) equals 9 minutes. These entries keep their owners, values and authored labels; this design adds none and
changes none.

- **The entries still outweigh most talk.** A single −10 exceeds the median pair's three days of talk (+6.4 at 330). Of the 69 ties with a true non-answer, 38 end below zero at 330, 56 at 165 and
  20 at 1 400. The entries were authored for a scale on which nothing else moved regard, so §6 adds an arm that halves them.
- **With this PR alone, regard in an LM world only rises.** The sessions hold no declined invitation, fading is off by default, and MC-1 is not built. **A research world may therefore set
  `talk_regard_per_hour` above 0 only with MC-1 (as amended) merged or `regard_decay` configured.** MODULE_SPEC and §6 state it.
- **Activities ran on the old clock.** `activity_familiarity` is 50, which is 8.3 hours of talk, so six activities would reach Friendly's familiarity. An activity lasts one hour
  (`ACTIVITY_LENGTH`), and Hall counts hours together, so the reference configuration sets it to **6**. `activity_regard` (+20) stays an authored default and falls under the scaled arm.

### 3.4 What this will and will not show

Applied to the same journals (`whatif.py`; arithmetic, not a run, and people would behave differently):

- Regard would move for every pair in which both spoke. Over three days at 330 an hour: median +6.4, 90th percentile +31.9, maximum +58.5. (At 165: 3.2 / 15.9 / 29.2; at 660: 12.8 / 63.8 / 117; at
  1 400: 27 / 135 / 248.)
- Speech-based familiarity would reach at most 1.25 points: the busiest pair spoke for about 12 minutes in three days. All pairs are inside the 22 minutes.
- **There would still be no `relationship-changed`, at any rate in the range**, because familiarity is the gate. Nobody becomes a friend after 12 minutes of speech, and the rule should not say so.

So the design makes the outcome *visible as a value*, not as a level. Experiments must read familiarity and regard themselves: T1's
script already folds both from the facts, and gains this rule. A study of levels needs weeks of world time, prior ties (#847), or both.
Raising a rate until short runs produce friends would be the target rate E-6 forbids.

### 3.5 Decay while people talk

A contact first re-bases the values at their faded reading (`ARC-86`), and a curve may round down by a point each time (`power` does for any elapsed
second). With gains of a fraction of a point per line, that rounding would erase them. Where a talk rate applies, a line within `talk_continues_minutes` of
the last contact therefore does not re-base: two people in the middle of an evening are not forgetting each other. Longer gaps re-base as
today. The forgiven fading is at most that window's for each such contact. **Only `spoke` skips the re-base.** Any other cause inside the window, such as a declined invitation, re-bases
at its own instant and then applies its loss, exactly as today.

### 3.6 The amendment to MC-1

Made as a dated revision of `pr-mc1-conversation-world.md` (r3) in this PR, with its tests and mutants. In short:

- `unanswered` is stated only when the addressee **spoke no line in that conversation** (ruled 2026-12-22).
- a departure is a **walk-out** only when the leaver goes while a line to them is still being spoken, or never said a word to someone who had spoken to them. Otherwise
  leaving a finished exchange has no consequence. Ruled 2026-12-22 (Q-TR-8). In the sessions 10 of the 26 departures would be walk-outs.
- both facts are read by `relationships` (−10, −15), by **`motivation`** (+100, +60 social balance) and by **MC-2's `drive`**, so all three change together.

### 3.7 Who reads these values, and what the opt-in does to each

| Reader | What it reads | Effect of the opt-in |
| --- | --- | --- |
| `level.rs`, `relationship-changed` | both | levels take weeks instead of minutes |
| the cap's eviction order | familiarity, then recency | most ties sit at 0 or 1, so ties break by recency. Harmless below 150 people |
| `motivated` | familiarity and regard curves (`considerations.rs`) | everyone reads as nearly a stranger by familiarity, and preferences rest on regard |
| `drive` (MC-2, frozen, not built) | `familiarity_bands: [100, 400]`; below 100 only depth 0 | 100 is about 17 hours of speech, so `drive` people would stay at small talk for a whole study. **A world with `drive` seats may not opt in until its bands are set for this clock**; that is MC-2's to decide (G-TR-6) |
| the agent client, the 2D HUD | the disclosed values, names | shown as they are |
| LM people | nothing between crossings | G-TR-1 |

## 4. What stays byte-identical

- **A world that sets neither parameter:** every fact, value, disclosed record and stored entry is unchanged. No bundled world has a
  `configure/relationships.yaml`, so none has a configured fact to grow. A world that does have one gains three fields in that fact's payload.
- The genesis composition changes, because `relationships`' version rises, as for FG-a. Digests that include it are re-recorded with that one
  reason.
- `level.rs`, the five existing increments, decay, the cap, the `knows` edge and every fact type: unchanged.

## 5. Invariants

- **I-TR-1.** Only `relationships` writes these values, reducing published facts. `conversation` does not learn what regard is.
- **I-TR-2 (removal).** Both rates at 0 is exactly today.
- **I-TR-3 (cadence).** The same lines give the same values whatever the pace, stride or host, in a world with the same `words_per_minute`.
- **I-TR-4 (no target).** No rule, parameter or test refers to how many ties, friends or crossings there should be.
- **I-TR-5 (same rule for all).** Nothing depends on who drives a Person, or on what a line's text means. No model judges a conversation.
- **I-TR-6 (replay).** Values are a function of the logged facts. A resume at any line gives the uninterrupted values.

## 6. Sensitivity arms (binding on any pre-registration that reads regard)

| Arm | `talk_regard_per_hour` | Event entries | Asks |
| --- | --- | --- | --- |
| Reference (ruled) | 330 | defaults | |
| Half (ruled) | 165 | defaults | does the conclusion survive a slower rate? |
| Double (ruled) | 660 | defaults | … and the other reading of the scale? |
| High (ruled) | 1 400 | defaults | … and the spoken study's estimate? |
| **Off (ruled)** | **0** | defaults | is the finding only this rule? |
| Events halved | 330 | halved (−5, −8, −15; +25, +10) | is it only the authored losses and gains? |
| **Zero effect** | **0** | all 0 | regard stays 0; any "regard" finding here is an artefact |

**Every study runs the five rate arms (0, 165, 330, 660, 1 400), and a conclusion counts only if it holds across them** (Q-TR-2, ruled). At 0, "holds" means that it does not come from this rule alone.
The two event-entry arms are this design's addition, from the red team's C3.

**Conditions on any world that opts in** (also in MODULE_SPEC):

1. MC-1 as amended is merged, or `regard_decay` is configured (§3.3).
2. `spoke_familiarity: 0` and `activity_familiarity: 6`, so that every source of familiarity runs on one clock.
3. No `drive` seat until its bands are set for this clock (§3.7).
4. **The run reports why each non-answer happened** (budget spent, failed validation, asked about another line, chosen), as §1.4 does. A run in which non-answers are mostly the host's may not interpret a
   fall in regard or a rise in the social balance; the pre-registration names the share it accepts.
5. Regard is not interpreted beyond 22 reciprocated minutes a pair, and time to reach a level is never a finding (§3.2). A report with long-run results says that they are an assumption of the rule.

- For people driven by an LM, the arms can be computed from **one** session's facts, but only while all of these hold: no arm crosses a level (a crossing is told to the person), no seat runs a Controller that reads
  the values (`motivated`, `drive`, the rule fallback where it does), and Q-TR-6 is not built. Otherwise each arm is its own run.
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
| T-8 | Each bundled curve, a one-day constant: 100 lines within an hour never end below where they began; a two-hour gap fades; a decline inside the window re-bases and then subtracts | M-9 re-basing on every line; M-10 never re-basing; M-15 a decline skipping the re-base |
| T-9 | Actor, target and place scoping; `acquaint` forbidden adds nothing | M-11 the counterpart's rate used for the holder |
| T-10 | Real binary: talk → persist → kill mid-conversation → resume → values equal to the uninterrupted run; the ledger is not disclosed | M-12 the ledger not stored; M-13 disclosed |
| T-11 | With MC-1 merged: talk, an ignored line and a walk-out in one log sum as §3.3 says | M-14 an entry applied twice |
| T-12 | With MC-1 merged: Ann speaks three lines and Bob none: `unanswered`, −10, and **no** regard from talk for either | M-16 talk credited to a pair MC-1 says never answered |
| T-13 | With MC-1 merged: both speak, the exchange trails off, Bob leaves: talk's gain stands and nothing is subtracted; Bob leaving while Ann is mid-line: −15 | M-17 every departure a walk-out |

**Integration checkpoint:** T-10, T-11, T-12 and T-13 on two scripted people. **Ownership:** static, in-process and real binary. No model run is needed,
because no model behaviour is claimed.

## 8. Plan, non-goals and gaps

One PR, size S. If MC-1 is on `main` by then, the version rises once on top of it; if not, T-11 … T-13 move to MC-1.

- **C1 `feat(relationships): talk time builds familiarity, and reciprocated talk builds regard (opt-in)`** — `interactions.rs` (three parameters, their
  sources and "modelling choice" in the schema text), `component.rs` (the ledger, remainders), `system.rs` (`spoke`'s change, §3.5). T-1 … T-6, T-8, T-9.
  - [ ] Implementation · [ ] Validation · [ ] Review
- **C2 `test(cli),docs: parity, resume, MODULE_SPEC, ARC-399`** — T-7, T-10, T-11; MODULE_SPEC §4.2 with §6's arms and conditions; README; generated reference.
  - [ ] Implementation · [ ] Validation · [ ] Review

Each commit's full eight-section checklist and the execution contract are written at freeze, once §9 is ruled.

**Non-goals.** New levels or thresholds; judging a line's content or tone; co-presence without talk; changes to `conversation`, a Controller or a prompt.

**Rejected.** Regard per line (rewards many short lines). An LM scoring each conversation (E-2, E-8, and a world must run with no model). A random
"did they get on" draw (an outcome, not a property). The conversation's extent as the clock (§1.3). A hard ceiling on what talk alone can
build: no source says liking stops there, and choosing the ceiling would choose in advance who can become friends.

**Gaps.**
- **G-TR-1.** An LM-driven Person is told of a tie only when a level is crossed: no reader in the LM controller uses the disclosed values. So between crossings
  regard changes without the Person perceiving it (E-3), and it cannot influence what an LM person does. Wording one's own regard needs the reader that #847 r3
  designs (its §3.3): the owner words an entry and the LM controller renders it. This rule adds nothing to it.
- **G-TR-2.** Depth. The evidence is about *what* is disclosed, and here a minute about the weather equals a minute about a loss. MC-2's `talk.about`
  states a topic, not depth.
- **G-TR-5. Valence, the main way this rule can be wrong.** It is blind to content: a quarrel or an insult raises regard as a kind word does. Judging the text is ruled out here (E-2, E-8, no model in a world rule).
  A later design could let a speaker *declare* an act such as an insult or an apology, as a fact. Until then a study may not read regard as "how well the talk went".
- **G-TR-6.** `drive`'s familiarity bands need values for this clock (§3.7, MC-2).
- **G-TR-7.** An LM person is asked about one line at a time, so a line said while someone else is speaking to them can go unanswered without being weighed (34 of 87, §1.4). That is a cognition-lane matter.
- **G-TR-3.** Hours at work count like any others, though Hall found they count for less. A world can scope the rate by `place`.
- **G-TR-4.** Similarity and personality match, which also drive liking, are not modelled.

## 9. Operator questions

**Ruled 2026-12-22** (relayed by the coordinator):

| ID | Ruling |
| --- | --- |
| **Q-TR-1** | Count by real speaking time: familiarity slowly; regard only from two-sided talk, with diminishing gains; falls from being ignored, refused, or fading. No level change in three days is accepted |
| **Q-TR-3** | A line is unanswered only if the addressee said nothing in the whole conversation |
| **Q-TR-4** | Research worlds only, with half-rate and off arms |
| **Q-TR-2** | Reference 330 regard an hour of two-sided speech; every study also runs 0, 165, 660 and 1 400; a conclusion counts only if it holds across the arms |
| **Q-TR-7** | No cap on what talk can build. Limit the claims, and say in reports that long-run results are an assumption |
| **Q-TR-8** | Leaving in silence after both have talked is not a slight. It counts only if someone leaves while being spoken to, or leaves without ever answering |

**Open, not asked yet, and outside this PR:**

| ID | Question | Recommendation |
| --- | --- | --- |
| **Q-TR-5** | Count time spent together without talking, and the length of a shared activity? | **Not in this PR.** Hall's hours include it, so it is the natural next step, but it needs its own measure of who is *with* whom rather than merely in the same room |
| **Q-TR-6** | Tell an LM-driven Person how they regard someone, between level changes? | **Yes, as its own small item after #847's reader is built**, which it reuses. It is needed before any study claims that regard shapes what LM people do. It changes every prompt, so sessions before and after it are not comparable |

## 10. Ledger

- 2026-12-22: r1 written from the audit of §1. No implementation, no model run, $0.
- 2026-12-22: Q-TR-2, Q-TR-7 and Q-TR-8 ruled with r2's numbers shown, relayed by the coordinator. Not frozen: the red team's re-review of r2 is outstanding.
- 2026-12-22: r2. Rulings recorded, without a rate. MC-1 revised (r3) in the same PR. No implementation, no model run, $0.

| Red-team item | Disposition in r2 |
| --- | --- |
| C1 the regard rate | §3.2: re-derived on the speech clock with the anchored scale, as a range with its assumptions; arms span it. Checked in the paper: Table 2's word counts 490.5–530.7 and the anchors |
| C2 weeks, extrapolation, valence, calibration | §3.2 (times to each threshold, the 22-minute limit, Hall as calibration target), Q-TR-7, G-TR-5 |
| C3 losses, dominance, activities, readers | §3.3, §3.7, §6's conditions and the halved arm |
| C4 the MC-1 amendment | §3.6 and MC-1 r3: `departed`, `motivation`, MC-2; counts corrected; the consult check was run (§1.4): 0 of 87 non-answers were chosen |
| N1 strip the ledger · N2 the window · N3 one session, many arms · N4 credit at the start · N5 `words_per_minute` | §3.1 · §3.5 and a parameter · §6 · §3.1 · I-TR-3 |
| Added mutants | M-15, M-16, M-17 |
