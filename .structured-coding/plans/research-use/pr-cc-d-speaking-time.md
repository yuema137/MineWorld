# PR CC-d: a line takes speaking time — conversation length becomes a world rule

## DESIGN FROZEN

**Design revision:** r3. It is r2 (head `14b805203`), which passed the red team's re-review with nits
(`_reviews/834-20261213.md`, "Re-review of r2"), plus C1, C2 and the nits N-r2-1 … N-r2-7, and mutants M-14 and M-15
folded in.

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议，复审通过即定稿"
("everything as recommended; freeze once the re-review passes"). Every question of §10 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-CCd-1 | (A). A line is heard at its start; `spoke` carries `until` |
| Q-CCd-2 | (A) now: no interruptions, refused `Busy`. (C), a separate `interrupt` act, if a world needs it |
| Q-CCd-3 | Accepted: 193 wpm, 228 Han characters/min and a derived 345 morae/min. SA scripts are counted as grapheme clusters at the Han rate. Per-world overrides within bounds |
| Q-CCd-4 | Adopt `unicode-segmentation` and `unicode-script`, pinned, with golden vectors |
| Q-CCd-5 | Decided at RP-b2's design, from c6's lines per conversation by model |
| Q-CCd-6 | (A). The client or adapter queues the line and sends it when `talk` is re-offered. The server refuses a premature line and never queues |
| Q-CCd-7 | (A). #807 D-SA-1 stands: a scheduled act refused `Busy` is final and reported. Revisit only if c6's counts are not near zero |
| Q-CCd-8 | (A). `sleep` and `sleep-until` are refused `Busy` while the person is speaking. `conversation` stays optional for `sleep` (C2, §4.3) |
| Q-CCd-9 | Yes. No confirmatory session on conversation-length measures runs before CC-d merges. A session that must run earlier carries a dated preregistration amendment naming the pre-CC-d build |

**Implementation base:** `origin/main` after RP-b1 merges. CC-d amends RP-b1's `addressed` and its resume window, so
**CC-d merges after RP-b1**. The exact base is recorded in the handoff.
**Execution contract:** §11.
**Lifecycle:** FROZEN. Scope, invariants and acceptance are frozen. Progress, evidence and bounded discoveries stay
writable.

**Revision 3 (2026-12-13), after the r2 re-review (PASS-WITH-NITS):**
- **C1.** `Speaking` is a component that the conversation Process's wake at `until` *removes*. It is therefore
  disclosed exactly while the person is speaking, and no reader compares a time (§4.2).
  - Clients grey `talk` from the offer's availability alone.
  - A test checks that the record has disappeared from the first observation at or after `until`.
- **C2.** Sleep reads conversation's `Speaking` through the published type only, as it already reads `spoke` (ARC-28).
  It declares no system dependency, so a world with `sleep` and without `conversation` composes. In such a world the
  table does not exist and the check answers "not speaking". A removability test covers this (§4.3).
- **N-r2-1 … N-r2-7:** proceedings page numbers; the elapsed-time rate includes pauses; morae are an assumption; the
  kana edge cases via `Script_Extensions`, and Hangul as a stated approximation; the length wake defers only for a line
  inside this conversation, and at most once; a pending farewell is a Process state, so a conversation that has already
  ended makes it a no-op; the §0 wording.
- **Mutants:** M-14 (a stale `speaking` disclosed) and M-15 (a pending farewell after the conversation has ended).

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
  - Clients and the agent adapter grey `talk`, and queue a line, while the server offers `talk` unavailable.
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
    scx = unicode_script::UnicodeScript::script_extension(letters[0])  # Script_Extensions, not Script:
                                                              # ー (U+30FC, Script=Common) and the iteration
                                                              # marks ゝゞヽヾ carry {Hira, Kana}; 々 carries Han
    match:
        scx contains Hiragana or Katakana    → mora  += morae(seg)          # see below; a Katakana run is one segment (WB13);
                                                                            # after Hiragana, ー is its own segment ("すごーい" = 4)
        scx contains Han                     → han   += len(letters)        # 1 per ideograph (WB999 already splits them)
        Thai | Lao | Khmer | Myanmar         → sa    += graphemes(seg) that contain a letter
                                                                            # SA scripts: UAX #29 has no dictionary,
                                                                            # so the segment is a run; marks attach
        _                                    → words += 1                   # Latin, Cyrillic, Greek, Hangul words, digits …
morae(seg)   = count of the letters in seg whose scx contains Hiragana or Katakana, excluding the small kana that
               combine with the one before (ぁぃぅぇぉゃゅょゎ, ァィゥェォャュョヮ and ㇰ…ㇿ), and including
               っ/ッ, the prolonged mark ー and the iteration marks (each one mora)
d_us         = words·60 000 000 ÷ wpm + han·60 000 000 ÷ han_pm + mora·60 000 000 ÷ mora_pm
               + sa·60 000 000 ÷ han_pm                    # u64, each term rounded up
