# PR: the word for wanting company does not turn on one point (#1051)

## DRAFT. Not frozen; nothing here is implemented.

**Issue:** #1051. **Owner:** `motivation`. **Audit base:** `origin/main` at `2e4d29800` or later.
**Evidence date:** 2026-12-29, one recorded smoke session (`da-arm2-s900`: 11 model people, one day). EXPLORATORY: one
session, no comparison between arms.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1, E-2, E-4); `ARC-398` (when a band changes, its person thinks); `ARC-401`;
[`pr-mt1-traits-social.md`](pr-mt1-traits-social.md) D-MT1-3, D-MT1-5, D-MT1-6.
**Lands:** after the last paid run of the current experiment. It changes what a model reads and when it is asked.
**Decision record:** the next free `ARC` number when it is implemented.

---

## 1. The cause

The social balance runs from −1 000 (had more than enough company) to +1 000 (alone too long). The word is read from it
with one mark in both directions: `wanting company` at 300 and above, `content` below. A crossing is an occasion to
think.

1. Alone, the balance rises about 1.3 points a minute near 300. At 300 the word becomes `wanting company` and the
   person thinks.
2. They are often near somebody and speak in that same second. In conversation the balance falls about 10 points a
   minute.
3. One second later it stands at 299. The word becomes `content`, and the person thinks again, one second into the talk.
4. The talk ends, the balance climbs back over 300, and it starts again. Alice went through this six times between
   17:18 and 21:41.

**The word turns too easily; the need does not fill too fast.** One spell of talk (median 222 seconds) moves the
balance 35 points, and the largest moved it 155 of 1 000. What makes the word change is one point.

### 1.1 Hunger and tiredness, by the same measure

175 thoughts of the session began with a feeling. "Returns" counts a word that goes back to the one before it.

| Feeling | Thoughts | Returns within a minute | Returns within an hour | What moves it down |
| --- | ---: | ---: | ---: | --- |
| company | 79 | 20 | 42 | a second of talk, by a fraction of a point |
| hunger | 43 | 4 | 5 | a bite: mostly 60 to 290 points between two pages |
| sleepiness | 47 | 0 | 2 | sleep, and the hour of day; read on a grid |

`peckish` also becomes `fine` seconds later, but there the person has really eaten. All three share the threshold
code. Only company falls continuously, from an act that starts at the very moment the mark is crossed. The repair
therefore belongs to the balance `motivation` owns. Hunger and sleepiness belong to `needs` and stay as they are.

