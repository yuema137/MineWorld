# PR: nobody's own steps outrun a person (#864)

## DRAFT. Not frozen; nothing here is implemented

**Issue:** #864, filed under Q-RP-2 (C) of [`pr-research-parity.md`](pr-research-parity.md), ruled 2026-12-13 as "(A) now, (C) as a filed follow-up".
**Owner:** `systems/movement`. **Audit base:** `origin/main @ b28b263d8`. **Date:** 2026-12-29.
**Binding:** `ENGINEERING_RULES.md` §§4, 7 to 9, 23; `ARC-26` (L-1), `ARC-391`, `ARC-97`; `server/PROTOCOL.md` §6.2.
**Lands:** in the one save window after the last paid run (§5). **Decision record:** the next free `ARC` number; `ARC-26` L-1 gets a dated note.

---

## 1. The cause

The world knows how fast a person walks: 1.34 m a world second, or their own `gait`. Only `walk-to` obeys it. The other way to move, `move`, is what a player's keys report. It is checked for the **length of one step** (at most 2 m) and never against **time**.

`movement` cannot check it today: when a step arrives, it knows where the person is, but not when they last moved nor how far. So the only thing that slows a person down is a rule about network traffic, the request budget (`ARC-97`).

| Time scale 1, default budget 10 a second, 20 at once | Distance | Against walking |
| --- | ---: | ---: |
| walking, `walk-to` | 1.34 m each second | 1 |
| the 3D client's jog key | 2.87 m each second | 2.1 |
| `move`, sent as often as the budget allows | 20 m each second | 15 |
| `move`, the first burst | 40 m in one instant | 30, against a second of walking |

These numbers follow from the constants in the code; no run was made. With `--request-budget 0` there is no limit at all.

**Who can do it.** Our two clients do not: they move the body at the person's speed. No bundled Controller does: `rule` and `drive` walk by `walk-to` and use `move` only to stop. An outside agent or a changed client can, through the same door as everybody else. Outside agents are meant to live under the same rules as people.

## 2. What the issue asks, and what this answers

| Consequence named in #864 | Here |
| --- | --- |
| Nothing on the server stops a client from moving a person faster than they can go | **answered** |
| At 24×, keys reach only about 0.8 m a world second, since 10 steps a second of 2 m are 20 m of wall-clock speed | **not answered, on purpose** (§4) |

## 3. D-MP-1 · The rule

Each person has **reach**: how far their own steps may still carry them now, in millimetres.

- It grows by their **fastest pace** for each world second that passes, and never above one step plus one second of that pace.
- `move` is accepted only if the step is no longer than the reach. Otherwise it is refused with a name of its own, `too-fast`, and nobody moves.
- An accepted step costs the distance the person **really** went. A step stopped short by a wall or a person costs only that part.
- Strides of a `walk-to` cost the same way and are never refused, so that changing between the two gains nothing.
- A push, a shove or a nudge by somebody else costs nothing: it was not their step. Sitting down on a seat is no step either.

**Fastest pace** = own walking speed × `fastest_to_walking_permille` of `configure/movement.yaml`, default **2,250**, from 1,000. At 1.34 m that is 3.02 m a second.

| Quantity, at the default | Value |
| --- | ---: |
| fastest pace | 3,015 mm a world second |
| reach at most (one step of 2,000 mm + one second) | 5,015 mm |
| longest way in one instant, after standing still | 5.0 m, today 40 m |
| longest way in ten seconds | 35 m, today 240 m |

**Why 2,250.** It is authored: just above the ratio of the 3D client's jog key (3.10 to 1.45, or 2,138), so that no player loses a pace they have today. It says nothing about how fast people can run. A world where nobody jogs writes 1,000.

**Why one step plus one second.** World time counts whole seconds. At scale 1 a walking player reports two or three steps within the same second, and the reach only grows when the next one begins. One second of pace covers that gap, and one step lets the first report through.

**Places without positions.** Where a place or a doorway has no coordinates, there is no distance to measure and the step costs nothing, as today. Through a doorway with known ends, the way to it and the way from it are added.

