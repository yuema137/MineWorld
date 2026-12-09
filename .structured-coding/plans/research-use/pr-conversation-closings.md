# PR CC: conversation closings, a world norm with a controller guard

**Lifecycle:** `DRAFT FOR FREEZE`. This design is not frozen. No implementation starts until the operator approves
it and records a `DESIGN FROZEN` header here.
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
2. **A length closing (the backstop).** A conversation that has run `longest_minutes` world minutes is closed by the
   world, with `conversation-ended { …, how: length }`. The default is **45 minutes**, the upper bound real
   conversations rarely pass (§2).
3. **Parting.** After a farewell or a length closing, the pair is *parted*. A `talk` between them is refused with the
   pack's code `conversation-closed`, and is offered refused for the same reason, until they have been apart longer
   than the existing `gap`. Then a line starts a new conversation, exactly as today.

The existing idle closing (`gap`, 300 s) stays. It becomes `how: silence`.

**The LM guard (CC-b)** makes the model use what the world now offers. It also stops paying for lines that cannot
matter:
- The model gets an `end` act, shown when the world offers `end-conversation`.
- The prompt no longer orders a reply to every line.
- The prompt shows how long the conversation has run.
- No consult runs on a line from someone the world has parted me from.
- No consult runs on a repeated line once a conversation has at least four lines. Four is the minimal closing
  section: a pre-closing pair plus a terminal pair.

**What each half buys.**
- **CC-a** makes talk bounded and realistic for every controller (rule, motivated, LM, human, MCP agent), with no
  kernel or contract change.
- **CC-a alone does not fix the cost.** A degenerate LM pair would talk 45 minutes, part for 5, and loop again: about
  90 % of the time.
- **CC-b** fixes the cost. In the F1 loop the repeat guard stops consults from about the fifth line. The idle closing
  then ends the conversation 5 world minutes later.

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
| Mastroianni, A. M., Gilbert, D. T., Cooney, G. & Wilson, T. D. (2021). *Do conversations end when people want them to?* PNAS 118(10), e2011809118. PMC7958231 | Study 1: 806 people's most recent conversation with an intimate. Actual duration mean 13.97 min, SD 11.51, median 10.00. Study 2: 252 stranger pairs in a lab, free to talk from 1 up to **45 minutes**. Actual duration mean 20.19 min, SD 11.80, median 19.00. Only 1.59 % ended when both wanted | The length closing's **default of 45 min**. It is the ceiling the study itself set on free conversation, above Study 2's mean + 2 SD (43.8 min) and Study 1's mean + 2 SD (37.0 min). It is a backstop no ordinary conversation reaches, not a target length (D-CC-4, Q-CC-2) |
| Whittaker, S., Frohlich, D. & Daly-Jones, O. (1994). *Informal workplace communication: what is it like and how might we support it?* CHI '94, 131–137. doi:10.1145/191666.191726 | Video of informal face-to-face workplace talk (N = 294). Mean duration 1.89 min overall: 2.37 in one's own office, 1.38 roaming. "50% of interactions last less than 38s." Frequent interactants 37.8 s; infrequent 219.0 s. **Only 3 % ended with formal farewells**; 21 % had pre-closing signs (Fig. 1, Fig. 2, p. 134) | (a) Workplace talk is brief. The measured round-1 median of 2 lines is realistic; the loops are not. (b) Most real conversations end without a "bye", so the idle closing stays the ordinary end and a farewell is optional. (c) It is a citable value a world author may use to narrow `longest_minutes` at workplaces (Q-CC-4). It is not a framework default |
| Levinson, S. C. (2016). *Turn-taking in human communication.* Trends Cogn. Sci. 20(1), 6–14 | Turns average about 2 s. The modal inter-turn gap is about 200 ms | Used only to show why a line cap would be wrong (D-CC-5): 45 minutes is about 1 350 turns of real speech, but a headless line is one 30 s consult |
| Yuan, J., Liberman, M. & Cieri, C. (2006). *Towards an integrated understanding of speaking rate in conversation.* Interspeech/ICSLP, 541–544 | Conversational English averages about 196 words per minute (111–291 per conversation) | Used only for Q-CC-1: a 7-word line takes about 2 s of speech. That is far below the 30 s headless consult stride, so a per-line speech duration would not bound the loop |

