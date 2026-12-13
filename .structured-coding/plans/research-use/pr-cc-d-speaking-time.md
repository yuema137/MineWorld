# PR CC-d: a line takes speaking time — conversation length becomes a world rule

## DRAFT — ready for operator review, not frozen

**Lifecycle:** DRAFT, revision 2. Ready for the operator's answers to §10. Nothing in it authorises implementation.
Freezing it requires an operator-approved `DESIGN FROZEN` header and the execution contract (§11).

**Revision 2 (2026-12-13), after the red team's FAIL on r1** (`_reviews/834-20261213.md`). The core decisions stand.
This revision fixes R1–R8 and folds in N1–N6:

| Finding | Fix in r2 |
| --- | --- |
| R1, R2 | One integer counting rule written as pseudocode (§4.1). Script detection uses the Unicode Script property through `unicode-script`. Both crates go in one DEP, with pinned versions and a golden test of Unicode tables (§4.1.4) |
| R3 | Rates checked against the papers, with page and table (§4.1.2): English and Mandarin both conversational, from one study. Japanese is counted in morae, at a derived rate. Thai and other SA scripts are decided and their error stated |
| R4 | Worst case corrected to 75 s. Minimum rates set. The pack exports `max_line_duration(config)`, and the hosts' resume window reads it (§4.1.3, §4.4) |
| R5, R6 | Both farewell cases are in the floor table. A farewell takes effect at `max(now, the leaver's until)`. CC-a's length wake defers to a line in flight (§4.3) |
| R7 | Clients and agents read `until` from the disclosed `speaking` record and from the offer's availability. They never parse `Busy`'s detail. `clients/agent` is in scope (§4.4, c5) |
| R8 | The #807 D-SA-1 conflict is stated, with a recommendation, as Q-CCd-7 |
| Further points | LDL's sleep-during-a-line rule (Q-CCd-8). Whether CC-d lands before any confirmatory session (Q-CCd-9). Mutants M-8 … M-13, and a sharper M-6 |

**Effort:** `research-use`. This is one combined step and PR document, for one PR, CC-d. It is the only authority for
this work.

**Commissioned by:** the operator, 2026-12-13. #828's Q-RP-7 was ruled (A). The parent is
[`pr-research-parity.md`](pr-research-parity.md) (the "RP design"), which is frozen for RP-a and RP-b1. The order is
RP-a → RP-b1 → **CC-d** → RP-b2.

**Reverses:** Q-CC-1 ("no per-line speaking time", 2026-12-09, [`pr-conversation-closings.md`](pr-conversation-closings.md)),
and action-duration's §3.3, "no per-line speech duration" (§3).

**Base:** `origin/main @ 6901a0fb0`. Worktree `/Users/yuema137/mineworld-worktrees/design-cc-d`, branch
`docs/pr-design-cc-d-speaking-time`.

**Author:** the RP design session (a Claude Opus 5.5 subagent of the primary coordinator).