d            = max(1, ceil(d_us ÷ 1 000 000)) seconds
```

Stated approximations (N1):
- **Digits are one word.** "350" is one unit, although it is spoken as three words.
- **Emoji-only and punctuation-only lines take the 1 s minimum.**
- **Han in Japanese text is counted at the Han rate,** because the Script property cannot tell kanji from hanzi. A
  kanji averages more than one mora, so Japanese text heavy in kanji comes out short.
- **A Hangul eojeol (a space-separated word) is one word,** although it is two or three syllables. Korean comes out
  roughly as English words do, which is an approximation (N-r2-4).
- **Pellegrino's Japanese units are taken to be morae** (N-r2-3). If they were syllables, the derived mora rate is too
  low, and kana durations come out up to about 1.2× too long.
- **SA scripts (Thai, Lao, Khmer, Myanmar) count one grapheme cluster per unit, at the Han character rate.** A Thai
  syllable is typically one to three grapheme clusters, so SA durations can be up to about 2× too long. ICU4X's
  `icu_segmenter` (dictionary and LSTM word segmentation) was considered and rejected for now. Its segmentation data
  is several megabytes, and it would produce words, not syllables, which would still need a syllable model. No bundled
  world uses an SA script. A world that does is the trigger to revisit this (Q-CCd-3).

#### 4.1.2 The rates (verified, 2026-12-13)

| Unit | Default | Source (read for this revision) | Kind |
| --- | --- | --- | --- |
| Word (`wpm`) | **193 words/min** | Yuan, Liberman & Cieri (2006), *Towards an integrated understanding of speaking rate in conversation*, Interspeech 2006, p. 543, Table 2: "English Fisher 193±0.71 wpm" (conversational telephone speech between strangers, LDC2004T19/S13, the WordWave part) | Conversational, words over elapsed time |
| Han character (`han_pm`) | **228 characters/min** (3.8/s) | The same paper, p. 543, Table 2: "Chinese Fisher 228±2.85 cpm" (HKUST Mandarin conversational telephone speech, LDC2005T32/S15; characters, because that corpus is not word-segmented, p. 543 §3) | Conversational, the same method and the same kind of corpus as the English rate |
| Kana mora (`mora_pm`) | **345 morae/min** (5.75/s), derived | 228 × 7.84 ÷ 5.18. The ratio of Japanese to Mandarin syllable rate is from Pellegrino, Coupé & Marsico (2011), *A cross-language perspective on speech information rate*, Language 87(3):539–558, p. 544, Table 1: Japanese 7.84 (±0.09), Mandarin 5.18 (±0.15) syllables/s. That is read speech from the MULTEXT corpus, with silences over 150 ms removed (p. 542), and Japanese units counted "according to language-specific rules" (p. 542), taken here as morae | Derived. The *ratio* comes from read speech; the *level* comes from Mandarin conversation |

- **Why these figures:**
  - English and Mandarin come from one study, one method (all words or characters divided by elapsed conversational
    time) and one kind of corpus (Fisher: telephone calls between strangers). Durations in the two scripts are
    therefore comparable, which answers R3(b).
  - The earlier 196 wpm figure (p. 542) is Switchboard. 193 (Table 2) is used to match the Chinese Fisher figure.
  - **These are elapsed-time rates** (N-r2-2): both speakers' words divided by the whole call. They therefore already
    include pauses and turn gaps, and are slightly inflated by overlap. The within-speech "net" rate is 236 wpm on
    Switchboard (p. 542). The elapsed-time rate is the one wanted here, because a line's world-time extent includes
    its pauses. It also means no separate turn-gap term is added.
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
- **`Speaking { until, listener }`** is a new component owned by conversation. It is written on the speaker at
  resolution and **removed by the pair's Conversation Process wake at `until`** (C1).
  - The Process's expected end becomes the earliest of: the speaker's `until`, a pending farewell (§4.3), the silence
    wake, and `closes_at`.
  - The kernel fires every wake due at an instant before it admits a request at that instant (`process.rs:24-28`). So
    a request at exactly `until` already finds the component gone.
  - The component's presence *is* the floor. No reader compares a time with a clock, and `PerceptionProvider`, which
    has no instant, needs none.
  - Every line starts or continues a Process for its pair (`closing.rs`), so a Process always exists to clear it. A
    speaker's next line can only be accepted after the clear, so at most one `Speaking` exists per person.
  - `pub fn is_speaking(world, person) -> bool` (the component is present) is exported, like movement's `is_walking`.
    In a world without `conversation` the table does not exist, and it answers `false` (`ComponentStore::get` →
    `None`).
- **Disclosure.**
  - `speaking { until }` is disclosed to whoever perceives the speaker, exactly while the component exists. It
    disappears from the first observation at or after `until` (C1).
  - It is a new component type with schema version 1, which the observation contract allows: clients ignore component
    types they do not know.
  - Readers use `until` only for wording ("still speaking until T"), never to decide anything.
  - Its readers are the LM situation, the 2D, 3D and agent clients, and the SDK models. Rule and motivated seats read
    `spoke.until` through `addressed`.
  - `talk` offered *to* a person who is speaking, or *by* a speaker whose own line is in flight, carries
    `with_target_available(false)`. That is the mechanism CC-a's "conversation closed" already uses.

### 4.3 The floor (D-CCd-3)

| Request at `t` | Condition | Answer |
| --- | --- | --- |
| `talk` by A | A is speaking (A's `Speaking` exists) | `Busy` |
| `talk` to A by anyone | A is speaking | `Busy` |
| `talk` by C to B | B is listening to A, and B is not speaking | Accepted. Listening holds no floor (N4) |
| `end-conversation` **with** words, by A | A is speaking | `Busy`, as for `talk` (R5) |
| `end-conversation` **with** words, to A | A is speaking | `Busy` (R5) |
| `end-conversation` with words, otherwise | — | Accepted. The words take `d`, and the farewell takes effect at their `until` |
| `end-conversation` **without** words, by A | any | Accepted, never refused (CC-a D-10). It takes effect at `max(t, A.until)`: you finish your sentence, then leave (R6) |
| `sleep`, `sleep-until` by A | A is speaking | `Busy` (Q-CCd-8 (A); see "Sleep" below) |
| `walk-to`, `move` and everything else | any | Unchanged: people talk while walking |

**"Takes effect at" (R6, N-r2-6).**
- When the effective instant `e` is after `t`, the farewell is recorded as Process state, not as a deferred fact. The
  pair's Conversation Process state gains `leaving { by, at: e }` and its wake moves to `e`.
- At that wake, the Process ends with `conversation-ended { farewell { by } }`, and parting (CC-a's `parted`, `gap`)
  starts at `e`.
- **The guard is structural.** If the conversation has already ended before `e` (the other party took leave first,
  the length closing fired, or silence), the Process is no longer running. The kernel ignores a wake left behind by an
  ended Process (`kernel/src/system.rs:575-577`), so the pending farewell is a no-op and there is never a second end.
- Two pending farewells: the earlier `e` ends the conversation, and the later one is ignored.
- `WorldView::defer` is **not** used for this, because a deferred fact is stated unconditionally.
- Until `e` the leaver is speaking, so the floor rules above govern every line.
- When the listener B takes leave without words while A is mid-line, B's own `Speaking` decides: if B is not speaking,
  the leave takes effect at `t`. A's line was already heard at its start (Q-CCd-1).

**CC-a's length wake (R6, N-r2-5).** At `closes_at`:
- if a line *of this conversation* is in flight (a party's `Speaking.listener` is the other party), the wake
  reschedules itself **once**, to that line's `until`, and the length closing then applies regardless;
- a line to a third party never defers it;
- otherwise it closes as today.

**Sleep (Q-CCd-8 (A), C2).**
- `sleep`'s validate refuses `sleep` and `sleep-until` with `Busy` while `mineworld_conversation::is_speaking(world,
  person)`.
- The `sleep` crate already depends on `mineworld-conversation` for types only, with no system dependency
  (`systems/sleep/Cargo.toml`: "Types only: conversation's `spoke`, heard with no system dependency (ARC-28)").
  Reading the published `Speaking` type through `is_speaking` stays within that: sleep's declaration gains **no**
  `depending_on(conversation)`.
- In a world that composes `sleep` without `conversation`, the `Speaking` table is never declared, so `is_speaking`
  answers `false` and sleep behaves exactly as today.
- **Test:** `systems/sleep/tests/without_conversation.rs` composes a world with presence, sleep and no conversation.
  It must assemble, and a `sleep` there is accepted. A second case, with conversation, refuses `sleep` mid-line and
  accepts it at `until`.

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
  - The client greys `talk` from the offer's availability alone (`with_target_available(false)`). It uses the disclosed
    `speaking { until }` only for the wording "still speaking until T" (C1). A line the player types meanwhile is
    queued and shown as "waiting".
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
  - `system.rs`: validate calls `floor.rs`; resolve writes `until`, `Speaking` and a pending farewell (`leaving`); the
    Process wake removes `Speaking` at `until`, ends a pending farewell, and applies the length wake's single
    deferral.
  - `systems/sleep`: the `Busy` check through `is_speaking`, with no new system dependency, and
    `tests/without_conversation.rs` (C2).
  - `closing.rs` and `process.rs`: silence counted from `until`, and the length wake deferring to a line in flight.
  - `interactions.rs`: the three rate parameters.
  - A `VERSION` bump. The pinned dependencies.
- [ ] Implementation
- [ ] Validation:
  - `systems/conversation/tests/units_golden.rs`, with fixed vectors and frozen counts:
    - English; Chinese; Hiragana with small kana and っ; a Katakana run with ー; "すごーい" (= 4 morae); the
      iteration marks ゝ and 々; Thai (grapheme clusters); a Hangul eojeol (= 1 word);
    - digits; emoji-only; punctuation-only; mixed scripts;
    - the 480-byte worst case of each class.
  - `systems/conversation/tests/speaking.rs`:
    - (i) durations equal the formula, including the 1 s minimum and `ceil`;
    - (ii) the speaker's next line is `Busy` at `until − 1` and accepted at exactly `until`;
    - (iii) B to A mid-line is `Busy`; C to B while B listens is accepted;
    - (iv) a silence of `gap` from `until` continues, and `gap + 1` starts anew;
    - (v) a wordless farewell mid-line is accepted, and `conversation-ended` lands at `until`, with parting from then;
    - (v-c) a pending farewell whose conversation has already ended (the other party left first; the length closing
      fired) states nothing at its instant: exactly one `conversation-ended` (N-r2-6);
    - (v-d) the length wake defers once, for a line inside this conversation only; a line to a third party does not
      defer it (N-r2-5);
    - (v-e) `speaking` is disclosed in the observation at `until − 1` and absent from the observation at `until`. The
      `talk` offer is unavailable at `until − 1` and available at `until` (C1);
    - (v-b) a worded farewell by or to a speaker mid-line is `Busy`; otherwise it takes `d` and ends at its `until`;
    - (vi) `last_line_at = until`;
    - (vii) the length wake falling during a line defers to `until`;
    - (viii) save, resume and replay are identical across a pending farewell and across a `Speaking` clear;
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
| M-8: the floor boundary off by one (the clear wake at `until + 1`, or a refusal at exactly `until`) | (ii), at exactly `until`; (v-e) |
| M-9: a wordless farewell refused mid-line | (v) |
| M-10: a worded farewell not subject to the floor, or taking no time | (v-b) |
| M-11: the 1 s minimum dropped, or `floor` used instead of `ceil` | (i); `units_golden.rs` emoji-only |
| M-12: the resume window as a constant (31 s) | c3's kill-and-resume across the longest configured line (75 s) |
| M-13: Katakana counted as one unit per run, Thai counted per code point, or ー classified by `Script` instead of `Script_Extensions` | `units_golden.rs`: Katakana, Thai, "すごーい" |
| M-14: a stale `speaking` still disclosed (the clear wake removed, or disclosure not tied to the component) | (v-e) |
| M-15: a pending farewell that ends a conversation which has already ended (implemented with `defer`) | (v-c) |
| M-16: sleep declares a system dependency on conversation, or `is_speaking` panics on a missing table | `systems/sleep/tests/without_conversation.rs` |

---

## 7. Interactions

| Work | Interaction |
| --- | --- |
| RP-a | Disjoint. CC-d is based on it |
| RP-b1 (being implemented on `impl/rp-b1-cadence`) | A prerequisite. CC-d amends `addressed` (from bool to an instant) and the resume window (it reads `max_line_duration`). The RP-b1 session is told by the coordinator so that it keeps the trait easy to extend. RP-b1 itself is unchanged |
| RP-b2 | CC-d is its precondition |
| CC-a / CC-b (#819) | Closings, parting and the guard keep their meaning. Silence, parting and the length wake are now anchored on `until` (§4.3). CC-b counts lines, so its threshold of 4 lines holds |
| #825 LDL | `spoken_to` is unchanged. A held reply is dropped by the stale rule when the seat chose `go` home or sleep (c4). Sleep during one's own line is refused `Busy` (Q-CCd-8 (A), §4.3), so LDL's `night` consult mid-line is answered `Busy` by the world and retried at a later trigger |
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

## 11. Execution contract (filled at freeze, 2026-12-13)

| Item | Value |
| --- | --- |
| Authorised scope | §4 and §5 (c1–c6), as frozen in r3 |
| Merge order | **After RP-b1.** CC-d changes RP-b1's `SeatModel::addressed` (from `bool` to `Option<WorldTime>`) and its resume window (which reads `max_line_duration`). It must not merge before RP-b1, and it rebases onto RP-b1's merged head. If RP-b1's merged trait or window differs from RP design §5.2, the difference is resolved in c3 and recorded as a bounded discovery |
| Base | `origin/main` after RP-b1 merges; the exact base commit goes in the handoff |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-cc-d`, `impl/cc-d-speaking-time`. A fresh implementation session; one worktree per branch, held by one session |
| Handoff | `.structured-coding/plans/research-use/handoff-cc-d.md` |
| Owner | One implementer subagent (Claude, Opus 5.5 preferred). The red-team lead reviews the PR |
| Commits | c1–c6, semantic. Each tracks implementation, deterministic validation and LLM review separately, with evidence |
| Local validation | Crate-scoped per commit (`cargo test -p mineworld-conversation -p mineworld-sleep`, the cognition crates, `pytest` for the LM controller and the agent client). Godot checks and the c6 measurements through `cast-slots/with-slot.sh`. No local full-workspace runs (R-LOAD-1) |
| CI | Impact-selected. Client jobs on macOS, Linux and Windows. No `milestone` label. Pushes are batched |
| Acceptance | §5 c2–c6 criteria; mutants M-1 … M-16 caught and recorded in the PR evidence |
| Goldens | Re-recorded only in c6 (and c2 for the conversation-pack fixtures), each with its reason. The save break is listed in ARC-393 |
| Spending | None. LM checks use recorded cassettes |
| Autonomous | Bounded discoveries: test migrations, refusal names in legacy-save tests, and file splits under the size triggers. Each is recorded |
| Stop and escalate | A rule reading the time scale; a server change that names conversation vocabulary; RP-b1's invariance failing after c3; a golden Unicode vector changing without a version bump; `sleep` needing a system dependency on `conversation`; a need to change #807's D-SA-1 |
| Merge | By the primary under the 2026-11-27 grants: CI green on the exact head, red-team review passed, the primary's review with a planted mutant caught. The save break is logged for the operator's milestone review |
| After merge | Update this document, the RP design's §5.7 (RP-b2 can be detailed now), `research-use/overall.md`, and the experiments lane (Q-CCd-9: confirmatory sessions may proceed on the new build) |

