# PR: the word for wanting company does not turn on one point (#1051)

## DESIGN FROZEN (operator approved 2026-12-29, item 36)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: a feeling eases only after some company and not after one second (36a, saves are refused once); about 2.5 minutes, as a parameter (36b); off by default, and on in the research town after the paid comparison (36c).
**Earlier rulings this changes:** D-MT1-5 and D-MT1-6 (a feeling's word is read from its level with one mark in both directions), for the two feelings that `motivation` owns, in [`pr-mt1-traits-social.md`](pr-mt1-traits-social.md). `ARC-398` stays: a change of band is still an occasion to think.
Scope, invariants and acceptance are frozen. How the condition "generic, nothing hardcoded" is met stands in the section *Generic*.

**Issue:** #1051. **Owner:** `motivation`. **Audit base:** `origin/main` at `2e4d29800` or later.
**Revision:** r6, 2026-12-29: frozen; §8 added.
**Evidence date:** 2026-12-29, one recorded smoke session (`da-arm2-s900`: 11 model people, one day). EXPLORATORY: one
session, no comparison between arms.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1, E-2, E-4); `ARC-398` (when a band changes, its person thinks); `ARC-401`;
[`pr-mt1-traits-social.md`](pr-mt1-traits-social.md) D-MT1-3, D-MT1-5, D-MT1-6.
**Lands:** in the one save window (§4.1). Off by default, so no page changes until a world sets it.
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

| Rule | Changes of word | Falls within a minute | Returns within an hour | Awake hours `wanting company` or `lonely` | of which `lonely` |
| --- | ---: | ---: | ---: | ---: | ---: |
| today | 80 | 24 | 49 | 114.4 | 34.6 |
| **A, margin 25 (recommended)** | 55 | 0 | 24 | 117.2 | 35.2 |
| **A, margin 50** | 37 | 0 | 7 | 121.8 | 35.2 |
| **A, margin 100** | 20 | 0 | 0 | 133.2 | 39.2 |
| **B, talk fills twice as fast** | 44 | 0 | not computed | 74.8 | 26.1 |
| B, three times as fast | 42 | 1 | not computed | 52.2 | 22.2 |
| **C, word read every 5 minutes** | 29 | 0 | not computed | not computed | not computed |
| ease only when the talk ends | 80 | 8 | not computed | 116.2 | 34.7 |

The reviewer wrote a second replay without this one's program. It also equals the record on all 998 pages and gives the same
rows for today and for A. The column "returns within an hour" is from it and counts every change while awake; §1.1 counts
recorded thoughts and has 42 there.

**What this proves, and what it does not.** It proves one thing: under A, B or C the word no longer turns within seconds.
All other sizes in the table (how many changes, how many hours) belong to this one recorded day. **They are not
predictions.** The conversations are held as recorded, and people who think less often, or read another word, would have
spoken at other times.

## 3. The candidates

### A. Two marks: one to begin feeling it, one to stop (recommended)

A word begins at its mark, as today. It eases only when the balance is `felt_margin` points below that mark. With 25,
`wanting company` begins at 300 and ends below 275; `lonely` begins at 600 and ends below 575.

- **Reason.** One second of talk should not end a want. **No source was found** that measures how much company makes a
  person feel content again, or that a want for company begins and ends at different points. The shape is a common one for
  a word read from a moving quantity; the project's `health` design has it too (`recover_margin`).
- **Why 25.** At the pack's own rates it is about 2.5 minutes of talk to feel content again, and about 19 minutes alone
  before the want returns. With 50 it is about 5 minutes, with 100 about 10. These times are for the unscaled half-lives; a person's
  E–I score lengthens or shortens them. **The number is authored, not measured.** 25 is the smallest margin tried that leaves no fall within a
  minute, and it adds the fewest hours of wanting company.
