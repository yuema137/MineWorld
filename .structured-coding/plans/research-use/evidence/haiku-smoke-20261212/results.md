# Haiku smoke check, 2026-12-12: results

Design: [`../../pr-haiku-backend.md`](../../pr-haiku-backend.md) §4. Run from the worktree
`/Users/yuema137/mineworld-worktrees/design-haiku` at `e4c93825b` (origin/main), macOS. The key came from
`~/.config/mineworld/secrets.env`, sourced inside each command and checked only with `test -n "$ANTHROPIC_API_KEY"`.
It was never printed, logged or copied. Every figure below was read off the scripts' own output. Cost is computed
at US$0.10 per 1M input tokens and US$0.50 per 1M output tokens.

| # | Script | Path | Setting | Schema | finish / stop_reason | in / out tokens | USD | Observation |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `haiku_smoke_sdk.py` | `anthropic` SDK 1.17.0, `max_retries=0` | thinking disabled, effort low | toy `{act(enum incl. end), say, recalls}` | end_turn | 407 / 49 | 0.000065 | `act = "end"`; keys come back in the schema's `properties` order |
| 2 | same | same | adaptive thinking (default), effort low | same | end_turn | 408 / 34 | 0.000058 | `act = "end"`, `recalls` without the final period |
| 3 | `haiku_smoke_adapter.py` | main's `AnthropicMessagesBackend` (DEP-33), unchanged | nothing sent (adaptive by default) | toy, with `maxLength`/`maxItems` (lowered) | complete | 378 / 56 | 0.000066 | main's adapter reaches `claude-haiku-5-5` with `anthropic-version: 2023-06-01`, temperature omitted, schema lowered |
| 4 | `haiku_smoke_schema.py` | main's adapter, unchanged | nothing sent (adaptive) | `SOCIAL_CHOICE_SCHEMA` | **length** | 604 / **256** | 0.000188 | **The visible text stopped at `"words":"Good night, Bob. Thanks for`. Thinking spent the 256-token cap.** |
| 5 | same | same | nothing sent (adaptive) | `choice_schema(go, amount, sleep)` | complete | 726 / 233 | 0.000189 | About 55 visible tokens out of 233. `recalls: []`: the memory line shown was not cited |
| 6–7 | `haiku_smoke_schema.py` again (see note) | same | nothing sent (adaptive) | same two schemas | output not captured in full | — | 0.000365 total | The second answer printed key order `act,to,words,offer,recalls,place,amount,minutes` |
| 8 | `haiku_smoke_off.py` | main's adapter plus a scratch `thinking: disabled` | **thinking disabled** | `SOCIAL_CHOICE_SCHEMA` | complete | 603 / 99 | 0.000110 | Full answer. One valid recall `{fact, quote}` |
| 9 | same | same | thinking disabled | `choice_schema(go, amount, sleep)` | complete | 725 / 116 | 0.000131 | Full answer. Nullable type arrays and nested recall objects are accepted |
| 10 | same | same | thinking disabled | the same schema with `recalls` moved last (#820's order) | complete | 725 / 118 | 0.000132 | Keys come back as `act,to,words,offer,place,amount,minutes,recalls`. No padding after `recalls` |

### Prompt caching (calls 11–14), added after the coordinator's caching request

`cache_profile.py` (offline, no network) profiled the CC-b Gate 1 luna cassette, the experiments' cost basis
(`/Users/yuema137/mineworld-worktrees/_evidence/cc-b/gate1/s1/calls.jsonl`; 201 calls, 6 LM seats, 1 world day):

- mean usage per call was 1 735 input and 84 output tokens;
- the system message (persona plus rules) is a median of 2 044 bytes, 38% of the request's bytes;
- there were 13 distinct system messages;
- **188 of 201 calls reused a byte-identical system message, and its schema, sent before**;
- the gap between same-system calls had a median of 7 s, and 188 of 188 gaps were under 5 minutes.

`haiku_smoke_cache.py` then sent the first 4 requests of that cassette's first seat to Haiku, in order. It used the
official SDK 1.17.0 with `max_retries=0`. The system message went as one text block with
`cache_control: {"type": "ephemeral"}`, with `thinking: disabled` and the request's own schema lowered into
`output_config.format`:

| # | input (uncached) | cache_write | cache_read | output | USD with caching | USD if uncached | luna on the same request (in / out, USD) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 11 | 1 346 | 1 154 | 0 | 83 | 0.000320 | 0.000291 | 1 519 / 34, 0.000345 |
| 12 | 1 369 | 0 | **1 154** | 104 | 0.000200 | 0.000304 | 1 538 / 256 (padded), 0.000615 |
| 13 | 2 126 | 0 | **1 154** | 46 | 0.000247 | 0.000351 | 1 822 / 256 (padded), 0.000672 |
| 14 | 2 886 | 0 | **1 154** | 43 | 0.000322 | 0.000426 | 2 107 / 256 (padded), 0.000729 |

Calls 11–14 cost **US$0.001090**. Readings:
- The cacheable prefix is 1 154 tokens, above Haiku 5.5's 512-token minimum. It holds the system text plus the
  rendered schema.
- **Haiku counts about 1.65–1.9× luna's input tokens for the same request** (2 500 against 1 519, up to 4 040
  against 2 107). This is more than the 1.3× tokenizer note alone predicts.
- luna's padded outputs (the #812/#820 defect) inflate its figures here. The design's comparison uses luna's
  measured 84-token mean output instead.

**Total: 14 calls, US$0.0024, which is inside the US$0.10 smoke allowance.** The total is the sum of the scripts'
printed per-script totals: 0.000123 + 0.000066 + 0.000378 + 0.000365 + 0.000372 + 0.001090 = 0.002394.

**Note on calls 6–7.** `haiku_smoke_off.py` imports helpers from `haiku_smoke_schema.py`, and that module runs its
`main()` at import. Importing it therefore repeated calls 4–5 once before calls 8–10. The repeat is counted and
charged here. Only its last lines were captured, so this table gives no per-call split for it.

## What this establishes (design §4)

1. The key works, and Haiku's native structured output works with main's request shape. The production decision
   schemas are accepted after `lower_schema`.
2. An answer's keys follow the schema's `properties` order. #820's recalls-last order therefore carries over to
   Haiku unchanged.
3. Under Haiku's default adaptive thinking, the 256-token output cap that the decisions carry is not safe. In calls
   4–5, thinking used 75–100% of the cap, and one of the two answers came back `length`. With thinking disabled,
   answers used 99–118 output tokens. This is the evidence behind D-H-3, which pre-registers `reasoning = "off"`
   mapped to `thinking: {"type": "disabled"}`.
4. Caching the system block is effective on real experiment requests. Every repeat call read the whole
   1 154-token prefix, and the session profile predicts reads on 94% of calls within a 5-minute TTL. This is the
   evidence behind D-H-11.
