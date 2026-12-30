# "Walk to" in the 3D client

```text
Status:     DESIGN FROZEN (operator approved 2026-12-29, item 41)
Issue:      #1082, the last act with a target that the 3D menu shows grey ("Subscribe" stays grey too, #1045; it
            has a topic and no target)
Touches:    clients/3d-spike, clients/2d, clients/protocol (the shared rule that ends a walk), clients/shared
            (texts). No server, contract, protocol or pack change. This draft brings three tests of what
            the server does today (§4).
Read from:  origin/main d5befd088, #1099 at 3419147dd, #1096 at 2d622a0a3
```

**Approved by / evidence.** The operator, 2026-12-29: "全部同意", then of the page that holds both questions of §7, as
recommended: "方向基本都同意，但是要注意generic 不要hardcode" ("I agree with nearly all of the direction, but mind that it is generic,
do not hardcode"). §10 answers the condition.

**Earlier ruling changed:** D-16d-3 (a person's menu is what the world offers for that person, nothing added); see §8.

## 1. Problem

The 2D menu of a person has the entry "Walk to Grace". The 3D menu does not. It lists the act as
"not supported by this client".

The 3D client already sends `walk-to` in one case: E on a seat that is too far away
(`slice/player_seat.gd`, Q-S34f-4). That walk has two faults, and a walk to a person would have them too:

1. **The body jumps.** The client does nothing to draw the walk. The body moves only when the correction rule
   (`ARC-50`) sees that the world holds it elsewhere. The world takes one stride of up to 1.34 m a second, and a
   correction of more than 1 m is drawn at once (`Player.GLIDE_UP_TO`). Body and camera therefore stand still and
   then jump. **Measured** in Market Town on a GitHub runner (run 52527294615, `client_3d_sit_player`): on a walk
   of 14 m to a bench, ten jumps of 1.34 to 1.40 m and a last glide of 0.54 m.
2. **The keys do not end the walk.** Read in the code, not measured: `SliceLink` sends no `move` while the
   walk lasts, so the world never hears of the key. The keys do move the drawn body, and the next correction puts
   it back. `ARC-75` says that the walker's own `move` always wins.

## 2. What the player does and sees

1. The player looks at Grace and opens her menu. The first entry is "Walk to Grace", as in 2D. It is there
   when the world offers `walk-to` in this observation. When the world refuses the act beforehand, the entry
   shows the world's reason. The world offers `walk-to` once, without a target, so this is an entry the client
   adds to what the world offers for Grace (§8, D-16d-3). It is left out where the menus are compared with the
   offers, as in 2D (`entries_for`).
   **The player's own menu** goes on listing `walk-to`, because the world offers it there. Today it says "not
   supported by this client", which will be false. It then says "Walk to…: choose it at the person" and cannot be
   chosen, because a destination is missing. 2D keeps its own line there ("Walk to a place", by a click on the floor).
2. The player chooses it. The menu closes. The client sends one request, the one 2D sends:
   `walk-to { "to": { "person": <Grace> } }`. It contains no route and no distance.
3. The server plans the way round walls, tables and counters and walks the person, one stride a world second
   (`ARC-391`). It follows Grace if she moves, and stops beside her, or on the customer's side of a counter
   (`ARC-75`, amendment 1).
4. The player sees the own body walk steadily, with the same gait as everybody else. The line at the bottom
   says "You set out for Grace". That text exists (`action.walk-to.done`).

## 3. What ends the walk

The walk is over when the player's own `walking` record is gone. The world's `walk-ended` fact says why.

| Cause | What the player sees |
| --- | --- |
| Arrived | The body stands beside Grace. No message. The menu is not opened again, and nobody starts to talk |
| A movement key is pressed (`replaced`, §4) | The walk ends at once and the key moves the body. No message |
| The request is refused (`no-route`, `too_far_away`) | The body does not move. The server's reason |
| `stalled`: something was in the way for too long | "You could not get through to Grace" |
| `no-route` on the way, or Grace left the place | "There is no way to Grace now" |
| `replaced`: a new walk was asked for, also by E on a far seat | The new walk. No message |

**Where the client reads the reason.** `walk-ended` is a fact the walker hears (`Visibility::Place` of the place
they stand in), so it is in the `events` of the observation in which the record is gone. The shared
walk rule (§4) reads it with `MineWorldObservation.events_of("walk-ended")`, takes the one whose `person` is the
observer, and gives its `outcome` to the client, which words it. 3D reads presence's `stopped-short` in the same
way (`SliceLink._stopped`). The scan of names a client may use (`client_rules`) lists action types only; it accepts
this name without an entry (tried on 2026-12-29: 13 of 13 pass). If the fact is missing, for instance after a
reconnect, no reason is shown.

2D shows no reason today for a walk that ends on the way. The two new texts go into the shared catalog, and 2D
reads the fact and shows them as well.

## 4. Keys, and the body during the walk

- **A key pressed during the walk ends it, at every speed of the world**, with one request:
  `walk-to { "to": { "place": <the player's own place, no position> } }`. That means "stay where you are". It names no
  point, so no distance refuses it. The world ends the old walk with `replaced` at once and the new one with
  `arrived` one world second later, without a stride; the held key's own `move`, if it comes sooner, ends that one with
  `stopped`. `ARC-75` has a place without a position since the beginning, so
  there is no new action. Tested on the server for a standing, a walking and a seated person, and at 12 times
  (`systems/movement/tests/walk.rs`, `systems/posture/tests/seated_routing.rs`, `tools/cli/tests/walking_pace.rs`).
  - On the key press the body stops where it is drawn, and the client stops following the walk.
  - The `walking` record of the new walk stays for up to one world second. The client does not follow it, and it shows
    no reason for either end.
  - The held key goes on from the position in the first observation that reflects the request (`acted_through`). If
    the body is drawn elsewhere, it goes there first, by the existing correction rule. From then on the key
    reports by the rule both clients share since #1096 (`MineWorldKeyReports`).
  - A `move` cannot do this. Only an *accepted* `move` ends a walk, and at 12 times the walk covers 1.6 m between
    two observations, so a `move` from the drawn body is often further than the 2 m the server accepts.

  **2D has the same fault**, as far as the code shows: it reports its first stride from the drawn body
  (`walker.gd`, `_walk_keys`) and goes on asking after a refusal, so the walk ends only when one report happens to
  be near enough. Both clients therefore use one rule, a small class beside `key_reports.gd` in
  `clients/protocol`. It keeps whether a walk is followed, how it is ended, and why it ended.
- **A key that was already held when the walk was chosen does not end it.** It counts again once it has been
  released. Otherwise a player who opens the menu while walking would lose the walk at once.
- **The mouse, the menus and the typed line do not end it.** The player can look around and speak on the way.
- **Drawing.** While the record is disclosed, the drawn body goes to each position the world gives, at
  `speed_mm_s` times the time scale, as `ADOPTION.md` §4.2 asks and as 2D and the other people in 3D do. The
  local collision does not stop it, because the world has already decided that the stride was possible. The
  correction rule rests meanwhile, as it does for a seated body, and starts again from where the walk ended. A
  position further away than the larger of 3 m and half a second of drawn walking is taken at once, as in 2D.
- **No observation of the walk for 5 seconds:** the client stops following it, as 2D does.
- **The walk to a far seat uses the same code.** This repairs both faults of §1.
- **A player who is sitting** can choose the entry too. The server stands the person up when the walk starts
  (`posture` hears `walk-started`), so the observation shows them standing and walking at once. The client first
  plays the recorded getting-up clip and holds the body at the seat meanwhile, as for "Stand up" and as it does
  for other people. The clip lasts **2.0 s from a chair or a bench and 1.4 s from a high stool** (240 and 170 frames
  at 120 a second), at every speed of the world.
  - At normal speed the world has taken two strides by then, or three with the delay of the messages: 2.7 to 4.0 m.
    The body then goes through the positions the world gave, in their order, one and a half times as fast as the walk,
    until it has caught up (4 to 6 s) or has arrived. **While it catches up, the limit is what the
    walk covers in 3.4 world seconds** (4.6 m at 1.34 m/s, 6.8 m at the 2.0 m/s a world may give a person) where that
    is more than the usual limit, so that the usual case has no jump at any pace.
  - Further behind than that, as in a fast world (32 m at 12 times, so usually already beside Grace), the body
    is put where the world has it, in one jump, when the clip is over.
  - A key pressed while the body gets up ends the walk in the world at once. The body moves when the clip is over.

**Doorways.** A walk to a person never leaves the place, because the server refuses a person who is elsewhere.
The rule for refused doorways (`MineWorldRefusedDoors`, #858) concerns held keys only and is not touched. If
places become destinations later (question 1), the walk goes through doors by itself, and a full room ends it at
the door with `turned-away` (`ARC-394`). That needs a text of its own.

## 5. Camera, and fast worlds

- The camera stays the one the player has, first or third person, and goes with the body.
- At the start the view turns to where the walk leads, and follows its bends. As soon as the player moves the
  mouse, the view belongs to the player for the rest of the walk, while the body goes on facing its way. The
  same rule holds for sitting down (#930). See question 2.
- The view turns at 125 degrees a second at most, in real time, at every speed of the world. The body may turn
  faster.
- In a world at 12 times real speed the walk is drawn as walking played faster, at 16 m/s, never as a run
  (operator's ruling on the time-lapse walk). The walk itself reports nothing. The key that ends it does, and goes on
  by the rule of #1096, so **#1096 has to be merged before this**.

## 6. How others do it

| Project | How a walk starts | Who finds the way | What a movement key does | Camera |
| --- | --- | --- | --- | --- |
| Second Life viewer (open source) [1] | Click on the ground or a person; in first person the point under the crosshair | Nobody: straight ahead; gives up after 1.5 s without progress | Forward or back ends the walk (`moveAt` → `resetView` → `stopAutoPilot(true)`) | Returns to the avatar when the walk starts; the walk turns the avatar |
| Luanti (open source) [2] | A key switches "automatic forward" on | Nobody: straight ahead | The backward key switches it off | The player steers with the mouse all the time |
| Guild Wars [3] | An act on a target that is too far away | The game | The page as we could read it does not say | not said |

What we take: a key ends the walk (Second Life), the mouse stays free (Luanti), and the menu of the target is a
good place to start it (Guild Wars). What we do differently: the server finds the way, so the walk does not
end at the first table. Neither open-source project has code for us to adopt, because in both the client walks
the body; here the world does.

[1] `secondlife/viewer` at `8b5d9728c`, `indra/newview/lltoolpie.cpp` (`walkToClickedLocation`), `llagent.cpp`
(`autoPilot`, `moveAt`), `llagentcamera.cpp` (`resetView`): <https://github.com/secondlife/viewer>.
[2] `luanti-org/luanti` at `81b84b8e8`, `src/client/game.cpp` (`processKeyInput`, `toggleAutoforward`):
<https://github.com/luanti-org/luanti>.
[3] "Movement controls", <https://wiki.guildwars.com/wiki/Movement_Contols>. The page refuses automated reading;
the row rests on the excerpt a search engine shows.

## 7. The operator's answers (2026-12-29): both yes, as recommended

1. **3D 里的“走到……”，第一版先只做走向眼前的人，“走到咖啡馆”这样的地方作为下一步和 2D 一起做，可以吗？**
   建议：可以。2D 的菜单现在也只能走向人。代价：第一版里去远处仍然要自己走。
2. **自动走路时，画面要不要自己转向前进的方向？**
   建议：要。你一动鼠标，画面就归你，人继续走。坐下时已经是这样。代价：第一人称下刚出发时，画面会自己转一下；
   世界加速到 12 倍时，画面会跑得很快，可能会晕。

## 8. Records this touches

| Record | Effect |
| --- | --- |
| `ARC-75`, `ARC-391`, `ADOPTION.md` §4.2 | Followed as they are, and kept in a fast world too (§4). `ADOPTION.md` gets the rule for ending a walk |
| `ARC-47` (clients report intent) | Kept: the client decides neither the way nor whether the person may go |
| `ARC-50` (correction) | Rests during the walk, as for a seat. A sentence in `correction.gd`; the number does not change |
| `step-15-demo-3d.md`, D-16d-3 | **Changed, not only shortened.** It says that a person's menu is what the world offers for that person, "nothing invented". "Walk to Grace" is one entry more, built from the offer without a target, as 2D has had since 13b. The line for `walk-to` in the player's own menu no longer says "not supported" |
| `pr-s34f-3d-sit-stand.md`, Q-S34f-4 | The walk to a far seat is drawn steadily, and a key ends it |

No new ARC record is needed.

## 9. Work and checks

One pull request: the shared rule of §4 (following, ending, the reason) in `clients/protocol`, used by 2D's
`walker.gd`; a small `slice/player_walk.gd` that draws the walk in 3D, used by the menu and by `player_seat.gd`; the
menu entry and the line in the own menu; the texts; the record lines of §8.

Checks, in the real 3D client against a real server:
1. The entry is chosen with real key events. The request equals the one the 2D client sends for the same person
   (compared as recorded, not written by hand). The server's save shows the walk and the arrival.
2. During the walk no drawn frame moves the body further than its drawn speed allows, at x1 and at x12. That is the
   speed of the walk, or one and a half times that speed while the body catches up after getting up. The same
   for the walk to a far seat. On today's code this check must fail.
3. A real key press during the walk, **at x1 and at x12, in 3D and in 2D**, and once more at x12 with every answer
   delayed by 200 ms: one request; the save shows `replaced`, then `arrived` or `stopped`, and no stride between the
   request and the key's own first `move`; the held key goes on from there. On today's 2D code the x12 case is run first, to
   measure the fault.
4. A key held since before the choice does not end the walk.
5. A destination with no way to it: the server's reason is shown and the body stays. Grace leaves the place during
   the walk: the text for it is shown once, in both clients.
6. A mouse movement during the walk leaves the view where the player put it.
7. The player sits on a chair and chooses "Walk to Grace". The getting-up clip is drawn to its end. At x1 the body
   then catches up without a jump, by check 2, and arrives. At x12 there is at most one jump, when the clip ends, and it
   leads to where the world has the body. A key during the clip ends the walk. At x1 also with a person whose pace is
   2000 mm/s: no jump. Planted fault: the limit written as 4.5 m.
8. The player's own menu lists `walk-to` with the new words, and it cannot be chosen.

Planted faults: the key does not end the walk (3 must fail); the body is put at each position at once (2 must
fail); the key sends a `move` from the drawn body instead (3 must fail at x12).

## 10. Generic, nothing hardcoded

- **Names.** Grace, the café and the counter are examples of this page. The code knows an entity of type `person`, the place the
  player stands in, the `walking` record and the facts `walk-ended`. The entry appears for any person in any world that
  offers `walk-to`, and in no other; a world without `movement` has no entry. Nobody is told apart by name, tag or place.
- **Words.** Every sentence is an entry of the shared catalogue with `{target}` as its slot, in each language the
  clients ship. A world's own pack may replace it as it replaces any other.
- **Numbers from the world.** The walker's speed is the record's `speed_mm_s`, the world's speed is its time scale, and how
  near one stops is the server's. The client keeps no copy of the stride of 1.34 m or of the 2 m that `move` allows.
- **Numbers of the drawing** are named, typed parameters with a unit and these defaults, held in one place (the shared
  class of §4 for both clients; the 3D ones beside it in `slice/player_walk.gd`) and set by whoever makes a client. They
  are not rules of the world: no value of them changes what is saved.

| Parameter | Default | Where it comes from |
| --- | --- | --- |
| `unseen_after_ms` | 5000 | 2D's present value: how long without news before the walk is no longer followed |
| `jump_beyond_mm` | 3000 | 2D's present value: a position further away is taken at once, unless `jump_beyond_ms` allows more |
| `jump_beyond_ms` | 500 | the same as a time of drawn walking, also 2D's. The **larger** of the two holds, so that a faster walker or world does not jump at every stride |
| `catch_up_ratio` | 1.5 | §4: how much faster than the walk a body goes that is behind |
| `catch_up_within_world_ms` | 3400 | §4: a time of walking at the record's own `speed_mm_s`: the three strides of 2.0 s of getting up and the delay of the messages, and some room |
| `view_turn_deg_s` | 125 | the limit this client has for a turning view |

- **The getting-up clip** is as long as the file that is played; its length is read from it and written nowhere.
- **Proof.** Checks 1 to 4 also run in a world that is not one of the bundled ones, with people and places of other names, a
  `speed_mm_s` of 900 instead of 1340 and `jump_beyond_mm` 2000. Planted fault: 1340 written into the client (check 2 must
  fail there).