(The issue counted 22 changes from `wanting company` to `content` within a minute. The table counts only returns, so
the first change of a person's day is missing from it. The replay below counts every fall within a minute of a rise: 24.)

## 2. The replay

The balance of all 11 people was computed again for every second of the day from the recorded conversations and the
pack's own rule. It equals the recorded value on all 998 pages compared. Today's rule gives 80 changes of word while
awake, against 79 recorded thoughts. Each candidate then read the same day.

| Rule | Changes of word | Falls within a minute | Awake hours `wanting company` or `lonely` | of which `lonely` |
| --- | ---: | ---: | ---: | ---: |
| today | 80 | 24 | 114.4 | 34.6 |
| **A, margin 25** | 55 | 0 | 117.2 | 35.2 |
| **A, margin 50** | 37 | 0 | 121.8 | 35.2 |
| **A, margin 100** | 20 | 0 | 133.2 | 39.2 |
| **B, talk fills twice as fast** | 44 | 0 | 74.8 | 26.1 |
| B, three times as fast | 42 | 1 | 52.2 | 22.2 |
| **C, word read every 5 minutes** | 29 | 0 | not computed | not computed |
| ease only when the talk ends | 80 | 8 | 116.2 | 34.7 |

**Limit.** The conversations are held as recorded. With fewer thoughts, or another word on the page, the people would
have spoken at other times. The replay shows what a rule does to a given day, not how people will behave. Of the 175
feeling thoughts, about 132 would remain under A with 50: 43 fewer.

## 3. The candidates

### A. Two marks: one to begin feeling it, one to stop (recommended)

A word begins at its mark, as today. It eases only when the balance is `felt_margin` points below that mark. With 50,
`wanting company` begins at 300 and ends below 250; `lonely` begins at 600 and ends below 550.

- **Reason.** A want is not switched off by the first second of what satisfies it. In the boundary model of eating
  (Herman & Polivy 1984, in *Eating and Its Disorders*; known text, not read again), hunger and satiety are two
  separate boundaries with a zone between them. That is an analogy from eating; no source was found that measures it
  for company. The project's `health` design uses the same shape (`recover_margin`).
- **What 50 means.** At the pack's own rates, about 5 minutes of talk to feel content again, and about 38 minutes alone
  before the want returns. With 25: 2.5 and 19 minutes. With 100: 10 and 73. These are for the unscaled half-lives; a
  person's E–I score lengthens or shortens them. **The number is authored, not measured.**
- **Nobody stops feeling lonely who should not.** Words begin exactly when they do today and end later or at the same
  time, so at every instant the word is today's or a stronger one. The cost is the opposite: people say they want
  company for 7 hours more, in 187 awake hours of 11 people.
- **Against §23.** It is not a cap or a cooldown: no time is counted and no thought is withheld. It is a rule about the
  feeling. It names no act, no person and no hour, and it applies to both owned urges alike.

### B. A minute of talk gives more company

Halve `contact_half_life` to 45 minutes. A setting, no code.

- **Reason against.** The need does not fill too fast or too slowly by any source we have: neither paper behind the two
  half-lives gives one. B changes how lonely everybody is in order to quiet a word.
- **It takes loneliness away from people.** Hours of `wanting company` or more fall by a third. Alice, who has 4 today,
  has none.
- The one-point mark is still there: at three times the speed a quick fall is back, and the wish
  for solitude begins three times on a day where today it never does.

### C. Read the word every few minutes

The sleep urge and the eased hunger are already read on a 15-minute grid. For company 5 and 15 minutes both give 29.

- **Reason against.** For sleepiness and hunger the grid samples a slow curve. Here it would hide a real event: whether
  a talk is noticed depends on where it falls between two readings, not on how much company it gave. A balance that
  stands near the mark can still turn at each reading.

## 4. What A changes

| Where | Change |
| --- | --- |
| `interactions.rs` | parameter `felt_margin`, points, 0 or more; below the first mark and below the gap between two marks, otherwise refused at load with its line. 0 is today's rule |
| `component.rs` | the balance keeps the two bands (company, solitude) it had when it was last folded. A save without them reads them from the level |
| `derived.rs` `social` | band now = the higher of the plain band at the level now, and the kept band eased by the margin. Between two facts the balance moves one way only, so this is exact with no further history |
| `next_change.rs` | none in the search itself: the band still changes one way between facts. It finds the later instant |
| disclosure | same shape. `intensity` 270 may now stand beside `wanting company`: readers take the word or band and never compare the number to a mark. To audit in the clients and Controllers at implementation |

Rule people (`drive`) read the same band. They would go on wanting company for the first minutes of a talk instead of
one second. A free `drive` run before and after must show the count of conversations, invitations and walks.

## 5. Acceptance (proposed)

| Id | Criterion |
| --- | --- |
| AC-CW-1 | A person at 300 who begins to talk stays `wanting company` until the balance is under 250, and is asked at that instant, not one second after the first word |
| AC-CW-2 | The same for `lonely`, and for both words of solitude, by one test over all marks |
| AC-CW-3 | At `felt_margin: 0` every record and every occasion equals today's, on a recorded world |
| AC-CW-4 | Stopped and resumed between the two marks, on the way up and on the way down: the same word as without the stop |
| AC-CW-5 | The published next change equals a scan of every second, over seeded balances, rates and margins |
| AC-CW-6 | A margin that reaches the mark below it is refused at load |
| AC-CW-7 | The replay of §2 through the built code gives the table's counts |

Planted mistakes that must fail: ease at the mark itself (1); margin on the rise too (1, 3); kept band not saved (4).

## 6. Questions

| Id | Question | Recommended | Cost of the recommendation |
| --- | --- | --- | --- |
| Q-CW-1 | Somebody wants company and starts to talk. Today they feel content after one second. Should the feeling ease only after a few minutes of company? | Yes (A) | people say a little longer that they want company |
| Q-CW-2 | How much company until it eases: about 2.5, 5 or 10 minutes of talk? | about 5 (margin 50) | our own number; no study gives one |
| Q-CW-3 | On in every world, or only where a world asks for it? | off by default, on in the research town after the last paid run | two behaviours to keep in mind; earlier runs stay comparable |

## 7. Not in this design

- Company counts only talk and shared activities, not sitting in the same café. That was examined in
  [`pr-fn2-company.md`](pr-fn2-company.md) and is left as it is.
- Whether a person should think at all when a feeling eases. Every crossing prompts a thought (E-4), and this keeps it.
