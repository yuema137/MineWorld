# PR: nobody's own steps outrun a person (#864)

## DRAFT. Not frozen; nothing here is implemented

**Issues:** #864 and #1141; #864 was filed under Q-RP-2 (C) of [`pr-research-parity.md`](pr-research-parity.md), ruled 2026-12-13 as "(A) now, (C) as a filed follow-up".
**Owner:** `systems/movement`. **Audit base:** `origin/main @ b28b263d8`. **Date:** 2026-12-29.
**Binding:** `ENGINEERING_RULES.md` §§4, 7 to 9, 23; `ARC-26` (L-1), `ARC-391`, `ARC-97`; `server/PROTOCOL.md` §6.2.
**Revision:** 3, after two reviews of 2026-12-29.
**Lands:** in the one save window after the last paid run (§5). **Decision record:** the next free `ARC` number; `ARC-26` L-1 gets a dated note, and so does QP-14 of [`step-11-bodies.md`](../mvp0/step-11-bodies.md) (§3.2).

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

- It grows by their **fastest pace** for each world second that passes, and never above one step plus `reach_seconds` of that pace (default 4 world seconds).
- `move` is accepted only if the step is no longer than the reach. Otherwise it is refused with a name of its own, `too-fast`, and nobody moves.
- An accepted step costs the distance the person **really** went: the arrival of the walking person themself, not that of somebody who made room for them. A step stopped short by a wall or a person costs only that part.
- Strides of a `walk-to` cost the same way and are never refused, so that changing between the two gains nothing.
- A push, a shove or a nudge by somebody else costs nothing: it was not their step. Sitting down on a seat is no step either.

**Fastest pace** = own walking speed × `fastest_to_walking_permille` of `configure/movement.yaml`, default **2,250**, from 1,000. At 1.34 m that is 3.02 m a second. #864 proposed the walking speed itself; this is 2.25 times that, so that the jog stays.

Both settings are declared in `configure/movement.yaml`, in world units. Neither reads the time scale (INV-RP-2).

| Quantity, at the default | Value |
| --- | ---: |
| fastest pace | 3,015 mm a world second |
| reach at most (one step of 2,000 mm + four seconds) | 14,060 mm |
| longest way in one instant, after standing still | 14 m, today 40 m |
| longest way in ten seconds | 44 m, today 240 m |
| longest way in a minute | 195 m, today 1,240 m |

**Why 2,250.** It is authored: just above the ratio of the 3D client's jog key (3.10 to 1.45, or 2,138), so that no player loses a pace they have today. It says nothing about how fast people can run. A world where nobody jogs writes 1,000.

**Why four seconds.** The 3D client sends its reports without waiting for the last answer. When the line or the server is held up for a moment, several arrive at once, and a small reach would refuse the third and pull an honest player back. World time also runs faster than the line recovers: at x12 one world second is 83 ms.

The shortest hold-up that gets an honest 3D player refused, at the worst moment. Computed twice, by the reviewer and by this design's author, with 3D speeds and its ceiling of 19 m a second; no connection was measured:

| Upper end | x1 jog | x8 walk | x12 walk | x12 jog | x24 walk |
| --- | ---: | ---: | ---: | ---: | ---: |
| step + 1 s | 0.8 s | 0.3 s | 0.2 s | 0.1 s | 0.2 s |
| step + 2 s | 1.9 s | 0.5 s | 0.4 s | 0.3 s | 0.4 s |
| **step + 4 s** | 4 s or more | 1.1 s | 0.8 s | 0.6 s | 0.7 s |

A hold-up of 0.1 to 0.2 s is ordinary on wireless. With 4 s a player at x12 is still pulled back after a hold-up of 0.6 s or more; at x1 only after several seconds. The price is that somebody who has stood still can go 14 m at once. The average stays at 3 m a second. The 2D client has one step under way at a time and is not affected.

**Places without positions.** Where a place or a doorway has no coordinates, there is no distance to measure and the step costs nothing, as today. Through a doorway with known ends, the way to it and the way from it are added. Where one end of a step is unknown and §3.2 still allows it, the step costs a whole step of 2 m.

**What a person perceives.** `too-fast` has words in both languages ("You cannot go that fast."). A player of our clients sees it only after a long hold-up at high speed. A client that is refused does what it does for every refused step: it puts the body back where the world has it. `PROTOCOL.md` §6.2 states the rule for anybody who writes a client.

### 3.1 Options

| Option | Verdict |
| --- | --- |
| **A. Refuse a step beyond the reach** | **chosen.** Whoever sends it learns why |
| B. Shorten the step to the reach | declined: a client that sends too much would still move at full speed all day and never learn of it. `stopped-short` also names what stopped a person, and here nothing did |
| C. Compare with the time of the last step only | declined: several steps fall within one world second, so the second one would always be refused |
| D. Count in wall time | declined: the rule would depend on the host and its scale, and two runs of one history could differ |
| E. Let the request budget do it | declined: it counts messages, not metres, and an operator may turn it off |
| F. Limit to the walking speed | declined here: it would take the jog away from 3D players. That is a decision about play, and the setting allows it |

### 3.2 D-MP-2 · A step may not drop the point

