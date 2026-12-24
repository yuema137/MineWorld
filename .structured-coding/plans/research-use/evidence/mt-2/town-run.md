# MT-2: Market Town with every resident on `drive` (AC-MT2-8), second run

2026-12-24, Darwin/arm64, seeds 1, 2, 3, three days each, lattice off for `drive`, no model called, nothing spent. Code:
`15706239f`. Reproduce: `make.py DIR`; copy the built program to `DIR/mw`; `sh run.sh` in `DIR`; then
`summary.py 3 SAVE…`, `asks.py 3 SAVE…` and `regard.py SAVE…`. Everything is read from the fact log, except loneliness
and the wants behind a refusal, which are recomputed from the contact facts by MT-1's published rule.

It replaces the first run of 2026-12-23, whose main table used the linear tiredness model and must not be quoted.

**What it shows.** With no script and no schedule of meals or meetings, people eat every day, sleep at night and meet for
coffee. **What it does not show:** anything about real people. The three controllers differ in many things at once, and
the traits were chosen by hand.

**The town** is a copy of `worlds/market-town` with `motivation`; `traits-mbti.ei` spread evenly from −1 to +1 over the
eleven, no claim about any population; the three-process sleep model, with `overcome_from_kss_tenths: 95`; and this
town's tag `store` in `drive`'s food list.

## The three controllers

Eleven residents (Otto, who has no seat, is left out). Per person and day unless it says otherwise, seeds 1 / 2 / 3.

| | `drive` | `rule` | `motivated` |
| --- | --- | --- | --- |
| meals | 4.8 / 4.8 / 4.6 | 3.9 / 3.7 / 3.6 | 3.4 / 3.4 / 3.5 |
| energy eaten, kcal | 1701 / 1624 / 1657 | 1793 / 1778 / 1791 | 1359 / 1345 / 1361 |
| days on which a person ate | 100 % | 100 % | 88 % |
| sleep, h (not comparable, see below) | 6.5 / 6.5 / 6.5 | 3.5 / 3.6 / 3.8 | 2.6 / 2.6 / 2.6 |
| median bedtime | 00:26 in all three | 22:45 / 22:30 / 22:30 | 23:00 / 22:53 / 23:00 |
| conversations | 0 | 15.0 / 15.6 / 15.0 | 2.5 / 2.9 / 2.5 |
| in a shared activity, h | 3.5 / 3.4 / 3.4 | 4.5 / 4.1 / 4.9 | 1.0 / 0.9 / 0.6 |
| awake and lonely (balance from +600), h | 0.2 / 0.6 / 0.4 | 1.1 / 1.0 / 1.4 | 11.1 / 10.8 / 12.8 |
| places entered (street and home included) | 9.9 / 9.0 / 11.1 | 10.0 / 10.0 / 10.0 | 24.6 / 24.9 / 26.5 |
| shift hours worked, whole town, 3 days | 22 / 14 / 6 | 42 / 42 / 42 | 42 / 42 / 42 |
| **invitations, whole town, 3 days:** sent | 475 / 469 / 471 | 132 / 131 / 151 | 42 / 35 / 41 |
| accepted | 50 / 43 / 53 | 87 / 80 / 98 | 17 / 16 / 12 |
| declined | 398 / 404 / 402 | 41 / 45 / 39 | 19 / 18 / 29 |
| ignored | 27 / 22 / 16 | 4 / 6 / 14 | 6 / 1 / 0 |
| longest run of one person asking another, no yes between | 13 / 11 / 12 | 3 / 3 / 2 | 3 / 2 / 3 |

**Why `rule` and `motivated` sleep so little here.** Their thresholds were set for the linear tiredness scale. `rule` goes
to bed at tiredness 600 inside its night, and `motivated`'s threshold never falls below 820. Three-process tiredness
starts low and flattens as it rises, so neither goes to bed on the first night. `drive` reads the sleep urge, which
`motivation` derives from felt sleepiness. Compare sleep between controllers only after the other two are recalibrated.

**`drive`'s bedtimes.** Everybody with a home goes to bed between 23:59 and 00:27, and by the alarm rises at 07:00. Wes has
no home. He falls asleep where he is at 02:34 on the second night, in the park (seeds 1 and 2) or the café (seed 3), and
sleeps 9.5 h in three days.

## Many invitations, most of them declined

| `drive`, seeds 1 / 2 / 3 | |
| --- | --- |
| sent per person and waking hour | 0.82 / 0.81 / 0.82 |
| time between one person's invitations | median 2 s in all three; within 5 s: 60 / 61 / 57 % |
| most in a row, each within 60 s of the one before | 10 / 9 / 10 |
| declined | 84 / 86 / 85 %, after a median of 1 s |
| decliners who wanted neither company nor solitude just then | 99 / 97 / 99 % |

What lets it happen, with no rule added against it:

1. **A refusal does not change the want.** Company falls only through contact (`motivation`'s contact facts). After a
   refusal the inviter is exactly as lonely, and the next person who is free is the next option.
2. **Nobody can see who would like company.** The inviter sees who sleeps, who is in an activity and whom they have asked.
3. **Asking and answering take no time.** Each is one act, answered about a second later.
4. **A refusal does cost regard**: `relationships` takes 30 from the inviter's regard for whoever declined, and `drive`
   does not read regard. Counting invitations alone (+50 accepted, −30 declined; shared activities and decay left out),
   77 / 79 / 79 of 95 / 96 / 97 directed pairs end below zero, the lowest at −500 / −550 / −530. **Do not report
   relationship levels from these runs.**

## What is wrong or missing in `drive`

1. **Many errands for little food.** Which food to buy is a fixed choice by (seed, person, item), not by how filling it is.
   In seed 3 Carol bought almost only apples and juice, one at a time, and on the third day walked between the store and
   the park all day.
2. **Everybody goes to bed within minutes of each other**: all have the same rates of sleep pressure.
3. No conversations: these seats have no conversation policy. Few shift hours: no commitment motive before MT-4.
