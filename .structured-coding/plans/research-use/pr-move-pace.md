# PR: nobody's own steps outrun a person (#864)

## DESIGN FROZEN (operator approved 2026-12-29, item 47)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds item 47:
  "方向基本都同意，但是要注意generic 不要hardcode" (I agree with the direction of basically all of it, but mind that it is
  generic, do not hardcode).
- **What follows from the second sentence:** the 3 m a second is written nowhere in the code. It is the walker's own speed times a
  setting of the world. Revision 4 gives both settings their bounds and sources and adds the proof on a world that is not bundled.
- **Earlier rulings it changes:** `ARC-26` L-1 (a step is judged by its length alone); `ARC-391` item 6 with the limitation that repeats it
  ("`move` stays a per-request bound, not a speed"), and the two lines of [`pr-research-parity.md`](pr-research-parity.md) that say the same; QP-14 of step 11
  (somebody may drop their point). It carries out Q-RP-2 (C). The rest of `ARC-391` is kept: `walk-to` goes at the walker's own speed.
- **One field is added to a record that exists:** a person can read their own fastest pace beside their own speed (§3.3). Without it the promise that the 3D
  jog goes on working would hold only in a world with the default.

Implemented on `feat/864-own-pace` (2026-12-30), stacked on #1203's build; not landed.

**Issues:** #864 and #1141; #864 was filed under Q-RP-2 (C) of [`pr-research-parity.md`](pr-research-parity.md), ruled 2026-12-13 as "(A) now, (C) as a filed follow-up".
**Owner:** `systems/movement`. **Audit base:** `origin/main @ b28b263d8`. **Date:** 2026-12-29.
**Binding:** `ENGINEERING_RULES.md` §§4, 7 to 9, 23; `ARC-26` (L-1), `ARC-391`, `ARC-97`; `server/PROTOCOL.md` §6.2.
**Revision:** 5 (2026-12-29): `ARC-391` item 6 named as changed, the person's own fastest pace disclosed (§3.3), reasons for the bounds. Revision 4 brought the freeze header, the settings' bounds and the execution contract; revision 3 followed two reviews.
**Lands:** in the one save window after the last paid run (§5). **Decision record:** `ARC-431`; `ARC-26` L-1 and `ARC-391` item 6 get a dated note, and so does QP-14 of [`step-11-bodies.md`](../mvp0/step-11-bodies.md) (§3.2).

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
- A push, a shove or a nudge by somebody else costs nothing: it was not their step. Sitting down on a seat is no step either; so changing seats along a bench moves somebody up to 750 mm for free, as today.

**Fastest pace** = own walking speed × `fastest_to_walking_permille` of `configure/movement.yaml`, default **2,250**, from 1,000. At 1.34 m that is 3.02 m a second. #864 proposed the walking speed itself; this is 2.25 times that, so that the jog stays.

Both settings are declared in `configure/movement.yaml`, in world units. Neither reads the time scale (INV-RP-2). Each is a named type that
refuses a value out of bounds and names the bounds. A world may state any one of them alone; the others keep their defaults. They
reach the world as the walking speed does, by the genesis fact and the settings process, so a saved world keeps its values.

| Setting | Default, unit | Bounds, and why | Source of the default |
| --- | --- | --- | --- |
| `fastest_to_walking_permille` | 2,250 thousandths of the own walking speed | 1,000 to 10,000: below 1,000 `walk-to` would be faster than what `move` allows; 10,000 is 13.4 m a second at the default speed, more than the fastest sprinters reach (about 12.4 m) | just above the 3D client's jog, 2,138 (below) |
| `reach_seconds` | 4 world seconds | 1 to 60: strides come once a world second, so less than one would refuse honest reports; more than a minute is no limit worth the name | the table of hold-ups below |

The one step of 2,000 mm is `MAX_STRIDE`, an older limit that the doors, the walking speed and the offers share. The new code uses it by name.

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

### 3.3 D-MP-3 · A person can read their own fastest pace

The 3D client jogs at its own ratio, 2,138 thousandths of the walking speed (`player.gd`). In a world that allows less, every jogging player would be refused and
pulled back again and again. So the world tells them the limit.

- `movement` adds `fastest_mm_s` to the `gait` record as it is disclosed: the pace of §3 in millimetres per world second. Whoever can read the record today, the person about
  themself, reads the field, and nobody else.