- **When a talk is enough.** The 2.5 minutes hold for somebody who starts to talk as soon as they want company. Whoever has
  waited longer needs longer. On the recorded day most had waited: the median talk begun while `wanting company` started at 365,
  and from there to 275 it takes two or three usual talks (a usual one moves 35 points). From the second replay:

  | Talks begun while `wanting company` | How many | Word eased by the end, margin 25 | Margin 50 |
  | --- | ---: | ---: | ---: |
  | all | 72 (75 at margin 50) | 18 | 9 |
  | begun at 300 to 304 | 23 | 12 | 4 |
  | begun at 325 or more | 44 | 2 | 2 |

  By today's rule 30 of 71 end eased. That a short talk leaves a long want in place is plausible, and it is part of what A does.
- **The price of 25 against 50.** The word still goes back and forth within an hour 24 times on that day, against 7 times with
  50 (49 today). With 50 fewer talks are enough and people want company 4.6 hours more.
- **Nobody stops feeling lonely who should not.** Words begin exactly when they do today and end later or at the same
  time, so at every instant the word is today's or a stronger one. The cost is the opposite: people say they want
  company a little longer, on the recorded day 2.8 hours in the 187 awake hours of 11 people.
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
| `interactions.rs` | parameter `felt_margin`, points, 0 or more; below the first mark and below the gap between two marks, otherwise refused at load with its line. 0 is today's rule. Listed base only in `FIELD_ROLES`, like both lists of marks: no Person and no Provision may set it, so the check at load cannot be got round |
| `component.rs` | the balance keeps the two bands (company, solitude) it had when it was last folded. They are written at every fold, also at those made because a trait or a Provision changed a rate (`refold`). Without them (the first fold) they are read from the level |
| `derived.rs` `social` | band now = the higher of the plain band at the level now, and the kept band eased by the margin. Between two facts the balance moves one way only, so this is exact with no further history |
| `next_change.rs` | none in the search itself: the band still changes one way between facts. It finds the later instant |
| disclosure | same shape. `intensity` 280 may now stand beside `wanting company`: readers take the word or band and never compare the number to a mark. To audit in the clients and Controllers at implementation |

Rule people (`drive`) read the same band. They would go on wanting company for the first minutes of a talk instead of
one second. A free `drive` run before and after must show the count of shared activities, invitations and walks.

**What a free run cannot show.** People on `drive` never talk; they get company only from shared activities. So a free run says
nothing about what A does to talk. **The effect on talk stays open until a run with a language model.**

**What counts as harm.** The bounds are fixed after today's rule has been measured and before margin 25 is run:

1. **Measure chance first.** Two free days of the town, everybody on `drive`, margin 0, seeds 1 to 40. Two sets of 20 seeds are
   drawn from them at random, 10,000 times. The bound for each measure is the difference between the two means that only 1 in 100
   draws exceeds in the harmful direction.
   Beside each mean the bound is written in plain units, for example "invitations: harm is more than 9 above 41", before margin 25
   is run.
2. **Check the check, both ways.** Seeds 41 to 60 against seeds 61 to 80, both at margin 0, must not report harm. These seeds are new:
   seeds 1 to 40 made the bounds and would pass by construction. If it reports harm, the bounds are made again from all 80 seeds,
   once, the report says so, and the planted harm is judged by the new bounds. And one planted harm must be reported: seeds 1 to 20 of a town in which everybody wants company at
   half the usual mark (150 and 300 in place of 300 and 600), against margin 0 on the same seeds. If it is not reported, the check is too coarse and
   margin 25 is not run.
3. **Then run margin 25** with seeds 1 to 20 and compare it with margin 0 on the same seeds. One seed is no pair: after the first
   act that differs, two runs go their own ways. So the means are compared.

| Measure, all people together, per run | Harm if it is outside the bound and |
| --- | --- |
| invitations | higher |
| shared activities begun | lower |
| accepted invitations | lower |
| walks | higher |
| hours `very hungry` | higher |
| hours asleep | lower (bound by judgement, below) |

Eating is judged by the hours `very hungry` of everybody and not by one person's meals: with no change at all, one person had 6, 9
and 27 meals in three seeds. Conversations are not on the list, for the reason above.

A measure that is 0 in almost every run of margin 0 (its bound would be 0, and one minute would count as harm) is only reported and
decides nothing.

**"No harm" means "no harm larger than the bound".** A true change as large as the bound is missed half of the time. So the report says
for each measure how large a harm was not excluded.