**Binding parents:**
- `CLAUDE.md` §1.1, and §4 rules 1, 2, 3, 7, 9, 10, 12, 15 and 16.
- `docs/CORE_CONCEPTS.md` §10 and §17.
- `docs/decisions/ARC-67.md`, as amended for walking by ARC-391.
- RP design §5.2 (reply consults) and §5.4 (RP-b2's precondition).
- CC-a and CC-b.
- `docs/REUSE_POLICY.md`.
- The memory rules *realism first*, *realistic defaults*, *tools first* and *all platforms*.

---

## 0. Short answer

- **Each line takes speaking time in world time.** For `talk`, and for a farewell with words:
  `d = max(1 s, ceil(Σ units ÷ rate))`.
  - The units are words, Han characters, kana morae or SA-script grapheme clusters, chosen by the Unicode script of
    each UAX #29 segment.
  - Each rate is a *conversational, elapsed-time* rate from cited measurements (§4.1).
- **The line is heard as it begins.** `spoke` is stated at the request's instant and carries `until`.
- **The speaker holds the floor until `until`.** A further line *by* them, or *to* them, is refused `Busy`. This
  applies to talk and to a farewell with words. A farewell without words is never refused, and takes effect at
  `max(now, the leaver's own until)`.
- **Silence is measured from the end of the last line.**
- **Every controller acts at the world's instant.**
  - In-process seats reply at `until`.
  - LM seats hold a reply until the observation's time reaches `until`.
  - Clients and the agent adapter grey `talk`, and queue a line, while the server discloses the person as speaking.
- **An honest limit:** rule people say about five short lines, so their conversations will last roughly 10–20 s.
  CC-d measures this. Whether a turn-continuation model is needed before RP-b2 is Q-CCd-5.

---

## 1. Audit (repository truth at `6901a0fb0`)

| Item | Today | Evidence |
| --- | --- | --- |
| A line | An instant. `talk` is validated and resolved at the intent's `issued_at`, and states `spoke { speaker, listener, utterance }` (schema 1) | `systems/conversation/src/action.rs:30-47`; `event.rs:153-200`; `system.rs:137-230` |
| Utterance | At most 480 bytes of UTF-8 | `utterance.rs:13, 37-40` |
| Conversation Process | Holds `first_line_at`, `last_line_at`, `lines`, `gap_s` and `closes_at`. The silence wake is at `last_line_at + gap + 1`. "Individual lines stay instants" | `process.rs:1-31, 92-181` |
| Continuation rule | `now − last heard (start) ≤ gap` | `closing.rs:252-285` |
| Configuration | Interaction-section `parameters` (`gap`, `range`, `remembered`, `forget_after_days`, `longest_minutes`, `part_after_length`) | `interactions.rs:1-40` |
| Offers | `talk` is offered with `with_target_available(bool)`. That is the mechanism behind CC-a's greyed "conversation closed" | `system.rs:335-366` |
| `Busy` | `Rejection::Busy { detail: Option<String> }`: diagnostic text only | `contracts/src/action.rs:217, 242` |
| Deferred facts | `WorldView::defer(at, emission)` | `kernel/src/view.rs:331` |
| 2D bubble | A fixed `events.bubble_seconds` of 6.0 | `clients/2d/scripts/scene/speech.gd:57` |
| 3D speech | `spoke` handled in the slice | `clients/3d-spike/scripts/slice/{slice_main.gd, slice_link.gd}` |
| Agent adapter | The MCP `act` tool, kind `say` | `clients/agent/src/mineworld_agent/player.py:585`; `mcp_server.py:658`; tests `test_play_say_in_reach.py`, `test_inbox.py` |
| Segmentation and script crates | Neither is in the workspace | `Cargo.lock` |
| Measured conversation length | 3 s mean at the 900 s pace and 179 s at 60 s. Both are artefacts of the cadence | RP §1.3; `evidence/research-parity/measurements-20261212.txt` |

---

## 2. Invariants

| Id | Invariant |
| --- | --- |
| INV-CCd-1 | A line's duration belongs to the conversation pack. It is a pure integer function of the utterance, the configured rates and the pinned Unicode tables. No host, client or controller supplies or changes it |
| INV-CCd-2 | The same world, seed and inputs give the same `spoke.until`, refusals and conversation extents in `run`, lockstep and the server, at every time scale and cadence |
| INV-CCd-3 | No rule reads the time scale |
| INV-CCd-4 | A refused line changes nothing. An accepted one reaches the same audience as today |
| INV-CCd-5 | Replay is byte-identical within a build. A save from before CC-d is refused by name (conversation `VERSION` bump, `spoke` schema 2). A Unicode-table change in a crate upgrade is a save-format event (§4.1.4) |

---

## 3. Reversal rationale

Q-CC-1 was deferred for two reasons, and neither holds any longer.

1. **"It would amend ARC-67."** ARC-391 has already withdrawn the "embodied" classification for walking, for the same
   reason that applies here: a duration owned by nobody becomes the host's. The RP audit measured conversations of 3 s
   at one cadence and 179 s at another, in the same world. After RP-b1 they shrink to seconds everywhere. That is
   consistent, but it describes people who speak instantly.
2. **"It would not bound the loop."** CC-d does not try to bound the loop; CC-a and CC-b still do that. CC-d defines
   what a conversation *is* in world time. RP-b2 needs that before it calibrates anything (RP review B1).

**Typing stays embodied.** A human composes at human speed, and a model thinks in wall time. *Saying* the line is what
becomes world time.

---

## 4. Design

### 4.1 Duration of a line (D-CCd-1)

#### 4.1.1 The counting rule (integers)

```text
for seg in unicode_segmentation::UnicodeSegmentation::split_word_bounds(utterance):   # UAX #29
    letters = [c in seg if c.is_alphanumeric()]               # General Category L* or N*
    if letters is empty: continue                             # spaces, punctuation, emoji-only
    script = unicode_script::UnicodeScript::script(letters[0])   # the Unicode Script property
    match script:
        Han                                  → han   += len(letters)        # 1 per ideograph (WB999 already splits them)
        Hiragana | Katakana                  → mora  += morae(seg)          # see below; a Katakana run is one segment (WB13)
        Thai | Lao | Khmer | Myanmar         → sa    += graphemes(seg) that contain a letter
                                                                            # SA scripts: UAX #29 has no dictionary,
                                                                            # so the segment is a run; marks attach
        _                                    → words += 1                   # Latin, Cyrillic, Greek, Hangul words, digits …
morae(seg)   = count of kana in seg, excluding the small kana that combine with the one before
               (ぁぃぅぇぉゃゅょゎ, ァィゥェォャュョヮ and ㇰ…ㇿ), and including っ/ッ and the prolonged mark ー
               (both are one mora each)
d_us         = words·60 000 000 ÷ wpm + han·60 000 000 ÷ han_pm + mora·60 000 000 ÷ mora_pm
               + sa·60 000 000 ÷ han_pm                    # u64, each term rounded up
d            = max(1, ceil(d_us ÷ 1 000 000)) seconds
```

Stated approximations (N1):
- **Digits are one word.** "350" is one unit, although it is spoken as three words.
- **Emoji-only and punctuation-only lines take the 1 s minimum.**
- **Han in Japanese text is counted at the Han rate,** because the Script property cannot tell kanji from hanzi. A
  kanji averages more than one mora, so Japanese text heavy in kanji comes out short.
- **SA scripts (Thai, Lao, Khmer, Myanmar) count one grapheme cluster per unit, at the Han character rate.** A Thai
  syllable is typically one to three grapheme clusters, so SA durations can be up to about 2× too long. ICU4X's
  `icu_segmenter` (dictionary and LSTM word segmentation) was considered and rejected for now. Its segmentation data
  is several megabytes, and it would produce words, not syllables, which would still need a syllable model. No bundled
  world uses an SA script. A world that does is the trigger to revisit this (Q-CCd-3).

#### 4.1.2 The rates (verified, 2026-12-13)

| Unit | Default | Source (read for this revision) | Kind |
| --- | --- | --- | --- |
| Word (`wpm`) | **193 words/min** | Yuan, Liberman & Cieri (2006), *Towards an integrated understanding of speaking rate in conversation*, Interspeech 2006, p. 3, Table 2: "English Fisher 193±0.71 wpm" (conversational telephone speech between strangers, LDC2004T19/S13, the WordWave part) | Conversational, words over elapsed time |
| Han character (`han_pm`) | **228 characters/min** (3.8/s) | The same paper, p. 3, Table 2: "Chinese Fisher 228±2.85 cpm" (HKUST Mandarin conversational telephone speech, LDC2005T32/S15; characters, because that corpus is not word-segmented, p. 3 §3) | Conversational, the same method and the same kind of corpus as the English rate |
| Kana mora (`mora_pm`) | **345 morae/min** (5.75/s), derived | 228 × 7.84 ÷ 5.18. The ratio of Japanese to Mandarin syllable rate is from Pellegrino, Coupé & Marsico (2011), *A cross-language perspective on speech information rate*, Language 87(3):539–558, p. 544, Table 1: Japanese 7.84 (±0.09), Mandarin 5.18 (±0.15) syllables/s. That is read speech from the MULTEXT corpus, with silences over 150 ms removed (p. 542), and Japanese units counted "according to language-specific rules" (p. 542), taken here as morae | Derived. The *ratio* comes from read speech; the *level* comes from Mandarin conversation |

- **Why these figures:**
  - English and Mandarin come from one study, one method (all words or characters divided by elapsed conversational
    time) and one kind of corpus (Fisher: telephone calls between strangers). Durations in the two scripts are
    therefore comparable, which answers R3(b).
  - The earlier 196 wpm figure (p. 2) is Switchboard. 193 (Table 2) is used to match the Chinese Fisher figure.
  - Pellegrino's 5.18 is read speech with pauses removed. It is used only as a ratio, never as a rate, which answers
    R3's warning about mixing kinds of speech.
- **What was not found:** a conversational, elapsed-time Japanese rate. The CSJ's 8.01 morae/s (NINJAL, *CSJ
  preliminary analyses* §6-1) is monologue, and its pause handling is unstated, so it is not used. The derived 5.75/s
  is labelled *derived* in the code comment and in the DEP.