- **It is computed when the record is disclosed, not stored,** as the next part of the day is in `agenda` (`ARC-280`). The stored `Gait`, the `gait:` section of a person
  file and the saves know nothing of it. So the field breaks no save; the reach does (§5).
- **It is optional for readers.** A client that does not find it does what it does today.
- **The stored type refuses unknown fields,** and the rule controller reads the disclosed record with it (`commute.rs`): with the new field it would no longer find any speed and would silently plan with
  the default. The disclosed record therefore gets a type of its own, as `DisclosedAgenda` is, and that reader uses it.
- **The 3D client jogs at the lower of its own ratio and this pace.** It computes no rule: which pace is allowed is the world's answer, as the walking speed is. In a
  world that writes 1,000 the jog key walks. The 2D client has no jog. An outside program reads the same field.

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
| save | `movement` stores one more record on a person who has stepped, so it gets its next version (#1203 raises it in the same window too), and every older save of a world with `movement` is refused once, by name. It therefore belongs in the save window with the other changes of that kind |
| `system.rs`, disclosure | `fastest_mm_s` in the disclosed `gait` (§3.3) |
| `cognition/rule-controller/src/commute.rs` | reads the disclosed type; its decisions stay the same |
| 3D client | the jog is held to `fastest_mm_s`; the words for `too-fast` and `no-point` |
| 2D client | the words only |

No model reads anything new: the page of a person with a language model does not show the new field, and a test holds that. The facts of a run without key players stay the same.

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
| **nothing hardcoded:** a small world made for the test, not a bundled one, with other names, walking speed 900, `fastest_to_walking_permille` 1,500 and `reach_seconds` 2: the reach, the refusal and the recovery follow from these values | any of the defaults written into the code |
| the same world, 3D client, jog key held for 30 s at x1 and x12: no `too-fast`, and the body keeps to 1,500 | the client's own ratio used alone |
| the resident of that world with an own speed sets out for work at the same instant as before the field | `gait` read with the stored type |
| the pages of a model before and after: the same bytes | the field shown to a model |
| a setting out of bounds is refused by name; a file that states only one of the settings loads | bounds left out; all of them demanded |
| both clients held on a key at x1 and x12 (`request_rate_2d`, `drawn_speed_3d`): no `too-fast` | the limit below what the clients do |

A free town run before and after must give the same facts, byte for byte: no resident is touched.

## 7. The operator's answer

**Q-MP-1, approved on 2026-12-29 as recommended.** The question as it was put: today the server checks only that one step is no longer than 2 m, not how
fast somebody goes, so an outside program can carry a person 20 m a second. Shall nobody go faster than about 3 m a second for long, 2.25 times
walking, so that the 3D jog still works? Whoever goes beyond is refused and told "too fast", and the way round it (§3.2) is closed too. The price that was named with it: from x8 on,
x12 and x24 included, an honest player may be pulled back a step after a hold-up of more than about 0.6 s, and older
saves are refused once.

## 8. Execution contract

- **Base:** `main`, a fresh branch, after the build of #1203, which adds another setting to `configure/movement.yaml`. The base commit is `8fe574118`, the head of #1203's build when this began.
- **Paths:** `systems/movement` and its tests; `scenarios.rs` of `systems/bodies` (§3.2); `server/PROTOCOL.md` §6.2; the words for `too-fast` and `no-point`
  in both languages; the disclosed `gait` and its two readers (`commute.rs`, `player.gd` with `slice_link.gd`); `clients/protocol/ADOPTION.md`; `docs/MODULE_SPEC.md` and `docs/reference` (`configure.md`,
  `schema/configure-movement.schema.json`) for the settings, `worldpack/tests/configuration.rs` and `tools/cli/tests/configure.rs`; the decision record and the dated notes in `ARC-26`, `ARC-391`, `pr-research-parity.md` and step 11; recorded histories and saves. No kernel, no rule in a client.
- **Commits:** (1) the settings with their refusals; (2) the reach, charged and stored; (3) `too-fast`; (4) `no-point`; (5) `fastest_mm_s` and its readers; (6) the test of the other
  world, client checks, version, histories. Each with its tests.
- **Accepted when** every row of §6 passes and fails with its fault planted, and a free town run gives the same facts before and after.
- **Stop and ask** when a bundled client or Controller is refused in an ordinary run, or when a contract other than the one field of §3.3 would have to change.
- **Lands** in the shared window for changes that break saves. No model calls and no spending.