The limit above can be walked round today. The 2 m of a single step are measured only when both ends have a point. So `move` to a place without naming a point, and then to any point there, is accepted whatever lies between: distance, walls and people. It works through doors too. With the limit alone, 4 m of reach would buy any distance. Tried on 2026-12-29 on a running Market Town (#1141): 8.4 m at once was refused, the same café crossed over 7.4 m in two requests, and a place two doors away reached in four.

There is a second gain in it: somebody without a point has no body (QP-14), so nobody bumps into them.

**The rule.** A `move` that names no point is refused with `no-point`, when

- it stays in the place, and the person has a point there; or
- it goes through a passage whose far doorway has a known point.

`reachable` in `system.rs` decides it, beside the 2 m. A walk never does this: its strides name a point, and it enters a place at the doorway's point if there is one. Of our own clients and Controllers, 2D, 3D and `drive`'s stop name the point they have. An outside agent that left it out must now name one. `PROTOCOL.md` §6.2 says so, and `no-point` has words in both languages ("Say where in the place you want to stand.").

**What stays.** A place without positions works as before. Somebody who has no point, because the world's author gave none, may go to any point once; after that they have one. The same holds for entering by a doorway whose far point the author left out; no bundled world has one in a place with positions.

**What it takes back.** `scenarios.rs` in `systems/bodies/tests` (`a_place_without_a_body_and_an_arrival_without_a_position_are_recorded_exactly_as_asked`) moves Dan, inside the shaped court, to no point and expects a yes. That was meant for places without positions, and is changed on purpose: the refusal is asserted there, and an arrival without a point is tested with somebody who has none.

## 4. Not in this design

- **A longer step at 24×.** The reach would make it safe to accept a step longer than 2 m, for the time that has really passed. But a step also crosses ground unseen, doors are judged by the same 2 m, and at 24× the body crosses the screen at 32 m a second. First somebody has to want to steer by keys at that speed. `walk-to` already goes at full speed at every scale.
- **Jogging for everybody.** Players can jog in 3D and nobody else can, in 2D or in the town. That is an inequality the world does not know about. It is named here and needs its own question.
- **Tiredness from walking.**

## 5. What changes

| Where | Change |
| --- | --- |
| `systems/movement/src/reach.rs` (new) | the reach: how much, and since when. A pure function gives it for a later instant |
| `system.rs` | `reachable` refuses a step that drops the point (§3.2); `validate` refuses beyond the reach; `resolve` takes off the distance to where the arrival really is, as the arrival resolvers answered it |
| `clock.rs` | each stride of a walk takes off its length, down to 0 |
| `gait.rs` | the setting |
| save | `movement` stores one more record on a person who has stepped, so its version goes from 5 to 6, and every older save of a world with `movement` is refused once, by name. It therefore belongs in the save window with the other changes of that kind |
| clients | no change to movement; the words for `too-fast` and `no-point` |

No model reads anything new. The facts of a run without key players stay the same.

**Beside open work.** #1096 changes when the clients report, not how fast. #1077 waits at a doorway for the answer. Neither touches `systems/movement`; both should be merged first, since the client checks below run on them.

## 6. Tests, and the fault each must catch

| Test | Fault |
| --- | --- |
| 20 steps of 2 m in one instant: seven are accepted, the eighth is `too-fast` | the check left out |
| a walker reporting every 0.5 m at own speed for 60 s, and a jogger at 2.14 times that: nothing refused, at scales 1, 8, 12 and 24 | reach without the extra seconds |
| **late reports:** 3D reports as at a walk and a jog, held up 0.3 s and then handled in one instant, at x1, x12 and x24, at every phase of the world second: nothing refused | the upper end at one second, which fails at x12 and x24 |
| ten seconds of steps as fast as accepted: never beyond pace × time + one reach | growth without its upper end |
| pressing against a wall with 1.9 m steps for 30 s: never refused | the asked length taken off instead of the real one |
| `walk-to` and `move` in turn: no farther than `move` alone | walks left free |
| a shoved person walks on at once | a push charged to the pushed |
| a step for which somebody else makes room | their arrival charged to the walker |
| in one place: a step to no point, then to a point 7 m away, in one instant: the first is `no-point`, the second too far, and the person has not moved | `reachable` as it is today, which accepts both |
| the same through two doors with known points, café to street to store | the check made only within one place |
| a world without positions: steps within a place and through its passages, as today | the point asked for where there is none |
| through a passage without known ends, to a point and back: each costs 2 m | unknown ends for free |
| save in the middle, resume: the same answers as without the save | the reach not stored |
| a person with `gait` 700: their own limit | the world's speed used for everybody |
| both clients held on a key at x1 and x12 (`request_rate_2d`, `drawn_speed_3d`): no `too-fast` | the limit below what the clients do |

A free town run before and after must give the same facts, byte for byte: no resident is touched.

## 7. For the operator

**Q-MP-1.** 服务器现在只查“一步不超过 2 米”，不查走得多快，所以外来的程序可以让人一秒跑 20 米，是走路的 15 倍；您 12 月 13 日定过先放一放、以后再补（Q-RP-2），这就是补上的那一步。建议加一条世界规则：谁都不能长时间快过每秒约 3 米，也就是走路的 2.25 倍，这样现在 3D 里的小跑还能用；超过就拒绝，并说明“太快了”。同时补上一个漏洞：现在只要先不说站在哪一点，就能一下子跳到屋里任何地方。代价：在 8 倍以上的高倍速下（包括 12 倍和 24 倍），如果网络卡住超过大约 0.6 秒，正常玩家也可能被拉回一步；旧存档要作废一次，和其他同类改动放在同一批。同意吗？

**Recommended:** yes.