**Measured on 2026-12-29, before margin 25 was run** (hosted run 52513270215, 100 free runs, 12 people, two days each). The means and
the bounds come from seeds 1 to 40; hours are those of all people together.

| Measure per run | Mean at margin 0 | Harm if | Planted harm against margin 0, seeds 1 to 20 |
| --- | --- | --- | --- |
| invitations | 145.7 | more than 5.1 above | 145.8 → 134.7 |
| shared activities begun | 8.4 | more than 0.5 below | 8.4 → 12.6 |
| accepted invitations | 9.0 | more than 0.8 below | 9.0 → 13.3 |
| walks | 47.9 | more than 1.3 above | 47.8 → 55.0, **reported** |
| hours `very hungry` | 114.7 | more than 4.5 above | 114.2 → 113.3 |
| hours asleep | 279.9 | more than 6.0 below (a judgement, see below) | 279.9 → 278.2 |

- Seeds 41 to 60 against 61 to 80: no harm reported, so the bounds stand.
- The planted harm is reported, by walks. It also brings more shared activities and fewer invitations, so it is a change that
  the check sees and not a town in which everything got worse.
- **Sleep: the bound is a judgement and not a measured spread.** All 80 runs gave 279.9 hours, so chance gives no bound. Harm is a fall of
  more than 6.0 hours a run: a quarter of an hour for each of 12 people in each of two nights. It was set after margin 0 and the
  planted harm were seen (1.7 hours less there, so the planted harm does not trigger it) and before margin 25 was run. Every loss of sleep is
  reported with its size.
- **This measure can hardly see harm to sleep.** People on `drive` sleep by the clock: tiredness rises at a fixed rate, they sleep until the
  fixed morning, and nobody talks to them and wakes them. Whether A costs sleep must be seen in the run with a language model.

If one measure is outside its bound, A is switched on nowhere and the result goes back to the operator. **That 1 in 100 counts as
chance is our choice, not a finding.** Six measures are looked at, so up to 6 comparisons in 100 would report harm by chance alone.
The report gives every measure for each seed.

### 4.1 Saves

**Every save of a world that has `motivation` is refused once, even at margin 0.** A world's settings are stored whole in its
first facts, with every parameter written out, and a save opens only when they are equal byte for byte. A new parameter
changes them.

**It can be avoided:** leave the parameter out of the stored form while it is 0, and read a missing one as 0. The kept bands
in the component would be left out in the same way. The price is an addition to the `parameters!` macro of the SDK, which
every pack uses and which has no such exception today. A missing value would also have to mean 0 for ever, whatever the
default becomes later.

