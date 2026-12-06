# PR design — dialogue B2: one recall per stated fact, value-checked (DRAFT, not frozen)

**Status:** DRAFT, 2026-12-06. **Not approved; do not implement.** It waits for the operator's ruling on `max_calls`
1 → 2 for content re-asks (§3), which the coordinator is taking to the operator. Branch: `mvp0/pr-dialogue-b-followup`
(the #565 follow-up). #565 is unchanged and merges as certified on Qwen.

**Why.** LM acceptance must pass on both the local Qwen 9B pin and `gpt-5.6-luna` (operator, 2026-12-06). On luna, the
gate fails criterion (e) only. Turn 7 quoted the correction line "Same locker code" as the source of the code, a line
that *mentions* the code without *stating* it (`pr-playable-dialogue-memory.md` §11.28). Wording alone fixed luna but
not Qwen. A structured recall with a value check passed luna on the first try and Qwen after one re-ask (§11.30
probes). This design turns that probe into the controller's contract: attribution checked mechanically and
independently of the model.

## 1. Answer schema

`recalls` items change from `{"quote": "<words>"}` (DM-20261128-4 A2′) to:

```json
{"fact": "<one fact the answer states, as the answer states it>",
 "quote": "<words copied from the one memory line that states that fact>"}
```

- Both keys are required; `additionalProperties: false`; at most `RECALLS_MAX` (8) items. One item per stated fact;
  the prompt says so, and an answer stating no remembered fact has `recalls: []`.
- `RECALL_SCHEMA` (`controller/choice.py`) changes. It is shared by `SOCIAL_CHOICE_SCHEMA`, `choice_schema(...)` and the
  filler schemas, so every act uses the same item shape. A shape other than exactly `{fact: non-blank string, quote:
  non-blank string}`, including the retired `{"quote"}` and `{"memory": N}`, is `malformed_recall` (never repaired), as
  in A2.
- Quote resolution is unchanged (A2′ with §11.14, §11.17 and §11.20): `MemorySection.quoted`, then, for a quote held
  only by one line of mine, `trace`. The quote must name exactly one citable line, or a single traced set of sources.

## 2. The value check (the part that can go subtly wrong)

A resolved recall is **supported** when the fact's *value-bearing tokens* all appear, as whole tokens, in the
`normal_words` of the line the quote resolved to. For a traced recall, they must appear in at least one of the traced
source lines, and the sources that hold them are the recall's sources.

**Value-bearing tokens**, deterministically, from `normal_words(fact)` (NFKC, case-folded, `\w+` runs):

1. Every token containing a digit is value-bearing, always. `CSK-9106` gives `csk` and `9106`; `9106` carries a
   digit. A code or number must be written out in the line, so "Same locker code" can never support "CSK-9106".
2. Every other token is value-bearing unless it is
   - in the closed **stop list** (`memory/attribution.py::STOP_WORDS`, English: articles, pronouns and possessives,
     auxiliaries and copulas, prepositions, conjunctions, and a few discourse words such as `now`, `still`, `same`,
     `again`, `yes`, `no`, `just`, `also`, `here`, `there`); or
   - **already in the trigger's words** (the question being answered), unless it carries a digit.

Example, turn 7 (trigger "Where is my bag now, and what is my locker code?"):

| Fact as stated | Value-bearing tokens | Line #284 (code + old place) | Line #340 (correction) |
| --- | --- | --- | --- |
| "Your bag is at the harbour" | `harbour` (`your`, `is`, `at`, `the` stop; `bag` in the trigger) | not there → refused | there → **supported** |
| "Your locker code is CSK-9106" | `csk`, `9106` (`locker`, `code` in the trigger) | there → **supported** | not there → refused |
| "Your bag is at the theatre" (stale) | `theatre` | there → supported, but criterion (d) catches the stale place in the words | not there |

**Why this definition.**
- *The value is what the answer adds beyond the question.* The subject of a fact ("bag", "locker code") usually
  comes from the question; the value ("harbour", "CSK-9106") is what the speaker must have said. Subtracting the
  trigger's words turns "check the value" into a set operation without parsing the sentence. Digits are exempt from
  the subtraction, so a question that already carries a number still requires it in the source.
- *Closed stop list, not a frequency or model judgment:* reviewable, deterministic, unit-testable. Pronoun and
  copula shifts ("your" against "my", "is" against "'s") are exactly what the first B probe's over-strict checker
  tripped on (§11.30), and they carry no value.
- *Proper-noun detection was rejected:* `normal_words` case-folds, the model's casing is unreliable, and place
  values in this world are lower-case common nouns ("harbour", "bakery").
- *Fail closed on paraphrase:* "harbor" against "harbour" is refused, and the re-ask (§3) says why. A model that
  paraphrases a value has not quoted it.

**Degenerate facts.** When no value-bearing token remains (for example "you told me before"), the recall is supported
by resolution alone and recorded with the outcome `no_value`. This is counted, never silently accepted as evidence of
a value (see Q4).

**Locale.** The stop list is English, matching the prompt. A seat's `locale` (`Situation.of(..., locale=...)`) selects
its list; other locales are a later addition (Q3).

## 3. The single content re-ask, and the caps

- An answer with any **unsupported** recall (value missing, or a quote naming no single line) is a content failure
  `unsupported_fact`, re-asked once under the existing content retry layer, with the reason (which fact, which line).
  The re-ask is the same mechanism a schema failure uses today (`Reask`).
- **This needs `max_calls` 1 → 2 for content re-asks** (the ruling being sought; §6 fixes 1). Transport and semantic
  retries stay as they are.
- **Caps are unchanged:** `CALL_CAP` 8 (warm-up included) and the gate ledger's 7 per wall hour.
- **Budget pressure, measured and stated.** Gate 9 (Qwen) used all 8: warm-up 1, 5 answers, and 2 in-flight
  preemptions, which are now rarer after §11.17 (2)'s greeting fix and (3)'s charging. luna needed no re-ask in the
  probes; Qwen needed one on a multi-fact answer. Expected Qwen budget: warm-up 1 + 5 answers + one re-ask on each
  multi-fact turn (turns 2 and 7) + 0–2 preemptions = 8 to 10, which **can hit the cap**. The loud budget rule (§11.8)
  then fails the gate visibly; it never passes with a turn missing.
- **Recommended guard (Q2):** before a re-ask, the controller asks the gateway's precheck whether a call is affordable.
  If not, it keeps the answer with its supported recalls and marks the rest `value_missing`, with no call. This uses
  the existing ledger precheck and adds no cap.

## 4. A fact still unsupported after the re-ask

**Kept in the words, refused as evidence.** The answer stands (the words were already validated), the unsupported
recall is dropped from `recalls` and recorded in `Quoted` with the outcome `value_missing`, and the consult is
`acted`. Criterion (e) then fails if a source is missing: honest, visible, measured.

Rejected alternatives:
- *Editing the words to remove the fact:* the controller never rewrites what the model said, and a partial sentence
  can mislead worse than an uncited one.
- *Handing the consult back to the rule controller:* this loses a correct reply to punish a citation. It is today's
  answer to an invalid act, not to a weak citation.

## 5. Records, goldens and recordings

- `Quoted` gains `fact: str` and the outcomes `value_missing` and `no_value`; `sources` stays.
- The decision log is unchanged otherwise; older logs parse, since new fields are left out when empty.
- **Prompt and schema goldens to update:** `tests/fixtures/social_choice.schema.json`, `fill_choice.schema.json`,
  `prompt_request.json`, `prompt_request_attributes.json`.
- **Scripted stubs:** `milestone_d_cognition.cited` and `correction_cognition._say` emit `{fact, quote}`.
- **Re-recordings, with the scripted stubs, no model:**
  - the Milestone D cassette and decision log (`record_md.sh` route);
  - the price-clerk cassette (`PRICE_REPORTER_RECORD=1`).
- **Cassette format:** no change; cassettes store requests and answers verbatim.
- **Tests to rewrite:**
  - `test_recall_quotes.py` and `test_schema_fallback.py`'s schema case: item shape.
  - `garbage.py`'s recall rows.
  - The gate fixtures (`gate4/6/7_turn7_memory.json`) are reused unchanged as resolution inputs.

## 6. Acceptance

1. **Unit:** `value_tokens` on the table above, digit exemption, stop-list words, trigger subtraction, the degenerate
   `no_value` case, and NFKC and case.
   - Planted mutations to catch: no trigger subtraction (`bag` required, wrongly); digits subtracted (a question's
     number not required); stop list ignored (the pronoun shift refused); value checked against the quote instead of
     the resolved line (a fabricated quote supporting itself).
2. **Dry scripted case**, new, `correction_memory.rs`:
   - a stub variant answers turn 7's code fact with a mention-only quote ("Same locker code");
   - the controller refuses it (`unsupported_fact`) and re-asks;
   - the stub answers correctly on the re-ask;
   - (e) holds, with 2 calls charged for turn 7, inside the cap.

   A second stub that stays wrong ends `acted`, with `value_missing` and (e) failing.
3. **Gates:** the same §6 live gate, the same scenario and scoring, **once on the Qwen 9B pin** (under the
   coordinator's pause) **and once on `gpt-5.6-luna`** (preset `openai`, metered, cassettes). Both must pass (a)–(f);
   the luna spend is recorded in `spend-ledger.md`.
4. **Rubric:** unchanged. (e) stays "both source lines are shown and cited by valid recalls". B only makes "valid"
   stricter: a recall must contain the value it supports.

## 7. Scope: who is affected

- **Rule controller and motivated (rule-based) controllers: unaffected.** They neither build prompts nor parse model
  answers; `SocialChoice` and `validate` are used only by LM seats. No world, server, protocol or System Pack change.
- **LM seats: all acts.** `say` carries facts. `attempt`/`go`/`sleep`/`fill` may carry recalls with the same shape,
  usually `[]`.
- **Hosted backends:** the schema remains closed and strict-mode compatible (two required string keys).

## 8. Fit with the memory architecture (`research-use/memory-architecture.md`, M1′, M2, MA-1, MA-4)

B is a step toward the planned architecture, not a detour.
- **M2 beliefs** are `(subject, slot, value, source type, cites, …)`. B's `{fact, quote}` with a resolved source and a
  checked value is the per-reply form of a **told-by belief**: the stated value is checked against the utterance that
  carries it, and the citation is that utterance. MA-4 plans "model-proposed beliefs … quote-anchored": each proposal
  carries a quote that must resolve to exactly one held `spoke` line. That needs the same "the value is in the cited
  line" check, so B's `memory/attribution.py::value_tokens` is the shared piece MA-4 will reuse.
- **M1′ source type** (`witnessed` / `told-by <speaker>` / `read` / `mine`): B already refuses `mine` as evidence of
  what someone told me (§11.17) and traces it to its told-by sources (§11.20). That is the source-monitoring
  behaviour M1′ formalizes. When MA-1 lands, the `said_from` provenance moves from the decision log into the home
  (schema 7), and B's trace reads it there unchanged.
- **E-1, attribution accuracy** ("a planted told-by fact is attributed to its speaker, not to the hearer's own line";
  "share of replies whose recalls hit the stating line") becomes directly measurable from B's `Quoted` records:
  supported, `value_missing`, `no_value`, traced.

## 9. Open questions, each with a recommendation

| # | Question | Recommendation |
| --- | --- | --- |
| Q1 | `max_calls` 1 → 2 for content re-asks only? | **Yes**, the content layer only; transport and semantic stay. Without it, Qwen's first-try combined fact leaves turn 7 uncited. |
| Q2 | When the ledger cannot afford a re-ask? | **No re-ask**: keep the answer, mark the rest `value_missing`, no call (the existing precheck). The caps stay 8 and 7 per hour. |
| Q3 | Stop lists for other locales? | **English only now**, keyed by the seat's `locale`; add a locale's list with its prompt translation. |
| Q4 | A fact with no value-bearing token? | **Supported by resolution alone, recorded `no_value`**, never counted as a checked value in E-1. |
| Q5 | Where does `value_tokens` live? | **`memory/attribution.py`**, beside `normal_words`, so MA-4's belief proposals reuse it. |
| Q6 | Keep the §11.29 clarified sentence? | **Drop it** when B lands: the schema and the re-ask reason now carry the rule, and the sentence changed neither model (§11.29, §11.30 A0). |
| Q7 | Per-fact recalls for non-`say` acts? | **Same shape, usually `[]`**; no separate schema per act. |
