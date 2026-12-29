# "Walk to" in the 3D client

```text
Status:     DRAFT. Not frozen. No code before the operator has answered §7.
Issue:      #1082, the last act with a target that the 3D menu shows grey
Touches:    clients/3d-spike, clients/shared (texts). No server, contract, protocol or pack change.
Read from:  origin/main d5befd088 and #1099 at 3419147dd
```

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
   shows the world's reason.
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
| A movement key is pressed | The walk ends at once and the key moves the body. No message |
| The request is refused (`no-route`, `too_far_away`) | The body does not move. The server's reason |
| `stalled`: something was in the way for too long | "You could not get through to Grace" |
| `no-route` on the way, or Grace left the place | "There is no way to Grace now" |
| `replaced`: a new walk was asked for, also by E on a far seat | The new walk. No message |

2D shows no reason for a walk that ends on the way. The two new texts go into the shared catalog, and 2D shows
them as well.

## 4. Keys, and the body during the walk

- **A key pressed during the walk ends it.** The client reports a `move` from where the body is drawn. That is
  at most one stride behind the world's position, and so within what the server accepts for one `move` (2 m).
  The world then ends the walk with `stopped`. If the server refuses this `move`, the body goes where the world
  holds it, by the existing rule.
- **A key that was already held when the walk was chosen does not end it.** It counts again once it has been
  released. Otherwise a player who opens the menu while walking would lose the walk at once.
- **The mouse, the menus and the typed line do not end it.** The player can look around and speak on the way.
- **Drawing.** While the record is disclosed, the drawn body goes to each position the world gives, at
  `speed_mm_s` times the time scale, as `ADOPTION.md` §4.2 asks and as 2D and the other people in 3D do. The
  local collision does not stop it, because the world has already decided that the stride was possible. The
  correction rule rests meanwhile, as it does for a seated body, and starts again from where the walk ended. A
  position further away than 3 m, or than half a second of drawn walking, is taken at once, as in 2D.
- **No observation of the walk for 5 seconds:** the client stops following it, as 2D does.
- **The walk to a far seat uses the same code.** This repairs both faults of §1.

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
  (operator's ruling on the time-lapse walk). #1096 changes how often keys report. This walk reports nothing, so
  it does not depend on #1096; both change `player.gd` and `slice_link.gd`, so #1096 should be merged before this.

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

## 7. Questions for the operator

1. **3D 里的“走到……”，第一版只能走向眼前的人，还是也能直接选一个地方（比如“走到咖啡馆”）？**
   建议：先只做走向人，和 2D 菜单一样。“走到某个地方”很有用，路远时不用一直按着键，但 2D 的菜单也没有，应该
   两边一起做，作为下一个小任务。代价：第一版里去远处仍然要自己走。
2. **自动走路时，画面要不要自己转向前进的方向？**
   建议：要。你一动鼠标，画面就归你，人继续走。坐下时已经是这样。代价：第一人称下刚出发时，画面会自己转一下。

## 8. Records this touches

| Record | Effect |
| --- | --- |
| `ARC-75`, `ARC-391`, `ADOPTION.md` §4.2 | Followed as they are. The 3D client comes into line with them |
| `ARC-47` (clients report intent) | Kept: the client decides neither the way nor whether the person may go |
| `ARC-50` (correction) | Rests during the walk, as for a seat. A sentence in `correction.gd`; the number does not change |
| `step-15-demo-3d.md`, D-16d-3 | "Listed grey" no longer holds for `walk-to`; one line, as #1099 did for sleep and invite |
| `pr-s34f-3d-sit-stand.md`, Q-S34f-4 | The walk to a far seat is drawn steadily, and a key ends it |

No new ARC record is needed.

## 9. Work and checks

One pull request: a small `slice/player_walk.gd` that owns following a walk, used by the menu and by
`player_seat.gd`; the menu entry; the two texts; the record lines of §8.

Checks, in the real 3D client against a real server:
1. The entry is chosen with real key events. The request equals the one the 2D client sends for the same person
   (compared as recorded, not written by hand). The server's save shows the walk and the arrival.
2. During the walk no drawn frame moves the body further than its drawn speed allows, at x1 and at x12. The same
   for the walk to a far seat. On today's code this check must fail.
3. A real key press during the walk: the save shows `walk-ended { stopped }`, and the body is not put back.
4. A key held since before the choice does not end the walk.
5. A destination with no way to it: the server's reason is shown and the body stays.
6. A mouse movement during the walk leaves the view where the player put it.

Planted faults: the key does not end the walk (3 must fail); the body is put at each position at once (2 must
fail).