**What a person perceives.** `too-fast` has words in both languages ("You cannot go that fast."). Our clients should never see it. A client that is refused does what it does for every refused step: it puts the body back where the world has it. `PROTOCOL.md` §6.2 states the rule for anybody who writes a client.

### 3.1 Options

| Option | Verdict |
| --- | --- |
| **A. Refuse a step beyond the reach** | **chosen.** Whoever sends it learns why |
| B. Shorten the step to the reach | declined: a client that sends too much would still move at full speed all day and never learn of it. `stopped-short` also names what stopped a person, and here nothing did |
| C. Compare with the time of the last step only | declined: several steps fall within one world second, so the second one would always be refused |
| D. Count in wall time | declined: the rule would depend on the host and its scale, and two runs of one history could differ |
| E. Let the request budget do it | declined: it counts messages, not metres, and an operator may turn it off |
| F. Limit to the walking speed | declined here: it would take the jog away from 3D players. That is a decision about play, and the setting allows it |

## 4. Not in this design

- **A longer step at 24×.** The reach would make it safe to accept a step longer than 2 m, for the time that has really passed. But a step also crosses ground unseen, doors are judged by the same 2 m, and at 24× the body crosses the screen at 32 m a second. First somebody has to want to steer by keys at that speed. `walk-to` already goes at full speed at every scale.
- **Jogging for everybody.** Players can jog in 3D and nobody else can, in 2D or in the town. That is an inequality the world does not know about. It is named here and needs its own question.
- **Tiredness from walking.**

## 5. What changes

| Where | Change |
| --- | --- |
| `systems/movement/src/reach.rs` (new) | the reach: how much, and since when. A pure function gives it for a later instant |
| `system.rs` | `validate` refuses beyond it; `resolve` takes off the distance to where the arrival really is, as the arrival resolvers answered it |
| `clock.rs` | each stride of a walk takes off its length, down to 0 |
| `gait.rs` | the setting |
| save | `movement` stores one more record on a person who has stepped, so its version goes from 5 to 6, and every older save of a world with `movement` is refused once, by name. It therefore belongs in the save window with the other changes of that kind |
| clients | no change to movement; the words for `too-fast` |

No model reads anything new. The facts of a run without key players stay the same.

**Beside open work.** #1096 changes when the clients report, not how fast. #1077 waits at a doorway for the answer. Neither touches `systems/movement`; both should be merged first, since the client checks below run on them.

## 6. Tests, and the fault each must catch

| Test | Fault |
| --- | --- |
| 20 steps of 2 m in one instant: two are accepted, the third is `too-fast` | the check left out |
| a walker reporting every 0.5 m at own speed for 60 s, and a jogger at 2.14 times that: nothing refused, at scales 1, 8 and 12 | reach without the extra second |
| ten seconds of steps as fast as accepted: never beyond pace × time + one reach | growth without its upper end |
| pressing against a wall with 1.9 m steps for 30 s: never refused | the asked length taken off instead of the real one |
| `walk-to` and `move` in turn: no farther than `move` alone | walks left free |
| a shoved person walks on at once | a push charged to the pushed |
| save in the middle, resume: the same answers as without the save | the reach not stored |
| a person with `gait` 700: their own limit | the world's speed used for everybody |
| both clients held on a key at x1 and x12 (`request_rate_2d`, `drawn_speed_3d`): no `too-fast` | the limit below what the clients do |

A free town run before and after must give the same facts, byte for byte: no resident is touched.

## 7. For the operator

**Q-MP-1.** 服务器现在只查“一步不超过 2 米”，不查走得多快，所以外来的程序可以让人一秒跑 20 米，是正常走路的 15 倍。建议加一条世界规则：谁都不能比小跑更快（大约每秒 3 米），超过就拒绝并说明“太快了”。正常玩家感觉不到变化；代价是旧存档要一起作废一次，所以和其他同类改动放在同一批。同意吗？

**Recommended:** yes.
