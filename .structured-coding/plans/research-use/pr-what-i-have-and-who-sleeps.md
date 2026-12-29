# What a person reads about themself, and about sleepers

**DRAFT, not approved. Nothing here is built.** Four small changes, separable.
**Evidence:** 990 pages that 11 model people read in one simulated day of Market Town (`da-arm2`, seed 900, `origin/main` of 2026-12-29). One day of one town: EXPLORATORY.
**Binding:** `ENGINEERING_RULES.md` §23, `ARC-396` (the pack that owns a thing words it), `ARC-417`, [`pr-da-words-and-act.md`](pr-da-words-and-act.md).

## 1. What was found

| The page today | What happened |
| --- | --- |
| Belongings show only as offers ("give Soup to Bob"). My money shows nowhere | On 147 pages of hungry people with food in hand, they ate twice and talked 110 times |
| My own meal is remembered as `items-consumed at somewhere, with me` | Nobody can read in this that they drank the coffee |
| "I can talk to: Erin Walsh, Vera Lindgren", though Vera sleeps. No page says that talk wakes her | With only sleepers on that list, 7 of 23 decisions woke one. With somebody awake on it, 0 of 94 |
| "Good night" with `sleep` comes back: "I cannot lie down to sleep while I am still speaking" | 9 of 9 such answers failed. Without words 17 of 17 worked |

These counts do not prove the cause; §4 tests the first and the third.

## 2. The four changes

Only what a person would see or know stands in a line: **no reminder, no advice.** The words are proposals.

**A. What I have with me**

```text
With me: Soup, 2 × Apple, Bread (1 of 3 portions left).
My money: $24,996.50.
```

**B. What I did, in plain words**

```text
Day 1 20:18: I used up one Coffee.
Day 1 20:28: I drank Coffee.
Day 1 23:32: I fell asleep at The Flats.
Day 2 07:00: I woke at The Flats because Erin Walsh spoke to me.
```

**C. Who is awake and who sleeps**

```text
People here: Erin Walsh
Asleep here: Vera Lindgren, Bob Achterberg. Talking to them wakes them.
I can talk to: Erin Walsh
```

Nothing is forbidden: an answer that names a sleeper is accepted and wakes them, as now, and the rules of the page say that both lists may be named. Where the world's rule says that talk does not wake, the sentence says that.

**D. Sleep waits for my last word, as a walk does.** This changes one row of D-DA-1 in `pr-da-words-and-act.md`, **which is frozen**:

> If the words were accepted, the sleep is held and sent once, when my line has ended. If they were refused or dropped, it is sent at once. If I decide something new before that, the held sleep lapses, and my page says that I have not lain down.

The world's rule stays: nobody falls asleep while speaking. If the other person answers, that can still wake the sleeper.

| | Who owns the words | Tokens a call (today 3,565) | A world without the pack |
| --- | --- | --- | --- |
| A | `inventory`; `economy` for the money. Each gives a sentence about its own state, and the Controller prints it without knowing what it is, as with `ARC-417` | about 25 | no such line |
| B | the pack of the fact: `inventory` (used up), `consumption` (ate, drank), `sleep` | about 0: each line replaces one as long | no such fact |
| C | `sleep` the sentence, from its rule where I am (`woken_by_talk`). The Controller sorts the names by the `asleep` record it reads today | about 5: 40 on the 12 % of pages with a sleeper | today's page |
| D | the Controller, as for the walk; only for its own two-part answer | saves a call each time | sleep is not offered |

- A lists at most 8 kinds, then "and 3 other kinds", and says "nothing" when I hold nothing. It replaces "Food I have started: …".
- A and B belong to phase FR-2 of [`pr-fr-worded-facts.md`](pr-fr-worded-facts.md) §11, which is approved. New are the words, and doing them first.
- D, to check first: a lockstep seat cannot wait inside a step. If it gets no step when the line ends, the work stops and comes back here.

## 3. Acceptance, free of charge

| | |
| --- | --- |
| A, B, C | The 990 stored pages are written again. Only these lines differ; no line shows an entity id or is cut; the average grows by at most 45 tokens |
| A | The line equals what the world holds for me, also with nothing, a started food, and more than 8 kinds |
| B | These kinds leave the list of unworded facts. Alice's coffee of 20:18 reads as above |
| C | A town where talk does not wake says so. Without `sleep` the page is today's, byte for byte |
| D | The nine answers again, with a scripted model: 9 of 9 sleep, once, after the words. Also with words refused, a new decision while waiting, and a restart while waiting |

Every test has a planted fault that it must catch. **All four merge only after the last paid run**; runs before and after are not comparable.

## 4. A cheap measurement before a full run

Stored thoughts are asked again, one step, old page against new, as in `pr-places-of-mine.md` §9. No world runs. Each page is asked three times each way, mixed in time.

| Pages | Number | Counted |
| --- | --- | --- |
| Hungry, food in hand, from this day | 147, of which 119 are Erin's and Ivan's | how many eat, with A and B |
| The same from five earlier three-day runs, at most 6 a person and run | 271, from 46 people-in-a-run | the same, over more people |
| Somebody asleep is here, from this day | 123 | how many speak to a sleeper, with C; how many speak to somebody awake |

3,246 calls at about US$0.00043 (`claude-haiku-5-5`): **about US$1.40, stop at US$1.70.** The first row alone is about US$0.38, but it is mostly two people.

- **Marks, fixed before the first call:** the difference has a 95 % interval, over people, that lies above 0 for eating and below 0 for speaking to sleepers.
- **No effect is also a result.** The lines are there so that people know what they have, not to make them eat. They would stay.
- **It cannot show** what follows over a day, or which of A and B did it. D needs no model.

## 5. Questions for the operator

| | Question | Recommended |
| --- | --- | --- |
| Q-1 | Shall people read what they have with them, their money, and their own acts in plain words (A, B)? | Yes |
| Q-2 | Shall sleepers stand apart, with the truth that talk wakes them (C)? | Yes |
| Q-3 | Shall "good night" and sleep work in one answer (D)? It changes a frozen rule | Yes |
| Q-4 | May §4 be paid, at most US$1.70, once A to C are built? | Yes |
| Q-5 | Shall people know how filling each food is, for example "Soup: a meal; Apple: a snack"? Grown people know this, but it is knowledge, not something they see on the shelf | Decide after §4: together with A it could not be told apart. It is in none of the four changes |

**Work once approved:** three PRs: A with B, then C, then D.
