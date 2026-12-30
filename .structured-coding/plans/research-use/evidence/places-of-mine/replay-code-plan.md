# The second replay: the text the code writes (AC-5 of `pr-places-of-mine.md`)

**Prepared on 2026-12-26, not run.** It waits for the operator's yes. Fixed before the first call; checksums in `frozen.sha256`. No world runs: stored thoughts are asked again, one step, with nothing following from the answer.

**To start:** write one line into `GRANTED` (who said yes, where, when), then `bash go.sh run`. It resumes after an interruption and prints the table and the reading, also into `table.txt`. The spend goes into the ledger.

**It is the last replay of this text.** If a mark fails, the text goes back to review.

## Why a second one

The first replay (`../replay-final`) failed the midday mark by 0.06 points (upper end 5.06, computed exactly). It also built its text by hand, and today's code writes 2,593 of 6,372 entries of the lists of places otherwise: a place whose name the person has not learned was `somewhere (2)` or `my home` there and is shown by its kind today (#871).

## What is asked

Both arms are written by the real code from the same 404 stored thoughts (`make.py`). `go.sh same` writes them again and compares.

| Arm | Code | |
| --- | --- | --- |
| **M** | `origin/main` at `38e7d13c5`; the same bytes at `9510f055b` (#947, #960) at `409625a50` (#931) and at `eaeb8ba07` (#982, #915) | the prompt as main writes it today, without the change |
| **F** | the branch of slice b (#949 b, on #953 and #960) | the same with `open_choice` and `place-uses` |

- With the switch off and no `place-uses` record, slice b's code writes M's prompts byte for byte.
- `go.sh differences` lists what differs between M and F: the rules of a-1, a-3 and a-4, and the line with the places. Settings and answer schema are equal in all 404. The answer schema and the settings are also those of the stored requests.
- One thing is added to the stored observation in both arms, because today's world discloses it to everybody: the tags on `ways`. In F also the `place-uses` record, with the words of the four packs. What a person remembers is the stored text, so an old memory line can still say `somewhere`.
- Model `claude-haiku-5-5`, 256 answer tokens, temperature 0.7, as stored.

| Prompts, the same as before | People | Answers to each, in each arm |
| --- | --- | --- |
| 239 at night, of those who did not sleep in the first 24 hours | 63 | 3, as before |
| 148 at midday, rested, away from home | 79 | **6** (before: 2) |
| 17 of Wes, who has no home | 5 | 3, as before |

3,312 calls. **Estimate US$0.72 to 0.87; the script stops itself at US$0.97,** counting every call in flight at the dearest it can be. The grant asked for is US$1.00.

M is asked anew. The stored answers of the first replay are not used, because they answered another prompt. The arms are asked mixed in time, so a change of the model would meet both. That makes "the stored prompt asked again" unnecessary.

## Marks

They are those of the first replay. F minus M in percentage points.

| Mark | Passes when |
| --- | --- |
| Night, sets out for home | at least 10, and the interval above 0 |
| Midday, sets out for home | the upper end below 5 |
| Night, sets out for the workplace, those whose list says "I work there" | the upper end below 5 |

- **All three pass:** slice b's text may go into the starting prompt.
- **Any one fails:** the text goes back to review and is not put into the starting prompt.
- **INCONCLUSIVE, no verdict:** an answer is missing after the stop or failures.
- Reported without a mark: midday, workplace; "nothing" and speaking; Wes; home with every prompt weighing the same.

**One mean per person, as before.** Each person counts once, with the mean over their prompts, whether they have one prompt or four. At midday 10 of 79 people have one prompt and 69 have two. So one person with one prompt weighs as much as one with two. This is kept because people are what the interval is about, and because changing it now, after the first result, would be choosing the measure by its outcome.

**The interval is exact.** 95 % over people: the 2.5 % and 97.5 % points of the exact distribution of the resampled mean. There is no random draw and no seed. `try.py` holds it to all 3,125 resamples of a small case and to the first replay's midday figures (1.90 and 5.06).

**Answers are understood alike in both arms:** a place by its label, as listed, or without its brackets. "Home" for Wes is the place where his day ends.

## How likely midday is to pass (`power.txt`, computed before any call)

Made runs with the first replay's figures: 79 people, 1.3 % going home without the change. The answer depends on how the effect is spread over people, which nobody knows.

| True effect at midday | Spread | With 2 answers | **With 6 answers** |
| --- | --- | --- | --- |
| none | any | 99 to 100 % | **100 %** |
| +1.9 (as measured) | everybody a little | 67 % | **98 %** |
| +1.9 | a few people, half the time | 44 % | **74 %** |
| +1.9 | one to three people, always | 29 % | **44 %** |
| +3.0 | everybody a little | 32 % | **70 %** |
| +3.0 | a few people, half the time | 15 % | **12 %** |
| +3.0 | one to three people, always | 1 % | **0 %** |

**In plain words:** if the true effect is +1.9, which is well below the limit of 5, this replay still fails somewhere between 2 and 56 times in 100. In the first replay the whole difference came from 3 of 79 people, which speaks more for the lower rows than for the first. More answers per prompt do not help when few people carry the effect; only more people would, and all people with such prompts are already in. A FAIL at midday therefore means "5 points cannot be excluded", not "the text sends people home at noon".

## What it cannot show

Whether people sleep more in a running world: a walk home is a wish and one step. The three days, what comes after arriving, and effects between people are left to the smoke run (AC-6 to AC-8). The 239 night prompts were chosen because these people did not sleep, so the effect may be larger there than in everybody. A few prompts are the same text in several sessions (7 prompts of two people at night, 2 of Wes, none at midday). They are kept, as before, as that person in each session.

## Files

`make.py` (writes the prompts), `prompts-M.jsonl`, `prompts-F.jsonl`, `differences.py`, `replay.py` (plan, power, run, table), `try.py` with `try.txt` (made answers: each mark failing alone, the dearest calls, a second start, the exact interval), `power.txt`, `go.sh`.
