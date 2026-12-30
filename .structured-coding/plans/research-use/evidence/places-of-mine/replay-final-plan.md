# Replay of the final text (item 17e; AC-5 of `pr-places-of-mine.md`)

**Prepared, not run.** It waits for the operator's yes. Fixed before the first call; checksums in `frozen.sha256`. No world runs: stored thoughts are asked again, one step, with nothing following from the answer.

**To start:** write one line into `GRANTED` (who said yes, where, when), then `bash go.sh run`. It takes a few minutes, resumes after an interruption, and prints the table and the verdict, also into `table.txt`. The paid grant is also entered in the spend ledger.

## What is asked

- Model `claude-haiku-5-5`, settings, schema, sampling and seed of each stored request, unchanged.
- **Prompts** (those of `../replay-home`): 239 at night of the 63 people who did not sleep in the first 24 hours; 148 at midday, rested; 17 of Wes, who has no home.
- **Arm F, the final text:** 3 answers at night and for Wes, 2 at midday: 1,064 calls. Compared with arm S of the first replay (the stored prompt; same prompts, same number of answers).
- **Arm S again,** 1 answer to each night prompt: 239 calls, about US$0.05. **An addition to AC-5.** It shows whether the model still answers the old prompt as it did then. Without it, a change of the model would look like an effect of the text.
- **Cost:** 1,303 calls, about US$0.27. The script stops itself at US$0.48, counting every call in flight at the dearest it can be; the grant is US$0.50.

## The final text

a-1, a-3, a-4 of #953; a-2 (the place one stands in is not listed); the kinds of #939 in brackets; b-4: `my home; I can sleep there`, `I work there` at the workplace. "I can sleep there" stands at those of a person's own places (home, the day's places, work) that are residential, which is the town's rule. `plan.txt` shows the changes for one prompt of each set. `go.sh check` compares the rules with the code of #953 at `d2f106d99`: for all 404 prompts the edits are exactly what the switch changes, and with the switch off the code writes the stored rules. **Not checked against code:** a-2 and b-4, since slice b is not written; if its text comes out otherwise, this replay has to be prepared again.

## Marks

F minus S in percentage points, one mean for each person, interval of 95 % over persons (10,000 draws).

| Mark | Passes when |
| --- | --- |
| Night, sets out for home | at least 10, and the interval above 0 |
| Midday, sets out for home | the upper end below 5 |
| Night, sets out for the workplace, the 25 people whose list says "I work there" | the upper end below 5 |

Reported without a mark: midday, workplace; "nothing" and speaking in every set; Wes.

- **All three pass:** slice b's text may go into the starting prompt.
- **Any one fails:** the text goes back to review and is not put into the starting prompt. No second replay with changed wording under this grant.
- **INCONCLUSIVE, no verdict:** an answer is missing after the stop or failures, or "S again" differs from S by more than 5 points at night.

## What it cannot show

Whether people sleep more in a running world: a walk home is a wish and one step. The three days, what comes after arriving, and effects between people are left to the smoke run (AC-6 to AC-8). The prompts are of v2.3's build, before #871 and #910. The size of an effect in one step is not the size over a day. AC-5 is one replay on known prompts: the 239 were chosen because these people did not sleep, so the first replay's effect on them may be larger than in everybody.

## Files

`final.py` (plan, run, table), `check.py` (against the code), `try.py` with `try.txt` (made answers: each mark failing alone, the model having changed, the dearest calls, a second start), `go.sh`.