**Proposed: do not avoid it.** This lands in the one save window, together with the other changes that refuse older saves (#1063 is one), so that
there is one break and the macro stays simple. No bundled world enables `motivation`; the research copies of the town do. If
it had to land alone, the exception would be worth its price.

## 5. Acceptance (proposed)

| Id | Criterion |
| --- | --- |
| AC-CW-1 | A person at 300 who begins to talk stays `wanting company` until the balance is under 275 (margin 25), and is asked at that instant, not one second after the first word |
| AC-CW-2 | The same for `lonely`, and for both words of solitude, by one test over all marks |
| AC-CW-3 | At `felt_margin: 0` a run of the same world and seed has the same facts, records and occasions as today, the stored settings and the kept bands aside |
| AC-CW-4 | Stopped and resumed between the two marks, on the way up and on the way down: the same word as without the stop. The same when a trait or a Provision changes a rate between the two marks (`refold`) |
| AC-CW-5 | The published next change equals a scan of every second, over seeded balances, rates and margins |
| AC-CW-6 | A margin that reaches the mark below it is refused at load |
| AC-CW-7 | The replay of §2 through the built code gives the table's counts |

Planted mistakes that must fail: ease at the mark itself (1); margin on the rise too (1, 3); kept band not saved (4); kept band not written when a Provision changes the rates between 275 and 300 (4).

## 6. The operator's answers, 2026-12-29 (item 36)

| Id | Answer | What it means in the build |
| --- | --- | --- |
| Q-CW-1 | the feeling eases only after some company | candidate A |
| Q-CW-2 | about 2.5 minutes of talk, for somebody who starts to talk as soon as they want company | the research town sets `felt_margin: 25`. Our own number; no study gives one |
| Q-CW-3 | off by default, on in the research town after the paid comparison | the parameter's default is 0, today's rule. Saves with `motivation` are refused once either way |

## 7. Not in this design

- Company counts only talk and shared activities, not sitting in the same café. That was examined in
  [`pr-fn2-company.md`](pr-fn2-company.md) and is left as it is.
- Whether a person should think at all when a feeling eases. Every crossing prompts a thought (E-4), and this keeps it.

## 8. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none. The rule speaks of a feeling, its marks and its level |
| 2. Numbers | one, `felt_margin`, in points of the balance, default 0, set in the configuration of `motivation` beside the marks. The source stands beside it: authored; 25 is about 2.5 minutes of talk at the pack's own rates. The marks and half-lives are parameters already |
| 3. Kinds | it holds for every mark of both feelings of the pack, also for marks a world adds |
| 4. Data | the 25 stands in the research town's file, not in code |
| 5. Proof | T-GEN: a made-up world with other names, three marks at other heights, other half-lives and `felt_margin: 40`. Each word ends 40 below where it began. It fails if 25, 300 or 600 is written into the code |
| 6. No abstraction | hunger and sleepiness are not given the same setting: they have no such fault (§1.1) |
| 7. Changed by the condition | nothing |

## 9. Ledger of the build (`ARC-419`, 2026-12-30)

- [x] **Implementation:** `felt_margin` in the section of `motivation` (`interactions.rs`), the eased bands (`derived.rs`), the bands kept at a
  fold (`component.rs`, `system.rs`); `MODULE_SPEC.md`, the generated reference. `motivation` version 2, section schema 2.
- [x] **Validation:**
  - AC-CW-1, 2, 4, 5, 6 and T-GEN: PASS, `tests/eased.rs` and the test in `next_change.rs`, with every other test of the pack.
  - AC-CW-3: PASS. The research town on `drive`, two days a run, seeds 1 to 20 (hosted run 52688474628; main at `a3cf69248`): the digest of the facts at margin 0 equals main's at every seed.
  - AC-CW-7: PASS (local, 2026-12-30). The recorded day through the built balance gives §2's rows for margins 0, 25, 50 and 100: changes of word, falls within a
    minute, hours wanting company or lonely, hours lonely. "Returns within an hour" was not computed; it is from the reviewer's own replay.
  - §4's harm bounds, margin 25 against margin 0, the same 20 seeds, two days and the same run: all held. Invitations 146.85 against 145.85 (bound 5.1); accepted 9.0,
    activities 8.45, walks 47.8, hours very hungry 114.25 and hours asleep 279.9 are the same in the mean. The rows of 18 seeds are equal. **This
    shows no harm in a town driven by rules. It shows no benefit**, which needs the paid comparison.
  - Planted mistakes: all four of §5 and seven more are caught, each after a control run without a fault: nine in hosted run 52700060769, two on
    this machine, after the test of a restart and the code below had been changed. The town runs came before that removal; they were not repeated.
- [x] **Review:** one finding of the planted mistakes: code that dropped the kept bands when the thresholds are set could never act, because
  the section is stated once, at genesis, when every balance is 0. It is removed.
- [x] **Audit of §4, who compares `intensity` with a mark:** nobody. Outside the pack one line reads the number: `drive`'s `company_is_welcome`
  (`ARC-422`). It compares it with its own setting `takes_company_from`, 1 by default, and not with the band. No client, server, tool or language-model
  code reads it. A world that sets `takes_company_from` to the height of a mark, meaning "as long as they want company", should write `as-sought`.
- **Departures:** §8 point 5 speaks of three marks; the pack takes exactly two for each feeling, so the made-up world has two other ones. A margin
  for one person is refused while the section is read, not when it is resolved.
- **Open:** `felt_margin: 25` in the research town's file, after the paid comparison (Q-CW-3).