---

## 12. Progress

- [x] Audit (§1).
- [x] Red-team review r1 (`_reviews/834-20261213.md`): FAIL. Revision 2 addressed R1–R8 and N1–N6.
- [x] Rates verified against the papers (§4.1.2), 2026-12-13.
- [x] Red-team re-review of r2: PASS-WITH-NITS. Revision 3 folds in C1, C2, N-r2-1 … N-r2-7, M-14 and M-15 (and
  M-16 for C2).
- [x] Operator answers to §10 (2026-12-13; header).
- [x] `DESIGN FROZEN` (2026-12-13).
- [ ] CC-d implementation (fresh session, after RP-b1 merges, §11).

### 12.1 Implementation ledger (live)

**Session:** fresh implementation session, 2026-12-13, worktree `/Users/yuema137/mineworld-worktrees/impl-cc-d`, branch
`impl/cc-d-speaking-time`, base `origin/main @ aae810f1e`. Operator speed instruction (relayed): start the commits
independent of RP-b1 at once; c3 (`addressed` and the resume window) last, on RP-b1's branch.

| Commit | Implementation | Validation | Review |
| --- | --- | --- | --- |
| c1 records | [x] `docs/decisions/ARC-393.md`, `DEP-168.md`, `INDEX.md`; dated notes on `ARC-67` item 2, `pr-conversation-closings.md` Q-CC-1, `action-duration/overall.md` §3.3 | [ ] link check (with the PR) | [x] terminology fixed; rates and pages as §4.1.2 |
| c2 pack + sleep | [x] see below | [x] `cargo test -p mineworld-conversation -p mineworld-sleep`: 93 passed, 0 failed (`_evidence/cc-d/test-c2-5.log`); `cargo clippy … --all-targets -D warnings` (conversation, sleep, rule-controller, motivated) clean | [x] see below |

