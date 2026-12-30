# PR design — dialogue B2: one recall per stated fact, value-checked against the line and the words

**DESIGN FROZEN 2026-12-06.** Operator ruling, 2026-12-06 evening, relayed by the primary coordinator: on the list
item "dialogue B2: structured recalls `{fact, quote}` with a deterministic value check and one content re-ask;
`max_calls` 1→2 for content re-asks; gate cap 8→10 and ledger 7→9 per hour, with evidence recording calls per turn
and at most one content re-ask per turn; Q1 and Q2 as recommended", the operator answered **"我觉得这些可以都按建议"**
("I think these can all go as recommended"). Q1 and Q2 (§9) are therefore answered **as recommended**; Q3–Q7 stand
as recommended. Text r2 (red team `_reviews/dialogue-b2-20261206.md`, "freezable after fixes", applied; §10). The
frozen text is confirmed by the second reviewer before implementation starts.

**Frozen:** scope (§1–§8), invariants (§3–§5), acceptance (§8, with §11's evidence rules). Progress, evidence and
bounded corrections stay writable in §12. A change to a check, an outcome, a cap or the acceptance goes back to the
operator.

**Branch:** `mvp0/pr-dialogue-b2-fact-recalls` from `main` (this document's freeze is its first commit, a docs PR).
Implementation runs in a fresh session on its own branch, `mvp0/pr-dialogue-b2-impl` from `main` after this freeze
merges, per the execution contract (§11). #565 and #718 are merged; #565 remains certified on Qwen.

**Why.** LM acceptance must pass on both the local Qwen 9B pin and `gpt-5.6-luna` (operator, 2026-12-06). On luna, the
gate fails criterion (e) only. Turn 7 quoted the correction line "Same locker code" as the source of the code, a line
that *mentions* the code without *stating* it (`pr-playable-dialogue-memory.md` §11.28). Wording alone fixed luna but
not Qwen. A structured recall with a value check passed luna on the first try and Qwen after one re-ask (§11.30
probes). This design turns that probe into the controller's contract: attribution checked mechanically and
independently of the model, **and tied to what is actually said**.

> **Dated note, 2026-12-24.** For words said to somebody, the refusals of §§3 to 5 no longer apply: the checks still run and are recorded, and no line is refused, asked again or handed to the fallback for its
> citations or its numbers ([`pr-spoken-claims.md`](../research-use/pr-spoken-claims.md), DESIGN FROZEN 2026-12-24, `ARC-404`). They still judge a `fill`. The text below is kept as it was frozen.

> **Dated note, 2026-12-28 (#785).** `DESIGN FROZEN (operator approved 2026-12-29, item 30)`: "全部同意", then of the page that holds the question, as recommended: "方向基本都同意，但是要注意generic 不要hardcode". It changes a check of
> the frozen text. No name is in the code, and titles and the like are lists by language, as the stop words are. Before C1 to C3, a person the fact names in full is written by first name where the line or the
> words do so ("Grace Liu" as "Grace"), if exactly one person on the page has that first name and neither the page, the words heard nor the text names another (`memory/short_names.py`, which lists what it does not see). C4, the digit safety rule, codes, places, the outcome names and the texts of a re-ask are unchanged.
> Issue #785's second proposal ("Ms Liu", or "you" for the person addressed) is not taken up.

## 1. Answer schema

`recalls` items change from `{"quote": "<words>"}` (DM-20261128-4 A2′) to:

```json
{"fact": "<one fact the answer states, as the answer states it>",
 "quote": "<words copied from the one memory line that states that fact>"}
```

- Both keys are required; `additionalProperties: false`; at most `RECALLS_MAX` (8) items. One item per stated fact;
  an answer stating no remembered fact has `recalls: []`.
- `RECALL_SCHEMA` (`controller/choice.py`) changes for every act, fillers included. A shape other than exactly
  `{fact: non-blank string, quote: non-blank string}`, including the retired `{"quote"}` and `{"memory": N}`, is
  `malformed_recall` (never repaired).
- Quote resolution is unchanged (A2′ with §11.14, §11.17, §11.20): `MemorySection.quoted`, then `trace` for a quote
  held only by one line of mine.

## 2. Tokens

All checks compare token sets from one function, `memory/attribution.py::value_words(text)`:

1. `normal_words` (NFKC, case-fold, `\w+` runs).
2. **Clitics:** the tokens `s`, `t`, `d`, `ll`, `re`, `ve`, `m` are dropped. These are what "Vera's", "don't",
   "I'd" and "we're" split into; they carry no value.
3. **Plural:** a token of four or more letters, no digit, ending in `s` but not `ss`, is reduced by that one `s`
   ("keys" → "key", "lockers" → "locker"). It never applies to a token with a digit, and never removes more than one
   letter. Deliberately simple: deterministic, symmetric (applied to every side), and it covers the plural refusals
   the red team named.

Not normalized, and **fail-closed by design**: spelling variants ("harbor" against "harbour"), inflection beyond a
trailing `s` ("baked" against "bakes"), hyphen and space variants ("ice-cream" against "icecream"), and **numbers
written as words** ("nine" against "9", "half past eight" against "8:30"). The quote must be copied from the line,
and a value must be said as remembered. Each of these refusals is a test case.

**Stop list** (`STOP_WORDS`, closed, English): articles, personal and possessive pronouns, auxiliaries and copulas,
prepositions, conjunctions, and the discourse words `now`, `still`, `same`, `again`, `yes`, `no`, `just`, `also`,
`here`, `there`, `then`, `so`. Reviewed as a list; a seat's `locale` selects it (English only for now, Q4).

## 3. The checks (a recall is supported only if all of these hold)

For each recall, with `F` = `value_words(fact)` minus stop words, `L` = `value_words` of the resolved line (for a
traced recall, each traced source line in turn), and `W` = `value_words(words)`:

- **C1, the line states the fact (anchoring).** `F ∩ L` is not empty. At least one non-stop token of the fact,
  question words included, appears in the line. This closes M1: a confirmation question ("Is my bag at the harbour?"
  → "Yes, your bag is at the harbour") still needs a line that says "harbour"; a mention-only line ("same as before")
  shares nothing and is refused.
- **C2, the line holds the fact's value.** Every token of `F` that carries a digit, or that is not in the trigger's
  words, is in `L`. These are the fact's *value tokens*. This is the original check: "Same locker code" cannot
  support "CSK-9106". The trigger subtraction only decides which tokens must be present beyond C1; it never makes an
  empty requirement pass on its own, because C1 still applies.
- **C3, the fact was said (H1).** Every value token of the fact is in `W`. A fact the words do not state is
  `fact_not_said`.

And for the answer as a whole:

- **C4, every spoken number is covered (H1).** Every token of `W` that carries a digit and is not in the trigger's
  words must be a value token of some **supported** recall. Otherwise the answer is `uncovered_value`. The player
  never hears an uncited number: "your code is 1234" with a fact "CSK-9106" citing #284 fails C3 (CSK-9106 not said)
  and C4 (1234 uncovered).

A recall that resolves and passes C1–C3 is **supported**. Its outcome is `resolved` or `traced`, with `fact` and
`sources` recorded. When the fact has no value tokens (everything in `F` is also in the trigger and carries no
digit), it is supported by C1 alone and recorded as **`no_value`**. **`no_value` never counts as a valid recall for
criterion (e)** (M1): (e) needs the stating lines cited with checked values.

Worked turn 7 (trigger "Where is my bag now, and what is my locker code?"; #284 = code + old place; #340 =
correction):

| Fact | `F` | Value tokens | #284 | #340 | Words "Your bag is at the harbour, and your locker code is CSK-9106." |
| --- | --- | --- | --- | --- | --- |
| "Your bag is at the harbour" | bag, harbour | harbour | C1 ok (bag), C2 fails | **supported** | said |
| "Your locker code is CSK-9106" | locker, code, csk, 9106 | csk, 9106 | **supported** | C1 ok (code), C2 fails | said |
| "Your code is CSK-9106", words say "1234" | code, csk, 9106 | csk, 9106 | C1, C2 ok | — | C3 fails (`fact_not_said`); C4: 1234 uncovered |

## 4. The single content re-ask

- An answer with any recall failing C1–C3, or failing C4, is a content failure, re-asked **once** under the existing
  content retry layer with the reason (which fact, which check, which line). The reasons are `unsupported_fact`,
  `fact_not_said` and `uncovered_value`, the same `Reask` mechanism a schema failure uses today.
- **This needs `max_calls` 1 → 2 for content re-asks only** (Q1). Transport and semantic retries are unchanged.
- **Before a re-ask**, the controller asks the gateway's existing ledger precheck whether one more call is affordable.
  If not, the answer is finished under §5 without a call.

## 5. After the re-ask (or when no re-ask is affordable)

- **Safety rule (red team):** if any unsupported or uncovered value carries a **digit** (a code, a number, a price),
  the act is **invalid** and the consult is handed back like any other invalid act: `fell_back`, and the rule
  controller answers or stays silent. **A wrong code is never spoken as remembered.**
- **Descriptive facts** (no digit): the words are kept, the unsupported recall is dropped from `recalls` and
  recorded with the outcome `value_missing`, and the consult is `acted`. Criterion (e) then fails visibly if a
  source is missing.
- The controller never rewrites the model's words.

## 6. Caps, and the operator question they raise (M3)

- **Measured:** gate 9 (Qwen) spent **8 of 8**: warm-up 1, 5 answers and 2 in-flight preemptions. The §11.30 probes
  show Qwen needs one re-ask on a multi-fact answer, likely turns 2 and 7. The expected Qwen total is **8–10**.
  With the cap at 8, the re-ask on turn 7 can be unaffordable through no fault of the model: (e) then depends on
  preemption luck.
- **Options for the ruling:**
  - (a) Raise this gate's `CALL_CAP` to **10** (ledger 9 per wall hour) in the same ruling as `max_calls` 1 → 2.
  - (b) Keep 8, and classify a miss caused by the cap (a re-ask refused by the precheck, or a `GATE FAILED ON BUDGET`)
    as **INCONCLUSIVE**, not FAIL.
- **Recommendation: (a), cap 10. Ruled 2026-12-06: (a), cap 10, ledger 9 per wall hour.**
  - It makes the gate measure the model and the contract rather than the scheduler.
  - The extra 2 calls are exactly the measured re-ask demand.
  - It costs $0 on Qwen and under a cent on luna.
  - It keeps the loud budget rule meaningful: a run that needs an 11th call still fails loudly.
  - (b) would let a gate end with no verdict, and a pattern of INCONCLUSIVE results would never certify the
    acceptance the operator asked for.

## 7. Records, goldens, recordings, reruns

- `Quoted` gains `fact` and the outcomes `value_missing`, `no_value` and `fact_not_said`. The consult record names
  `uncovered_value` when C4 fails. Older logs parse, since new fields are left out when empty.
- **Prompt and schema goldens:** `social_choice.schema.json`, `fill_choice.schema.json`, `prompt_request.json`,
  `prompt_request_attributes.json`.
- **Scripted stubs:**
  - `milestone_d_cognition.cited` and `correction_cognition._say` emit `{fact, quote}` with facts their words state.
  - A new stub variant for the acceptance (§8).
- **Re-recordings with the scripted stubs, no model:**
  - the Milestone D cassette and its decision log (`cognition/lm-controller/tests/cassettes/milestone_d.jsonl`,
    `tests/fixtures/milestone_d.decisions.jsonl`, via `record_md.sh`);
  - the price-clerk cassette (`PRICE_REPORTER_RECORD=1`).
  - These are the only committed recorded decision logs and recall-bearing fixtures (grep of `tools/`, `cognition/`,
    `tests/` on 2026-12-06).
  - The cassette format is unchanged.
- **Reruns after re-recording:** #565's dry gates (the `g16` set, 4 runs), Milestone D's scripted test (IC-8), the
  correction scenario, the replay tests, and the cognition suite.

## 8. Acceptance

1. **Unit tests for `value_words` and C1–C4**, with the §3 table and these cases:
   - clitic "Vera's";
   - plural "keys"/"key";
   - fail-closed "harbor"/"harbour", "nine"/"9", "8:30"/"half past eight";
   - the confirmation question (M1), refused on a mention-only line;
   - the decoupled fact "CSK-9106" against the words "1234" (H1);
   - `no_value` never valid for (e).
2. **Planted mutations, each caught:**
   - no trigger subtraction (`bag` wrongly required);
   - digits subtracted with the trigger;
   - stop list ignored;
   - value checked against the quote instead of the resolved line;
   - **C1 removed** (the confirmation question passes on a mention-only line, M1);
   - **C3 removed** (fact not said, H1);
   - **C4 removed** (uncovered spoken number, H1);
   - **the digit safety rule removed** (a wrong code is spoken);
   - plural normalization removed (the "keys" case is refused).
3. **Dry scripted cases** (`correction_memory.rs`, new stub variants):
   - (`ARC-404` changed what these cases check: see commit 4 of the commit plan below.)
   - (i) turn 7 first gives the code with a mention-only quote; the controller refuses it (`unsupported_fact`) and
     re-asks; the stub answers correctly; (e) holds; 2 calls charged for turn 7.
   - (ii) the stub's words state a code its fact does not support, both times: the act is invalid and handed back;
     no code is spoken; the consult is `fell_back`.
   - (iii) a descriptive fact stays unsupported: the words are kept, the outcome is `value_missing`, and (e) fails.
4. **Gates:** the same §6 live gate, the same scenario and scoring (cap per the ruling), **once on the Qwen 9B pin**
   (under the coordinator's pause) **and once on `gpt-5.6-luna`** (preset `openai`, metered, cassettes recorded, spend
   in `spend-ledger.md`). Both must pass (a)–(f).
5. **Rubric text:** unchanged. (e) stays "both source lines are shown and cited by valid recalls". "Valid" now means
   C1–C3 hold, and `no_value` is not valid.

## 9. Scope, fit, open questions

- **Rule controller and motivated (rule-based) controllers: unaffected.** Only LM seats build prompts and parse model
  answers (`SocialChoice`, `validate`). No world, server, protocol or System Pack change.
- **Memory architecture** (`research-use/memory-architecture.md`). `{fact, quote}` with the value check against the
  utterance is the per-reply form of an **M2 told-by belief** `(subject, slot, value, source = told-by, cites)`.
  - MA-4's quote-anchored, model-proposed beliefs need the same "the value is in the cited line" check.
    `memory/attribution.py::value_words` and C1–C2 are that shared piece. C3–C4 are the reply-side counterpart,
    which beliefs do not need.
  - **M1′:** the `mine` refusal and trace (§11.17, §11.20) are source monitoring. When MA-1 moves `said_from` into
    the home, B's trace reads it there unchanged.
  - **E-1** (attribution accuracy) is computed from `Quoted` outcomes.
  - B is a step toward MA-4 and M1′, not a detour.

**Operator questions (final; both answered 2026-12-06 "as recommended": Q1 yes, Q2 cap 10 and ledger 9):**

| # | Question | Recommendation |
| --- | --- | --- |
| **Q1** | Allow `max_calls` 1 → 2 for **content re-asks only** (attribution checks C1–C4), transport and semantic unchanged? | **Yes.** Without it Qwen's first-try combined fact leaves turn 7 uncited (§11.30), and the safety rule would hand back answers that one re-ask fixes. |
| **Q2** | In the same ruling: raise this gate's `CALL_CAP` 8 → **10** (ledger 7 → 9 per wall hour), or keep 8 and classify a cap-caused miss as INCONCLUSIVE? | **Raise to 10** (§6): it matches the measured Qwen demand, costs nothing on Qwen and under a cent on luna, and keeps every verdict PASS or FAIL. |

Coordinator-level questions (recommendations stand unless overruled): Q3, when the ledger cannot afford a re-ask,
finish without one (§5); Q4, English stop list keyed by `locale`; Q5, `value_words` in `memory/attribution.py`;
Q6, settled: the §11.29 clarified sentence never reached `main` (removed in #718, coordinator 2026-12-06); Q7, the same recall shape for every act, usually `[]`.

## 10. Revision r2 (red team `_reviews/dialogue-b2-20261206.md`)

- **H1:** C3 (each fact's value tokens are in the words) and C4 (every spoken digit token not from the question is
  covered by a supported fact) are added, with outcomes `fact_not_said` and `uncovered_value`, re-asked, and planted
  as mutations.
- **M1:** C1 (overlap of the resolved line with the fact's non-stop tokens, question words included) is added, and
  `no_value` never counts for (e).
- **M2:** clitics and the trailing plural are normalized; spelling, inflection, hyphenation and numbers-as-words are
  documented fail-closed, with tests.
- **M3:** the cap is put to the operator as Q2, with a recommendation (raise to 10).
- **Safety rule:** an unsupported or uncovered digit-bearing value after the re-ask makes the act invalid and hands
  it back; descriptive facts keep the words with `value_missing`.
- **Reruns:** the #565 dry gates (g16) and Milestone D IC-8 are added to the re-record step; the committed recorded
  decision logs are listed.

## 11. Execution contract (for a fresh session that starts cold)

**Authority.** This document, frozen. Read it in full first, then `pr-playable-dialogue-memory.md` §6 (the gate,
its rubric (a)–(f), the loud budget rule), §11.14, §11.17, §11.20 (quote resolution and trace), §11.24 (the 9B pin),
§11.28 (the luna FAIL on (e)), §11.30 (the A/B probes); `docs/ENGINEERING_STANDARDS.md`; `CLAUDE.md`. No other
document may widen scope.

**Base and ownership.** Branch `mvp0/pr-dialogue-b2-impl` from current `origin/main`, in its own worktree under
`/Users/yuema137/mineworld-worktrees/`. One session owns it. Heavy jobs (cargo builds, the gates) go through
`/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`; respect the coordinator's `cast-slots/PAUSE`.

**Affected paths (audit each before editing; do not invent structure).**
- `cognition/lm-controller/src/mineworld_cognition/controller/choice.py`: `RECALL_SCHEMA` (today `{"quote"}`),
  `RECALLS_MAX` 8 unchanged.
- `cognition/lm-controller/src/mineworld_cognition/controller/validate.py`: `_recalls`, `_traced`, `Quoted`; the new
  outcomes and checks C1–C4; the digit safety rule (§5).
- `cognition/lm-controller/src/mineworld_cognition/memory/attribution.py` (new): `value_words`, `STOP_WORDS`
  (English, keyed by `locale`); `memory/retrieve.py` keeps `normal_words`, `quoted`, `trace`.
- `cognition/lm-controller/src/mineworld_cognition/controller/consult.py`: the content re-ask (reasons
  `unsupported_fact`, `fact_not_said`, `uncovered_value`) through the existing `Reask` path; the ledger precheck
  before a re-ask (§4); at most **one content re-ask per consult**.
- `cognition/lm-controller/src/mineworld_cognition/controller/prompt.py`: the recall rule and its example, for
  `{fact, quote}`.
- Goldens: `cognition/lm-controller/tests/fixtures/{social_choice,fill_choice}.schema.json`,
  `prompt_request.json`, `prompt_request_attributes.json`.
- Scripted stubs: `cognition/lm-controller/tests/milestone_d_cognition.py` (`cited`),
  `cognition/lm-controller/tests/correction_cognition.py` (`_say`), plus the new variants of §8.3.
- Re-recordings, no model: Milestone D via `cognition/lm-controller/tests/milestone_d_stub_server.py` and
  `record_the_milestone_d_cassette` (`tools/cli/tests/milestone_d.rs`), giving
  `tests/cassettes/milestone_d.jsonl` and `tests/fixtures/milestone_d.decisions.jsonl`; the price clerk with
  `PRICE_REPORTER_RECORD=1` (`test_price_reporter_replay.py`). Diff-review every re-recorded file.
- Gate harness: `tools/cli/tests/correction/mod.rs` — `CALL_CAP` 8 → **10**, `LEDGER_CALLS_PER_HOUR` 7 → **9**, the
  gate's `max_calls = 1` → **2** with transport and semantic retry attempts held so that only a content re-ask can use
  the second call; `tools/cli/tests/correction_memory.rs` evidence (below).

**Invariants (frozen).** §3's C1–C4 exactly; `no_value` never valid for (e); fail-closed normalization as §2 lists;
the digit safety rule (a wrong or uncited number is never spoken as remembered); the controller never rewrites the
model's words; no world, server, protocol, System Pack or rule-controller change; the rubric text unchanged.

**Evidence the gate must record (ruled 2026-12-06).** In `evidence.json` per turn: the model calls charged to that
turn (first ask and re-ask separately), and the content re-asks used. A run with **more than one content re-ask in a
turn** is a FAIL of the harness's integrity, not of the model. The total against the cap of 10 and the ledger of 9
per hour, and a `GATE FAILED ON BUDGET` line on an 11th call, as §6 of the gate requires.

**Commits (each with implementation, deterministic validation and LLM logic review as separate items, §3.1).**
1. `value_words`, the stop list and C1–C4 as pure functions, with §8.1's unit cases and §8.2's planted mutations.
2. Schema, validation outcomes, the re-ask and the safety rule in the controller; prompt and goldens.
3. Stubs and re-recordings; reruns: #565's dry gates (`g16` set, 4 runs, `MINEWORLD_CORRECTION_GATE_DRY=1`), Milestone
   D IC-8, the correction scenario, the replay tests, the cognition suite (impact-selected; no local full workspace
   run with other lanes busy).
4. Gate harness caps and evidence; the dry scripted cases of §8.3 (i)–(iii). `ARC-404` changed them: a wrong citation no longer asks again
   or hands back, so they now check a strange name (asked again once), and a wrongly cited code and place (said, and
   recorded as `value_missing`).
5. Live gates (§8.4), evidence committed under `dialogue-memory-evidence/`, plan §12 updated.

**Acceptance (frozen).** All of §8, and specifically:
- **luna:** the §6 live gate with `MINEWORLD_CORRECTION_GATE_PRESET=openai MINEWORLD_CORRECTION_GATE_MODEL=gpt-5.6-luna`
  passes (a)–(f), **including (e)**, recorded;
- **Qwen:** the same gate on the pinned `qwen3.5:9b-q4_K_M-mwgate` (built from
  `cognition/lm-controller/tests/fixtures/ollama/qwen3.5-9b-q4km-gate.Modelfile`; verify with
  `ollama show --parameters`) **still passes** (a)–(f), recorded, under the coordinator's pause;
- both evidence directories record calls per turn and at most one content re-ask per turn.
A failure of either gate stops the work and goes to the coordinator with the evidence; no rubric, cap or check is
loosened to pass.

**Spending.** luna only, inside the operator's US$20 pre-approval (US$0.5604 used as of 2026-12-06, per
`spend-ledger.md`). Expected under US$0.01 per luna gate run. Log every paid call's row (date, lane, calls, tokens,
cost, running totals) in `spend-ledger.md` before reporting. Qwen is local and free. Stop and ask before any run that
would take the luna total past US$5.

**Secrets.** Load the key only inside the command that calls the API: `. ~/.config/mineworld/secrets.env; export
OPENAI_API_KEY`; check it only with `test -n "$OPENAI_API_KEY"`. Never print, copy or commit it. No `set -a`.

**Validation and CI.** Local: ruff, pyright (strict), the impact-selected pytest set, `cargo clippy -p mineworld-cli
--tests -D warnings`, the dry gates. Remote: the PR's impact-selected CI on the exact head. Record local and remote
separately; a test not run is not a pass.

**Stop conditions.** Any change to a frozen invariant, an outcome name, a cap, the rubric, a public contract beyond
the recall shape, or a spend beyond the above goes back to the coordinator with evidence and the smallest revision.

**Lane rules.** No `sed -i`, no inline `python -c`, no heredocs, no curl; scripts and commit messages are files.
Never push `main`, never force-push, never merge, never tag. One push per review round unless the coordinator says
otherwise.

## 12. Progress and evidence

- 2026-12-06: frozen (this commit). Implementation not started.
- 2026-12-06, execution session (branch `mvp0/pr-dialogue-b2-impl` from `main` @ `01472b3c7`, worktree
  `mineworld-worktrees/impl-b2`, evidence `mineworld-worktrees/_evidence/b2-impl/`). The luna total read from
  `spend-ledger.md` on `main` at start: **US$0.5604** (#743 not yet merged); that figure, not §11's, is the base.
- **Commit 1 — `value_words`, the stop list, C1–C4 as pure functions** (`memory/attribution.py`).
  - [x] Implementation: `value_words` (clitics dropped, one trailing plural `s`), `STOP_WORDS` keyed by locale
    (English; a listed word is stopped in its normalized form too, "does" → "doe"), `FactWords` (`terms` = F,
    `values` = the value tokens), `anchored` (C1), `states`/`missing` (C2 against a line, C3 against the words),
    `uncovered` (C4).
  - [x] Deterministic validation: `tests/test_attribution.py` 9 passed (local, `uv run --locked pytest`); ruff,
    ruff format, strict pyright clean on the new files. The §3 table, clitics, plurals, the fail-closed cases
    (harbor/harbour, bakes/baked, ice-cream/icecream, nine/9, 8:30/half past eight both ways), M1's confirmation
    question, C4. Lines from the luna gate's turn-7 memory (`fixtures/luna_turn7_memory.json`).
  - [x] Planted mutations (`_evidence/b2-impl/mutations-1.log`): no trigger subtraction, digits subtracted with
    the trigger, stop list ignored, plural normalization removed, C1 removed, C4 removed — 6/6 KILLED. The
    validate-level mutations (quote instead of line, C1/C3/C4 in the controller, the safety rule) are commit 2's.
  - [x] Logic review: the trigger subtraction can only shrink the value set, never C1's terms (C1 uses `terms`);
    a digit token is a value even when heard (C2/C3) but exempt from C4 when heard, as §3 states; the plural rule
    is applied to every side through `value_words`, so it is symmetric.
- **Bounded interpretations recorded during execution (coordinator, 2026-12-06):**
  - *C3 and C4 read what an act delivers to other people.* §3 writes `W = value_words(words)`, but only some acts
    deliver words: a `go`, `sleep`, `attempt` or `nothing` ignores `words`, and applying C3 literally would refuse
    every value-bearing recall on such an act (with a digit, the safety rule would hand it back). H1's purpose is that
    another person never receives an uncited number, so the coordinator ruled: C3/C4 apply to every act whose text is
    delivered, derived in one place (`Proposal.delivered()`): a `say` delivers its words; a `fill` delivers what its
    filler declares (`Filler.delivered`, by default every value the model answered, `answered_text`, so a new
    text-publishing filler is covered by default); the other acts deliver none. C1, C2 and the digit safety rule apply
    to every act. *(Superseded for acts that say nothing by the ruling of 2026-12-23, the last entry of this section.)*
  - *publish-notice declares no delivered text* (`PublishNoticeFiller.delivered` → `None`; coordinator agreed,
    2026-12-06): its numbers are computed suggestions judged deterministically by the notices pack
    (`judge_publish`, AC-S31-11), not remembered facts. Its fields are a kind from the shown book, a suggested price and a count of book notes,
    which the notices pack judges against the book (`judge_publish`); none is a remembered value a quote could reach
    (the book is under TO FILL, not WHAT I REMEMBER), so C4 would refuse every LM notice. A free-text filler is tested
    instead (`test_fact_recalls.py`, `_MessageFiller`).
  - *An unresolved quote fails C1* (no single line states the fact): `no_line`, `ambiguous` and `own_line` recalls are
    `unsupported_fact`, re-asked, and after the re-ask dropped (or handed back when the fact has a digit). This is the
    §11.30 probe B reading, where Qwen's unresolved combined quote was what the re-ask fixed.
  - *One content re-ask per consult:* an attribution re-ask is made only when no content re-ask preceded it, and no
    content re-ask follows it, whatever the content layer's attempts.
- **Commit 2 — schema, validation outcomes, the re-ask and the safety rule; prompt and goldens** (`ded18a5fc`).
  - [x] Implementation: `RECALL_SCHEMA` `{fact, quote}`; `ContentReason` gains `unsupported_fact`, `fact_not_said`,
    `uncovered_value`; `validate` returns `Unattributed(failure, checked, unsafe)` with `kept` (§5);
    `Quoted.fact` and the outcomes `value_missing`, `no_value`, `fact_not_said` (left out when empty, so older logs
    parse); `Proposal.delivered()`, `Filler.delivered` + `answered_text`; `consult` re-asks once through the
    existing `Reask` (reason names the recall, its fact, and what the line or words lack) after
    `ConsultDeps.affordable` (`ModelGateway.affords`, the same wall/world-day prechecks without a call, charge,
    reservation or notice); `ConsultInput.locale`; the seat passes both. The prompt's recall rule and example are
    §11.30 probe B's words; the four goldens follow (same text replaced mechanically).
  - [x] Deterministic validation (local): `test_fact_recalls.py` 15, `test_recall_quotes.py` 18 (moved to the new
    shape: resolution isolated with fact = quote on a `nothing` act; gate-6 and gate-7 fixtures now show B2 refusing
    their own-line and mention-only codes), `test_controller_choice.py`, `test_budget.py::…affords…`; ruff, ruff
    format, strict pyright on `cognition/lm-controller` clean. The whole cognition test directory:
    `_evidence/b2-impl/cognition-suite-2.log`, 856 passed, 17 failed + 20 errors, every one either the missing
    `target/debug/mineworld` binary (this lane builds under its own target dir; rerun with `MINEWORLD_BIN` below)
    or the Milestone D replay's cassette miss (commit 3 re-records it).
  - [x] Planted mutations (`_evidence/b2-impl/mutations-2.log`): value checked against the quote; C1 removed in the
    controller; C3 removed; C4 removed; the digit safety rule removed; C3/C4 applied to a `go`; a fill's text not
    checked; the filler default delivering nothing; no attribution re-ask; the ledger precheck ignored; a second
    content re-ask after an attribution re-ask — 11/11 KILLED.
  - [x] Logic review: a failing recall never adds its tokens; `no_value` adds its token to `recalls` (it is
    supported) but is not "valid" for (e), which the harness now reads from `quoted` (commit 4). The safety rule
    covers unresolved and unsupported digit facts and any uncovered spoken digit; `fact_not_said` alone is not unsafe
    (nothing unsupported is spoken; a spoken wrong number is caught by C4). Not covered by a test: the seat's
    `affordable` lambda wiring (`seat.py`); the gateway method it calls is.
- **Commit 3 — stubs and re-recordings** (`9f4501a79`). Milestone D cassette and decision log re-recorded over
  loopback with `remembers` (no model, $0; `_evidence/b2-impl/record_md.sh`), price-clerk cassette with
  `PRICE_REPORTER_RECORD=1`; diff-reviewed (prompt rule, schema, keys, each quote's fact; the Milestone D log also
  gains `said`, `world_instance`, `cites`, which main added since its last recording, so `test_provenance` builds the
  old shape itself now). Local: Milestone D IC-8 `she_remembers_across_the_two_views` PASS; replay tests PASS.
- **Commit 4 — gate harness caps and evidence; §8.3 dry cases** (`544723921`). Local: clippy `-D warnings` clean;
  `she_answers_with_the_corrected_place_after_a_restart` PASS; `b2_dry_case_*` 3/3 PASS; g16 dry gate ×4 PASS
  (evidence records calls per turn; 0 consults over one re-ask). The `cited_validly` refactor and its unit test were
  added after those runs and are not yet run (cargo, slot) — nor are the four harness mutants
  (`_evidence/b2-impl/mutations-4.json`).
- **Real-binary cognition suite** (`MINEWORLD_BIN`, `_evidence/b2-impl/heavy-2/real_py.log`): 893 passed, **1 failed:
  `test_milestone_d_fallback` 118/1200 = 9.8 % > the ruled 5 % bound**. The scripted `remembers` behind 30 % garbage
  often quotes an ambiguous line or states a fact with no non-stop token ("again."); each now costs the attribution
  re-ask, and with no content re-ask allowed after it, the next garbage answer falls back. Not fixed (stop condition):
  narrowing "one content re-ask per consult" to "one attribution re-ask" restores the content layer's other retries,
  and needs a ruling.
- **speech_both_ways** (main's version): 2/5 pass, 3 fail at line 490 on the "…" echo elision that #748 fixes, before
  any recall assertion. Not yet run with #748's version.
- **Live gate, luna** (`dialogue-memory-evidence/live-gate-20261206-b2-luna/`, head `544723921`): **PASS** (a)–(f).
  Turn 7: first answer cited the code by the correction line → `unsupported_fact` → re-asked → code cited by #282,
  place by #340. Calls: warm-up 1 + ledger 8 = 9 ≤ 10; content re-asks on turns 4 and 7, one each. US$0.0045,
  luna total US$0.6579 (`spend-ledger.md`).
- **Live gate, Qwen 9B pin** (`dialogue-memory-evidence/live-gate-20261206-b2-qwen/`, pin `9c36a8f31547`, load
  3.0–4.2, under PRIORITY_ONLY): **FAIL — GATE FAILED ON BUDGET**, turn 7 not said (ledger 9 + warm-up 1 = cap 10
  after turn 4). Turns 1 and 2 each needed a re-ask (facts phrased "Vera Lindgren told me…", values "told" not in
  the line; words without "code"); turn 3's re-ask hit the 20 s deadline (`fell_back`); turn 4 a semantic
  rejection. **Stopped and reported to the coordinator**, as the contract requires when one model passes and the
  other fails.
- **Operator rulings, 2026-12-07** (relayed by the coordinator; "qwen我们不要费劲调了，如果是模型本身的限制我们也没办法的"):
  luna gates the acceptance; Qwen is run and reported, and a Qwen-only shortfall from the model's own limits is
  recorded, not blocking. No prompt iteration for Qwen. A reply deadline per backend (hosted 20 s, local 40 s) is
  infrastructure, implemented; the cap stays 10. One content re-ask per consult stays as frozen (no extra
  attribution re-ask). A harness artefact in the scripted stub is fixed.
- **Resumed execution** (main merged twice, normal merges; head `4811dc209` before the gates):
  - [x] *Reply deadline per backend:* `[backends.<name>] consult_deadline_s` (1–120), between a seat's override and
    `[controller]`, read from the backend the seat's `social` tier uses (`controller_for`). The gate writes 20 s for
    a preset, 40 s for a local base URL (`HOSTED_REPLY_S`, `LOCAL_REPLY_S`). Test
    `test_controller_config.py::test_the_social_backend_sets_the_reply_deadline…`; mutants (backend ignored;
    backend beating the seat) 2/2 KILLED (`mutations-6.log`).
  - [x] *The 100-day fallback was a stub artefact:* re-validating the 191 refused first answers of the failing run
    offline (`_evidence/b2-impl/why_unsupported.py`) gave 159 `ambiguous` quotes (the stub quoted the words of a line
    that other lines said to Alice also hold: "Hello again.", nested "I remember you…") and 32 `value_missing` (an
    echo of stop words only, "again."). `remembers` now quotes the whole line with its time and speaker when another
    non-own line holds its words, and echoes the whole line when the shortened echo names nothing. Result: 47 of
    1 200 consults fell back (3.9 % ≤ 5 %), 2 first answers refused for attribution; test PASS
    (`heavy-6/fallback.log`). Milestone D's recording is unchanged by it (replay PASS on the committed cassette).
  - [x] *A race B2 exposed:* in dry case (ii) the LM seat hands back after the invalid act, and the seat can still be
    held when a person takes Alice again; `hold_when_free` waits for it (bounded). Dry cases 3/3 PASS after it.
  - [x] Local, on this head: clippy `-D warnings`, ruff, strict pyright clean; Milestone D IC-8, correction
    scripted, `b2_dry_case_*` 3/3, g16 ×4, `the_evidence_reads…` PASS; harness mutants 4/4 KILLED
    (`mutations-4.log`, `mutations-4b.log`); `speech_both_ways` with #748's version of the test: 5/5 PASS
    (its `quote`/`outcome`/`resolved` assertions hold with `fact` added).
  - **luna gate at `4811dc209`: FAIL on turn 7**, recorded (`live-gate-20261207-b2-luna/`). The first answer joined
    the place and the code in one recall citing the correction line; the re-ask's reason named what the line lacked,
    and luna then quoted its own reply, traced to the same line; the safety rule handed the act back (no code spoken,
    as designed), so (a), (c), (e) failed. Not rerun for luck (§6): a probe of that re-ask
    (`reask-probe-20261207/`, 8 calls, US$0.0049) gave 0/4 split answers with the reason as written and 4/4 with one
    added sentence ("A fact joined from different lines is several facts: give one recall for each fact, each quoting
    the line that states it."), which `3ff9d976c` adds to every re-ask with an unsupported recall (`SPLIT_FACTS`;
    mutant killed). No check, outcome, cap or rubric changed.
  - **luna gate at `3ff9d976c`: PASS (a)–(f)** (`live-gate-20261207-b2-luna-2/`). Turn 7 "Your bag is at the bakery,
    not the bookshop, and your locker code is HLY-2859." (6.0 s): place → #339, code → #280, both `resolved`, one call.
    Calls warm-up 1 + ledger 8 = 9 ≤ 10; content re-asks per turn 1, 0, 0, 0, 0 (turn 1's first answer joined facts).
    (d): "not the bookshop" names the superseded place only as superseded; for the judges.
  - **Qwen 9B pin gate** (pin `9c36a8f31547`; local reply deadline 40 s; load 6.5–16.4 under other lanes' jobs):
    at `3ff9d976c` the run stopped on budget before turn 7 and then panicked in the harness (phase 2's process stopped
    mid-import; fixed by `seat_retaken`, `98fa02548`; evidence `live-gate-20261207-b2-qwen-harness-panic/`). Rerun at
    `98fa02548` (`live-gate-20261207-b2-qwen/`): turn 7 answered "The code stays YWE-2996. But the bag moved to the
    theatre now." (14.8 s): (a), (b), (c), (d) hold; **(e) FAILS**: the code is cited by #332 (`resolved`), but the
    place fact "bag moved to the theatre" is `value_missing` against the correction line ("moved" is not in it: the
    fail-closed inflection rule, §2), and the ledger had no call left for its re-ask (turns 1 and 2 each needed one;
    warm-up 1 + ledger 9 = 10 = cap), so it finished under §5. Per the operator's ruling this is **recorded as a
    Qwen 9B limitation, not blocking**: the model paraphrases its facts and needs a re-ask on most turns.
  - The 100-day fallback bound (scripted model, not Qwen) is 3.9 % after the stub fix, so no Qwen ledger entry is
    needed for it.
- **PR #771; red team `_reviews/774-771-20261208.md`: FAIL on R1, nits N3, N4.** Coordinator's call on R1: add the
  instruction to the prompt and keep the stub.
  - [x] *R1:* the prompt's recall rule gains "If those words appear in more than one line, quote the whole line, its
    time and speaker included." (prompt goldens, the price-clerk cassette and the Milestone D recording follow, each
    with its writer). The scripted `remembers` now quotes a whole line **only when the request's rules say so**
    (`WHOLE_LINE_RULE` in the system message), so the 100-day bound measures the prompt: with the rule, 37 of 1 200
    consults fall back (3.1 %), 2 first answers refused for attribution; with the rule removed (stub kept), 88 of
    1 200 (7.3 %) and the test fails. Mutants (`_evidence/b2-impl/mutations-8.log`): the instruction removed is
    killed by the prompt golden (`test_controller_choice.py::test_the_prompt_golden_equals_the_built_request…`) and,
    separately, by the 100-day bound (`test_milestone_d_fallback.py`).
  - [x] *N4:* `consult_deadline_s` is keyed on the `social` tier's backend and applies to every consult of those
    seats, even one routed to another tier: stated in the field's description (`docs/reference` regenerated) and in
    `controller_for`.
  - [x] *N3:* one fresh luna session, 8 minutes, Market Town with trial-A check 10's setup (not the gate's
    conversation; `dialogue-memory-evidence/luna-session-20261208-n3/`, 13 calls, US$0.0063). 8 consults: 3 acted,
    3 chose nothing, 1 fell back, 1 dropped (a newer line before the submit).
    - The re-ask sentence fired once: an arrival consult whose fact "Bob Achterberg asked me, …" was
      `unsupported_fact` ("asked" is not in the line). The re-asked answer gave one recall per fact; its fact named
      Bob in full while the words did not (`fact_not_said`), so, descriptive, the words were kept without the recall
      (the consult was then dropped by a newer line, as designed).
    - The act was handed back once: a greeting to Grace whose words said "350", "07:19" and "07:11" while its facts
      named "Grace Liu" (the words say "Grace"): both recalls `fact_not_said`, so the numbers were uncovered (C4),
      re-asked once, and handed back by the safety rule. As designed and fail-closed; it shows the cost of C3 on
      full names, recorded for the operator's view, not changed.
  - [x] Ledger: the Qwen 9B (e) result recorded as a model limitation with its numbers and the 2026-12-07 ruling.
  - [x] The merge of main took main's `consult_inputs.prepare` (the seat's locale now set there) and gave the new
    lockstep seat the same ledger precheck before a re-ask (`lockstep.py`).
  - Local on this head: ruff, strict pyright, clippy `-D warnings` clean; Milestone D IC-8, the correction scenario,
    `b2_dry_case_*` 3/3, g16 ×4, the 100-day bound, the replay tests PASS; the whole cognition test directory with
    the real binary: 931 passed, 0 failed (`_evidence/b2-impl/heavy-12/real_py.log`).
- **Operator ruling, 2026-12-23 (#881): an act that says nothing is not refused for its citations.** This changes the
  2026-12-06 interpretation above ("C1, C2 and the digit safety rule apply to every act").
  - *The rule:* an `attempt`, `go`, `sleep`, `nothing`, or an `end` without words is not judged by its citations: C1 to
    C4 and the digit safety rule do not refuse it. A recall that fails is still left out of `recalls` and recorded in
    `quoted` with its outcome. Every act that delivers words, and every `fill`, is judged as before. A recall of the
    wrong shape is `malformed_recall` for every act, as before.
  - *Why:* H1 protects other people from an uncited number, and nobody hears these acts. In the v2.3 trial, famished
    people who chose food lost 12 of 77 such decisions to the fallback for quoting the prompt's own "Hunger: famished",
    which is not a memory line.
  - *`fill` is excluded* because publish-notice declares no delivered text although it publishes something.
  - *Measured by offline replay of recorded first answers, no model call:* 411 of the 15 393 first answers of the
    three v2.3 arms are no longer refused (first answers accepted: Market Town 36 % to 38 %, Larkfield 38 % to 42 %, notice arm 40 % to 42 %). At
    most 153 of 1 284 fallbacks go with them; the world may still refuse some of those acts.
  - *Comparability:* runs before and after this change differ in the acts of LM seats and in calls per decision. Name
    the version beside any comparison across it.
  - *Tests that changed their expectation:* in `test_recall_quotes.py`, the cyclic trace and the record of every claimed
    recall use a `nothing` act; they now read the kept proposal instead of an `Unattributed`. The recorded outcomes and
    tokens they pin are unchanged.