Sources read for this design: the PMC full text of Mastroianni et al. (tables of Studies 1 and 2); the scanned
CHI '94 paper (pp. 133–134, Fig. 1 and Fig. 2); the full text of Schegloff and Sacks (pp. 294–304). Levinson and Yuan
et al. were confirmed through secondary citations and the LDC abstract only. They support no default, only the two
arguments above.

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
| Motivated | `cognition/motivated/src/options.rs` `choices`: `Greet` only when `may_talk_to`. `model.rs` `reply` replies by a scored yes/no to an in-window line. There is no offered band | Gated by the same affordance. It never draws `end-conversation` by chance |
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
parameters:
  - { gap: 300, range: 3000, remembered: 32, longest_minutes: 45 }
  - { place: office, longest_minutes: 10 }     # a world author's narrower norm at work, with its own source
```

| Parameter | Unit | Default | Bound | Roles |
| --- | --- | --- | --- | --- |
| `longest_minutes` | world minutes from a conversation's first line until the world closes it; `0` = no length closing | **45** | 0 … 1 440 | actor, target, place |

- **Fixed at the start.** It is looked up once, when the conversation starts, with the starter as actor, the
  listener as target, and the place. `closes_at = first_line_at + 60 × longest_minutes` is stored in the Process
  state, so a restart and a configuration read agree, and a later line elsewhere does not move it.
- **The wake** is `min(last_line_at + gap + 1 s, closes_at)`.
  - At a wake at or after `closes_at`, the pack emits `conversation-ended { how: length }` and parts the pair
    (D-CC-6).
  - Otherwise the conversation has gone silent: it ends as today, with `how: silence`.
- **Calendar time, not embodied time.** Like `gap`, it is `WorldTime` (`ARC-67` item 1). In a hosted world at 12×,
  45 world minutes are 3.75 wall minutes. `ARC-67`'s accepted limitations already name `gap` this way. Q-CC-3 asks
  the operator to confirm.

### D-CC-5 · No line cap, and no per-line speech time

- A line count cannot be grounded. A line is one consult: 30 world seconds headless, `time_scale` seconds hosted,
  whenever a player presses a key. So "N lines" would mean a different real length under every host. That is the
  `ARC-281` argument against disclosing durations for cadence-made acts.
- A per-line speech duration (words ÷ about 196 wpm) would amend `ARC-67` and reopen action-duration's deferred
  Q-AD-3. It would also not bound the loop: a 7-word line takes about 2 s, far below the 30 s stride. Q-CC-1
  recommends keeping it deferred.

### D-CC-6 · Parting: the closed phase, and the refusal `conversation-closed`

After `farewell` or `length` (not after `silence`, which already *is* the parting, and not after `begun-anew`):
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

### D-CC-7 · Baseline controllers

- **`rule`.** `end-conversation` joins `DECIDED_BY_NAME` (`ARC-151`), so `offered.rs` never draws a farewell by
  chance. `rule` gains no farewell policy.

  Its replies and greetings already stop while parted, because `may_talk_to` reads the refused offer. In the
  observed data a rule pair never reaches 45 minutes: `rule` answers an in-window line with p = 0.75, so a reply chain
  of 90 lines has p ≈ 0.75^89 ≈ 10^-11. Expected effect: **no rule or motivated decision changes** in the golden
  worlds. Bounded discovery item C1-V4 verifies this on the 300-day records before the goldens are re-recorded. If a
  rule conversation does reach the cap, the decisions that move are recorded with their reason.
- **`motivated`.** No change. It has no offered band, and its greet and reply are gated on `may_talk_to`.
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
   - (a) its line, in `loop_share.py`'s normal form, equals one of the same speaker's last **3** lines to me (the
     pre-registered window);
   - (b) the current conversation with that speaker already holds at least **4** lines, the minimal closing section
     (§2).

   Consequences:
   - The pair then falls silent, and the world closes the conversation by `silence` after `gap`.
   - Both conditions are computed from the seat's memory store, never from process memory. A resumed lockstep seat
     therefore decides identically (`ARC-383`).
   - The normal form is ported into the controller, with the vectors of `loop_share.py`. A shared vector file pins
     agreement, so the gate and the guard cannot drift apart.
6. **Logging.** Each suppressed trigger is counted in the decision log by reason (`closed`, `repeat`), next to
   `superseded_triggers`.

---

## 5. Facts and refusals (the observable contract)

| Situation | World answer | Facts |
| --- | --- | --- |
| A line after a silence longer than `gap` | accepted | `conversation-started`, `spoke` |
| A reply within `gap`, before `closes_at` | accepted | `spoke` |
| `end-conversation` in a running conversation, in reach | accepted | `spoke` (if words), then `conversation-ended { how: farewell { by } }` |
| `end-conversation` with no running conversation, or while parted | `PreconditionFailed` | none |
| The Process reaches `closes_at` | n/a (a wake) | `conversation-ended { how: length }` |
| Silence past `gap` while talking | n/a (a wake) | `conversation-ended { how: silence }` |
| `talk` between a parted pair | `System { code: conversation-closed, detail }`; the offer is shown refused with the same code | none |
| The parted phase's wake | n/a | none: the Process ends silently |
| `talk` after the parted wake | accepted | `conversation-started`, `spoke` (a new conversation) |
| `remember: off` begins anew | accepted | `conversation-ended { how: begun-anew }`, `conversation-started`, `spoke` |

---

## 6. Effect on goldens, baselines and research evidence

| Artefact | CC-a | CC-b |
| --- | --- | --- |
| `scripts/baselines.txt`, every world composing `conversation` (bodies-yard, lakeside, market-town, social-cafe) | moves: the genesis composition (v6) and every `conversation-ended` payload (`how`). Summaries change only if C1-V4 finds a rule conversation at the cap. One re-record with a `reason CC-a` line per world, from one long record (`R-LOAD-1`: one heavy job) | none |
| CLI summary goldens (`decisions` 30-day, lakeside doorways-only, posture_life, pre-n2) | `conversation-ended` payload lines and fingerprints only. Consult, request and activity lines are expected identical (verified, C1-V4) | none |
| `tools/cli/tests/inspect.rs`, `social_composition.rs` | conversation v5 → v6 | none |
| LM prompt goldens and scripted cassettes | none | re-recorded (scripted, US$0): the prompt line (G2) and, where offered, the schema with `end` |
| `SOCIAL_CHOICE_SCHEMA` golden | none | unchanged (G1 adds `end` only when offered) |
| experiments-1 rule-only results | unaffected unless a rule conversation reached 45 min. C1-V4 also runs over the experiments-1 evidence facts and reports any such conversation | none |
| experiments-2 LM sessions (round 1) | invalid as outcome data: they ran without the norm. They remain exploratory evidence, as the round-1 note already says | invalid; re-estimate cost after CC-b (Q-CC-9) |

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
- **Acceptance targets (CC-b Gate 1):** `norm_share` ≤ 0.10 for LM speakers in the polite-loop scenario under real
  luna, and `length` closings ≤ 5 % of conversations. These are the experiments' own pre-registered bound and a
  report threshold, not tuned values.

The analysis script lives on the experiments branch and is not a framework module, so CC-a and CC-b do not import
it. CC-b ports only the normal form, pinned by shared vectors (D-CC-9 G5).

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
- `cognition/rule-controller/src/paced.rs` (`DECIDED_BY_NAME` only);
- `cognition/lm-controller/src/mineworld_cognition/memory/render/conversation.py` and its tests (the `how` wording;
  the AD-a precedent of a renderer for the pack's own fact);
- `docs/MODULE_SPEC.md` §4.2;
- `docs/decisions/ARC-384` (a new record: closings and parting; the number is checked by `check_decision_ids.py` at
  implementation);
- `docs/reference/**` (generated);
- `scripts/baselines.txt`;
- `tools/cli/tests/**` (version strings and re-recorded fixtures only).

**Non-goals:**
- no kernel, contract, server-protocol, client or `ARC-67` change;
- no per-line duration;
- no LM controller behaviour change other than the memory renderer;
- no rule or motivated policy change other than `DECIDED_BY_NAME`;
- no disclosure of the conversation situation.

**Size.** `system.rs` is already 594 lines. The new rules go into `closing.rs`, with `system.rs` growing by at most
about 60 lines (the new action's arms). `keep_or_begin` and `ended` move with them if that keeps `system.rs` under
about 650. Recorded at review.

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
   - `interactions.rs` gains `longest_minutes`;
   - `VERSION` 6, and the pinned test is updated;
   - `paced.rs` `DECIDED_BY_NAME` gains `end-conversation`.

   Unchanged: the start rule, `spoke`, audiences, `remember`, `forget_after_days`, range.
3. **Implementation.**
   - [ ] `Closing` enum and schema 2 with a v1 decode test vector.
   - [ ] State, phase and `closes_at` set at the start from `longest_minutes` (0 means none).
   - [ ] Wake: length, then silence, then the silent end of the parted phase.
   - [ ] `end-conversation` validate, resolve and offer.
   - [ ] The parted refusal in `talk_terms`, so validate and offers agree.
   - [ ] `DECIDED_BY_NAME`.
   - [ ] `VERSION` 6.
4. **Validation** (new `tests/conversation_closings.rs`, real SQLite save through `PersistentWorld`, the path a
   headless run or a server takes):
   - [ ] V1, farewell: A→B, B→A, A ends "Bye, Bob". The facts are `spoke`, then `conversation-ended { how: farewell
     { by: A }, lines: 3 }`. B→A is refused `conversation-closed`, and B's offer is refused with the same code. At
     `since + gap + 1` B→A is accepted with a new `conversation-started`.
   - [ ] V2, the **polite-loop controller.** A test controller makes A and B alternate two fixed lines every 30 world
     seconds, for 3 world hours, through dispatch. The world closes at exactly `first + 45 min` with `how: length`.
     It refuses for `gap`, then a new conversation starts and closes again at 45 min. Over 3 h: the number of
     conversations, lines and refusals each equal the closed-form count.
   - [ ] V3, restart: save, drop and resume (a) mid-talk before `closes_at`, (b) inside the parted phase. The resumed
     world refuses and closes at the same instants with the same facts as an uninterrupted run.
   - [ ] V4, baselines: compare 30-day and 300-day CLI summaries before and after. Rule and motivated consult,
     request and activity lines are identical, or every moved line is explained by a cap closing. Run the closing-mix
     measure over the experiments-1 facts and report any `length`.
   - [ ] V5, negative cases:
     - end with no conversation → `PreconditionFailed`;
     - end from out of reach → `TooFarAway`;
     - end while parted → `PreconditionFailed`;
     - a section with `longest_minutes: 1441` is refused at load;
     - a rule naming `end-conversation` is refused at load;
     - `longest_minutes: 0` never closes by length (3 h loop).
   - [ ] V6, existing tests: `tests/conversation_process.rs` (silence, each pair, restart, begun-anew, now with
     `how`), `conversation_and_presence.rs`, `forgetting.rs`.
5. **Acceptance.** V1–V6 pass. Offer and dispatch agree on every parted case (an assertion per case, as the range
   test does). No kernel or contract file is changed.
6. **Failure and edge cases.**
   - A line at exactly `closes_at`: the kernel runs the due wake first, so the line is refused (parted). Pinned.
   - `gap` configured differently at another place: the parted length uses the gap stored at closing.
   - The partner leaves the place during parted: still parted. Parting is about the pair, not the room.
   - `remember: off` in a parted pair: talk is refused before the start rule is asked.
   - A v1 journal: decodes as `silence`.
7. **Commands.**
   - `cargo test -p mineworld-conversation`
   - `cargo test -p mineworld-rule-controller`
   - `cargo clippy -p mineworld-conversation -p mineworld-rule-controller -- -D warnings`
   - `cargo fmt --check`

   Record counts and wall time.
8. **Boundary.** Pack, its tests and the one `DECIDED_BY_NAME` line only. No goldens.
   - Review: every consumer of `ConversationEnded` decodes `how`, or ignores it safely. The audited consumers are
     `tools/cli/tests/decisions.rs` and the cognition renderer (`memory/render/{__init__,conversation}.py`); no other
     System Pack reads the fact; `offers` and `validate` share `talk_terms`; the wake ordering; size of `system.rs`.

#### C2 · `feat(cognition): remember how a conversation ended`

- **Implementation.**
  - [ ] `conversation_ended` wording: "Bob and I said goodbye" (farewell, by either), "we talked until we had to
    stop" (length), or the existing extent line (silence).
  - [ ] Importance unchanged.
- **Validation.**
  - [ ] `pytest cognition/lm-controller/tests/test_memory_render.py` with fixtures for each `how` and for v1 without
    `how`.
  - [ ] ruff, pyright.
- **Review.** The wording states only what the fact says. No inference.

#### C3 · `docs(spec): conversation closings in MODULE_SPEC 4.2, the pack README and ARC-384`

- **Implementation.**
  - [ ] MODULE_SPEC §4.2: the section's new parameter, the action, `how`, parting, v6.
  - [ ] README: the parameter table row, a closings paragraph, and the facts table.
  - [ ] ARC-384, with §2's sources.
  - [ ] The generated reference.
- **Validation.**
  - [ ] `check_doc_headings.py`, `check_decision_ids.py`.
  - [ ] Reference regeneration is clean.
- **Review.** Terminology is fixed. Every default cites its source. ARC-67 is stated as unchanged.

#### C4 · `test(goldens): conversation v6 in composition lines and summaries`

- **Implementation.**
  - [ ] `inspect.rs` and `social_composition.rs` version strings.
  - [ ] Re-record the CLI fixtures with a SOURCE note.
- **Validation.**
  - [ ] The affected CLI test binaries pass.
  - [ ] The diff shows only `conversation-ended` payloads, versions and fingerprints, unless V4 recorded otherwise.

#### C5 · `test(goldens): baselines for conversation closings`

- **Implementation.**
  - [ ] `scripts/baselines.txt`: every key of the four worlds, from one local long record, with one `reason CC-a`
    line each.
- **Validation.**
  - [ ] `python3 scripts/ci_parity.py baseline check` passes.
  - [ ] One heavy job (`R-LOAD-1`).

**CC-a integration checkpoint.** The polite-loop controller (V2) is closed by the world at 45 minutes and parted, on
the real persistence path, identically across a restart (V3). Rule and motivated decisions are unchanged (V4).

**Planted mutations** (each must turn a named test red):
- M1: drop the parted check from `talk_terms`. V1 and V2 fail (talk accepted while parted).
- M2: check parting in `validate` only, not in `offers`. The offer and dispatch agreement assertion fails.
- M3: compute `closes_at` from `last_line_at`. V2 fails (never closes).
- M4: end the Process at the length wake instead of parting. V2 fails (immediate restart).
- M5: forget to store `closes_at` and recompute it from configuration on resume, with a changed section. V3 fails.
- M6: remove `end-conversation` from `DECIDED_BY_NAME`. V4 fails (rule draws farewells).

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

#### B2 · `feat(cognition): no consult on a line from someone I have parted from, or on a repeated line after four`

- **Implementation.**
  - [ ] `repeats.py`: `normal`, ported, plus a shared vector file read by a test here and by a test of
    `loop_share.py` on the experiments branch (the vector file is copied with its SHA-256 recorded).
  - [ ] `detect` gains the G4 and G5 filters, from store and observation.
  - [ ] Log counters `suppressed_closed` and `suppressed_repeat`.
- **Validation.**
  - [ ] Unit: G5 vectors (alternation A, B, A, B from the third line on; a new line resets; fewer than 4 lines never
    suppresses).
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

#### B3 · `test(gate): luna polite-loop scenario` (Gate 1, real LLM; spend per Q-CC-9)

- **Implementation.**
  - [ ] Two luna seats placed together in a small world, 2 world hours, lockstep.
- **Validation.**
  - [ ] `loop_share.py` `norm_share` ≤ 0.10 for LM speakers.
  - [ ] `length` closings ≤ 5 %.
  - [ ] At least one `farewell` or `silence` closing.
  - [ ] Calls and US$ recorded in the spend ledger.
  - Classify as PASS, FAIL or INCONCLUSIVE.

**CC-b integration checkpoint.** The scripted polite loop costs at most 5 consults per encounter and is closed by the
world. The luna gate passes the pre-registered loop bound.

### 9.3 Test ownership (test rules §26)

| Layer | Owns |
| --- | --- |
| Static | clippy, rustfmt, ruff, pyright. Schema goldens (base schema unchanged) |
| Unit (Rust) | closing decision in `closing.rs`. The v1 decode vector |
| Integration (Rust, real save) | farewell, length, parting, offer/dispatch agreement, restart in both phases, the polite-loop controller (CC-a V1–V5) |
| Unit (Python) | repeat normal form and window vectors; the G4/G5 filters on fixtures; memory wording |
| Gate 2 (real lifecycle, no LLM) | lockstep `mineworld run --cognition` with the scripted polite-loop backend, including resume (B2) |
| Gate 1 (real LLM) | luna polite-loop scenario (B3). Its spend is gated by Q-CC-9 |
| CI impact | CC-a reaches `systems/conversation`, rule-controller, cognition memory, CLI goldens and baselines, so `ci_impact.py` selects those plus `fast`. The baseline keys move, so one long record. CC-b reaches `cognition/lm-controller` only. Neither is a `milestone` PR |

---

## 10. Out of scope, recorded

- Disclosing the conversation's situation to its participants (`CORE_CONCEPTS` §12.2 gap, §3). A follow-up for when a
  controller needs more than facts and offers.
- Per-line speech duration (Q-CC-1). Group conversations of more than two (the pack is pairwise).
- A conversation ending because one party walks out of range. Today it ends by silence after `gap`. Making "walking
  away" an immediate closing would need the pack to react to `presence` facts.
- A "people have other things to do" norm inside `conversation`. Routines, shifts and needs already pull people away:
  round 1's longest loop ended when Bob's routine moved him at 11:00. The LM prompt already shows "my day".

---

## 11. Operator questions (each with a recommendation)

| # | Question | Recommendation |
| --- | --- | --- |
| Q-CC-1 | Add per-line speaking time (words ÷ rate) now? The ruling gave it as an example | **No, keep it deferred.** It would amend `ARC-67` (embodied time is not world time), reopen action-duration's Q-AD-3, and not bound the loop: about 2 s of speech per line against a 30 s headless stride (Yuan et al. 2006) |
| Q-CC-2 | Default `longest_minutes`? | **45, on for every world, 0 disables.** It is Mastroianni et al.'s own ceiling on free conversation, above both studies' mean + 2 SD. Alternatives: 37 (Study 1 mean + 2 SD); off by default (no default realism) |
| Q-CC-2b | After a farewell or length closing, refuse talk between the pair until `gap` passes? | **Yes, reuse `gap`:** no new number, and it is the pack's own definition of a new conversation. Alternatives: no refusal (a closing is only a fact, and degenerate pairs restart at once); a separate `parted_minutes` (needs its own source, none found) |
| Q-CC-3 | Hosted, playable worlds use the same calendar-time cap (45 world min ≈ 3.75 wall min at 12×). Accept? | **Accept**, per `ARC-67`'s accepted limitation for `gap`. A world author may set `longest_minutes` higher or to 0 in content |
| Q-CC-4 | Should the research worlds narrow `longest_minutes` at workplaces, citing Whittaker et al. (infrequent interactants 219 s)? | **Not in this effort.** A content choice for each pre-registration, stated with its source. The framework default stays 45 |
| Q-CC-5 | LM no-re-consult rule: a repeat guard, a lexicon of phatic and closing words, or the model's own label? | **Repeat guard** (normal form, window 3, K = 4): deterministic, language-neutral, the same normal form as the pre-registered gate, and no extra call. A lexicon is English-only and hand-made. A self-label costs tokens and trusts the model that loops |
| Q-CC-6 | Remove "answer them" from the LM prompt (G2)? | **Yes.** It is the controller-side cause of the loop. The new wording states the options the world offers |
| Q-CC-7 | F3 (rule echo nesting): fix as a separate PR CC-c? | **Yes,** separate and after CC-a, so each golden re-record shows one cause |
| Q-CC-8 | F4 (whitespace padding): handle here? | **No.** Open a separate issue (about 0.2 % of spend). Candidates are in §8.2 |
| Q-CC-9 | Spend: CC-b's Gate 1, and a post-fix cost re-estimate session for experiments-2 | **CC-b Gate 1 ≤ US$0.30** from the exploratory allowance (US$0.97 of US$3.00 used). The cost re-estimate session belongs to the experiments-2 plan, under its own stop rule. This design PR spends US$0 |
| Q-CC-10 | One PR or two? | **Two:** CC-a (world norm), then CC-b (LM guard). CC-b can be built in parallel against CC-a's frozen contract, and merges after it |

---

## 12. Execution contract (draft; filled at freeze)

```text
PROJECT / PR:            research-use CC-a (world norm), then CC-b (LM guard); each its own fresh session
PRIMARY DESIGN DOC:      .structured-coding/plans/research-use/pr-conversation-closings.md
RELATED / BINDING DOCS:  CLAUDE.md; CORE_CONCEPTS §§10, 12; ENGINEERING_RULES; ENGINEERING_STANDARDS;
                         MODULE_SPEC §4.2; ARC-67, ARC-151, ARC-281, ARC-383; action-duration overall (D-AD-1)
IMPLEMENTATION BASE:     origin/main at freeze (CC-b: after CC-a merges, or CC-a's frozen contract for parallel work)
APPROVED SCOPE:          §9.1 (CC-a), §9.2 (CC-b)
FROZEN INVARIANTS:       conversation owns closings and parting; no kernel/contract/client/ARC-67 change; offers and
                         dispatch share one parted check; closes_at fixed at start and persisted; rule/motivated
                         decisions unchanged except where a cap closing is shown; the LM guard never changes what
                         the world allows; G5 computed from the store only
VALIDATION BUDGET:       unit/integration/static unrestricted; one long baseline record (heavy-job slot); Gate 1
                         per Q-CC-9 (unresolved until the operator answers)
ENDPOINT AUTHORITY:      implementation + local validation: unresolved until freeze
                         semantic commits / branch push / PR creation / CI repair: the standing grants of
                         CLAUDE.md §3.4 (operator, 2026-11-27), confirmed at freeze
                         merge: the primary per CLAUDE.md §3.4 grants; never the implementing session
POST-MERGE SYNC OWNER:   the primary coordinator (research-use overall and the experiments-2 plan)
STOP CONDITION:          PR READY FOR OPERATOR REVIEW: implementation + validation + PR + CI green on the exact head
```