**c2, what was built.**
- `utterance.rs`: `units` (the §4.1.1 rule over `split_word_bounds` and `script_extension`), `Units`, `SpeakingRates`
  (`duration`, `duration_of`, `max_line_duration`). `interactions.rs`: `words_per_minute`, `han_per_minute`,
  `morae_per_minute` (bounds §4.1.3), each in `FIELD_ROLES` with no role, so an entry scoped by a role or a region is
  refused at load; `speaking_rates(world)`, `max_line_duration(world)`.
- `component.rs`: `Heard` gains `until` (history schema 2); `Speaking { until, listener }` (component `speaking`,
  schema 1). `event.rs`: `Spoke` gains `until` (schema 2).
- `floor.rs` (new): `is_speaking`, `speaking`, `may_say` (Busy), `leaves_at`.
- `process.rs`: state gains `floor` (who is saying the latest line, until `last_line_at`) and `leaving` (a pending
  farewell); `with_line(by, until, gap)`, `leaving`, `floor_cleared`.
- `closing.rs`: `wake_at` (earliest of the floor clearing, a pending farewell, silence after the line's end,
  `closes_at` deferred to a line of this conversation in flight); `keep_or_begin(…, until)`; `take_leave(…,
  line_until)` (pending farewell as Process state); `wake` handles every reason due at the instant in a fixed order;
  `clear_floor`; continuation `now − last.until ≤ gap`, saturating.
- `system.rs`: VERSION 8; declares and installs `Speaking`; validate's floor check after the list/parting and before
  space; resolve computes `until`, writes `Speaking` and states `spoke { until }` (`line`); react writes `until` into
  history; offers refuse `talk` `Busy` while either party speaks; discloses `speaking { until }` about a perceived
  speaker (no listener).
- `systems/sleep`: `may_sleep` step 7, `Busy` while `is_speaking`, after the place (6); the offer likewise. No system
  dependency added. `tests/without_conversation.rs` (support gains `compose_with`/`assemble_with`).
