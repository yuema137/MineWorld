# MT-2: the first Market Town runs with every resident on `drive` (AC-MT2-8)

2026-12-23, Darwin/arm64, seeds 1, 2, 3, three days each, lattice off for `drive`, no model called, nothing spent. The
build is this branch's tree with F-MT2-36 and F-MT2-37. Reproduce: `make.py DIR`, then `sh run.sh` in `DIR`, then
`summary.py 3 SAVE…`. Every number is read from the fact log.

**What it shows.** With no script and no schedule of meals or meetings, people eat every day, sleep at home every night
and meet for coffee. **What it does not show:** anything about real people. Two reasons: the controllers differ in many
things at once, and in the main town everybody has the same rates and starts at the same level.

## The three controllers in the same town

Eleven residents (Otto, who has no seat, is left out). Per person and day, seeds 1 / 2 / 3.

| | `drive` | `rule` | `motivated` |
| --- | --- | --- | --- |
| meals | 3.6 / 3.4 / 3.2 | 3.6 / 3.3 / 3.4 | 3.6 / 3.5 / 3.6 |
| energy eaten, kcal | 1376 / 1389 / 1378 | 1656 / 1641 / 1668 | 1342 / 1308 / 1377 |
| days on which a person ate | 100 % | 100 % | 88 % |
| sleep, h | 12.7 / 12.7 / 12.7 | 8.4 / 8.2 / 8.5 | 9.7 / 9.7 / 9.6 |
| median bedtime | 17:00 | 23:00 / 22:45 / 22:45 | 20:45 / 20:45 / 21:00 |
| conversations | 0 | 10.7 / 10.2 / 9.8 | 2.3 / 2.6 / 2.3 |
| in a shared activity, h | 2.6 / 2.6 / 2.6 | 2.9 / 2.9 / 2.9 | 0.6 / 0.6 / 0.3 |
| places entered (street and home included) | 4.2 / 3.8 / 4.0 | 10.0 / 9.5 / 9.6 | 13.3 / 13.3 / 13.7 |
| awake and lonely (balance from +600), h | 0.9 / 0.5 / 0.5 | 1.8 / 1.7 / 2.2 | 9.8 / 9.3 / 9.9 |
| the same, share of waking time | 5 to 8 % | 11 to 14 % | 65 to 69 % |
| shift hours worked, whole town, 3 days | 25 / 12 / 12 | 42 / 42 / 42 | 42 / 42 / 42 |

Loneliness is MT-1's contact balance, recomputed for all three arms with the default half-lives. `rule` and `motivated`
never act on it.

The town is a copy of `worlds/market-town` with `motivation` added; `drive`'s food list also names this town's tag
`store`. With the default list its grocery would not count as a food shop.

## Two variations, `drive` only

`three`: the three-process sleep model in place of the linear one. `traits`: `traits-mbti.ei` spread evenly from −1 to
+1 over the eleven, **chosen by hand, no claim about any population**, bound as in `pair-town`. `traits3`: both.

| per person and day, seeds 1 / 2 / 3 | as above | `three` | `traits` | `traits3` |
| --- | --- | --- | --- | --- |
| sleep, h | 12.7 / 12.7 / 12.7 | 6.2 / 6.2 / 6.2 | 12.6 / 12.7 / 12.7 | 6.2 / 6.2 / 6.1 |
| in a shared activity, h | 2.6 / 2.6 / 2.6 | 3.0 / 3.2 / 3.3 | 2.1 / 2.2 / 2.1 | 3.0 / 3.2 / 3.1 |
| awake and lonely, h | 0.9 / 0.5 / 0.5 | 0.7 / 0.0 / 0.2 | 1.2 / 0.9 / 1.3 | 1.6 / 0.9 / 0.7 |
| invitations sent, whole town | 52 / 37 / 33 | 110 / 100 / 115 | 140 / 105 / 153 | 230 / 210 / 224 |
| accepted | 27 / 28 / 24 | 34 / 37 / 39 | 23 / 26 / 20 | 34 / 38 / 39 |
| sent again to somebody who had not answered | 21 / 8 / 7 | 65 / 49 / 58 | 107 / 74 / 121 | 180 / 143 / 151 |

Under the three-process model `rule` sleeps 3.6 to 3.8 h and `motivated` 2.6 h, so that copy is no fair comparison of
the three controllers.

## What is wrong or missing in `drive`

1. **Bedtime 17:00.** Under the town's linear tiredness a person who rose at 07:00 is tired enough ten hours later, and
   then sleeps until the 07:00 alarm.
2. **A person without a home never sleeps.** Wes, the visitor, was awake for three days in every run.
3. **It asks the same person over and over.** Whom to ask is a fixed choice by (seed, person, person), an invitation
   nobody answers is forgotten when it lapses, and nobody ever declines. In `traits3`, seed 1, Erin invited Wes 59 times
   in three days, while others who wanted company sat within reach.
4. **Nobody walks up to anybody.** An invitation reaches 3 m. In `three`, seed 1, Alice, Vera and Wes sat 4 to 8 m apart
   in the café, all wanting company, and none could invite another. In the main town this was not what kept people
   apart.
5. **Without traits the town is one person copied.** In seed 1 of the main town all eleven first meet at 10:14, and the
   ten with a home fall asleep within one minute of each other, every night. With `ei` spread, first contacts lie
   between 09:27 and 15:42 (`traits`, seed 1).
6. No conversations: these seats have no conversation policy. Few shift hours: no commitment motive before MT-4.