#### 4.1.3 Bounds and the exported maximum (R4)

- **Configuration:** the conversation section's `parameters` accept `words_per_minute`, `han_per_minute` and
  `morae_per_minute`. They are world-level only, like `longest_minutes`: never per class or per region, because a
  line's length is not a social rule. Bounds are `wpm` 60 … 600, `han_pm` 60 … 900 and `mora_pm` 120 … 1 200. A value
  outside its bound is refused at assembly, naming the file and the key.
- **Worst case** (480 bytes, the 1 s minimum per line):
  - 240 one-letter words (`"a a …"`) at the default 193 wpm is **75 s**, or 240 s at the minimum 60 wpm;
  - 160 Han characters (3 bytes each) at 228/min is 43 s;
  - 160 morae at 345/min is 28 s;
  - 160 SA clusters at 228/min is 43 s.
- **`pub fn max_line_duration(params) -> SimDuration`** returns `ceil(max over unit classes of max_units(480 bytes) ÷
  rate)`, which is 75 s at the defaults and at most 240 s within the bounds. The pack exports it. Hosts read it for the
  reply-consult resume window (§4.4) and never use a constant.

#### 4.1.4 Reuse: one DEP for both crates

**Adopt `unicode-segmentation` (UAX #29) and `unicode-script` (the Script property).** Both are MIT/Apache-2.0, have no
runtime dependencies, are the de facto Rust crates for these tables, and stay behind one private function,
`conversation::utterance::units`.

**Rejected alternatives:**
- hand-written splitting and code-point ranges, which get ZWJ emoji, punctuation, mixed scripts and new scripts wrong;
- ICU4X, considered for both functions. Its `icu_segmenter` and `icu_properties` are correct but heavy (data
  providers, megabytes of segmentation data), and the rule only needs counts.

**Determinism:** both versions are pinned exactly (`=x.y.z` in `systems/conversation/Cargo.toml`, and in the
lockfile). `systems/conversation/tests/units_golden.rs` checks fixed vectors, one per script class plus mixed and edge
cases, against frozen counts. A crate upgrade that changes Unicode tables fails that test, and the DEP states that such
an upgrade is a save-format event: the conversation `VERSION` is bumped and the goldens are re-recorded.

### 4.2 Facts and state (D-CCd-2)

- **`spoke`** gains `until: WorldTime` (schema 2). It is stated at the request's instant `t`, with `until = t + d`,
  and stays audible to the place as today.
- **History entries** record `until`. The continuation rule becomes `now.saturating_since(last.until) ≤ gap`, using
  saturating arithmetic: a negative silence is zero (N2).
- **The Conversation Process:**
  - `last_line_at` is set to the line's `until`;
  - the silence wake is at `until + gap + 1`;
  - `closes_at` still counts from `first_line_at`; §4.3 covers what happens when it falls during a line.
- **`Speaking { until, listener }`** is a new component owned by conversation and written on the speaker at
  resolution.
  - It is *current* while `until > now`, where `now` is the intent's `issued_at`, or the instant of the wake or
    deferred fact.
  - It is overwritten by the speaker's next accepted line. No wake clears it.
  - `pub fn is_speaking(world, person, at) -> bool` is exported, like movement's `is_walking`.
- **Disclosure.**
  - `speaking { until }` is disclosed to whoever perceives the speaker. It is a new component type with schema
    version 1, which the observation contract allows: clients ignore component types they do not know.
  - Its readers are the LM situation, the 2D, 3D and agent clients, and the SDK models. Rule and motivated seats read
    `spoke.until` through `addressed`.
  - `talk` offered *to* a person who is speaking, or *by* a speaker whose own line is in flight, carries
    `with_target_available(false)`. That is the mechanism CC-a's "conversation closed" already uses.

### 4.3 The floor (D-CCd-3)

| Request at `t` | Condition | Answer |
| --- | --- | --- |
| `talk` by A | A is speaking (`A.until > t`) | `Busy` |
| `talk` to A by anyone | A is speaking | `Busy` |
| `talk` by C to B | B is listening to A, and B is not speaking | Accepted. Listening holds no floor (N4) |
| `end-conversation` **with** words, by A | A is speaking | `Busy`, as for `talk` (R5) |
| `end-conversation` **with** words, to A | A is speaking | `Busy` (R5) |
| `end-conversation` with words, otherwise | — | Accepted. The words take `d`, and the farewell takes effect at their `until` |
| `end-conversation` **without** words, by A | any | Accepted, never refused (CC-a D-10). It takes effect at `max(t, A.until)`: you finish your sentence, then leave (R6) |
| `walk-to`, `move` and everything else | any | Unchanged: people talk while walking. Sleep is Q-CCd-8 |

**"Takes effect at" (R6).** When the effective instant is after `t`, `conversation-ended { farewell }` is stated with
`WorldView::defer(effective, …)`, and the parting (CC-a's `parted`, `gap`) starts at the effective instant. Until then
the leaver is speaking, so the floor rules above already govern every line. When the listener B takes leave without
words while A is mid-line, B's own `Speaking` decides: if B is not speaking, the leave takes effect at `t`. A's line
was already heard at its start (Q-CCd-1).

**CC-a's length wake (R6).** At `closes_at`, if either party is speaking past `closes_at`, the wake reschedules itself
to the later `until`, so the line finishes and then the length closing applies. Otherwise it closes as today.

**`Busy` detail (R7).** The detail stays diagnostic text, for example "speaking until 25 230". No client, controller
or adapter parses it. They read `until` from the disclosed `speaking` record.

### 4.4 Controllers and clients act at the world's instant (D-CCd-4)

- **In-process seats.** `SeatModel::addressed` changes from `bool` to `Option<WorldTime>`, returning `until` of the
  addressing fact. Since `d ≥ 1 s`, `until ≥ h + 1` (N3).
  - Hosts schedule the reply consult at that instant.
  - **The resume window reads the pack's maximum.** On resume at `S`, the pending replies are the facts with
    `h ≥ S − max_line_duration(params)` whose `addressed` instant is `≥ S`. This amends RP-b1's internal trait and
    window (the RP-b1 session is informed by the coordinator). It is not a public contract.
- **LM seats.**
  - A decided reply is held until an observation's `at ≥ until` of the line it answers, by observation time and
    never wall time.
  - The stale-trigger rule (#821) drops a held reply when the conversation has ended, or when the seat has since
    decided a non-conversation act (an LDL `go` home, sleep).
  - The situation text says "Bob is still speaking" while the floor is held.
- **Players (2D and 3D).**
  - The client greys `talk` while the server discloses `speaking`, or offers `talk` unavailable. A line the player
    types meanwhile is queued and shown as "waiting".
  - It is sent when an observation re-offers `talk` as available. The client evaluates no floor rule; it reacts to
    server-disclosed availability. The server's `Busy` remains the authority and is rendered if it happens.
  - The bubble lasts `max(events.bubble_min_seconds, (until − at) ÷ time_scale)` wall seconds. This is a presentation
    setting with a default of 2.5, shared by the 2D client and the 3D slice under the same key. `bubble_seconds`
    becomes the fallback for a `spoke` without `until`, which only replays of old evidence produce (N5).
- **Agents (`clients/agent`, the MCP adapter).**
  - The `say` act returns at once with a structured result. If the observation discloses the target or the agent as
    speaking, the result is "still speaking until T", with T taken from the disclosure. A `Busy` refusal maps to the
    same wording.
  - The tool does not wait. The agent decides when to try again, as a human would.
  - Tests: `test_play_say_in_reach.py`, `test_inbox.py`, and a new floor case.

### 4.5 What it does to conversation length

`length ≈ Σ d(line) + Σ reply latency`. After CC-d the reply latency is 0 s for in-process seats, and a model's
consult time for LM seats (hosted, wall time × scale; in lockstep, the step grid).

Expected, and measured in c6:
- **rule:** 2–7-word lines of 1–3 s, about 5 lines, so **10–20 s**;
- **LM:** lines of 15–30 words, 5–10 s each, tens of lines, so **minutes**.

The natural reference is minutes to tens of minutes (the CC design's Mastroianni et al. 2021, Study 1, p99 53 min).
CC-d makes conversation length honest. It does not make rule people talkative (Q-CCd-5).

### 4.6 Ownership

| Concern | Owner |
| --- | --- |
| Line duration, the floor, `Speaking`, `spoke.until`, silence from the end, `max_line_duration` | `conversation` |
| When a seat is consulted to reply | The host adapter, from `addressed` (cognition) |
| Holding a decided reply | The LM controller, by observation time |
| Bubble duration; queueing a typed line until `talk` is re-offered | Clients and the agent adapter (presentation and transport only) |

The kernel, the contracts (`Busy` already exists), presence, movement and the server runtime are unchanged. The server
learns no conversation vocabulary.

---

## 5. Commit plan

Each commit tracks implementation, deterministic validation and LLM logic review separately, with evidence for each.

### c1 — records

- **Scope:**
  - `docs/decisions/ARC-393.md`: speaking time belongs to conversation, with §3's rationale. It notes the save break
    and lists the re-recorded goldens and fixture saves (N6).
  - Dated notes on ARC-67 item 2, on the CC design's Q-CC-1 (reversed), and on action-duration §3.3.
  - `docs/decisions/DEP-NN.md`: adopt `unicode-segmentation` and `unicode-script`, with exact versions, the rejected
    alternatives (including ICU4X), the stated limits, and the rule that a table upgrade is a save-format event.
- [ ] Implementation
- [ ] Validation: link check
- [ ] Review: terminology; the citations match §4.1.2 page by page

### c2 — the conversation pack

- **Scope:**
  - `utterance.rs`: `units`, `duration`, `max_line_duration`.
  - `component.rs`: `Speaking`, and history entries with `until`.
  - `event.rs`: `Spoke` schema 2.
  - A new `floor.rs`: the floor table and `is_speaking`.
  - `system.rs`: validate calls `floor.rs`; resolve writes `until`, `Speaking` and deferred farewells.
  - `closing.rs` and `process.rs`: silence counted from `until`, and the length wake deferring to a line in flight.
  - `interactions.rs`: the three rate parameters.
  - A `VERSION` bump. The pinned dependencies.
- [ ] Implementation
- [ ] Validation:
  - `systems/conversation/tests/units_golden.rs`, with fixed vectors and frozen counts:
    - English; Chinese; Hiragana with small kana and っ; a Katakana run with ー; Thai (grapheme clusters); Hangul;
    - digits; emoji-only; punctuation-only; mixed scripts;
    - the 480-byte worst case of each class.
  - `systems/conversation/tests/speaking.rs`:
    - (i) durations equal the formula, including the 1 s minimum and `ceil`;
    - (ii) the speaker's next line is `Busy` at `until − 1` and accepted at exactly `until`;
    - (iii) B to A mid-line is `Busy`; C to B while B listens is accepted;
    - (iv) a silence of `gap` from `until` continues, and `gap + 1` starts anew;
    - (v) a wordless farewell mid-line is accepted, and `conversation-ended` lands at `until`, with parting from then;
    - (v-b) a worded farewell by or to a speaker mid-line is `Busy`; otherwise it takes `d` and ends at its `until`;
    - (vi) `last_line_at = until`;
    - (vii) the length wake falling during a line defers to `until`;
    - (viii) save, resume and replay are identical across a deferred farewell;
    - (ix) a pre-CC-d save is refused by name;
    - (x) `max_line_duration` is 75 s at the defaults and 240 s at the minimum `wpm`;
    - bad rate values are refused at assembly.
  - The CC-a tests and `wake_at` mutation tests are migrated to the new reference instant (`until`), with their
    meaning kept, not just re-recorded.
- [ ] Review: `system.rs` stays at or below about 650 lines; the floor is in its own module.

### c3 — hosts and in-process seat models reply at `until`

- **Scope:** `cognition/decision` (`addressed` returns `Option<WorldTime>`), `cognition/rule-controller`,
  `cognition/motivated`, `tools/cli/src/run.rs` (the reply schedule; the resume window from `max_line_duration`),
  `tools/cli/src/hosted.rs`.
- [ ] Validation:
  - A rule seat addressed by a 3 s line replies at `t + 3`, in `run` and in the hosted test clock at scales 1 and 12.
  - Kill and resume at every instant from `t` to `t + max_line_duration` around the longest *configured* line give the
    same history.
  - RP-b1's 60 s vs 900 s invariance test still passes.

### c4 — LM controller

- **Scope:** `cognition/lm-controller/src/mineworld_cognition/controller/{seat.py, lockstep.py, situation.py, triggers.py}`.
- [ ] Validation:
  - A lockstep day from a recorded cassette is reproduced twice.
  - The hosted seat holds a reply until `at ≥ until`, with a fake wall clock at scale 12.
  - A held reply is dropped when the conversation ends, or when the seat chose `go` or sleep.

### c5 — clients and the agent adapter

- **Scope:**
  - The 2D client: `scene/speech.gd` (bubble), and the chat send path (greying and the queue, driven by observations).
  - The 3D slice: `slice_main.gd` and `slice_link.gd`, under the same setting key.
  - `clients/agent`: `player.py` `say`, the MCP tool's result wording, and the tests.
  - Locale strings: "still speaking", "waiting".
- [ ] Validation:
  - Godot headless checks on macOS, Linux and Windows:
    - the bubble lasts `max(min, (until − at) ÷ scale)` ±1 frame;
    - the queued line is sent only after an observation re-offers `talk`;
    - no client code compares `until` with a clock in order to decide sending.
  - `tools/cli/tests/ac13_semantic_parity.rs`.
  - The agent tests: `pytest clients/agent/tests`.

### c6 — goldens and measurements

- **Re-recorded (N6):**
  - the decision summaries (`tools/cli/tests/fixtures/decisions/*`), the posture-life summaries and the CC-a fixtures;
  - the agent and observation fixtures that contain `spoke`;
  - the refusal names of the legacy-save tests (`pre-n2-market-town`, `pre-fe-save`): each test still asserts "refused
    by name, save untouched".
- **Measurements** (free; evidence in `evidence/cc-d/`):
  - Market Town, rule and motivated, seeds 1–5, 7 days, pace 60 and pace 900 (with RP-b1 in place):
    - the distribution of line duration;
    - conversation length (mean, median, p90);
    - **lines per conversation, by model** (the input to Q-CCd-5);
    - talk share, without `daylife.py`'s 60 s floor per conversation;
    - `Busy` refusals per 1 000 lines, by requester kind.
  - One LM lockstep session from a cassette: the same metrics.
- **Acceptance:**
  - durations match the formula exactly;
  - conversation length meets RP-b1's 60/900 relation;
  - in-process seats get zero `Busy` (their replies are scheduled at `until`);
  - rule lengths are reported against §4.5 and against Mastroianni's distribution.

---

## 6. Mutants

| Mutant | Must fail |
| --- | --- |
| M-1: `until = t` (no duration) | `speaking.rs` (i), (ii) |
| M-2: the gap measured from the line's start | (iv) |
| M-3: no floor check for a line *to* the speaker | (iii) |
| M-4: the reply consult at `h + 1`, ignoring `until` | c3's "replies at `t + 3`" test |
| M-5: the LM hold on wall time | c4's scale-12 test with a fake wall clock |
| M-6: the time scale applied at a named site. The sites are (a) `utterance::duration` multiplied by the scale; (b) the host reply schedule computing `h + d × scale`; (c) the client bubble *not* dividing by the scale | (a) and (b): the AC13-style parity case (`run` vs the hosted runtime at scales 1 and 12, the same `until` and reply instants). (c): the bubble check at scale 12 |
| M-7: a whitespace word count (a Chinese line as 1 word) | `units_golden.rs`, Chinese |
| M-8: the floor boundary `>=` instead of `>` | (ii), at exactly `until` |
| M-9: a wordless farewell refused mid-line | (v) |
| M-10: a worded farewell not subject to the floor, or taking no time | (v-b) |
| M-11: the 1 s minimum dropped, or `floor` used instead of `ceil` | (i); `units_golden.rs` emoji-only |
| M-12: the resume window as a constant (31 s) | c3's kill-and-resume across the longest configured line (75 s) |
| M-13: Katakana counted as one unit per run, or Thai counted per code point | `units_golden.rs`, Katakana and Thai |

---

## 7. Interactions

| Work | Interaction |
| --- | --- |
| RP-a | Disjoint. CC-d is based on it |
| RP-b1 (being implemented on `impl/rp-b1-cadence`) | A prerequisite. CC-d amends `addressed` (from bool to an instant) and the resume window (it reads `max_line_duration`). The RP-b1 session is told by the coordinator so that it keeps the trait easy to extend. RP-b1 itself is unchanged |
| RP-b2 | CC-d is its precondition |
| CC-a / CC-b (#819) | Closings, parting and the guard keep their meaning. Silence, parting and the length wake are now anchored on `until` (§4.3). CC-b counts lines, so its threshold of 4 lines holds |
| #825 LDL | `spoken_to` is unchanged. A held reply is dropped by the stale rule when the seat chose `go` home or sleep (c4). Sleep during a line is Q-CCd-8 |
| #807 scheduled acts | **Conflict (R8).** D-SA-1 makes a refused act final: it is not retried within its window, and it is reported (`pr-scheduled-acts.md` l.157, l.297, l.307; mutants 6/6b). A scheduled `talk` that meets the floor is therefore lost, reported `refused busy`. See Q-CCd-7 |
| #816 MSG-a | Letters are not speech. Unaffected |
| `research/experiments-2` preregistrations | CC-d changes conversation length, `spoke` (schema 2) and the silence rule. These are measures and properties of the luna preregistrations' treatment worlds. See Q-CCd-9 |

---

## 8. Risks

| Risk | Mitigation |
| --- | --- |
| Players find the floor irritating | The line is queued and sent when re-offered. Lines last seconds at scale 1 |
| Rule conversations stay seconds long | Stated, measured, and handled by Q-CCd-5 |
| Japanese and SA durations are approximate | The derivation and the error are stated. Per-world overrides exist. ICU4X is the recorded path |
| A Unicode table changes on a crate upgrade | Exact pins, the golden vectors, and the upgrade treated as a save-format event |
| A 75 s worst-case line blocks a reply | Realistic for 240 words. A wordless farewell is never blocked |

---

## 9. One PR

CC-d is one PR of about 6 commits. One pack owns the rule. The host, controller, client and adapter changes each follow
from it and are small.

---

## 10. Operator questions (each with a recommendation)

| Id | Question | Recommendation |
| --- | --- | --- |
| Q-CCd-1 | When a line is heard: at its start with `until` (A), or at its end (B) | **(A).** A listener knows the whole line at `t`, including one who walks out mid-line. That is accepted as a discrete-simulation approximation |
| Q-CCd-2 | Interruptions: none now, refused `Busy` (A); allow overlap (B); a separate `interrupt` act later (C) | **(A) now, (C) if a world needs it** |
| Q-CCd-3 | Rates and scripts: conversational 193 wpm and 228 Han characters/min (Yuan et al. 2006, Table 2); kana morae at a derived 345/min; SA scripts as grapheme clusters at the Han rate (up to about 2× long); per-world overrides within bounds | **Accept as in §4.1.** ICU4X is revisited when a world uses an SA script |
| Q-CCd-4 | Adopt `unicode-segmentation` and `unicode-script`, pinned, with golden vectors | **Yes** (§4.1.4) |
| Q-CCd-5 | Rule conversations are expected to last 10–20 s, so RP-b2's plausibility check would probably fail for `rule` | **Decide at RP-b2's design, using c6's numbers** (lines per conversation by model): either a turn-continuation model for `rule` as its own PR, or calibrate only motivated and LM seats |
| Q-CCd-6 | Players' and agents' lines while the floor is held: queued on the client or adapter, sent when `talk` is re-offered, with the server refusing a premature line (A); or queued by the server (B) | **(A).** Server-disclosed availability drives it, so no client evaluates a rule |
| Q-CCd-7 | #807 D-SA-1 versus the floor: keep "a refused act is final" for `Busy` as well (A); or make `Busy` alone retryable within the act's window (B), which changes #807's frozen rule | **(A).** A scheduled act is a deliberate one-shot. `Busy` is reported per act, and c6 counts it. The expected rate is near zero, because banded scheduled acts are notices and job acts rather than talk, and a scheduled `talk` collides only when someone speaks to that seat in the same seconds. Revisit with (B) only if the counts are not near zero |
| Q-CCd-8 | Sleep during one's own line: `sleep` and `sleep-until` refused `Busy` while `is_speaking` (sleep's validate reads conversation's exported function, a declared dependency of `sleep` on `conversation`) (A); or no world rule, with controllers and the stale-trigger rule avoiding it (B) | **(A), for sleep only.** Falling asleep mid-sentence is not realistic, and a player's or LM's sleep request mid-line should get the world's answer. Walking, doors and other acts stay allowed |
| Q-CCd-9 | Does CC-d land before any confirmatory luna session that measures conversation length, closings or relay? | **Yes, as a rule for the experiments lane.** No confirmatory session on conversation-length measures runs before CC-d merges. A session that must run earlier carries a dated preregistration amendment naming the pre-CC-d build. Exploratory sessions are unaffected |

---

## 11. Execution contract (to fill at freeze)

| Item | Value |
| --- | --- |
| Base | `origin/main` after RP-b1 merges |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-cc-d`, `impl/cc-d-speaking-time` |
| Owner | One implementer subagent. The red team reviews the PR |
| Local validation | Crate-scoped per commit. Heavy runs through `cast-slots/with-slot.sh`. No local full-workspace runs (R-LOAD-1) |
| CI | Impact-selected. Client jobs on macOS, Linux and Windows. No `milestone` label |
| Spending | None. LM checks use recorded cassettes |
| Stop conditions | A rule reading the time scale; a server change that names conversation vocabulary; RP-b1's invariance failing after c3; a golden Unicode vector changing without a version bump |
| Merge | By the primary under the 2026-11-27 grants: CI green on the exact head, red-team review passed, a planted mutant caught. The save break is logged |

---

## 12. Progress

- [x] Audit (§1).
- [x] Red-team review r1 (`_reviews/834-20261213.md`): FAIL. Revision 2 addresses R1–R8 and N1–N6.
- [x] Rates verified against the papers (§4.1.2), 2026-12-13.
- [ ] Operator answers to §10.
- [ ] Red-team re-review of r2.
- [ ] `DESIGN FROZEN`.