- Tests: `tests/units_golden.rs` (all §5 c2 vectors, both crates' `UNICODE_VERSION`, worst cases, the maximum),
  `tests/speaking.rs` ((i)–(viii), (x)). CC-a and older tests migrated (below).

**Bounded discoveries and deviations (c2).**
1. *`Rejection::Busy` has no detail.* Audit §1 said `Busy { detail: Option<String> }`; the contract
   (`contracts/src/action.rs:217`) has a unit `Busy`. The contracts are not changed (§4.6), so the refusal is plain
   `Busy`. Nothing parsed the detail anyway (R7); clients read `until` from the disclosed `speaking`. No behaviour
   changes.
2. *The talk offer is `refused(Busy)`, not `with_target_available(false)`.* §4.2 names the availability flag; with it,
   perception would report `TargetUnavailable` while dispatch answers `Busy`, breaking offer/dispatch agreement
   (the CC-a `refused_alike` invariant). `refused(Busy)` is reported before space, exactly where `validate` asks the
   floor. The offer is unavailable either way, which is all a client greys on (C1).
3. *`max_line_duration` covers the alternating shape.* §4.1.3's "max over unit classes" under-counts when Han is slow
   relative to words: `"a中"×120` (120 words + 120 Han, 480 bytes) needs no separators, and at `wpm 90, han 60` takes
   200 s against 160 s for either class alone. The function takes the maximum over three shapes (one-letter words;
   three-byte units of the slowest class; the two alternating). Defaults and the §5 (x) values are unchanged (75 s,
   240 s). Pinned by `units_golden.rs` `the_exported_maximum_bounds_every_line`.
4. *`Common`/`Inherited` characters carry every script in `unicode-script`.* `contains_script` is then true for kana
   and Han, so a digit would count as a mora. `units` classifies a `Common`/`Inherited` first letter as a word before
   asking (DEP-168 states it). Pinned by the digit vectors.
5. *Order at one instant:* a pending farewell due at the same instant as the deferred length closing ends the
   conversation as a farewell (the person's act); "the length closing then applies regardless" holds when no
   farewell is due.
6. *A parted Process whose floor is still held* (the listener left wordlessly mid-line) ends only after the floor
   clears, so a line's `Speaking` always has a Process to clear it, even with `gap: 1` and a 75 s line.
7. *LT-s cross-design note* (coordinator, 2026-12-13; `pr-lt-s-sleep-home.md` §7.1): sleep's place permission
   (`PermissionDenied`) is checked before CC-d's `Busy`, in validate and in the offer; `home` hard, `conversation`
   optional. Built that way; `without_conversation.rs` `the_place_is_refused_before_the_floor` is the order test.
   Whichever of LT-s and CC-d lands second keeps the order and the test.

**Test migrations (meaning kept, reference instant moved to `until`).**
- `conversation_closings.rs` V1/V8: a farewell with words lands at its line's end (31), caused by the Process; the
  parting counts from 31.
- `conversation_process.rs`: silence, last-line and restart instants move by each line's 1 s.
- `conversation_and_presence.rs`: same-instant alternating lines (no longer possible) are a second apart; the
  history's last entry carries `until`; `speaking` is conversation's third component declaration; the harness
  advances the clock before a request.
- `forgetting.rs`, `provisions.rs`: a second line by the same speaker waits for the first to end; an offer read right
  after a line waits for it to end.
- `cognition/{rule-controller,motivated}` tests: `Heard::new` takes `until` (`at + 1`, the old reply instant; c3
  revisits).

**c2 mutants** (planted one at a time, the named test binary run, the file restored; script and logs
`_evidence/cc-d/mut-c2/`, summary `_evidence/cc-d/mutants-c2*.txt`):

| Mutant | Planted | Caught by |
| --- | --- | --- |
| M-1 | `until = t` for `talk` | `speaking.rs`: all 9 fail |
| M-2 | continuation from `heard.at()` | (iv) `silence_counts_from_the_end_of_the_last_line` |
| M-3 | `may_say` ignores the listener | (iii) and three others |
| M-7 | a Han segment counted as one word | `units_golden.rs` (Chinese, mixed, worst case) |
| M-8 | the floor clears at `until + 1` | (ii), (iii), (v), (v-d), (v-e) |
| M-9 | a wordless farewell refused mid-line | (v), (v-c) |
| M-10 | a worded farewell not subject to the floor | (v-b) |
| M-11 | the 1 s minimum dropped; `floor` for `ceil` | `units_golden.rs` emoji/punctuation; every rounding vector |
| M-13 | kana by `Script` not `Script_Extensions`; Thai per code point; a Katakana run as one unit | `units_golden.rs` `each_script_class_counts_its_own_unit` (sugoi, Thai, katakana) |
| M-14 | the clear wake does not remove `Speaking` | (v-e) and six others |
| M-15 | a pending farewell as `WorldView::defer` | (v-c) `a_pending_farewell_after_the_end_is_a_no_op` |
| M-16 | `is_speaking` panics without the `speaking` table | `sleep/tests/without_conversation.rs` |
| M-17 (extra) | `wake` closes by length although the floor is held | **survived: equivalent.** `wake_at` already defers `closes_at` to the line's end, and the floor clears first in that same wake; the guard is defensive |
| M-17b (extra) | `wake_at` does not defer `closes_at` | (v-d) `the_length_closing_defers_once_to_a_line_in_flight` |
| M-18 (extra) | sleep checks the floor before the place | `without_conversation.rs` `the_place_is_refused_before_the_floor` (LT-s order) |

M-4, M-5, M-6, M-12 belong to c3/c4/c5 and are recorded there.

**Lanes (2026-12-13).** c4 (LM controller) and c5 (2D/3D clients; `clients/agent`) are delegated to three Claude
Opus 5.5 implementer subagents, each in its own worktree branched at `d3e5772a9` (`impl-cc-d-lm`, `impl-cc-d-clients`,
`impl-cc-d-agent`); RP-b1 touches none of their files. Their commits are merged into this branch with their evidence.
c3 waits for RP-b1 (`impl/rp-b1-cadence`, which already exposes `reply_instant` and `reply_lookback` as the one place
CC-d changes).

**c4 — LM controller** (lane `impl/cc-d-lm`, `df518f64d`, merged here). Implementation [x]: new
`controller/hold.py` (`hold_until`, `released`, `waits`, `MovedOn`, `stale`), `seat.py` (`_hold`: a decided `say` or
worded `end` to a speaker, or while I speak, waits on `seat.changed()` until an observation's `at` reaches the line's
end; held wall time added back to the consult deadline), `lockstep.py` (`_waiting_due`: a line in flight is consulted
at the first step whose `at` reaches its `until`; stale held lines dropped without a consult; `SeatState` gains
`moved_on`, `holding`, defaulting to `None`), `consult.py` (`ConsultDeps.hold`; `dropped`/`stale-hold`),
`situation.py` (`SpeakingNow`, `talk_after`), `prompt.py` ("Bob is still speaking (until HH:MM:SS)."),
`triggers.py` (`Trigger.until` from `spoke.until`), `validate.py`, `consult_inputs.py`, `log.py` (`held_replies`,
`dropped_held`). Validation [x], all through `with-slot.sh`, logs `_evidence/cc-d/lm/`: existing controller units
237 passed (`unit-existing.log`); `tests/test_speaking_hold.py` 6 passed; real-binary lockstep
(`test_lockstep_run.py`, `_closings`, `_scheduled`) 12 passed against this branch's c2 build, including record → replay
of a lockstep day giving the same history twice; ruff clean; pyright 0 new errors. M-5 (hold on wall time,
`sleep((until − at) / scale)`) caught by the scale-12 fake-clock test and the conversation-ended test
(`mutant-m5.log`). Review [x] (primary, on the diff): no scale read; no wall-time decision; spend $0, no cassette
re-recorded. Bounded discoveries: (1) lockstep holds the *trigger* (consulted at the first step ≥ `until`), the hosted
seat holds the decided reply — same world-visible behaviour; (2) while Bob speaks his `talk` offer is refused `busy`,
so the hosted seat lists him in `talk_after`, which `say` validation accepts, and builds the request only after the
hold against the re-offer; (3) schema-1 `spoke` holds nothing (fixtures and the milestone-D stub still emit it); (4)
the moved-on (`go`/sleep) rule is implemented and contract-tested but unreachable end to end today (nothing can decide
a move while a reply is held) — reachable with LDL (#825); (5) a hosted hold has no wall-time bound by design (it ends
on release, staleness, pre-emption or the seat ending).

**c5a — 2D client and 3D slice** (lane `impl/cc-d-clients`, `9259ea273`, `9d6ff5157`, merged here). Implementation
[x]: shared `clients/shared/hud/line_time.gd` (`max(bubble_min_seconds, (until − at) ÷ time_scale)`, default 2.5) and
`held_line.gd` (a typed line is held while the offer says `busy`, worded "still speaking until T" from the disclosure,
sent once as typed at the first observation that no longer says `busy`); 2D `scene/speech.gd`, `held_talk.gd`,
`menu.gd`, `intents.gd`, `app.gd`; 3D `slice_link.gd` (spoke signal carries `at`/`until` from the heard entry),
`slice_main.gd`, `slice/caption_time.gd`, `slice/talk_line.gd`; catalog keys `ui.talk.waiting*`, `ui.talk.not-sent`;
`presentation/mineworld-default/3D/renderer/godot.yaml` (`events.bubble_min_seconds`); docs `clients/2d/PRESENTATION.md`
§4.1, `clients/3d-spike/PRESENTATION.md` §11, `clients/2d/CLIENT.md` §4, `clients/protocol/ADOPTION.md` §3.3.
Validation [x] on macOS through `with-slot.sh` (logs `_evidence/cc-d/clients/`): 2D `speech_check.gd` 24/24, 3D
`caption_check.gd` 17/17 (bubble within one 60 Hz frame at scales 1 and 12, fallback without `until`; held line sent
only on re-offer; an observation past `until` still offering `busy` sends nothing); `client_2d_interact_stub` 6/6
(new `a_line_waits_until_talk_is_offered_again`; AC-I5 still passes); `client_sit_checks … lasts_its_line` 2/2;
`check_client_rules.py` (new R9: no clock comparison in the held line, no other client script names `speaking`) PASS
plus self-test 32 and packs; `mineworld-acceptance` `client_text`, `client_rules` 13 + 6. Linux and Windows: CI only.
M-6(c) (bubble not divided by the scale) caught by both checks on every scale-12 case; an extra mutant (release on the
disclosure disappearing instead of the offer) caught. Review [x] (primary): no floor rule and no clock decision in a
client (CLAUDE.md §4 rules 3, 15). Bounded discoveries: (1) the hold is on `busy` only, so AC-I5's "submitted
regardless" for other unavailability stands; (2) one held line per person, the newer replaces it; (3) the 3D pack had
no events table, hence the optional renderer yaml; (4) the player's own 3D caption keeps the old length (echoed from
the result, which carries no `until`); (5) the new tests live in existing CI targets so `ci_godot.py` is unchanged; (6)
`app.gd` grew 15 lines (814 → 829, existing debt; the logic went to `held_talk.gd`).

**Base update (2026-12-13/14).** RP-b1 (#852) merged; `origin/main @ 8131701a0` merged into this branch with no
conflict. RP-b1 exposed the seams as designed (`reply_instant`, `reply_lookback`), so the trait differences from RP
design §5.2 are none beyond those two planned changes (ARC-392 note).

**c3 — hosts reply at `until`** (`2042f8346`). Implementation [x]: `DecisionModel::addressed` and
`SeatModel::addressed` return `Option<WorldTime>` (rule's `read::addresses`: `spoke.until` for a line to me, the
fact's instant for an invitation; motivated and the price reporter delegate); `reply_instant` = `max(h + 1, until)`;
`reply_lookback(longest_line)` = `max(1 s, longest_line)`, and `run`'s resume (`run/schedule.rs`) passes
`mineworld_conversation::max_line_duration` of the world; hosted seat docs; ARC-392 dated note; `--pace` help.
Validation [x] (logs `_evidence/cc-d/c3-cognition.log`, `c3-cli.log`): decision, rule-controller, motivated,
price-reporter, installed-models, scheduled all pass; `mineworld` bin unit tests incl. the new
`the_look_back_reaches_every_line_whose_reply_is_still_owed`; `reply_consults.rs` (every quoted reply at its line's
end; some answered line lasts > 1 s; the save cut at every revision from the longest answered line to just after its
reply, each resumed to the uninterrupted history byte for byte); `hosted_replies.rs` at 60× and 300×; RP-b1's
`cadence_invariance.rs` PASS; `run_restart.rs` PASS. **Bounded deviation:** the hosted check runs at 60× and 300× (RP-b1's
rationale in that file: scale 1 cannot tell a lattice consult from a reply consult, and 12× is the same rule at a
slower clock), not "1 and 12".
Mutants (`_evidence/cc-d/mutants-c3.txt`): M-4 (reply at `h + 1`) caught by `reply_consults.rs`; **M-4 against
`hosted_replies.rs` survived** — the two-hour hosted samples quote only 2–3 replies, none to a line longer than a
second, so that file cannot see it; M-4 is caught by the `run` test, which is the design's named catcher. M-6(b)
(host scales `until − h` by the time scale) caught by `hosted_replies.rs` (every reply late at 60× and 300×). M-6(a)
(duration × 12) caught by `speaking.rs` (7 of 9). M-12 (look-back a constant 31 s) caught by the bin unit test.

**c6 — goldens and migrations** (`2cd2fc306`). Full `cargo test -p mineworld-cli` on this branch
(`_evidence/cc-d/c6-cli-full-1.log`) failed 24 tests; a baseline run of the suspicious ones on `origin/main @ f68fe44c6`
(`_evidence/cc-d/baseline-main.log`) fails six of them there too, so they are **pre-existing on main, not CC-d's**:
`ac3_reconnect` (hold), `advance` (Market Town night: RP-b1's consult-period refusal at 3 600×), `facts`
(observation accounting), `interaction_runs` (lifetime), `place_names` (server refuses `--cadence 5` at 3 600×),
`walking_pace`. Re-recorded (reasons in each file): decisions 30-day summary, lakeside doorways-only, posture_life
×3 (writer), pre-n2 run summary (+ SOURCE.md sha256), guide pages 04, 07, 09, 10, 13, compare/{a-forbidden-action,
relationship-decay, weather} and their zh-CN mirrors (run outputs and the prose numbers), the guide fixture page,
`docs/reference/cli.md`. Migrated with meaning kept: support `talk_accepted` (a line refused `Busy` said again when
talk is re-offered, Q-CCd-6), `restart` (wait for the lines to be said before the kill), `ac5` (journal past the head
holds only the players' requests; wakes are `Advance` entries), `social_sections` (offer read after the line ends),
`social_composition` naming (asserted up to the first reply whose length the substitution changed — a line's length
is world time now), conversation v8 in `inspect`/`social_composition`. After these: the targeted re-run
(`c6-cli-2.log`, `c6-ac5.log`) passes every migrated and re-recorded test, `guide` and `reference` included; clippy
`-D warnings` over cli, the cognition crates, conversation and sleep is clean (`clippy-c6.log`).

**Open item — escalated, not changed: `shop_hours.rs`
`residents_meet_a_lunchtime_closure_and_neither_buy_there_nor_haunt_it` fails (N1-I7).** Reproduced
(`worlds/market-town` copy with the café closed 12:00–14:00, seed 7, 2 days): Carol's routine puts her at the café at
12:00; she enters it closed (12:02), leaves for food elsewhere, buys and eats, and at 13:30 her agenda heading walks
her back into the still-closed café — a second entry in one closed interval, which N1-I7 forbids
(`pr-nightlife.md` §N1-I7). No refused `buy` (that half of N1-I7 holds). The behaviour is `rule`'s agenda heading,
latent before and exposed by CC-d's timing; the honest fix is in the rule controller (or N1-I7's wording for an
agenda place), which is outside CC-d's frozen scope and touches the "behaviour emerges" ruling
(ENGINEERING_RULES §23). Left failing for the coordinator's decision.

**c6 measurements** (`evidence/cc-d/measure.sh`, `summarize.py`, result `evidence/cc-d/measurements-20261214.txt`;
Market Town, seeds 1–5, 7 days, pace 60 and 900, this branch's binary, raw runs `_evidence/cc-d/measure/`):

| Model | Pace | Lines | Line duration mean / p50 / p90 / max (s) | Conversations | Length mean / p50 / p90 (s) | Lines per conversation mean / p50 | Talk share | `Busy` per 1 000 lines |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| rule | 60 | 6 619 | 8.1 / 10 / 14 / 14 | 1 986 | 36.5 / 20 / 68 | 3.33 / 3 | 0.44 % | 0 |
| rule | 900 | 6 330 | 8.6 / 10 / 14 / 14 | 1 804 | 30.0 / 12 / 84 | 3.51 / 2 | 0.33 % | 0 |
| motivated | 60 | 916 | 5.7 / 5 / 12 / 14 | 446 | 11.6 / 2 / 35 | 2.05 / 1 | 0.03 % | 0 |
| motivated | 900 | 1 257 | 7.0 / 10 / 10 / 14 | 424 | 20.7 / 2 / 39 | 2.96 / 1 | 0.05 % | 0 |

- **Durations match the formula exactly**: every `spoke.until − at` is the pack's integer function (pinned by
  `units_golden.rs` and `speaking.rs` (i)); the distribution is discrete, 1–14 s.
- **RP-b1's 60/900 relation holds** for conversations: rule 1 986 vs 1 804 (−9 %, inside the 25 % rule tolerance),
  motivated 446 vs 424 (−5 %).
- **In-process seats get zero `Busy`** (their reply consult is at `until`), in all 20 runs.
- **Against §4.5 and the reference:** rule lines are longer than §4.5 guessed (mean 8–9 s, not 1–3 s: rule's replies
  quote the line they answer, "I remember you. You said …"), but conversations are short, about 3.4 lines and 30–37 s
  on average, median 12–20 s; motivated has about 2–3 lines and medians of 2 s (one-line exchanges). Both are far
  below Mastroianni et al. (2021) Study 1 (minutes to tens of minutes; p99 53 min), as §0 and Q-CCd-5 predicted: CC-d
  makes length honest, not long. These lines-per-conversation numbers are the input to Q-CCd-5 at RP-b2's design.
- **The LM lockstep session from a cassette: NOT RUN.** No committed Market Town cassette exists; recording one needs
  a live model, which this PR may not spend on. The LM lane's real-binary lockstep record → replay test (c4) runs on a
  scripted model.

**c5b — `clients/agent`** (lane `impl/cc-d-agent`; its subagent stopped on the usage limit twice and was taken over
by this session; `bb0f5c05b`, `10006fc91`). Implementation [x]: `say` returns at once; a world `busy`, or a `talk`
offer unavailable for `busy`, becomes `still_speaking { speaker, until }` when the newest observation discloses the
person spoken to, or me, as `speaking { until }` (`player._still_speaking`, `disclosed.speaking_until`,
`models.StillSpeaking`); no floor rule, no clock comparison, nothing queued; tool reference regenerated
(`docs/reference/agent-tools.*`); new `tests/test_say_floor.py` (units) and `tests/test_play_say_floor.py` (real
server). Discovery while taking over: the lane's runs hung in `test_play_mcp.py`/`test_play_http.py`. Cause: two
plain-client helpers looped on `SeatSession.changed()` without `since`, which answers the newest frame at once; with
`talk` unavailable for a few world seconds they spun on one frame (no await suspended) and never let the next arrive.
Fixed to wait for a newer frame each turn; the play tests now wait for talk to Alice to be offered before the socket
cut, and Alice answers a line once talk to its speaker is offered again. Validation [x] (`_evidence/cc-d/agent2/`):
`uv run --locked pytest` 369 passed, 1 skipped, 3 failed — `test_idle`, `test_restart`, `test_two_handles`, each the
server refusing `--cadence 600 at time scale 12` (RP-b1's consult-period bound, pre-existing on main, not CC-d's);
ruff and format clean; pyright `src tests` 0 errors. Mutant (`_still_speaking` never words a busy) caught by both
floor test files (5 tests).

**After merging main `f1b9fb7a0`** (LDL r5, PS-1, 3D-UP-1, MC-0; LM-controller conflicts resolved by keeping both
sides, `a0a0ac250`): conversation, sleep and the six cognition crates PASS (`final-crates.log`); cli bin + reply
consults, hosted replies, cadence invariance, reference, guide, decisions, sleep_until, posture_life (Market Town
fingerprint re-written after PS-1, `2f0ca655a`), lakeside_bodies, ac5, ac15, restart, social_composition,
social_sections, inspect, run_restart PASS (`final-cli.log`); clippy `-D warnings` and `cargo fmt --check` clean;
LM controller units 1 079 passed (three scale modules ignored: `yaml` is not in the environment, pre-existing;
pyright's two errors are main's `scale_harness.py` import and PS-1's `test_needs_prompt.py`, not CC-d's).
Godot client checks were not re-run after the merge (no client file changed in it).

**Open items for the coordinator.** (1) `shop_hours` N1-I7 (above) fails on this branch. (2) Pre-existing on main and
not addressed here: the RP-b1 consult-period refusals (`advance`, `place_names`, agent `test_idle`/`test_restart`/
`test_two_handles`), `ac3_reconnect`, `facts`, `interaction_runs`, `walking_pace`.

**Red-team review of #862 (`_reviews/862-20261214.md`): PASS-WITH-NITS; conditions addressed (2026-12-14).**
- **C1 (M-4 on the hosted path).** `tools/cli/src/hosted.rs`
  `a_hosted_seat_is_consulted_at_the_end_of_a_long_line_said_to_it`: a rule `PacedSeat`, told of a 12 s `spoke` to
  its Person said at 930, asks for its reply consult at 942 (not 931), at scales 1, 12 and 60; a 1 s line gives 931;
  a line to someone else gives none. Deterministic (no chance draw: the forwarding, not the reply's words). The
  server's `HostedSlot` holds whatever instant the controller names (its own unit tests). M-4 planted in the hosted
  forwarding (`PacedSeat::heard` answering `h + 1`) — see `_evidence/cc-d/mutants-redteam.txt`.
- **C2 (`social_composition` naming oracle).** When the worlds part (a substituted reply of another length), they
  must have stayed identical through at least `MIN_COMPARED` = 4 000 facts and `MIN_SUBSTITUTED` = 100 substituted
  replies, and after parting every request kind, the consults and the fact total must stay within
  `TOLERANCE_PERCENT` = 10 % of the full world's; the full comparison still runs when they never part. Bounds fixed
  with margin below this branch's run (parted after 8 394 facts and 254 substituted replies). The "too few facts
  compared" mutant (part at the first substitution) is in `mutants-redteam.txt`.
- **C3 (`shop_hours` N1-I7).** The legacy `rule` baseline stays untuned (operator ruling, relayed 2026-12-14). The
  test is `#[ignore]`d with its reason, and #863 (owner: the motivation lane) carries N1-I7 to MT-2's `drive`
  controller, with the red team's options (a) and (b). The legacy controller is unchanged.
- **N1 (main baseline for the three agent tests).** `test_idle`, `test_restart`, `test_two_handles` fail on main
  itself (`_evidence/cc-d/agent-baseline-main.log`, main `92ea967a3`'s binary): the server refuses
  `--cadence 600 at time scale 12` under RP-b1's consult-period bound. Main's reds are the fix lane's (#859).
- **N2 (`system.rs` size).** `systems/conversation/src/system.rs` is 651 lines. Planned follow-up, before MT-2c's MC-1
  adds `unanswered` and `departed` to the same file: move the `PerceptionProvider` impl (offers and disclosure) and the
  `Exchange`/`line` helpers out of `system.rs` into `perception.rs` and `exchange.rs`, behaviour-neutral, its own PR.

**Exact-head run (2026-12-14)** (`_evidence/cc-d/exact/`, head recorded in `head.txt` = `802292e22`, then the
two fixes below re-run): conversation, sleep, six cognition crates and the server crate 508 passed; the CLI set 151
passed, 3 ignored (incl. `shop_hours`, C3), 2 failed:
- `social_composition` naming: the first C2 version compared each request kind within 10 %, and failed on rare
  kinds (`kick` 3 vs 1, then `throw` 2 vs 9). Replaced by the review's own wording: day-level counts (each day's
  facts), total requests and consults within 10 % after the worlds part; the 4 000-fact / 100-reply minimum
  unchanged. Re-run PASS (`social_composition-3.log`); the "too few facts compared" mutant still caught
  (`mutants-redteam-2.txt`, 886 facts, 1 reply). Disclosed here because the first bound was revised after a run.
- `reference.rs` `every_printed_example_decodes_and_an_unlisted_key_is_refused_as_predicted`: `entities/traits-mbti/
  tools is not a directory this pack may have` — MT-1's pack layout (#860), on main; not CC-d's.
LM controller 1 081 passed. `clients/agent` 369 passed, 1 skipped; failed `test_idle`, `test_restart`,
`test_two_handles` (main-baseline evidence N1) and `test_reference_pages` (`agent-tools.md` lacked PS-1's
`FeltLine`; regenerated here with `mineworld-agent schema`, re-run PASS). clippy `-D warnings` and `cargo fmt --check`
clean. Godot client checks not re-run (no client file changed since their PASS).

**Exact-head run after merging main `cc136fb04` (LT-a #851, #865, #866), 2026-12-22** (`_evidence/cc-d/exact3/`, head
`39800500f`; only this ledger and the handoff change after it). LT-a's `walk-ended` schema 2 moved the history
fingerprint line, and nothing else, of the decisions 30-day, Lakeside doorways-only and three posture_life goldens;
each is re-recorded with a dated reason. Conversation, sleep, six cognition crates and the server: 508 passed, 1 ignored.
CLI set: 153 passed, 3 ignored (`cold_start`, `posture_life_long`, `shop_hours` C3/#863), 0 failed; the `reference.rs`
examples failure above is gone (#866). LM controller: 1 081 passed, 5 skipped. clippy `-D warnings` and `cargo fmt
--check` clean. Not re-run on this head: `clients/agent`, the Godot client checks, and the CLI tests outside the set.

**Bounded correction, 2026-12-22 (`fix/line-answerable-after-it-ends`; approved by the coordinator).** A defect
found by the lane that repaired main's tests (#859):
- **#873.** `rule` and `motivated` lost a line whenever an ordinary consult fell while it was being said, against
  INV-CCd-2. The answer window now goes by the instant a line can be answered; `ARC-393`'s note of this date has the
  rule, the measurement and the limit. Tests: the tiling of windows over four lattices, six line lengths and five
  offsets (`rule`); the mid-line consult (`motivated`); a real hosted town at a 1 s and a 60 s lattice with each model,
  and a 6 s line at scale 1 on the default cadence (`hosted_replies.rs`).
- **Measured at scale 1 on the default cadence** (a consult every 5 s), six-second lines to a `rule` resident: 3 of 5
  answered with the fix, 0 of 12 with the old window planted back. The other four hosted cases: 0 of 12 each with it.
- **Headless runs were affected too.** Accepted lines, new against old goldens: Social Café 30 days 13 315 against
  12 255 (+8.6 %), Lakeside 30 days 13 904 against 13 446 (+3.4 %). That is more than a 900 s lattice alone would
  lose (about 0.6 % of six-second lines). **Corrected 2026-12-23 (red team, R2):** the main cause is roster order. `run` consults
  seats one second apart in roster order, and two thirds of greetings last 2 s, so the next seat in the roster was always consulted in
  the middle of such a greeting and never answered it. Greetings answered by the next seat rise from 24 % to 69 % (Social Café, seed 7),
  while everybody else stays at 74 %. A person's reply consults to others falling inside a line are the smaller part. So between #862 and this
  fix, who answered whom in a headless `rule` run depended on roster order; results measured on `rule` seats in that
  time should be run again. The size depends on the seed: +8.6 % at seed 7, +4.0 % at seed 11.
- **Goldens moved, not re-recorded here** (#845 merges this branch and re-records once for both): `decisions.rs`
  Social Café 30 days, `lakeside_bodies.rs` doorways only, `posture_life.rs` no posture (all three files), `sleep_until.rs` Market
  Town two days, and, missing from the first list (R1), `guide.rs`: 13 console blocks on six pages, their mirrors, the numbers their
  text quotes, and `tools/cli/tests/guide/fixture.md`. Unmoved: `lateness`,
  `motivated`, `motivated_town`, `punctuality`, `run`, `social_composition`.
- `run_restart.rs` took a line left unanswered before midnight for one answered after it, because replies quote only 80
  characters and those had become equal. It now asks that the speaker said nothing newer in between; the stopped and
  the uninterrupted history were byte-identical all along.
