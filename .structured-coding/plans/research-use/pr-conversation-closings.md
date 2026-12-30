# PR CC: conversation closings, a world norm with a controller guard

## DESIGN FROZEN

**Design revision:** r3: r2 (head `aaa404ce9`, which passed the red team's re-review in `_reviews/811-20261209.md`
§"r2 re-review") plus the two re-review nits folded in (C-5 renamed; the client smoke check S-1).

**Approved by / evidence:** the operator, 2026-12-09, relayed by the coordinator: "全部照建议并定稿" ("everything as
recommended, and finalise"). Every question of §11 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-CC-1 | No per-line speaking time. **Reversed 2026-12-13** by `ARC-393` (PR CC-d, [`pr-cc-d-speaking-time.md`](pr-cc-d-speaking-time.md) §3) |
| Q-CC-2 | Option A. The framework default `longest_minutes` is 0 (off). The research worlds use 53 min with `part_after_length: true`. The playable worlds stay off |
| Q-CC-2b | After a farewell, and after a length closing with `part_after_length`, the pair is parted until `gap` passes; players included |
| Q-CC-3 | Accepted |
| Q-CC-4 | Each prereg decides workplace narrowing, with its source |
| Q-CC-5 | The repeat check, keeping digits |
| Q-CC-5b | The consult-budget fallback ships off, activated by §7.1's rule at 11 min |
| Q-CC-6 | Drop "answer them" |
| Q-CC-7 | F3 becomes CC-c |
| Q-CC-8 | F4 gets a separate issue, filed by the design session |
| Q-CC-9 | Gate 1: at most 2 sessions, ≤ US$1.00 in total, from the exploratory allowance |
| Q-CC-10 | Two PRs (CC-a, then CC-b), plus CC-c |
| Q-CC-11 | Suppression counts by arm in every prereg |

**Implementation base:** `origin/main` once this docs PR (#811) has merged. Each PR records its exact base commit in
its handoff.

**Execution contract:** §12 (CC-a, CC-b, CC-c).

**Lifecycle:** FROZEN. Scope, invariants and acceptance are frozen. Progress, evidence and bounded discoveries stay
writable.
**Revision 2 (2026-12-09), after the red team failed r1** (`_reviews/811-20261209.md`: B1, B2, B3, M1–M3, N1–N4):
- **Gate 1** gains criteria independent of the guard's measure (§7.1), and a pre-registered consult budget for
  wording-varied loops (D-CC-10).
- **The length cap** is a labelled backstop. It is off by default, and set to 53 min (Study 1 gamma p99) in the
  research worlds, with `part_after_length` (D-CC-4, Q-CC-2).
- **The clients' presentation** is audited (D-CC-11).
- **The rule and motivated invariant** now rests on measurement in 903 experiments-1 sessions and four 300-day runs
  (§6.1), not on an estimate.
- **The motivated exclusion** the first draft missed is added (D-CC-7).
- **The guard keeps digits** (M1). **Per-arm suppression counts** are added (M2).
- **Nits:** the Whittaker quotation is completed; player parting is stated; a wake/line ordering test is added; the
  `system.rs` budget is recorded.
**Effort:** `research-use`. This is one combined step/PR document for two PRs, CC-a and CC-b (§9), plus an optional
CC-c (§8.1). It is the only authority for this work.
**Requested by:** the coordinator, 2026-12-09, after exploratory round 1 (F1, F3, F4).
**Operator ruling, 2026-12-09:** "世界规则 + 控制器兜底" ("a world rule, with the controller as the fallback").
- The primary fix is a realistic, configurable world norm in `systems/conversation` that applies to every controller
  alike.
- The secondary guard is in `cognition/lm-controller`.
- Realism comes first ("我们要做的尽量真实", "what we build should be as realistic as possible"). Mechanisms are
  grounded in conversation research and use cited real-world values. No number is hand-tuned.
**Base:** `origin/main @ 7ffe88677`. Worktree `/Users/yuema137/mineworld-worktrees/design-conv-closings`, branch
`design/conversation-closings`.
**Author:** the CC design session, 2026-12-09 (a Claude Opus 5.5 subagent of the primary coordinator).
**Binding parents:**
- `CLAUDE.md` §§1, 2, 4: rules 1 (single ownership), 2 (kernel ignorance), 3, 5, 7, 8, 9, 10, 15.
- `docs/CORE_CONCEPTS.md`: §10 Process, §12.1 (what the world answers), §12.2 (joint Process), §17 Time.
- `docs/decisions/ARC-67.md`: two time domains. This effort leaves it unchanged.
- `.structured-coding/plans/action-duration/overall.md`: D-AD-1 (a conversation is a Process) and §3.3 (no per-line
  speech duration, deferred).
- `ARC-151`: what a rule decides by name is not drawn again. `ARC-281`: no durations disclosed for embodied acts.
- `ARC-383`: lockstep.
- The realism memory rule: information reaches people through in-world channels.

---

## 0. Short answer

Two LM people looped "You're welcome, Bob. Enjoy the quiet start." / "Thanks, Alice. I will." 484 times. The cause:
1. The world gives a conversation no way to close except by silence.
2. The LM controller asks its model on every line spoken to it.
3. The prompt says "When someone has just spoken to you … answer them".

Conversation analysis predicted exactly this. Schegloff and Sacks (1973, p. 294) observe that a turn-taking machinery
in which every utterance's completion makes a next turn relevant "generates an indefinitely extendable string of
turns to talk". Simply stopping does not end a conversation: it is heard as a silence within it. Real conversations
end through a **closing section**: an optional pre-closing ("O.K.", "We-ell"), then a **terminal exchange** such as
"bye" / "bye".

So this design gives the world what it lacks, in three parts, all owned by `conversation`:

1. **A farewell (the terminal exchange).** A new action, `end-conversation`. Either party of a running conversation
   may use it, optionally with a last line. The conversation ends at once, with
   `conversation-ended { …, how: farewell { by } }`.
2. **A length closing (an anti-degeneracy backstop, not a realism claim).** A conversation that has run
   `longest_minutes` world minutes is closed by the world, with `conversation-ended { …, how: length }`.
   - Long conversations (a dinner, an evening at the café) are ordinary. No research value is a natural upper bound
     on talk. So the cap is labelled as what it is: a guard against degenerate loops.
   - **Recommended (Q-CC-2, option A): the framework default is `0` (off).** The headless research worlds set it in
     content to **53 minutes**, the 99th percentile of real conversation length. That value comes from a gamma fit to
     Mastroianni et al.'s Study 1 (most recent real conversation, mean 13.97 min, SD 11.51; §2).
   - The playable reference worlds leave it off, so no player is cut off.
3. **Parting.** After a farewell, and after a length closing where a world enables one, the pair is *parted*.
   - A `talk` between them is refused with the pack's code `conversation-closed`, and is offered refused for the same
     reason, until they have been apart longer than the existing `gap`.
   - Then a line starts a new conversation, exactly as today.
   - Parting after a farewell applies to players and MCP agents alike, because the world does not know who drives a
     person (D-CC-6).

The existing idle closing (`gap`, 300 s) stays. It becomes `how: silence`.

**The LM guard (CC-b)** makes the model use what the world now offers. It also stops paying for lines that cannot
matter:
- The model gets an `end` act, shown when the world offers `end-conversation`.
- The prompt no longer orders a reply to every line.
- The prompt shows how long the conversation has run.
- No consult runs on a line from someone the world has parted me from.
- No consult runs on a repeated line once a conversation has at least four lines. Four is the minimal closing
  section: a pre-closing pair plus a terminal pair. The repeat check keeps digits, so a counteroffer is never taken
  for a repeat (M1).
- A **per-conversation consult budget** is pre-registered for loops that change their wording (D-CC-10). It is built
  and off by default, and is switched on by a stated Gate 1 outcome, not by a new design round.

**What each half buys.**
- **CC-a** gives every controller (rule, motivated, LM, human, MCP agent) a terminal exchange and a world that can
  close talk, with no kernel or contract change. **Measured:** in about 900 existing rule and motivated sessions and
  four 300-day golden runs, no rule or motivated conversation comes near any cap (§6.1).
- **CC-a alone does not fix the cost.** With a 53-minute backstop and a 5-minute parting, a degenerate LM pair would
  still loop about 91 % of the time.
- **CC-b** carries the cost. In the F1 loop the repeat guard stops consults from about the fifth line, and the idle
  closing ends the conversation 5 world minutes later. Gate 1 judges CC-b on criteria **independent** of the repeat
  measure it shares with the guard: calls and US$ per seat-day against the plan's estimate, and the lines and minutes
  per conversation, each bounded both ways (§7.1).

---

## 1. Evidence (exploratory round 1)

Source: `/Users/yuema137/mineworld-worktrees/exp-social-2/.structured-coding/plans/research-use/evidence/experiments-2/explore-round1.md`.
Session: `/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/explore/x-t3-resp-on-s201/`.
- World `mt-jobs-resp`, 6 luna seats, lockstep, seed 201, 2 days, 2 131 calls, US$0.97.
- Measured again for this design from `facts.tsv.gz` (2 164 `spoke` facts; conversations split at the 300 s gap, the
  pack's own rule):

| Measure | Value |
| --- | --- |
| Conversations | 153 (equals `counts.tsv`'s `conversation-started` 153) |
| Lines per conversation | median 2, p75 2, p90 5 |
| Longest | Alice–Bob: **973 lines**, 07:00–11:03 world time (14 580 s). It ended only because Bob's routine took him elsewhere at 11:00 |
| Next | Carol–Felix: 286 lines over 4 287 s; 284 over 4 257 s; 118 over 1 797 s; Felix–(18): 104 over 1 557 s |
| Lines repeating the speaker's previous line to the same listener (exact, window 1) | 1 556 / 2 164 = **71.9 %** |

The script used is the scratch `conv.awk` (session scratchpad, not committed). The pre-registered measure is
`loop_share.py` (§7).

What the distribution shows:
- Most conversations are short and realistic. The median of 2 lines matches the workplace data in §2.
- A few pairs run without bound, because nothing in the world or the controller ends them.
- The loops are not "long conversations". They are closing exchanges that never terminate, which is exactly the
  failure Schegloff and Sacks describe.

**F3**, the `rule` echo template nesting into itself, and **F4**, 19 completions padded with whitespace to
`finish: length`, are treated in §8.

---

## 2. Research grounding and defaults

Every default below has a source. Where research gives a distribution rather than a rule, the design takes a
documented statistic of it and says which one.

| Source | What it measured | What this design takes from it |
| --- | --- | --- |
| Schegloff, E. A. & Sacks, H. (1973). *Opening up closings.* Semiotica 8(4), 289–327. doi:10.1515/semi.1973.8.4.289 | How conversations end. A machinery where each utterance's completion makes a next turn relevant "generates an indefinitely extendable string of turns to talk" (p. 294). "Simply to stop talking is not a solution to the closing problem" (p. 295). The terminal exchange (an adjacency pair such as "bye"/"bye") lifts the transition relevance (p. 295 ff.). Possible pre-closings ("We-ell", "O.K.", "So-oo") may be answered by a return pass ("O.K." / "O.K."), and that begins the closing section (pp. 303–304) | (a) The world needs an explicit terminal act: `end-conversation`. (b) Silence alone stays a valid end: the `gap`. (c) The minimal closing section is **4 turns** (a pre-closing pair plus a terminal pair). This is the LM guard's K = 4 (D-CC-9) |
| Mastroianni, A. M., Gilbert, D. T., Cooney, G. & Wilson, T. D. (2021). *Do conversations end when people want them to?* PNAS 118(10), e2011809118. PMC7958231 | Study 1: 806 people's most recent conversation with an intimate. Actual duration mean 13.97 min, SD 11.51, median 10.00. Study 2: 252 stranger pairs in a lab, free to talk from 1 up to **45 minutes**. Actual duration mean 20.19 min, SD 11.80, median 19.00. Only 1.59 % ended when both wanted | (a) Study 2's 45 minutes is the **experimenters' imposed ceiling**, not an observed bound, so it is not used as a default. (b) Study 1 is the real-life distribution: right-skewed (mean > median). A gamma fit by its mean and SD (shape 1.473, scale 9.483 min) gives median 10.97 (reported 10.00), p95 36.6 and **p99 53.3 min**. A lognormal fit by its median and mean gives p99 67.0, but an SD of 13.63 against the reported 11.51, so it fits worse. The script is in §2.1. (c) **53 min** (gamma p99) is the backstop recommended for headless research worlds. It is labelled an anti-degeneracy backstop: 1 % of real conversations with intimates run longer (D-CC-4, Q-CC-2). (d) Study 1's median of 10 min is the upper bound of Gate 1's median conversation length (§7.1) |
| Whittaker, S., Frohlich, D. & Daly-Jones, O. (1994). *Informal workplace communication: what is it like and how might we support it?* CHI '94, 131–137. doi:10.1145/191666.191726 | Video of informal face-to-face workplace talk (N = 294). Mean duration 1.89 min overall: 2.37 in one's own office, 1.38 roaming. "50% of interactions last less than 38s." Frequent interactants 37.8 s; infrequent 219.0 s (Fig. 1, Fig. 2, p. 134). On closings, over the 152 own-office interactions analysed for structure (p. 134): "Only 3% of occasions ended with formal farewells ("bye", "see you"). There were also few verbal or visual orienting signs (e.g. turning away) given to indicate conversations were about to close: these only occurred on 21% of occasions." | (a) Workplace talk is brief. The measured round-1 median of 2 lines is realistic; the loops are not. (b) Most real conversations end without a "bye", so the idle closing stays the ordinary end and a farewell is optional. (c) It is a citable value a world author may use to narrow `longest_minutes` at workplaces (Q-CC-4). It is not a framework default |
| Levinson, S. C. (2016). *Turn-taking in human communication.* Trends Cogn. Sci. 20(1), 6–14 | Turns average about 2 s. The modal inter-turn gap is about 200 ms | Used only to show why a line cap would be wrong (D-CC-5): 53 minutes is about 1 590 turns of real speech, but a headless line is one 30 s consult |
| Yuan, J., Liberman, M. & Cieri, C. (2006). *Towards an integrated understanding of speaking rate in conversation.* Interspeech/ICSLP, 541–544 | Conversational English averages about 196 words per minute (111–291 per conversation) | Used only for Q-CC-1: a 7-word line takes about 2 s of speech. That is far below the 30 s headless consult stride, so a per-line speech duration would not bound the loop |

Sources read for this design: the PMC full text of Mastroianni et al. (tables of Studies 1 and 2); the scanned
CHI '94 paper (pp. 133–134, Fig. 1 and Fig. 2); the full text of Schegloff and Sacks (pp. 294–304). Levinson and Yuan
et al. were confirmed through secondary citations and the LDC abstract only. They support no default, only the two
arguments above.

### 2.1 The Study 1 tail, computed

- **Script:** `evidence/cc-design/study1_tail.py`. It uses only the standard library and is run with `python3 -I`.
- **Output, verbatim:**

```text
gamma k=1.473 theta=9.483 median=10.97 p95=36.6 p99=53.3
lognormal mu=2.303 sigma=0.818 sd=13.63 p95=38.4 p99=67.0
```

**Why the gamma fit is chosen.** It reproduces both reported moments exactly, and the reported median within 10 %. The
lognormal fit reproduces the median and mean, but misses the SD by 18 %.

**What the fits rest on.** Study 1 reports only the mean, the SD and the median, so either fit is a model of the
tail, not an observation of it. This is stated wherever 53 appears.

---

## 3. Source audit (origin/main @ 7ffe88677)

| Area | File / symbol | Finding |
| --- | --- | --- |
| Conversation Process | `systems/conversation/src/process.rs` `ConversationState { speaker, listener, first_line_at, last_line_at, lines }`, `ends_after = last + gap + 1 s`, `between`, `state_of` | One Process per unordered pair. Its only end is idle. The state has no phase and no cap |
| System | `systems/conversation/src/system.rs` (594 lines, above the ~500 review trigger). `VERSION = 5`. `validate` checks the payload, the people, the place, then `talk_terms` (permits plus range), then `SpatialRequirement::evaluate`. `resolve` calls `keep_or_begin`, then emits `conversation-started` and `spoke`. `wake` ends the Process and emits `conversation-ended`. `offers` uses the same `talk_terms` | Nothing refuses talk for a social reason other than an Interaction List `forbid`. `MALFORMED_PAYLOAD` is the precedent for a pack's own `Rejection::System` code |
| Facts | `event.rs`. `ConversationEnded { speaker, listener, first_line_at, last_line_at, lines }`, schema 1 | It carries no reason for the end |
| Section | `interactions.rs`. Parameters `gap` (300, 1…86 400), `range`, `remembered`, `forget_after_days`. One action, `talk`. Test `the_default_section_is_pinned_to_the_version` pins `VERSION == 5` | The new parameter goes here. `wake` in `sleep` is the precedent for an action deliberately not in a section (a farewell is never forbidden) |
| Spec | `docs/MODULE_SPEC.md` §4.2, "The `conversation` section and the `conversation` Process" (lines ~2268–2293). A save composed with an earlier `SystemVersion` is refused at resume as drift | Updated by CC-a |
| Rule controller | `cognition/rule-controller/src/paced.rs`. `answer` replies with probability `ANSWERS = 75` to an in-window line, gated on `may_talk_to` (`read.rs`: an *available* talk affordance). `greet` is also gated on `may_talk_to`. `DECIDED_BY_NAME` (13 types) is excluded from the `offered.rs` band, which draws a complete affordance 20 % of the time | A refused talk offer stops rule replies and greetings with no rule code change. A complete `end-conversation` offer **would** be drawn by `offered.rs` unless it is added to `DECIDED_BY_NAME` (`ARC-151`) |
| Rule echo (F3) | `cognition/rule-controller/src/act.rs` `reply_to`: `I remember you. You said "{mine}". Earlier, {who} said "{theirs}" to me.`, `quoted` keeps 80 chars | `mine` is the heard line verbatim. Between two `rule` people it nests |
| Motivated | `cognition/motivated/src/options.rs` `choices`: `Greet` only when `may_talk_to`. `model.rs` `reply` replies by a scored yes/no to an in-window line. `choices` also turns **every available complete affordance** into `Choice::Offered(index)`, except a listed set: `boss::is_penalty`, the fetch hands, `SleepUntil`, sit/stand, governance (options.rs ~403–421) | Its greet and reply are gated by the same affordance. A complete `end-conversation` offer **would** become a scored choice unless it is added to that exclusion list. The first draft missed this; corrected in revision 2 (D-CC-7) |
| LM triggers | `cognition/lm-controller/src/mineworld_cognition/controller/triggers.py` `detect`: T1 is every `spoke` with listener == me. `Pending` holds one trigger; a newer line of the same speaker supersedes. `talkable(observation)` reads available `talk` offers | No suppression by conversation state or repetition. `talkable` already excludes refused offers |
| LM lockstep | `controller/lockstep.py` step: absorb → detect → offer → stride → **one consult on the waiting trigger** | Each line from a partner is one consult per stride |
| LM prompt | `controller/prompt.py` `_system`: "When someone has just spoken to you and is listed there, answer them." `_acts`: say, attempt, [sleep], [fill] or nothing | The prompt mandates a reply. There is no end act |
| LM schema | `controller/choice.py`. `SOCIAL_CHOICE_SCHEMA` is a committed golden. `choice_schema(go, amount, sleep)` adds acts only when offered | `end` follows the `sleep` precedent: added only when offered, so the base schema golden stays |
| LM memory | `memory/render/conversation.py` `conversation_ended`: "I talked with Bob, Day 1, 12:30–12:34 (4 exchanges)" | Gains the `how` wording |
| Cassettes | `cognition/lm-controller/tests/cassettes/*.jsonl`: 181 `scripted`, 4 `scripted-remembers`, 3 `test-model` | Every recorded cassette is scripted. Re-recording after the prompt change costs US$0 |
| Backend (F4) | `backend/providers.py`: the `openai` preset uses strict `json_schema` and `max_completion_tokens`. The round-1 request carries `max_output_tokens: 256`. The padded text is whitespace inside the object after a complete value | Strict structured output does not stop JSON-legal whitespace |
| Loop measure | `exp-social-2` branch `research/experiments-2 @ 728dd16e7`, `…/experiments-2/scripts/loop_share.py`: normal form (NFC, casefold, punctuation removed, digits to `#`), window 3, `norm_share` gate with a pre-registered bound of 0.10 | Already pre-registered. Adopted, not reinvented (§7) |
| Kernel / contracts | `contracts/src/action.rs` `Rejection::{Busy, TooFarAway, PermissionDenied, NoSupportedInteraction, TargetUnavailable, Unavailable, PreconditionFailed, System { code, detail }}` | No contract change is needed: `conversation-closed` is a `System` code |

**Spec/code gap, recorded (CLAUDE.md §2.1 rule 4).** `CORE_CONCEPTS.md` §12.2 says a joint Process "discloses its
situation type to its participants". The `conversation` Process discloses nothing. This design does not close that
gap: controllers see the conversation through its facts and offers. It is noted as a follow-up (§10), not silently
left.

---

## 4. Decisions (proposed; each is final only at freeze)

### D-CC-1 · Ownership

`conversation` owns the norm: when a conversation closes, and whether a pair may talk again.
- Controllers only propose `talk` and `end-conversation`.
- No controller ends a conversation Process, and no other pack does (INV-7).
- The LM guard (CC-b) decides only when the LM controller spends a consult. It never changes what the world allows.

### D-CC-2 · The farewell: a new action `end-conversation`

```text
end-conversation { utterance: Option<Utterance> }      actor = who takes leave, target = the other party
```

- **Validate.** It is refused in these cases:
  - malformed payload: `malformed-payload`;
  - no running, unparted conversation between the two: `PreconditionFailed`;
  - out of reach: the same `SpatialRequirement` as `talk` for that pair, from `talk_terms`, giving `TooFarAway`, etc.

  A farewell must be heard. When the partner has walked away, the conversation ends by silence instead.
- **Resolve.** It emits, in order:
  - `spoke` with the utterance, if one is given, exactly as `talk` would (same audience, same history reduction);
  - `conversation-ended { …, how: farewell { by } }`, caused by the action.

  The Process moves to its *parted* phase (D-CC-6).
- **Section.** It is **not** an action of the Interaction List section, following `sleep`'s `wake`: taking leave is
  never forbidden. A rule naming it is refused at load as an undeclared action.
- **Offer.** It is offered against the partner of each running, unparted conversation of the observer. It is
  **complete**, with payload `{ "utterance": null }`, so any controller, an MCP agent or a client can attempt it.
- **One-sided.** The second "bye" of a terminal exchange is carried by the leave-taker's own line, or omitted. After a
  farewell the other party's `talk` is refused `conversation-closed`, like any line in the parted phase.

  Why: modelling the two-part exchange would need a "closing" phase that accepts exactly one more line. That adds
  state for a turn that Whittaker et al. found is absent in 97 % of real workplace closings. Recorded as a deliberate
  simplification.

### D-CC-3 · `conversation-ended` states how it ended

The payload gains `how`, and the schema goes from 1 to 2:

| `how` | When | Caused by |
| --- | --- | --- |
| `silence` | the Process wakes `gap` + 1 s after the last line, as today | the Process |
| `farewell { by }` | `end-conversation` | the action |
| `length` | the Process reaches its `closes_at` (D-CC-4) | the Process |
| `begun-anew` | a line the start rule begins anew while the Process runs (`remember: off`, BD-a2 of AD-a) | the action |

- Decoding a schema-1 payload without `how` yields `silence`, through `#[serde(default)]`. That was the only way a
  v1 conversation could end other than `begun-anew`, which v1 did not distinguish. Readers of old journals (the CLI,
  cognition renderers) therefore never fail.
- Saves are still refused across the version bump (D-CC-8).

### D-CC-4 · The length closing: parameter `longest_minutes`

```yaml
# configure/conversation.yaml of a headless research world (content, not a framework default)
parameters:
  - { longest_minutes: 53, part_after_length: true }   # Study 1 gamma p99 (§2.1); an anti-degeneracy backstop
```

| Parameter | Unit | Default | Bound | Roles |
| --- | --- | --- | --- | --- |
| `longest_minutes` | world minutes from a conversation's first line until the world closes it; `0` = no length closing | **0** (off), recommended option A of Q-CC-2 | 0 … 1 440 | actor, target, place |
| `part_after_length` | whether a length closing parts the pair (D-CC-6); a farewell always parts | **false** | false … true | actor, target, place |

**What the cap is.** An **anti-degeneracy backstop**, not a model of how long people talk. Long conversations are
ordinary, and no research value is a natural upper bound (§2).

**Where it is on.** The framework default is off. So an unconfigured world, including every playable reference world
(social-cafe, market-town, lakeside, bodies-yard), behaves exactly as today. No player is cut off.

**The research worlds.** The headless research worlds of experiments-2 enable it in content, with the source in the
file:
- `longest_minutes: 53`, the gamma p99 of real conversations (§2.1);
- `part_after_length: true`, because their seats are controllers and a loop that restarts at once would make the cap
  pointless.

**Why `part_after_length` exists.** Nobody chose to end a length closing. A world that does enable the cap with players
in it gets a split conversation, not a refusal. That is option B's protection, kept available to world authors.

Both values are looked up once, when the conversation starts.

- **Fixed at the start.** It is looked up once, when the conversation starts, with the starter as actor, the
  listener as target, and the place. `closes_at = first_line_at + 60 × longest_minutes` is stored in the Process
  state, so a restart and a configuration read agree, and a later line elsewhere does not move it.
- **The wake** is `min(last_line_at + gap + 1 s, closes_at)`.
  - At a wake at or after `closes_at`, the pack emits `conversation-ended { how: length }`.
    - With `part_after_length`, it parts the pair (D-CC-6).
    - Without it, it ends the Process. The next line starts a new conversation at once: a fact boundary and no
      refusal.
  - Otherwise the conversation has gone silent: it ends as today, with `how: silence`.
- **Calendar time, not embodied time.** Like `gap`, it is `WorldTime` (`ARC-67` item 1). In a hosted world at 12×,
  53 world minutes are 4.4 wall minutes. That is why the recommended default is off and the playable worlds leave it
  off (Q-CC-2, Q-CC-3).

### D-CC-5 · No line cap, and no per-line speech time

- A line count cannot be grounded. A line is one consult: 30 world seconds headless, `time_scale` seconds hosted,
  whenever a player presses a key. So "N lines" would mean a different real length under every host. That is the
  `ARC-281` argument against disclosing durations for cadence-made acts.
- A per-line speech duration (words ÷ about 196 wpm) would amend `ARC-67` and reopen action-duration's deferred
  Q-AD-3. It would also not bound the loop: a 7-word line takes about 2 s, far below the 30 s stride. Q-CC-1
  recommends keeping it deferred.

### D-CC-6 · Parting: the closed phase, and the refusal `conversation-closed`

After `farewell`, and after `length` where `part_after_length` is set (not after `silence`, which already *is* the
parting, and not after `begun-anew`):
- The Process stays, in phase `Parted { how, since }`, with expected end `since + gap + 1 s`, where `gap` is the one
  the list gives the pair at the Process's place, stored in the state.
- **Talk is refused while parted.** A `talk` from either to the other is refused
  `Rejection::System { code: "conversation-closed", detail: "<A> and <B> parted at <instant>; a new conversation may
  begin after <instant>" }`.
  - The check comes after the Interaction List's `forbid` and before space.
  - The talk offer between them is shown refused for the same reason, through the same function `validate` uses.
    `talk_terms` gains the parted check, so the offer and the dispatch cannot disagree.
- **When the parted wake fires,** the Process ends with **no fact**. The conversation's end was already stated. The
  next line starts a new conversation, because by then neither history holds a line from the other within `gap`. The
  pack's one start rule (`continues_a_conversation`) is untouched.
- **Third parties are unaffected.** Parting is per pair.
- **Realism.** After a terminal exchange the parties have suspended the turn-taking machinery (Schegloff and Sacks).
  Speaking again at once is a marked event: re-opening a closed conversation. The world approximates that by
  requiring the same silence that defines a new conversation.

  A hard refusal is a simplification. Real people can call after somebody who has just said goodbye. The
  alternative, a closing that is only a fact, lets a degenerate pair restart at once (Q-CC-2b).
- **Players are parted too (N2).** The world does not know who drives a person, so a farewell parts a human player or
  an MCP agent exactly as it parts an NPC. When an NPC takes leave of a player, the player's next line to that NPC is
  refused for `gap`.

  That is realistic: the NPC has turned away. The player sees:
  - the talk entry greyed with the reason "conversation closed" (§4, D-CC-11);
  - the NPC's farewell line in their history.

  The refusal's `detail` names the instant they may speak again. No client shows that instant today:
  - the MCP agent's `ReasonLine` carries `reason` and `system_code` only (`clients/agent/src/mineworld_agent/models.py`);
  - the 2D and 3D clients show the code's wording only.

  So a player learns *that* the conversation is closed, not *until when*. Carrying the instant to players and agents
  is a presentation and agent-view follow-up (§10), not a world change.

### D-CC-7 · Baseline controllers

- **`rule`.** `end-conversation` joins `DECIDED_BY_NAME` (`ARC-151`), so `offered.rs` never draws a farewell by
  chance. `rule` gains no farewell policy.

  Its replies and greetings already stop while parted, because `may_talk_to` reads the refused offer.
- **The invariant rests on measurement, not on an estimate (B3).** The first draft's "0.75^89 ≈ 10^-11" was wrong.
  A conversation lasts while *some* line between the pair falls within `gap`, and lines also come from `greet` and the
  offered band. §6.1 measures it instead, in every existing record:
  - **Golden worlds:** the cap is off by default (D-CC-4), so a rule or motivated decision cannot change in them.
    Only the farewell offer is new there, and `DECIDED_BY_NAME` keeps it out of `rule`'s draws.
  - **The 300-day golden runs** (§6.1, four worlds, 218 448 conversations): the longest conversation of any pair is
    **0.2 minutes and 2 lines**.
  - **experiments-1** (903 sessions, rule and motivated, market-town, lakeside, social-cafe, 3–30 days): the longest
    conversation is **1.4 minutes and 2 lines**, and none reaches 10 minutes.
  - **Conclusion.** With a 53-minute backstop in the research worlds, rule and motivated decisions are unchanged
    with measured margin. If a future world's rule pair reaches the cap, that is a measured, reported movement
    (C1-V4), not a broken invariant.
- **`motivated`.** One line in `options.rs` `choices`: `end-conversation` joins the exclusions from `Choice::Offered`,
  beside `SleepUntil` and sit/stand, so nobody takes leave by chance.

  Its greet and reply are gated on `may_talk_to`, so parting stops them with no further change. Like `rule`, it gains
  no farewell policy. A baseline farewell policy is a later, separate decision, deliberately not made here, so the
  baselines stay comparable with experiments-1.
- **LM.** CC-b.

### D-CC-8 · Version, saves and replay

- `ConversationSystem::VERSION` goes from 5 to 6. The declaration gains `end-conversation`, the section gains
  `longest_minutes`, `conversation-ended` changes shape, and the Process state changes shape.
- **Saves:**
  - a save composed with v5 is refused at resume as drift, the established rule (MODULE_SPEC §4.2, §9);
  - round-1 saves cannot be resumed under v6. They are evidence, never resumed: the experiments re-run after the fix
    anyway.
- **Replay:**
  - a v6 world replays deterministically from its own log;
  - the CLI and cognition readers decode v1 `conversation-ended` (default `silence`, D-CC-3), so `history`,
    `perceived` and memory rendering of old journals keep working.
- **Composition lines.** The CLI tests that print composition versions move (`tools/cli/tests/inspect.rs`,
  `social_composition.rs`).

### D-CC-9 · The LM guard (CC-b)

Each item is a controller decision about spending a consult or presenting a choice. None changes what the world
allows.

1. **G1 · the `end` act.**
   - When the observation offers `end-conversation` to a person, the schema gains the act `end` (with `to` and
     `words`, words optional). The system prompt gains one line saying so.
   - `end` is submitted as `end-conversation` with the offer's target.
   - Not offered: the schema is the existing golden, byte for byte (the `sleep` precedent).
2. **G2 · the prompt no longer orders a reply.** "When someone has just spoken to you and is listed there, answer
   them." becomes: "When someone has just spoken to you, you may answer them, end the conversation with \"end\", or
   do nothing. Conversations end; you need not reply to every line."
   - The existing memory-taking-up rules stay.
   - The wording is a prompt rule, not a persona injection: it states the options the world offers.
3. **G3 · the conversation's extent, in my own knowledge.** `WHAT JUST HAPPENED` gains one line when the trigger's
   speaker and I are in a conversation, for example "(Bob and I have been talking since 10:05: 24 lines.)".
   - It is computed from facts the seat has perceived (`conversation-started` and `spoke`, from its memory store).
   - It is not disclosed by the world (§3, spec gap). A person knows how long they have been talking.
4. **G4 · no consult on a line I cannot answer.** A `spoken_to` trigger is not offered when the newest observation
   shows the talk offer to its speaker refused with code `conversation-closed`.
   - The line is still absorbed into memory.
   - Out of reach alone does not suppress: I may decide to walk over.
5. **G5 · the repeat guard.** A `spoken_to` trigger is not offered when both hold:
   - (a) its line, in the **guard's** normal form, equals one of the same speaker's last **3** lines to me (the
     pre-registered window). The guard's form is `loop_share.py`'s with one deliberate difference: it **keeps
     digits**, so "I'll pay 5" and "I'll pay 7" differ (M1). Prices, counteroffers, times and vote counts are content,
     and a consult guard must never drop content. The measure may fold digits, because there a false positive costs
     only a little bias;
   - (b) the current conversation with that speaker already holds at least **4** lines, the minimal closing section
     (§2).

   Consequences:
   - The pair then falls silent, and the world closes the conversation by `silence` after `gap`.
   - Both conditions are computed from the seat's memory store, never from process memory. A resumed lockstep seat
     therefore decides identically (`ARC-383`).
   - The normal form is ported into the controller. A shared vector file pins agreement with `loop_share.py` on
     every vector without digits, and pins the one difference on vectors with digits.
6. **Logging.** Each suppressed trigger is counted in the decision log, per seat and by reason (`closed`, `repeat`,
   `budget`), next to `superseded_triggers`.
   - The per-seat counts let every experiment report them **by arm** (M2). In T3, G5 could suppress an advocate's
     repeated persuasion in one arm only, which would be an intervention on the outcome's causal path.
   - Each pre-registration's degeneracy block therefore pre-registers `suppressed_repeat`, `suppressed_closed` and
     `suppressed_budget` per arm, with its own threshold for flagging a material difference between arms. The
     threshold is set in the prereg, not here. The coordinator informs the experiments lane.

### D-CC-10 · Pre-registered fallback for wording-varied loops: a per-conversation consult budget (CC-b)

**The risk (B1).** A loop that varies its wording ("Thanks, Alice. I will." / "Thank you, Alice, I will!") escapes G5,
and once G2 frees the prompt the model may do exactly that. Then only the length backstop would bound it.

**The fallback chosen now:**
- An LM seat is consulted on `spoken_to` lines of one conversation only during that conversation's first
  `consult_minutes` world minutes. Later lines in it are absorbed into memory, not consulted, and counted
  `suppressed_budget`.
- The partner then gets no reply, so the world closes the conversation by `silence` after `gap`. A later conversation
  starts with a fresh budget.

**The value.** `consult_minutes = 11`, the **median** real conversation length: Study 1's gamma median 10.97,
reported 10.00 (§2.1). By construction, half of real conversations with intimates are shorter.

A stricter "new content word" rule was considered and declined: it needs an English stop-word list, so it is
language-bound and hand-made.

**Shipped state and activation:**
- **Shipped off.** It is in CC-b, configured `[controller] consult_minutes = 0`, with tests (B2).
- **Activation, pre-registered.** If Gate 1 (§7.1) fails a cost criterion or a lines-or-minutes upper bound while
  `norm_share` ≤ 0.10, the loop is wording-varied. The budget is then set to 11 in every experiments-2 LM
  configuration, and Gate 1 is re-run once.
- **No new design round** is needed: the activation and the value are frozen here. If the re-run fails too, the
  effort returns to the operator with the evidence.

### D-CC-11 · How clients and agents present the farewell and the refusal (two-gate check)

Audited on `origin/main @ 7ffe88677`. "No client change" holds, and each point below is pinned by a CC-a test.

| Client | `end-conversation` (a complete affordance) | `conversation-closed` |
| --- | --- | --- |
| 2D (`clients/2d/scripts/menu.gd`) | Listed in the person's interaction menu as a **complete** entry: enabled, and when chosen it is sent exactly as offered (`intents.submit_offered`). The label is the action type's text key. A missing key falls back to the readable code "end conversation" (`clients/shared/settings/text.gd` `text` → `readable`) | The talk entry stays listed, greyed but choosable, with "the server's reason", worded by `Words.reason`. An unknown code reads as "conversation closed" (the same fallback) |
| 3D (`clients/3d-spike/scripts/slice/offer_menu.gd`) | The same entry model (13b's, field for field): complete, sent as offered | The same: unavailable, greyed, with the reason |
| MCP agent (`clients/agent`) | Appears among the offers. `attempt` submits a complete offer as given (`player.py` `attempt`) | The offer's `ReasonLine { reason: "system", system_code: "conversation-closed" }` (`view.py` `_reason`) |

- **Neither gate needs a client change.** Both clients and the agent present the capability from affordances alone,
  and no client evaluates a rule.
- **Optional presentation data:** English and Chinese catalog strings for `action.end-conversation` and
  `reason.conversation-closed`, in place of the readable fallback. These are presentation strings, not logic, and are
  listed as an optional follow-up (§10).
- **CC-a pins it.** A test asserts that the observation's affordance for `end-conversation` is complete, and that a
  parted pair's `talk` affordance is unavailable with `System { code: "conversation-closed" }`. Those are the two
  fields both menus read.

---

## 5. Facts and refusals (the observable contract)

| Situation | World answer | Facts |
| --- | --- | --- |
| A line after a silence longer than `gap` | accepted | `conversation-started`, `spoke` |
| A reply within `gap`, before `closes_at` | accepted | `spoke` |
| `end-conversation` in a running conversation, in reach | accepted | `spoke` (if words), then `conversation-ended { how: farewell { by } }` |
| `end-conversation` with no running conversation, or while parted | `PreconditionFailed` | none |
| The Process reaches `closes_at` (only where a world sets `longest_minutes` > 0) | n/a (a wake, which the kernel runs before any request at that instant) | `conversation-ended { how: length }`; parted only with `part_after_length` |
| Silence past `gap` while talking | n/a (a wake) | `conversation-ended { how: silence }` |
| `talk` between a parted pair | `System { code: conversation-closed, detail }`; the offer is shown refused with the same code | none |
| The parted phase's wake | n/a | none: the Process ends silently |
| `talk` after the parted wake | accepted | `conversation-started`, `spoke` (a new conversation) |
| `remember: off` begins anew | accepted | `conversation-ended { how: begun-anew }`, `conversation-started`, `spoke` |

---

## 6. Effect on goldens, baselines and research evidence

| Artefact | CC-a | CC-b |
| --- | --- | --- |
| `scripts/baselines.txt`, every world composing `conversation` (bodies-yard, lakeside, market-town, social-cafe) | moves: the genesis composition (v6) and every `conversation-ended` payload (`how: silence`). The cap is off in these worlds, and `rule` never draws the new farewell offer (`DECIDED_BY_NAME`), so no decision can move. Summaries are therefore identical apart from fingerprints. One re-record with a `reason CC-a` line per world, from one long record (`R-LOAD-1`: one heavy job) | none |
| CLI summary goldens (`decisions` 30-day, lakeside doorways-only, posture_life, pre-n2) | `conversation-ended` payload lines and fingerprints only. Consult, request and activity lines are identical (C1-V4 asserts it) | none |
| `tools/cli/tests/inspect.rs`, `social_composition.rs` | conversation v5 → v6 | none |
| LM prompt goldens and scripted cassettes | none | re-recorded (scripted, US$0): the prompt line (G2) and, where offered, the schema with `end` |
| `SOCIAL_CHOICE_SCHEMA` golden | none | unchanged (G1 adds `end` only when offered) |
| experiments-1 rule and motivated results | unaffected. Measured (§6.1): the longest conversation in 903 sessions is 1.4 min, so a 53-minute backstop, had it been on, would not have closed one | none |
| experiments-2 LM sessions (round 1) | invalid as outcome data: they ran without the norm. They remain exploratory evidence, as the round-1 note already says | invalid; re-estimate cost after CC-b (Q-CC-9) |

### 6.1 Measured: how long rule and motivated conversations run today (B3)

**Method.** Conversations are rebuilt from `spoke` facts with the pack's own rule: one unordered pair, a new
conversation after more than 300 s of silence. The script is
`evidence/cc-design/conversations_max.awk`.

For each session it prints:
- the conversations;
- the longest, in minutes and in lines;
- how many reach 10, 30 and 45 minutes.

**experiments-1.** Every `facts.tsv.gz` under `/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1/runs/`:
903 sessions, 3–30 days, rule and motivated, market-town, lakeside and social-cafe, including the population-×8
and talk-ban arms. Per arm: `evidence/cc-design/experiments1-by-arm.tsv`.

| Summary over all 903 sessions | Value |
| --- | --- |
| Longest conversation | **1.4 min** (pop-mt-nb-x8, market-town at 8× population); every other arm ≤ 0.7 min |
| Most lines in one conversation | **2** |
| Conversations reaching 10 / 30 / 45 minutes | **0 / 0 / 0** |

**The 300-day golden worlds.** `mineworld run worlds/<w> --headless --seed 7 --days 300 --save`, the long profile's
saved run, at the CI pace. Built from `impl-home-a` at `6993bf818`; the `conversation` and controller code is identical
to `origin/main`.

The facts are read from each save with the same script. The output is under
`/Users/yuema137/mineworld-worktrees/_evidence/cc-design/runs/`.

The facts are read with `evidence/cc-design/ended_max.sh`: the union of every seat's `mineworld perceived --json`,
deduplicated by fact id, from the pack's own `conversation-ended` facts. Each world's count of ended conversations
equals its run summary's `facts conversation-ended` line, so no conversation is missed.

| World (300 days, seed 7, pace 900 s) | Conversations | Longest | Most lines | ≥ 10 / 30 / 53 min | Wall |
| --- | --- | --- | --- | --- | --- |
| market-town | 23 921 | **0.2 min** | 2 | 0 / 0 / 0 | 170 s |
| social-cafe | 54 983 | **0.2 min** | 2 | 0 / 0 / 0 | 115 s |
| bodies-yard | 89 130 | **0.2 min** | 2 | 0 / 0 / 0 | 66 s |
| lakeside (`--packs entities --packs presentation/mineworld-default`) | 50 414 | **0.1 min** | 2 | 0 / 0 / 0 | 69 s |

Run note: market-town, social-cafe and bodies-yard ran without `--packs`, as none `requires:` a pack. Lakeside requires
`mineworld-default-2d`, so it was re-run with the long profile's pack roots.

**Conclusion.** Across 218 448 conversations in 1 200 world-days, and 903 experiments-1 sessions, the longest rule or
motivated conversation is 1.4 min. Nothing comes within a factor of 38 of the 53-minute backstop.

**The structural reason, and its limit.** Every measured run, the 300-day ones, experiments-1 and round 1 alike, uses
`run`'s pace of **900 s**. A rule or motivated seat is consulted once per 900 s, but a conversation continues only
while lines are at most 300 s apart. So a conversation between two scripted seats is an opener plus at most a reply
in the same window. It cannot be renewed the way the reviewer's renewal model supposes.

The limit: this measurement says nothing about a rule seat consulted at a finer cadence. Such seats exist:
- hosted `--agent` seats, every `time_scale` world seconds;
- a future `run --pace` below 300 s.

There, rule conversations can be longer. They are unaffected anyway in every reference world, where the cap is off by
default. A research world that both lowers the pace below `gap` and enables the cap must re-measure with this script
before it relies on the invariant. That is recorded as a condition in §12.

**Reading.** Rule and motivated conversations are greetings and one reply: at most 2 lines and a minute or so. They
are 38 or more times shorter than the 53-minute backstop. The invariant "rule and motivated decisions unchanged" is
kept on that measured margin, not on an estimate. C1-V4 re-asserts it on the re-recorded goldens.

---

## 7. Loop-share measure for experiments

- **Adopted:** `loop_share.py` from `research/experiments-2 @ 728dd16e7`, pre-registered after the red-team review
  of 2026-12-09.
  - `norm_share` (normal form, window 3) is the gate, with bound 0.10.
  - Reported beside it: `exact_share`, `distinct_ratio`, `top_pair_share`, `longest_run`.
- **This effort adds two companion measures,** read from `conversation-ended` facts, as a new section of the same
  script on the experiments branch, owned there:
  - **conversation length distribution:** median, p90 and maximum lines and minutes;
  - **closing mix:** the shares of `silence`, `farewell`, `length` and `begun-anew`.

  A session whose `length` share is large has people the world had to stop. That is reported, like loop share.
- Round 1, measured with this design's exact window-1 variant, has a loop share of 0.719. `loop_share.py`'s window-3
  `norm_share` will be at least as high.
The analysis script lives on the experiments branch and is not a framework module, so CC-a and CC-b do not import
it. CC-b ports only the normal form, pinned by shared vectors (D-CC-9 G5).

### 7.1 Gate 1 criteria, independent of the guard (B1, M3)

**Why the old gate was weak.** G5 and `norm_share` share one normal form and one window. A gate on `norm_share`
alone would pass largely by construction, and wording-varied loops would escape both.

**What changes.** Gate 1 is judged on criteria that do not use that normal form. `norm_share` stays, but only as a
reported degeneracy row.

**Scenario.** The round-1 world and seats, so the result compares directly with the evidence:
- `mt-jobs-resp`, seed 201;
- 6 luna seats (Alice, Bob, Carol, Erin, Felix, Ivan), lockstep, the round-1 `luna.toml`;
- **1 world day** (round 1 ran 2);
- the research world's content `longest_minutes: 53, part_after_length: true`.

**Cost envelope.** At round 1's degenerate rate (US$0.081 per seat-day) the run costs at most about US$0.49. At the
plan's estimate it costs about US$0.07.

| # | Criterion (all must hold) | Bound | Source of the bound |
| --- | --- | --- | --- |
| C-1 | **US$ per LM seat-day** | ≤ US$0.012 | The experiments plan's own estimate (plan §7: US$0.42 for 12 seats × 3 days) and its stop rule: "a cost above the estimate returns to the operator" |
| C-2 | **Calls per LM seat-day** | ≤ 26 | The same estimate in calls, at round 1's measured US$0.000456 per call (US$0.9724 / 2 131) |
| C-3 | **Median lines per conversation** (all conversations an LM seat is in) | ≥ 2 | Lower bound (M3): a conversation is at least one adjacency pair. A greeting is normally returned (Schegloff & Sacks 1973). Round 1's healthy bulk had median 2. Below 2, the model is ending at the opener: `end` overuse, which would shrink diffusion and persuasion |
| C-4 | **Median minutes per conversation** | ≤ 11 | Upper bound: Study 1's median real conversation (gamma 10.97; reported 10.00), with intimates. Workplace talk is shorter still (Whittaker: mean 1.89 min) |
| C-5 | **p90 ≤ real p95:** the p90 of minutes per conversation must not exceed the real distribution's 95th percentile | ≤ 36.6 | Study 1's gamma p95 (§2.1). Deliberately lenient: it compares our p90 with the real p95, not the real p90. It catches only a distribution too heavy to be talk, never ordinary long talk |
| C-6 | **Closing mix:** `length` closings | ≤ 5 % of conversations | Report threshold. A world that has to stop more than 1 in 20 conversations is stopping loops, not people |
| C-7 | **Consults per conversation** (LM seat, `spoken_to` triggers that reached the model) | reported, with median and max | No bound of its own; C-1 and C-2 bound it. It is the signal that decides D-CC-10's activation |

**Reported beside them, not gating:**
- `norm_share` (it must still be ≤ 0.10, as the pre-registered degeneracy gate of every LM session);
- `exact_share` and `distinct_ratio`;
- the suppression counts by reason (`closed`, `repeat`, `budget`).

**Classification:**
- **PASS:** C-1 to C-6 hold.
- **FAIL by over-talk:** C-1, C-2, C-4, C-5 or C-6 fail while `norm_share` ≤ 0.10. The loop is wording-varied, so
  D-CC-10 activates (budget 11 min) and the gate is re-run once.
- **FAIL by under-talk:** C-3 fails. The `end` act is overused. This goes back to the operator with the transcripts.
  The remedy is a prompt-wording decision, not a number.
- **INCONCLUSIVE:** the run did not complete, or fewer than 20 conversations involve an LM seat.

**Spend.** At most two runs, each ≤ US$0.50, so ≤ US$1.00 in all, from the exploratory allowance (Q-CC-9).

---

## 8. F3 and F4

### 8.1 F3: the rule echo nests (recommended as CC-c, a separate small PR)

- **Not this effort's defect.** It is `rule`'s wording, and the world norm does not touch it: nesting appears within
  2–3 lines, long before any closing.
- **Fix, in `act.rs` `reply_to`.** When the heard line is itself one of `rule`'s echoes (it begins with the echo
  prefix), quote the innermost quoted words instead of the whole line. So "I remember you. You said "I remember you.
  You said "Bu…"…"" quotes "Bu…".
- **AC-15's second clause** (what someone else said) is unchanged.
- **Moves:** every rule golden with echo-of-echo lines.
- **Order.** Kept separate so that CC-a's golden re-record shows only the norm's effect. It may run in parallel with
  CC-b and merge after CC-a. Q-CC-7.

### 8.2 F4: whitespace padding to `finish: length` (recommended: a separate issue, out of this effort)

- **Cost.** 19 of 2 131 calls. At about 190 padded tokens each, about 3.6 k output tokens: under 1 % of output and
  about 0.2 % of spend.
- **Cause.** Strict `json_schema` permits JSON-legal whitespace between tokens, and the model degenerates into it.
  Parsing succeeded.
- **Mitigation candidates,** for that issue:
  - size `max_output_tokens` to the schema's need, measured from the cassette's longest complete answer, instead of
    256;
  - treat `finish: length` with a parseable prefix as a counted `padded` outcome in the decision log, so it is
    visible.
- **No coupling** to the conversation norm. Q-CC-8.

---

## 9. PR split and commit plans

**Two PRs** (Q-CC-10):
- **CC-a (world norm)** stands alone and merges first.
- **CC-b (LM guard)** depends on CC-a's `end-conversation` offer and `conversation-closed` code for G1 and G4. It may
  be developed in parallel against CC-a's frozen contract, but merges after it.

Each commit tracks implementation, deterministic validation and LLM review separately.

### 9.1 CC-a — the conversation closing norm (`systems/conversation`)

**Affected paths:**
- `systems/conversation/**`: a new `src/closing.rs` (D-CC-3, D-CC-4, D-CC-6 rules), `process.rs`, `system.rs`,
  `event.rs`, `action.rs`, `interactions.rs`, `README.md`, and tests;
- `cognition/rule-controller/src/paced.rs` (`DECIDED_BY_NAME` only) and `cognition/motivated/src/options.rs` (the
  `Choice::Offered` exclusion only);
- `cognition/lm-controller/src/mineworld_cognition/memory/render/conversation.py` and its tests (the `how` wording;
  the AD-a precedent of a renderer for the pack's own fact);
- `docs/MODULE_SPEC.md` §4.2;
- `docs/decisions/ARC-384` (a new record: closings and parting; the number is checked by `check_decision_ids.py` at
  implementation);
- `docs/reference/**` (generated);
- `scripts/baselines.txt`;
- `tools/cli/tests/**`: version strings, re-recorded fixtures, and the new S-1 smoke test;
- `clients/shared/settings/**` catalog strings, only if S-1 finds no readable fallback (bounded discovery).

**Non-goals:**
- no kernel, contract, server-protocol, client or `ARC-67` change;
- no per-line duration;
- no LM controller behaviour change other than the memory renderer;
- no rule or motivated policy change other than the two exclusion lines;
- no disclosure of the conversation situation;
- no `longest_minutes` set in any reference world (the research worlds' content is the experiments lane's).

**Size (N4), existing debt plus planned growth, recorded.** `system.rs` is 594 lines at the base, already past the
~500 review trigger. That is debt from AD-a, not introduced here.
- **The plan.** The closing rules go into a new `closing.rs`: the wake decision, the parted check, `closes_at`, and
  `keep_or_begin` and `ended` moved out of `system.rs`. `system.rs` gains only the new action's `validate`, `resolve`
  and `offers` arms.
- **Budget:** `system.rs` ≤ 650 lines after C1, and `closing.rs` ≤ 300.
- **Exceeding it** is a review finding fixed before readiness, not waived. The C1 review records the before and after
  line counts.

#### C1 · `feat(conversation): conversations close by farewell, by length or by silence, and a parted pair waits`

1. **Goal.** D-CC-2, D-CC-3, D-CC-4 and D-CC-6 in the pack. It is one commit because the phase, the cap and the
   farewell share one state shape and one version bump.
2. **Scope.**
   - `EndConversation` action (`action.rs`);
   - `ConversationEnded.how: Closing` (schema 2, serde default);
   - `ConversationState` gains `closes_at: Option<WorldTime>`, `gap_s: u32` and `phase: Talking | Parted { how,
     since }`;
   - `closing.rs` holds `wake_at(state)`, `parted(world, a, b)` and the wake decision;
   - `talk_terms` gains the parted refusal;
   - `validate`, `resolve` and `offers` gain `end-conversation`;
   - `interactions.rs` gains `longest_minutes` (default 0) and `part_after_length` (default false);
   - `VERSION` 6, and the pinned test is updated;
   - `paced.rs` `DECIDED_BY_NAME` gains `end-conversation`, and the motivated `choices` exclusion gains it.

   Unchanged: the start rule, `spoke`, audiences, `remember`, `forget_after_days`, range.
3. **Implementation.**
   - [x] `Closing` enum and schema 2 with a v1 decode test vector. (`event.rs`; §13 L-1)
   - [x] State, phase and `closes_at` set at the start from `longest_minutes` (0 means none). (`process.rs`,
     `closing.rs` `keep_or_begin`; §13 D-1, D-2)
   - [x] Wake: length, then silence, then the silent end of the parted phase. (`closing.rs` `wake`, `wake_at`)
   - [x] `end-conversation` validate, resolve and offer. (`action.rs` `EndConversation`; `system.rs`;
     `closing.rs` `take_leave`, `talking`)
   - [x] The parted refusal in `talk_terms`, so validate and offers agree. (`closing.rs` `parted`)
   - [x] `DECIDED_BY_NAME` and the motivated exclusion.
   - [x] `VERSION` 6.
4. **Validation** (new `tests/conversation_closings.rs`, real SQLite save through `PersistentWorld`, the path a
   headless run or a server takes):
   - [x] V1, farewell: A→B, B→A, A ends "Bye, Bob". The facts are `spoke`, then `conversation-ended { how: farewell
     { by: A }, lines: 3 }`. B→A is refused `conversation-closed`, and B's offer is refused with the same code. At
     `since + gap + 1` B→A is accepted with a new `conversation-started`.
   - [x] V2, the **polite-loop controller.** A test controller makes A and B alternate two fixed lines every 30 world
     seconds, for 3 world hours, through dispatch, in a world configured
     `{ longest_minutes: 53, part_after_length: true }`.
     - The world closes at exactly `first + 53 min` with `how: length`.
     - It refuses for `gap`, then a new conversation starts and closes again at 53 min.
     - Over 3 h, the number of conversations, lines and refusals each equal the closed-form count.
   - [x] V2b, the same loop with `part_after_length: false`. Each length closing is followed at the next line by a
     new `conversation-started`, with no refusal at all: the player-safe split.
   - [x] V2c, the same loop **unconfigured** (the framework default `longest_minutes: 0`). No `length` closing and no
     refusal in 3 h: the one conversation runs on, as today.
   - [x] V7, **wake against a line at `closes_at` (N3).** A line requested at exactly `closes_at`:
     - the facts show `conversation-ended { how: length }` before the request's answer;
     - with parting, the request is refused `conversation-closed`;
     - without parting, it starts a new conversation.
     A line at `closes_at − 1 s` is accepted into the old conversation.
   - [x] V8, **client-facing affordances (D-CC-11).** During a conversation the observer's observation carries
     `end-conversation` as a complete, available affordance against the partner. While parted, the `talk` affordance
     is unavailable with `System { code: "conversation-closed" }`. These are the fields the 2D and 3D menus and the
     MCP view read.
   - [x] S-1, **client smoke check: what a player sees (re-review N2).** It uses the 2D client's scripted drive
     (`clients/2d/scripts/harness/interact.gd`, `--drive=steps`), from a Rust test beside
     `tools/cli/tests/client_2d_interact.rs`, in the same CI job as that test (Godot available).

     The test:
     1. opens the partner's menu during a conversation;
     2. asserts that the `MENU` line's entry for action type `end-conversation` is enabled, and that its label is
        readable text, "end conversation" or a catalog wording, never the raw id `end-conversation`;
     3. chooses it;
     4. reopens the menu, and asserts that the talk entry's label carries the readable reason "conversation closed".

     If the 2D client labels actions from a per-type table with no readable fallback, CC-a adds the
     `end-conversation` label and the `conversation-closed` reason to the catalog (English, plus the zh-CN mirror).
     That is presentation data, not logic, and is recorded as a bounded discovery.

     The 3D client shares 13b's entry model and the same `text.gd` fallback. Its parity with 2D is held by the
     existing `MENU` comparison, so one client smoke check suffices.
   - [x] V3, restart: save, drop and resume (a) mid-talk before `closes_at`, (b) inside the parted phase. The resumed
     world refuses and closes at the same instants with the same facts as an uninterrupted run.
   - [x] V4, baselines: compare 30-day and 300-day CLI summaries before and after. Rule and motivated consult,
     request and activity lines are identical: the cap is off in the reference worlds, and both controllers exclude
     the farewell offer. Re-run `conversations_max.awk` on the new 300-day saves, and confirm that the longest
     conversation equals §6.1's. **Done (§13.5):** 30-day (C4) and 300-day summaries of all four worlds differ from
     the base build's only in the history fingerprint line. The re-measure on saves is replaced by that stronger
     evidence: every per-day fact count and every `facts <type>` line (`conversation-started`, `conversation-ended`,
     `spoke`) is identical, so the conversations are the same as at base.
   - [x] V5, negative cases:
     - end with no conversation → `PreconditionFailed`;
     - end from out of reach → `TooFarAway`;
     - end while parted → `PreconditionFailed`;
     - a section with `longest_minutes: 1441` is refused at load;
     - a rule naming `end-conversation` is refused at load;
     - `longest_minutes: 0` never closes by length (3 h loop).
   - [x] V6, existing tests: `tests/conversation_process.rs` (silence, each pair, restart, begun-anew, now with
     `how`), `conversation_and_presence.rs`, `forgetting.rs`.
5. **Acceptance.** V1–V8 and S-1 pass. Offer and dispatch agree on every parted case (an assertion per case, as the range
   test does). No kernel or contract file is changed.
6. **Failure and edge cases.**
   - A line at exactly `closes_at`: the kernel runs the due wake first, so the line is refused when parted, and starts
     a new conversation when not. Pinned by V7.
   - `gap` configured differently at another place: the parted length uses the gap stored at closing.
   - The partner leaves the place during parted: still parted. Parting is about the pair, not the room.
   - `remember: off` in a parted pair: talk is refused before the start rule is asked.
   - A v1 journal: decodes as `silence`.
7. **Commands.**
   - `cargo test -p mineworld-conversation`
   - `cargo test -p mineworld-rule-controller`
   - `cargo test -p mineworld-motivated`
   - `cargo clippy -p mineworld-conversation -p mineworld-rule-controller -p mineworld-motivated -- -D warnings`
   - `cargo fmt --check`

   Record counts and wall time.
8. **Boundary.** The pack, its tests, and the two exclusion lines only. No goldens.
   - Review: every consumer of `ConversationEnded` decodes `how`, or ignores it safely. The audited consumers are
     `tools/cli/tests/decisions.rs` and the cognition renderer (`memory/render/{__init__,conversation}.py`); no other
     System Pack reads the fact; `offers` and `validate` share `talk_terms`; the wake ordering; size of `system.rs`.

#### C2 · `feat(cognition): remember how a conversation ended`

- **Implementation.**
  - [x] `conversation_ended` wording: "Bob and I said goodbye" (farewell, by either), "we talked until we had to
    stop" (length), or the existing extent line (silence). Implemented as a suffix to the extent line, so the
    labelled span and count stay (AP4-4 (d)): `…, Day 1, 12:00–12:05 (4 exchanges); Bob and I said goodbye`;
    between others, `; Bob and Carol said goodbye` and `; they talked until they had to stop`. `begun-anew`, like
    `silence`, adds nothing. `Ended.how` defaults to `silence`, so a schema-1 payload reads as before.
    **Changed 2026-12-28 (#1005, `ARC-402`):** a farewell names the one who took leave, `; I took leave`, `; Bob took
    leave`, between others too, and says nothing of words, for one may leave without any; the two wordings above held until then.
  - [x] Importance unchanged (`ENDED_WITH_ME` 300, `ENDED_WITHOUT_ME` 100).
- **Validation.**
  - [x] `pytest cognition/lm-controller/tests/test_memory_render.py` with fixtures for each `how` and for v1 without
    `how`: PASS, 18 tests (with `test_memory_summarizers.py`, 26), including the new
    `test_how_a_conversation_ended_is_remembered_as_the_fact_states_it`; the existing v1 test is unchanged.
  - [x] ruff check, ruff format --check: PASS; pyright (strict, whole workspace): 0 errors.
- **Review.** The wording states only what the fact says. No inference. Done: the suffix reads only `how`; "by
  either" is not distinguished, as designed; no entity id or unlabelled number enters the line (asserted).

#### C3 · `docs(spec): conversation closings in MODULE_SPEC 4.2, the pack README and ARC-384`

- **Implementation.**
  - [x] MODULE_SPEC §4.2: the section's new parameter, the action, `how`, parting, v6. (A new paragraph,
    "Conversation closings and parting", after the AD-a paragraph.)
  - [x] README: the parameter table rows (two), a closings paragraph with a `how` table, and the facts header.
  - [x] ARC-390, with §2's sources. The number was free (`check_decision_ids.py`); the index regenerated.
  - [x] The generated reference (`mineworld reference --out docs/reference`): `interaction-list.md` and
    `schema/configure-conversation.schema.json` gain the two parameters.
- **Validation.**
  - [x] `check_doc_headings.py` (274 sections, none duplicated), `check_decision_ids.py` (286 ids, index current).
  - [x] Reference regeneration is clean: `mineworld reference --check docs/reference` matches the build.
- **Review.** Terminology is fixed. Every default cites its source. ARC-67 is stated as unchanged. Done: the
  defaults (0, false) cite Q-CC-2 option A and the 53-minute content value cites Study 1's gamma p99, stated as a
  model of the tail; ARC-390 and MODULE_SPEC both say `longest_minutes` is world time like `gap` and that ARC-67 is
  unchanged; no synonym for a defined term is introduced (`Process`, `World`, `System Pack` used as defined).

#### C4 · `test(goldens): conversation v6 in composition lines and summaries`

- **Implementation.**
  - [x] `inspect.rs` and `social_composition.rs` version strings (three lines, conversation v5 → v6).
  - [x] Re-record the CLI fixtures with a SOURCE note: `decisions/social-cafe-seed-7-30-days.txt` (from this build's
    `run`; note in `decisions.rs`), `lakeside/doorways-only-30d-seed7.txt` (from the test's own output; a dated
    `# reason` line), `posture_life/*-seed-7-3-days.txt` (the test's writer, `MINEWORLD_WRITE_NO_POSTURE=1`; a
    `SOURCE.md` entry). `pre-n2-market-town/run-seed-7-days-2.txt` holds no `history` line and did not move
    (`sleep_until` PASS unchanged).
- **Validation.**
  - [x] The affected CLI test binaries pass: `decisions` 7, `lakeside_bodies` 4, `posture_life` 7 (+1 ignored, the
    30-day set), `sleep_until` 2, `inspect` 4, `social_composition` 5 — PASS locally.
  - [x] The diff shows only `conversation-ended` payloads, versions and fingerprints: **only the `history`
    fingerprint line moved in all five summaries** (Social Café 30 d `04f68bfe…` → `bef8d7c2…`, 125 169 facts both;
    Lakeside doorways-only 30 d `61baa27e…` → `664481f2…`, 78 760 facts both; the three posture-less 3-day
    summaries likewise). Every day, facts, consult, request and activity line is identical: V4's 30-day half holds.

#### C5 · `test(goldens): baselines for conversation closings`

- **Implementation.**
  - [x] `scripts/baselines.txt`: every key of the four worlds, from one local long record, with one `reason CC-a`
    line each. Record `/Users/yuema137/mineworld-worktrees/_evidence/cc-a/long-390b9323.txt` (profile long,
    Darwin/arm64, `target/debug/mineworld` — the workspace dev profile is optimized — at `390b9323`, 2 370 s).
    Every summary keeps its line count; `journal-300s` did not move; the other five keys moved in each world.
- **Validation.**
  - [x] `ci_parity.py baseline check` passes (4 worlds × 6 keys; run with `uv run --locked python`, because the
    system `python3` lacks `tomllib`).
  - [x] One heavy job (`R-LOAD-1`) for the long record, in the heavy-job slot; the base comparison record (§13.5)
    was a second, sequential slot job.

**CC-a integration checkpoint.**
- In a world that enables the backstop, the polite-loop controller (V2) is closed by the world at 53 minutes and
  parted, on the real persistence path, identically across a restart (V3).
- An unconfigured world is unchanged in decisions (V2c, V4).
- The clients' two fields are pinned (V8).

**Planted mutations** (each must turn a named test red):
- M1: drop the parted check from `talk_terms`. V1 and V2 fail (talk accepted while parted).
- M2: check parting in `validate` only, not in `offers`. The offer and dispatch agreement assertion fails.
- M3: compute `closes_at` from `last_line_at`. V2 fails (never closes).
- M4: ignore `part_after_length` (always end the Process at the length wake). V2 fails (immediate restart).
  Inverting it (always part) makes V2b fail.
- M5: forget to store `closes_at` and recompute it from configuration on resume, with a changed section. V3 fails.
- M6: remove `end-conversation` from `DECIDED_BY_NAME`, or from motivated's exclusion. V4 fails (farewells drawn by
  chance).
- M6b: run the request at `closes_at` before the wake (swap the order in a test double of the queue). V7 fails.

### 9.2 CC-b — the LM controller's guard (`cognition/lm-controller`)

**Affected paths:**
- `controller/{triggers,prompt,choice,intent,lockstep,seat,log}.py`;
- a new `controller/repeats.py` (normal form and window);
- `tests/**` (new tests; scripted cassettes re-recorded);
- the prompt goldens;
- the lm-controller README section on triggers.

**Non-goals:** no world change, no rule or motivated change, no backend change (F4).

#### B1 · `feat(cognition): an end act when the world offers end-conversation, and no order to answer every line`

- **Implementation.**
  - [ ] `choice_schema(..., end=True)` adds `end`.
  - [ ] `intent.py` maps `end` to the `end-conversation` offer for `to`.
  - [ ] `prompt.py`: G1 line, G2 wording, G3 extent line.
- **Validation.**
  - [ ] Schema golden unchanged when not offered.
  - [ ] A scripted model answering `end` produces `end-conversation`, which the world accepts.
  - [ ] Prompt golden diffs show only the G1, G2 and G3 lines.
  - [ ] Scripted cassettes re-recorded (US$0).

#### B2 · `feat(cognition): no consult on a line from someone I have parted from, on a repeated line after four, or past the consult budget`

- **Implementation.**
  - [ ] `repeats.py`: the guard's `normal`, which is `loop_share.py`'s form **without digit folding** (M1). A shared
    vector file is read by a test here and by a test of `loop_share.py` on the experiments branch. It is copied with
    its SHA-256 recorded, and it marks the digit vectors on which the two deliberately differ.
  - [ ] `detect` gains the G4 and G5 filters, from store and observation.
  - [ ] The D-CC-10 budget: `[controller] consult_minutes` (0 = off, the default), read from the store's
    `conversation-started` instant.
  - [ ] Per-seat log counters `suppressed_closed`, `suppressed_repeat` and `suppressed_budget`.
- **Validation.**
  - [ ] Unit: G5 vectors:
    - alternation A, B, A, B is suppressed from the third line on;
    - a new line resets;
    - fewer than 4 lines never suppresses;
    - "I'll pay 5" after "I'll pay 7" is **not** suppressed (M1).
  - [ ] Unit: the budget. With `consult_minutes = 11`, a line 11 min + 1 s into a conversation is not consulted,
    while one at 10 min 59 s is. A new conversation resets the budget. With 0, nothing is ever suppressed.
  - [ ] Lockstep integration (`tests/test_lockstep_run.py` style, the real `mineworld run --cognition` with a
    **scripted polite-loop backend**): two LM seats that always reply with a fixed thank-you.
    - Without CC-b: consults grow with time (pinned as the baseline count).
    - With CC-b: consults per encounter ≤ 5. The world records `conversation-ended { how: silence }` within
      `gap` + one stride of the last line.
    - Resume mid-encounter: identical decisions (`ARC-383`).
- **Mutations.**
  - M7: compute G5 from in-process memory. The resume test diverges.
  - M8: suppress on any line from a non-talkable speaker. A test with an out-of-reach player's line fails.
  - M9: K = 0. A test where a greeting repeated in a new conversation is still answered fails.
  - M10: fold digits in the guard. The counteroffer vector fails.
  - M11: read the budget from the seat's first consult instead of `conversation-started`. The budget unit test and
    the resume test fail.
  - [ ] Lockstep integration, the **wording-varied** loop: a scripted backend that cycles through 5 different
    thank-you phrasings. G5 does not catch it, which the test pins as the known limit. With `consult_minutes = 11`
    consults stop at 11 min, and the world closes by `silence`.

#### B3 · `test(gate): Gate 1 on the round-1 world` (real LLM; spend per Q-CC-9)

- **Implementation.**
  - [ ] The §7.1 scenario: `mt-jobs-resp`, seed 201, 6 luna seats, 1 world day, research content
    `{ longest_minutes: 53, part_after_length: true }`.
- **Validation.**
  - [ ] C-1 to C-6 of §7.1. C-7, `norm_share`, `exact_share`, `distinct_ratio` and the suppression counts are
    reported.
  - [ ] Calls and US$ recorded in the spend ledger.
  - [ ] Classified PASS, FAIL by over-talk (D-CC-10 activates; one re-run), FAIL by under-talk (to the operator), or
    INCONCLUSIVE, by §7.1's rules.

**CC-b integration checkpoint.**
- The scripted polite loop costs at most 5 consults per encounter and is closed by the world.
- The wording-varied loop is bounded by the budget when the budget is on.
- Gate 1 passes the independent criteria of §7.1.

### 9.3 Test ownership (test rules §26)

| Layer | Owns |
| --- | --- |
| Static | clippy, rustfmt, ruff, pyright. Schema goldens (base schema unchanged) |
| Unit (Rust) | closing decision in `closing.rs`. The v1 decode vector |
| Integration (Rust, real save) | farewell, length, parting, offer/dispatch agreement, restart in both phases, the polite-loop controller (CC-a V1–V5) |
| Unit (Python) | repeat normal form and window vectors; the G4/G5 filters on fixtures; memory wording |
| Gate 2 (real lifecycle, no LLM) | lockstep `mineworld run --cognition` with the scripted polite-loop backend, including resume (B2) |
| Gate 1 (real LLM) | the round-1 world under luna (B3), judged on §7.1's independent criteria. Its spend is gated by Q-CC-9 |
| CI impact | CC-a reaches `systems/conversation`, rule-controller, cognition memory, CLI goldens and baselines, so `ci_impact.py` selects those plus `fast`. The baseline keys move, so one long record. CC-b reaches `cognition/lm-controller` only. Neither is a `milestone` PR |

---

## 10. Out of scope, recorded

- **Disclosing the conversation's situation** to its participants (`CORE_CONCEPTS` §12.2 gap, §3). A follow-up for
  when a controller needs more than facts and offers.
- **The parting instant for players and agents.** Today the instant is in the refusal's `detail`, which neither client
  nor the MCP `ReasonLine` shows (D-CC-6). Carrying it is a presentation and agent-view follow-up.
- **Catalog wording** for `action.end-conversation` and `reason.conversation-closed`, English and the Chinese mirror,
  in place of the readable fallback (D-CC-11). Optional presentation data.
- **A farewell policy for `rule` and `motivated`.** Deliberately not added, so the baselines stay comparable with
  experiments-1 (D-CC-7).
- **Per-line speech duration** (Q-CC-1).
- **Group conversations** of more than two. The pack is pairwise.
- **A conversation ending because one party walks out of range.** Today it ends by silence after `gap`. Making
  "walking away" an immediate closing would need the pack to react to `presence` facts.
- **A "people have other things to do" norm inside `conversation`.** Routines, shifts and needs already pull people
  away: round 1's longest loop ended when Bob's routine moved him at 11:00. The LM prompt already shows "my day".

---

## 11. Operator questions (each with a recommendation)

Revision 2 (red team #811: B1, B2, B3, M1, M2, M3, N1–N4).

**Q-CC-1 · Add per-line speaking time (words ÷ rate) now?** The ruling gave it as an example.

**No, keep it deferred.**
- It would amend `ARC-67` (embodied time is not world time) and reopen action-duration's Q-AD-3.
- It would not bound the loop: about 2 s of speech per line against a 30 s headless stride (Yuan et al. 2006).

**Q-CC-2 · Where and how is the length backstop on?** (B2)

**Recommended: A.**

| Option | What it means | Costs |
| --- | --- | --- |
| **A** | Framework default `longest_minutes: 0` (off). The headless research worlds set `longest_minutes: 53` (Study 1 gamma p99, §2.1) with `part_after_length: true` in content. The playable reference worlds stay off | No player is ever cut off. The reference goldens' decisions cannot move. Research worlds keep an anti-degeneracy bound |
| B | Default `longest_minutes: 53` everywhere, with `part_after_length: false` | A length closing only splits a conversation; nobody is refused. It does not bound a degenerate loop at all (it restarts at once). So it adds facts, not protection |
| C | The first draft: 45 everywhere, with parting | Rejected by the red team. 45 was Study 2's imposed lab ceiling, not a natural bound. At 12× it cuts a player off after 3.75 wall minutes, then refuses their next line |

**Q-CC-2b · After a farewell, refuse talk between the pair until `gap` passes?** And after a length closing, only
where `part_after_length` is set.

**Yes, reuse `gap`.** There is no new number, and `gap` is the pack's own definition of a new conversation.
- It applies to players too (N2). The client shows "conversation closed", but not the instant.
- Alternatives:
  - no refusal: a farewell becomes only a fact;
  - a separate `parted_minutes`: no source was found for one.

**Q-CC-3 · Hosted, playable worlds.** Under option A the cap is off there, so only farewell parting reaches players.
Accept?

**Accept.** The farewell parting is realistic: the NPC has turned away. A world author who enables the cap with
players in it should leave `part_after_length: false`.

**Q-CC-4 · Should the research worlds narrow `longest_minutes` at workplaces,** citing Whittaker et al. (infrequent
interactants 219 s)?

**Not in this effort.** It is a content choice for each pre-registration, stated with its source.

**Q-CC-5 · How should the LM controller skip re-consults?** A repeat guard, a phatic lexicon, or the model's own
label?

**The repeat guard** (normal form keeping digits, window 3, K = 4), **plus the D-CC-10 budget as the pre-registered
fallback** for wording-varied loops.
- A lexicon is English-only and hand-made.
- A self-label costs tokens, and trusts the model that loops.

**Q-CC-5b · The consult budget (D-CC-10).** Ship it off and activate it by Gate 1's pre-registered rule, or ship it on?

**Ship it off; activate it by rule.** The value is 11 min, Study 1's median.
- On by default would end half of real-length conversations from the LM side.
- The activation rule (over-talk failure with `norm_share` ≤ 0.10) is frozen now, so no design round is needed later.

**Q-CC-6 · Remove "answer them" from the LM prompt (G2)?**

**Yes.** It is the controller-side cause of the loop.
- The risk of `end` overuse (M3) is caught by Gate 1's lower bound C-3.
- If C-3 fails, the result returns to the operator with the transcripts.

**Q-CC-7 · F3 (rule echo nesting): a separate PR, CC-c?**

**Yes,** separate and after CC-a, so each golden re-record shows one cause.

**Q-CC-8 · F4 (whitespace padding): handle it here?**

**No.** Open a separate issue: it is about 0.2 % of spend. The candidates are in §8.2. Ruled as recommended; filed as
issue #812.

**Q-CC-9 · Spend for CC-b's Gate 1.**

**At most two runs of the §7.1 scenario, each ≤ US$0.50, ≤ US$1.00 in all, from the exploratory allowance** (US$0.97
of US$3.00 used).
- At the plan's estimate a run costs about US$0.07.
- The post-fix cost re-estimate for experiments-2 belongs to that plan, under its own stop rule.
- This design PR spends US$0.

**Q-CC-10 · One PR or two?**

**Two:** CC-a (world norm), then CC-b (LM guard). CC-b can be built in parallel against CC-a's frozen contract, and
merges after it.

**Q-CC-11 · Per-arm suppression counts (M2):** pre-register them in every LM prereg's degeneracy block?

**Yes.** The counts are logged per seat (D-CC-9 item 6). The flagging threshold belongs to each prereg, and the
coordinator informs the experiments lane.

---

## 12. Execution contracts (filled at freeze, 2026-12-09)

Three PRs, each implemented in its own fresh session and its own worktree under
`/Users/yuema137/mineworld-worktrees/`, never `/tmp`. These contracts specialise the structured-coding working rules
and test rules, which each session reads in full. Every endpoint line names its source.

### 12.1 Common to CC-a, CC-b and CC-c

```text
PRIMARY DESIGN DOC:      .structured-coding/plans/research-use/pr-conversation-closings.md (this file, FROZEN r3)
RELATED / BINDING DOCS:  CLAUDE.md; docs/CORE_CONCEPTS.md §§10, 12, 17; docs/ENGINEERING_RULES.md;
                         docs/ENGINEERING_STANDARDS.md; docs/MODULE_SPEC.md §4.2; ARC-67, ARC-151, ARC-281, ARC-383;
                         .structured-coding/plans/action-duration/overall.md (D-AD-1);
                         .structured-coding/standards.md (review.trigger = commit)
CONTEXT HANDOFF FILE:    .structured-coding/plans/research-use/handoff-cc-<a|b|c>.md, one per PR, initialised at the
                         session's start with the fields the working rules list
PR CONTEXT SCOPE:        this PR only; cross-PR knowledge comes from merged main and this document
ENDPOINT AUTHORITY:
  implementation + local validation   authorized. Source: operator freeze, 2026-12-09 ("全部照建议并定稿")
  semantic commits                    authorized, no approval per commit. Source: working rules §14; CLAUDE.md §3.1
  branch push (own branch only;       authorized. Source: CLAUDE.md §3.4, operator grant 2026-11-27
    never force-push, never main)
  PR creation / update                authorized. Source: CLAUDE.md §3.4, operator grant 2026-11-27
  CI repair to review readiness       authorized. Source: working rules §21; CLAUDE.md §3.4
  merge                               never by the implementing session. The primary merges under CLAUDE.md §3.4
                                      (green exact-head CI with relevant tests, red-team pass, the primary's review
                                      with a planted mutation caught), squash only
VALIDATION RULES:        local first, smallest sufficient (R-LOAD-1: no local full-workspace test run; one heavy job
                         at a time in the shared heavy-job slot); CI impact selection per scripts/ci_impact.py; never
                         the `milestone` label; local and remote results recorded separately
POST-MERGE SYNC OWNER:   the primary coordinator (research-use overall, the experiments-2 plan, the progress page).
                         The implementing session owns its PR section's evidence, deviations and merge identity.
STOP CONDITION:          PR READY FOR OPERATOR REVIEW: implementation + planned validation + review items complete,
                         PR open, CI green on the exact final head. Then CLOSED / AWAITING OPERATOR ACTION
MERGE AUTHORITY:         never the implementing session
```

### 12.2 CC-a: the conversation closing norm

```text
PROJECT / PR:            research-use CC-a, `systems/conversation` closings (§9.1)
IMPLEMENTATION BASE:     origin/main after #811 merges (record the exact commit in the handoff)
APPROVED SCOPE:          §9.1 affected paths only; commits C1–C5 as planned (a planned commit may split into
                         coherent commits, mapped back in the ledger)
FROZEN INVARIANTS:
  - conversation alone owns closings and parting; no other pack or controller ends a conversation Process
  - no kernel, contract, server-protocol, client-logic or ARC-67 change; conversation-closed is a System code
  - offers and dispatch share one parted check (talk_terms); asserted for every parted case
  - longest_minutes defaults to 0 and part_after_length to false; no reference world sets either
  - closes_at and the parting gap are fixed at the start or closing and persisted; restart-identical (V3)
  - end-conversation is outside the Interaction List section; it is complete; rule (DECIDED_BY_NAME) and
    motivated (the Choice::Offered exclusion) never draw it
  - rule and motivated decisions in the reference worlds are unchanged (V4); a world with pace < gap and the cap
    on re-measures with ended_max.sh before relying on this
  - conversation-ended schema 2 decodes v1 as silence
  - system.rs ≤ 650 lines and closing.rs ≤ 300 after C1, or fixed before readiness
APPROVED SEQUENCE:       C1 pack + exclusions + V1–V8 + S-1 → C2 memory wording → C3 MODULE_SPEC, README, ARC-384,
                         reference → C4 CLI goldens → C5 baselines (one long record)
VALIDATION BUDGET:       unit/integration/static unrestricted; one local long record for C5 (heavy-job slot, about
                         30 min); the S-1 Godot drive once locally if Godot is present, otherwise in CI; no LLM
                         call; US$0
MUTATIONS REQUIRED:      M1–M6b (§9.1), each caught by its named test, recorded in the ledger
```

### 12.3 CC-b: the LM controller's guard

```text
PROJECT / PR:            research-use CC-b, `cognition/lm-controller` guard (§9.2)
IMPLEMENTATION BASE:     origin/main after CC-a merges. Development may start earlier against CC-a's frozen
                         contract in its own worktree; the PR is rebased onto CC-a's merge before review
APPROVED SCOPE:          §9.2 affected paths only; commits B1–B3
FROZEN INVARIANTS:
  - the guard changes only when a consult is spent, never what the world allows
  - SOCIAL_CHOICE_SCHEMA golden byte-identical when end-conversation is not offered
  - G4 suppresses only on a talk offer refused with conversation-closed (not on out of reach)
  - G5: the guard's normal form keeps digits; window 3; K = 4; computed from the memory store only
  - the consult budget ships off (consult_minutes = 0); its activation (§7.1 over-talk failure with
    norm_share ≤ 0.10) sets 11 min, with one Gate 1 re-run
  - suppression counted per seat, by reason (closed, repeat, budget)
APPROVED SEQUENCE:       B1 end act + prompt → B2 G4/G5/budget + lockstep scripted tests → B3 Gate 1
VALIDATION BUDGET:       unit/integration/static unrestricted; scripted cassettes re-recorded at US$0;
                         Gate 1 (real luna): at most 2 sessions of the §7.1 scenario, ≤ US$1.00 in total, from the
                         experiments-2 exploratory allowance. Source: operator ruling Q-CC-9, 2026-12-09.
                         Each call is logged in the spend ledger. A projected overrun stops before launch
GATE 1 CLASSIFICATION:   §7.1 (PASS / FAIL by over-talk → budget on, one re-run / FAIL by under-talk → operator /
                         INCONCLUSIVE)
MUTATIONS REQUIRED:      M7–M11 (§9.2)
```

### 12.4 CC-c: the rule echo no longer nests (F3)

```text
PROJECT / PR:            research-use CC-c, `cognition/rule-controller` echo (§8.1)
IMPLEMENTATION BASE:     origin/main after CC-a merges (so each golden re-record shows one cause); independent of
                         CC-b
APPROVED SCOPE:          cognition/rule-controller/src/act.rs `reply_to` (and `quoted` if needed) and its tests;
                         the goldens and baselines its wording moves; one line in this document's ledger
FROZEN INVARIANTS:
  - when the heard line is itself a rule echo, the reply quotes the innermost quoted words, never the whole echo;
    nesting depth of any rule reply ≤ 1
  - AC-15's second clause (what someone else said) is unchanged in meaning; tests ac15_* stay green
  - no change to when rule answers (ANSWERS, windows, draws): only the words
APPROVED SEQUENCE:       X1 reply_to + unit vectors (echo of echo of echo; a non-echo line unchanged) + a 2-rule
                         integration showing depth ≤ 1 over a day → X2 goldens → X3 baselines (one long record)
VALIDATION BUDGET:       unit/integration/static unrestricted; one long record; no LLM call; US$0
MUTATIONS REQUIRED:      quote the outer line (the nesting test fails); unwrap a line that only contains the prefix
                         mid-sentence (the non-echo vector fails)
```

### 12.5 Follow-ups owned elsewhere

- **F4** is filed as issue **#812**, owned by `cognition/lm-controller` (Q-CC-8).
- **LM hold between CC-a and CC-b** (added 2026-12-10, red-team review of #815): no LM session and no LM demo,
  hosted ones included, resumes between CC-a's merge and CC-b's merge. The reason is ledger §13.2 D-7. Owned by the
  primary coordinator.
- **The 300-day saves** (303 MB, `/Users/yuema137/mineworld-worktrees/_evidence/cc-design/runs/`) are deleted after
  #811 merges. The tables they produced are committed under `evidence/cc-design/`.

---

## 13. CC-a execution ledger (live)

**Session:** the CC-a implementation session (a Claude Opus 5.5 subagent), 2026-12-09. Worktree
`/Users/yuema137/mineworld-worktrees/impl-cc-a`, branch `impl/cc-a-conversation-closings`, base
`origin/main @ f635509f8` (#811 merged). Handoff: `handoff-cc-a.md`.

### 13.1 C1: implementation facts

- **Files.** `systems/conversation/src/{action,event,process,closing,system,interactions,lib}.rs`;
  `cognition/rule-controller/src/paced.rs` (`DECIDED_BY_NAME`, 13 → 14); `cognition/motivated/src/options.rs` (the
  `Choice::Offered` exclusion); tests `systems/conversation/tests/{conversation_closings,conversation_process,
  conversation_and_presence}.rs`; S-1 in `tools/cli/tests/client_2d_interact.rs`.
- **`closing.rs`** holds `wake_at`, `parted`, `talking`, `keep_or_begin` (moved), `take_leave`, `wake`, `ended`
  (moved) and `continues_a_conversation` (moved, with `within_the_gap` folded in). `system.rs` keeps the four System
  methods, `offers`, `talk_terms`, `Exchange` (now without the utterance, shared by both actions) and a `spoke`
  builder shared by `talk` and a farewell's last line. `validate`'s shared prelude became `parties` and `readable`.
- **Sizes (N4).** `system.rs` 594 → 550 lines (budget ≤ 650); `closing.rs` 282 (budget ≤ 300). Both within budget.
- **L-1, the v1 decode vector.** An integration test, `a_schema_1_conversation_ended_decodes_as_silence`: a farewell's
  real payload with `how` removed (exactly schema 1's fields) decodes as `silence`, and the recorded envelope says
  schema 2.

### 13.2 C1: bounded deviations

- **D-1. The state stores `parts_after_length` too.** Previous assumption (§9.1 C1 scope): the state gains
  `closes_at`, `gap_s` and `phase`. Audit: D-CC-4 says both values are looked up once, at the start, so
  `part_after_length` must be stored as well, or the wake would have to look it up again. Consequence: one more bool
  in the state. Validation: V2/V2b, M4.
- **D-2. `gap_s` follows the latest line.** Each line stores the gap the list gives the pair where it is said, which
  is exactly the gap the pre-CC-a silence wake used (`ends_after(now, gap at this line)`); a farewell stores the gap
  where it is taken, and a length closing parts for the stored gap. So the silence wake is unchanged and "the parted
  length uses the gap stored at closing" (§9.1 edge case) holds. Validation: V1, V7, the unchanged
  `conversation_process.rs`.
- **D-3. The closing decision is owned by integration tests, not by unit tests in `closing.rs`.** §9.3 lists
  "Unit (Rust): closing decision in `closing.rs`". The decision is exercised on the real save path at every branch
  (silence, length parted and unparted, parted wake, farewell, begun-anew, restart), and `closing.rs` is 282 of its
  300-line budget; a duplicate unit layer would own no failure class the integration tests do not (test rules §5).
- **D-4. `conversation_and_presence.rs` lists the farewell.** The AC-2 test asserts the observer's affordance types
  in a running conversation; the list gains `end-conversation` (Social, after `talk`). This is the new behaviour,
  not a loosening.
- **D-5. M5, as applied.** No resume-time reconfiguration exists on the real path (a section is a genesis fact), so a
  mutant that "recomputes `closes_at` from configuration" can differ only where the lookup's roles differ. V3 therefore
  configures Bob (class `staff`) with his own `longest_minutes: 10` beside the world's 53, and asserts the
  conversation Alice began closes at her 53 minutes, across a restart in each phase. The applied mutant recomputes
  `closes_at` from the configuration each line looks up.
- **D-6. M6b, as applied.** The harness was mutated to dispatch the request at `closes_at` before advancing. The
  kernel itself refuses it (`ScheduledWorkDue`), so the order V7 pins is guaranteed by the kernel, and V7 turns red.
- **D-7. The LM controller sees the farewell offer.** `controller/situation.py` lists every available complete
  affordance under "Offers", so in CC-a an LM seat in a conversation is shown `N. end-conversation with <name>` and
  may `attempt` it. That is the world's offer reaching a controller exactly as D-CC-2 intends, with no LM controller
  code change; CC-b adds the dedicated `end` act. Any recorded prompt fixture that captured a consult during a
  conversation moves; none was found in the scripted cassettes on audit (only `milestone_d.jsonl` and
  `price-reporter.jsonl` hold real prompts, both with `Offers: none`). CI's python job is the check.

  **Hold (red-team #815, D-7 point 1): no LM session and no LM demo, hosted ones included, resumes between CC-a's
  merge and CC-b's.** Until CC-b, the LM prompt still says "answer them" and has no G4, so a seat may `talk` to a
  partner who has taken leave and be refused `conversation-closed`: a wasted, journaled call, not a world error. The
  experiments-2 research hold already covers research sessions; this line also covers hosted and demo LM seats,
  which are not research sessions. The hold lifts when CC-b merges.

- **D-8. M6's motivated half needs its own test.** §9.1 names V4 for M6, but no golden or baseline runs a
  `motivated` seat (the reference worlds' seats are `rule`; `scripts/baselines.txt` has no decision list with
  `motivated`), so V4 cannot see the motivated exclusion. Added `social_tests::a_complete_farewell_is_never_a_choice`
  in `mineworld-motivated`: a complete, available `end-conversation` offer beside another complete offer; only the
  other becomes `Choice::Offered`. It owns exactly the failure class "a motivated person takes leave by chance". The
  rule half stays V4's (the 30-day `decisions` golden catches it).

### 13.3 C1: validation evidence (local, base `f635509f8` + working tree)

| Check | Result |
| --- | --- |
| `cargo test -p mineworld-conversation` | PASS: lib 2, `conversation_and_presence` 14, `conversation_closings` 8, `conversation_process` 4, `forgetting` 1 |
| `cargo test -p mineworld-rule-controller -p mineworld-motivated` | PASS: 108 + 67 (14 s wall) |
| `cargo clippy -p mineworld-conversation -p mineworld-rule-controller -p mineworld-motivated --all-targets -- -D warnings` | PASS |
| `cargo fmt --check` (the three crates, `mineworld-cli`) | PASS |
| S-1, `cargo test -p mineworld-cli --test client_2d_interact -- --ignored takes_leave_of_alice` (Godot 4.7.2, local) | PASS (15.9 s test, 1 min 42 s with build). The farewell entry is enabled, complete, labelled readably; the reopened talk entry is greyed and choosable, its label carries "conversation closed", its reason code `conversation-closed`; the save's `conversation-ended` is `farewell { by: visitor }`. The catalog fallback is readable, so no catalog string was added |

### 13.4 Mutations (each run with `cargo test -p mineworld-conversation --test conversation_closings`)

| Mutant | Applied as | Caught by | Result |
| --- | --- | --- | --- |
| M1 | `talk_terms` drops the parted check | V1, V2, V7 | CAUGHT |
| M2 | `offers` ignores a `System` refusal (dispatch still refuses) | V1, V7 (the offer/dispatch agreement, farewell and length parting) | CAUGHT |
| M3 | `wake_at` measures `closes_at` from the latest line | V2, V2b, V7, V3 | CAUGHT |
| M4 | the length wake never parts / inverted: always parts | V2, V7 / V2b, V7 | CAUGHT both |
| M5 | `closes_at` recomputed from each line's lookup (D-5) | V3 | CAUGHT |
| M6 (rule) | `DECIDED_BY_NAME` loses `end-conversation` (replaced by an unused id) | V4: `decisions` `with_no_decision_list_run_prints_what_the_base_printed` (Social Café 30 days; every day's fact count moves from day 1) | CAUGHT |
| M6 (motivated) | the `Choice::Offered` exclusion of `end-conversation` disabled | `mineworld-motivated` `social_tests::a_complete_farewell_is_never_a_choice` (D-8) | CAUGHT |
| M6b | the harness dispatches at `closes_at` before advancing (D-6) | V7 | CAUGHT |

### 13.5 V4: rule and motivated decisions unchanged (300 days)

- **Base:** `f635509f8` built in a temporary detached worktree (`base-cc-a`, removed afterwards), recorded with
  `ci_parity.py record` (default profile, 397 s): `/Users/yuema137/mineworld-worktrees/_evidence/cc-a/base-default-f635509f.txt`.
- **CC-a:** the long record above (`390b9323`).
- **Comparison** of every `line-300.*` summary line, per world (scratch script `cca_cmp.py`):

| World | Lines (base / CC-a) | Lines differing | Non-history lines differing |
| --- | --- | --- | --- |
| bodies-yard | 336 / 336 | 1 (history fingerprint, 1 203 089 facts both) | 0 |
| lakeside | 366 / 366 | 1 (history fingerprint, 991 589 facts both) | 0 |
| market-town | 404 / 404 | 1 (history fingerprint, 1 090 703 facts both) | 0 |
| social-cafe | 363 / 363 | 1 (history fingerprint, 1 240 003 facts both) | 0 |

**PASS.** Every per-day count, every `facts`, consult, request and activity line is identical over 300 days in all
four reference worlds. The frozen invariant "rule and motivated decisions unchanged" holds by measurement. Since the
conversation counts are identical too, the longest-conversation re-measure on saves (§6.1) adds nothing, and was not
re-run.

**Which tree V4 above measured (red-team #815 N2).** The CC-a record was taken from the committed tree at
`390b93230` (before the rebase; its rebased twin is `dbfe54789`). The commits after it on the reviewed head
`8cda103a9` were: the rebase onto HOME-a `672c2003c` (the `home` pack, which no reference world enables);
`3199d1a8f` (baselines, plus doc-comment-only edits); `9fed91bec` (the decision index); `8cda103a9` (the handoff).
None changes CC-a's compiled behaviour. §13.6 repeats V4 on the merged head.

### 13.6 Merge with main after G20-A1 (#796), and the CI repair (2026-12-10/11)

**CI on `8cda103a9` was red, with two real failures, both from CC-a. Neither was a flake.**
- `mineworld-acceptance` `client_text::the_catalogs_are_complete_and_consistent` failed in impact-core 3/6 and in
  removability 3d 5/6 and lm 5/6: `action.end-conversation` had no entry in `en.po` and `zh_Hans.po`. Fixed with the
  catalog entries `action.end-conversation` ("Say goodbye to {target}" / "和{target}道别"), `.done`, and
  `reason.conversation-closed` ("conversation closed" / "对话已结束"); `messages.pot` was regenerated. This is the
  bounded discovery that §9.1 S-1 anticipated, and S-1 now asserts the catalog label. No assertion was loosened.
- `mineworld-cli` `guide::the_guide_in_this_repository_runs_green` failed in impact-core 6/6 and in removability
  3d 6/6 and lm 6/6. Two guide pages (`07-rules-of-the-world`, `compare/a-forbidden-action`, each with its zh-CN
  mirror) print the resolved conversation section, which now holds `longest_minutes: 0` and
  `part_after_length: false`. Regenerated with `MINEWORLD_WRITE_GUIDE=1`; the diff is exactly those two lines in
  each of the four blocks. The writer run passed.

**The merge with `origin/main @ 4ec7cddc5`** (G20-A1, "while: on region rule entries; conversation answers
Provisions") collided with CC-a in four places:

| Collision | Resolution |
| --- | --- |
| G20-A1 took **ARC-384** | CC-a's record becomes **ARC-390**. ARC-385 to 387 are taken on open branches (`pr-home-pack.md`), 388 is HOME, and 389 is MSG-a (#816); 390 appeared in no ref (`git log --all -S`). All of CC-a's references were renumbered, on CC-a's own lines only |
| G20-A1 took **conversation v6** | CC-a is **v7**. The version doc lists both; MODULE_SPEC says "7 (6 was G20-A1's Provisions)", and a v6 save is refused at resume as drift. The composition lines in `inspect.rs` and `social_composition.rs` read v7 |
| `system.rs`: G20-A1 reads parameters and permissions through the in-force Provisions | CC-a's `resolve` takes `parameters_while` (so `closes_at`, `part_after_length` and the gap honour a `while:` entry). `talk_terms` is `permits_while(...).and_then(parted)`, so the parted check still comes after the Interaction List, now Provision-aware. `react` and `discloses` keep G20-A1's code |
| `scripts/baselines.txt` | Takes main's; CC-a's keys are re-recorded from a long record of the merged head (below) |

**Bounded deviation D-9:** the version number and the ARC id follow main. The frozen invariant is the version bump
itself; the number is merge bookkeeping. No frozen invariant changed.

**Size:** `system.rs` is 585 lines after the merge (budget 650); `closing.rs` is 282.

**Validation on the merged head `c19b509bf`** (one heavy-job slot hold, `_evidence/cc-a/slot-job-2.sh`):
- PASS: `mineworld-conversation` (lib 3, presence 14, closings 8, process 4, forgetting 1, provisions 5),
  rule-controller 108, motivated 68.
- PASS: clippy `-D warnings` on the three crates.
- PASS: `client_text` 6 tests.
- PASS: `lakeside_bodies` 4, `inspect` 4, `social_composition`, `sleep_until` 2, `posture_life`'s writer.
- **The CLI goldens did not move:** the decisions 30-day summary equals the committed fixture byte for byte, and
  lakeside's and posture's records are unchanged.
- **V4 repeated on the merged head: PASS.** Two records were compared:
  - CC-a: the long record of `c19b509bf` (2 511 s), `_evidence/cc-a/long-c19b509bf.txt`;
  - base: main `4ec7cddc5`, built in a temporary worktree (`base-cc-a2`), default profile, 434 s,
    `_evidence/cc-a/base-default-4ec7cddc.txt`.

  Every `line-300.*` summary line of bodies-yard (336), lakeside (366), market-town (404) and social-cafe (363) is
  identical, except the history fingerprint line, and the fact counts are equal. The fingerprints are the same as the
  pre-merge record's, because G20-A1's Provisions are inactive in the reference worlds.
- **Baselines (red-team N1).** `scripts/baselines.txt` takes main's sections, then is rewritten from the merged
  head's long record by `ci_parity baseline write`. It holds exactly **four** `reason CC-a #815 …` lines, one per world,
  each naming ARC-390, SystemVersion 7 and the record `c19b509bf`. `baseline check` PASSES locally (4 worlds × 6
  keys). The parity check runs nightly, not on a pull request, so the remote check is the next nightly.

### 13.7 Red-team re-check at `be989ce3`: D-10 and two nits (2026-12-11)

**D-10, a bounded clarification consistent with the frozen rule** (coordinator, 2026-12-11; `_reviews/815-20261209.md`,
C1). The frozen rule protects **leave-taking**, not speech ("taking leave is never forbidden", D-CC-2).
- **Previous behaviour.** A farewell's optional last line was stated as `spoke` without asking talk's permission. So
  a mid-conversation talk `forbid`, for instance a Provision enacted while the pair talked, could be bypassed by one
  line.
- **Now.** `validate` asks talk's permission for a farewell **with words**, and refuses it with the permission's own
  reason (`PermissionDenied`). A **wordless** farewell is never refused by the list. A parted pair is already refused
  `PreconditionFailed` before this check.
- **The offer.** The complete farewell offer stays wordless, so it remains available, which is correct.
- **Docs.** MODULE_SPEC §4.2 and ARC-390 say so.
- **Test.** `tests/provisions.rs`
  `a_talk_forbidding_provision_refuses_a_farewells_words_but_never_the_leave_taking`: the Provision is enacted at
  02:15, mid-conversation. The farewell with words is refused `PermissionDenied`, with no `spoke` and no end. The
  wordless farewell a minute later is accepted, states `conversation-ended { farewell }`, and parts the pair.
- **Mutant M-D10.** The words-permission check was removed. **CAUGHT** by that test.

**Nit: unreadable Provisions.** A farewell now refuses `PreconditionFailed` when the in-force record cannot be read,
exactly as `talk` does, instead of judging space with the default reach.

**Nit: load-time refusal.** `tests/provisions.rs` `a_rule_naming_end_conversation_is_refused_at_load_with_or_without_a_provision`
checks two rules that name `end-conversation`: a region rule under `while: cafe-quiet`, and a plain rule. Both are
refused at load.

**Local validation:** PASS for `cargo test -p mineworld-conversation` (lib 3, presence 14, closings 8, process 4,
forgetting 1, provisions 7), clippy and fmt.

**CI on `60542ebe5` was red, with one real failure, from this branch** (impact-core 5/6; removability 3d 3/6 and lm
3/6). `tools/cli/tests/reference.rs` `the_checked_in_reference_is_what_this_build_generates` failed: the ARC-384 →
ARC-390 renumbering in §13.6 changed the `longest_minutes` doc comment, which the generated reference
(`interaction-list.md`, `schema/configure-conversation.schema.json`) prints, and the reference had not been
regenerated after the merge. Fixed by regenerating it (`mineworld reference --out docs/reference`); the diff is
exactly `ARC-384` → `ARC-390` in three descriptions. `cargo test -p mineworld-cli --test reference`: 9 passed. Not
a flake.

### 13.8 Merge with main after HOME-b (#818), re-recorded once (2026-12-11)

- **The merge.** HOME-b re-recorded the same goldens and baselines, and added `home v1` to the composition lines.
  Main's fixtures and `baselines.txt` were taken, and the composition lines carry both `home v1` and
  `conversation v7`. Merge commit `5a3b7b55d`.
- **One heavy-job slot hold** (`_evidence/cc-a/slot-job-3.sh`) ran the following.
  - Tests, all PASS: conversation (provisions 7), rule-controller 108, motivated 68; clippy; `client_text`;
    `reference`; `inspect`; `social_composition`; `sleep_until`.
  - The three summary goldens, re-recorded: the decisions 30-day golden (from the binary), the posture writer, and
    lakeside (from its test's output, with a dated `# reason` line). Each moved **only its history fingerprint line**
    against HOME-b's fixtures.
  - A long record of `5a3b7b55d` (2 491 s).
  - A long record of **main `3066650a8` itself** (2 033 s, temporary worktree `base-cc-a3`, since removed). It passes
    main's committed `baselines.txt`, so it is main's own record.
- **V4 against main's own record: PASS** (scratch `cca_cmp2.py`; every key of the four worlds compared).
  - **Summary lines.** Across all four summaries per world (30 days saved, 300 in memory, 300 saved, 1 000 in memory),
    the only lines that differ are the four `history` fingerprint lines per world. The fact counts are equal.
  - **Other moved keys, each explained:**
    - `manifest` and `manifest-300s` move with the composition (conversation v7);
    - `summary-*` digests move with their fingerprint line;
    - `table*.facts` chunks move with the `conversation-ended` payloads, which gain `how`;
    - `table*.sealed` and `table*.snapshots` move with those facts and with the Process state shape.
  - **Unchanged:** every table's row count, and the journal tables (`journal-300s`).
- **`baselines.txt`.** Written from `5a3b7b55d`'s record. Five keys move in each world; `journal-300s` does not.
  There are exactly four `reason CC-a #815 … after HOME-b #818` lines, one per world. `baseline check` PASSES.

---

## 14. CC-b execution ledger (live)

**Session:** the CC-b implementation session (a Claude Opus 5.5 subagent), 2026-12-11. Worktree
`/Users/yuema137/mineworld-worktrees/impl-cc-b`, branch `impl/cc-b-lm-guard`, base CC-a's branch
`impl/cc-a-conversation-closings @ 60542ebe5` (#815 open at the start; §12.3 allows development against CC-a's frozen
contract, rebased onto main after CC-a merges). Handoff: `handoff-cc-b.md`.

### 14.1 B1: implementation facts

- **G1, the `end` act.** `situation.py`: `Situation.end_with`, the labels of the people offered an available
  `end-conversation` (left out of the log when empty, so older logs read the same). `choice.py`: `SocialChoice.act`
  gains `end`; `choice_schema(..., end=)` adds only the `end` act, which uses the base keys `to` and `words`. With
  nothing else offered the schema is the base schema with the enum `say, attempt, end, nothing`; not offered, it is
  `SOCIAL_CHOICE_SCHEMA` itself (the golden, byte for byte). `validate.py`: `End { to, words }`; `to` must be in
  `end_with` (else `unknown_person`), not offered is `unknown_offer` (the `sleep` precedent), empty words are a
  wordless farewell, other words get `say`'s length and leak checks. `intent.py`: `End` is
  `end-conversation { utterance: words or null }` through `offers.request` on the offer's target.
- **G1's rule line** (system prompt, only when offered): `You may also use "end" with "to" set to someone you are
  talking with, listed under Offers as "end-conversation with" them, to take leave of them; "words" is what you say
  last, or "".` The `Acts` list names `end` only when offered.
- **G2.** `When someone has just spoken to you and is listed there, answer them.` becomes `When someone has just
  spoken to you, you may answer them, end the conversation with "end", or do nothing. Conversations end; you need not
  reply to every line.` when `end` is offered, and `... you may answer them or do nothing. ...` otherwise.
- **G3.** `prompt.Talking { since, lines }` on `Trigger.talking` (left out of the log when absent), attached in
  `consult_inputs.prepare` from the memory store (`repeats.exchange`); `WHAT JUST HAPPENED` gains
  `(Bob and I have been talking since 10:05: 24 lines.)` after the heard line.
- **`repeats.py`** (new): `exchange(store, speaker, line)` reads, from the seat's store only, the facts whose people are
  exactly me and the speaker (`spoke`, `conversation-started`, `conversation-ended`) at or before the line: the line's
  held words and instant, the current conversation's start and line count (the line included), and the speaker's
  previous 3 lines to me across conversations.

### 14.2 B1/B2: bounded deviations and decisions

- **D-b1. G2 without an `end` offer.** The frozen G2 wording names `end`. When `end-conversation` is not offered (for
  example a line from someone not in a conversation the world lets me close), naming `end` would point at an act the
  schema does not carry. So the sentence names `end` only when it is offered. Same rule as G1 ("shown only when
  offered").
- **D-b2. The second "answer them".** The memory-taking-up rule began `When someone speaks to you, answer them as
  yourself, …`, which restates the order G2 removes (Q-CC-6: drop "answer them"). It becomes `When you answer someone,
  answer as yourself, using what you remember of them, and quote the memories you used.` The memory rules themselves
  are unchanged. The prompt goldens therefore differ in this line too, beside the G1, G2 and G3 lines.
- **D-b3. "Already holds at least 4 lines" counts the lines before the line heard.** G5 (b) suppresses a repeated line
  only when the conversation held `CLOSING_SECTION` = 4 lines before it, so a full closing section (pre-closing pair
  plus terminal pair) always gets its consults, and the guard acts from the fifth line. With the greeting consult this
  gives the polite loop at most 5 consults per encounter, the frozen checkpoint.
- **D-b4. Lines cut in memory are never repeats.** The store keeps a `spoke`'s words cut at `QUOTE_LIMIT` (100)
  characters. Two cut lines may differ after the cut, so a cut line is never judged a repeat (a consult guard never
  drops content, M1's principle). A long, exactly repeated loop is then left to the budget and the length backstop.
- **D-b5. Where the guard lives.** `triggers.Guard` (G4, G5, budget, the per-reason counters) is applied by both hosts
  (`lockstep.py` and the hosted `seat.py`) before a trigger reaches the pending slot. G4 reads the observation the host
  holds (lockstep: the step's; hosted: the newest seen); G5 and the budget read the store only.
- **D-b6. Counters are per invocation,** as `superseded_triggers` is: `suppressed_closed`, `suppressed_repeat`,
  `suppressed_budget` in the decision log's `counters` line.
- **D-b7. A conversation's start is forgotten by the day's retention pass; G5 then counts the held lines.** Previous
  assumption: memory holds a running conversation's `conversation-started` (the first cut failed open, no
  suppression, when it did not). Audit evidence: the wording-varied lockstep run (§14.3) looped from 21:00 day 1 to
  the next evening; after the day pass (`retention_passes`: `day`, `consolidate`) Alice's store held 1 683 `spoke`
  lines and no `conversation-started` or `conversation-ended` at all (`access ⋈ fact` by kind). So the guard went
  blind on exactly the overnight loop it exists for. Corrected understanding: the pass keeps lines, not boundaries.
  Implementation consequence: `repeats.exchange` counts the pair's held lines back to the nearest held start or end,
  or all of them when none is held, and G5 (b) uses that count; `since` (G3 and the budget) still needs the held
  start, so both stay off for such a conversation. Validation: `test_a_loop_whose_start_memory_no_longer_holds_is_still_a_repeat`
  and the varied run, where the loop now ends by `repeat` once the start is forgotten.
- **D-b8. The save's `facts` table holds only the history after its last sealed block.** The lockstep tests and the
  Gate 1 script read facts through `mineworld perceived` (every person's, deduplicated, for Gate 1), never the table.

### 14.3 B1/B2 validation (local, Darwin arm64, `target/debug/mineworld` built from this branch)

| Check | Result |
| --- | --- |
| `pytest tests/test_conversation_guard.py` (B1 G1–G3; B2 vectors, G4, G5, budget, D-b7) | PASS, 19 |
| `pytest tests/test_lockstep_closings.py` (Gate 2: real binary, shipped `--lockstep`, scripted polite loop) | PASS, 4 (about 2 min) |
| fixed loop, 1 day, Alice + Bob on `lm` | 12 encounters, 4 consults on the pair's lines each (≤ 5), all ended `silence` within gap + one stride; 63 consults in all against the **baseline 5 580** at CC-a `60542ebe5` (one 723-line conversation 07:00–10:00, then the loop again until the day ended; `_evidence/cc-b/baseline-fixed/`) |
| stopped by a failing model at Bob's consult on Alice's first thank-you, resumed | history and both decision logs equal the uninterrupted run's |
| varied loop | without the budget one conversation ran 20 h (the known limit while the start is held); with `consult_minutes = 11` no consult later than 11 min + one stride into a conversation, every encounter ended `silence`, `suppressed_budget` ≥ 1 |
| `end` at 3 lines | the world states `conversation-ended { farewell }` with 4 lines; no consult on a goodbye; `suppressed_closed` ≥ the farewells |
| cognition package suite, `-m "not real_binary"` (one run, before the re-records) | 927 passed, 5 skipped, 3 failed: the two Milestone D replays (prompt changed, expected) and the stale reference page (regenerated); after the re-records those 3 files PASS (15 + 1 skipped) |
| ruff check, ruff format --check, pyright (strict) on the package and the new tests | PASS, 0 errors |
| Milestone D cassette and decision log re-recorded with the scripted stub over loopback (no model, US$0, `_evidence/cc-b/record_md.sh`) | only cassette keys (and the logged `world_instance`) changed; proposals identical |
| price-clerk cassette re-recorded (`PRICE_REPORTER_RECORD=1`) | only the two G2 / D-b2 lines changed |

### 14.4 Mutations

| Mutant | Applied as | Caught by | Result |
| --- | --- | --- | --- |
| M7 | G5's window from process memory (a module dict of the lines each guard saw) | `test_a_run_stopped_inside_an_encounter_resumes_into_the_same_history` (history differs) | CAUGHT (a first stop point, Alice's consult on Bob's first thank-you, did not catch it; the stop was moved to Bob's consult on Alice's first, before the fifth line) |
| M8 | suppress on any unavailable talk to the speaker | `test_a_line_from_someone_the_world_parted_me_from_is_closed_but_out_of_reach_is_not` | CAUGHT |
| M9 | K = 0 | `test_a_greeting_repeated_in_a_new_conversation_is_answered`, `test_a_new_line_resets_and_a_short_conversation_never_suppresses` | CAUGHT |
| M10 | the guard folds digits | the vectors test, `test_a_counteroffer_that_differs_only_in_a_number_is_never_a_repeat` | CAUGHT |
| M11 | the budget from the first admitted consult, not `conversation-started` | `test_the_budget_counts_from_the_conversations_start_not_from_the_first_consult` | CAUGHT |

### 14.5 B3: Gate 1 specification (written before launch)

- **Claim:** with CC-b, luna LM seats in the round-1 world talk within §7.1's independent bounds (C-1 to C-6).
- **Owner:** Gate 1 (real LLM). **Executable:** this branch at `237081c5c` (controller), `target/debug/mineworld` built from
  it; the Rust is CC-a's `60542ebe5`.
- **Scenario:** `_evidence/cc-b/worlds/gate/mt-jobs-resp`, round 1's world copied byte for byte plus
  `configure/conversation.yaml` `{ longest_minutes: 53, part_after_length: true }` (and `conversation` in `configure:`);
  seed 201; 1 day; round 1's decision list `t3-resp-on-lm6.yaml` (Alice, Bob, Carol, Erin, Felix, Ivan on luna);
  round 1's `luna.toml` plus `calls_per_world_day = 65` and `consult_minutes = 0`.
- **Spend bound:** `session.sh` refuses to start unless the worst case (2 world days touched × 6 seats × 65 calls ×
  US$0.0006) ≤ US$0.50 and the CC-b total stays ≤ US$1.00. The cap is 2.5 × C-2's bound per world day, so reaching it is
  already an over-talk failure.
- **Evidence:** `_evidence/cc-b/gate1/<label>/` (cassette, decision logs, save); measured by
  `evidence/cc-b/gate1.py` (the real `loop_share.py`, SHA-256 b565a605…0a31). The script reproduces round 1 exactly
  on round 1's session (US$0.9724, 2 131 calls, `norm_share` 0.789).
- **Live check first (done):** Alice alone, 3 calls per world day: 6 calls, US$0.0020; every request carried G2,
  every answer parsed.

### 14.6 B3: Gate 1 result, session s1 — FAIL on C-1 and C-2, outside the pre-registered activation case; stopped

Run `_evidence/cc-b/gate1/s1/` (349 s wall, exit 0, the whole day ran; no seat reached its 65-call cap). Measured by
`evidence/cc-b/gate1.py`; verbatim output in `evidence/cc-b/gate1-s1.txt`.

| Criterion | Bound | s1 | Round 1 (same world, seats and seed, no CC-a/CC-b; per day) | |
| --- | --- | --- | --- | --- |
| C-1 US$ per LM seat-day | ≤ 0.012 | **0.0150** | 0.0810 | FAILS |
| C-2 calls per LM seat-day | ≤ 26 | **33.5** | 177.6 | FAILS |
| C-3 median lines | ≥ 2 | 2 | 2 | ok |
| C-4 median minutes | ≤ 11 | 0.4 | 0.4 | ok |
| C-5 p90 minutes | ≤ 36.6 | 1.6 | 3.0 | ok |
| C-6 length closings | ≤ 5 % | 0 % | 0 % | ok |
| C-7 consults per conversation | reported | median 1, max 13 (86 in 49 conversations) | median 1, max 595 | |
| longest conversation | | 14 lines, 5.0 min | 973 lines, 243 min | |
| closing mix | | farewell 4, silence 45 | silence 97 | |
| `norm_share` / `exact_share` / `distinct_ratio` | ≤ 0.10 (reported) | **0.129** / 0.129 / 0.871 (101 LM lines, longest run 4) | 0.789 / 0.784 / 0.204 | |
| suppressed closed / repeat / budget | reported | 4 / 0 / 0 (closed: Felix 2, Ivan 2) | n/a | |

**Where the calls went** (201 model calls, 186 consults): `spoken_to` 86 calls (14.3 per seat-day), `arrived` 56,
`feeling` 55, `upcoming` 4. Conversation lines alone are within C-2's bound; the excess is arrival and feeling consults,
which CC-b does not touch (no frozen item names them). 17 completions ended `finish: length` (the F4 whitespace padding,
issue #812), which re-asked 13 `arrived` consults. The 13 normal-form repeats are greetings re-said in later
conversations (window 3 spans conversations in the measure), not loops: no run is longer than 4.

**Classification by §7.1.** Not PASS (C-1, C-2 fail). Not under-talk (C-3 holds). The over-talk rule activates the
consult budget only "while `norm_share` ≤ 0.10"; here it is 0.129, so the pre-registered activation does not apply.
It would also not change the result: no conversation lasted longer than 5 minutes, so an 11-minute budget suppresses
nothing. Re-running it (session 2) would spend about US$0.09 to reproduce this outcome, so it was not launched. The
effort returns to the operator with this evidence (D-CC-10: "if the re-run fails too, the effort returns to the
operator"; here the activation case itself is not met). **Spend:** live check US$0.0020 + s1 US$0.0900 = **US$0.0920**
of the US$1.00 allowance (spend ledger row 2026-12-11).

**Decision needed (operator):** whether C-1/C-2, bounds taken from the experiments plan's estimate, should count the
non-conversation triggers (arrival, feeling) that CC-b does not govern, or whether a separate change to those triggers
(or to the estimate) is wanted before experiments-2 resumes. CC-b's own claim, that conversations no longer run away,
holds on every conversation criterion.

### 14.7 Gate 1 disposition (operator ruling, 2026-12-11)

**Gate 1: FAIL on C-1 (US$0.0150 per LM seat-day against 0.012) and C-2 (33.5 calls per LM seat-day against 26),
accepted by the operator.** Relayed by the coordinator, 2026-12-11: the measured LM cost of about US$0.015 per
seat-day is accepted; CC-b's conversation claims hold (C-3 to C-6); the excess is attributed to arrival and feeling
consults (56 + 55 of 201 calls in s1), which stay unchanged for realism, and to the F4 whitespace-padding re-asks
(17 `finish: length` completions), which are fixed first in their own PR (#812). No second session, no budget
activation. The evidence in §14.6 and `_evidence/cc-b/gate1/` is kept unchanged.

### 14.8 Retarget onto main after CC-a (#815, merge `0adda02f8`), 2026-12-12

- **Rebase** of CC-b's commits onto `origin/main @ 06ae6b3cb`, which includes CC-a and Dialogue B2 (#771).
- **Conflicts and their resolutions:**
  - `prompt.py`: B2's `{fact, quote}` recall rule is kept, and G2's `_answering` sentence replaces "answer them".
  - The two prompt goldens are main's, with the G2 and D-b2 lines applied.
  - The price-clerk cassette and the Milestone D cassette and decision log were re-recorded with the scripted models (US$0).
  - The design ledger keeps CC-a's §13.8 before this §14.
  - The spend ledger is main's, plus CC-b's Gate 1 row, recomputed: running total US$2.3491, luna US$0.8091.
- **D-b9.** B2 added `Proposal.delivered()` for its attribution checks. `End.delivered()` returns the farewell's words,
  or `None` when the farewell has none, as `Say` does. Without it, validating an `end` raised `AttributeError`.
- **#820 (recalls last) is still open.** CC-b's `end` adds only an act to the enum and no key, and its end-only schema
  already ends with `recalls`. So whichever of the two PRs merges second takes the other's `choice_schema` and applies
  `_recalls_last` to the extended path. That is a one-function merge, and #820's ordering test pins it.
- **Validation after the rebase (local):**
  - The cognition package suite (`-m "not real_binary"`) passes: 619 + 356 passed, 5 skipped. The first pass stopped
    at Milestone D, which had not yet been re-recorded; the remaining files were then run after the re-record.
  - `test_lockstep_closings.py` passes, 4 tests, on a binary rebuilt from this tree.
  - ruff, ruff format and pyright (strict) are clean.
  - The cognition reference regenerates unchanged.
- **How it reached the PR:** no force-push. The pushed branch (`2c08ee453`) gains the disposition commit, then one merge
  of `origin/main` whose tree is exactly the rebased and validated tree (`cc-b-rebased`, local).

### 14.9 Red-team #819 nits (`_reviews/819-20261212.md`), 2026-12-12

- **The D-b7 flaw.**
  - Previous fix: once the day's pass dropped every boundary, G5 counted the pair's held lines all the way back, through
    older conversations.
  - What broke: a fresh conversation just after midnight (Alice "Bob!" at 23:59, Bob at 00:01 repeating a line he said
    at 20:00) was judged to hold 5 lines, so its second line was skipped as a repeat.
  - Corrected: `repeats.exchange` rebuilds the boundary from the held lines with the pack's own start rule. A pair line
    more than `GAP_S` = 300 s (the pack's default `gap`) after the pair's previous line begins a new conversation.
  - The current conversation begins at the nearest of: a held start, the first line after a held end, the first line
    after such a silence, or the oldest held line.
  - A world with a longer `gap` is undercounted (fewer lines, a later start), which errs towards consulting.
  - Test: `test_a_fresh_conversation_after_the_days_pass_is_not_counted_with_the_days_older_ones`. The 00:01 line is
    consulted; G3 shows "since 23:59: 2 lines"; the budget counts from 23:59 and binds 11 minutes after it.
- **N2.** G3 and the budget now use the rebuilt start, so they no longer go off when memory forgot the start.
  `test_a_line_whose_conversation_start_memory_does_not_hold_counts_from_the_rebuilt_start` replaces the "no extent"
  test.
- **Test data.** The budget unit test's lines were 359 s apart, a silence the world itself would have closed. They
  now come every 4 minutes or less. M11 is still caught: its first consult is at +240 s, so the mutant sees 421 s.
- **Mutant: no silence rule** (`GAP_S` effectively infinite). **CAUGHT** by both tests above.
- **Memory's owner:** issue #824. The day's retention pass drops conversation-started and conversation-ended.
- **#820 is still open,** so the `recalls`-last ordering is still left to whichever PR merges second (§14.8).
- **Local:** `test_conversation_guard` 20, `test_lockstep_closings` 4, `test_controller_choice` and
  `test_controller_seat` all PASS (46 together with the lockstep tests); ruff, ruff format and pyright clean.

## 15. Whoever speaks second is asked about too (bounded fix, 2026-12-22)

**Status:** implemented on `fix/second-speaker-waits`. Origin: red-team re-review of #870 r2
(`_reviews/870-r2-20261222.md`, "The 34 are a real cognition fault"). No model call was made for this fix ($0).

### 15.1 Audit: what the code did

- `triggers.Pending` had one waiting place per seat. While one person's `spoken_to` waited, a line of another speaker
  was dropped for good and counted only in `superseded_triggers`, with greetings and body signals.
- P-1 (PR-B red team, `mvp0/pr-playable-dialogue-memory.md`) meant to stop one speaker overwriting another. The comment
  on `unless_preempted` ("Another speaker's line waits its turn") described what was wanted, not what happened.
- Both seats use the class: the hosted seat (`seat.py`) and the lockstep seat (`lockstep.py`). `mineworld run`'s in-process
  seats do not; they get a reply consult per line (`ARC-392`).
- Under `ENGINEERING_RULES.md` §23.4 E-4, someone speaking to me is a perceived change and so an occasion to think. Dropping
  it was an undeclared attention filter. E-7 is why the bound below is a configuration key.

### 15.2 Behaviour

| Point | Rule |
| --- | --- |
| What waits | Each speaker's newest line to me, or one trigger of another kind; never both |
| Order | The order in which the waiting speakers were first heard |
| Same speaker | The newer line replaces the older one and **keeps its turn**. If it went to the back, two people who talk on could push each other back for ever |
| Other kinds | Unchanged: they never displace a person's words and do not wait behind them; `upcoming` and `feeling` are not displaced by a daily kind (#825 C3) |
| Bound | `[controller] speakers_waiting`, default 4, 1 to 16. 1 is the old behaviour (its loss is now counted) |
| Hosted, consult running | A newer line of the speaker being consulted about still abandons that consult (#565, gate 2; #703), wherever it stands in the queue. Whoever was heard before it is served first |
| Line in flight (CC-d §4.4) | Lockstep consults the first waiting line once it has ended. A line behind it waits too, even if it ended sooner: the order heard is kept |
| Asked, not obliged | No prompt text changed. The person may answer, say nothing or do something else |

**Why 4.** Conversations rarely hold more than four people (Dunbar, Duncan & Nettle 1995), so at most three speak to me in
one; the fourth place is for a passer-by. In the recorded sessions the queue reached 4 once and never more.

### 15.3 What is not asked about, and how it is counted

A line that **waited** (behind another person's, or while a hosted consult ran) is checked when its turn comes, before any
call (`hold.turn_lost`). A line asked about as soon as it is heard is not checked, as before.

| Counter | Reason |
| --- | --- |
| `unasked_full` | `speakers_waiting` other people's lines waited already. The newcomer is the one lost |
| `unasked_ended` | The conversation ended, or the world parted us (`hold.stale`, #821, G4). A speaker who only stepped out of reach is still asked about, because I may decide to walk over (G4) |
| `unasked_moved_on` | I set out or fell asleep after the line (`hold.MovedOn`, #825) |
| `unasked_superseded` | The speaker has spoken since, to me or to somebody else, and that line does not wait here. The pre-submit check would drop the answer, so the call would be wasted |
| `stale_triggers` | Unchanged. Hosted only: the line's own deadline (`consult_deadline_s`) passed while it waited |

`superseded_triggers` no longer includes another speaker's line. The counters are per invocation, like the existing ones
(D-b6). In lockstep, a line dropped this way costs nothing, so the next one is looked at in the same step.

### 15.4 Restart and catch-up

- **Lockstep.** The seat's state file gains two optional members: `behind`, the lines after the first, and
  `pending_waited`. Both are left out when empty, so the file of a seat nobody else spoke to is byte for byte the old one,
  and an old file still loads. An older build refuses a file that has them (`SeatStateUnavailable`), as with CC-d's
  `holding`. The world's journal, the lockstep frames and the save format are unchanged.
- **Hosted.** Unchanged: what waits lives in the process, and a line the store already held is not asked about after a
  restart. After a reconnect in the same process, up to `speakers_waiting` missed lines are now asked about instead of
  one; those whose talk has ended cost nothing.

### 15.5 What it costs (offline replay)

`_scratch/second-speaker/replay.py` replays the recorded lines, acts and other triggers of the eight Haiku sessions through
the real `Pending`. With the old rule it gives 9 915 consults, exactly the number recorded, and 80 lost lines, the red
team's count. It is static: what an extra reply would have caused is not simulated.

| | Recorded (lines instant) | With CC-d line lengths (approximate) |
| --- | --- | --- |
| Lines lost to another speaker, before | 80 | 91 |
| … of these: asked about / replaced by the speaker's newer line, which is asked about / not asked about | 68 / 6 / 6 | 64 / 17 / 10 |
| Talks whose listener was never asked about them, before → after | 51 → 3 | 56 → 3 |
| Lines asked about before but not now: replaced by a newer line that is / the talk ended with a farewell within a minute | 26 / 16 | 19 / 12 |
| Consults, before → after | 9 915 → 9 937 (+22, +0.2 %) | 8 905 → 8 935 (+30, +0.3 %) |
| Consults made after waiting | 111 | 102 |
| Lost to the bound at 4 (at 3) | 0 (1) | 0 (not run) |
| Wait, median and longest | 22 s, 126 s | 36 s, 182 s |

**Daily budget.** The net cost is about 45 to 60 more calls over 489 seat-days, some 0.1 a day against a cap of 80. The
ceiling, counting all 111 waited consults as new at two calls each, is 221 calls (1.5 %): at most 10 in one seat-day, and
2 more seat-days reaching 80 (49 → 51). No budget setting needs to change.

**Limits.** No hosted recording exists, so the hosted cost is not measured. A hosted line still has
`consult_deadline_s` (20 s by default) from the moment it is heard, so with a slow model the third or fourth person may
still go unasked, counted in `stale_triggers`. In lockstep the next line is asked about at the seat's next step; a run
whose stride is longer than the conversation gap (300 s) would find the talk already ended.

### 15.6 Validation

- `tests/test_second_speaker.py` (new): both seats, order, turn, bound, speaker gone, spoken since, restart.
- **A pinned expectation was replaced.** `test_a_waiting_persons_words_are_never_displaced_by_another_kind_of_trigger`
  expected "Bob's dropped line"; it now expects Bob's line to be taken next. Its other assertions stand.
- **Mutants** (`_scratch/second-speaker/mutants.py`), 11 of 11 caught: the old drop; newest first; a newer line sent to the
  back; no check when the turn comes; `pending_waited` not saved; `behind` not saved; only the first waiting line can
  abandon a consult; no bound; `take` forgetting that lines are left; a line heard during a consult not marked as
  waiting; a dropped line ending the step. The last one survived the first version of the test, which was tightened.
- **Suites** (macOS arm64, code head `5caa33e22`, a debug binary built from `e2a54383c`; logs `_evidence/second-speaker/`):
  the affected LM controller suites, 438 passed, 1 skipped, 6 failed, 2 errors. That run was stopped at
  `test_inspect_cli`; the rest (`test_inspect_*`, `test_cassette_roundtrip`, `test_record_replay`) then passed separately,
  81 passed, except the one real-binary `test_inspect_*` test, which was not run.
- **The 6 failures are main's.** The same six fail on unmodified `e2a54383c` with the same binary, on the same loaded
  machine: `test_controller_resilience` (a), `test_controller_server` (a takeover, c), `test_controller_unconfirmed_leave`
  `[unconfirmed]`, `test_supervised_process` (stdin), and `test_lockstep_daily_life` (the frozen SHA-256 of `daylife.py`).
- **The 2 errors were #874, not a timing race** (corrected 2026-12-23). Both came from the shared setup of
  `test_milestone_d_100_days`: Alice was asked while the visitor still held the floor, and the scripted model followed the
  prompt's rule to say nothing. They also occur on `e2a54383c`. #859 fixed the test's model.

### 15.7 A row for every line without a decision (2026-12-23, review nit N3 of #878)

The counters are totals, so a reader of the log could not tell which line was lost to what. Report v2.3 listed 44 lines
with no recorded reason; 43 of them were `suppressed_repeat`. Now each line to the seat has a `decision` that names it as
its trigger, or one `unasked` row: `{"kind": "unasked", "seat", "event", "reason"}` (`log.UnaskedRecord`).

| Reason | Meaning | Counter it also raises |
| --- | --- | --- |
| `full`, `ended`, `moved-on`, `superseded` | §15.3 | `unasked_*`; `dropped_held` for a line a lockstep seat held to its end |
| `newer` | the same speaker's newer line took its turn | `superseded_triggers`, which also counts other kinds of trigger |
| `closed`, `repeat`, `budget` | the guard (G4, G5, D-CC-10) | `suppressed_*` |
| `late` | hosted: the reply deadline passed before the model was asked | `stale_triggers`, likewise |
| `preempted` | hosted: its consult was abandoned for the speaker's newer words; a started call is charged. A reply it had already sent may still have been said: the row means no decision was logged, not that nothing was answered | `preempted_consults`, likewise |
| `handed-back` (2026-12-24, ARC-404) | hosted: the breaker was open when its turn came, so the seat went to the fallback, which has the line; the model is not asked about it after the rejoin | none |

No row: the line being asked about and the lines still waiting when the process ends, and a hosted seat's lines from
before a restart (§15.4). A lockstep
seat resumed at an instant it had begun steps it again and may repeat a row, with the same `event`. No behaviour and no
counter changes; logs written before this have no such rows. N2's three behaviours have tests in
`test_second_speaker.py`.
