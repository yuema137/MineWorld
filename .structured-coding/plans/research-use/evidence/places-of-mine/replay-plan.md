# Replay probe: why do sleepy people away from home not set out for home? (EXPLORATORY)

Written 2026-12-24, before the first call. Model `claude-haiku-5-5`, as in the stored sessions. Hard stop US$3.00 in all; the script stops itself at US$2.80, counting calls in flight at their dearest.

**Question.** 59 of the 67 who did not sleep in their first 24 hours had their home on the list, were asked while sleepy, and did not go. Is it what our prompt says, or the model's choice?

**Prompts.** Stored first requests of the seven sessions (`v23-mt-s101..105`, `v23-lf30-s101/102`), byte for byte, with the stored settings.
- *Night:* thoughts prompted by a change of the sleepiness word (drowsy or worse), awake, away from home, before 07:00 of the first night. Per person the first at each word, then the next ones, at most 4. All 63 non-sleepers with a home, and the 22 who slept later that night and had such a thought (among them those who did go home).
- *Wes, 4 sessions:* no home; the fact is put at The Flats, where his day says he stays, if it is on his list. Reported apart and in no total.
- *Midday:* 11:00 to 14:00 on any day, `alert`, away from home, not spoken to; at most 2 a person, picked by a fixed seed.

**Arms, on the same prompts**
- `S` as stored.
- `K` one fact in the place list, at the person's own home: `The Flats (my home)` becomes `The Flats (my home; I can sleep there)`, `my home` becomes `my home (I can sleep there)`. Nothing else changes.
- `R` without the clause `; when it says nobody, choose "nothing"`.
- `KR` both.

Night prompts 3 times an arm, midday 2 times. Order: draw by draw, prompts shuffled, the arms of a prompt together, so an early stop leaves the arms balanced.

**Measure.** The first answer to each request, no second attempt: go home; go elsewhere; go to where they are; say; nothing; attempt; unreadable. Each person's mean first, then the mean over people. Differences between arms are paired by person; 95 % intervals resample people (10,000 times).

**Main comparison:** the 63, night, home in `K` minus `S`. **Second:** `R` minus `S`. Everything else is description.

**What each outcome means**
| Outcome | Reading |
| --- | --- |
| Interval above 0 and difference at least 10 points | what is left out (K) or the clause (R) is a cause, and ours |
| Upper end below 10 points | not the main cause; with this prompt the model prefers to stay |
| Anything else | undecided |
| Midday, `K` minus `S`: interval above 0, or 5 points or more | the line pushes; a gain at night cannot be read as knowledge |
| `S` differs from what was stored by more than 5 points in the share going home | the replay does not reproduce the runs; compare arms only |

**Limits.** Single decisions, not lives: nobody walks, arrives or sleeps. Two towns, one model. Prompts of one person are alike, hence intervals by person; people of one session share a world, which the intervals ignore. A sleepy person who sets out may still not arrive.
